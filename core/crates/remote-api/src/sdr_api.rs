//! Il ricevitore SDR diretto (chiavetta RTL-SDR): lo stato che la rotta `GET /api/v1/sdr/status` legge da chi lo gestisce (il
//! programma `aurora`). La rotta non tocca mai la chiavetta: lo stato e' gia' pronto in memoria, aggiornato dal thread di ricezione.

use std::sync::Arc;

use axum::{Json, extract::State, http::StatusCode};
use serde::Serialize;
use serde_json::{Value, json};

use crate::{
    AppState,
    routes::{ApiError, Authed},
};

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
}

/// Chi gestisce il ricevitore SDR.
pub trait SdrControl: Send + Sync {
    fn status(&self) -> SdrStatus;
}

/// Lo stato del ricevitore SDR diretto (chiavetta RTL-SDR).
#[utoipa::path(get, path = "/api/v1/sdr/status", responses((status = 200, description = "`{state, device, branch, message, dial_hz, mode, devices}`: state = off | opening | connected | no_device | retrying | failed; branch = direct_sampling | hf_converter | tuner"), (status = 404, description = "Solo con il motore proprio (sdr_unavailable)")))]
pub(crate) async fn sdr_status(State(state): State<AppState>, _: Authed) -> Result<Json<Value>, ApiError> {
    let sdr: Arc<dyn SdrControl> = state.sdr.clone().ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "sdr_unavailable"))?;
    Ok(Json(json!(sdr.status())))
}
