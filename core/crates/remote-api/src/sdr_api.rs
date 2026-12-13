//! Il ricevitore SDR diretto (chiavetta RTL-SDR): stato, impostazioni (`sdr.json`) e prova della chiavetta, letti e scritti tramite chi
//! li gestisce (il programma `aurora`).
//!
//! - `GET /api/v1/sdr/status` non tocca mai la chiavetta: lo stato e' gia' pronto in memoria, aggiornato dal thread di ricezione;
//! - `GET`/`PUT /api/v1/sdr/settings`: le impostazioni, controllate qui ([`SdrSettings::validate`]); la scrittura solo da questo PC,
//!   come le altre Impostazioni;
//! - `POST /api/v1/sdr/test`: la prova passo per passo (trovata, si apre, arrivano i campioni, livello), solo da questo PC.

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

/// Le impostazioni della chiavetta (`sdr.json`). Ogni chiave che manca vale il suo valore di base (`#[serde(default)]`): un file vecchio
/// o incompleto si legge sempre.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SdrSettings {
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
}

impl Default for SdrSettings {
    fn default() -> Self {
        SdrSettings { gain_db: None, ppm: 0, bias_tee: false, offset_hz: 50_000, serial: None, digital_gain_db: 0.0, groups: SdrModeGroups::default() }
    }
}

impl SdrSettings {
    /// Controlla i valori; l'errore e' il nome della voce sbagliata (`gain_db`, `ppm`, `offset_hz`, `serial`, `digital_gain_db`,
    /// `groups.digital`...), che l'interfaccia traduce.
    pub fn validate(&self) -> Result<(), String> {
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
        Ok(())
    }

    /// Lo stesso, con il numero di serie ripulito (spazi tolti, vuoto = la prima chiavetta).
    pub fn normalized(mut self) -> SdrSettings {
        self.serial = self.serial.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        self
    }
}

/// A che punto e' il ricevitore.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SdrState {
    /// L'ingresso RTL-SDR non e' quello scelto: il ricevitore e' spento.
    #[default]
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
        assert_eq!(SdrSettings { serial: Some("  ".into()), ..ok.clone() }.normalized().serial, None);
        assert_eq!(SdrSettings { serial: Some(" 0001 ".into()), ..ok }.normalized().serial.as_deref(), Some("0001"));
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
    }
}

/// Lo stato del ricevitore SDR diretto (chiavetta RTL-SDR).
#[utoipa::path(get, path = "/api/v1/sdr/status", responses((status = 200, description = "`{state, device, branch, message, dial_hz, mode, devices}`: state = off | opening | connected | no_device | retrying | failed; branch = direct_sampling | hf_converter | tuner"), (status = 404, description = "Solo con il motore proprio (sdr_unavailable)")))]
pub(crate) async fn sdr_status(State(state): State<AppState>, _: Authed) -> Result<Json<Value>, ApiError> {
    let sdr: Arc<dyn SdrControl> = state.sdr.clone().ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "sdr_unavailable"))?;
    Ok(Json(json!(sdr.status())))
}
