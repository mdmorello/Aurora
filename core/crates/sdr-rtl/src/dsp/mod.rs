//! Elaborazione del segnale: filtri, oscillatore, demodulatori, AGC e la catena che li mette in fila.

pub mod agc;
pub mod chain;
pub mod clean;
pub mod demod;
pub mod fir;
pub mod nco;

pub use agc::AgcMode;
pub use clean::{CleanConfig, NotchMode};
pub use chain::{AUDIO_RATE, ChainConfig, ChainError, RxChain, WIDE_KEEP_HZ, WIDE_RATE, wide_fm_supported};
pub use demod::{Deemphasis, Mode, Passband};
