//! Oscillatore numerico e mixer: sposta in frequenza un segnale complesso.
//!
//! Il fasore si aggiorna con una moltiplicazione per campione; ogni [`RENORM_EVERY`] campioni (contati dall'inizio, non per blocco,
//! cosi' il risultato non dipende dalla dimensione dei blocchi) si riporta a modulo 1, altrimenti l'ampiezza deriverebbe.

use num_complex::Complex32;

/// Ogni quanti campioni il fasore si riporta a modulo 1.
pub const RENORM_EVERY: u32 = 512;

pub struct Nco {
    phasor: Complex32,
    step: Complex32,
    count: u32,
    freq_hz: f64,
    rate: f64,
}

impl Nco {
    /// Oscillatore a `freq_hz` (positiva o negativa) alla frequenza di campionamento `rate`.
    pub fn new(freq_hz: f64, rate: f64) -> Self {
        let mut n = Nco {
            phasor: Complex32::new(1.0, 0.0),
            step: Complex32::new(1.0, 0.0),
            count: 0,
            freq_hz: 0.0,
            rate: rate.max(1.0),
        };
        n.set_freq(freq_hz);
        n
    }

    /// Cambia frequenza senza salti di fase.
    pub fn set_freq(&mut self, freq_hz: f64) {
        self.freq_hz = freq_hz;
        let w = 2.0 * std::f64::consts::PI * freq_hz / self.rate;
        self.step = Complex32::new(w.cos() as f32, w.sin() as f32);
    }

    pub fn freq(&self) -> f64 {
        self.freq_hz
    }

    #[inline]
    fn advance(&mut self) -> Complex32 {
        let p = self.phasor;
        self.phasor *= self.step;
        self.count += 1;
        if self.count >= RENORM_EVERY {
            self.count = 0;
            let m = self.phasor.norm();
            if m > 0.0 {
                self.phasor /= m;
            } else {
                self.phasor = Complex32::new(1.0, 0.0);
            }
        }
        p
    }

    /// Moltiplica ogni campione per l'oscillatore (sposta lo spettro di `freq_hz`).
    pub fn mix(&mut self, input: &[Complex32], out: &mut Vec<Complex32>) {
        out.reserve(input.len());
        for &x in input {
            let p = self.advance();
            out.push(x * p);
        }
    }

    /// Come [`Nco::mix`] ma sul posto.
    pub fn mix_in_place(&mut self, buf: &mut [Complex32]) {
        for x in buf.iter_mut() {
            let p = self.advance();
            *x *= p;
        }
    }

    /// Il prossimo valore dell'oscillatore.
    pub fn next_value(&mut self) -> Complex32 {
        self.advance()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ampiezza_stabile_dopo_molti_campioni() {
        let mut n = Nco::new(123_456.7, 2_400_000.0);
        let mut last = Complex32::new(1.0, 0.0);
        for _ in 0..24_000_000u32 {
            last = n.next_value();
        }
        assert!((last.norm() - 1.0).abs() < 1e-4, "modulo {}", last.norm());
    }

    #[test]
    fn frequenza_giusta() {
        let rate = 48_000.0;
        let mut n = Nco::new(1_000.0, rate);
        let v: Vec<Complex32> = (0..48_000).map(|_| n.next_value()).collect();
        // dopo un secondo a 1000 Hz il fasore e' tornato al punto di partenza (mille giri)
        let after = n.next_value();
        assert!((after - Complex32::new(1.0, 0.0)).norm() < 1e-2, "{after}");
        // la fase avanza di 2*pi*1000/48000 per campione
        let d = (v[1] * v[0].conj()).arg();
        assert!((f64::from(d) - 2.0 * std::f64::consts::PI * 1000.0 / rate).abs() < 1e-5);
    }
}
