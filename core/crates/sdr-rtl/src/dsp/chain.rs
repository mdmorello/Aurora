//! La catena completa: IQ della chiavetta (per esempio 2,4 Msps) -> audio mono a 48 kHz.
//!
//! 1. mixer: porta la portante voluta (che sta a `carrier_offset_hz` dal centro, lontana dal picco in continua della chiavetta) a 0 Hz;
//! 2. due stadi decimanti (a 2,4 Msps: /10 e poi /5) con filtri che conservano lo stato;
//! 3. demodulatore (USB, LSB, AM, FM) a 48 kHz;
//! 4. squelch facoltativo (sulla potenza del canale), poi AGC o guadagno fisso.
//!
//! L'FM larga (radiodiffusione) ha un percorso suo: il primo stadio porta a 240 kHz tenendo +-100 kHz, li' si demodula (deviazione
//! 75 kHz), si applica la de-enfasi e un passa-basso a 15 kHz riporta a 48 kHz. Serve una frequenza d'ingresso multipla di 240 kHz.
//!
//! Il risultato non dipende dalla dimensione dei blocchi in ingresso.

use num_complex::Complex32;

use super::agc::{Agc, AgcMode};
use super::clean::{AudioClean, CleanConfig, NoiseBlanker};
use super::demod::{Deemphasis, Demodulator, Mode, Passband};
use super::fir::{FirDecimator, RealFirDecimator, kaiser_lowpass};
use super::nco::Nco;

/// Frequenza dell'audio in uscita: quella che il ricevitore audio di Aurora riceve dal TCI.
pub const AUDIO_RATE: u32 = 48_000;
/// Banda tenuta dagli stadi decimanti attorno alla portante (Hz): basta per FM stretta, AM e SSB.
const KEEP_HZ: f64 = 12_000.0;
const STAGE_ATTEN_DB: f64 = 75.0;
/// FM larga: frequenza di lavoro, banda tenuta attorno alla portante, deviazione e banda audio.
pub const WIDE_RATE: u32 = 240_000;
pub const WIDE_KEEP_HZ: f64 = 100_000.0;
const WFM_DEVIATION_HZ: f64 = 75_000.0;
const WFM_AUDIO_HZ: f64 = 15_000.0;
/// Squelch: isteresi (dB) tra apertura e chiusura e quanto si muove il guadagno per campione (circa 5 ms per aprire o chiudere).
const SQUELCH_HYST_DB: f32 = 3.0;
const SQUELCH_STEP: f32 = 1.0 / 240.0;

/// Vero se l'FM larga si puo' ricevere a questa frequenza di campionamento.
pub fn wide_fm_supported(input_rate: u32) -> bool {
    input_rate >= WIDE_RATE && input_rate.is_multiple_of(WIDE_RATE) && (WIDE_RATE / AUDIO_RATE) > 1
}

/// Lo squelch: chiude l'audio quando la potenza del canale scende sotto la soglia (dBFS), con isteresi e senza scatti.
#[derive(Clone, Copy, Debug)]
struct Squelch {
    open_at: f32,
    close_at: f32,
    open: bool,
    gain: f32,
}

impl Squelch {
    fn new(level_db: f32) -> Self {
        let lin = |db: f32| 10f32.powf(db / 10.0);
        Squelch { open_at: lin(level_db), close_at: lin(level_db - SQUELCH_HYST_DB), open: false, gain: 0.0 }
    }

    fn process(&mut self, power: f32, buf: &mut [f32]) {
        if self.open && power < self.close_at {
            self.open = false;
        } else if !self.open && power >= self.open_at {
            self.open = true;
        }
        let target = if self.open { 1.0 } else { 0.0 };
        for x in buf.iter_mut() {
            if self.gain < target {
                self.gain = (self.gain + SQUELCH_STEP).min(1.0);
            } else if self.gain > target {
                self.gain = (self.gain - SQUELCH_STEP).max(0.0);
            }
            *x *= self.gain;
        }
    }
}

/// Il percorso dell'FM larga: IQ -> 240 kHz -> discriminatore -> de-enfasi -> 48 kHz.
struct WidePath {
    stage: FirDecimator,
    audio: RealFirDecimator,
    deemph: Deemphasis,
    prev: Complex32,
    iq: Vec<Complex32>,
    demod: Vec<f32>,
    power: f32,
}

impl WidePath {
    fn new(input_rate: u32, deemph_us: f32) -> Self {
        let rate = f64::from(input_rate);
        let wide = f64::from(WIDE_RATE);
        let d1 = (input_rate / WIDE_RATE) as usize;
        let taps = kaiser_lowpass(rate, WIDE_KEEP_HZ, wide - WIDE_KEEP_HZ, STAGE_ATTEN_DB);
        let audio = kaiser_lowpass(wide, WFM_AUDIO_HZ, f64::from(AUDIO_RATE) - WFM_AUDIO_HZ - 1_000.0, 70.0);
        WidePath {
            stage: FirDecimator::new(&taps, d1),
            audio: RealFirDecimator::new(&audio, (WIDE_RATE / AUDIO_RATE) as usize),
            deemph: Deemphasis::new(deemph_us, wide),
            prev: Complex32::new(1.0, 0.0),
            iq: Vec::new(),
            demod: Vec::new(),
            power: 0.0,
        }
    }

    fn process(&mut self, mixed: &[Complex32], out: &mut Vec<f32>) {
        self.iq.clear();
        self.stage.process(mixed, &mut self.iq);
        if !self.iq.is_empty() {
            self.power = self.iq.iter().map(|y| y.norm_sqr()).sum::<f32>() / self.iq.len() as f32;
        }
        self.demod.clear();
        let scale = (f64::from(WIDE_RATE) / (2.0 * std::f64::consts::PI * WFM_DEVIATION_HZ)) as f32;
        for &y in &self.iq {
            let d = (y * self.prev.conj()).arg();
            self.prev = y;
            self.demod.push(d * scale);
        }
        self.deemph.process(&mut self.demod);
        self.audio.process(&self.demod, out);
    }

    fn reset(&mut self) {
        self.stage.reset();
        self.prev = Complex32::new(1.0, 0.0);
    }
}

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
    /// FM larga in uso (percorso a 240 kHz).
    wide: Option<WidePath>,
    deemph_us: f32,
    squelch: Option<Squelch>,
    squelch_db: Option<f32>,
    /// Pulizia del segnale (noise blanker sull'IQ, notch e riduzione del rumore sull'audio): spenta = `None`, nessun costo.
    clean_cfg: CleanConfig,
    nb: Option<NoiseBlanker>,
    clean: Option<AudioClean>,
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
        if config.mode == Mode::Wfm {
            if !wide_fm_supported(rate) {
                return Err(ChainError(format!("FM larga non ricevibile a {rate} campioni/s (serve un multiplo di {WIDE_RATE})")));
            }
            if config.carrier_offset_hz.abs() > f64::from(rate) / 2.0 - WIDE_KEEP_HZ {
                return Err(ChainError(format!("scarto della portante {} Hz troppo grande per l'FM larga", config.carrier_offset_hz)));
            }
        }
        let audio = f64::from(AUDIO_RATE);
        Ok(RxChain {
            mixer: Nco::new(-config.carrier_offset_hz, f64::from(rate)),
            stages,
            demod: Demodulator::new(config.mode, config.passband, audio),
            agc: Agc::new(config.agc, audio as f32),
            wide: (config.mode == Mode::Wfm).then(|| WidePath::new(rate, 0.0)),
            deemph_us: 0.0,
            squelch: None,
            squelch_db: None,
            clean_cfg: CleanConfig::default(),
            nb: None,
            clean: None,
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

    /// Cambia modo. L'FM larga serve una frequenza multipla di 240 kHz e la portante abbastanza lontana dal bordo: se non si puo' resta
    /// l'FM stretta e la risposta e' falsa.
    pub fn set_mode(&mut self, mode: Mode) -> bool {
        let rate = self.config.input_rate;
        let wide_ok = wide_fm_supported(rate) && self.config.carrier_offset_hz.abs() <= f64::from(rate) / 2.0 - WIDE_KEEP_HZ;
        let (mode, ok) = if mode == Mode::Wfm && !wide_ok { (Mode::Fm, false) } else { (mode, true) };
        self.config.mode = mode;
        self.demod.set_mode(mode);
        if mode == Mode::Wfm {
            if self.wide.is_none() {
                self.wide = Some(WidePath::new(rate, self.deemph_us));
            }
        } else {
            self.wide = None;
        }
        ok
    }

    /// La de-enfasi dell'FM (stretta e larga), in microsecondi; 0 = spenta.
    pub fn set_deemphasis(&mut self, tau_us: f32) {
        self.deemph_us = tau_us;
        self.demod.set_deemphasis(tau_us);
        if let Some(w) = &mut self.wide {
            w.deemph = Deemphasis::new(tau_us, f64::from(WIDE_RATE));
        }
    }

    /// Lo squelch: soglia della potenza del canale in dBFS, `None` = spento.
    pub fn set_squelch(&mut self, level_db: Option<f32>) {
        if level_db != self.squelch_db {
            self.squelch_db = level_db;
            self.squelch = level_db.filter(|d| d.is_finite()).map(Squelch::new);
        }
    }

    /// La pulizia del segnale: si rifanno solo le parti cambiate (una parte che resta uguale non perde la sua memoria).
    pub fn set_clean(&mut self, cfg: CleanConfig) {
        if cfg == self.clean_cfg {
            return;
        }
        if cfg.nb != self.clean_cfg.nb {
            self.nb = cfg.nb.map(|l| NoiseBlanker::new(l, f64::from(self.config.input_rate)));
        }
        if cfg.nr != self.clean_cfg.nr || cfg.notch != self.clean_cfg.notch {
            self.clean = AudioClean::new(&cfg, AUDIO_RATE as f32);
        }
        self.clean_cfg = cfg;
    }

    pub fn clean(&self) -> CleanConfig {
        self.clean_cfg
    }

    /// Campioni IQ azzerati dal noise blanker (0 se spento).
    pub fn blanked(&self) -> u64 {
        self.nb.as_ref().map_or(0, NoiseBlanker::blanked)
    }

    /// Potenza del canale (dBFS) dell'ultimo blocco: quella che lo squelch confronta con la soglia.
    pub fn channel_dbfs(&self) -> f32 {
        let p = match &self.wide {
            Some(w) => w.power,
            None => self.demod.channel_power(),
        };
        if p > 1e-12 { 10.0 * p.log10() } else { -120.0 }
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
        if let Some(w) = &mut self.wide {
            w.reset();
        }
        if let Some(nb) = &mut self.nb {
            nb.reset();
        }
    }

    /// Elabora un blocco di IQ e aggiunge l'audio a 48 kHz in fondo a `out`.
    pub fn process(&mut self, input: &[Complex32], out: &mut Vec<f32>) {
        self.mixed.clear();
        self.mixer.mix(input, &mut self.mixed);
        if let Some(nb) = &mut self.nb {
            nb.process(&mut self.mixed);
        }
        if let Some(w) = &mut self.wide {
            let start = out.len();
            w.process(&self.mixed, out);
            if let Some(c) = &mut self.clean {
                c.process(&mut out[start..]);
            }
            let power = w.power;
            if let Some(sq) = &mut self.squelch {
                sq.process(power, &mut out[start..]);
            }
            self.agc.process(&mut out[start..]);
            return;
        }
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
        if let Some(c) = &mut self.clean {
            c.process(&mut out[start..]);
        }
        if let Some(sq) = &mut self.squelch {
            sq.process(self.demod.channel_power(), &mut out[start..]);
        }
        self.agc.process(&mut out[start..]);
        self.mixed = cur;
    }
}
