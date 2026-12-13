//! Ricevitore SDR di Aurora per le chiavette RTL-SDR.
//!
//! - [`source`]: il tratto [`IqSource`] comune alla chiavetta vera ([`rtl`]) e alle sorgenti finte ([`fake`]: generatore
//!   sintetico e file IQ), cosi' tutto si prova senza hardware;
//! - [`dsp`]: mixer, decimazione 2,4 Msps -> 48 kHz con filtri che conservano lo stato, demodulatori USB/LSB/AM/FM, AGC;
//! - [`worker`]: il thread di ricezione, che apre la chiavetta, gestisce lo scollegamento a caldo e consegna l'audio a 48 kHz
//!   nella stessa forma dell'ingresso TCI (`Fn(&[f32], u32)`).
//!
//! Lo usa l'ingresso «RTL-SDR» di Aurora (`aurora/src/sdr_input.rs`).

pub mod calib;
pub mod dsp;
pub mod fake;
pub mod record;
pub mod rtl;
pub mod source;
pub mod tcp;
pub mod worker;

/// Il campione IQ complesso usato da sorgenti e catena.
pub use num_complex::Complex32;
pub use dsp::{AUDIO_RATE, AgcMode, ChainConfig, CleanConfig, Mode, NotchMode, Passband, RxChain, WIDE_RATE, wide_fm_supported};

/// Il pilota della chiavetta usato (nome e versione), per lo stato e i rapporti.
pub const DRIVER: &str = "rtlsdr-nusb 0.3.1";
pub use source::{
    DeviceEntry, DeviceSelector, DirectMode, Gain, IqSource, SdrError, SourceFactory, SourceInfo, Tuning, cu8_to_f32, f32_to_cu8,
};
pub use worker::{AudioSink, CLIP_AT, IqTap, RxCommand, RxConfig, RxHandle, RxStats, RxStatus, StatusSink, iq_level, start};
