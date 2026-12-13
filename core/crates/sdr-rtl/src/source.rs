//! Il tratto comune delle sorgenti IQ: la chiavetta vera, un file registrato o un generatore sintetico.
//!
//! Tutto passa da qui, cosi' la catena e il thread di ricezione si provano senza chiavetta.

use std::time::Duration;

use num_complex::Complex32;

/// Un byte del formato cu8 (`rtl_sdr`, `rtl_tcp`, le registrazioni) come valore tra -1 e 1.
pub fn cu8_to_f32(b: u8) -> f32 {
    (f32::from(b) - 127.5) / 127.5
}

/// Il contrario di [`cu8_to_f32`] (arrotondato, tenuto tra 0 e 255).
pub fn f32_to_cu8(x: f32) -> u8 {
    if x.is_finite() { (x * 127.5 + 127.5).round().clamp(0.0, 255.0) as u8 } else { 128 }
}

/// Errori delle sorgenti IQ.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SdrError {
    /// Nessuna chiavetta trovata (o non quella scelta).
    NotFound,
    /// La chiavetta e' stata staccata.
    Disconnected,
    /// Chiavetta gia' in uso (da un altro programma o da un'altra apertura).
    Busy,
    /// Sintonizzatore o funzione non supportati.
    Unsupported(String),
    /// Impostazione non valida (frequenza fuori gamma, guadagno, ppm...).
    InvalidConfig(String),
    /// Lettura di un file o altro errore di ingresso/uscita.
    Io(String),
    /// Qualunque altro errore del pilota.
    Other(String),
}

impl std::fmt::Display for SdrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SdrError::NotFound => f.write_str("nessuna chiavetta SDR trovata"),
            SdrError::Disconnected => f.write_str("chiavetta SDR scollegata"),
            SdrError::Busy => f.write_str("chiavetta SDR gia' in uso"),
            SdrError::Unsupported(s) => write!(f, "non supportato: {s}"),
            SdrError::InvalidConfig(s) => write!(f, "impostazione non valida: {s}"),
            SdrError::Io(s) => write!(f, "errore di lettura: {s}"),
            SdrError::Other(s) => write!(f, "errore della chiavetta: {s}"),
        }
    }
}

impl std::error::Error for SdrError {}

/// Guadagno della chiavetta.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Gain {
    /// Automatico del sintonizzatore.
    #[default]
    Auto,
    /// Manuale, in dB (0 - 52,5 sul R820T).
    Manual(f32),
}

/// Campionamento diretto (onde corte sulle chiavette senza convertitore HF).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DirectMode {
    /// Come conviene: V3 e compatibili sul ramo Q sotto i 28,8 MHz, V4 mai (ha il convertitore HF).
    #[default]
    Auto,
    /// Sempre il ramo I sotto i 28,8 MHz (chiavette modificate o cablate sull'ingresso I).
    I,
    /// Sempre il ramo Q sotto i 28,8 MHz.
    Q,
    /// Mai: solo il sintonizzatore (sotto circa 24 MHz una V3 allora non riceve).
    Off,
}

/// Le impostazioni dell'hardware.
#[derive(Clone, Debug, PartialEq)]
pub struct Tuning {
    /// Frequenza centrale dell'IQ (Hz).
    pub center_hz: u64,
    pub sample_rate: u32,
    pub gain: Gain,
    /// Correzione dell'oscillatore in parti per milione.
    pub ppm: i32,
    /// Alimentazione sul connettore d'antenna (per preamplificatori e convertitori).
    pub bias_tee: bool,
    pub direct: DirectMode,
}

impl Default for Tuning {
    fn default() -> Self {
        Tuning {
            center_hz: 14_124_000,
            sample_rate: 2_400_000,
            gain: Gain::Auto,
            ppm: 0,
            bias_tee: false,
            direct: DirectMode::Auto,
        }
    }
}

/// Come la sorgente riceve: utile a chi mostra lo stato.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SourceInfo {
    /// Nome leggibile (per esempio "RTL-SDR Blog V4 (R828D)" o "generatore sintetico").
    pub name: String,
    /// Usa il campionamento diretto (V3 sotto i 28,8 MHz).
    pub direct_sampling: bool,
    /// Usa il convertitore HF della V4.
    pub hf_upconverter: bool,
}

/// Una chiavetta vista nell'elenco.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceEntry {
    pub index: usize,
    pub name: String,
    pub serial: Option<String>,
}

/// Quale chiavetta aprire.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum DeviceSelector {
    /// La prima trovata.
    #[default]
    First,
    Index(usize),
    Serial(String),
}

/// Una sorgente IQ aperta. Tutti i metodi possono bloccarsi (USB): si chiamano solo dal thread di ricezione.
pub trait IqSource: Send {
    fn info(&self) -> SourceInfo;
    fn sample_rate(&self) -> u32;
    /// Riempie `out` con i prossimi campioni; ritorna quanti. `Ok(0)` = niente entro `timeout` (non e' un errore).
    fn read(&mut self, out: &mut [Complex32], timeout: Duration) -> Result<usize, SdrError>;
    fn set_center(&mut self, hz: u64) -> Result<(), SdrError>;
    fn set_gain(&mut self, gain: Gain) -> Result<(), SdrError>;
    fn set_ppm(&mut self, ppm: i32) -> Result<(), SdrError>;
    fn set_bias_tee(&mut self, on: bool) -> Result<(), SdrError>;
    /// Blocchi di campioni persi finora (dati arrivati dall'USB ma non consegnati); 0 se la sorgente non lo sa.
    fn dropped(&self) -> u64 {
        0
    }
    /// Chiude la sorgente lasciando l'hardware in ordine (bias-T spento).
    fn close(self: Box<Self>) {}
}

/// Chi apre la sorgente: il thread di ricezione lo richiama anche per riaprire dopo uno scollegamento.
pub trait SourceFactory: Send {
    fn open(&mut self, tuning: &Tuning) -> Result<Box<dyn IqSource>, SdrError>;
}
