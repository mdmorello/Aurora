//! Demodulatori a 48 kHz: dal segnale complesso (portante a 0 Hz) all'audio reale.
//!
//! - USB/LSB: si sposta la banda voluta attorno a 0 Hz, un passa-basso tiene solo quella (cosi' l'altra banda laterale sparisce),
//!   si riporta al suo posto e si prende la parte reale. E' lo stesso schema dei ricevitori SDR piu' diffusi; senza il filtro
//!   le due bande laterali si sommerebbero nell'audio.
//! - AM: inviluppo (modulo) dopo il filtro di canale, poi si toglie la continua.
//! - FM stretta: filtro di canale, discriminatore di fase (angolo tra campioni successivi).

use num_complex::Complex32;

use super::fir::{FirDecimator, kaiser_lowpass};
use super::nco::Nco;

/// Il modo di ricezione.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Usb,
    Lsb,
    Am,
    /// FM a banda stretta (deviazione 5 kHz, canali da 12,5 kHz).
    Fm,
}

/// Larghezza della banda audio (Hz) per USB/LSB: da `low_hz` a `high_hz` sopra (USB) o sotto (LSB) la portante.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passband {
    pub low_hz: f32,
    pub high_hz: f32,
}

impl Passband {
    /// Fonia: 200-2900 Hz.
    pub const VOICE: Passband = Passband {
        low_hz: 200.0,
        high_hz: 2_900.0,
    };
    /// Modi digitali (FT8, FT4, WSPR...): tutta la finestra che il decodificatore guarda, fino a 4 kHz.
    pub const DIGITAL: Passband = Passband {
        low_hz: 50.0,
        high_hz: 4_000.0,
    };

    fn sanitized(self) -> Passband {
        let low = self.low_hz.clamp(0.0, 20_000.0);
        let high = self.high_hz.clamp(low + 100.0, 20_000.0);
        Passband {
            low_hz: low,
            high_hz: high,
        }
    }
}

impl Default for Passband {
    fn default() -> Self {
        Passband::DIGITAL
    }
}

/// Larghezza della transizione dei filtri di canale (Hz) e attenuazione fuori banda (dB).
const SSB_TRANSITION_HZ: f64 = 400.0;
const SSB_ATTEN_DB: f64 = 70.0;
/// AM: banda audio fino a 4,5 kHz.
const AM_AUDIO_HZ: f64 = 4_500.0;
/// FM stretta: canale +-7 kHz, deviazione di riferimento 5 kHz (piena deviazione = 1.0 in uscita).
const FM_CHANNEL_HZ: f64 = 7_000.0;
const FM_DEVIATION_HZ: f64 = 5_000.0;

pub struct Demodulator {
    mode: Mode,
    rate: f64,
    passband: Passband,
    shift_in: Nco,
    shift_out: Nco,
    filter: FirDecimator,
    scratch: Vec<Complex32>,
    filtered: Vec<Complex32>,
    /// FM: campione precedente; AM: media per togliere la continua.
    prev: Complex32,
    dc: f32,
}

impl Demodulator {
    pub fn new(mode: Mode, passband: Passband, rate: f64) -> Self {
        let mut d = Demodulator {
            mode,
            rate,
            passband: passband.sanitized(),
            shift_in: Nco::new(0.0, rate),
            shift_out: Nco::new(0.0, rate),
            filter: FirDecimator::new(&[1.0], 1),
            scratch: Vec::new(),
            filtered: Vec::new(),
            prev: Complex32::new(1.0, 0.0),
            dc: 0.0,
        };
        d.rebuild();
        d
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn passband(&self) -> Passband {
        self.passband
    }

    pub fn set_mode(&mut self, mode: Mode) {
        if mode != self.mode {
            self.mode = mode;
            self.rebuild();
        }
    }

    pub fn set_passband(&mut self, passband: Passband) {
        let p = passband.sanitized();
        if p != self.passband {
            self.passband = p;
            self.rebuild();
        }
    }

    /// Ricalcola filtro e spostamenti per il modo e la banda scelti.
    fn rebuild(&mut self) {
        let (center, half, transition) = match self.mode {
            Mode::Usb | Mode::Lsb => {
                let p = self.passband;
                let c = f64::from(p.low_hz + p.high_hz) / 2.0;
                let c = if self.mode == Mode::Lsb { -c } else { c };
                (c, f64::from(p.high_hz - p.low_hz) / 2.0, SSB_TRANSITION_HZ)
            }
            Mode::Am => (0.0, AM_AUDIO_HZ, 1_000.0),
            Mode::Fm => (0.0, FM_CHANNEL_HZ, 2_000.0),
        };
        let taps = kaiser_lowpass(self.rate, half, half + transition, SSB_ATTEN_DB);
        self.filter = FirDecimator::new(&taps, 1);
        self.shift_in = Nco::new(-center, self.rate);
        self.shift_out = Nco::new(center, self.rate);
        self.prev = Complex32::new(1.0, 0.0);
        self.dc = 0.0;
    }

    /// Demodula `input` (alla frequenza `rate`, portante a 0 Hz) e aggiunge l'audio in fondo a `out`.
    pub fn process(&mut self, input: &[Complex32], out: &mut Vec<f32>) {
        self.scratch.clear();
        self.filtered.clear();
        match self.mode {
            Mode::Usb | Mode::Lsb => {
                self.shift_in.mix(input, &mut self.scratch);
                self.filter.process(&self.scratch, &mut self.filtered);
                out.reserve(self.filtered.len());
                for &y in &self.filtered {
                    let p = self.shift_out.next_value();
                    out.push(y.re * p.re - y.im * p.im);
                }
            }
            Mode::Am => {
                self.filter.process(input, &mut self.filtered);
                // continua tolta con una media lenta (circa 20 ms)
                let k = (1.0 - (-1.0 / (0.02 * self.rate)).exp()) as f32;
                for &y in &self.filtered {
                    let m = y.norm();
                    self.dc += k * (m - self.dc);
                    out.push(m - self.dc);
                }
            }
            Mode::Fm => {
                self.filter.process(input, &mut self.filtered);
                let scale = (self.rate / (2.0 * std::f64::consts::PI * FM_DEVIATION_HZ)) as f32;
                for &y in &self.filtered {
                    let d = (y * self.prev.conj()).arg();
                    self.prev = y;
                    out.push(d * scale);
                }
            }
        }
    }
}
