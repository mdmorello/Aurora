//! La catena completa: IQ della chiavetta (per esempio 2,4 Msps) -> audio mono a 48 kHz.
//!
//! 1. mixer: porta la portante voluta (che sta a `carrier_offset_hz` dal centro, lontana dal picco in continua della chiavetta) a 0 Hz;
//! 2. due stadi decimanti (a 2,4 Msps: /10 e poi /5) con filtri che conservano lo stato;
//! 3. demodulatore (USB, LSB, AM, FM) a 48 kHz;
//! 4. AGC o guadagno fisso.
//!
//! Il risultato non dipende dalla dimensione dei blocchi in ingresso.

use num_complex::Complex32;

use super::agc::{Agc, AgcMode};
use super::demod::{Demodulator, Mode, Passband};
use super::fir::{FirDecimator, kaiser_lowpass};
use super::nco::Nco;

/// Frequenza dell'audio in uscita: quella che il ricevitore audio di Aurora riceve dal TCI.
pub const AUDIO_RATE: u32 = 48_000;
/// Banda tenuta dagli stadi decimanti attorno alla portante (Hz): basta per FM stretta, AM e SSB.
const KEEP_HZ: f64 = 12_000.0;
const STAGE_ATTEN_DB: f64 = 75.0;

/// Impostazioni della catena.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChainConfig {
    /// Campioni IQ al secondo in ingresso: un multiplo intero di 48000 (2 400 000 = 50 x 48000).
    pub input_rate: u32,
    /// Dove sta la portante voluta rispetto al centro dell'IQ (Hz, puo' essere negativa).
    pub carrier_offset_hz: f64,
    pub mode: Mode,
    pub passband: Passband,
    pub agc: AgcMode,
}

impl Default for ChainConfig {
    fn default() -> Self {
        ChainConfig {
            input_rate: 2_400_000,
            carrier_offset_hz: 0.0,
            mode: Mode::Usb,
            passband: Passband::DIGITAL,
            agc: AgcMode::default(),
        }
    }
}

/// Errore di impostazione della catena.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChainError(pub String);

impl std::fmt::Display for ChainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ChainError {}

/// Come dividere la decimazione totale in due stadi: il secondo da 5 (o 4, 3, 2) e il primo con il resto.
pub fn split_decimation(total: usize) -> (usize, usize) {
    for d2 in [5usize, 4, 3, 2] {
        if total.is_multiple_of(d2) && total / d2 >= 2 {
            return (total / d2, d2);
        }
    }
    (total, 1)
}

pub struct RxChain {
    config: ChainConfig,
    mixer: Nco,
    stages: Vec<FirDecimator>,
    demod: Demodulator,
    agc: Agc,
    mixed: Vec<Complex32>,
    tmp_a: Vec<Complex32>,
    tmp_b: Vec<Complex32>,
}

impl RxChain {
    pub fn new(config: ChainConfig) -> Result<Self, ChainError> {
        let rate = config.input_rate;
        if rate == 0 || !rate.is_multiple_of(AUDIO_RATE) {
            return Err(ChainError(format!(
                "frequenza di campionamento {rate} non multipla di {AUDIO_RATE}"
            )));
        }
        if config.carrier_offset_hz.abs() > f64::from(rate) / 2.0 - KEEP_HZ {
            return Err(ChainError(format!(
                "scarto della portante {} Hz fuori dalla banda dell'IQ",
                config.carrier_offset_hz
            )));
        }
        let total = (rate / AUDIO_RATE) as usize;
        let mut stages = Vec::new();
        if total > 1 {
            let (d1, d2) = split_decimation(total);
            let mut in_rate = f64::from(rate);
            for d in [d1, d2] {
                if d <= 1 {
                    continue;
                }
                let out_rate = in_rate / d as f64;
                // tutto cio' che dopo la decimazione ricadrebbe entro +-KEEP_HZ va tolto: banda attenuata da out_rate - KEEP_HZ
                let taps = kaiser_lowpass(in_rate, KEEP_HZ, out_rate - KEEP_HZ, STAGE_ATTEN_DB);
                stages.push(FirDecimator::new(&taps, d));
                in_rate = out_rate;
            }
        }
        let audio = f64::from(AUDIO_RATE);
        Ok(RxChain {
            mixer: Nco::new(-config.carrier_offset_hz, f64::from(rate)),
            stages,
            demod: Demodulator::new(config.mode, config.passband, audio),
            agc: Agc::new(config.agc, audio as f32),
            config,
            mixed: Vec::new(),
            tmp_a: Vec::new(),
            tmp_b: Vec::new(),
        })
    }

    pub fn config(&self) -> ChainConfig {
        self.config
    }

    /// I fattori di decimazione dei due stadi e il numero di coefficienti dei loro filtri.
    pub fn stages(&self) -> Vec<(usize, usize)> {
        self.stages.iter().map(|s| (s.decim(), s.len())).collect()
    }

    /// Sposta la portante voluta (per esempio quando si cambia frequenza dentro la banda gia' ricevuta).
    pub fn set_carrier_offset(&mut self, hz: f64) -> Result<(), ChainError> {
        if hz.abs() > f64::from(self.config.input_rate) / 2.0 - KEEP_HZ {
            return Err(ChainError(format!(
                "scarto della portante {hz} Hz fuori dalla banda dell'IQ"
            )));
        }
        self.config.carrier_offset_hz = hz;
        self.mixer.set_freq(-hz);
        Ok(())
    }

    pub fn set_mode(&mut self, mode: Mode) {
        self.config.mode = mode;
        self.demod.set_mode(mode);
    }

    pub fn set_passband(&mut self, passband: Passband) {
        self.demod.set_passband(passband);
        self.config.passband = self.demod.passband();
    }

    pub fn set_agc(&mut self, agc: AgcMode) {
        self.config.agc = agc;
        self.agc.set_mode(agc);
    }

    /// Svuota la memoria dei filtri (dopo un salto di frequenza della chiavetta).
    pub fn reset(&mut self) {
        for s in &mut self.stages {
            s.reset();
        }
    }

    /// Elabora un blocco di IQ e aggiunge l'audio a 48 kHz in fondo a `out`.
    pub fn process(&mut self, input: &[Complex32], out: &mut Vec<f32>) {
        self.mixed.clear();
        self.mixer.mix(input, &mut self.mixed);
        let mut cur = std::mem::take(&mut self.mixed);
        for stage in &mut self.stages {
            self.tmp_a.clear();
            stage.process(&cur, &mut self.tmp_a);
            std::mem::swap(&mut cur, &mut self.tmp_a);
            // `tmp_a` ora tiene il buffer precedente: lo si tiene da parte per riusarne la memoria
            std::mem::swap(&mut self.tmp_a, &mut self.tmp_b);
        }
        let start = out.len();
        self.demod.process(&cur, out);
        self.agc.process(&mut out[start..]);
        self.mixed = cur;
    }
}
