//! Filtri FIR con lo stato conservato tra un blocco e l'altro.
//!
//! Il risultato non dipende da come l'ingresso e' spezzato: blocchi da 1, da 7 o tutto in un colpo danno gli stessi campioni
//! (stesse finestre, stesse somme nello stesso ordine). Il filtro decimante calcola solo le uscite che servono (una ogni `decim`).

use num_complex::Complex32;

/// Funzione di Bessel modificata di ordine zero (serie), per la finestra di Kaiser.
fn bessel_i0(x: f64) -> f64 {
    let mut sum = 1.0;
    let mut term = 1.0;
    let half = x / 2.0;
    for k in 1..64 {
        term *= half / k as f64;
        let t2 = term * term;
        sum += t2;
        if t2 < sum * 1e-17 {
            break;
        }
    }
    sum
}

/// Passa-basso a finestra di Kaiser. Frequenze in Hz alla frequenza di campionamento `rate`: banda passante fino a `pass_hz`,
/// attenuata (di `atten_db`) da `stop_hz` in su. Guadagno 1 in continua. Numero di coefficienti dispari (filtro simmetrico).
pub fn kaiser_lowpass(rate: f64, pass_hz: f64, stop_hz: f64, atten_db: f64) -> Vec<f32> {
    let transition = ((stop_hz - pass_hz) / rate).max(1e-4);
    let cutoff = (pass_hz + stop_hz) / 2.0 / rate;
    let n = ((atten_db - 7.95) / (14.36 * transition)).ceil().max(3.0) as usize;
    let n = n | 1;
    let beta = if atten_db > 50.0 {
        0.1102 * (atten_db - 8.7)
    } else if atten_db >= 21.0 {
        0.5842 * (atten_db - 21.0).powf(0.4) + 0.07886 * (atten_db - 21.0)
    } else {
        0.0
    };
    let mid = (n - 1) as f64 / 2.0;
    let denom = bessel_i0(beta);
    let mut taps: Vec<f64> = (0..n)
        .map(|i| {
            let x = i as f64 - mid;
            let sinc = if x == 0.0 {
                2.0 * cutoff
            } else {
                (2.0 * std::f64::consts::PI * cutoff * x).sin() / (std::f64::consts::PI * x)
            };
            let r = x / mid;
            let w = bessel_i0(beta * (1.0 - r * r).max(0.0).sqrt()) / denom;
            sinc * w
        })
        .collect();
    let sum: f64 = taps.iter().sum();
    if sum.abs() > 0.0 {
        for t in &mut taps {
            *t /= sum;
        }
    }
    taps.into_iter().map(|t| t as f32).collect()
}

/// Prodotto scalare con otto accumulatori: il compilatore lo porta su istruzioni vettoriali.
#[inline]
fn dot(a: &[f32], b: &[f32]) -> f32 {
    let n = a.len().min(b.len());
    let (a, b) = (&a[..n], &b[..n]);
    let mut acc = [0.0f32; 8];
    let chunks = n / 8;
    for c in 0..chunks {
        let (x, y) = (&a[c * 8..c * 8 + 8], &b[c * 8..c * 8 + 8]);
        for k in 0..8 {
            acc[k] += x[k] * y[k];
        }
    }
    let mut tail = 0.0f32;
    for k in chunks * 8..n {
        tail += a[k] * b[k];
    }
    ((acc[0] + acc[4]) + (acc[1] + acc[5])) + ((acc[2] + acc[6]) + (acc[3] + acc[7])) + tail
}

/// FIR a coefficienti reali su un segnale complesso, con decimazione (1 = nessuna).
///
/// Parti reale e immaginaria stanno in due vettori separati, cosi' ogni uscita sono due prodotti scalari contigui.
pub struct FirDecimator {
    /// Coefficienti in ordine inverso: la finestra si moltiplica in avanti.
    taps: Vec<f32>,
    decim: usize,
    re: Vec<f32>,
    im: Vec<f32>,
    /// Inizio della prossima finestra dentro `re`/`im`.
    pos: usize,
}

impl FirDecimator {
    /// `taps` non vuoti, `decim` >= 1 (valori fuori misura vengono portati al minimo).
    pub fn new(taps: &[f32], decim: usize) -> Self {
        let taps: Vec<f32> = if taps.is_empty() {
            vec![1.0]
        } else {
            taps.iter().rev().copied().collect()
        };
        let hist = taps.len() - 1;
        FirDecimator {
            taps,
            decim: decim.max(1),
            re: vec![0.0; hist],
            im: vec![0.0; hist],
            pos: 0,
        }
    }

    pub fn decim(&self) -> usize {
        self.decim
    }

    pub fn len(&self) -> usize {
        self.taps.len()
    }

    pub fn is_empty(&self) -> bool {
        self.taps.is_empty()
    }

    /// Azzera la memoria del filtro (dopo un cambio di frequenza, per non trascinare il segnale di prima).
    pub fn reset(&mut self) {
        let hist = self.taps.len() - 1;
        self.re.clear();
        self.im.clear();
        self.re.resize(hist, 0.0);
        self.im.resize(hist, 0.0);
        self.pos = 0;
    }

    /// Filtra `input` e aggiunge le uscite in fondo a `out`.
    pub fn process(&mut self, input: &[Complex32], out: &mut Vec<Complex32>) {
        self.re.extend(input.iter().map(|c| c.re));
        self.im.extend(input.iter().map(|c| c.im));
        let n = self.taps.len();
        while self.pos + n <= self.re.len() {
            let r = dot(&self.taps, &self.re[self.pos..self.pos + n]);
            let i = dot(&self.taps, &self.im[self.pos..self.pos + n]);
            out.push(Complex32::new(r, i));
            self.pos += self.decim;
        }
        let consumed = self.pos.min(self.re.len());
        self.re.drain(..consumed);
        self.im.drain(..consumed);
        self.pos -= consumed;
    }
}

/// FIR a coefficienti reali su un segnale reale, con decimazione (serve per esempio a portare l'audio da 48 a 12 kHz).
pub struct RealFirDecimator {
    taps: Vec<f32>,
    decim: usize,
    buf: Vec<f32>,
    pos: usize,
}

impl RealFirDecimator {
    pub fn new(taps: &[f32], decim: usize) -> Self {
        let taps: Vec<f32> = if taps.is_empty() {
            vec![1.0]
        } else {
            taps.iter().rev().copied().collect()
        };
        let hist = taps.len() - 1;
        RealFirDecimator {
            taps,
            decim: decim.max(1),
            buf: vec![0.0; hist],
            pos: 0,
        }
    }

    pub fn process(&mut self, input: &[f32], out: &mut Vec<f32>) {
        self.buf.extend_from_slice(input);
        let n = self.taps.len();
        while self.pos + n <= self.buf.len() {
            out.push(dot(&self.taps, &self.buf[self.pos..self.pos + n]));
            self.pos += self.decim;
        }
        let consumed = self.pos.min(self.buf.len());
        self.buf.drain(..consumed);
        self.pos -= consumed;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn signal(n: usize) -> Vec<Complex32> {
        (0..n)
            .map(|k| {
                Complex32::new(
                    ((k as f32) * 0.013).sin() + 0.3 * ((k as f32) * 0.31).cos(),
                    ((k as f32) * 0.021).cos(),
                )
            })
            .collect()
    }

    #[test]
    fn a_pezzi_uguale_a_tutto_in_un_colpo() {
        let taps = kaiser_lowpass(2_400_000.0, 12_000.0, 216_000.0, 70.0);
        let x = signal(20_011);
        for decim in [1usize, 5, 10] {
            let mut whole = Vec::new();
            FirDecimator::new(&taps, decim).process(&x, &mut whole);
            for size in [1usize, 7, 64, 333, 4096] {
                let mut f = FirDecimator::new(&taps, decim);
                let mut parts = Vec::new();
                for chunk in x.chunks(size) {
                    f.process(chunk, &mut parts);
                }
                assert_eq!(whole.len(), parts.len(), "decim {decim}, blocchi da {size}");
                let err = whole
                    .iter()
                    .zip(&parts)
                    .map(|(a, b)| (a - b).norm())
                    .fold(0.0f32, f32::max);
                assert!(err < 1e-5, "decim {decim}, blocchi da {size}: errore {err}");
            }
            // nessuna uscita persa: una ogni `decim` ingressi
            assert_eq!(whole.len(), x.len().div_ceil(decim));
        }
    }

    #[test]
    fn passa_basso_guadagno_e_attenuazione() {
        let rate = 240_000.0;
        let taps = kaiser_lowpass(rate, 12_000.0, 36_000.0, 70.0);
        let response = |f: f64| {
            let (mut re, mut im) = (0.0f64, 0.0f64);
            for (k, &t) in taps.iter().enumerate() {
                let ph = -2.0 * std::f64::consts::PI * f * k as f64 / rate;
                re += f64::from(t) * ph.cos();
                im += f64::from(t) * ph.sin();
            }
            (re * re + im * im).sqrt()
        };
        assert!((response(0.0) - 1.0).abs() < 1e-3);
        assert!((response(10_000.0) - 1.0).abs() < 0.01);
        assert!(20.0 * response(40_000.0).log10() < -65.0);
    }

    #[test]
    fn reale_a_pezzi_uguale() {
        let taps = kaiser_lowpass(48_000.0, 4_500.0, 6_000.0, 70.0);
        let x: Vec<f32> = (0..9_999).map(|k| ((k as f32) * 0.05).sin()).collect();
        let mut whole = Vec::new();
        RealFirDecimator::new(&taps, 4).process(&x, &mut whole);
        let mut f = RealFirDecimator::new(&taps, 4);
        let mut parts = Vec::new();
        for c in x.chunks(37) {
            f.process(c, &mut parts);
        }
        assert_eq!(whole, parts);
    }
}
