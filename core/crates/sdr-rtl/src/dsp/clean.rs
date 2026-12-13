//! Pulizia del segnale, tutta facoltativa e spenta di base:
//!
//! - [`NoiseBlanker`]: toglie i disturbi a impulsi (scintille, recinti elettrici, motori) sull'IQ a piena banda, prima dei filtri che li
//!   allargherebbero: un campione molto piu' forte della media recente viene azzerato insieme a quelli vicini;
//! - [`NoiseReduction`]: riduzione del rumore sull'audio a 48 kHz (sottrazione spettrale con guadagno di Wiener e stima del rumore che
//!   segue i minimi): abbassa il fruscio tra le parole, non i segnali stabili;
//! - [`Notch`]: taglia una frequenza scelta (filtro a biquadrato);
//! - [`AutoNotch`]: trova e toglie da solo i fischi costanti (predittore adattivo NLMS). Toglie anche i toni dei modi digitali: per questo
//!   le Impostazioni lo permettono solo per la fonia e gli «altri modi».
//!
//! Spenti (`None` nella catena) non costano nulla.

use std::sync::Arc;

use num_complex::Complex32;
use rustfft::{Fft, FftPlanner};

/// Le impostazioni della pulizia di un modo: `None` = spento. Le intensita' vanno da 0 (leggera) a 100 (forte).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CleanConfig {
    pub nb: Option<f32>,
    pub nr: Option<f32>,
    pub notch: Option<NotchMode>,
}

/// Il notch: a mano (frequenza e larghezza in Hz) o automatico (intensita' 0-100).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NotchMode {
    Manual { freq_hz: f32, width_hz: f32 },
    Auto { level: f32 },
}

fn level01(level: f32) -> f32 {
    if level.is_finite() { (level / 100.0).clamp(0.0, 1.0) } else { 0.5 }
}

/// Quanti campioni prima dell'impulso si azzerano (l'impulso si vede un poco dopo il suo inizio).
const NB_DELAY: usize = 16;

/// Il noise blanker sull'IQ.
pub struct NoiseBlanker {
    /// Soglia: potenza del campione rispetto alla media recente.
    threshold: f32,
    avg: f32,
    alpha: f32,
    /// Campioni da azzerare dopo l'impulso.
    hold: usize,
    left: usize,
    delay: [Complex32; NB_DELAY],
    pos: usize,
    blanked: u64,
}

impl NoiseBlanker {
    /// `level` 0-100: 0 = soglia alta (20 dB sopra la media, solo gli impulsi enormi), 100 = 8 dB. `rate` = campioni IQ al secondo.
    pub fn new(level: f32, rate: f64) -> Self {
        let l = level01(level);
        let threshold_db = 20.0 - 12.0 * l;
        // media su circa 2 ms; azzerati circa 12 microsecondi dopo l'impulso (piu' a intensita' alta)
        let hold = ((rate * (8.0 + 8.0 * f64::from(l)) * 1e-6).round() as usize).max(2);
        NoiseBlanker {
            threshold: 10f32.powf(threshold_db / 10.0),
            avg: 0.0,
            alpha: (1.0 / (rate * 2e-3)).min(1.0) as f32,
            hold,
            left: 0,
            delay: [Complex32::new(0.0, 0.0); NB_DELAY],
            pos: 0,
            blanked: 0,
        }
    }

    /// Campioni azzerati finora.
    pub fn blanked(&self) -> u64 {
        self.blanked
    }

    pub fn process(&mut self, buf: &mut [Complex32]) {
        for z in buf.iter_mut() {
            let p = z.norm_sqr();
            if self.avg <= 0.0 {
                // il primo campione fa da media di partenza
                self.avg = p;
            }
            if self.avg > 0.0 && p > self.threshold * self.avg {
                // impulso: si azzerano anche i campioni ancora nella linea di ritardo
                if self.left == 0 {
                    for d in self.delay.iter_mut() {
                        *d = Complex32::new(0.0, 0.0);
                    }
                }
                self.left = self.hold + NB_DELAY;
            } else {
                // la media impara solo dai campioni buoni
                self.avg += self.alpha * (p - self.avg);
            }
            let out = self.delay[self.pos];
            self.delay[self.pos] = *z;
            self.pos = (self.pos + 1) % NB_DELAY;
            if self.left > 0 {
                self.left -= 1;
                self.blanked += 1;
                *z = Complex32::new(0.0, 0.0);
            } else {
                *z = out;
            }
        }
    }

    pub fn reset(&mut self) {
        self.avg = 0.0;
        self.left = 0;
        self.delay = [Complex32::new(0.0, 0.0); NB_DELAY];
    }
}

const NR_FFT: usize = 512;
const NR_HOP: usize = NR_FFT / 2;

/// La riduzione del rumore sull'audio (ritardo: 512 campioni, circa 11 ms a 48 kHz).
pub struct NoiseReduction {
    fft: Arc<dyn Fft<f32>>,
    ifft: Arc<dyn Fft<f32>>,
    window: Vec<f32>,
    input: Vec<f32>,
    output: Vec<f32>,
    ready: Vec<f32>,
    spec: Vec<Complex32>,
    scratch: Vec<Complex32>,
    smooth: Vec<f32>,
    noise: Vec<f32>,
    oversub: f32,
    floor: f32,
    frames: u64,
}

impl NoiseReduction {
    /// `level` 0-100: quanto si toglie (sottrazione da 1 a 3 volte il rumore stimato, fondo da -6 a -20 dB).
    pub fn new(level: f32) -> Self {
        let l = level01(level);
        let mut planner = FftPlanner::new();
        // finestra radice di Hann, in analisi e in sintesi: con meta' sovrapposizione la somma ridà il segnale
        let window = (0..NR_FFT).map(|k| (std::f32::consts::PI * (k as f32 + 0.5) / NR_FFT as f32).sin()).collect();
        NoiseReduction {
            fft: planner.plan_fft_forward(NR_FFT),
            ifft: planner.plan_fft_inverse(NR_FFT),
            window,
            input: Vec::with_capacity(NR_FFT * 2),
            output: vec![0.0; NR_FFT],
            ready: Vec::new(),
            spec: vec![Complex32::new(0.0, 0.0); NR_FFT],
            scratch: vec![Complex32::new(0.0, 0.0); NR_FFT],
            smooth: vec![0.0; NR_FFT / 2 + 1],
            noise: vec![0.0; NR_FFT / 2 + 1],
            oversub: 1.0 + 2.0 * l,
            floor: 10f32.powf(-(6.0 + 14.0 * l) / 20.0),
            frames: 0,
        }
    }

    fn frame(&mut self) {
        for k in 0..NR_FFT {
            self.spec[k] = Complex32::new(self.input[k] * self.window[k], 0.0);
        }
        self.fft.process_with_scratch(&mut self.spec, &mut self.scratch);
        let first = self.frames == 0;
        for k in 0..=NR_FFT / 2 {
            let p = self.spec[k].norm_sqr();
            self.smooth[k] = if first { p } else { 0.7 * self.smooth[k] + 0.3 * p };
            let s = self.smooth[k];
            // il rumore segue i minimi: scende subito, sale piano (circa 1 dB al secondo)
            self.noise[k] = if first || s < self.noise[k] { s } else { self.noise[k] * 1.0012 + 1e-20 };
            let snr_gain = if s > 0.0 { 1.0 - self.oversub * self.noise[k] / s } else { 0.0 };
            let g = snr_gain.max(self.floor);
            self.spec[k] *= g;
            if k > 0 && k < NR_FFT / 2 {
                self.spec[NR_FFT - k] *= g;
            }
        }
        self.frames += 1;
        self.ifft.process_with_scratch(&mut self.spec, &mut self.scratch);
        let scale = 1.0 / NR_FFT as f32;
        for k in 0..NR_FFT {
            self.output[k] += self.spec[k].re * scale * self.window[k];
        }
        self.ready.extend_from_slice(&self.output[..NR_HOP]);
        self.output.copy_within(NR_HOP.., 0);
        for v in &mut self.output[NR_FFT - NR_HOP..] {
            *v = 0.0;
        }
        self.input.drain(..NR_HOP);
    }

    /// Ripulisce `buf` sul posto (l'uscita e' ritardata di [`NR_FFT`] campioni, la lunghezza resta la stessa).
    pub fn process(&mut self, buf: &mut [f32]) {
        if self.ready.is_empty() && self.frames == 0 && self.input.is_empty() {
            // all'avvio l'uscita parte con il ritardo della finestra: cosi' c'e' sempre audio pronto, qualunque sia la misura dei blocchi
            self.ready.resize(NR_FFT, 0.0);
        }
        self.input.extend_from_slice(buf);
        while self.input.len() >= NR_FFT {
            self.frame();
        }
        let n = buf.len().min(self.ready.len());
        buf[..n].copy_from_slice(&self.ready[..n]);
        for v in &mut buf[n..] {
            *v = 0.0;
        }
        self.ready.drain(..n);
    }
}

/// Il notch a biquadrato (taglia `freq_hz` con larghezza `width_hz` a -3 dB).
#[derive(Clone, Copy, Debug)]
pub struct Notch {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl Notch {
    pub fn new(freq_hz: f32, width_hz: f32, rate: f32) -> Self {
        let f0 = freq_hz.clamp(10.0, rate * 0.45);
        let bw = width_hz.clamp(5.0, rate * 0.2);
        let w0 = 2.0 * std::f32::consts::PI * f0 / rate;
        let q = f0 / bw;
        let alpha = w0.sin() / (2.0 * q);
        let a0 = 1.0 + alpha;
        let c = -2.0 * w0.cos();
        Notch { b0: 1.0 / a0, b1: c / a0, b2: 1.0 / a0, a1: c / a0, a2: (1.0 - alpha) / a0, x1: 0.0, x2: 0.0, y1: 0.0, y2: 0.0 }
    }

    pub fn process(&mut self, buf: &mut [f32]) {
        for x in buf.iter_mut() {
            let y = self.b0 * *x + self.b1 * self.x1 + self.b2 * self.x2 - self.a1 * self.y1 - self.a2 * self.y2;
            self.x2 = self.x1;
            self.x1 = *x;
            self.y2 = self.y1;
            self.y1 = if y.is_finite() { y } else { 0.0 };
            *x = self.y1;
        }
    }
}

const ANF_TAPS: usize = 32;
const ANF_DELAY: usize = 24;

/// Il notch automatico: un predittore adattivo (NLMS) impara la parte del segnale che si ripete (i fischi) e la toglie; la voce e il
/// rumore, che non si ripetono a quel ritardo, restano.
pub struct AutoNotch {
    w: [f32; ANF_TAPS],
    hist: Vec<f32>,
    pos: usize,
    mu: f32,
    leak: f32,
}

impl AutoNotch {
    /// `level` 0-100: velocita' di adattamento.
    pub fn new(level: f32) -> Self {
        let l = level01(level);
        AutoNotch { w: [0.0; ANF_TAPS], hist: vec![0.0; ANF_TAPS + ANF_DELAY], pos: 0, mu: 0.002 + 0.018 * l, leak: 0.9999 }
    }

    pub fn process(&mut self, buf: &mut [f32]) {
        let len = self.hist.len();
        for x in buf.iter_mut() {
            // ingresso del predittore: i campioni da ANF_DELAY a ANF_DELAY+TAPS fa
            let mut pred = 0.0f32;
            let mut energy = 1e-9f32;
            for (k, w) in self.w.iter().enumerate() {
                let v = self.hist[(self.pos + len - ANF_DELAY - k) % len];
                pred += w * v;
                energy += v * v;
            }
            let e = *x - pred;
            let step = self.mu * e / energy;
            for (k, w) in self.w.iter_mut().enumerate() {
                let v = self.hist[(self.pos + len - ANF_DELAY - k) % len];
                *w = *w * self.leak + step * v;
                if !w.is_finite() {
                    *w = 0.0;
                }
            }
            self.pos = (self.pos + 1) % len;
            self.hist[self.pos] = *x;
            *x = if e.is_finite() { e } else { 0.0 };
        }
    }
}

/// La pulizia dell'audio in uso nella catena.
pub(crate) struct AudioClean {
    pub nr: Option<NoiseReduction>,
    pub notch: Option<Notch>,
    pub anf: Option<AutoNotch>,
}

impl AudioClean {
    pub fn new(cfg: &CleanConfig, rate: f32) -> Option<AudioClean> {
        let nr = cfg.nr.map(NoiseReduction::new);
        let (notch, anf) = match cfg.notch {
            Some(NotchMode::Manual { freq_hz, width_hz }) => (Some(Notch::new(freq_hz, width_hz, rate)), None),
            Some(NotchMode::Auto { level }) => (None, Some(AutoNotch::new(level))),
            None => (None, None),
        };
        (nr.is_some() || notch.is_some() || anf.is_some()).then_some(AudioClean { nr, notch, anf })
    }

    pub fn process(&mut self, buf: &mut [f32]) {
        if let Some(n) = &mut self.notch {
            n.process(buf);
        }
        if let Some(a) = &mut self.anf {
            a.process(buf);
        }
        if let Some(nr) = &mut self.nr {
            nr.process(buf);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(f: f32, n: usize, amp: f32) -> Vec<f32> {
        (0..n).map(|k| amp * (2.0 * std::f32::consts::PI * f * k as f32 / 48_000.0).sin()).collect()
    }

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
    }

    #[test]
    fn the_notch_cuts_its_frequency_and_leaves_the_rest() {
        let mut n = Notch::new(1_000.0, 50.0, 48_000.0);
        let mut x = tone(1_000.0, 48_000, 1.0);
        n.process(&mut x);
        assert!(rms(&x[24_000..]) < 0.02, "tono tagliato: {}", rms(&x[24_000..]));
        let mut n = Notch::new(1_000.0, 50.0, 48_000.0);
        let mut y = tone(1_500.0, 48_000, 1.0);
        n.process(&mut y);
        let r = rms(&y[24_000..]) / std::f32::consts::FRAC_1_SQRT_2;
        assert!((r - 1.0).abs() < 0.05, "tono a 1500 Hz intatto: {r}");
    }

    #[test]
    fn the_auto_notch_learns_a_whistle() {
        let mut a = AutoNotch::new(50.0);
        let mut x = tone(800.0, 96_000, 0.5);
        a.process(&mut x);
        assert!(rms(&x[72_000..]) < 0.5 * std::f32::consts::FRAC_1_SQRT_2 * 0.2, "fischio ridotto di oltre 14 dB: {}", rms(&x[72_000..]));
    }

    fn noise(n: usize, rms: f32, seed: u64) -> Vec<f32> {
        let mut s = seed;
        (0..n)
            .map(|_| {
                let mut acc = 0.0f32;
                for _ in 0..12 {
                    s = s.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
                    acc += (s >> 40) as f32 / (1u64 << 24) as f32;
                }
                (acc - 6.0) * rms
            })
            .collect()
    }

    #[test]
    fn noise_reduction_lowers_the_hiss_and_keeps_a_signal_that_starts() {
        // 1 s di solo rumore, poi un tono forte: il rumore scende, il tono resta
        let mut x = noise(96_000, 0.05, 7);
        let t = tone(1_000.0, 48_000, 0.5);
        for (a, b) in x[48_000..].iter_mut().zip(&t) {
            *a += b;
        }
        let before_noise = rms(&x[24_000..48_000]);
        let mut nr = NoiseReduction::new(50.0);
        for chunk in x.chunks_mut(1_000) {
            nr.process(chunk);
        }
        assert_eq!(x.len(), 96_000);
        // l'uscita e' ritardata di 512 campioni
        let after_noise = rms(&x[24_512..48_000]);
        assert!(after_noise < before_noise * 0.6, "fruscio ridotto di oltre 4 dB: {before_noise} -> {after_noise}");
        let r = rms(&x[60_000..72_000]) / (0.5 * std::f32::consts::FRAC_1_SQRT_2);
        assert!(r > 0.8 && r < 1.15, "tono conservato: {r}");
    }

    #[test]
    fn the_blanker_zeroes_impulses_only() {
        let mut nb = NoiseBlanker::new(50.0, 2_400_000.0);
        let mut x: Vec<Complex32> = (0..240_000).map(|k| Complex32::from_polar(0.1, k as f32 * 0.01)).collect();
        for k in (10_000..240_000).step_by(24_000) {
            x[k] = Complex32::new(5.0, 0.0);
        }
        nb.process(&mut x);
        assert!(x.iter().all(|z| z.norm() < 0.2), "nessun impulso resta");
        let blanked = nb.blanked() as usize;
        assert!(blanked > 0 && blanked < 240_000 / 50, "azzerati pochi campioni: {blanked}");
    }
}
