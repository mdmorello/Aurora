//! Elaborazione del segnale: filtri, oscillatore, demodulatori, AGC e la catena che li mette in fila.

pub mod agc;
pub mod chain;
pub mod demod;
pub mod fir;
pub mod nco;

pub use agc::AgcMode;
pub use chain::{AUDIO_RATE, ChainConfig, ChainError, RxChain};
pub use demod::{Mode, Passband};
