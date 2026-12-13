//! Riconoscimento del codice VIS (leader a 1900 Hz, bit di partenza a 1200 Hz, 8 bit da 30 ms a 1100/1300 Hz, bit di arresto), sul
//! modello di `visfskid.cpp` di QSSTV (Johan Maes ON4QZ, GPL): medie di 1 ms, mediane per tratto, scarto di sintonia dal leader.
//! Anche il VIS esteso di MMSSTV (MP73): 16 bit da 30 ms, il primo byte 0x23, il secondo il codice del modo, senza parita'.

use std::collections::VecDeque;

use crate::modes::{SstvMode, VIS_EXT_MARK};

/// Campioni (a 12 kHz) in una media.
const BIN: usize = 12;
/// Millisecondi tenuti: leader + VIS esteso (540 ms) + margine.
const KEEP: usize = 900;
/// Scarto di sintonia massimo accettato.
pub const MAX_OFFSET_HZ: f32 = 250.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VisHit {
    pub mode: SstvMode,
    /// Indice assoluto (campioni demodulati) della fine del bit di arresto.
    pub end_sample: u64,
    /// Scarto di sintonia stimato dal leader (Hz).
    pub offset_hz: f32,
}

pub struct VisDetector {
    bins: VecDeque<f32>,
    acc: f32,
    acc_n: usize,
    /// Numero di medie complete ricevute.
    count: u64,
    /// Candidato migliore in attesa di conferma: (errore, colpo, medie trascorse).
    pending: Option<(f32, VisHit, u32)>,
    /// Centro atteso del leader (1900 + correzione manuale).
    expected_leader: f32,
}

fn median(values: &mut [f32]) -> f32 {
    values.sort_by(|a, b| a.total_cmp(b));
    values[values.len() / 2]
}

impl VisDetector {
    pub fn new(manual_offset_hz: f32) -> VisDetector {
        VisDetector { bins: VecDeque::with_capacity(KEEP), acc: 0.0, acc_n: 0, count: 0, pending: None, expected_leader: 1900.0 + manual_offset_hz }
    }

    pub fn set_manual_offset(&mut self, hz: f32) {
        self.expected_leader = 1900.0 + hz;
    }

    pub fn reset(&mut self) {
        self.bins.clear();
        self.pending = None;
    }

    /// Aggiunge le frequenze demodulate; `first_index` e' l'indice assoluto del primo valore. Ritorna un VIS riconosciuto.
    pub fn push(&mut self, freqs: &[f32], first_index: u64) -> Option<VisHit> {
        let mut found = None;
        for (k, &f) in freqs.iter().enumerate() {
            self.acc += f;
            self.acc_n += 1;
            if self.acc_n < BIN {
                continue;
            }
            let mean = self.acc / BIN as f32;
            self.acc = 0.0;
            self.acc_n = 0;
            self.count += 1;
            if self.bins.len() == KEEP {
                self.bins.pop_front();
            }
            self.bins.push_back(mean);
            let end_sample = first_index + k as u64 + 1;
            if let Some((err, hit)) = self.test() {
                let hit = VisHit { end_sample, ..hit };
                match self.pending {
                    Some((best, _, _)) if best <= err => {}
                    _ => self.pending = Some((err, hit, 0)),
                }
            }
            if let Some((err, hit, age)) = self.pending {
                // si aspetta una dozzina di millisecondi: l'allineamento con l'errore piu' piccolo vince
                if age >= 12 {
                    self.pending = None;
                    found = Some(hit);
                } else {
                    self.pending = Some((err, hit, age + 1));
                }
            }
        }
        found
    }

    /// Il VIS che finisce adesso, se c'e': (errore, colpo senza posizione). Si prova prima quello esteso a 16 bit (piu' lungo: il
    /// suo primo byte 0x23 ha parita' dispari e non passa mai per un VIS a 8 bit).
    fn test(&self) -> Option<(f32, VisHit)> {
        self.test_bits(16).or_else(|| self.test_bits(8))
    }

    /// Un VIS di `bits` bit di dati che finisce con l'ultima media.
    fn test_bits(&self, bits: usize) -> Option<(f32, VisHit)> {
        // millisecondi dall'inizio del bit di partenza alla fine del bit di arresto
        let span = 30 * (bits + 2);
        if self.bins.len() < span + 260 {
            return None;
        }
        let base = self.bins.len() - span;
        let get = |from: isize, to: isize| -> Vec<f32> { (from..to).filter_map(|i| self.bins.get((base as isize + i) as usize)).copied().collect() };
        let mut leader = get(-250, -15);
        let lead = median(&mut leader);
        let offset = lead - 1900.0;
        if (lead - self.expected_leader).abs() > MAX_OFFSET_HZ {
            return None;
        }
        let near = leader.iter().filter(|&&f| (f - lead).abs() < 80.0).count();
        if near * 10 < leader.len() * 6 {
            return None;
        }
        let mut err = 0.0;
        let tone = |from: usize, to: usize| -> f32 {
            let mut w = get(from as isize, to as isize);
            median(&mut w) - offset
        };
        for (from, to) in [(5, 25), (span - 25, span - 5)] {
            let f = tone(from, to);
            if (f - 1200.0).abs() > 70.0 {
                return None;
            }
            err += (f - 1200.0).abs();
        }
        let mut code = 0u16;
        for bit in 0..bits {
            let from = 35 + 30 * bit;
            let f = tone(from, from + 20);
            let (one, zero) = ((f - 1100.0).abs(), (f - 1300.0).abs());
            if one.min(zero) > 80.0 {
                return None;
            }
            err += one.min(zero);
            if one < zero {
                code |= 1 << bit;
            }
        }
        let mode = if bits == 16 {
            if code & 0xff != u16::from(VIS_EXT_MARK) {
                return None;
            }
            SstvMode::from_vis(code).filter(|m| m.spec().extended_vis())?
        } else {
            if !code.count_ones().is_multiple_of(2) {
                return None;
            }
            SstvMode::from_vis(code & 0x7f)?
        };
        // errore medio per bit, cosi' i due formati si confrontano
        Some((err / (bits + 2) as f32, VisHit { mode, end_sample: 0, offset_hz: offset }))
    }
}
