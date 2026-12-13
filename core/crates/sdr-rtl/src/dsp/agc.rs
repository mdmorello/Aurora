//! Controllo automatico del volume dell'audio demodulato.
//!
//! Per i modi digitali (FT8 e simili) si tiene spento o lento: un AGC veloce "pompa" e cambia il livello dentro il periodo,
//! cosa che al decodificatore non piace. Spento vale un guadagno fisso.

/// Come si regola il volume.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AgcMode {
    /// Guadagno fisso (in dB): adatto ai modi digitali.
    Off { gain_db: f32 },
    /// Automatico: sale in `attack_ms` quando il segnale cresce, scende in `decay_ms` quando cala.
    On { attack_ms: f32, decay_ms: f32 },
}

impl AgcMode {
    /// AGC lento, buono per la fonia e innocuo per i modi digitali.
    pub const SLOW: AgcMode = AgcMode::On {
        attack_ms: 20.0,
        decay_ms: 3_000.0,
    };
}

impl Default for AgcMode {
    fn default() -> Self {
        AgcMode::Off { gain_db: 0.0 }
    }
}

/// Livello d'uscita cercato dall'AGC (picco del segnale), lasciando margine prima di 1.0.
const TARGET: f32 = 0.3;
/// Guadagno massimo dell'AGC (dB): sul solo rumore non si alza oltre.
const MAX_GAIN_DB: f32 = 60.0;

pub struct Agc {
    mode: AgcMode,
    rate: f32,
    attack: f32,
    decay: f32,
    env: f32,
    fixed: f32,
    max_gain: f32,
}

impl Agc {
    pub fn new(mode: AgcMode, rate: f32) -> Self {
        let mut a = Agc {
            mode,
            rate: rate.max(1.0),
            attack: 1.0,
            decay: 1.0,
            env: 0.0,
            fixed: 1.0,
            max_gain: 10f32.powf(MAX_GAIN_DB / 20.0),
        };
        a.set_mode(mode);
        a
    }

    pub fn mode(&self) -> AgcMode {
        self.mode
    }

    pub fn set_mode(&mut self, mode: AgcMode) {
        self.mode = mode;
        match mode {
            AgcMode::Off { gain_db } => self.fixed = 10f32.powf(gain_db.clamp(-60.0, 80.0) / 20.0),
            AgcMode::On {
                attack_ms,
                decay_ms,
            } => {
                let coeff = |ms: f32| 1.0 - (-1.0 / (ms.max(0.1) * 1e-3 * self.rate)).exp();
                self.attack = coeff(attack_ms);
                self.decay = coeff(decay_ms);
            }
        }
    }

    /// Applica il volume sul posto; l'uscita resta tra -1 e 1.
    pub fn process(&mut self, buf: &mut [f32]) {
        match self.mode {
            AgcMode::Off { .. } => {
                for x in buf.iter_mut() {
                    *x = (*x * self.fixed).clamp(-1.0, 1.0);
                }
            }
            AgcMode::On { .. } => {
                for x in buf.iter_mut() {
                    let m = x.abs();
                    let k = if m > self.env {
                        self.attack
                    } else {
                        self.decay
                    };
                    self.env += k * (m - self.env);
                    let gain = (TARGET / self.env.max(1e-9)).min(self.max_gain);
                    *x = (*x * gain).clamp(-1.0, 1.0);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn porta_il_livello_al_valore_cercato() {
        let rate = 48_000.0;
        let mut agc = Agc::new(AgcMode::SLOW, rate);
        let mut buf: Vec<f32> = (0..rate as usize * 3)
            .map(|k| 0.01 * ((k as f32) * 0.1).sin())
            .collect();
        agc.process(&mut buf);
        let peak = buf[buf.len() - 4_800..]
            .iter()
            .fold(0.0f32, |m, x| m.max(x.abs()));
        assert!((peak - TARGET).abs() < 0.1 * TARGET, "picco {peak}");
    }

    #[test]
    fn spento_e_un_guadagno_fisso() {
        let mut agc = Agc::new(AgcMode::Off { gain_db: 6.0 }, 48_000.0);
        let mut buf = vec![0.1f32, -0.2];
        agc.process(&mut buf);
        assert!((buf[0] - 0.1995).abs() < 1e-3 && (buf[1] + 0.399).abs() < 1e-3);
    }
}
