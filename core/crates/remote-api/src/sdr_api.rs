//! Il ricevitore SDR diretto (chiavetta RTL-SDR): stato, impostazioni (`sdr.json`) e prova della chiavetta, letti e scritti tramite chi
//! li gestisce (il programma `aurora`).
//!
//! - `GET /api/v1/sdr/status` non tocca mai la chiavetta: lo stato e' gia' pronto in memoria, aggiornato dal thread di ricezione;
//! - `GET`/`PUT /api/v1/sdr/settings`: le impostazioni, controllate qui ([`SdrSettings::validate`]); la scrittura solo da questo PC,
//!   come le altre Impostazioni;
//! - `POST /api/v1/sdr/test`: la prova passo per passo (trovata, si apre, arrivano i campioni, livello), solo da questo PC;
//! - `POST /api/v1/sdr/scan`: rifa' subito l'elenco delle chiavette («Aggiorna elenco»);
//! - `POST /api/v1/sdr/rx`: avvia o ferma la ricezione (`{run}`), per chi ha spento «Avvia la ricezione all'apertura»;
//! - `POST /api/v1/sdr/report`: manda il pacchetto senza dati personali con la sezione SDR («Invia rapporto SDR»).
//!
//! Tutto l'SDR e' in prova (beta) e spento di fabbrica (`enabled` falso): spento non si cercano chiavette, non parte nessun thread e
//! l'ingresso «RTL-SDR» non compare tra quelli audio.

use std::collections::BTreeMap;
use std::sync::Arc;

use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    AppState,
    routes::{ApiError, Authed, Peer},
};

/// Il guadagno manuale piu' alto (dB) dei sintonizzatori R820T/R828D.
pub const GAIN_MAX_DB: f32 = 49.6;
/// Correzione dell'oscillatore ammessa (ppm): le chiavette con TCXO stanno entro 1-2 ppm, le vecchie entro qualche decina.
pub const PPM_LIMIT: i32 = 200;
/// Spostamento dal centro ammesso (Hz): il segnale deve restare dentro la banda campionata (2,4 MHz, cioe' +-1,2 MHz).
pub const OFFSET_LIMIT_HZ: i32 = 1_000_000;
/// Guadagno fisso dell'audio ammesso (dB).
pub const DIGITAL_GAIN_MIN_DB: f32 = -20.0;
pub const DIGITAL_GAIN_MAX_DB: f32 = 40.0;
/// Limiti della banda audio di un gruppo di modi (Hz).
pub const BAND_LOW_MAX_HZ: u32 = 3_000;
pub const BAND_HIGH_MAX_HZ: u32 = 6_000;
/// Larghezza minima della banda audio (Hz).
pub const BAND_MIN_WIDTH_HZ: u32 = 200;
/// Le frequenze di campionamento ammesse: multipli di 240 kHz (cosi' la catena arriva a 48 kHz e l'FM larga si riceve) dentro i limiti del
/// pilota (0,9-3,2 Msps). Sopra i 2,4 Msps molte chiavette perdono campioni sull'USB.
pub const SAMPLE_RATES: [u32; 5] = [960_000, 1_440_000, 1_920_000, 2_400_000, 2_880_000];
/// La frequenza di campionamento piu' alta che non perde campioni sulla gran parte dei PC.
pub const SAFE_SAMPLE_RATE_MAX: u32 = 2_400_000;
/// Margine (Hz) tra la portante e il bordo della banda campionata: la banda tenuta dalla catena (12 kHz) piu' il filtro; nell'FM larga 110 kHz.
const EDGE_MARGIN_HZ: i64 = 20_000;
const EDGE_MARGIN_WIDE_HZ: i64 = 110_000;
/// Tempi del volume automatico (ms).
pub const AGC_ATTACK_MS: (f32, f32) = (1.0, 500.0);
pub const AGC_RELEASE_MS: (f32, f32) = (20.0, 10_000.0);
/// CW: nota (Hz) e larghezza del filtro (Hz).
pub const CW_PITCH_HZ: (u32, u32) = (300, 1_200);
pub const CW_WIDTH_HZ: (u32, u32) = (100, 1_500);
/// Soglia dello squelch (dBFS della potenza del canale).
pub const SQUELCH_DB: (f32, f32) = (-100.0, 0.0);
/// De-enfasi dell'FM ammesse (microsecondi; 0 = spenta).
pub const DEEMPHASIS_US: [u32; 3] = [0, 50, 75];
/// Nomi delle chiavette: quante al massimo e lunghezza del nome.
pub const NAMES_MAX: usize = 16;
pub const NAME_MAX_CHARS: usize = 40;

/// Lo spostamento piu' grande ammesso (Hz) con questa frequenza di campionamento: la portante deve restare dentro la banda campionata.
pub fn offset_limit_hz(sample_rate: u32, wide_fm: bool) -> i32 {
    let margin = if wide_fm { EDGE_MARGIN_WIDE_HZ } else { EDGE_MARGIN_HZ };
    (i64::from(sample_rate) / 2 - margin).clamp(0, i64::from(OFFSET_LIMIT_HZ)) as i32
}

/// Campionamento diretto (onde corte sotto i 28,8 MHz).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SdrDirect {
    /// V3 e compatibili sul ramo Q, V4 con il suo convertitore HF.
    #[default]
    Auto,
    /// Forzato sul ramo I (non vale per la V4).
    I,
    /// Forzato sul ramo Q (non vale per la V4).
    Q,
    /// Mai: solo il sintonizzatore (una V3 sotto circa 24 MHz allora non riceve).
    Off,
}

/// Tempi del volume automatico: quanto in fretta scende quando il segnale cresce (attacco) e risale quando cala (rilascio).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SdrAgcTime {
    pub attack_ms: f32,
    pub release_ms: f32,
}

/// I tempi dell'AGC lento e di quello veloce.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SdrAgcTimes {
    pub slow: SdrAgcTime,
    pub fast: SdrAgcTime,
}

impl Default for SdrAgcTimes {
    fn default() -> Self {
        SdrAgcTimes { slow: SdrAgcTime { attack_ms: 20.0, release_ms: 3_000.0 }, fast: SdrAgcTime { attack_ms: 5.0, release_ms: 400.0 } }
    }
}

/// Il modo CW a banda stretta: spento di base (il gruppo «altri modi» tiene tutta la finestra che serve al decodificatore CW).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SdrCw {
    pub enabled: bool,
    pub agc: SdrAgc,
    /// La nota (Hz): il centro del filtro sopra la portante.
    pub pitch_hz: u32,
    /// La larghezza del filtro (Hz).
    pub width_hz: u32,
}

impl Default for SdrCw {
    fn default() -> Self {
        SdrCw { enabled: false, agc: SdrAgc::Fast, pitch_hz: 700, width_hz: 500 }
    }
}

/// Lo squelch della fonia (mai sui modi digitali: toglierebbe i segnali sotto il rumore).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SdrSquelch {
    pub enabled: bool,
    /// Soglia della potenza del canale (dBFS).
    pub level_db: f32,
}

impl Default for SdrSquelch {
    fn default() -> Self {
        SdrSquelch { enabled: false, level_db: -50.0 }
    }
}

/// L'FM: de-enfasi e FM larga (radiodiffusione) al posto di quella stretta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SdrFm {
    /// Microsecondi: 0 (spenta), 50 (Europa) o 75 (Americhe).
    pub deemphasis_us: u32,
    pub wide: bool,
}

impl Default for SdrFm {
    fn default() -> Self {
        SdrFm { deemphasis_us: 50, wide: false }
    }
}

/// L'ascolto in cuffia mentre si decodifica.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SdrMonitor {
    pub enabled: bool,
    /// L'uscita audio (nome come nella scheda Audio); `null` = quella predefinita del sistema. Mai quella della trasmissione.
    pub device: Option<String>,
    /// Volume (0-1).
    pub level: f32,
}

impl Default for SdrMonitor {
    fn default() -> Self {
        SdrMonitor { enabled: false, device: None, level: 0.5 }
    }
}

/// L'AGC di un gruppo di modi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SdrAgc {
    /// Spento: guadagno fisso (`digital_gain_db`), come vogliono FT8/FT4/WSPR.
    Off,
    /// Lento: buono per la fonia.
    Slow,
    /// Veloce: segue in fretta i segnali che vanno e vengono (CW, disturbi).
    Fast,
}

/// Come si ricevono i modi di un gruppo: AGC e banda audio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SdrModeGroup {
    pub agc: SdrAgc,
    pub low_hz: u32,
    pub high_hz: u32,
}

/// I tre gruppi di modi. Ogni gruppo che manca nel file prende i suoi valori di base.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SdrModeGroups {
    /// FT8, FT4, JT65/JT9/JT4, Q65, MSK144, FST4/FST4W, WSPR.
    pub digital: SdrModeGroup,
    /// Fonia: USB, LSB, SSB, AM, FM.
    pub voice: SdrModeGroup,
    /// Gli altri modi: CW, PSK, RTTY, SSTV, fax...
    pub other: SdrModeGroup,
}

impl Default for SdrModeGroups {
    fn default() -> Self {
        SdrModeGroups {
            digital: SdrModeGroup { agc: SdrAgc::Off, low_hz: 50, high_hz: 4_000 },
            voice: SdrModeGroup { agc: SdrAgc::Slow, low_hz: 200, high_hz: 2_900 },
            other: SdrModeGroup { agc: SdrAgc::Slow, low_hz: 50, high_hz: 4_000 },
        }
    }
}

/// Le bande a cui si puo' assegnare una chiavetta (le stesse del registro dei QSO).
pub const SDR_BANDS: [&str; 13] = ["160m", "80m", "60m", "40m", "30m", "20m", "17m", "15m", "12m", "10m", "6m", "2m", "70cm"];
/// Al massimo quante chiavette insieme: ognuna legge sempre l'USB (vedi il costo nella Guida).
pub const MULTI_MAX: usize = 4;
/// Pulizia: frequenza e larghezza del notch a mano (Hz), intensita' (0-100).
pub const NOTCH_FREQ_HZ: (u32, u32) = (100, 5_000);
pub const NOTCH_WIDTH_HZ: (u32, u32) = (10, 1_000);
pub const CLEAN_LEVEL: (f32, f32) = (0.0, 100.0);
/// Registrazione: limiti di spazio (MB) e di durata (secondi).
pub const REC_MAX_MB: (u32, u32) = (1, 20_000);
pub const REC_MAX_SECONDS: (u32, u32) = (1, 3_600);
/// Ricezione con l'SDR e trasmissione con la radio: spostamento ammesso tra radio e SDR (Hz; per convertitori fino a 1 GHz).
pub const SPLIT_SHIFT_HZ: i64 = 1_000_000_000;
/// Memorie: quante, frequenze ammesse (Hz) e modi.
pub const MEMORIES_MAX: usize = 100;
pub const MEMORY_FREQ_HZ: (u64, u64) = (100_000, 1_766_000_000);
pub const MEMORY_MODES: [&str; 7] = ["USB", "LSB", "AM", "FM", "WFM", "CW", "FT8"];
/// Scansione: sosta su ogni memoria e attesa dopo la fine di un segnale (ms).
pub const SCAN_DWELL_MS: (u32, u32) = (500, 60_000);
pub const SCAN_HOLD_MS: (u32, u32) = (0, 30_000);
/// Server rtl_tcp: lunghezza massima dell'indirizzo.
pub const TCP_HOST_MAX: usize = 253;

/// La banda di una frequenza, tra [`SDR_BANDS`].
pub fn sdr_band_of(hz: u64) -> Option<&'static str> {
    let khz = hz / 1000;
    let bands: [(u64, u64); 13] = [(1800, 2000), (3500, 4000), (5250, 5450), (7000, 7300), (10100, 10150), (14000, 14350), (18068, 18168), (21000, 21450), (24890, 24990), (28000, 29700), (50000, 54000), (144000, 148000), (430000, 440000)];
    bands.iter().position(|(a, b)| (*a..=*b).contains(&khz)).map(|i| SDR_BANDS[i])
}

/// Per quali gruppi di modi vale una pulizia.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SdrGroupsOn {
    pub digital: bool,
    pub voice: bool,
    pub other: bool,
}

impl Default for SdrGroupsOn {
    /// Di base fonia e altri modi; i modi digitali (FT8 e simili) no: hanno il loro decodificatore.
    fn default() -> Self {
        SdrGroupsOn { digital: false, voice: true, other: true }
    }
}

/// Noise blanker o riduzione del rumore: acceso, intensita' (0-100) e gruppi di modi.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SdrCleanPart {
    pub enabled: bool,
    pub level: f32,
    pub groups: SdrGroupsOn,
}

impl Default for SdrCleanPart {
    fn default() -> Self {
        SdrCleanPart { enabled: false, level: 50.0, groups: SdrGroupsOn::default() }
    }
}

/// Il notch: a mano (frequenza e larghezza) o automatico (mai sui modi digitali: toglierebbe i loro toni).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SdrNotch {
    pub enabled: bool,
    pub auto: bool,
    pub freq_hz: u32,
    pub width_hz: u32,
    /// Intensita' del notch automatico (0-100).
    pub level: f32,
    pub groups: SdrGroupsOn,
}

impl Default for SdrNotch {
    fn default() -> Self {
        SdrNotch { enabled: false, auto: false, freq_hz: 1_000, width_hz: 100, level: 50.0, groups: SdrGroupsOn::default() }
    }
}

/// La pulizia del segnale, tutta spenta di base.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SdrClean {
    pub nb: SdrCleanPart,
    pub nr: SdrCleanPart,
    pub notch: SdrNotch,
}

/// Un server rtl_tcp in rete al posto della chiavetta USB.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SdrRtlTcp {
    pub enabled: bool,
    pub host: String,
    pub port: u16,
    /// Il nome nell'elenco degli ingressi (vuoto = indirizzo:porta).
    pub name: String,
}

impl Default for SdrRtlTcp {
    fn default() -> Self {
        SdrRtlTcp { enabled: false, host: String::new(), port: 1234, name: String::new() }
    }
}

/// Una chiavetta e le sue bande.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SdrAssign {
    pub serial: String,
    pub bands: Vec<String>,
}

/// Piu' chiavette insieme, una per banda o gruppo di bande.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SdrMulti {
    pub enabled: bool,
    pub assignments: Vec<SdrAssign>,
}

/// Il formato dei file IQ registrati.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SdrIqFormat {
    /// Byte senza segno (come `rtl_sdr`): 2 byte per campione.
    #[default]
    Cu8,
    /// Numeri a virgola mobile: 8 byte per campione.
    Cf32,
}

/// La registrazione: cartella (null = quella di Aurora), formato dell'IQ, limiti.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SdrRecording {
    pub folder: Option<String>,
    pub iq_format: SdrIqFormat,
    pub max_mb: u32,
    pub max_seconds: u32,
}

impl Default for SdrRecording {
    fn default() -> Self {
        SdrRecording { folder: None, iq_format: SdrIqFormat::Cu8, max_mb: 500, max_seconds: 60 }
    }
}

/// Ricevo con l'SDR e trasmetto con la radio: l'SDR segue la frequenza della radio (piu' lo spostamento) e tace in trasmissione.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SdrRxSplit {
    pub enabled: bool,
    /// Frequenza dell'SDR = frequenza della radio + questo (Hz): per un convertitore o una chiavetta da correggere.
    pub shift_hz: i64,
    /// In trasmissione cascata e decodificatore ricevono silenzio (l'SDR sentirebbe la nostra trasmissione).
    pub mute_tx: bool,
}

impl Default for SdrRxSplit {
    fn default() -> Self {
        SdrRxSplit { enabled: false, shift_hz: 0, mute_tx: true }
    }
}

/// Una memoria dell'SDR.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SdrMemory {
    pub name: String,
    pub freq_hz: u64,
    /// Uno di [`MEMORY_MODES`].
    pub mode: String,
}

/// La scansione tra le memorie.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SdrScanner {
    pub dwell_ms: u32,
    /// Fermarsi su una memoria finche' c'e' segnale sopra la soglia.
    pub squelch_stop: bool,
    pub squelch_db: f32,
    /// Quanto restare dopo la fine del segnale.
    pub hold_ms: u32,
}

impl Default for SdrScanner {
    fn default() -> Self {
        SdrScanner { dwell_ms: 3_000, squelch_stop: false, squelch_db: -50.0, hold_ms: 2_000 }
    }
}

/// Le impostazioni della chiavetta (`sdr.json`). Ogni chiave che manca vale il suo valore di base (`#[serde(default)]`): un file vecchio
/// o incompleto si legge sempre.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SdrSettings {
    /// L'interruttore generale dell'SDR (in prova): spento di fabbrica. Spento non si cerca nessuna chiavetta e l'ingresso non c'e'.
    pub enabled: bool,
    /// La ricezione parte da sola all'apertura di Aurora (se l'ingresso RTL-SDR e' quello scelto); spento si avvia dalla pagina.
    pub autostart: bool,
    /// Campioni al secondo chiesti alla chiavetta (uno di [`SAMPLE_RATES`]).
    pub sample_rate: u32,
    pub direct_sampling: SdrDirect,
    /// I nomi dati alle chiavette, per numero di serie.
    pub names: BTreeMap<String, String>,
    pub agc_times: SdrAgcTimes,
    pub cw: SdrCw,
    pub squelch: SdrSquelch,
    pub fm: SdrFm,
    pub monitor: SdrMonitor,
    /// Guadagno del sintonizzatore in dB (0 - 49,6); `null` = automatico.
    pub gain_db: Option<f32>,
    /// Correzione dell'oscillatore (parti per milione).
    pub ppm: i32,
    /// Alimentazione sul connettore d'antenna (preamplificatori, convertitori): spenta di base.
    pub bias_tee: bool,
    /// La chiavetta si sintonizza a frequenza + questo valore (Hz), per tenere il segnale lontano dal picco al centro.
    pub offset_hz: i32,
    /// Il numero di serie della chiavetta da aprire; `null` = la prima trovata.
    pub serial: Option<String>,
    /// Guadagno fisso (dB) dell'audio quando l'AGC e' spento (di base: FT8/FT4/WSPR e simili).
    pub digital_gain_db: f32,
    /// AGC e banda audio per gruppo di modi.
    pub groups: SdrModeGroups,
    /// Pulizia del segnale (noise blanker, riduzione del rumore, notch).
    pub clean: SdrClean,
    pub rtl_tcp: SdrRtlTcp,
    pub multi: SdrMulti,
    pub recording: SdrRecording,
    pub rx_split: SdrRxSplit,
    pub memories: Vec<SdrMemory>,
    pub scanner: SdrScanner,
}

impl Default for SdrSettings {
    fn default() -> Self {
        SdrSettings {
            enabled: false,
            autostart: true,
            sample_rate: 2_400_000,
            direct_sampling: SdrDirect::Auto,
            names: BTreeMap::new(),
            agc_times: SdrAgcTimes::default(),
            cw: SdrCw::default(),
            squelch: SdrSquelch::default(),
            fm: SdrFm::default(),
            monitor: SdrMonitor::default(),
            gain_db: None,
            ppm: 0,
            bias_tee: false,
            offset_hz: 50_000,
            serial: None,
            digital_gain_db: 0.0,
            groups: SdrModeGroups::default(),
            clean: SdrClean::default(),
            rtl_tcp: SdrRtlTcp::default(),
            multi: SdrMulti::default(),
            recording: SdrRecording::default(),
            rx_split: SdrRxSplit::default(),
            memories: Vec::new(),
            scanner: SdrScanner::default(),
        }
    }
}

impl SdrSettings {
    /// Controlla i valori; l'errore e' il nome della voce sbagliata (`gain_db`, `ppm`, `offset_hz`, `serial`, `digital_gain_db`,
    /// `groups.digital`..., `sample_rate`, `names`, `agc_times`, `cw`, `squelch`, `fm`, `monitor`), che l'interfaccia traduce.
    pub fn validate(&self) -> Result<(), String> {
        if !SAMPLE_RATES.contains(&self.sample_rate) {
            return Err("sample_rate".into());
        }
        let bad_text = |t: &str, max: usize| t.chars().count() > max || t.chars().any(char::is_control);
        if self.names.len() > NAMES_MAX || self.names.iter().any(|(k, v)| k.trim().is_empty() || bad_text(k, 64) || bad_text(v, NAME_MAX_CHARS)) {
            return Err("names".into());
        }
        let in_range = |v: f32, (lo, hi): (f32, f32)| v.is_finite() && (lo..=hi).contains(&v);
        for t in [self.agc_times.slow, self.agc_times.fast] {
            if !in_range(t.attack_ms, AGC_ATTACK_MS) || !in_range(t.release_ms, AGC_RELEASE_MS) || t.release_ms < t.attack_ms {
                return Err("agc_times".into());
            }
        }
        let c = &self.cw;
        if !(CW_PITCH_HZ.0..=CW_PITCH_HZ.1).contains(&c.pitch_hz) || !(CW_WIDTH_HZ.0..=CW_WIDTH_HZ.1).contains(&c.width_hz) || c.pitch_hz < c.width_hz / 2 + 50 {
            return Err("cw".into());
        }
        if !in_range(self.squelch.level_db, SQUELCH_DB) {
            return Err("squelch".into());
        }
        if !DEEMPHASIS_US.contains(&self.fm.deemphasis_us) {
            return Err("fm".into());
        }
        let m = &self.monitor;
        if !in_range(m.level, (0.0, 1.0)) || m.device.as_deref().is_some_and(|d| bad_text(d, 200)) {
            return Err("monitor".into());
        }
        if self.offset_hz.unsigned_abs() > offset_limit_hz(self.sample_rate, self.fm.wide).unsigned_abs() {
            return Err("offset_hz".into());
        }
        if let Some(g) = self.gain_db
            && !(g.is_finite() && (0.0..=GAIN_MAX_DB).contains(&g))
        {
            return Err("gain_db".into());
        }
        if !(-PPM_LIMIT..=PPM_LIMIT).contains(&self.ppm) {
            return Err("ppm".into());
        }
        if !(-OFFSET_LIMIT_HZ..=OFFSET_LIMIT_HZ).contains(&self.offset_hz) {
            return Err("offset_hz".into());
        }
        if let Some(s) = &self.serial
            && (s.chars().count() > 64 || s.chars().any(char::is_control))
        {
            return Err("serial".into());
        }
        if !(self.digital_gain_db.is_finite() && (DIGITAL_GAIN_MIN_DB..=DIGITAL_GAIN_MAX_DB).contains(&self.digital_gain_db)) {
            return Err("digital_gain_db".into());
        }
        for (name, g) in [("digital", &self.groups.digital), ("voice", &self.groups.voice), ("other", &self.groups.other)] {
            if g.low_hz > BAND_LOW_MAX_HZ || g.high_hz > BAND_HIGH_MAX_HZ || g.high_hz < g.low_hz + BAND_MIN_WIDTH_HZ {
                return Err(format!("groups.{name}"));
            }
        }
        self.validate_more()
    }

    /// Le voci del secondo giro: pulizia, rtl_tcp, piu' chiavette, registrazione, ricezione con trasmissione dalla radio, memorie, scansione.
    fn validate_more(&self) -> Result<(), String> {
        let in_range = |v: f32, (lo, hi): (f32, f32)| v.is_finite() && (lo..=hi).contains(&v);
        let bad_text = |t: &str, max: usize| t.chars().count() > max || t.chars().any(char::is_control);
        let c = &self.clean;
        if !in_range(c.nb.level, CLEAN_LEVEL) {
            return Err("clean.nb".into());
        }
        if !in_range(c.nr.level, CLEAN_LEVEL) {
            return Err("clean.nr".into());
        }
        let n = &c.notch;
        if !(NOTCH_FREQ_HZ.0..=NOTCH_FREQ_HZ.1).contains(&n.freq_hz) || !(NOTCH_WIDTH_HZ.0..=NOTCH_WIDTH_HZ.1).contains(&n.width_hz) || !in_range(n.level, CLEAN_LEVEL) || (n.auto && n.groups.digital) {
            return Err("clean.notch".into());
        }
        let t = &self.rtl_tcp;
        let host_ok = |h: &str| !h.is_empty() && h.len() <= TCP_HOST_MAX && h.chars().all(|ch| ch.is_ascii_alphanumeric() || ".-:_[]%".contains(ch));
        if bad_text(&t.name, NAME_MAX_CHARS) || bad_text(&t.host, TCP_HOST_MAX) || (t.enabled && (!host_ok(t.host.trim()) || t.port == 0)) {
            return Err("rtl_tcp".into());
        }
        let m = &self.multi;
        if m.assignments.len() > MULTI_MAX || (m.enabled && (m.assignments.is_empty() || t.enabled)) {
            return Err("multi".into());
        }
        let mut serials = std::collections::BTreeSet::new();
        let mut bands = std::collections::BTreeSet::new();
        for a in &m.assignments {
            if a.serial.trim().is_empty() || bad_text(&a.serial, 64) || !serials.insert(a.serial.trim()) || a.bands.is_empty() {
                return Err("multi".into());
            }
            for b in &a.bands {
                if !SDR_BANDS.contains(&b.as_str()) || !bands.insert(b.as_str()) {
                    return Err("multi".into());
                }
            }
        }
        let r = &self.recording;
        let folder_ok = |f: &str| !f.trim().is_empty() && !bad_text(f, 260) && std::path::Path::new(f.trim()).is_absolute();
        if !(REC_MAX_MB.0..=REC_MAX_MB.1).contains(&r.max_mb) || !(REC_MAX_SECONDS.0..=REC_MAX_SECONDS.1).contains(&r.max_seconds) || r.folder.as_deref().is_some_and(|f| !folder_ok(f)) {
            return Err("recording".into());
        }
        if self.rx_split.shift_hz.abs() > SPLIT_SHIFT_HZ {
            return Err("rx_split".into());
        }
        if self.memories.len() > MEMORIES_MAX
            || self.memories.iter().any(|mem| bad_text(&mem.name, NAME_MAX_CHARS) || !(MEMORY_FREQ_HZ.0..=MEMORY_FREQ_HZ.1).contains(&mem.freq_hz) || !MEMORY_MODES.contains(&mem.mode.as_str()))
        {
            return Err("memories".into());
        }
        let sc = &self.scanner;
        if !(SCAN_DWELL_MS.0..=SCAN_DWELL_MS.1).contains(&sc.dwell_ms) || !(SCAN_HOLD_MS.0..=SCAN_HOLD_MS.1).contains(&sc.hold_ms) || !in_range(sc.squelch_db, SQUELCH_DB) {
            return Err("scanner".into());
        }
        Ok(())
    }

    /// Lo stesso, ripulito: numero di serie senza spazi (vuoto = la prima chiavetta), nomi vuoti tolti, uscita del monitor vuota = predefinita.
    pub fn normalized(mut self) -> SdrSettings {
        self.serial = self.serial.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        self.names = std::mem::take(&mut self.names).into_iter().map(|(k, v)| (k.trim().to_string(), v.trim().to_string())).filter(|(k, v)| !k.is_empty() && !v.is_empty()).collect();
        self.monitor.device = self.monitor.device.take().map(|d| d.trim().to_string()).filter(|d| !d.is_empty());
        self.rtl_tcp.host = self.rtl_tcp.host.trim().to_string();
        self.rtl_tcp.name = self.rtl_tcp.name.trim().to_string();
        for a in &mut self.multi.assignments {
            a.serial = a.serial.trim().to_string();
            a.bands.sort_by_key(|b| SDR_BANDS.iter().position(|x| x == b).unwrap_or(usize::MAX));
            a.bands.dedup();
        }
        self.recording.folder = self.recording.folder.take().map(|f| f.trim().to_string()).filter(|f| !f.is_empty());
        for mem in &mut self.memories {
            mem.name = mem.name.trim().to_string();
            mem.mode = mem.mode.trim().to_ascii_uppercase();
        }
        self
    }

    /// Il nome dato alla chiavetta con questo numero di serie.
    pub fn name_of(&self, serial: Option<&str>) -> Option<&str> {
        serial.and_then(|s| self.names.get(s)).map(String::as_str)
    }
}

/// A che punto e' il ricevitore.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SdrState {
    /// L'SDR e' spento nelle Impostazioni (di fabbrica): nessuna ricerca, nessun thread.
    #[default]
    Disabled,
    /// Acceso, ma la ricezione aspetta «Avvia» (spenta l'opzione «Avvia la ricezione all'apertura di Aurora», o fermata a mano).
    Held,
    /// L'ingresso RTL-SDR non e' quello scelto: il ricevitore e' spento.
    Off,
    /// Si sta aprendo la chiavetta.
    Opening,
    /// Collegata e in ricezione.
    Connected,
    /// Nessuna chiavetta trovata: si riprova da soli ogni 2 secondi.
    NoDevice,
    /// Errore (staccata, occupata da un altro programma...): si riprova da soli ogni 2 secondi.
    Retrying,
    /// Fermo per un errore interno: serve scegliere di nuovo l'ingresso.
    Failed,
}

/// Come la chiavetta riceve la frequenza scelta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SdrBranch {
    /// Campionamento diretto (V3 sotto i 28,8 MHz).
    DirectSampling,
    /// Convertitore HF della V4 (sotto i 28,8 MHz).
    HfConverter,
    /// Sintonizzatore normale (VHF/UHF e, sulla V3, sopra i 28,8 MHz).
    Tuner,
}

/// Una chiavetta collegata.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SdrDongle {
    pub index: usize,
    pub name: String,
    /// Il numero di serie (molte chiavette hanno lo stesso, spesso `00000001`).
    pub serial: Option<String>,
    /// Il nome dato a questa chiavetta (per numero di serie), se c'e'.
    pub label: Option<String>,
}

/// Un errore recente del ricevitore (millisecondi dal 1970, testo del pilota).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SdrErrorEntry {
    pub at_ms: u64,
    pub message: String,
}

/// Chi decide la frequenza dell'SDR adesso.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SdrTuning {
    /// Segue la frequenza e il modo della stazione (di base).
    #[default]
    Station,
    /// Una memoria scelta nella pagina.
    Memory,
    /// La scansione tra le memorie.
    Scan,
    /// Il riascolto di una registrazione.
    Playback,
    /// La taratura dei ppm in corso.
    Calibration,
}

/// Una delle chiavette accese insieme (piu' chiavette).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct SdrReceiver {
    pub serial: String,
    pub label: Option<String>,
    pub bands: Vec<String>,
    pub state: SdrState,
    /// Questa chiavetta e' quella della banda in uso (la sola che demodula).
    pub current: bool,
    pub level_dbfs: Option<f32>,
    pub cpu_pct: Option<f32>,
    pub message: Option<String>,
}

/// La registrazione in corso.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct SdrRecStatus {
    /// `iq` o `audio`.
    pub kind: String,
    pub file: String,
    pub bytes: u64,
    pub seconds: f32,
    /// Blocchi persi perche' il disco non stava dietro.
    pub dropped: u64,
}

/// Una registrazione nella cartella (solo i file creati da Aurora).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct SdrRecordingFile {
    pub name: String,
    /// `iq` o `audio`.
    pub kind: String,
    pub format: String,
    pub bytes: u64,
    pub seconds: f32,
    pub sample_rate: u32,
    pub center_hz: u64,
    pub dial_hz: u64,
    pub mode: String,
    pub created_ms: u64,
}

/// L'esito della taratura dei ppm.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct SdrCalibration {
    pub reference_hz: u64,
    pub measured_hz: f64,
    /// Errore che resta con la correzione di adesso (ppm).
    pub error_ppm: f64,
    pub snr_db: f32,
    pub found: bool,
    pub current_ppm: i32,
    /// La correzione proposta (da applicare con le impostazioni).
    pub suggested_ppm: i32,
}

/// Lo stato del ricevitore SDR.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct SdrStatus {
    pub state: SdrState,
    /// Il nome della chiavetta aperta.
    pub device: Option<String>,
    pub branch: Option<SdrBranch>,
    /// Il motivo dell'errore, come lo da' il pilota (testo grezzo, in italiano: l'interfaccia mostra il suo testo tradotto per stato).
    pub message: Option<String>,
    /// La frequenza della portante su cui e' sintonizzata (Hz), 0 se non ancora nota.
    pub dial_hz: u64,
    /// Il modo di ricezione: `usb`, `lsb`, `am`, `fm`.
    pub mode: Option<String>,
    /// Le chiavette collegate adesso, come compaiono nell'elenco degli ingressi.
    pub devices: Vec<String>,
    /// Le stesse chiavette con indice e numero di serie (per la scelta nella pagina RTL-SDR).
    pub dongles: Vec<SdrDongle>,
    /// Livello dell'IQ all'ingresso della chiavetta (dBFS), solo in ricezione.
    pub level_dbfs: Option<f32>,
    /// Parte dei campioni al limite del convertitore (0-1), solo in ricezione: sopra qualche millesimo il guadagno e' troppo alto.
    pub clipped: Option<f32>,
    /// Campioni IQ ricevuti da quando il ricevitore e' acceso (crescono se la chiavetta manda dati).
    pub samples: u64,
    /// L'interruttore generale (Impostazioni › SDR › Attivazione).
    pub enabled: bool,
    /// Segnale troppo forte: campioni al limite o livello sopra la soglia. Va abbassato il guadagno.
    pub overload: bool,
    /// Parte di un core usata dalla catena DSP (percentuale), solo in ricezione.
    pub cpu_pct: Option<f32>,
    /// Blocchi di campioni persi secondo il pilota da quando il ricevitore e' acceso.
    pub dropped: u64,
    /// Gli ultimi errori e avvisi del ricevitore (al massimo 10, il piu' recente in fondo).
    pub errors: Vec<SdrErrorEntry>,
    /// Il pilota della chiavetta (nome e versione).
    pub driver: String,
    /// L'ascolto in cuffia: l'uscita in uso, o `null` se spento; `monitor_error` se non si apre.
    pub monitor: Option<String>,
    pub monitor_error: Option<String>,
    /// La frequenza di campionamento in uso.
    pub sample_rate: u32,
    /// Piu' chiavette: lo stato di ognuna (vuoto con una chiavetta sola).
    pub receivers: Vec<SdrReceiver>,
    /// Chi decide la frequenza adesso (la stazione, una memoria, la scansione, il riascolto, la taratura).
    pub tuning: SdrTuning,
    /// La memoria in uso (indice), se `tuning` e' `memory` o `scan`.
    pub memory: Option<usize>,
    /// La scansione e' ferma su un segnale.
    pub scan_on_signal: bool,
    pub recording: Option<SdrRecStatus>,
    /// Perche' l'ultima registrazione si e' fermata da sola (errore di scrittura), se e' successo.
    pub recording_error: Option<String>,
    /// La registrazione in riascolto.
    pub playback: Option<String>,
    /// Potenza del canale demodulato (dBFS).
    pub channel_dbfs: Option<f32>,
    /// Campioni al secondo arrivati davvero (misura ogni 5 s): con rtl_tcp dice se la rete regge.
    pub rate_in: Option<u32>,
    /// «Ricevo con l'SDR, trasmetto con la radio» acceso.
    pub rx_split: bool,
    /// In trasmissione: l'audio dell'SDR e' sostituito dal silenzio.
    pub tx_muted: bool,
    /// La sorgente e' un server rtl_tcp.
    pub network: bool,
}

/// L'esito di un passo della prova.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SdrCheck {
    Ok,
    Failed,
    /// Non provato: un passo prima e' fallito.
    Skipped,
}

/// Il risultato della prova della chiavetta, passo per passo.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SdrTestReport {
    /// 1. Una chiavetta e' collegata (e, se scelta per numero di serie, e' quella).
    pub found: SdrCheck,
    /// 2. Si apre (driver giusto, non occupata da un altro programma).
    pub opened: SdrCheck,
    /// 3. Arrivano i campioni.
    pub samples: SdrCheck,
    /// 4. Il livello: `ok`, oppure `failed` se troppo debole o troppo forte (vedi `level_hint`).
    pub level: SdrCheck,
    /// `low` (alza il guadagno), `good`, `high` (abbassa: campioni al limite).
    pub level_hint: Option<String>,
    pub level_dbfs: Option<f32>,
    pub clipped: Option<f32>,
    /// La chiavetta provata.
    pub device: Option<String>,
    pub branch: Option<SdrBranch>,
    /// Campioni al secondo misurati.
    pub rate: Option<u32>,
    /// La prova ha usato il ricevitore gia' acceso (`true`) o ha aperto la chiavetta per un attimo (`false`).
    pub live: bool,
    /// Il motivo dell'errore, come lo da' il pilota (testo grezzo).
    pub message: Option<String>,
}

/// Cosa e' successo scrivendo le impostazioni.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct SdrApplied {
    /// Guadagno, ppm, bias-T o modi cambiati a caldo sul ricevitore acceso.
    pub live: bool,
    /// Il ricevitore e' stato riaperto (spostamento o chiavetta cambiati).
    pub reopened: bool,
}

/// Chi gestisce il ricevitore SDR.
pub trait SdrControl: Send + Sync {
    fn status(&self) -> SdrStatus;
    /// Le impostazioni in uso.
    fn settings(&self) -> SdrSettings;
    /// Salva le impostazioni (gia' controllate) e le applica: a caldo guadagno, ppm, bias-T, AGC e bande; spostamento e chiavetta riaprono
    /// la ricezione. Puo' bloccarsi qualche secondo (riapertura): si chiama fuori dal runtime.
    fn set_settings(&self, settings: SdrSettings) -> Result<SdrApplied, String>;
    /// La prova passo per passo. Puo' bloccarsi qualche secondo (apre la chiavetta): si chiama fuori dal runtime.
    fn test(&self) -> SdrTestReport;
    /// Rifa' subito l'elenco delle chiavette (bloccante, breve). Spento l'SDR non fa nulla.
    fn scan(&self);
    /// Avvia (`true`) o ferma (`false`) la ricezione senza cambiare le impostazioni.
    fn set_running(&self, run: bool);
    /// La sezione SDR dei rapporti e del pacchetto di assistenza: stato, versione del pilota, chiavetta, errori recenti, impostazioni,
    /// senza i nomi dati alle chiavette.
    fn diagnostics(&self) -> Value;
    /// Avvia (`run`) o ferma la registrazione: `iq` (campioni grezzi) o `audio` (WAV). L'errore e' un codice (vedi `docs/api.md`).
    fn record(&self, _kind: &str, _run: bool) -> Result<SdrStatus, String> {
        Err("unavailable".into())
    }
    /// Le registrazioni fatte da Aurora nella cartella scelta.
    fn recordings(&self) -> Result<Vec<SdrRecordingFile>, String> {
        Err("unavailable".into())
    }
    /// Cancella una registrazione fatta da Aurora (file e descrizione).
    fn delete_recording(&self, _name: &str) -> Result<(), String> {
        Err("unavailable".into())
    }
    /// Riascolta una registrazione IQ come sorgente (`None` = torna alla chiavetta).
    fn playback(&self, _name: Option<String>) -> Result<SdrStatus, String> {
        Err("unavailable".into())
    }
    /// Misura l'errore dei ppm su una portante nota (bloccante per qualche secondo).
    fn calibrate(&self, _reference_hz: u64, _seconds: f32) -> Result<SdrCalibration, String> {
        Err("unavailable".into())
    }
    /// Memorie e scansione: `start`, `stop`, `tune` (con `index`), `follow` (torna alla stazione).
    fn scanner(&self, _action: &str, _index: Option<usize>) -> Result<SdrStatus, String> {
        Err("unavailable".into())
    }
}

/// Il motivo di un `400`: la voce sbagliata.
fn bad_setting(field: String) -> ApiError {
    ApiError::new(StatusCode::BAD_REQUEST, "bad_sdr_setting").with_message(field)
}

fn sdr_of(state: &AppState) -> Result<Arc<dyn SdrControl>, ApiError> {
    state.sdr.clone().ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "sdr_unavailable"))
}

/// Le impostazioni della chiavetta RTL-SDR e quelle di base.
#[utoipa::path(get, path = "/api/v1/sdr/settings", responses((status = 200, description = "`{settings, defaults}`: settings = {gain_db (null = automatico), ppm, bias_tee, offset_hz, serial (null = la prima), digital_gain_db, groups: {digital, voice, other: {agc: off | slow | fast, low_hz, high_hz}}}"), (status = 404, description = "Solo con il motore proprio (sdr_unavailable)")))]
pub(crate) async fn sdr_settings_get(State(state): State<AppState>, _: Authed) -> Result<Json<Value>, ApiError> {
    let sdr = sdr_of(&state)?;
    Ok(Json(json!({ "settings": sdr.settings(), "defaults": SdrSettings::default() })))
}

/// Scrive le impostazioni della chiavetta (solo da questo PC) e le applica: guadagno, ppm, bias-T, AGC e bande a caldo; spostamento e
/// chiavetta riaprono la ricezione.
#[utoipa::path(put, path = "/api/v1/sdr/settings", responses((status = 200, description = "`{settings, applied: {live, reopened}}`"), (status = 400, description = "`bad_sdr_setting`, `message` = la voce sbagliata (gain_db, ppm, offset_hz, serial, digital_gain_db, groups.digital|voice|other)"), (status = 403, description = "Non da questo PC (local_only)"), (status = 404, description = "sdr_unavailable")))]
pub(crate) async fn sdr_settings_put(State(state): State<AppState>, _: Authed, Peer(peer): Peer, headers: HeaderMap, Json(body): Json<SdrSettings>) -> Result<Json<Value>, ApiError> {
    let sdr = sdr_of(&state)?;
    crate::routes::settings_only_from_this_pc(peer, &headers)?;
    let wanted = body.normalized();
    wanted.validate().map_err(bad_setting)?;
    let applied = tokio::task::spawn_blocking({
        let sdr = Arc::clone(&sdr);
        move || sdr.set_settings(wanted)
    })
    .await
    .map_err(|_| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "sdr_settings_failed"))?
    .map_err(|e| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "sdr_settings_failed").with_message(e))?;
    Ok(Json(json!({ "settings": sdr.settings(), "applied": applied })))
}

/// Prova la chiavetta passo per passo (solo da questo PC): trovata, si apre, arrivano i campioni, livello. Con il ricevitore acceso usa
/// quello; altrimenti apre la chiavetta per circa un secondo.
#[utoipa::path(post, path = "/api/v1/sdr/test", responses((status = 200, description = "`{found, opened, samples, level: ok | failed | skipped, level_hint: low | good | high, level_dbfs, clipped, device, branch, rate, live, message}`"), (status = 403, description = "Non da questo PC (local_only)"), (status = 404, description = "sdr_unavailable")))]
pub(crate) async fn sdr_test(State(state): State<AppState>, _: Authed, Peer(peer): Peer, headers: HeaderMap) -> Result<Json<Value>, ApiError> {
    let sdr = sdr_of(&state)?;
    crate::routes::settings_only_from_this_pc(peer, &headers)?;
    let report = tokio::task::spawn_blocking(move || sdr.test()).await.map_err(|_| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "sdr_test_failed"))?;
    Ok(Json(json!(report)))
}

/// Rifa' subito l'elenco delle chiavette («Aggiorna elenco») e ritorna lo stato.
#[utoipa::path(post, path = "/api/v1/sdr/scan", responses((status = 200, description = "Lo stato, come `GET /sdr/status`"), (status = 404, description = "sdr_unavailable")))]
pub(crate) async fn sdr_scan(State(state): State<AppState>, _: Authed) -> Result<Json<Value>, ApiError> {
    let sdr = sdr_of(&state)?;
    let status = tokio::task::spawn_blocking(move || {
        sdr.scan();
        sdr.status()
    })
    .await
    .map_err(|_| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "sdr_scan_failed"))?;
    Ok(Json(json!(status)))
}

/// Il corpo di `POST /sdr/rx`.
#[derive(Debug, Deserialize)]
pub(crate) struct SdrRun {
    run: bool,
}

/// Avvia o ferma la ricezione (solo da questo PC).
#[utoipa::path(post, path = "/api/v1/sdr/rx", responses((status = 200, description = "`{run}` -> lo stato"), (status = 403, description = "Non da questo PC (local_only)"), (status = 404, description = "sdr_unavailable")))]
pub(crate) async fn sdr_rx(State(state): State<AppState>, _: Authed, Peer(peer): Peer, headers: HeaderMap, Json(body): Json<SdrRun>) -> Result<Json<Value>, ApiError> {
    let sdr = sdr_of(&state)?;
    crate::routes::settings_only_from_this_pc(peer, &headers)?;
    let status = tokio::task::spawn_blocking(move || {
        sdr.set_running(body.run);
        sdr.status()
    })
    .await
    .map_err(|_| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "sdr_rx_failed"))?;
    Ok(Json(json!(status)))
}

/// «Invia rapporto SDR»: lo stesso pacchetto senza dati personali della scheda Assistenza, con la sezione SDR (solo da questo PC).
#[utoipa::path(post, path = "/api/v1/sdr/report", responses((status = 200, description = "`{ok, code, bytes}`: il codice breve da dire a chi aiuta"), (status = 403, description = "Non da questo PC (local_only)"), (status = 404, description = "reports_unavailable"), (status = 500, description = "reports_failed")))]
pub(crate) async fn sdr_report(State(state): State<AppState>, _: Authed, Peer(peer): Peer, headers: HeaderMap) -> Result<Json<Value>, ApiError> {
    sdr_of(&state)?;
    let reports = crate::routes::error_reports(&state, peer, &headers)?;
    crate::routes::reports_blocking(move || reports.bundle_send_for("sdr")).await
}

/// Un'azione rifiutata dal ricevitore: 409 con il codice nel messaggio (`codice` o `codice: dettaglio`; l'interfaccia traduce il codice).
fn refused(code: String) -> ApiError {
    let status = if code == "unavailable" { StatusCode::NOT_FOUND } else { StatusCode::CONFLICT };
    ApiError::new(status, "sdr_refused").with_message(code)
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, ApiError> {
    tokio::task::spawn_blocking(f).await.map_err(|_| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "sdr_failed"))?.map_err(refused)
}

/// Il corpo di `POST /sdr/record`.
#[derive(Debug, Deserialize)]
pub(crate) struct SdrRecordBody {
    kind: String,
    run: bool,
}

/// Avvia o ferma la registrazione (solo da questo PC).
#[utoipa::path(post, path = "/api/v1/sdr/record", responses((status = 200, description = "`{kind: iq | audio, run}` -> lo stato"), (status = 403, description = "local_only"), (status = 409, description = "`sdr_refused`, message = no_receiver | busy | transmitting | io (detail)")))]
pub(crate) async fn sdr_record(State(state): State<AppState>, _: Authed, Peer(peer): Peer, headers: HeaderMap, Json(body): Json<SdrRecordBody>) -> Result<Json<Value>, ApiError> {
    let sdr = sdr_of(&state)?;
    crate::routes::settings_only_from_this_pc(peer, &headers)?;
    let st = blocking(move || sdr.record(&body.kind, body.run)).await?;
    Ok(Json(json!(st)))
}

/// Le registrazioni fatte da Aurora nella cartella scelta.
#[utoipa::path(get, path = "/api/v1/sdr/recordings", responses((status = 200, description = "`{files: [{name, kind, format, bytes, seconds, sample_rate, center_hz, dial_hz, mode, created_ms}]}`"), (status = 403, description = "local_only")))]
pub(crate) async fn sdr_recordings(State(state): State<AppState>, _: Authed, Peer(peer): Peer, headers: HeaderMap) -> Result<Json<Value>, ApiError> {
    let sdr = sdr_of(&state)?;
    crate::routes::settings_only_from_this_pc(peer, &headers)?;
    let files = blocking(move || sdr.recordings()).await?;
    Ok(Json(json!({ "files": files })))
}

/// Cancella una registrazione fatta da Aurora (solo da questo PC).
#[utoipa::path(delete, path = "/api/v1/sdr/recordings/{name}", responses((status = 200, description = "`{deleted: name}`"), (status = 403, description = "local_only"), (status = 409, description = "`sdr_refused`, message = not_found | bad_name | in_use | io")))]
pub(crate) async fn sdr_recording_delete(State(state): State<AppState>, _: Authed, Peer(peer): Peer, headers: HeaderMap, axum::extract::Path(name): axum::extract::Path<String>) -> Result<Json<Value>, ApiError> {
    let sdr = sdr_of(&state)?;
    crate::routes::settings_only_from_this_pc(peer, &headers)?;
    let n = name.clone();
    blocking(move || sdr.delete_recording(&n)).await?;
    Ok(Json(json!({ "deleted": name })))
}

/// Il corpo di `POST /sdr/playback`.
#[derive(Debug, Deserialize)]
pub(crate) struct SdrPlaybackBody {
    name: Option<String>,
}

/// Riascolta una registrazione IQ come sorgente, o torna alla chiavetta (`name: null`).
#[utoipa::path(post, path = "/api/v1/sdr/playback", responses((status = 200, description = "lo stato"), (status = 403, description = "local_only"), (status = 409, description = "`sdr_refused`, message = no_input | not_found | bad_file | busy")))]
pub(crate) async fn sdr_playback(State(state): State<AppState>, _: Authed, Peer(peer): Peer, headers: HeaderMap, Json(body): Json<SdrPlaybackBody>) -> Result<Json<Value>, ApiError> {
    let sdr = sdr_of(&state)?;
    crate::routes::settings_only_from_this_pc(peer, &headers)?;
    let st = blocking(move || sdr.playback(body.name)).await?;
    Ok(Json(json!(st)))
}

/// Il corpo di `POST /sdr/calibrate`.
#[derive(Debug, Deserialize)]
pub(crate) struct SdrCalibrateBody {
    reference_hz: u64,
    #[serde(default)]
    seconds: Option<f32>,
}

/// Taratura dei ppm: misura una portante nota per qualche secondo e propone la correzione (non la applica).
#[utoipa::path(post, path = "/api/v1/sdr/calibrate", responses((status = 200, description = "`{reference_hz, measured_hz, error_ppm, snr_db, found, current_ppm, suggested_ppm}`"), (status = 403, description = "local_only"), (status = 409, description = "`sdr_refused`, message = no_receiver | transmitting | busy | out_of_range | playback")))]
pub(crate) async fn sdr_calibrate(State(state): State<AppState>, _: Authed, Peer(peer): Peer, headers: HeaderMap, Json(body): Json<SdrCalibrateBody>) -> Result<Json<Value>, ApiError> {
    let sdr = sdr_of(&state)?;
    crate::routes::settings_only_from_this_pc(peer, &headers)?;
    if !(MEMORY_FREQ_HZ.0..=MEMORY_FREQ_HZ.1).contains(&body.reference_hz) {
        return Err(refused("out_of_range".into()));
    }
    let secs = body.seconds.filter(|s| s.is_finite()).unwrap_or(3.0).clamp(1.0, 10.0);
    let r = blocking(move || sdr.calibrate(body.reference_hz, secs)).await?;
    Ok(Json(json!(r)))
}

/// Il corpo di `POST /sdr/scanner`.
#[derive(Debug, Deserialize)]
pub(crate) struct SdrScannerBody {
    action: String,
    #[serde(default)]
    index: Option<usize>,
}

/// Memorie e scansione: `start`, `stop`, `tune` (con `index`), `follow` (torna a seguire la stazione). Solo da questo PC.
#[utoipa::path(post, path = "/api/v1/sdr/scanner", responses((status = 200, description = "lo stato"), (status = 403, description = "local_only"), (status = 409, description = "`sdr_refused`, message = no_receiver | no_memories | transmitting | rx_split | playback | bad_action")))]
pub(crate) async fn sdr_scanner(State(state): State<AppState>, _: Authed, Peer(peer): Peer, headers: HeaderMap, Json(body): Json<SdrScannerBody>) -> Result<Json<Value>, ApiError> {
    let sdr = sdr_of(&state)?;
    crate::routes::settings_only_from_this_pc(peer, &headers)?;
    let st = blocking(move || sdr.scanner(&body.action, body.index)).await?;
    Ok(Json(json!(st)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_values_are_checked_one_by_one() {
        let ok = SdrSettings::default();
        assert_eq!(ok.validate(), Ok(()));
        let with = |f: &dyn Fn(&mut SdrSettings)| {
            let mut s = SdrSettings::default();
            f(&mut s);
            s.validate()
        };
        assert_eq!(with(&|s| s.gain_db = Some(49.6)), Ok(()));
        assert_eq!(with(&|s| s.gain_db = Some(0.0)), Ok(()));
        assert_eq!(with(&|s| s.gain_db = Some(49.7)), Err("gain_db".into()));
        assert_eq!(with(&|s| s.gain_db = Some(-1.0)), Err("gain_db".into()));
        assert_eq!(with(&|s| s.gain_db = Some(f32::NAN)), Err("gain_db".into()));
        assert_eq!(with(&|s| s.ppm = 200), Ok(()));
        assert_eq!(with(&|s| s.ppm = -201), Err("ppm".into()));
        assert_eq!(with(&|s| s.offset_hz = -1_000_000), Ok(()));
        assert_eq!(with(&|s| s.offset_hz = 1_000_001), Err("offset_hz".into()));
        assert_eq!(with(&|s| s.serial = Some("x".repeat(65))), Err("serial".into()));
        assert_eq!(with(&|s| s.serial = Some("00\n01".into())), Err("serial".into()));
        assert_eq!(with(&|s| s.digital_gain_db = 40.5), Err("digital_gain_db".into()));
        assert_eq!(with(&|s| s.digital_gain_db = -20.0), Ok(()));
        assert_eq!(with(&|s| s.groups.voice.high_hz = 300), Err("groups.voice".into()));
        assert_eq!(with(&|s| s.groups.digital.high_hz = 6_001), Err("groups.digital".into()));
        assert_eq!(with(&|s| s.groups.other.low_hz = 3_001), Err("groups.other".into()));
        assert_eq!(with(&|s| s.sample_rate = 960_000), Ok(()));
        assert_eq!(with(&|s| s.sample_rate = 3_200_000), Err("sample_rate".into()));
        assert_eq!(with(&|s| { s.sample_rate = 960_000; s.offset_hz = 460_000 }), Ok(()));
        assert_eq!(with(&|s| { s.sample_rate = 960_000; s.offset_hz = -461_000 }), Err("offset_hz".into()));
        assert_eq!(with(&|s| { s.fm.wide = true; s.sample_rate = 1_920_000; s.offset_hz = 900_000 }), Err("offset_hz".into()));
        assert_eq!(with(&|s| { s.fm.wide = true; s.offset_hz = 500_000 }), Ok(()));
        assert_eq!(with(&|s| s.cw = SdrCw { enabled: true, agc: SdrAgc::Fast, pitch_hz: 600, width_hz: 200 }), Ok(()));
        assert_eq!(with(&|s| s.cw.width_hz = 60), Err("cw".into()));
        assert_eq!(with(&|s| s.agc_times.slow.release_ms = 10.0), Err("agc_times".into()));
        assert_eq!(with(&|s| s.squelch.level_db = -101.0), Err("squelch".into()));
        assert_eq!(with(&|s| s.fm.deemphasis_us = 75), Ok(()));
        assert_eq!(with(&|s| s.monitor.level = -0.1), Err("monitor".into()));
        assert_eq!(with(&|s| { s.names.insert("0001".into(), "x".repeat(41)); }), Err("names".into()));
        assert_eq!(with(&|s| { s.names.insert("0001".into(), "Tetto".into()); }), Ok(()));
        let named = SdrSettings { names: [(" 0001 ".to_string(), " Tetto ".to_string()), ("0002".into(), "  ".into())].into(), ..ok.clone() }.normalized();
        assert_eq!(named.names.len(), 1);
        assert_eq!(named.name_of(Some("0001")), Some("Tetto"));
        assert_eq!(SdrSettings { serial: Some("  ".into()), ..ok.clone() }.normalized().serial, None);
        assert_eq!(SdrSettings { serial: Some(" 0001 ".into()), ..ok }.normalized().serial.as_deref(), Some("0001"));
    }

    #[test]
    fn the_second_round_values_are_checked_too() {
        let with = |f: &dyn Fn(&mut SdrSettings)| {
            let mut s = SdrSettings::default();
            f(&mut s);
            s.normalized().validate()
        };
        assert_eq!(with(&|s| s.clean.nb.level = 101.0), Err("clean.nb".into()));
        assert_eq!(with(&|s| s.clean.nr.level = f32::NAN), Err("clean.nr".into()));
        assert_eq!(with(&|s| s.clean.notch.freq_hz = 50), Err("clean.notch".into()));
        // il notch automatico non sui modi digitali
        assert_eq!(with(&|s| { s.clean.notch.auto = true; s.clean.notch.groups.digital = true }), Err("clean.notch".into()));
        assert_eq!(with(&|s| { s.clean.notch.auto = true; s.clean.notch.enabled = true }), Ok(()));
        assert_eq!(with(&|s| s.rtl_tcp.enabled = true), Err("rtl_tcp".into()), "acceso senza indirizzo");
        assert_eq!(with(&|s| { s.rtl_tcp.enabled = true; s.rtl_tcp.host = " 192.168.1.20 ".into() }), Ok(()));
        assert_eq!(with(&|s| { s.rtl_tcp.enabled = true; s.rtl_tcp.host = "pc casa".into() }), Err("rtl_tcp".into()));
        assert_eq!(with(&|s| { s.rtl_tcp.enabled = true; s.rtl_tcp.host = "radio.local".into(); s.rtl_tcp.port = 0 }), Err("rtl_tcp".into()));
        let two = |s: &mut SdrSettings| {
            s.multi.enabled = true;
            s.multi.assignments = vec![SdrAssign { serial: "A1".into(), bands: vec!["20m".into(), "40m".into()] }, SdrAssign { serial: "B2".into(), bands: vec!["2m".into()] }];
        };
        assert_eq!(with(&two), Ok(()));
        assert_eq!(with(&|s| { two(s); s.multi.assignments[1].bands.push("20m".into()) }), Err("multi".into()), "una banda su due chiavette");
        assert_eq!(with(&|s| { two(s); s.multi.assignments[1].serial = "A1".into() }), Err("multi".into()), "stesso numero di serie");
        assert_eq!(with(&|s| { two(s); s.multi.assignments[0].bands = vec!["11m".into()] }), Err("multi".into()));
        assert_eq!(with(&|s| { two(s); s.rtl_tcp.enabled = true; s.rtl_tcp.host = "x".into() }), Err("multi".into()), "non con rtl_tcp");
        assert_eq!(with(&|s| s.multi.enabled = true), Err("multi".into()), "acceso senza chiavette");
        assert_eq!(with(&|s| s.recording.max_mb = 0), Err("recording".into()));
        assert_eq!(with(&|s| s.recording.folder = Some("registrazioni".into())), Err("recording".into()), "cartella non assoluta");
        assert_eq!(with(&|s| s.recording.max_seconds = 3_601), Err("recording".into()));
        assert_eq!(with(&|s| s.rx_split.shift_hz = 125_000_000), Ok(()));
        assert_eq!(with(&|s| s.rx_split.shift_hz = -1_000_000_001), Err("rx_split".into()));
        assert_eq!(with(&|s| s.memories = vec![SdrMemory { name: "Ponte".into(), freq_hz: 145_600_000, mode: "fm".into() }]), Ok(()));
        assert_eq!(with(&|s| s.memories = vec![SdrMemory { name: "x".into(), freq_hz: 145_600_000, mode: "DSTAR".into() }]), Err("memories".into()));
        assert_eq!(with(&|s| s.memories = vec![SdrMemory { name: "x".into(), freq_hz: 2_000_000_000, mode: "FM".into() }]), Err("memories".into()));
        assert_eq!(with(&|s| s.scanner.dwell_ms = 100), Err("scanner".into()));
        assert_eq!(sdr_band_of(14_074_000), Some("20m"));
        assert_eq!(sdr_band_of(145_500_000), Some("2m"));
        assert_eq!(sdr_band_of(100_000_000), None);
        // tutto spento di fabbrica
        let d = SdrSettings::default();
        assert!(!d.clean.nb.enabled && !d.clean.nr.enabled && !d.clean.notch.enabled && !d.rtl_tcp.enabled && !d.multi.enabled && !d.rx_split.enabled && d.memories.is_empty());
    }

    #[test]
    fn an_old_or_partial_file_takes_the_defaults_for_what_is_missing() {
        let s: SdrSettings = serde_json::from_str(r#"{"ppm": 3, "groups": {"voice": {"agc": "fast", "low_hz": 100, "high_hz": 3000}}, "futura": 1}"#).unwrap();
        assert_eq!(s.ppm, 3);
        assert_eq!(s.groups.voice, SdrModeGroup { agc: SdrAgc::Fast, low_hz: 100, high_hz: 3_000 });
        assert_eq!(s.groups.digital, SdrModeGroups::default().digital);
        assert_eq!(s.offset_hz, 50_000);
        let json = serde_json::to_value(SdrSettings::default()).unwrap();
        assert_eq!(json["gain_db"], Value::Null);
        assert_eq!(json["groups"]["digital"]["agc"], "off");
        // il file di prima (senza l'interruttore) vale spento: l'SDR in prova parte solo se lo si accende
        let old: SdrSettings = serde_json::from_str(r#"{"gain_db": 28.0, "ppm": 0}"#).unwrap();
        assert!(!old.enabled && old.autostart);
        assert_eq!(old.sample_rate, 2_400_000);
        assert_eq!(old.fm, SdrFm::default());
    }
}

/// Lo stato del ricevitore SDR diretto (chiavetta RTL-SDR).
#[utoipa::path(get, path = "/api/v1/sdr/status", responses((status = 200, description = "`{state, device, branch, message, dial_hz, mode, devices, dongles, level_dbfs, clipped, samples, enabled, overload, cpu_pct, dropped, errors, driver, monitor, monitor_error, sample_rate}`: state = disabled | held | off | opening | connected | no_device | retrying | failed; branch = direct_sampling | hf_converter | tuner"), (status = 404, description = "Solo con il motore proprio (sdr_unavailable)")))]
pub(crate) async fn sdr_status(State(state): State<AppState>, _: Authed) -> Result<Json<Value>, ApiError> {
    let sdr: Arc<dyn SdrControl> = state.sdr.clone().ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "sdr_unavailable"))?;
    Ok(Json(json!(sdr.status())))
}
