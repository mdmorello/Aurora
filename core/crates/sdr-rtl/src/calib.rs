//! Misura della frequenza di una portante nota, per la taratura dei ppm.
//!
//! L'IQ grezzo (a piena banda) si porta con la portante attesa a 0 Hz, si riduce con due medie mobili in fila (filtro CIC di ordine 2,
//! poco costoso) a circa quattro volte la banda di ricerca, e alla fine una FFT con finestra di Hann e interpolazione parabolica trova
//! il picco con una precisione di frazioni di hertz. La banda di ricerca copre +-100 ppm della frequenza (almeno +-1,5 kHz).
//!
//! Il segno: un quarzo che va piu' veloce di `e` ppm mette i segnali `e * f` piu' in basso; la correzione da dare alla chiavetta e'
//! quella di adesso meno l'errore misurato ([`CarrierMeter::suggested_ppm`]).

use num_complex::Complex32;
use rustfft::FftPlanner;

/// Sotto questo rapporto segnale/rumore (dB, picco contro la mediana dello spettro) la portante non si considera trovata.
pub const MIN_SNR_DB: f32 = 16.0;

/// L'esito della misura.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarrierReading {
    /// La frequenza attesa (Hz).
    pub expected_hz: f64,
    /// Dove la chiavetta la vede (Hz), con la correzione di adesso.
    pub measured_hz: f64,
    /// Errore che resta, in ppm (negativo: la vede piu' in basso).
    pub error_ppm: f64,
    /// Picco contro la mediana dello spettro (dB).
    pub snr_db: f32,
}

impl CarrierReading {
    /// La portante si e' vista abbastanza chiara da fidarsi.
    pub fn found(&self) -> bool {
        self.snr_db >= MIN_SNR_DB
    }
}

/// Raccoglie l'IQ e misura la portante.
pub struct CarrierMeter {
    expected_hz: f64,
    span_hz: f64,
    /// Fattore di riduzione e frequenza dopo la riduzione.
    decim: usize,
    out_rate: f64,
    input_rate: u32,
    center_hz: Option<u64>,
    phase: f64,
    step: f64,
    acc1: Complex32,
    acc2: Complex32,
    count: usize,
    samples: Vec<Complex32>,
    wanted: usize,
}

impl CarrierMeter {
    /// `expected_hz` = la frequenza vera del riferimento, `seconds` = quanto ascoltare, `input_rate` = campioni IQ al secondo.
    pub fn new(expected_hz: f64, seconds: f64, input_rate: u32) -> Self {
        let span_hz = (expected_hz.abs() * 100e-6).clamp(1_500.0, 25_000.0);
        let decim = ((f64::from(input_rate) / (4.0 * span_hz)).floor() as usize).max(1);
        let out_rate = f64::from(input_rate) / decim as f64;
        let wanted = ((Self::eff(out_rate, decim) * seconds.clamp(0.5, 10.0)) as usize).next_power_of_two().min(1 << 18);
        CarrierMeter {
            expected_hz,
            span_hz,
            decim,
            out_rate,
            input_rate,
            center_hz: None,
            phase: 0.0,
            step: 0.0,
            acc1: Complex32::new(0.0, 0.0),
            acc2: Complex32::new(0.0, 0.0),
            count: 0,
            samples: Vec::with_capacity(wanted),
            wanted,
        }
    }

    /// La frequenza dei campioni raccolti: con due medie in fila e' la meta' di `out_rate` (salvo nessuna riduzione).
    fn eff(out_rate: f64, decim: usize) -> f64 {
        if decim == 1 { out_rate } else { out_rate / 2.0 }
    }

    /// Quanto e' larga la ricerca attorno alla frequenza attesa (Hz).
    pub fn span_hz(&self) -> f64 {
        self.span_hz
    }

    /// Vero quando ha raccolto abbastanza campioni.
    pub fn done(&self) -> bool {
        self.samples.len() >= self.wanted
    }

    /// Aggiunge un blocco di IQ con la sua frequenza centrale. Un cambio di centro o di campionamento ricomincia da capo.
    pub fn push(&mut self, block: &[Complex32], center_hz: u64, rate: u32) {
        if self.done() {
            return;
        }
        if self.center_hz != Some(center_hz) || rate != self.input_rate {
            *self = CarrierMeter::new(self.expected_hz, self.wanted as f64 / Self::eff(self.out_rate, self.decim), rate);
            self.center_hz = Some(center_hz);
            self.step = -2.0 * std::f64::consts::PI * (self.expected_hz - center_hz as f64) / f64::from(rate.max(1));
        }
        for &z in block {
            let rot = Complex32::new(self.phase.cos() as f32, self.phase.sin() as f32);
            self.phase = (self.phase + self.step) % (2.0 * std::f64::consts::PI);
            // due medie mobili in fila (CIC di ordine 2)
            self.acc1 += z * rot;
            self.count += 1;
            if self.count.is_multiple_of(self.decim) {
                self.acc2 += self.acc1;
                self.acc1 = Complex32::new(0.0, 0.0);
                if self.count.is_multiple_of(2 * self.decim) || self.decim == 1 {
                    self.samples.push(self.acc2);
                    self.acc2 = Complex32::new(0.0, 0.0);
                    if self.done() {
                        return;
                    }
                }
            }
        }
    }

    /// La misura (con quello che c'e', anche se non ha finito); `None` se ha raccolto troppo poco.
    pub fn reading(&self) -> Option<CarrierReading> {
        let n = self.samples.len();
        if n < 256 {
            return None;
        }
        let n = n.next_power_of_two() / if n.is_power_of_two() { 1 } else { 2 };
        let rate = Self::eff(self.out_rate, self.decim);
        let mut buf: Vec<Complex32> = self.samples[..n]
            .iter()
            .enumerate()
            .map(|(k, z)| z * (0.5 - 0.5 * (2.0 * std::f32::consts::PI * k as f32 / n as f32).cos()))
            .collect();
        FftPlanner::new().plan_fft_forward(n).process(&mut buf);
        let bin_hz = rate / n as f64;
        let span_bins = ((self.span_hz / bin_hz) as usize).min(n / 2 - 2);
        let power = |k: isize| buf[k.rem_euclid(n as isize) as usize].norm_sqr();
        let mut best = (0isize, 0.0f32);
        for k in -(span_bins as isize)..=(span_bins as isize) {
            let p = power(k);
            if p > best.1 {
                best = (k, p);
            }
        }
        let (k, peak) = best;
        // interpolazione parabolica sul logaritmo
        let (a, b, c) = (power(k - 1).max(1e-30).ln(), peak.max(1e-30).ln(), power(k + 1).max(1e-30).ln());
        let den = a - 2.0 * b + c;
        let frac = if den.abs() > 1e-12 { (0.5 * (a - c) / den).clamp(-0.5, 0.5) } else { 0.0 };
        let offset = (k as f64 + f64::from(frac)) * bin_hz;
        let mut all: Vec<f32> = (0..n as isize).map(power).collect();
        all.sort_by(f32::total_cmp);
        let median = all[all.len() / 2].max(1e-30);
        let snr_db = 10.0 * (peak / median).log10();
        let measured_hz = self.expected_hz + offset;
        Some(CarrierReading { expected_hz: self.expected_hz, measured_hz, error_ppm: offset / self.expected_hz * 1e6, snr_db })
    }

    /// La correzione da dare alla chiavetta: quella di adesso meno l'errore che resta, arrotondata e tenuta nei limiti.
    pub fn suggested_ppm(current_ppm: i32, error_ppm: f64, limit: i32) -> i32 {
        (f64::from(current_ppm) - error_ppm).round().clamp(-f64::from(limit), f64::from(limit)) as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::{SynthSignal, SynthSource};
    use crate::source::IqSource;

    fn measure(src: &mut SynthSource, expected: f64, center: u64) -> CarrierReading {
        let mut m = CarrierMeter::new(expected, 2.0, 2_400_000);
        let mut buf = vec![Complex32::new(0.0, 0.0); 16_384];
        while !m.done() {
            src.generate(&mut buf);
            m.push(&buf, center, 2_400_000);
        }
        m.reading().unwrap()
    }

    /// Un quarzo veloce di 23 ppm: la misura dice -23 ppm, la correzione proposta e' 23; applicata, resta meno di mezzo ppm.
    #[test]
    fn a_fast_crystal_is_measured_and_corrected() {
        let reference = 14_200_000.0;
        let center = 14_250_000u64;
        let mut src = SynthSource::new(2_400_000, center)
            .with_signal(SynthSignal::Tone { rf_hz: reference, amplitude: 0.05 })
            .with_noise(0.05, 3)
            .with_ppm_error(23.0);
        let r = measure(&mut src, reference, center);
        assert!(r.found(), "{r:?}");
        assert!((r.error_ppm + 23.0).abs() < 0.3, "{r:?}");
        let ppm = CarrierMeter::suggested_ppm(0, r.error_ppm, 200);
        assert_eq!(ppm, 23);
        src.set_ppm(ppm).unwrap();
        let after = measure(&mut src, reference, center);
        assert!(after.error_ppm.abs() < 0.5, "{after:?}");
    }

    #[test]
    fn noise_alone_is_not_a_carrier() {
        let mut src = SynthSource::new(2_400_000, 145_050_000).with_noise(0.05, 9);
        let r = measure(&mut src, 145_000_000.0, 145_050_000);
        assert!(!r.found(), "{r:?}");
    }
}
