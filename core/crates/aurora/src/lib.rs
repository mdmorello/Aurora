//! Collega motore, log, autenticazione e API in un unico processo.

use std::{
    future::Future,
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

/// Il core ha finito di chiudersi (PTT spento, radio spenta se scelto, porte liberate): il programma aspetta questo prima di uscire.
pub static CORE_STOPPED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub mod antivirus;
pub mod audio_control;
pub mod backup;
pub mod diagnostica;
pub mod band_hop;
pub mod history;
pub mod last_dial;
pub mod lorenzo_phone;
pub mod online;
pub mod rapporti;
pub mod sdr_input;
pub mod support;
pub mod updates;
pub mod wanted;

use audio_spectrum::run_capture_tapped;
use auth::{DeviceStore, SystemClock};
use aurora_core::{Bus, Engine, EngineIo, Event};
use axum::{http::StatusCode, routing::any};
use dxcc::DxccDb;
use engine_jtdx::{enrich::SharedWorked, worked::WorkedLog};
use engine_sim::{SimConfig, SimEngine};
use logbook::{adif::Station, Logbook};
use qso_export::{Exporter, Target};
use rig_control::{schedule::Schedule, table::FrequencyTable, Rig};
use qso_engine::{Automation, AutomationConfig, Limits, Rules};
use remote_api::{build_router, AppState, TxPolicy};
use tokio::{net::TcpListener, sync::broadcast, task::JoinHandle};
use tower_http::services::{ServeDir, ServeFile};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineKind {
    /// Stazione simulata, senza radio.
    Sim,
    /// Il motore proprio di Aurora (crate `ft8`): ascolta l'ingresso audio e decodifica da solo, senza JTDX. Per ora in sola ricezione.
    Native,
}

/// Chi sa installare un aggiornamento (il programma Windows lo da' alla partenza).
#[derive(Clone)]
pub struct UpdateInstallerHandle(pub Arc<dyn remote_api::UpdateInstaller>);

impl std::fmt::Debug for UpdateInstallerHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "UpdateInstallerHandle")
    }
}

/// La finestra «Salva con nome» del sistema (il programma Windows la da' alla partenza): la pagina di esportazione salva il log ADIF dove si vuole.
#[derive(Clone)]
pub struct SaveDialogHandle(pub remote_api::SaveFileDialog);

/// La finestra «Apri file» del sistema (dal programma Windows): serve a scegliere il database di Log4OM2 dalle Impostazioni.
#[derive(Clone)]
pub struct OpenDialogHandle(pub remote_api::OpenFileDialog);

impl std::fmt::Debug for OpenDialogHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "OpenDialogHandle")
    }
}

impl std::fmt::Debug for SaveDialogHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "SaveDialogHandle")
    }
}

/// Apre la cartella dei crash (dal programma Windows).
#[derive(Clone)]
pub struct CrashFolderHandle(pub remote_api::OpenCrashFolder);

impl std::fmt::Debug for CrashFolderHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "CrashFolderHandle")
    }
}

#[derive(Debug, Clone)]
pub struct Config {
    /// Se presente, la pagina propone «Installa ora» per le versioni nuove e l'API sa installarle.
    pub update_installer: Option<UpdateInstallerHandle>,
    /// Se presente, «Salva ADIF…» apre la finestra «Salva con nome» del programma (solo dal PC stesso).
    pub save_dialog: Option<SaveDialogHandle>,
    pub open_dialog: Option<OpenDialogHandle>,
    /// Se presente, Impostazioni > Aggiornamenti mostra «Apri la cartella dei crash» (solo dal PC stesso).
    pub crash_folder: Option<CrashFolderHandle>,
    pub bind: SocketAddr,
    pub data_dir: PathBuf,
    pub ui_dir: Option<PathBuf>,
    pub engine: EngineKind,
    /// Durata del ciclo del simulatore, in millisecondi.
    pub cycle_ms: u64,
    /// Cookie di sessione con attributo `Secure`: da attivare quando si arriva in HTTPS (Tailscale, Cloudflare).
    pub secure_cookie: bool,
    /// Dove l'hub ascolta il flusso di JTDX (il server UDP primario di JTDX va puntato qui).
    pub udp_listen: SocketAddr,
    /// A chi l'hub inoltra il flusso identico (per esempio GridTracker2 su 127.0.0.1:2333).
    pub udp_forward: Vec<SocketAddr>,
    /// Consente i comandi che fanno trasmettere JTDX (Reply). Predefinito: no.
    pub allow_tx: bool,
    /// Parte del nome dell'ingresso audio da cui ricavare la cascata (vuoto: nessuna cattura audio).
    pub audio_device: Option<String>,
    /// Per quanti giorni si ricordano i messaggi ricevuti nello storico (0 = per sempre).
    pub history_days: u32,
    /// Con JTDX: chiede il Replay dei decode correnti appena lo vede. Spento per impostazione predefinita: aprendo
    /// Aurora non si rivedono le stazioni ricevute prima. Se acceso, chi riceve il flusso (GridTracker2) le riceve di
    /// nuovo, marcate come "non nuove".
    pub replay_on_connect: bool,
    /// File `cty.dat` per riconoscere il paese di ogni stazione. Senza, niente paese ne' novita'.
    pub cty_path: Option<PathBuf>,
    /// La cartella dei contest dei modi testuali distribuiti con Aurora (`*.contest`, `macros/`, `dom/`), copiati la prima volta.
    pub contest_defaults: Option<PathBuf>,
    /// La cartella dei contest a cartella inclusi nell'installatore (`contest/<nome>/`, sola lettura): `AURORA_CONTEST_FOLDERS`.
    /// Quelli dell'utente stanno in `<dati>/contest/<nome>/` e sostituiscono i pari nome.
    pub contest_folders: Option<PathBuf>,
    /// Log ADIF dei QSO gia' fatti, per segnalare nuovi DXCC, zone e griglie.
    pub worked_adif: Option<PathBuf>,
    /// Salvaguardie dell'automazione dei QSO: si impostano solo qui, sul PC.
    pub auto_limits: Limits,
    /// Log esterni che ricevono ogni QSO come ADIF su UDP (attenzione ai doppioni con il server UDP secondario di JTDX).
    pub export_udp: Vec<SocketAddr>,
    /// File ADIF a cui aggiungere ogni QSO (oltre a `aurora_log.adi` nella cartella dei dati, che il motore proprio scrive sempre).
    pub export_file: Option<PathBuf>,
    /// Potenza in watt da scrivere in `TX_PWR` di ogni QSO (`AURORA_TX_POWER`); vuota come in JTDX con «Save Tx power» spento.
    pub tx_power: Option<String>,
    /// Comando della radio via OmniRig (la stessa che usa JTDX): cambio banda dall'interfaccia.
    pub rig_omnirig: bool,
    /// Comando della radio via Hamlib (`rigctld`): tutte le radio. Si configura dalla scheda Radio delle impostazioni (`radio.json`).
    pub rig_hamlib: bool,
    /// Durata del codice di associazione, in secondi (60-3600).
    pub pair_ttl_secs: u64,
    /// Accesso senza codice per le prove (solo rete di casa). Spento per impostazione predefinita.
    pub open_access: bool,
    /// Chi arriva da questo PC entra senza codice (programma Windows). Dall'ambiente: `AURORA_TRUST_LOCAL=1`.
    pub local_trust: bool,
    /// Il motore proprio decodifica in ombra dall'audio e si confronta con JTDX. Dall'ambiente: `AURORA_NATIVE_DECODE=1`.
    pub native_decode: bool,
    /// Salva ogni periodo in WAV (`recordings` nella cartella dei dati) per provare il decoder. Dall'ambiente: `AURORA_NATIVE_RECORD=1`.
    pub native_record: bool,
    /// Uscita audio per la trasmissione (parte del nome). Dall'ambiente: `AURORA_AUDIO_OUT_DEVICE`.
    pub audio_out_device: Option<String>,
    /// Metodo del PTT: `rts`, `dtr`, `omnirig` o `vox` (di base `vox`). Dall'ambiente: `AURORA_PTT_METHOD`.
    pub ptt_method: String,
    /// Porta seriale del PTT per `rts` e `dtr` (`COM9`). Dall'ambiente: `AURORA_PTT_PORT`.
    pub ptt_port: Option<String>,
    /// Database SQLite di Log4OM2, letto solo in lettura per mostrare gli ultimi QSO.
    pub log4om_db: Option<PathBuf>,
    /// `log4om_db` l'ha trovato da solo il programma Windows (`AURORA_LOG4OM_DB_AUTO=1`): la scelta fatta nelle Impostazioni vince.
    /// Scritto a mano in aurora.env invece vince lui.
    pub log4om_db_auto: bool,
    /// Con il motore proprio: Aurora manda a `udp_forward` il flusso WSJT-X che mandava JTDX (Heartbeat, Status, Decode, QSO Logged...).
    /// Di base acceso; `AURORA_UDP_EMIT=0` lo spegne. Con il motore JTDX non serve: l'hub inoltra i pacchetti di JTDX.
    pub udp_emit: bool,
    /// `AcceptUDPRequests` di JTDX: i comandi di GridTracker (Reply, HaltTx, FreeText...) arrivano ad Aurora. `AURORA_UDP_ACCEPT=1`.
    pub udp_accept_requests: bool,
    /// `AcceptUDPReplyMessages` di JTDX: 1 solo CQ, 2 CQ e 73, 3 tutti. `AURORA_UDP_ACCEPT_REPLY`.
    pub udp_accept_reply: u8,
    /// `EnableUDP1adifSending` di JTDX: dopo il QSO Logged manda anche il Logged ADIF. `AURORA_UDP_ADIF=1`.
    pub udp_adif: bool,
}

#[derive(Debug)]
pub enum StartError {
    BadConfig(String),
    Io(String),
    Storage(String),
}

impl std::fmt::Display for StartError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StartError::BadConfig(e) => write!(f, "configurazione non valida: {e}"),
            StartError::Io(e) => write!(f, "errore di rete o di disco: {e}"),
            StartError::Storage(e) => write!(f, "errore di archiviazione: {e}"),
        }
    }
}

impl std::error::Error for StartError {}

impl Config {
    /// Valori predefiniti (stazione simulata, trasmissione chiusa).
    pub fn defaults() -> Config {
        Config {
            update_installer: None,
            save_dialog: None,
            open_dialog: None,
            crash_folder: None,
            bind: SocketAddr::from(([127, 0, 0, 1], 8787)),
            data_dir: PathBuf::from("data"),
            ui_dir: None,
            engine: EngineKind::Sim,
            cycle_ms: 15_000,
            secure_cookie: false,
            udp_listen: SocketAddr::from(([127, 0, 0, 1], 2334)),
            udp_forward: Vec::new(),
            allow_tx: true,
            audio_device: None,
            history_days: 30,
            replay_on_connect: false,
            cty_path: None,
            contest_defaults: None,
            contest_folders: None,
            worked_adif: None,
            auto_limits: Limits::default(),
            export_udp: Vec::new(),
            export_file: None,
            tx_power: None,
            rig_omnirig: false,
            rig_hamlib: false,
            pair_ttl_secs: 600,
            open_access: false,
            local_trust: false,
            native_decode: false,
            native_record: false,
            audio_out_device: None,
            ptt_method: "vox".to_string(),
            ptt_port: None,
            log4om_db: None,
            log4om_db_auto: false,
            udp_emit: true,
            udp_accept_requests: false,
            udp_accept_reply: 1,
            udp_adif: false,
        }
    }

    pub fn from_env() -> Result<Config, StartError> {
        Self::from_lookup(|k| std::env::var(k).ok())
    }

    /// Legge la configurazione da una funzione di ricerca (testabile senza toccare l'ambiente).
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Config, StartError> {
        let bind_text = get("AURORA_BIND").unwrap_or_else(|| "127.0.0.1:8787".to_string());
        let bind = bind_text
            .parse()
            .map_err(|_| StartError::BadConfig(format!("AURORA_BIND non e' un indirizzo valido: {bind_text}")))?;
        let engine = match get("AURORA_ENGINE").as_deref() {
            None | Some("sim") => EngineKind::Sim,
            Some("jtdx") => return Err(StartError::BadConfig("AURORA_ENGINE=jtdx non esiste piu': Aurora ha il suo motore (AURORA_ENGINE=native)".into())),
            Some("native") => EngineKind::Native,
            Some(other) => return Err(StartError::BadConfig(format!("AURORA_ENGINE sconosciuto: {other}"))),
        };
        let cycle_ms = match get("AURORA_SIM_CYCLE_MS") {
            None => 15_000,
            Some(v) => v
                .parse()
                .map_err(|_| StartError::BadConfig(format!("AURORA_SIM_CYCLE_MS non e' un numero: {v}")))?,
        };
        let udp_listen = match get("AURORA_UDP_LISTEN") {
            None => Config::defaults().udp_listen,
            Some(v) => v
                .parse()
                .map_err(|_| StartError::BadConfig(format!("AURORA_UDP_LISTEN non e' un indirizzo valido: {v}")))?,
        };
        let mut udp_forward = Vec::new();
        for part in get("AURORA_UDP_FORWARD").unwrap_or_default().split(',').map(str::trim).filter(|p| !p.is_empty()) {
            udp_forward.push(
                part.parse()
                    .map_err(|_| StartError::BadConfig(format!("AURORA_UDP_FORWARD contiene un indirizzo non valido: {part}")))?,
            );
        }
        let replay_on_connect = match get("AURORA_REPLAY_ON_CONNECT").as_deref() {
            None | Some("0" | "false") => false,
            Some("1" | "true") => true,
            Some(other) => {
                return Err(StartError::BadConfig(format!("AURORA_REPLAY_ON_CONNECT deve essere 0 o 1, non {other}")));
            }
        };
        let mut export_udp = Vec::new();
        for part in get("AURORA_EXPORT_UDP").unwrap_or_default().split(',').map(str::trim).filter(|p| !p.is_empty()) {
            export_udp.push(
                part.parse()
                    .map_err(|_| StartError::BadConfig(format!("AURORA_EXPORT_UDP contiene un indirizzo non valido: {part}")))?,
            );
        }
        let defaults = Limits::default();
        let auto_limits = Limits {
            max_consecutive_cycles: positive(&get, "AURORA_AUTO_MAX_CYCLES", defaults.max_consecutive_cycles)?,
            max_per_day: positive(&get, "AURORA_AUTO_MAX_PER_DAY", defaults.max_per_day)?,
            dead_man_secs: u64::from(positive(&get, "AURORA_AUTO_DEAD_MAN_SECS", u32::try_from(defaults.dead_man_secs).unwrap_or(120))?),
            run_unattended: match get("AURORA_AUTO_UNATTENDED").as_deref() {
                None | Some("0") => false,
                Some("1") => true,
                Some(other) => return Err(StartError::BadConfig(format!("AURORA_AUTO_UNATTENDED deve essere 0 o 1, non {other}"))),
            },
        };
        Ok(Config {
            update_installer: None,
            save_dialog: None,
            open_dialog: None,
            crash_folder: None,
            bind,
            data_dir: PathBuf::from(get("AURORA_DATA_DIR").unwrap_or_else(|| "data".to_string())),
            ui_dir: get("AURORA_UI_DIR").map(PathBuf::from),
            engine,
            cycle_ms,
            secure_cookie: matches!(get("AURORA_SECURE_COOKIE").as_deref(), Some("1" | "true")),
            udp_listen,
            udp_forward,
            allow_tx: true,
            audio_device: get("AURORA_AUDIO_DEVICE").filter(|d| !d.trim().is_empty()),
            history_days: get("AURORA_HISTORY_DAYS").and_then(|d| d.trim().parse().ok()).unwrap_or(30),
            replay_on_connect,
            cty_path: get("AURORA_CTY_PATH").filter(|p| !p.trim().is_empty()).map(PathBuf::from),
            contest_defaults: get("AURORA_CONTEST_DEFAULTS").filter(|p| !p.trim().is_empty()).map(PathBuf::from),
            contest_folders: get("AURORA_CONTEST_FOLDERS").filter(|p| !p.trim().is_empty()).map(PathBuf::from),
            worked_adif: get("AURORA_WORKED_ADIF").filter(|p| !p.trim().is_empty()).map(PathBuf::from),
            auto_limits,
            log4om_db: get("AURORA_LOG4OM_DB").filter(|p| !p.trim().is_empty()).map(PathBuf::from),
            log4om_db_auto: get("AURORA_LOG4OM_DB_AUTO").is_some_and(|v| v.trim() == "1"),
            export_udp,
            open_access: match get("AURORA_OPEN_ACCESS").as_deref() {
                None | Some("0") => false,
                Some("1") => true,
                Some(other) => return Err(StartError::BadConfig(format!("AURORA_OPEN_ACCESS deve essere 0 o 1, non {other}"))),
            },
            local_trust: match get("AURORA_TRUST_LOCAL").as_deref() {
                None | Some("0") => false,
                Some("1") => true,
                Some(other) => return Err(StartError::BadConfig(format!("AURORA_TRUST_LOCAL deve essere 0 o 1, non {other}"))),
            },
            native_decode: match get("AURORA_NATIVE_DECODE").as_deref() {
                None | Some("0") => false,
                Some("1") => true,
                Some(other) => return Err(StartError::BadConfig(format!("AURORA_NATIVE_DECODE deve essere 0 o 1, non {other}"))),
            },
            native_record: match get("AURORA_NATIVE_RECORD").as_deref() {
                None | Some("0") => false,
                Some("1") => true,
                Some(other) => return Err(StartError::BadConfig(format!("AURORA_NATIVE_RECORD deve essere 0 o 1, non {other}"))),
            },
            audio_out_device: get("AURORA_AUDIO_OUT_DEVICE").filter(|d| !d.trim().is_empty()),
            ptt_method: match get("AURORA_PTT_METHOD").as_deref().map(str::to_lowercase).as_deref() {
                None | Some("") => "vox".to_string(),
                Some(m @ ("vox" | "rts" | "dtr" | "omnirig")) => m.to_string(),
                Some(other) => return Err(StartError::BadConfig(format!("AURORA_PTT_METHOD sconosciuto: {other} (vox, rts, dtr, omnirig)"))),
            },
            ptt_port: get("AURORA_PTT_PORT").filter(|p| !p.trim().is_empty()),
            pair_ttl_secs: match get("AURORA_PAIR_TTL_SECS") {
                None => 600,
                Some(v) => v
                    .trim()
                    .parse::<u64>()
                    .ok()
                    .filter(|n| (60..=3600).contains(n))
                    .ok_or_else(|| StartError::BadConfig(format!("AURORA_PAIR_TTL_SECS deve essere tra 60 e 3600, non {v}")))?,
            },
            rig_omnirig: match get("AURORA_RIG").as_deref() {
                None | Some("none") | Some("") | Some("hamlib") => false,
                Some("omnirig") => true,
                Some(other) => return Err(StartError::BadConfig(format!("AURORA_RIG deve essere none, omnirig o hamlib, non {other}"))),
            },
            rig_hamlib: get("AURORA_RIG").as_deref() == Some("hamlib"),
            export_file: get("AURORA_EXPORT_FILE").filter(|p| !p.trim().is_empty()).map(PathBuf::from),
            tx_power: get("AURORA_TX_POWER").map(|p| p.trim().to_string()).filter(|p| !p.is_empty()),
            udp_emit: flag(&get, "AURORA_UDP_EMIT", true)?,
            udp_accept_requests: flag(&get, "AURORA_UDP_ACCEPT", false)?,
            udp_accept_reply: match get("AURORA_UDP_ACCEPT_REPLY").as_deref().map(str::trim) {
                None | Some("") => 1,
                Some(v) => v
                    .parse::<u8>()
                    .ok()
                    .filter(|n| (1..=3).contains(n))
                    .ok_or_else(|| StartError::BadConfig(format!("AURORA_UDP_ACCEPT_REPLY deve essere 1, 2 o 3, non {v}")))?,
            },
            udp_adif: flag(&get, "AURORA_UDP_ADIF", false)?,
        })
    }
}

pub struct RunningServer {
    pub addr: SocketAddr,
    pub state: AppState,
    task: JoinHandle<()>,
}

impl RunningServer {
    /// Attende la fine del server (dopo il segnale di spegnimento).
    pub async fn join(self) {
        let _ = self.task.await;
    }
}

/// La scelta dell'accesso senza codice fatta dal PC (Impostazioni > Smartphone/Tablet): acceso di base (scelta del proprietario, 2026-11-08:
/// sulla rete di casa niente codice); spento solo se il file dice «0». Da internet il codice resta sempre (`is_home_network`).
const OPEN_ACCESS_FILE: &str = "accesso-libero.txt";

fn read_open_access(path: &Path) -> bool {
    std::fs::read_to_string(path).map_or(true, |s| s.trim() != "0")
}

fn open_storage(data_dir: &Path, pair_ttl_secs: u64) -> Result<(Arc<DeviceStore>, Arc<Logbook>), StartError> {
    std::fs::create_dir_all(data_dir).map_err(|e| StartError::Io(format!("{}: {e}", data_dir.display())))?;
    let auth = DeviceStore::open(&data_dir.join("devices.db"), Arc::new(SystemClock))
        .map_err(|e| StartError::Storage(e.to_string()))?
        .with_code_ttl(pair_ttl_secs);
    let logbook = Logbook::open(&data_dir.join("logbook.db")).map_err(|e| StartError::Storage(e.to_string()))?;
    Ok((Arc::new(auth), Arc::new(logbook)))
}

/// Il nome del paese DXCC di un nominativo da `cty.dat` (9M2EZR: West Malaysia); `None` se il prefisso non c'e'.
fn country_of(db: &DxccDb, call: &str) -> Option<String> {
    db.lookup(call).map(|l| db.entity(l.entity).name.clone()).filter(|n| !n.trim().is_empty())
}

/// Carica `cty.dat`; se manca o non e' leggibile Aurora parte lo stesso, senza paese ne' novita'.
fn load_dxcc(path: Option<&Path>) -> Option<Arc<DxccDb>> {
    let path = path?;
    match DxccDb::from_file(path) {
        Ok(db) => {
            tracing::info!("cty.dat letto: {} paesi", db.len());
            if db.skipped_headers() > 0 {
                tracing::warn!("cty.dat: {} paesi scartati perche' l'intestazione non e' valida (con i loro prefissi)", db.skipped_headers());
            }
            Some(Arc::new(db))
        }
        Err(e) => {
            tracing::warn!("paesi DXCC non attivi: {e}");
            None
        }
    }
}

/// Dove vanno i QSO registrati e da dove si leggono quelli gia' fatti.
///
/// Destinatari: i server UDP di `AURORA_EXPORT_UDP`, il file di `AURORA_EXPORT_FILE` e, con il motore proprio, `aurora_log.adi` nella cartella
/// dei dati (senza JTDX non c'e' il suo `wsjtx_log.adi`, che Aurora non tocca mai). Lista dei lavorati: `AURORA_WORKED_ADIF` (di norma
/// `wsjtx_log.adi` di JTDX) e il file di Aurora, se c'e'.
fn export_targets(config: &Config) -> (Vec<Target>, Vec<PathBuf>) {
    let own = config.data_dir.join(OWN_LOG_FILE);
    let mut targets: Vec<Target> = config.export_udp.iter().map(|a| Target::UdpAdif(*a)).collect();
    if config.engine == EngineKind::Native {
        targets.push(Target::File(own.clone()));
    }
    if let Some(file) = &config.export_file
        && !targets.contains(&Target::File(file.clone()))
    {
        targets.push(Target::File(file.clone()));
    }
    let mut worked: Vec<PathBuf> = config.worked_adif.iter().cloned().collect();
    if (config.engine == EngineKind::Native || own.is_file()) && !worked.contains(&own) {
        worked.push(own);
    }
    (targets, worked)
}

/// Apre le impostazioni del motore proprio. Se il file di Aurora non c'e' ancora, i valori iniziali vengono dal `JTDX.ini` (una volta sola) e,
/// per il primo server UDP, da `AURORA_UDP_FORWARD` quando JTDX puntava all'ascolto di Aurora (vedi `engine_settings::import_from_ini`).
///
/// I destinatari del riquadro «Integrazioni» (`UdpDestinations`) partono, una volta sola, dagli indirizzi dell'ambiente: `AURORA_UDP_FORWARD` oltre il
/// primo (flusso WSJT-X, con il Logged ADIF se il server primario lo riceve) e `AURORA_EXPORT_UDP` (record ADIF). Poi vale il file.
fn open_engine_settings(config: &Config) -> Arc<remote_api::engine_settings::EngineSettingsStore> {
    use remote_api::engine_settings::{import_from_ini, interpret, seed_destinations, EngineSettingsStore, FILE_NAME, UDP_DESTINATIONS};
    let (listen, forward, export) = (config.udp_listen, config.udp_forward.clone(), config.export_udp.clone());
    Arc::new(EngineSettingsStore::open(&config.data_dir.join(FILE_NAME), move || {
        let mut seed = import_from_ini(&Default::default(), listen, &forward);
        let r = interpret(&seed);
        // il secondo server delle impostazioni riceve gia' l'ADIF: lo stesso indirizzo dell'ambiente non diventa un altro destinatario
        let export: Vec<SocketAddr> = export.into_iter().filter(|a| r.secondary != Some(*a)).collect();
        seed.insert(UDP_DESTINATIONS.to_string(), seed_destinations(&forward, &export, r.adif_to_primary));
        seed
    }))
}

/// I destinatari del QSO adesso: il secondo server delle impostazioni (regola anti-doppione di `engine_settings::export_udp_targets`), i
/// destinatari del riquadro «Integrazioni» che vogliono l'ADIF su UDP o l'XML di N1MM, poi i file e le altre uscite fisse di `base`. Gli
/// indirizzi di `AURORA_EXPORT_UDP` sono gia' nel riquadro (valori iniziali): non si aggiungono di nuovo.
fn live_targets(base: &[Target], reports: &remote_api::engine_settings::Reports) -> Vec<Target> {
    let mut out: Vec<Target> = remote_api::engine_settings::export_udp_targets(&[], reports).into_iter().map(Target::UdpAdif).collect();
    for d in &reports.destinations {
        let Some(addr) = d.addr() else { continue };
        if d.adif && !out.contains(&Target::UdpAdif(addr)) {
            out.push(Target::UdpAdif(addr));
        }
        if d.n1mm && !out.contains(&Target::N1mmXml(addr)) {
            out.push(Target::N1mmXml(addr));
        }
    }
    out.extend(base.iter().filter(|t| !matches!(t, Target::UdpAdif(_) | Target::N1mmXml(_))).cloned());
    // salvataggio ADIF automatico: copia in piu' nella cartella scelta, solo con la casella accesa e una cartella (il file della cartella dei dati resta)
    if reports.adif_auto_save && !reports.adif_folder.is_empty() {
        let copy = Target::File(PathBuf::from(&reports.adif_folder).join(OWN_LOG_FILE));
        if !out.contains(&copy) {
            out.push(copy);
        }
    }
    // log ADIF di un altro programma (#162): si aggiunge in coda; se e' lo stesso file di un'altra uscita (file di Aurora, copia, AURORA_EXPORT_FILE)
    // non si aggiunge una seconda volta (un solo percorso di registrazione per ciascun log)
    if let Some(file) = &reports.ext_adif_file {
        let ext = PathBuf::from(file);
        let same = |t: &Target| matches!(t, Target::File(p) if same_file_path(p, &ext));
        if !out.iter().any(same) {
            out.push(Target::File(ext));
        }
    }
    out
}

/// Due percorsi dello stesso file, anche scritti diversi (maiuscole su Windows, `/` e `\`).
fn same_file_path(a: &Path, b: &Path) -> bool {
    let norm = |p: &Path| {
        let s = p.to_string_lossy().replace('/', "\\").trim_end_matches('\\').to_string();
        if cfg!(windows) { s.to_lowercase() } else { s }
    };
    norm(a) == norm(b)
}

/// Gli indirizzi dei destinatari accesi con «Rimanda i QSO persi» e con l'ADIF su UDP o l'XML di N1MM, e il server UDP secondario se ha
/// la sua casella accesa.
fn resend_targets(reports: &remote_api::engine_settings::Reports) -> Vec<SocketAddr> {
    let mut out: Vec<SocketAddr> = reports.destinations.iter().filter(|d| d.enabled && d.resend && (d.adif || d.n1mm)).filter_map(|d| d.addr()).collect();
    // il server UDP secondario (quello di Log4OM nella scheda «Programmi collegati») con la sua casella
    if reports.secondary_resend
        && let Some(addr) = reports.secondary
        && !out.contains(&addr)
    {
        out.push(addr);
    }
    out
}

/// Come ascoltare i QSO degli altri log. Non si ascolta sulle porte dove Aurora manda i QSO a un programma su questo PC (server primario e
/// secondario, destinatari del riquadro «Integrazioni») ne' su quella dei comandi UDP: sarebbero i propri QSO di ritorno.
fn log_in_config(reports: &remote_api::engine_settings::Reports, own_port: u16) -> qso_export::inbound::InboundConfig {
    let mut forbidden = vec![own_port];
    let local = |a: &SocketAddr| a.ip().is_loopback() || a.ip().is_unspecified() || a.ip().is_multicast();
    forbidden.extend(reports.primary.iter().chain(reports.secondary.iter()).filter(|a| local(a)).map(SocketAddr::port));
    forbidden.extend(reports.destinations.iter().filter(|d| d.enabled).filter_map(|d| d.addr()).filter(local).map(|a| a.port()));
    forbidden.sort_unstable();
    forbidden.dedup();
    qso_export::inbound::InboundConfig { enabled: reports.log_in_port.is_some(), port: reports.log_in_port.unwrap_or(0), lan: reports.log_in_lan, forbidden }
}

/// Cosa serve all'emettitore UDP: tutto cio' che, se cambia, lo fa riavviare.
#[derive(Clone, Debug, PartialEq, Eq)]
struct UdpSettings {
    targets: Vec<SocketAddr>,
    /// I destinatari del riquadro «Integrazioni» che vogliono il flusso binario o il Logged ADIF.
    destinations: Vec<udp_emitter::Destination>,
    call: String,
    grid: String,
    tx_power: String,
    accept_requests: bool,
    accept_reply: u8,
    send_adif: bool,
}

/// Con il motore proprio vale il primo server delle impostazioni (piu' gli indirizzi di `AURORA_UDP_FORWARD` oltre il primo); senza impostazioni
/// (non succede con il motore proprio) valgono i valori dell'ambiente.
fn udp_settings(config: &Config, store: Option<&remote_api::engine_settings::EngineSettingsStore>, call: &str, grid: &str) -> UdpSettings {
    let base = UdpSettings {
        targets: config.udp_forward.clone(),
        destinations: Vec::new(),
        call: call.to_string(),
        grid: grid.to_string(),
        tx_power: config.tx_power.clone().unwrap_or_default(),
        accept_requests: config.udp_accept_requests,
        accept_reply: config.udp_accept_reply,
        send_adif: config.udp_adif,
    };
    match store {
        Some(store) => {
            let r = store.reports();
            // gli indirizzi di `AURORA_UDP_FORWARD` oltre il primo sono gia' nel riquadro «Integrazioni» (valori iniziali): non si aggiungono di nuovo
            UdpSettings {
                targets: remote_api::engine_settings::forward_targets(&[], &r),
                destinations: emitter_destinations(&r.destinations),
                accept_requests: r.accept_requests,
                accept_reply: r.accept_reply,
                send_adif: r.adif_to_primary,
                ..base
            }
        }
        None => base,
    }
}

/// I destinatari dell'emettitore tra quelli del riquadro «Integrazioni»: chi vuole il flusso binario o il Logged ADIF, con le opzioni multicast.
fn emitter_destinations(list: &[remote_api::engine_settings::UdpDestination]) -> Vec<udp_emitter::Destination> {
    list.iter()
        .filter(|d| d.wsjtx || d.logged_adif)
        .filter_map(|d| {
            let addr = d.addr()?;
            Some(udp_emitter::Destination {
                addr,
                stream: d.wsjtx,
                logged_adif: d.logged_adif,
                multicast: d.multicast.then(|| udp_emitter::Multicast { ttl: d.ttl, interface: d.interface() }),
            })
        })
        .collect()
}

/// Colore RGB come testo `#rrggbb` per la pagina.
fn hex_color(rgb: Option<[u8; 3]>) -> Option<String> {
    rgb.map(|[r, g, b]| format!("#{r:02x}{g:02x}{b:02x}"))
}

/// Cosa fa Aurora dei comandi in ingresso che non sono di trasmissione (arrivano solo con «accetta le richieste UDP» acceso).
fn external_hook(bus: &Bus, controls: &Arc<engine_native::NativeControls>, state: &AppState) -> Arc<dyn Fn(udp_emitter::External) + Send + Sync> {
    use udp_emitter::External;
    let (events, controls, state) = (bus.events(), Arc::clone(controls), state.clone());
    Arc::new(move |external| match external {
        External::Highlight { call, background, foreground, last_only } => {
            let _ = events.send(Event::HighlightCallsign { call, background: hex_color(background), foreground: hex_color(foreground), last_only });
        }
        External::Clear { window } => {
            // come «Cancella»: la pagina svuota le liste e il motore dimentica i messaggi ricordati per il doppio clic
            let _ = events.send(Event::ClearDecodes { window });
            let _ = controls.send(engine_native::TxCommand::Erase);
        }
        External::Location { grid } => {
            tracing::info!("Location via UDP: locatore della sessione {grid}");
            controls.set_session_grid(&grid);
            // senza trasmissione (nessuna uscita audio) la sequenza non c'e': vale comunque per lo Status
            let _ = controls.send(engine_native::TxCommand::SetMyGrid(grid));
        }
        External::Annotation { call, order } => {
            // l'ordinamento dei Hound della Fox dato da un programma esterno (registro della spedizione)
            let _ = controls.send(engine_native::TxCommand::Fox(aurora_core::FoxCommand::Annotate { call, order }));
        }
        External::SwitchConfiguration { name } => {
            tracing::info!("Switch Configuration via UDP ({name}) ignorato: Aurora non ha configurazioni con nome");
        }
        External::Configure(c) => {
            let (controls, state) = (Arc::clone(&controls), state.clone());
            tokio::spawn(async move { apply_configure(c, &controls, &state).await });
        }
    })
}

/// Configure (tipo 15) come `MainWindow::remote_configure` di WSJT-X, per cio' che Aurora ha: modo (FT8 o FT4), frequenza Rx, DX call e
/// locatore, «genera i messaggi». Tolleranza, sottomodo, modo veloce e periodo non esistono in FT8/FT4 di Aurora: si registrano e si ignorano.
async fn apply_configure(c: udp_emitter::Configure, controls: &Arc<engine_native::NativeControls>, state: &AppState) {
    if let Some(mode) = c.mode.as_deref().map(str::to_uppercase) {
        let current = controls.mode().name().to_uppercase();
        if !matches!(mode.as_str(), "FT8" | "FT4") {
            tracing::info!("Configure via UDP: modo {mode} non gestito, ignorato");
        } else if mode != current {
            if state.current_status().is_some_and(|s| s.transmitting) {
                tracing::info!("Configure via UDP: modo {mode} non cambiato durante la trasmissione");
            } else if let Err(e) = remote_api::switch_mode(state, &mode).await {
                tracing::warn!("Configure via UDP: cambio di modo a {mode} non riuscito: {e}");
            }
        }
    }
    if c.frequency_tolerance.is_some() || c.submode.is_some() || c.fast_mode {
        tracing::debug!("Configure via UDP: tolleranza, sottomodo e modo veloce non esistono in FT8/FT4, ignorati");
    }
    if let Some(period) = c.tr_period {
        let expected = match controls.mode().name() {
            "FT4" => 7,
            "FT8" => 15,
            _ => 60,
        };
        if period != expected {
            tracing::info!("Configure via UDP: periodo T/R {period} s non applicabile al modo in uso, ignorato");
        }
    }
    if let Some(hz) = c.rx_df {
        match state.active_rig() {
            Some(rig) => match tokio::task::spawn_blocking(move || rig.set_rx_frequency(hz)).await {
                Ok(Ok(())) => {}
                Ok(Err(e)) => tracing::info!("Configure via UDP: frequenza Rx {hz} Hz non impostata: {e}"),
                Err(_) => tracing::warn!("Configure via UDP: frequenza Rx non impostata"),
            },
            None => tracing::info!("Configure via UDP: nessun motore per la frequenza Rx"),
        }
    }
    let command = if c.dx_call.is_some() || c.dx_grid.is_some() {
        Some(engine_native::TxCommand::SetDx { call: c.dx_call, grid: c.dx_grid, generate: c.generate_messages })
    } else if c.generate_messages {
        Some(engine_native::TxCommand::GenMsgs)
    } else {
        None
    };
    if let Some(command) = command
        && let Err(e) = controls.send(command)
    {
        tracing::info!("Configure via UDP: DX e messaggi non impostati: {e}");
    }
}

/// Avvia l'emettitore; senza destinatari (primo server vuoto e nessun destinatario nel riquadro «Integrazioni») non parte nulla.
/// Il collegamento tra i TxInhibit dell'emettitore UDP e il blocco del PTT; tiene anche l'avviso «Tx bloccata» nello stato della stazione.
struct InhibitBridge {
    interlock: Arc<tx_native::TxInterlock>,
    controls: Arc<engine_native::NativeControls>,
}

impl InhibitBridge {
    fn publish(&self) {
        let s = self.interlock.snapshot();
        if s.inhibited {
            let alert = aurora_core::TxAlert { kind: aurora_core::TxAlertKind::Inhibited, detail: s.holder, value: None, limit: None };
            if !self.controls.tx_alerts().contains(&alert) {
                self.controls.raise_alert(alert, None);
            }
        } else {
            self.controls.clear_alert(aurora_core::TxAlertKind::Inhibited);
        }
    }
}

impl udp_emitter::InhibitControl for InhibitBridge {
    fn command(&self, controller: &str, ttl_ms: u32, station: &str) {
        self.interlock.command(controller, ttl_ms, station);
        self.publish();
    }

    fn invalid(&self, count: u32) {
        self.interlock.invalid(count);
    }

    fn tick(&self) {
        self.interlock.tick();
        self.publish();
    }

    fn snapshot(&self) -> udp_bridge::InhibitStatus {
        let s = self.interlock.snapshot();
        udp_bridge::InhibitStatus { inhibited: s.inhibited, source_station: s.holder, hold_rx: s.hold_rx, release_rx: s.release_rx, expiries: s.expiries, invalid: s.invalid, ..Default::default() }
    }
}

async fn start_udp_emitter(
    settings: &UdpSettings,
    bus: &Bus,
    controls: &Arc<engine_native::NativeControls>,
    state: &AppState,
    inhibit: &Arc<dyn udp_emitter::InhibitControl>,
) -> Option<udp_emitter::Emitter> {
    if settings.targets.is_empty() && settings.destinations.is_empty() {
        return None;
    }
    let mut emitter_config = udp_emitter::EmitterConfig::jtdx(settings.targets.clone());
    emitter_config.destinations = settings.destinations.clone();
    emitter_config.de_call = settings.call.clone();
    emitter_config.de_grid = settings.grid.clone();
    emitter_config.tx_power = settings.tx_power.clone();
    emitter_config.accept_requests = settings.accept_requests;
    emitter_config.accept_reply = settings.accept_reply;
    emitter_config.send_adif = settings.send_adif;
    let hooks = udp_emitter::EmitterHooks { on_external: Some(external_hook(bus, controls, state)), inhibit: Some(Arc::clone(inhibit)), ..Default::default() };
    let controls = Arc::clone(controls);
    match udp_emitter::Emitter::start_with(emitter_config, bus.subscribe_events(), bus.commands(), Arc::new(move || controls.tx_first()), hooks).await {
        Ok(emitter) => Some(emitter),
        Err(e) => {
            tracing::warn!("flusso UDP verso GridTracker non attivo: {e}");
            None
        }
    }
}

/// Il file ADIF di Aurora, nella cartella dei dati: stesso formato di `wsjtx_log.adi`.
const OWN_LOG_FILE: &str = "aurora_log.adi";
/// La frequenza scelta a mano quando non c'e' una radio comandabile (CAT), ricordata al riavvio.
const MANUAL_DIAL_FILE: &str = "frequenza-a-mano.txt";

/// La frequenza del motore all'avvio. Quella scelta a mano vale solo senza CAT (sistema «Nessuno»): con una radio configurata la frequenza
/// e' quella che la radio legge, e finche' non risponde resta 0 (la testata mostra «—»). Prima il file della frequenza a mano si leggeva
/// sempre: una frequenza scelta in una sessione senza radio (21,0726 MHz di uno spot) restava in testata con la radio su tutt'altra banda
/// finche' il CAT non era «collegato» (issue #55).
fn initial_dial(backend: rig_control::cat_config::Backend, manual: Option<u64>) -> u64 {
    if backend == rig_control::cat_config::Backend::None { manual.unwrap_or(0) } else { 0 }
}

/// La frequenza a mano si ricorda al riavvio solo senza CAT: con una radio configurata che in quel momento non risponde (spenta, in
/// riconnessione) vale per questa sessione e la sostituisce la prima lettura della radio.
fn keeps_manual_dial(backend: rig_control::cat_config::Backend) -> bool {
    backend == rig_control::cat_config::Backend::None
}

/// Una lettura della frequenza della radio per il motore (testata, `dial_hz` dello stato). Un panic nella lettura non ferma chi la segue:
/// il thread che rileggeva la radio moriva e la testata restava per sempre sull'ultima frequenza. Restituisce l'attesa prima della prossima
/// lettura: quattro volte il tempo che e' costata (OmniRig la chiede a un processo esterno), fra 0,1 e 3 s.
fn follow_dial_once(rig: &dyn rig_control::Rig, dial: &std::sync::atomic::AtomicU64) -> Duration {
    let started = std::time::Instant::now();
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| rig.frequency())) {
        Ok(Ok(hz)) if hz > 0 => dial.store(hz, std::sync::atomic::Ordering::Relaxed),
        Ok(_) => {}
        Err(_) => tracing::warn!("lettura della frequenza della radio interrotta da un errore interno: si riprova"),
    }
    (started.elapsed() * 4).clamp(Duration::from_millis(100), Duration::from_secs(3))
}

/// Da dove vengono i QSO gia' fatti: i file ADIF (`wsjtx_log.adi` di JTDX, `aurora_log.adi`), il log interno di Aurora (`logbook.db`) e, se
/// c'e', il log di Log4OM2 (sola lettura). Lo stesso QSO presente in piu' sorgenti conta una volta sola.
#[derive(Clone)]
struct LogSources {
    files: Vec<PathBuf>,
    logbook: Arc<Logbook>,
    /// Cambia a caldo dalle Impostazioni («Database di Log4OM»).
    log4om: Arc<std::sync::RwLock<Option<PathBuf>>>,
    /// Il filtro del log della scheda Generali (nominativo, griglia, data di partenza): cambia a caldo con le impostazioni.
    filter: Arc<std::sync::RwLock<engine_jtdx::worked::LogFilter>>,
}

/// Le impostazioni della scheda Sequenza come le vuole la sequenza dei QSO del motore proprio.
fn sequence_settings(r: &remote_api::engine_settings::Reports) -> engine_native::SequenceSettings {
    let mut s = engine_native::SequenceSettings::new([r.seq_answer_cq, r.seq_answer_in_call, r.seq_sent_r_report, r.seq_closing], r.seq_halt_reply_other, r.strict_directional_cq, r.watchdog_min, r.tx_qsy_allowed);
    s.rr73_marker = r.rr73_marker;
    s.call_prio_cq = r.call_prio_cq;
    s.max_distance = r.max_distance;
    s.autolog = r.autolog;
    s.log_after_73 = r.log_after_73;
    s.clear_dx = r.clear_dx;
    s.tx_until_73_min = r.tx_until_73_min;
    s.split_switch_only = r.split_switch_keeps_calling;
    s
}

/// Cio' che i servizi di rete devono sapere adesso.
fn reporting_config(r: &remote_api::engine_settings::Reports, tx_power: &str) -> reporting::Config {
    reporting::Config {
        call: r.call.clone(),
        grid: r.grid.clone(),
        tx_power: tx_power.to_string(),
        antenna: String::new(),
        psk: r.psk,
        dxsummit: r.dxsummit,
        wsprnet: r.wsprnet,
        tcp: r.tcp,
        eqsl: r.eqsl.then(|| reporting::EqslAccount { user: r.eqsl_user.clone(), nick: r.eqsl_nick.clone() }),
        wavelog: r.wavelog.then(|| reporting::WavelogAccount { url: r.wavelog_url.clone(), station_id: r.wavelog_station.clone() }),
        clublog: r.clublog.then(|| reporting::ClublogAccount { email: r.clublog_email.clone(), callsign: r.clublog_call.clone() }),
        qrz: r.qrz,
        qrz_call: r.qrz_call.clone(),
        hrdlog: hrdlog_account(r),
        lotw: r.lotw.then(|| reporting::LotwSetup { tqsl: r.lotw_tqsl.clone(), location: r.lotw_location.clone() }),
    }
}

/// HRDLOG.NET: l'account con le funzioni accese (ognuna con il suo interruttore); `None` se e' tutto spento.
fn hrdlog_account(r: &remote_api::engine_settings::Reports) -> Option<reporting::HrdlogAccount> {
    let onair = r.hrdlog_onair.then(|| reporting::HrdlogOnAir { freq_mode: r.hrdlog_onair_freq, radio: r.hrdlog_radio.clone(), lat: r.hrdlog_lat.clone(), lon: r.hrdlog_lon.clone(), status: r.hrdlog_status.clone() });
    let account = reporting::HrdlogAccount { callsign: r.hrdlog_call.clone(), send: r.hrdlog, update: r.hrdlog_update, delete: r.hrdlog_delete, udp: r.hrdlog_udp && !r.hrdlog, onair };
    (account.send || account.update || account.delete || account.udp || account.onair.is_some()).then_some(account)
}

/// Collega alle impostazioni gli invii verso l'esterno (PSK Reporter, spot DXSummit a richiesta, server TCP, eQSL, invio diretto dei QSO con la sua
/// coda `invii-in-coda.json` nella cartella dei dati), la registrazione del log (commento con rapporti e distanza,
/// modo) e la scrittura di `ALL.TXT`. Ogni invio ha il suo thread e i suoi tempi massimi: non ferma mai il motore.
fn wire_reporting(store: &Arc<remote_api::engine_settings::EngineSettingsStore>, bus: &Bus, controls: &Arc<engine_native::NativeControls>, data_dir: &Path, tx_power: String, prompt: Arc<remote_api::log_prompt::LogPrompt>, logbook: &Arc<Logbook>, dxcc: Option<Arc<DxccDb>>) {
    use remote_api::engine_settings::Feature;
    #[cfg(target_os = "linux")]
    let secrets: Arc<dyn reporting::secret::SecretStore> = Arc::new(reporting::secret::LinuxKeyringSecrets);
    #[cfg(not(target_os = "linux"))]
    let secrets: Arc<dyn reporting::secret::SecretStore> = Arc::new(reporting::secret::ProtectedFiles::new(data_dir));
    store.set_secrets(Arc::clone(&secrets));
    store.set_feature(Feature::AllTxt, true);
    let r = store.reports();
    controls.set_all_txt(r.all_txt, r.all_txt_debug);
    let endpoints = reporting::Endpoints { queue_file: Some(data_dir.join("invii-in-coda.json")), hrdlog_status_file: Some(data_dir.join("hrdlog-ultimo-stato.txt")), ..reporting::Endpoints::default() };
    let service = reporting::Service::spawn(bus, store.status(), secrets, endpoints, Arc::new(unix_secs), reporting_config(&r, &tx_power));
    store.set_reporting(Arc::clone(&service));
    {
        // i QSO partiti (TQSL, QRZ.com, Club Log, HRDLOG.NET) diventano «inviata» per quel servizio nella scheda QSL del QSO
        let book = Arc::clone(logbook);
        service.on_uploaded(Arc::new(move |key: &str, records: &[String]| {
            let today = logbook::adif::utc_date(unix_secs());
            match book.mark_sent(key, records, &today) {
                Ok(n) => tracing::debug!("invio {key}: {n} QSO segnati come inviati nel log"),
                Err(e) => tracing::warn!("invio {key}: QSO non segnati come inviati nel log: {e}"),
            }
        }));
    }
    {
        let (store, controls) = (Arc::clone(store), Arc::clone(controls));
        let mut changes = store.subscribe();
        tokio::spawn(async move {
            while changes.changed().await.is_ok() {
                let r = store.reports();
                controls.set_all_txt(r.all_txt, r.all_txt_debug);
                service.set_config(reporting_config(&r, &tx_power));
            }
        });
    }
    // un QSO concluso dal motore diventa un QSO registrato, con modo e commento come la finestra di registrazione di JTDX
    let (store, events, mut completed) = (Arc::clone(store), bus.events(), bus.subscribe_events());
    tokio::spawn(async move {
        let mut lag = aurora_core::lag::LagWatch::critical("QSO conclusi verso il log");
        loop {
            match completed.recv().await {
                Ok(Event::QsoCompleted(mut q)) => {
                    rapporti::nota_uso(2);
                    let r = store.reports();
                    let distance = match qso_native::history::grid_distance_km(&r.grid, &q.grid) {
                        0 => String::new(),
                        km => format!("{km} km"),
                    };
                    q.comment = logbook::adif::log_comment(&q.mode, &q.rst_sent, &q.rst_rcvd, &distance, r.report_in_comments, r.distance_in_comments);
                    q.mode = logbook::adif::log_mode(&q.mode, r.to_rtty);
                    // nome, citta' (e locatore, stato, paese se mancano) dalla ricerca QRZ.com/HamQTH (se accesa): al piu' 2,5 s in tutto, poi si registra senza
                    if let Some(p) = store.callbook_person(&q.call, unix_secs(), std::time::Duration::from_millis(2500)).await {
                        remote_api::engine_settings::apply_callbook(&mut q, &p);
                    }
                    // senza ricerca (o senza paese dalla ricerca) il paese viene da cty.dat: il QSO non va a log con il paese vuoto
                    if q.country.trim().is_empty()
                        && let Some(name) = dxcc.as_deref().and_then(|db| country_of(db, &q.call))
                    {
                        q.country = name;
                    }
                    // lo stato (per «nuovo stato»): dalla ricerca appena fatta o da quelle precaricate dall'interfaccia
                    if q.state.is_empty()
                        && let Some(st) = store.cached_state(&q.call)
                    {
                        q.state = st;
                    }
                    // «Richiedimi di loggare il QSO»: il QSO aspetta la conferma della finestra; con la coda piena il piu' vecchio va a log
                    if r.prompt_to_log {
                        tracing::info!("QSO con {} in attesa di conferma", q.call);
                        if let Some(oldest) = prompt.push(q) {
                            let _ = events.send(Event::QsoLogged(oldest));
                        }
                    } else {
                        // la voce spenta con QSO ancora in attesa: vanno a log, non si perdono
                        for waiting in prompt.drain() {
                            let _ = events.send(Event::QsoLogged(waiting));
                        }
                        let _ = events.send(Event::QsoLogged(q));
                    }
                }
                Ok(_) => {}
                Err(broadcast::error::RecvError::Lagged(n)) => lag.lost(n),
                Err(broadcast::error::RecvError::Closed) => break,
            }
        }
    });
}

/// Carica i QSO gia' fatti da tutte le sorgenti; una sorgente mancante o illeggibile vale come vuota (se ne parla nel registro), cosi' al
/// peggio non si segnalano novita' invece di fermare il programma.
fn load_worked(sources: &LogSources, db: &DxccDb) -> WorkedLog {
    let mut text = String::new();
    for path in &sources.files {
        match std::fs::read(path) {
            Ok(bytes) => {
                text.push_str(&String::from_utf8_lossy(&bytes));
                // un file che finisce senza <EOR> non deve fondersi con il primo record del file dopo: <EOH> azzera il record in corso
                text.push_str("\n<EOH>\n");
            }
            // il file di Aurora non c'e' finche' non si registra il primo QSO: non e' un problema
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && path.file_name().is_some_and(|n| n == OWN_LOG_FILE) => {}
            Err(e) => tracing::warn!("log dei QSO non letto ({}): {e}", path.display()),
        }
    }
    let filter = sources.filter.read().map(|f| f.clone()).unwrap_or_default();
    let mut log = WorkedLog::new();
    for q in aurora_core::adif::parse_qsos(&text).iter().filter(|q| filter.accepts(q)) {
        log.add_adif_qso(q, db);
    }
    match sources.logbook.all_qsos() {
        Ok(rows) => {
            for q in rows.iter().filter(|q| filter.accepts(q)) {
                log.add_adif_qso(q, db);
            }
        }
        Err(e) => tracing::warn!("log interno non letto: {e}"),
    }
    let log4om = sources.log4om.read().ok().and_then(|p| p.clone());
    if let Some(path) = &log4om {
        match logbook::log4om::read_all(path) {
            Ok(rows) => {
                for q in rows.iter().filter(|q| filter.accepts(q)) {
                    log.add_adif_qso(q, db);
                }
            }
            Err(e) => tracing::warn!("log di Log4OM2 non letto ({}): {e}", path.display()),
        }
    }
    tracing::info!("log letto: {} QSO", log.len());
    log
}

/// Rilegge le sorgenti e sostituisce i QSO gia' fatti condivisi (etichette delle decodifiche, scheda DXCC e statistiche guardano gli stessi).
/// Toglie i QSO cancellati dal log anche da `aurora_log.adi`, che serve per i «gia' lavorati». Log svuotato (`None`): il file si mette da
/// parte con la data (`aurora_log-AAAAMMGG-HHMMSS.adi`) invece di cancellarlo, cosi' nulla va perso.
fn forget_in_own_file(path: &Path, gone: Option<&[logbook::LogEntry]>) {
    if !path.exists() {
        return;
    }
    match gone {
        None => {
            let stamp = logbook::adif::utc_date(unix_secs()) + format!("-{:06}", unix_secs() % 86_400 / 3600 * 10_000 + unix_secs() % 3600 / 60 * 100 + unix_secs() % 60).as_str();
            let aside = path.with_file_name(format!("aurora_log-{stamp}.adi"));
            match std::fs::rename(path, &aside) {
                Ok(()) => tracing::info!("log svuotato: {} messo da parte come {}", path.display(), aside.display()),
                Err(e) => tracing::warn!("log svuotato ma {} non spostato: {e}", path.display()),
            }
        }
        Some(gone) if !gone.is_empty() => match std::fs::read_to_string(path) {
            Ok(text) => {
                let (kept, removed) = logbook::adif_without(&text, gone);
                if removed > 0 {
                    if let Err(e) = write_whole(path, &kept) {
                        tracing::warn!("{} non riscritto: {e}", path.display());
                    } else {
                        tracing::info!("{removed} QSO tolti anche da {}", path.display());
                    }
                }
            }
            Err(e) => tracing::warn!("{} non letto: {e}", path.display()),
        },
        Some(_) => {}
    }
}

/// Riscrive un file tutto insieme: il testo va in un file provvisorio accanto, che poi prende il posto di quello vero. Se la scrittura
/// si interrompe a meta' (disco pieno, programma chiuso) il file di prima resta intero.
fn write_whole(path: &Path, text: &str) -> std::io::Result<()> {
    let mut name = path.file_name().map(|n| n.to_os_string()).unwrap_or_default();
    name.push(".tmp");
    let tmp = path.with_file_name(name);
    let written = (|| {
        use std::io::Write;
        let mut file = std::fs::File::create(&tmp)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()
    })();
    let done = written.and_then(|()| std::fs::rename(&tmp, path));
    if done.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    done
}

/// Corregge in un file ADIF scritto da Aurora il QSO corretto nel log (stesso record, soli campi cambiati). Un file che non c'e' o che
/// non ha quel QSO resta com'e'.
fn correct_in_own_file(path: &Path, change: &logbook::LogChange) {
    if !path.exists() {
        return;
    }
    match std::fs::read_to_string(path) {
        Ok(text) => {
            let (fixed, changed) = logbook::adif_with_edit(&text, change);
            if changed > 0 && fixed != text {
                match write_whole(path, &fixed) {
                    Ok(()) => tracing::info!("QSO corretto anche in {}", path.display()),
                    Err(e) => tracing::warn!("{} non riscritto: {e}", path.display()),
                }
            }
        }
        Err(e) => tracing::warn!("{} non letto: {e}", path.display()),
    }
}

/// Rilegge i QSO gia' fatti. Le richieste che arrivano insieme (dopo un QSO ne arrivavano quattro nello stesso istante, e ogni volta si
/// rileggevano decine di migliaia di QSO piu' il log di Log4OM) si uniscono: se una rilettura e' gia' in corso, ne parte una sola alla fine.
/// La regione IARU di un paese DXCC: Europa e Africa nella 1, le Americhe nella 2, Oceania nella 3; l'Asia si divide (Medio Oriente, Caucaso,
/// Russia asiatica, Asia centrale e Mongolia nella 1, il resto nella 3). Hawaii e isole del Pacifico orientale stanno nella 2. Antartide: nessuna.
fn iaru_region(e: &dxcc::Entity) -> Option<&'static str> {
    let name = e.name.to_ascii_lowercase();
    const REGION2_PACIFIC: &[&str] = &["hawaii", "easter island", "juan fernandez", "galapagos", "clipperton", "revillagigedo", "malpelo", "cocos island", "san felix"];
    const REGION1_ASIA: &[&str] = &[
        "asiatic russia", "kazakhstan", "uzbekistan", "kyrgyzstan", "tajikistan", "turkmenistan", "mongolia", "georgia", "armenia", "azerbaijan",
        "asiatic turkey", "israel", "palestine", "jordan", "lebanon", "syria", "iraq", "kuwait", "saudi arabia", "united arab emirates", "qatar",
        "bahrain", "oman", "yemen", "cyprus", "sov mil order", "uk base areas",
    ];
    if REGION2_PACIFIC.iter().any(|n| name.contains(n)) {
        return Some("R2");
    }
    match e.continent.as_str() {
        "EU" | "AF" => Some("R1"),
        "NA" | "SA" => Some("R2"),
        "OC" => Some("R3"),
        "AS" => Some(if REGION1_ASIA.iter().any(|n| name.contains(n)) { "R1" } else { "R3" }),
        _ => None,
    }
}

/// Il file nella cartella dei dati con il database di Log4OM2 scelto nelle Impostazioni (una riga vuota = «non usarlo»).
const LOG4OM_CHOICE_FILE: &str = "log4om-db.txt";

/// Il database di Log4OM2 in uso e da dove viene: rilevamento automatico, aurora.env (bloccato) o scelta delle Impostazioni.
struct Log4omChoice {
    current: Arc<std::sync::RwLock<Option<PathBuf>>>,
    source: Arc<std::sync::RwLock<&'static str>>,
    locked: bool,
    file: PathBuf,
}

impl Log4omChoice {
    fn start(config: &Config) -> Log4omChoice {
        let file = config.data_dir.join(LOG4OM_CHOICE_FILE);
        let locked = config.log4om_db.is_some() && !config.log4om_db_auto;
        let (path, source) = match std::fs::read_to_string(&file) {
            Ok(text) if !locked => {
                let line = text.trim();
                if line.is_empty() { (None, "none") } else { (Some(PathBuf::from(line)), "chosen") }
            }
            _ => match &config.log4om_db {
                Some(p) => (Some(p.clone()), if locked { "env" } else { "auto" }),
                None => (None, "none"),
            },
        };
        Log4omChoice { current: Arc::new(std::sync::RwLock::new(path)), source: Arc::new(std::sync::RwLock::new(source)), locked, file }
    }

    fn control(&self, live: Option<(Arc<DxccDb>, SharedWorked, LogSources)>) -> remote_api::Log4omDbControl {
        let view = {
            let (current, source, locked) = (Arc::clone(&self.current), Arc::clone(&self.source), self.locked);
            Arc::new(move || {
                let path = current.read().ok().and_then(|p| p.clone());
                serde_json::json!({
                    "path": path.as_ref().map(|p| p.display().to_string()),
                    "exists": path.as_ref().is_some_and(|p| p.is_file()),
                    "source": source.read().map(|s| *s).unwrap_or("none"),
                    "locked": locked,
                })
            })
        };
        let get = Arc::clone(&view);
        let (current, source, file) = (Arc::clone(&self.current), Arc::clone(&self.source), self.file.clone());
        let set = Arc::new(move |path: Option<PathBuf>| -> Result<serde_json::Value, String> {
            let count = match &path {
                Some(p) => Some(logbook::log4om::check(p)?),
                None => None,
            };
            let line = path.as_ref().map(|p| p.display().to_string()).unwrap_or_default();
            std::fs::write(&file, format!("{line}\n")).map_err(|e| format!("{}: {e}", file.display()))?;
            if let Ok(mut c) = current.write() {
                *c = path.clone();
            }
            if let Ok(mut s) = source.write() {
                *s = if path.is_some() { "chosen" } else { "none" };
            }
            tracing::info!("database di Log4OM2: {}", if line.is_empty() { "non usato" } else { line.as_str() });
            // i QSO gia' fatti si rileggono subito: le etichette «gia' lavorato / nuovo» seguono il database nuovo
            if let Some((db, worked, sources)) = &live {
                refresh_worked(sources, db, worked);
            }
            let mut v = view();
            v["count"] = serde_json::json!(count);
            Ok(v)
        });
        remote_api::Log4omDbControl { get, set }
    }
}

/// Gli stati gia' lavorati con le bande: dal log di Aurora (colonna `state`) e da quello di Log4OM2 (stati USA), uniti.
fn worked_states(own: &Logbook, log4om: &std::sync::RwLock<Option<PathBuf>>) -> std::collections::BTreeMap<String, std::collections::BTreeSet<String>> {
    let mut out: std::collections::BTreeMap<String, std::collections::BTreeSet<String>> = std::collections::BTreeMap::new();
    for (st, band) in own.worked_states().unwrap_or_default() {
        out.entry(st).or_default().insert(band);
    }
    if let Some(path) = log4om.read().ok().and_then(|p| p.clone()) {
        for w in logbook::log4om::worked_states(&path).unwrap_or_default() {
            out.entry(w.state).or_default().extend(w.bands);
        }
    }
    out
}

/// Aggiunge alla risposta dei quadrati lavorati gli stati lavorati (log di Aurora + Log4OM2).
fn with_states(own: Arc<Logbook>, log4om: Arc<std::sync::RwLock<Option<PathBuf>>>, inner: Option<remote_api::WorkedMapProvider>) -> Option<remote_api::WorkedMapProvider> {
    let inner = inner?;
    Some(Arc::new(move || {
        let mut v = inner()?;
        let states: Vec<serde_json::Value> = worked_states(&own, &log4om).into_iter().map(|(state, bands)| serde_json::json!({ "state": state, "bands": bands })).collect();
        v["states"] = serde_json::json!(states);
        Ok(v)
    }))
}

/// Firma delle sorgenti dei QSO gia' fatti (file ADIF, database di Log4OM2, log interno, filtro): uguale = non e' cambiato nulla da leggere.
fn sources_signature(sources: &LogSources) -> String {
    use std::fmt::Write as _;
    let meta = |p: &Path| std::fs::metadata(p).map(|m| (m.len(), m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos()))).unwrap_or((0, 0));
    let mut sig = String::new();
    for f in &sources.files {
        let _ = write!(sig, "{:?}|", meta(f));
    }
    if let Some(path) = sources.log4om.read().ok().and_then(|p| p.clone()) {
        let _ = write!(sig, "{:?}|", meta(&path));
        for suffix in ["-wal", "-shm"] {
            let mut side = path.clone().into_os_string();
            side.push(suffix);
            let _ = write!(sig, "{:?}|", meta(Path::new(&side)));
        }
    }
    let _ = write!(sig, "{:?}|{:?}", sources.logbook.fingerprint().ok(), sources.filter.read().map(|f| f.clone()).unwrap_or_default());
    sig
}

static WORKED_SIGNATURE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// Per le richieste periodiche delle schede (statistiche, matrice DXCC, mappa): rilegge il log solo se le sorgenti sono cambiate. Con un log di
/// oltre centomila QSO la rilettura a ogni richiesta alzava la memoria a piu' di un gigabyte (rapporto E717EC9C, 685 letture in due giorni).
fn refresh_worked_if_changed(sources: &LogSources, db: &DxccDb, shared: &SharedWorked) {
    let sig = sources_signature(sources);
    if WORKED_SIGNATURE.lock().ok().is_some_and(|last| last.as_deref() == Some(sig.as_str())) {
        return;
    }
    refresh_worked(sources, db, shared);
}

fn refresh_worked(sources: &LogSources, db: &DxccDb, shared: &SharedWorked) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static RUNNING: AtomicBool = AtomicBool::new(false);
    static AGAIN: AtomicBool = AtomicBool::new(false);
    if RUNNING.swap(true, Ordering::SeqCst) {
        AGAIN.store(true, Ordering::SeqCst);
        return;
    }
    loop {
        AGAIN.store(false, Ordering::SeqCst);
        // la firma si prende prima di leggere: un cambiamento durante la lettura fa rileggere alla richiesta dopo
        let sig = sources_signature(sources);
        let fresh = load_worked(sources, db);
        if let Ok(mut last) = WORKED_SIGNATURE.lock() {
            *last = Some(sig);
        }
        if let Ok(mut w) = shared.write() {
            *w = fresh;
        }
        if !AGAIN.load(Ordering::SeqCst) {
            break;
        }
    }
    RUNNING.store(false, Ordering::SeqCst);
}

fn unix_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Frequenze salvate; un file mancante o non valido vale come tabella predefinita.
fn load_frequencies(path: &Path) -> FrequencyTable {
    let mut table = FrequencyTable::default();
    if let Ok(text) = std::fs::read_to_string(path) {
        // una tabella salvata prima delle regioni (una riga per banda e modo, quelle di allora) passa alla tabella di JTDX; una modificata dall'utente resta com'e'
        let loaded = serde_json::from_str::<Vec<rig_control::table::Entry>>(&text).map_err(|e| e.to_string()).and_then(|entries| table.set(FrequencyTable::upgraded(entries)).map_err(String::from));
        // il motivo nel registro, e il file messo da parte: prima l'avviso tornava a ogni avvio senza dire perche' (rapporti del
        // 2026-11-13, quindici avvii di fila) e la tabella dell'utente restava ignorata in silenzio
        // una o piu' righe sbagliate: si tengono le altre (la copia intera resta da parte) invece di buttare tutta la tabella
        let loaded = match loaded {
            Err(why) => match serde_json::from_str::<Vec<rig_control::table::Entry>>(&text) {
                Ok(entries) => {
                    let (good, dropped) = rig_control::table::keep_valid(FrequencyTable::upgraded(entries));
                    if !good.is_empty() && table.set(good).is_ok() {
                        let _ = std::fs::copy(path, path.with_extension("json.prima"));
                        tracing::warn!("frequenze: {dropped} righe non valide tolte da {} (copia intera in frequencies.json.prima)", path.display());
                        Ok(())
                    } else {
                        Err(why)
                    }
                }
                Err(_) => Err(why),
            },
            ok => ok,
        };
        if let Err(why) = loaded {
            let aside = path.with_extension("json.non-valido");
            let kept = std::fs::rename(path, &aside).is_ok();
            tracing::warn!(
                "frequenze non valide in {} ({why}): uso quelle predefinite{}",
                path.display(),
                if kept { format!("; il file e' stato messo da parte come {}", aside.display()) } else { String::new() }
            );
        }
    }
    table
}

#[derive(serde::Deserialize, serde::Serialize)]
struct ScheduleFile {
    enabled: bool,
    entries: Vec<rig_control::schedule::ScheduleEntry>,
}

fn load_schedule(path: &Path) -> Schedule {
    let mut schedule = Schedule::default();
    if let Ok(text) = std::fs::read_to_string(path) {
        let loaded = serde_json::from_str::<ScheduleFile>(&text)
            .map_err(|e| e.to_string())
            .and_then(|file| schedule.set(file.enabled, file.entries).map_err(String::from));
        if loaded.is_err() {
            tracing::warn!("programmazione non valida in {}: ignorata", path.display());
        }
    }
    schedule
}

fn load_pair_ttl(path: &Path, default: u64) -> u64 {
    let Ok(text) = std::fs::read_to_string(path) else { return default };
    match serde_json::from_str::<serde_json::Value>(&text).ok().and_then(|v| v["code_ttl_secs"].as_u64()) {
        Some(secs) if (60..=3600).contains(&secs) => secs,
        _ => {
            tracing::warn!("durata del codice non valida in {}: uso quella predefinita", path.display());
            default
        }
    }
}

fn save_settings(dir: &Path, auth: &DeviceStore, frequencies: &Mutex<FrequencyTable>, schedule: &Mutex<Schedule>) {
    if let Err(e) = std::fs::write(dir.join("pairing.json"), serde_json::json!({ "code_ttl_secs": auth.code_ttl_secs() }).to_string()) {
        tracing::warn!("durata del codice non salvata: {e}");
    }
    let table = frequencies.lock().unwrap_or_else(|p| p.into_inner());
    if let Ok(json) = serde_json::to_string(table.entries())
        && let Err(e) = std::fs::write(dir.join("frequencies.json"), json)
    {
        tracing::warn!("frequenze non salvate: {e}");
    }
    drop(table);
    let schedule = schedule.lock().unwrap_or_else(|p| p.into_inner());
    let file = ScheduleFile { enabled: schedule.enabled(), entries: schedule.entries().to_vec() };
    if let Ok(json) = serde_json::to_string(&file)
        && let Err(e) = std::fs::write(dir.join("schedule.json"), json)
    {
        tracing::warn!("programmazione non salvata: {e}");
    }
}

/// Ogni 15 secondi guarda l'ora UTC: al minuto di una riga porta la radio sulla banda, se non si trasmette.
/// Le voci delle funzioni di WSJT-X 3.x che il motore legge dai pulsanti: momento di avvio della decodifica FT8, full duplex, Wait features, verifica del Fox
/// e le opzioni dei decodificatori.
fn apply_wsjtx3_settings(controls: &engine_native::NativeControls, r: &remote_api::engine_settings::Reports) {
    use std::sync::atomic::Ordering;
    controls.set_decoder_start(engine_native::features::DecoderStart::parse(&r.ft8_decoder_start));
    controls.full_duplex.store(r.full_duplex, Ordering::Relaxed);
    controls.wait_features.store(r.wait_features, Ordering::Relaxed);
    controls.hound_auto.store(r.hound_auto, Ordering::Relaxed);
    controls.pounce_policy.store(engine_native::features::PouncePolicy::parse(&r.pounce_policy).code(), Ordering::Relaxed);
    controls.set_otp_settings(engine_native::features::OtpSettings { show: r.show_otp, verify: r.otp_verify, url: r.otp_url.clone() });
    apply_decode_settings(&r.decode);
    // «PC lento: automatico / sempre / mai» (riquadro «Decodifica»): vale subito per la porta dei servizi di contorno
    aurora_core::idle::set_mode(aurora_core::idle::SlowPcMode::parse(&r.slow_pc));
}

/// Le opzioni dei decodificatori (riquadro «Decodifica» della scheda Filtri) al motore proprio: valgono dal periodo che segue.
fn apply_decode_settings(d: &remote_api::engine_settings::DecodeOptions) {
    engine_native::decode_opts::set(engine_native::decode_opts::DecodeSettings {
        depth: d.depth,
        include_averaging: d.include_averaging,
        include_correlation: d.include_correlation,
        auto_clear_avg: d.auto_clear_avg,
        jt65_ap: d.jt65_ap,
        jt65_aggressive: d.jt65_aggressive,
        single_decode: d.single_decode,
        ftol_jt65: d.ftol_jt65,
        ftol_jt9: d.ftol_jt9,
        ftol_msk144: d.ftol_msk144,
        ftol_q65: d.ftol_q65,
        no_decode_without_radio: d.no_decode_without_radio,
    });
}

/// Lo stato del CAT per «Non decodificare a radio scollegata»: configurato (sistema diverso da «Nessuna») e collegato. Si legge solo lo stato
/// che il gestore del CAT tiene gia'; alla radio non si chiede ne' si scrive niente.
fn observe_cat_for_decoding(cat: &rig_control::cat::CatService, controls: &engine_native::NativeControls) {
    let configured = cat.backend() != rig_control::cat_config::Backend::None;
    let connected = configured && cat.status().state == rig_control::hamlib_rig::LinkState::Connected;
    controls.radio_gate.observe(configured, connected, aurora_core::clock::now_unix_ms());
}

/// Tutta la banda dei modi testuali (CW): il paese DXCC dei nominativi (bandiera e convalida) da `cty.dat`, e gli spot locali nel pannello
/// del DX Cluster di Aurora con la frequenza vera (radio + tono audio, in USB). Solo in locale: niente va in rete. Senza frequenza della radio
/// lo spot non si fa (non si saprebbe dove sta la stazione).
fn wire_band_decoder(digi: &Arc<mode_digi::DigiService>, cluster: &Arc<dx_cluster::ClusterService>, dial_hz: &Arc<std::sync::atomic::AtomicU64>, db: Option<Arc<DxccDb>>, logbook: &Arc<Logbook>, data_dir: &Path) {
    if let Some(db) = db {
        let lookup = Arc::clone(&db);
        digi.set_call_lookup(Arc::new(move |call: &str| lookup.lookup(call).map(|l| lookup.entity(l.entity).name.clone())));
        spawn_call_forms(Arc::clone(digi), Arc::clone(cluster), Arc::clone(logbook), data_dir.to_path_buf(), db);
    }
    // i notch dei modi testuali valgono per una frequenza della radio: cambiata, si tolgono
    let notch_dial = Arc::clone(dial_hz);
    digi.set_dial_source(Arc::new(move || notch_dial.load(std::sync::atomic::Ordering::Relaxed)));
    let (cluster, dial) = (Arc::clone(cluster), Arc::clone(dial_hz));
    // al piu' uno spot per nominativo e banda ogni 10 minuti (di nuovo se cambia frequenza di oltre 1 kHz o passa a chiamare CQ)
    let gate = Mutex::new(mode_digi::band::SpotGate::new());
    digi.set_spot_sink(Arc::new(move |s: mode_digi::band::BandSpot| {
        let radio = dial.load(std::sync::atomic::Ordering::Relaxed);
        if radio == 0 {
            return;
        }
        let khz = ((radio as f64 + f64::from(s.audio_hz)) / 100.0).round() / 10.0;
        let band = dx_cluster::spot::band_of_khz(khz).unwrap_or("?");
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64());
        if gate.lock().map(|mut g| g.allow(&s, band, khz, now)).unwrap_or(false) {
            cluster.add_own_spot(&s.call, khz, &s.comment(), "Aurora");
            // le stazioni verificate in CQ vanno anche ai programmi collegati al server spot locale (se acceso)
            if s.cq {
                cluster.rbn().publish_local(&s.call, khz, s.mode, s.snr_db, s.wpm, true);
            }
        }
    }));
}

/// Le forme dei nominativi per paese, per la convalida di tutta la banda: dal log di Aurora, dagli spot del DX Cluster e da `MASTER.SCP`
/// nella cartella dei dati (se c'e'). Servono solo al decodificatore di tutta la banda: si contano quando lavora (ascolto acceso in CW o PSK
/// con «tutta la banda») e poi al massimo ogni mezz'ora; in FT8 non si fa niente (prima: all'avvio e ogni mezz'ora, sempre).
fn spawn_call_forms(digi: Arc<mode_digi::DigiService>, cluster: Arc<dx_cluster::ClusterService>, logbook: Arc<Logbook>, data_dir: PathBuf, db: Arc<DxccDb>) {
    let spawned = std::thread::Builder::new().name("aurora-forme-nominativi".into()).spawn(move || {
        let mut last: Option<std::time::Instant> = None;
        loop {
            if !digi.band_in_use() || last.is_some_and(|t| t.elapsed() < Duration::from_secs(1_800)) {
                std::thread::sleep(Duration::from_secs(5));
                continue;
            }
            // PC lento: il conto (log intero, spot, MASTER.SCP) aspetta la fine della decodifica
            aurora_core::idle::wait_free_blocking(aurora_core::idle::MAX_WAIT);
            last = Some(std::time::Instant::now());
            let mut table = mode_digi::skim::forms::FormTable::new();
            let mut add = |call: &str| {
                let call = call.trim().to_ascii_uppercase();
                if let Some(l) = db.lookup(&call) {
                    table.add(&call, &db.entity(l.entity).name);
                }
            };
            if let Ok(qsos) = logbook.all_qsos() {
                qsos.iter().for_each(|q| add(&q.call));
            }
            cluster.spots_since(0, 100_000).iter().for_each(|s| add(&s.dx_call));
            for name in ["MASTER.SCP", "master.scp"] {
                if let Ok(text) = std::fs::read_to_string(data_dir.join(name)) {
                    text.lines().filter(|l| !l.starts_with('#')).for_each(|l| add(l));
                    break;
                }
            }
            tracing::debug!("forme dei nominativi: {} nominativi contati", table.len());
            digi.set_call_forms(table);
        }
    });
    if let Err(e) = spawned {
        tracing::warn!("forme dei nominativi non calcolate: {e}");
    }
}

/// «Cancella» premuta qui e frequenza Tx spostata a trasmissione in corso: come in WSJT-X il Clear va anche ai programmi collegati via UDP
/// (`band_activity_cleared` → `decodes_cleared`; finestra 2 = tutte e due, Aurora le svuota insieme) e il VFO di trasmissione segue il nuovo XIT
/// (`setXIT` a ogni cambio della frequenza Tx). Il CAT si comanda fuori dal ciclo del motore; piu' cambi ravvicinati si riassumono nell'ultimo.
fn wire_erase_and_split(controls: &Arc<engine_native::NativeControls>, bus: &Bus, cat: &Arc<rig_control::cat::CatService>) {
    let events = bus.events();
    controls.set_erase_hook(Arc::new(move || {
        let _ = events.send(Event::ClearDecodes { window: 2 });
    }));
    let (weak, cat) = (Arc::downgrade(controls), Arc::clone(cat));
    let busy = Arc::new((std::sync::atomic::AtomicBool::new(false), std::sync::atomic::AtomicBool::new(false)));
    controls.set_tx_audio_hook(Arc::new(move || {
        use std::sync::atomic::Ordering;
        busy.1.store(true, Ordering::SeqCst);
        if busy.0.swap(true, Ordering::SeqCst) {
            return;
        }
        let (weak, cat, worker) = (weak.clone(), Arc::clone(&cat), Arc::clone(&busy));
        let started = std::thread::Builder::new().name("aurora-split-xit".into()).spawn(move || {
            loop {
                while worker.1.swap(false, Ordering::SeqCst) {
                    let Some(controls) = weak.upgrade() else { break };
                    // durante la trasmissione (XIT cambiato) l'errore resta nel registro: il PTT e' gia' acceso, lo ferma solo l'operatore
                    if let Err(e) = cat_tx_audio(&cat, &controls) {
                        tracing::warn!("split non seguito durante la trasmissione: {e}");
                    }
                }
                worker.0.store(false, Ordering::SeqCst);
                // un cambio arrivato mentre si chiudeva: si riprende, se nessun altro l'ha gia' fatto
                if !worker.1.load(Ordering::SeqCst) || worker.0.swap(true, Ordering::SeqCst) {
                    break;
                }
            }
        });
        if started.is_err() {
            busy.0.store(false, Ordering::SeqCst);
        }
    }));
}

/// La verifica in linea del codice OTP del Fox (Hound classico, `processSFoxVerification`/`handleVerifyMsg` di WSJT-X): la richiesta parte in un thread
/// a parte; l'esito va nello stato della stazione (pagina Stazione) e, come in WSJT-X, diventa una riga tra i decode («CALL verified» o «CALL invalid»).
fn wire_fox_verifier(controls: &Arc<engine_native::NativeControls>, bus: &Bus) {
    let (weak, events) = (Arc::downgrade(controls), bus.events());
    let ids = Arc::new(std::sync::atomic::AtomicU64::new(1_900_000_000));
    controls.set_otp_hook(Arc::new(move |otp: engine_native::features::FoxOtp| {
        let Some(controls) = weak.upgrade() else { return };
        let (events, ids) = (events.clone(), Arc::clone(&ids));
        let url = controls.otp_settings().url;
        std::thread::spawn(move || {
            let fetch = online_info::foxcheck::FoxFetch { user_agent: format!("Aurora/{}", aurora_core::version::APP_VERSION) };
            match online_info::foxcheck::check(&fetch, &url, &otp.call, otp.slot_start_ms, &otp.code) {
                Ok(verified) => {
                    tracing::info!("verifica del Fox {}: {}", otp.call, if verified { "verificato" } else { "non valido" });
                    controls.set_fox_verification(Some(aurora_core::FoxVerification { call: otp.call.clone(), verified }));
                    let _ = events.send(Event::Decode(aurora_core::DecodedMessage {
                        id: ids.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
                        time_ms: (otp.slot_start_ms % 86_400_000) as u32,
                        snr: 0,
                        delta_time: 0.0,
                        freq_hz: otp.freq_hz,
                        text: format!("{} {}", otp.call, if verified { "verified" } else { "invalid" }),
                        ..Default::default()
                    }));
                }
                Err(e) => tracing::warn!("verifica del Fox {} non riuscita: {e}", otp.call),
            }
        });
    }));
}

/// All'avvio la radio va sulla frequenza principale della sua banda per il modo in uso (scelta del proprietario, 2026-11-08): se il dial e' su
/// un'alternativa (14,090 in FT8) passa alla principale (14,074). Si aspetta che la radio risponda (al piu' due minuti); una volta sola.
/// L'ultima banda scelta (si ricorda tra un avvio e l'altro).
const LAST_BAND_FILE: &str = "ultima-banda.txt";

/// All'avvio, appena la radio risponde (controllo ogni 0,3 s, non piu' ogni 2): la radio torna sulla frequenza e nel modo dell'ultima volta
/// (`ultima-frequenza.json`); solo senza quel file (prima installazione) va sull'ultima banda scelta e li' sulla frequenza principale del modo in uso. Poi si tiene a mente la banda in uso, cosi' al prossimo avvio si riparte da quella (richiesta del proprietario
/// 2026-11-08: la banda e' l'ultima scelta, la frequenza sempre la principale della banda).
fn spawn_start_on_main_frequency(state: AppState, data_dir: std::path::PathBuf) {
    let band_file = data_dir.join(LAST_BAND_FILE);
    tokio::spawn(async move {
        let saved = std::fs::read_to_string(&band_file).ok().map(|t| t.trim().to_string()).filter(|t| !t.is_empty());
        let last_dial = last_dial::LastDial::load(&data_dir);
        let deadline = std::time::Instant::now() + Duration::from_secs(180);
        while std::time::Instant::now() < deadline {
            tokio::time::sleep(Duration::from_millis(300)).await;
            let Some(rig) = state.dial_rig() else { continue };
            let reader = Arc::clone(&rig);
            let Ok(Ok(hz)) = tokio::task::spawn_blocking(move || reader.frequency()).await else { continue };
            if hz == 0 {
                continue;
            }
            if state.is_transmitting() {
                break;
            }
            // dov'era la radio quando Aurora l'ha trovata: alla chiusura puo' tornarci
            if let Some(cat) = &state.cat {
                cat.remember_original(hz, radio_mode_of(&state));
            }
            // «All'avvio riporta la radio...» spento: Aurora non sposta la radio, la lascia dov'e' (si ricorda comunque dove sta, piu' sotto)
            if !state.cat.as_ref().map(|c| c.config().restore_on_start).unwrap_or(true) {
                break;
            }
            // la frequenza e il modo esatti dell'ultima volta (qualunque pagina: FT8, modi testuali, SSTV...): la radio torna li', non sulla
            // frequenza FT8 principale della banda (richiesta del proprietario 2026-11-14)
            if let Some(last) = &last_dial {
                // il VFO prima di scrivere frequenza e modo: con certe Icom (IC-756PRO) la radio si trovava sul VFO B dopo il riavvio
                let hamlib_rig = state.cat.clone().and_then(|c| c.hamlib().ok());
                let vfo_before = match &hamlib_rig {
                    Some(h) => {
                        let h = Arc::clone(h);
                        tokio::task::spawn_blocking(move || h.current_vfo()).await.ok().flatten()
                    }
                    None => None,
                };
                let (freq, mode) = last.restore_plan(hz, radio_mode_of(&state).as_deref());
                // «Modo per il CW» (richiesta #129): il modo del CW salvato l'ultima volta non si rimette all'avvio fuori dal CW (resterebbe sulla
                // pagina FT8); lo riscrive la pagina dei modi testuali quando si torna in CW. Con «Non cambiare» tutto come prima
                let mode = mode.filter(|m| {
                    let Some(cat) = &state.cat else { return true };
                    let config = cat.config();
                    cat.cw_active() || config.cw_mode == config.cat_mode || config.cw_mode.hamlib_name().is_none_or(|cw| !cw.eq_ignore_ascii_case(m))
                });
                if let Some(main) = freq {
                    let rig = Arc::clone(&rig);
                    match tokio::task::spawn_blocking(move || rig.set_frequency(main)).await {
                        Ok(Ok(())) => tracing::info!("avvio: radio riportata sull'ultima frequenza {main} Hz (era {hz} Hz)"),
                        other => tracing::warn!("avvio: ultima frequenza non impostata: {other:?}"),
                    }
                }
                // il modo della radio si comanda solo con Hamlib (gli altri collegamenti non hanno il comando generico)
                if let (Some(mode), Some(cat)) = (mode, state.cat.clone())
                    && let Ok(hamlib) = cat.hamlib()
                {
                    let wanted = mode.clone();
                    match tokio::task::spawn_blocking(move || hamlib.set_radio_mode(&wanted)).await {
                        Ok(Ok(())) => tracing::info!("avvio: radio riportata nel modo {mode}"),
                        other => tracing::warn!("avvio: modo della radio non impostato: {other:?}"),
                    }
                }
                // dopo le scritture: se il VFO e' cambiato da solo la radio torna dov'era (e il registro lo dice, per capire quale comando lo sposta)
                if let (Some(h), Some(before)) = (hamlib_rig, vfo_before) {
                    let wanted = before.clone();
                    let after = tokio::task::spawn_blocking(move || {
                        let now = h.current_vfo();
                        if now.as_deref().is_some_and(|n| n != wanted) { (now, Some(h.select_vfo(&wanted))) } else { (now, None) }
                    })
                    .await
                    .ok();
                    match after {
                        Some((Some(now), Some(Ok(())))) => tracing::info!("avvio: la radio era passata dal VFO {before} al VFO {now}: rimessa sul VFO {before}"),
                        Some((now, Some(Err(e)))) => tracing::warn!("avvio: la radio e' passata dal VFO {before} a {now:?} e non l'ho riportata: {}", e.0),
                        Some((Some(now), None)) => tracing::info!("avvio: VFO della radio {now}"),
                        _ => {}
                    }
                }
                break;
            }
            let mode = state.current_mode();
            let region = state.frequency_region();
            let target = {
                let table = state.frequencies.lock().unwrap_or_else(|p| p.into_inner());
                // la banda: l'ultima scelta, se nella tabella c'e' per questo modo; altrimenti quella su cui si trova la radio
                let band = saved.clone().filter(|b| table.frequency_in(region, b, &mode).is_some()).or_else(|| table.band_of(hz));
                band.and_then(|b| table.frequency_in(region, &b, &mode))
            };
            if let Some(main) = target.filter(|m| *m != hz) {
                match tokio::task::spawn_blocking(move || rig.set_frequency(main)).await {
                    Ok(Ok(())) => tracing::info!("avvio: radio portata sulla frequenza principale {main} Hz dell'ultima banda (era {hz} Hz)"),
                    other => tracing::warn!("avvio: frequenza principale non impostata: {other:?}"),
                }
            }
            break;
        }
        // da qui si ricordano la banda, la frequenza e il modo della radio (lettura ogni 5 s, si scrive solo quando cambiano e stanno fermi 10 s)
        let mut last = saved;
        let mut recorder = last_dial::DialRecorder::new(last_dial);
        loop {
            tokio::time::sleep(Duration::from_secs(5)).await;
            let Some(rig) = state.dial_rig() else { continue };
            let Ok(Ok(hz)) = tokio::task::spawn_blocking(move || rig.frequency()).await else { continue };
            if hz == 0 || state.is_transmitting() {
                continue;
            }
            if let Some(write) = recorder.observe(last_dial::LastDial { dial_hz: hz, radio_mode: radio_mode_of(&state) }, 2)
                && let Err(e) = write.save(&data_dir)
            {
                tracing::warn!("ultima frequenza non salvata: {e}");
            }
            let band = state.frequencies.lock().unwrap_or_else(|p| p.into_inner()).band_of(hz);
            if let Some(band) = band
                && last.as_deref() != Some(band.as_str())
            {
                let _ = std::fs::write(&band_file, &band);
                last = Some(band);
            }
        }
    });
}

/// Il modo della radio come lo riporta il CAT (`USB`, `PKTUSB`...); OmniRig non lo riporta.
fn radio_mode_of(state: &AppState) -> Option<String> {
    let cat = state.cat.as_ref()?;
    match cat.backend() {
        rig_control::cat_config::Backend::Omnirig | rig_control::cat_config::Backend::None => None,
        _ => cat.status().rig.and_then(|r| r.mode).filter(|m| !m.is_empty()),
    }
}

fn spawn_scheduler(state: AppState, rig: Arc<dyn Rig>) {
    tokio::spawn(async move {
        let mut last: Option<(u64, u8, u8)> = None;
        let mut tick = tokio::time::interval(Duration::from_secs(15));
        loop {
            tick.tick().await;
            let now = unix_secs();
            let (hour, minute) = rig_control::schedule::hm_of(now);
            let key = (now / 86_400, hour, minute);
            if last == Some(key) {
                continue;
            }
            let band = {
                let schedule = state.schedule.lock().unwrap_or_else(|p| p.into_inner());
                schedule.due(hour, minute).map(|e| e.band.clone())
            };
            let Some(band) = band else { continue };
            last = Some(key);
            if state.is_transmitting() {
                tracing::info!("programmazione: {band} rinviata, si sta trasmettendo");
                last = None;
                continue;
            }
            let found = {
                let table = state.frequencies.lock().unwrap_or_else(|p| p.into_inner());
                table.frequency_in(state.frequency_region(), &band, &state.current_mode())
            };
            if let Some(hz) = found {
                let rig = Arc::clone(&rig);
                match tokio::task::spawn_blocking(move || rig.set_frequency(hz)).await {
                    Ok(Ok(())) => tracing::info!("programmazione: radio portata su {band}"),
                    other => tracing::warn!("programmazione: cambio banda fallito: {other:?}"),
                }
            }
        }
    });
}

/// Regole salvate dall'ultima volta; un file mancante o non valido vale come regole predefinite.
fn load_rules(path: &Path) -> Rules {
    match std::fs::read_to_string(path) {
        Ok(text) => match serde_json::from_str::<Rules>(&text) {
            Ok(rules) if rules.is_valid() => rules,
            _ => {
                tracing::warn!("regole dell'automazione non valide in {}: uso quelle predefinite", path.display());
                Rules::default()
            }
        },
        Err(_) => Rules::default(),
    }
}

/// Scarto dell'ora locale del PC da UTC, in secondi (ora legale compresa): serve alla fascia oraria dell'automazione.
#[cfg(windows)]
fn local_offset_secs() -> i64 {
    use windows::Win32::System::Time::{GetTimeZoneInformation, TIME_ZONE_INFORMATION};
    let mut tzi = TIME_ZONE_INFORMATION::default();
    // SAFETY: la struttura e' nostra e valida per tutta la chiamata, che la riempie soltanto
    let id = unsafe { GetTimeZoneInformation(&mut tzi) };
    // 1 = ora solare, 2 = ora legale; 0 = nessuna ora legale; 0xFFFFFFFF = errore (si resta in UTC)
    let extra = match id {
        1 => tzi.StandardBias,
        2 => tzi.DaylightBias,
        0 => 0,
        _ => return 0,
    };
    // UTC = ora locale + bias (minuti)
    -i64::from(tzi.Bias + extra) * 60
}

/// Fuori da Windows: lo scarto da `date +%z` («+0100»), riletto al massimo una volta al minuto; senza `date` si resta in UTC.
#[cfg(not(windows))]
fn local_offset_secs() -> i64 {
    use std::sync::{Mutex as StdMutex, OnceLock};
    use std::time::Instant;
    static CACHE: OnceLock<StdMutex<Option<(Instant, i64)>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| StdMutex::new(None));
    let mut slot = cache.lock().unwrap_or_else(|p| p.into_inner());
    if let Some((at, secs)) = *slot
        && at.elapsed().as_secs() < 60
    {
        return secs;
    }
    let secs = std::process::Command::new("date")
        .arg("+%z")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|s| {
            let s = s.trim();
            let sign = if s.starts_with('-') { -1 } else { 1 };
            let digits = s.trim_start_matches(['+', '-']);
            let (h, m) = (digits.get(0..2)?.parse::<i64>().ok()?, digits.get(2..4)?.parse::<i64>().ok()?);
            Some(sign * (h * 3600 + m * 60))
        })
        .unwrap_or(0);
    *slot = Some((Instant::now(), secs));
    secs
}

fn save_rules(path: &Path, rules: &Rules) {
    match serde_json::to_string(rules) {
        Ok(json) => {
            if let Err(e) = std::fs::write(path, json) {
                tracing::warn!("regole non salvate in {}: {e}", path.display());
            }
        }
        Err(e) => tracing::warn!("regole non serializzabili: {e}"),
    }
}

/// Numero intero maggiore di zero da una variabile; un tetto a zero bloccherebbe tutto e si rifiuta.
/// Un interruttore 0/1 dell'ambiente (`default` se manca o e' vuoto).
fn flag(get: &impl Fn(&str) -> Option<String>, name: &str, default: bool) -> Result<bool, StartError> {
    match get(name).as_deref().map(str::trim) {
        None | Some("") => Ok(default),
        Some("0" | "false") => Ok(false),
        Some("1" | "true") => Ok(true),
        Some(other) => Err(StartError::BadConfig(format!("{name} deve essere 0 o 1, non {other}"))),
    }
}

fn positive(get: &impl Fn(&str) -> Option<String>, name: &str, default: u32) -> Result<u32, StartError> {
    match get(name) {
        None => Ok(default),
        Some(v) => v
            .trim()
            .parse::<u32>()
            .ok()
            .filter(|n| *n > 0)
            .ok_or_else(|| StartError::BadConfig(format!("{name} deve essere un numero maggiore di zero, non {v}"))),
    }
}

/// Il cursore «Lvl TX» (prima «Pwr»). Di fabbrica attenua il segnale generato, come WSJT-X e JTDX, e Aurora non scrive mai il volume di Windows
/// (segnalazione di Pascal F4LHL, 2026-11-20: con il volume a 50 % l'ALC dell'Icom andava al massimo). Se l'utente sceglie «volume di Windows»
/// (`engine_native::tx_level_windows`), il segnale resta pieno (0 dB) e il livello lo da' il volume della scheda, come nelle versioni precedenti.
struct WindowsVolumePort {
    inner: Arc<dyn engine_native::TxPort>,
    output: Arc<dyn Fn() -> Option<String> + Send + Sync>,
    /// Il livello del cursore (quello vero, anche dopo il ripristino dei livelli salvati): si riapplica prima di ogni trasmissione, perche' il
    /// volume di Windows puo' cambiare per conto suo (all'avvio il cursore diceva 100 % e la scheda era al 50 %).
    controls: Arc<engine_native::NativeControls>,
    /// Vero da quando l'utente muove il cursore Pwr: solo allora Aurora scrive il volume di Windows. Prima lo legge soltanto, cosi' non cambia i livelli
    /// che altri programmi (WSJT-X...) trovano alla scheda audio (segnalazione di un amico del proprietario, 2026-11-18). Condiviso da tutte le porte.
    user_set: Arc<std::sync::atomic::AtomicBool>,
    /// La prima chiamata di `set_attenuation` e' quella dell'avvio del motore (il valore salvato): non e' una mossa dell'utente.
    started: std::sync::atomic::AtomicBool,
}

impl WindowsVolumePort {
    /// Il cursore Pwr (decimi di dB di attenuazione) che corrisponde al volume di Windows di adesso; `None` se la scheda non si legge.
    fn windows_tenths(&self) -> Option<u32> {
        let name = (self.output)()?;
        if audio_control::is_network_output(&name) {
            return None;
        }
        let out = audio_spectrum::OutputEndpoint::find(&name).ok()?;
        let volume = out.volume().ok()?;
        Some(((1.0 - volume.clamp(0.0, 1.0)) * 450.0).round() as u32)
    }

    /// Porta il livello al trasmettitore: con «volume di Windows» il segnale resta pieno e si scrive il volume della scheda, altrimenti il segnale si
    /// attenua e il volume di Windows non si tocca. Vale la scelta di adesso: il cambio vale dalla trasmissione dopo.
    fn route(&self, tenths: u32) {
        if engine_native::tx_level_windows() {
            self.inner.set_attenuation(0);
            self.apply(tenths);
        } else {
            self.inner.set_attenuation(tenths);
        }
    }

    fn apply(&self, tenths: u32) {
        // il volume di Windows si scrive solo dopo che l'utente ha mosso il cursore
        if !self.user_set.load(std::sync::atomic::Ordering::Relaxed) {
            return;
        }
        let volume = 1.0 - (tenths.min(450) as f32 / 450.0);
        let Some(name) = (self.output)() else { return };
        // «TCI (alla radio)» e «Cat4OM (audio in rete)» non sono schede di Windows: la potenza la regola la SDR (PWR − / + del display) o la radio. Prima ogni trasmissione
        // scriveva due volte «Pwr: uscita non trovata» nel registro (pacchetto di assistenza di Luc, 2026-11-10: 498 righe in due giorni)
        if audio_control::is_network_output(&name) {
            return;
        }
        let out = match audio_spectrum::OutputEndpoint::find(&name) {
            Ok(out) => out,
            Err(e) => {
                tracing::warn!("Pwr: uscita non trovata ({e})");
                return;
            }
        };
        // si scrive solo se e' diverso (succede prima di ogni trasmissione): cosi' nel registro resta solo quando si corregge davvero
        if out.volume().is_ok_and(|v| (v - volume).abs() < 0.005) {
            return;
        }
        match out.set_volume(volume) {
            Ok(()) => tracing::info!("Pwr: volume di Windows di «{name}» al {:.0} %", volume * 100.0),
            Err(e) => tracing::warn!("Pwr: volume dell'uscita non impostato ({e})"),
        }
    }
}

impl engine_native::TxPort for WindowsVolumePort {
    fn schedule(&self, request: tx_native::TxRequest) -> Result<(), String> {
        self.route(self.controls.attenuation.load(std::sync::atomic::Ordering::Relaxed));
        self.inner.schedule(request)
    }

    fn halt(&self) {
        self.inner.halt();
    }

    fn replace(&self, request: tx_native::TxRequest) -> Result<bool, String> {
        self.inner.replace(request)
    }

    fn set_attenuation(&self, tenths: u32) {
        if !self.started.swap(true, std::sync::atomic::Ordering::SeqCst) && engine_native::tx_level_windows() {
            // avvio con «volume di Windows»: il cursore prende il livello che Windows ha adesso (lo legge soltanto) e non scrive niente
            self.inner.set_attenuation(0);
            if let Some(now) = self.windows_tenths() {
                self.controls.attenuation.store(now.min(450), std::sync::atomic::Ordering::Relaxed);
            }
            return;
        }
        // chiamata di routine (prima di ogni trasmissione): con «volume di Windows» riscrive solo se l'utente ha gia' mosso il cursore in questa sessione
        self.route(tenths);
    }

    fn level_changed(&self, tenths: u32) {
        // il livello e' cambiato davvero: con «volume di Windows» da ora Aurora scrive il volume della scheda
        self.user_set.store(true, std::sync::atomic::Ordering::Relaxed);
        self.route(tenths);
    }

    fn start_now(&self, request: tx_native::TxRequest) -> Result<(), String> {
        self.route(self.controls.attenuation.load(std::sync::atomic::Ordering::Relaxed));
        self.inner.start_now(request)
    }
}

/// Chi sta per trasmettere: `true` una trasmissione libera (PSK, RTTY, CW, SSTV), `false` il motore (FT8, FT4, WSPR...). Lo scrive chi
/// avvia la trasmissione e lo legge il PTT: lo split scelto per FT8 (XIT) vale solo per le onde del motore, che sono spostate dello stesso
/// valore; un'onda libera non lo e', e con quello split uscirebbe fuori frequenza lasciando la radio in split sul VFO B.
type FreeTx = Arc<std::sync::atomic::AtomicBool>;

/// Segna di chi e' la trasmissione che si avvia; se l'avvio fallisce (un'altra e' gia' in corso o in attesa) rimette il segno di prima.
fn start_as<T>(free_tx: &FreeTx, free: bool, start: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    let before = free_tx.swap(free, std::sync::atomic::Ordering::SeqCst);
    start().inspect_err(|_| free_tx.store(before, std::sync::atomic::Ordering::SeqCst))
}

/// La porta di trasmissione del motore: ogni sua trasmissione e' «del motore» (vedi [`FreeTx`]).
struct EngineTxPort {
    inner: Arc<dyn engine_native::TxPort>,
    free_tx: FreeTx,
}

impl engine_native::TxPort for EngineTxPort {
    fn schedule(&self, request: tx_native::TxRequest) -> Result<(), String> {
        start_as(&self.free_tx, false, || self.inner.schedule(request))
    }

    fn halt(&self) {
        self.inner.halt();
    }

    fn replace(&self, request: tx_native::TxRequest) -> Result<bool, String> {
        self.inner.replace(request)
    }

    fn set_attenuation(&self, tenths: u32) {
        self.inner.set_attenuation(tenths);
    }

    fn level_changed(&self, tenths: u32) {
        self.inner.level_changed(tenths);
    }

    fn start_now(&self, request: tx_native::TxRequest) -> Result<(), String> {
        start_as(&self.free_tx, false, || self.inner.start_now(request))
    }
}

/// La catena di trasmissione del motore proprio: uscita audio, PTT e pianificazione. Senza uscita audio il motore riceve soltanto.
/// PTT comandato attraverso la radio collegata con Hamlib (`T 1` / `T 0` di rigctld): rigctld usa il PTT scelto in Impostazioni › Stazione › Radio
/// (CAT, oppure DTR/RTS sulla porta indicata). Se la radio non e' collegata la trasmissione non parte.
struct CatPtt {
    cat: Arc<rig_control::cat::CatService>,
    /// La radio per cui e' stata costruita la catena (`cat_target` alla costruzione): se il profilo cambia, i comandi di questa catena non
    /// devono arrivare alla radio nuova (e la vecchia, ancora in trasmissione, diventa un orfano con il suo avviso).
    /// Con il PTT spento la catena adotta la radio nuova (`adopt_radio`): cambiare radio in Impostazioni non obbliga a riavviare Aurora.
    target: std::sync::Mutex<String>,
    controls: Arc<engine_native::NativeControls>,
    free_tx: FreeTx,
    on: std::sync::atomic::AtomicBool,
}

impl tx_native::Ptt for CatPtt {
    fn set(&self, on: bool) -> Result<(), tx_native::TxError> {
        adopt_radio(&self.target, self.is_on(), &cat_target(&self.cat))?;
        if on {
            cat_tx_split(&self.cat, &self.controls, &self.free_tx)?;
        }
        cat_ptt(&self.cat, on)?;
        self.on.store(on, std::sync::atomic::Ordering::SeqCst);
        Ok(())
    }

    fn is_on(&self) -> bool {
        self.on.load(std::sync::atomic::Ordering::SeqCst)
    }

    fn recover_off(&self) -> Result<(), tx_native::TxError> {
        adopt_radio(&self.target, self.is_on(), &cat_target(&self.cat))?;
        cat_recover_off(&self.cat)?;
        self.on.store(false, std::sync::atomic::Ordering::SeqCst);
        Ok(())
    }

    fn target(&self) -> Option<String> {
        self.target.lock().ok().map(|t| t.clone())
    }
}

/// Il profilo della radio e' cambiato dopo la costruzione della catena: niente comandi alla radio nuova a nome di quella vecchia.
fn radio_guard(stored: &str, live: &str) -> Result<(), tx_native::TxError> {
    if stored == live { Ok(()) } else { Err(tx_native::TxError::Ptt("radio cambiata".into())) }
}

/// Come `radio_guard`, ma con il PTT spento la catena passa alla radio scelta nel frattempo (Impostazioni › Stazione › Radio cambiata dopo
/// l'avvio): nessun tasto e' giù su quella vecchia, quindi nulla da proteggere. Con il PTT acceso sulla radio vecchia i comandi si rifiutano
/// ancora (la vecchia diventa un orfano con il suo avviso).
fn adopt_radio(stored: &std::sync::Mutex<String>, keyed: bool, live: &str) -> Result<(), tx_native::TxError> {
    let mut stored = stored.lock().map_err(|_| tx_native::TxError::Ptt("radio cambiata".into()))?;
    if keyed {
        return radio_guard(&stored, live);
    }
    if stored.as_str() != live {
        *stored = live.to_string();
    }
    Ok(())
}

/// A cosa comanda il PTT dal CAT: il sistema di controllo e la radio scelta (per capire se una catena ricostruita parla con la stessa radio).
fn cat_target(cat: &rig_control::cat::CatService) -> String {
    let c = cat.config();
    format!("cat:{:?}:{}:{}", c.backend, c.model, c.port)
}

/// Le altre vie per spegnere il PTT quando `T 0` non passa (solo con Hamlib): un altro `T 0` e, se fallisce, la riapertura del CAT (la fa il
/// thread del collegamento, che manda `T 0` appena la radio risponde); poi, con PTT su RTS o DTR, la linea della porta si abbassa aprendola
/// (la porta tenuta da rigctld risulta occupata: si ignora).
fn cat_recover_off(cat: &rig_control::cat::CatService) -> Result<(), tx_native::TxError> {
    if cat.backend() != rig_control::cat_config::Backend::Hamlib {
        return Err(tx_native::TxError::Ptt("nessuna altra via per spegnere il PTT con questo CAT".into()));
    }
    let config = cat.config();
    let why = match cat.hamlib() {
        Ok(rig) => match rig.force_ptt_off() {
            Ok(()) => return Ok(()),
            Err(e) => e.to_string(),
        },
        Err(e) => e.to_string(),
    };
    let line = match config.ptt {
        rig_control::cat_config::PttMethod::Rts => Some(tx_native::Line::Rts),
        rig_control::cat_config::PttMethod::Dtr => Some(tx_native::Line::Dtr),
        _ => None,
    };
    if let Some(line) = line {
        let port = if config.ptt_port.is_empty() { config.port.clone() } else { config.ptt_port.clone() };
        match tx_native::SerialLinePtt::open(&port, line) {
            // la porta e' stata aperta e la linea abbassata; chiudendola resta bassa
            Ok(_lowered) => return Ok(()),
            Err(e) => tracing::debug!("PTT: linea {port} non abbassata: {e}"),
        }
    }
    Err(tx_native::TxError::Ptt(why))
}

/// Prima del PTT: lo split per la trasmissione che parte. Del motore: la frequenza audio dell'onda al CAT ([`cat_tx_audio`]). Libera (modi
/// testuali, SSTV): lo split di FT8 si toglie, la radio trasmette in simplex (o con lo Split DX dello spot, se l'operatore l'ha acceso).
/// Con «Split: Radio» lo split non applicato e' un errore: il PTT di questo periodo non parte (il tono e' gia' spostato dell'XIT e la radio
/// emetterebbe sulla frequenza sbagliata); il periodo dopo si riprova da capo.
fn cat_tx_split(cat: &rig_control::cat::CatService, controls: &engine_native::NativeControls, free_tx: &FreeTx) -> Result<(), tx_native::TxError> {
    if !free_tx.load(std::sync::atomic::Ordering::SeqCst) {
        return cat_tx_audio(cat, controls).inspect_err(|e| tracing::error!("PTT non acceso: {e}"));
    }
    if let Err(e) = cat.release_tx_split() {
        tracing::warn!("split di FT8 non tolto prima della trasmissione libera: {e}");
    }
    Ok(())
}

/// Prima del PTT: la frequenza audio dell'onda al CAT. Con «Split: Rig» sposta il VFO di trasmissione, con «Fake It» la radio durante la trasmissione
/// (`setXIT` di WSJT-X). Con «Split: Rig» un errore annulla il PTT ([`rig_control::cat::CatService::prepare_tx_split`]).
fn cat_tx_audio(cat: &rig_control::cat::CatService, controls: &engine_native::NativeControls) -> Result<(), tx_native::TxError> {
    let hz = controls.tx_audio_planned.load(std::sync::atomic::Ordering::Relaxed);
    cat.prepare_tx_split(hz).map_err(|e| tx_native::TxError::Ptt(e.to_string()))
}

/// Lo split della radio e' attivo: scelto nelle Impostazioni (Rig o Fake It) con un CAT che lo sa fare (Hamlib, TCI, FT-991 Link, Cat4OM, OmniRig
/// come `OmniRigTransceiver` di WSJT-X).
fn cat_split_active(cat: &rig_control::cat::CatService) -> bool {
    let config = cat.config();
    config.split != rig_control::cat_config::SplitMode::None
        && matches!(
            config.backend,
            rig_control::cat_config::Backend::Hamlib
                | rig_control::cat_config::Backend::Tci
                | rig_control::cat_config::Backend::Ft991link
                | rig_control::cat_config::Backend::Cat4om
                | rig_control::cat_config::Backend::Hrd
                | rig_control::cat_config::Backend::Omnirig
        )
}

/// PTT con OmniRig e lo split: prima del PTT la frequenza audio al CAT (split vero: `SetSplitMode`) e, con «Fake It», la radio sulla frequenza di
/// trasmissione; dopo il PTT la radio torna sulla ricezione (`EmulateSplitTransceiver` di WSJT-X, che avvolge anche OmniRig).
struct OmniRigSplitPtt {
    inner: tx_native::OmniRigPtt,
    cat: Arc<rig_control::cat::CatService>,
    controls: Arc<engine_native::NativeControls>,
    free_tx: FreeTx,
}

impl tx_native::Ptt for OmniRigSplitPtt {
    fn set(&self, on: bool) -> Result<(), tx_native::TxError> {
        let split = cat_split_active(&self.cat) && self.cat.backend() == rig_control::cat_config::Backend::Omnirig;
        if on && split {
            // una trasmissione libera azzera la frequenza audio di FT8: lo split simulato qui sotto non sposta la radio
            cat_tx_split(&self.cat, &self.controls, &self.free_tx)?;
            // il tono e' gia' spostato dell'XIT: con la radio ferma il segnale uscirebbe nel posto sbagliato, quindi niente PTT
            if let Err(e) = rig_control::omnirig::emulate_begin() {
                tracing::warn!("split simulato con OmniRig: radio non spostata sulla frequenza di trasmissione: {e}");
                return Err(tx_native::TxError::Ptt(format!("spostamento della radio non riuscito: {e}")));
            }
        }
        let result = self.inner.set(on);
        // anche se lo spegnimento non e' confermato si prova a rimettere la ricezione; senza split non c'e' nulla da rimettere
        if !on && let Err(e) = rig_control::omnirig::emulate_end() {
            tracing::warn!("split simulato con OmniRig: ritorno alla frequenza di ricezione non riuscito: {e}");
        }
        result
    }

    fn is_on(&self) -> bool {
        self.inner.is_on()
    }

    fn target(&self) -> Option<String> {
        self.inner.target()
    }
}

/// Il PTT dalla radio collegata: `trx` con TCI, `TX1;` / `TX0;` con FT-991(A) Link, `setPtt` con Cat4OM, `T 1` / `T 0` di rigctld con Hamlib.
fn cat_ptt(cat: &rig_control::cat::CatService, on: bool) -> Result<(), tx_native::TxError> {
    let failed = |e: rig_control::RigError| tx_native::TxError::Ptt(e.to_string());
    if cat.backend() == rig_control::cat_config::Backend::Tci {
        return cat.tci().map_err(failed)?.set_ptt(on).map_err(failed);
    }
    if cat.backend() == rig_control::cat_config::Backend::Ft991link {
        return cat.ft991().map_err(failed)?.set_ptt(on).map_err(failed);
    }
    if cat.backend() == rig_control::cat_config::Backend::Cat4om {
        return cat.cat4om().map_err(failed)?.set_ptt(on).map_err(failed);
    }
    if cat.backend() == rig_control::cat_config::Backend::Hrd {
        return cat.hrd().map_err(failed)?.set_ptt(on).map_err(failed);
    }
    cat.hamlib().map_err(failed)?.set_ptt(on).map_err(failed)
}

/// PTT senza scelta da JTDX: a ogni trasmissione guarda Impostazioni › Stazione › Radio, cosi' vale anche una radio scelta dopo l'avvio
/// (senza riavviare Aurora). Con Hamlib e una radio scelta il PTT passa da rigctld; con «VOX» o senza radio nessun comando.
struct AutoPtt {
    cat: Arc<rig_control::cat::CatService>,
    /// La radio con cui e' stato acceso il PTT (la radio puo' essere scelta dopo l'avvio: conta quella dell'accensione).
    keyed_on: std::sync::Mutex<Option<String>>,
    on: std::sync::atomic::AtomicBool,
}

impl tx_native::Ptt for AutoPtt {
    fn set(&self, on: bool) -> Result<(), tx_native::TxError> {
        if on {
            rapporti::nota_uso(2);
        }
        let live = cat_target(&self.cat);
        if !on && let Some(stored) = self.keyed_on.lock().ok().and_then(|k| k.clone()) {
            radio_guard(&stored, &live)?;
        }
        let radio = self.cat.config();
        let by_rig = radio.ptt != rig_control::cat_config::PttMethod::Vox
            && match radio.backend {
                rig_control::cat_config::Backend::Hamlib => radio.model != 0,
                rig_control::cat_config::Backend::Tci | rig_control::cat_config::Backend::Ft991link | rig_control::cat_config::Backend::Cat4om | rig_control::cat_config::Backend::Hrd => true,
                _ => false,
            };
        if by_rig {
            cat_ptt(&self.cat, on)?;
        } else if on {
            tracing::warn!("trasmissione con il VOX: nessuna radio Hamlib con PTT scelta in Impostazioni › Stazione › Radio");
            // L'avviso compare una volta sola a ogni avvio: chi usa il VOX di proposito (SignaLink) non lo vuole ogni due minuti (#179).
            static NO_RADIO_SHOWN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            if !NO_RADIO_SHOWN.swap(true, std::sync::atomic::Ordering::Relaxed) {
                aurora_core::notice::notice("no_radio", "");
            }
        }
        if let Ok(mut k) = self.keyed_on.lock() {
            *k = if on { Some(live) } else { None };
        }
        self.on.store(on, std::sync::atomic::Ordering::SeqCst);
        Ok(())
    }

    fn is_on(&self) -> bool {
        self.on.load(std::sync::atomic::Ordering::SeqCst)
    }

    fn recover_off(&self) -> Result<(), tx_native::TxError> {
        if let Some(stored) = self.keyed_on.lock().ok().and_then(|k| k.clone()) {
            radio_guard(&stored, &cat_target(&self.cat))?;
        }
        cat_recover_off(&self.cat)?;
        self.on.store(false, std::sync::atomic::Ordering::SeqCst);
        if let Ok(mut k) = self.keyed_on.lock() {
            *k = None;
        }
        Ok(())
    }

    fn target(&self) -> Option<String> {
        self.keyed_on.lock().ok().and_then(|k| k.clone()).or_else(|| Some(cat_target(&self.cat)))
    }
}

/// Il rotore visto dai satelliti: azimut ed elevazione verso il satellite che passa.
struct SatRotorAdapter {
    rotator: Arc<rig_control::rotator::RotatorService>,
}

impl mode_sat::SatRotator for SatRotorAdapter {
    fn ready(&self) -> bool {
        self.rotator.status().connected
    }

    fn point(&self, az_deg: f64, el_deg: f64) -> Result<(), String> {
        self.rotator.goto(az_deg, Some(el_deg)).map_err(|e| e.to_string())
    }

    fn stop(&self) {
        let _ = self.rotator.stop();
    }
}

/// La radio vista dai satelliti (correzione Doppler): Hamlib, con il VFO principale in ricezione e quello di split in trasmissione; se la
/// radio e' collegata con Cat4OM, il collegamento Cat4OM (ricezione sempre, trasmissione solo se la radio dichiara split o secondo VFO).
struct SatRadioAdapter {
    cat: Arc<rig_control::cat::CatService>,
}

/// Il collegamento che porta i comandi dei satelliti, scelto a ogni chiamata dal tipo di radio collegato.
enum SatLink {
    Hamlib(Arc<rig_control::hamlib_rig::HamlibRig>),
    Cat4om(Arc<rig_control::cat4om::Cat4omRig>),
}

impl SatRadioAdapter {
    fn link(&self) -> Result<SatLink, String> {
        // i satelliti scrivono la frequenza direttamente alla radio, senza la conversione del transverter: con un transverter in uso il
        // Doppler manderebbe alla radio la frequenza del cielo invece della IF, quindi si rifiuta
        if let Some(band) = self.cat.transverter_active() {
            return Err(format!("transverter {band} in uso: correzione Doppler dei satelliti non disponibile (scegli una banda senza transverter)"));
        }
        match self.cat.hamlib() {
            Ok(h) => Ok(SatLink::Hamlib(h)),
            Err(e) => self.cat.cat4om().map(SatLink::Cat4om).map_err(|_| e.0),
        }
    }
}

impl mode_sat::SatRadio for SatRadioAdapter {
    fn ready(&self) -> bool {
        match self.link() {
            Ok(SatLink::Hamlib(_)) => true,
            Ok(SatLink::Cat4om(c)) => c.sat_ready(),
            Err(_) => false,
        }
    }

    fn set_rx_hz(&self, hz: u64) -> Result<(), String> {
        // solo la frequenza: la correzione ogni secondo non deve riscrivere il modo ne' toccare lo split come un cambio di banda
        match self.link()? {
            SatLink::Hamlib(h) => h.set_tracking_frequency(hz),
            SatLink::Cat4om(c) => c.set_tracking_frequency(hz),
        }
        .map_err(|e| e.0)
    }

    fn link_id(&self) -> u64 {
        match self.link() {
            Ok(SatLink::Hamlib(h)) => h.session_id(),
            Ok(SatLink::Cat4om(c)) => c.link_id(),
            Err(_) => 0,
        }
    }

    fn rx_hz(&self) -> Option<u64> {
        // l'ultima lettura vera della radio fatta dopo l'ultima scrittura della ricezione (la manopola), senza un nuovo comando: lo stato
        // mostrava il valore comandato e la manopola girata sembrava ferma (#83)
        match self.link().ok()? {
            SatLink::Hamlib(h) => h.rx_read_after_command(),
            SatLink::Cat4om(c) => c.rx_read_after_command(),
        }
    }

    fn transmitting(&self) -> bool {
        self.cat.transmitting()
    }

    fn set_rx_mode(&self, mode: &str) -> Result<(), String> {
        match self.link()? {
            SatLink::Hamlib(h) => h.set_tracking_mode(mode),
            SatLink::Cat4om(c) => c.set_tracking_mode(mode),
        }
        .map_err(|e| e.0)
    }

    fn set_tx_mode(&self, mode: &str) -> Result<(), String> {
        match self.link()? {
            SatLink::Hamlib(h) => h.set_tracking_tx_mode(mode),
            SatLink::Cat4om(c) => c.set_tracking_tx_mode(mode),
        }
        .map_err(|e| e.0)
    }

    fn set_tx_via_vfo(&self, hz: u64, mode: Option<&str>) -> Result<bool, String> {
        match self.link()? {
            SatLink::Hamlib(h) => h.set_uplink_via_vfo(hz, mode),
            SatLink::Cat4om(c) => c.set_uplink_via_vfo(hz, mode),
        }
        .map_err(|e| e.0)
    }

    fn enable_satmode(&self) -> Result<(), String> {
        match self.link()? {
            SatLink::Hamlib(h) => h.set_satmode(true).map_err(|e| e.0),
            SatLink::Cat4om(_) => Err("Cat4OM: modo satellite della radio non disponibile".into()),
        }
    }

    fn set_tx_via_civ(&self, hz: u64) -> Result<bool, String> {
        match self.link()? {
            SatLink::Hamlib(h) => h.set_uplink_via_civ(hz).map_err(|e| e.0),
            SatLink::Cat4om(_) => Err("Cat4OM: le trame CI-V dirette dell'IC-820H servono Hamlib".into()),
        }
    }

    fn uplink_note(&self) -> Option<String> {
        let r = self.cat.hamlib().ok()?.civ_uplink_report()?;
        let mhz = |hz: Option<u64>| hz.map_or_else(|| "-".to_string(), |hz| format!("{:.6}", hz as f64 / 1e6));
        Some(match r.stato.as_str() {
            "riuscita" => format!("CI-V IC-820H: prova riuscita (ricezione {} MHz, banda secondaria {} MHz, ultima trasmissione {} MHz)", mhz(r.ricezione_hz), mhz(r.banda_secondaria_hz), mhz(r.ultima_trasmissione_hz)),
            "non provata" => "CI-V IC-820H: prova al primo aggiornamento della trasmissione".to_string(),
            stato => format!("CI-V IC-820H: {stato} ({})", r.dettaglio),
        })
    }

    fn set_tx_hz(&self, hz: u64) -> Result<(), String> {
        match self.link()? {
            SatLink::Hamlib(h) => h.set_split_frequency(hz).map_err(|e| e.0),
            SatLink::Cat4om(c) => c.set_tracking_tx_frequency(hz).map_err(|e| e.0),
        }
    }

    fn set_split(&self, on: bool) -> Result<(), String> {
        match self.link()? {
            SatLink::Hamlib(h) => h.set_split(on, "VFOB").map_err(|e| e.0),
            SatLink::Cat4om(c) => c.set_tracking_split(on).map_err(|e| e.0),
        }
    }
}

/// La catena di trasmissione vista dai modi testuali (PSK31/PSK63, RTTY): come l'SSTV, trasmissione libera con lo stesso PTT e la stessa uscita.
struct DigiTx {
    transmitter: Arc<tx_native::Transmitter>,
    volume: Option<Arc<WindowsVolumePort>>,
    free_tx: FreeTx,
    cat: Arc<rig_control::cat::CatService>,
}

impl mode_digi::DigiTxPort for DigiTx {
    // CW dal comando CWX della radio via TCI (Flex, ExpertSDR): la radio fa CW, PTT e tasto
    fn cw_text(&self, text: &str, wpm: u32) -> Result<(), String> {
        self.cat.tci().and_then(|r| r.send_cw_text(text, wpm)).map_err(|e| e.0)
    }

    fn cw_text_stop(&self) {
        let _ = self.cat.tci().and_then(|r| r.stop_cw_text());
    }

    fn start(&self, wave: Vec<f32>) -> Result<(), String> {
        if let Some(v) = &self.volume {
            v.route(v.controls.attenuation.load(std::sync::atomic::Ordering::Relaxed));
        }
        // un testo lungo in PSK31 dura qualche minuto: lo stesso tetto dell'SSTV
        start_as(&self.free_tx, true, || self.transmitter.start_now(wave, std::time::Duration::from_secs(330)).map(|_| ()).map_err(|e| e.to_string()))
    }

    fn halt(&self) {
        self.transmitter.halt();
    }

    fn is_busy(&self) -> bool {
        matches!(self.transmitter.state(), tx_native::TxState::Waiting | tx_native::TxState::Transmitting)
    }

    // trasmissione a flusso: aperta a levetta e scritta dal vivo, con l'avanzamento sui campioni usciti davvero dalla scheda
    fn can_stream(&self) -> bool {
        true
    }

    fn start_stream(&self, first: Vec<f32>) -> Result<(), String> {
        if let Some(v) = &self.volume {
            v.route(v.controls.attenuation.load(std::sync::atomic::Ordering::Relaxed));
        }
        start_as(&self.free_tx, true, || self.transmitter.start_stream(first).map(|_| ()).map_err(|e| e.to_string()))
    }

    fn append(&self, wave: Vec<f32>) -> Result<(), String> {
        self.transmitter.append_stream(&wave).map_err(|e| e.to_string())
    }

    fn close_stream(&self) {
        self.transmitter.close_stream();
    }

    fn played(&self) -> Option<u64> {
        self.transmitter.stream_played()
    }
}

/// La catena di trasmissione vista dall'SSTV: trasmissione libera (fuori dai periodi FT8) con lo stesso PTT, la stessa uscita e lo stesso Pwr.
struct SstvTx {
    transmitter: Arc<tx_native::Transmitter>,
    volume: Option<Arc<WindowsVolumePort>>,
    free_tx: FreeTx,
}

impl mode_sstv::SstvTxPort for SstvTx {
    fn start(&self, wave: Vec<f32>) -> Result<(), String> {
        if let Some(v) = &self.volume {
            v.route(v.controls.attenuation.load(std::sync::atomic::Ordering::Relaxed));
        }
        // le immagini piu' lunghe (PD 290, Scottie DX) durano meno di 5 minuti
        start_as(&self.free_tx, true, || self.transmitter.start_now(wave, std::time::Duration::from_secs(330)).map(|_| ()).map_err(|e| e.to_string()))
    }

    fn halt(&self) {
        self.transmitter.halt();
    }

    fn is_busy(&self) -> bool {
        matches!(self.transmitter.state(), tx_native::TxState::Waiting | tx_native::TxState::Transmitting)
    }
}

/// Il PTT da usare: quello di `AURORA_PTT_METHOD` (o di JTDX) se c'e'; altrimenti quello scelto in Impostazioni › Stazione › Radio,
/// cosi' chi non viene da JTDX trasmette con il PTT della radio invece di restare sul VOX senza comando.
fn ptt_method_for(config: &Config, cat: &rig_control::cat::CatService) -> String {
    let radio = cat.config();
    // OmniRig preso da JTDX ma la radio e' collegata con Hamlib: OmniRig non comanda la radio, il PTT passa da rigctld
    // (caso reale: un vecchio JTDX.ini con PTT OmniRig e Aurora su Hamlib, la radio non andava mai in trasmissione)
    if config.ptt_method == "omnirig"
        && (radio.backend == rig_control::cat_config::Backend::Tci
            || radio.backend == rig_control::cat_config::Backend::Ft991link
            || radio.backend == rig_control::cat_config::Backend::Cat4om
            || radio.backend == rig_control::cat_config::Backend::Hrd
            || radio.backend == rig_control::cat_config::Backend::Hamlib && radio.model != 0)
        && radio.ptt != rig_control::cat_config::PttMethod::Vox
    {
        return "cat".to_string();
    }
    if config.ptt_method != "vox" {
        return config.ptt_method.clone();
    }
    match (radio.backend, radio.ptt) {
        (_, rig_control::cat_config::PttMethod::Vox) => "vox".to_string(),
        (rig_control::cat_config::Backend::Omnirig, _) => "omnirig".to_string(),
        (rig_control::cat_config::Backend::Hamlib, _) if radio.model != 0 => "cat".to_string(),
        (rig_control::cat_config::Backend::Tci | rig_control::cat_config::Backend::Ft991link | rig_control::cat_config::Backend::Cat4om | rig_control::cat_config::Backend::Hrd, _) => "cat".to_string(),
        _ => "vox".to_string(),
    }
}

/// Il controllo «split attivo» della catena appena costruita: con un PTT che non passa dal CAT (RTS, DTR, VOX) si toglie, altrimenti il tono
/// resterebbe spostato dell'XIT dalla catena di prima mentre la radio al PTT non si sposta piu' (in aria dial + tono invece di dial + Tx).
fn install_split_probe(controls: &engine_native::NativeControls, method: &str, probe: Arc<dyn Fn() -> bool + Send + Sync>) {
    if method == "cat" || method == "omnirig" {
        controls.set_split_probe(probe);
    } else {
        controls.clear_split_probe();
    }
}

/// Il tono si sposta dell'XIT solo se al PTT la radio si sposta davvero: il PTT di adesso e' ancora quello della catena (`built`), lo split
/// e' scelto con un CAT che lo sa fare e non c'e' lo Split DX di uno spot (con lo Split DX il VFO di trasmissione e' quello dello spot e
/// nessun CAT lo sposta dell'XIT: il tono resta la frequenza Tx).
fn tone_shift_allowed(built: &str, now: &str, split_ready: bool, dx_split: bool) -> bool {
    (built == "cat" || built == "omnirig") && built == now && split_ready && !dx_split
}

fn build_transmitter(config: &Config, cat: &Arc<rig_control::cat::CatService>, controls: &Arc<engine_native::NativeControls>, free_tx: &FreeTx, interlock: &Arc<tx_native::TxInterlock>, sink: Box<dyn tx_native::AudioSink>) -> Option<Arc<tx_native::Transmitter>> {
    let port = config.ptt_port.clone().unwrap_or_default();
    let method = ptt_method_for(config, cat);
    // il PTT di una radio che non c'e' piu' e' stato abbandonato: avviso persistente nello stato della stazione (chiude con un clic, o alla
    // prossima trasmissione conclusa con il PTT spento)
    let abandoned_alerts = Arc::clone(controls);
    interlock.set_abandon_hook(Some(Arc::new(move |why| {
        abandoned_alerts.raise_alert(aurora_core::TxAlert { kind: aurora_core::TxAlertKind::PttAbandoned, detail: why, value: None, limit: None }, None);
    })));
    // lo split della radio vale solo con il PTT dal CAT (con un PTT su seriale o VOX la radio non riceve la frequenza di trasmissione)
    // la configurazione puo' cambiare senza ricostruire la catena (PTT della radio, split, Split DX): si guarda a ogni trasmissione
    let (probe_cat, probe_config, built) = (Arc::clone(cat), config.clone(), method.clone());
    install_split_probe(controls, &method, Arc::new(move || tone_shift_allowed(&built, &ptt_method_for(&probe_config, &probe_cat), cat_split_active(&probe_cat), probe_cat.dx_split().is_some())));
    let ptt: Arc<dyn tx_native::Ptt> = match method.as_str() {
        "cat" => Arc::new(CatPtt { cat: Arc::clone(cat), target: std::sync::Mutex::new(cat_target(cat)), controls: Arc::clone(controls), free_tx: Arc::clone(free_tx), on: std::sync::atomic::AtomicBool::new(false) }),
        // nessun PTT da JTDX e nessuna radio ancora scelta all'avvio: si decide a ogni trasmissione
        "vox" if config.ptt_method == "vox" => Arc::new(AutoPtt { cat: Arc::clone(cat), keyed_on: std::sync::Mutex::new(None), on: std::sync::atomic::AtomicBool::new(false) }),
        "rts" | "dtr" => {
            let line = if method == "rts" { tx_native::Line::Rts } else { tx_native::Line::Dtr };
            // la COM e' esclusiva: se la tiene ancora il PTT della catena di prima (o il suo orfano) si spegne per l'ultima volta e si lascia cadere
            if let Some(target) = tx_native::serial_target(&port) {
                interlock.release_target(&target);
            }
            match tx_native::SerialLinePtt::open(&port, line) {
                Ok(ptt) => Arc::new(ptt),
                // la porta la tiene un altro programma: e' la configurazione della stazione, si dice a schermo quale (non un rapporto d'errore)
                Err(tx_native::TxError::Ptt(why)) if rig_control::busy_port::is_busy_diagnosis(&why) => {
                    tracing::info!("PTT sulla seriale non attivo: {why}; niente trasmissione, per non rischiare una radio senza comando");
                    rig_control::busy_port::notify(&why);
                    return None;
                }
                Err(e) => {
                    tracing::error!("PTT sulla seriale non attivo ({e}): niente trasmissione, per non rischiare una radio senza comando");
                    return None;
                }
            }
        }
        "omnirig" => match tx_native::OmniRigPtt::new(rig_control::omnirig::rig()) {
            Ok(ptt) => Arc::new(OmniRigSplitPtt { inner: ptt, cat: Arc::clone(cat), controls: Arc::clone(controls), free_tx: Arc::clone(free_tx) }),
            Err(e) => {
                tracing::error!("PTT con OmniRig non attivo ({e}): niente trasmissione");
                return None;
            }
        },
        _ => Arc::new(tx_native::NoPtt::new()),
    };
    // il PTT passa dal blocco esterno (TxInhibit via UDP): con una prenotazione attiva resta spento
    interlock.attach(ptt);
    let ptt: Arc<dyn tx_native::Ptt> = Arc::clone(interlock) as Arc<dyn tx_native::Ptt>;
    // «Tx delay» di WSJT-X (`TxDelay`): l'audio parte questo tempo dopo il PTT; lo spegnimento resta 200 ms dopo la fine dell'audio
    let tx_config = tx_native::TxConfig {
        allow_tx: true,
        attenuation_tenths: Some(controls.attenuation.load(std::sync::atomic::Ordering::Relaxed)),
        ptt_lead: std::time::Duration::from_millis(u64::from(controls.ptt_lead_ms())),
        ..tx_native::TxConfig::default()
    };
    match tx_native::Transmitter::new(Arc::new(tx_native::SystemClock), ptt, sink, tx_config) {
        Ok(transmitter) => {
            let transmitter = Arc::new(transmitter);
            let weak = Arc::downgrade(&transmitter);
            controls.set_ptt_lead_hook(Arc::new(move |ms| {
                let Some(transmitter) = weak.upgrade() else { return };
                let config = tx_native::TxConfig { ptt_lead: std::time::Duration::from_millis(u64::from(ms)), ..transmitter.config() };
                match transmitter.set_config(config) {
                    Ok(()) => tracing::info!("Tx delay: l'audio parte {ms} ms dopo il PTT"),
                    Err(e) => tracing::warn!("Tx delay non applicato: {e}"),
                }
            }));
            // il PTT che non si spegne: avviso fisso nello stato della stazione (finche' non e' spento davvero), che l'interfaccia mostra in rosso
            let alerts = Arc::clone(controls);
            // una catena ricostruita non lascia un avviso della precedente: se il PTT e' ancora bloccato lo ridice subito il nuovo trasmettitore
            alerts.clear_alert(aurora_core::TxAlertKind::PttStuck);
            transmitter.set_stuck_hook(Some(Arc::new(move |info| match info {
                Some(i) => alerts.raise_alert(
                    aurora_core::TxAlert { kind: aurora_core::TxAlertKind::PttStuck, detail: i.reason, value: Some(i.attempts as f32), limit: Some(i.secs as f32) },
                    None,
                ),
                None => alerts.clear_alert(aurora_core::TxAlertKind::PttStuck),
            })));
            // il rapporto di ogni trasmissione (picco audio, PTT letto dalla radio, modo radio) va nello stato della stazione: i pallini dell'interfaccia
            let chain = Arc::clone(controls);
            let chain_cat = Arc::clone(cat);
            transmitter.set_report_hook(Some(Arc::new(move |r: &tx_native::TxReport| {
                chain.set_tx_chain(aurora_core::TxChain {
                    peak_dbfs: (r.peak > 0.0).then(|| r.peak_dbfs()),
                    ptt_read: r.ptt_readback,
                    audio_muted: r.peak < 0.001,
                    radio_mode: chain_cat.status().rig.and_then(|s| s.mode),
                });
            })));
            let flag = Arc::clone(controls);
            transmitter.set_listener(Some(Arc::new(move |state| {
                flag.transmitting.store(state == tx_native::TxState::Transmitting, std::sync::atomic::Ordering::Relaxed);
                // una trasmissione conclusa con il PTT spento: l'avviso della radio abbandonata ha fatto il suo tempo
                if state == tx_native::TxState::Idle {
                    flag.clear_alert(aurora_core::TxAlertKind::PttAbandoned);
                }
            })));
            tracing::info!("trasmissione pronta: PTT {}{}", method, config.ptt_port.as_deref().filter(|_| method == "rts" || method == "dtr").map(|p| format!(" su {p}")).unwrap_or_default());
            Some(transmitter)
        }
        Err(e) => {
            tracing::error!("trasmissione non attiva: {e}");
            None
        }
    }
}

/// Avvia il server e ritorna subito; si ferma quando `shutdown` si completa.
pub async fn run(
    config: Config,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> Result<RunningServer, StartError> {
    let pair_ttl = load_pair_ttl(&config.data_dir.join("pairing.json"), config.pair_ttl_secs);
    // un ripristino fatto da Impostazioni > Sistema si applica qui, prima di aprire log e impostazioni
    backup::apply_pending(&config.data_dir);
    // copia automatica di impostazioni, log, macro e contest (le ultime 28), prima di aprire il log
    backup::automatic(&config.data_dir);
    let (auth, logbook) = open_storage(&config.data_dir, pair_ttl)?;
    // il CAT: configurazione e profili in radio.json; la scelta salvata con «collega all'avvio» vale come AURORA_RIG
    let cat = rig_control::cat::CatService::open(&config.data_dir.join("radio.json"));
    // il rotore d'antenna: configurazione in rotore.json, collegamento in un thread suo (rotctld lanciato da Aurora o gia' acceso)
    let rotator = Arc::new(rig_control::rotator::RotatorService::open(&config.data_dir.join("rotore.json")));
    // le porte seriali della radio: se il rotore ne usa una uguale e non si apre, l'errore del rotore lo dice
    {
        let cat = Arc::clone(&cat);
        rotator.set_radio_ports(move || {
            let c = cat.config();
            if c.backend == rig_control::cat_config::Backend::Hamlib { [c.port, c.ptt_port].into_iter().filter(|p| !p.trim().is_empty()).collect() } else { Vec::new() }
        });
    }
    let mut config = config;
    let stored = cat.config();
    // la scelta salvata dall'operatore nella pagina della radio vince su AURORA_RIG: il programma Windows la imposta da solo a «omnirig»
    // quando trova JTDX, e passando a Hamlib dalla pagina al riavvio si tornava su OmniRig (niente elenco dei modelli, radio «sparita»)
    if stored.auto_connect {
        config.rig_omnirig = false;
        config.rig_hamlib = false;
        match stored.backend {
            rig_control::cat_config::Backend::Omnirig => config.rig_omnirig = true,
            rig_control::cat_config::Backend::Hamlib => config.rig_hamlib = true,
            rig_control::cat_config::Backend::Tci | rig_control::cat_config::Backend::Ft991link | rig_control::cat_config::Backend::Cat4om | rig_control::cat_config::Backend::Hrd | rig_control::cat_config::Backend::None => {}
        }
    }
    if config.rig_hamlib {
        cat.adopt_backend(rig_control::cat_config::Backend::Hamlib);
    } else if config.rig_omnirig {
        cat.adopt_backend(rig_control::cat_config::Backend::Omnirig);
    }
    let bus = Bus::new(4096);
    aurora_core::notice::install(bus.events());
    // SSTV: modo a parte (crate mode-sstv); riceve una copia dell'audio solo con l'ascolto acceso e trasmette con la stessa catena dell'FT8
    let sstv = Arc::new(mode_sstv::SstvService::open(&config.data_dir));
    // SSTV digitale (HamDRM): ricevitore a flusso e trasmettitore di `mode-dsstv` dietro il tratto del servizio (crate sstv-hamdrm,
    // conversione 12 <-> 48 kHz); la trasmissione passa dalla stessa catena dell'analogico (PTT, Abilita Tx, Stop)
    sstv.set_digital_backend(Box::new(sstv_hamdrm::HamDrmBackend::new()));
    {
        let events = bus.events();
        sstv.set_emitter(Arc::new(move |ev| {
            let _ = events.send(Event::Sstv(ev));
        }));
    }
    // WEFAX (crate mode-wefax): solo ricezione, stesso schema dell'SSTV
    let wefax = Arc::new(mode_wefax::WefaxService::open(&config.data_dir));
    {
        let events = bus.events();
        wefax.set_emitter(Arc::new(move |ev| {
            let _ = events.send(Event::Wefax(ev));
        }));
    }
    // «AFC corregge la radio» (WEFAX, spento di base): lo scarto dell'AFC si porta sulla frequenza della radio con un solo `F`
    {
        let cat = Arc::clone(&cat);
        wefax.set_tuner(Arc::new(move |delta: i32| {
            let rig = cat.hamlib().map_err(|e| e.0)?;
            let now = rig.status().frequency_hz.ok_or_else(|| "frequenza della radio non letta".to_string())?;
            rig.set_tracking_frequency(now.saturating_add_signed(i64::from(delta))).map_err(|e| e.0)
        }));
    }
    // modi testuali (crate mode-digi): stesso schema dell'SSTV, ascolto acceso solo a richiesta
    let digi = Arc::new(mode_digi::DigiService::open(&config.data_dir));
    {
        let events = bus.events();
        digi.set_emitter(Arc::new(move |ev| {
            let _ = events.send(Event::Digi(ev));
        }));
        // RTTY: con la radio in LSB mark e space si invertono da soli (come fldigi); il modo lo dice il CAT, OmniRig non lo riporta
        let cat = Arc::clone(&cat);
        digi.set_radio_mode_source(Arc::new(move || match cat.backend() {
            rig_control::cat_config::Backend::Omnirig | rig_control::cat_config::Backend::None => None,
            _ => cat.status().rig.and_then(|r| r.mode),
        }));
    }
    // «Modo per il CW» (richiesta #129): ogni secondo si guarda se Aurora e' in CW (pagina dei modi testuali in CW, WinKeyer); al cambio il CAT
    // scrive il modo giusto. Con «Non cambiare» (di fabbrica) non succede niente di nuovo
    {
        let (cat, digi) = (Arc::clone(&cat), Arc::clone(&digi));
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(Duration::from_secs(1));
            loop {
                tick.tick().await;
                let on = digi.cw_in_use();
                if on != cat.cw_active() {
                    let cat = Arc::clone(&cat);
                    let _ = tokio::task::spawn_blocking(move || cat.set_cw_active(on)).await;
                }
            }
        });
    }
    // la trasmissione e' sempre abilitata (nessuna opzione): restano STOP TX, i tetti, il dead-man e le automazioni spente di base
    let native_controls = Arc::new(engine_native::NativeControls::default());
    wire_erase_and_split(&native_controls, &bus, &cat);
    // il blocco della trasmissione chiesto dai controller UDP (TxInhibit): sta tra la catena di trasmissione e il PTT vero per tutta la vita del programma
    let tx_interlock = Arc::new(tx_native::TxInterlock::new());
    let live_tx = match config.engine {
        EngineKind::Sim => true,
        EngineKind::Native => true,
    };
    let frequencies = Arc::new(Mutex::new(load_frequencies(&config.data_dir.join("frequencies.json"))));
    let schedule = Arc::new(Mutex::new(load_schedule(&config.data_dir.join("schedule.json"))));
    let settings_saver: Arc<dyn Fn() + Send + Sync> = {
        let (frequencies, schedule, dir, auth) = (Arc::clone(&frequencies), Arc::clone(&schedule), config.data_dir.clone(), Arc::clone(&auth));
        Arc::new(move || save_settings(&dir, &auth, &frequencies, &schedule))
    };
    let rules_path = config.data_dir.join("automation-rules.json");
    let automation = Automation::spawn(
        &bus,
        AutomationConfig {
            batch_window: Duration::from_millis(350),
            rules: load_rules(&rules_path),
            limits: config.auto_limits.clone(),
            live_allowed: live_tx,
            tick_every: Duration::from_secs(1),
            now: Arc::new(unix_secs),
        },
    );
    // i filtri di Attivita' di banda valgono anche per le Automazioni: all'avvio si rileggono dalle preferenze dell'interfaccia salvate,
    // poi li aggiorna la pagina quando cambiano
    let ui_settings = Arc::new(remote_api::ui_settings::UiSettings::open(&config.data_dir.join("ui-settings.json")));
    let lorenzo_ui = Arc::clone(&ui_settings);
    let band_filters: aurora_core::SharedUdpFilters = Arc::new(std::sync::RwLock::new(
        ui_settings.get("desktop").get(aurora_core::UI_FILTERS_KEY).and_then(|text| serde_json::from_str(text).ok()).unwrap_or_default(),
    ));
    automation.set_band_filters(Arc::clone(&band_filters));
    // per il filtro del motore sui chiamanti (piu' sotto, quando il motore proprio e' pronto)
    let caller_automation = automation.clone();
    // «Abilita Tx» del motore proprio: le automazioni in modo reale lo accendono e lo rimettono com'era quando si fermano
    if config.engine == EngineKind::Native {
        let rig = Arc::new(engine_native::NativeRig::new(Arc::clone(&native_controls), None));
        let reader = Arc::clone(&rig);
        automation.set_tx_switch(qso_engine::TxSwitch {
            get: Arc::new(move || {
                rig_control::Rig::controls(reader.as_ref()).ok().and_then(|all| all.into_iter().find(|(id, _)| id == "enable_tx").map(|(_, on)| on))
            }),
            set: Arc::new(move |on| rig_control::Rig::set_control(rig.as_ref(), "enable_tx", Some(on)).is_ok()),
            live: {
                let controls = Arc::clone(&native_controls);
                Arc::new(move |on| controls.automation_live.store(on, std::sync::atomic::Ordering::Relaxed))
            },
        });
    }
    let (targets, worked_paths) = export_targets(&config);
    // motore proprio: le impostazioni sono di Aurora (`settings-motore.json`); il `JTDX.ini` serve solo come valori iniziali, una volta
    let engine_settings = (config.engine == EngineKind::Native).then(|| open_engine_settings(&config));
    // nominativo e locatore: con il motore proprio quelli delle impostazioni di Aurora, con JTDX quelli del suo file
    let (my_call, my_grid) = match &engine_settings {
        Some(store) => {
            let r = store.reports();
            (r.call, r.grid)
        }
        None => (String::new(), String::new()),
    };
    // finiscono in ogni record ADIF (`STATION_CALLSIGN`, `MY_GRIDSQUARE`)
    let station = Station { call: my_call.clone(), grid: my_grid.clone(), tx_power: config.tx_power.clone().unwrap_or_default() };
    // satelliti (crate mode-sat): tracking ogni secondo con la correzione Doppler della radio e il rotore che segue
    let sat = {
        let store = engine_settings.clone();
        let observer: Arc<dyn Fn() -> Option<mode_sat::Observer> + Send + Sync> = Arc::new(move || {
            let grid = store.as_ref().map(|s| s.reports().grid).unwrap_or_default();
            mode_sat::maidenhead_to_latlon(&grid).map(|(lat_deg, lon_deg)| mode_sat::Observer { lat_deg, lon_deg, alt_m: 0.0 })
        });
        let svc = Arc::new(mode_sat::SatService::open(&config.data_dir, observer));
        svc.set_rotor(Arc::new(SatRotorAdapter { rotator: Arc::clone(&rotator) }));
        svc.set_radio(Arc::new(SatRadioAdapter { cat: Arc::clone(&cat) }));
        svc
    };
    // il log di Aurora si riempie sempre; i log esterni solo se configurati. Con il motore proprio il server UDP secondario delle impostazioni
    // si cambia a programma acceso: l'esportatore rilegge la lista a ogni QSO.
    let shared_targets = Arc::new(std::sync::RwLock::new(match &engine_settings {
        Some(store) => live_targets(&targets, &store.reports()),
        None => targets.clone(),
    }));
    // il record dei QSO esportati dalla pagina porta nominativo e locatore correnti (con il motore proprio possono cambiare dalle impostazioni)
    let log_station: remote_api::LogStationProvider = {
        let (store, call, grid, power) = (engine_settings.clone(), my_call.clone(), my_grid.clone(), config.tx_power.clone().unwrap_or_default());
        Arc::new(move || match &store {
            Some(s) => {
                let r = s.reports();
                Station { call: r.call, grid: r.grid, tx_power: power.clone() }
            }
            None => Station { call: call.clone(), grid: grid.clone(), tx_power: power.clone() },
        })
    };
    // «Rimanda i QSO persi»: i destinatari che lo vogliono (coda nel file `log-in-attesa.json` della cartella dei dati)
    let resend = Arc::new(std::sync::RwLock::new(engine_settings.as_ref().map(|s| resend_targets(&s.reports())).unwrap_or_default()));
    let log4om_choice = Log4omChoice::start(&config);
    // «Rimanda i QSO persi»: prima di rimandare si guarda nel log di Log4OM (se il suo database e' noto) e si manda solo quello che manca
    let already_there: qso_export::AlreadyThere = {
        let path = Arc::clone(&log4om_choice.current);
        Arc::new(move |keys: &[(String, String, String, u64)]| {
            let Some(db) = path.read().ok().and_then(|p| p.clone()) else { return Vec::new() };
            let Ok(existing) = logbook::log4om::read_all(&db) else { return Vec::new() };
            keys.iter()
                .map(|(call, band, mode, when)| {
                    *when > 0 && logbook::log4om::contains(&existing, &logbook::log4om::QsoKey { call: call.clone(), band: band.clone(), mode: mode.clone(), when: *when })
                })
                .collect()
        })
    };
    // «Rimanda i QSO persi», seconda parte: quando il log si riapre si cercano anche i QSO degli ultimi sette giorni che Aurora ha e il database di
    // Log4OM no (fatti con il log chiuso e andati persi: porta occupata da un altro programma, versioni senza la coda) e si mandano
    let catch_up: qso_export::CatchUp = {
        let (book, path, station_of) = (Arc::clone(&logbook), Arc::clone(&log4om_choice.current), Arc::clone(&log_station));
        Arc::new(move || {
            // database di Log4OM non noto: niente da confrontare, e' diverso dal non averlo potuto leggere (occupato: si riprova)
            let Some(db) = path.read().ok().and_then(|p| p.clone()) else { return Some(Vec::new()) };
            let existing = logbook::log4om::read_all(&db).ok()?;
            let from = logbook::adif::utc_date(unix_secs().saturating_sub(7 * 86_400));
            let mine = book.udp_records_since(&station_of(), &from).ok()?;
            Some(
                mine.into_iter()
                    .filter(|(call, band, mode, when, _)| *when > 0 && !logbook::log4om::contains(&existing, &logbook::log4om::QsoKey { call: call.clone(), band: band.clone(), mode: mode.clone(), when: *when }))
                    .collect(),
            )
        })
    };
    let _exporter = Exporter::spawn_with_resend(
        &bus,
        Arc::clone(&logbook),
        Arc::clone(&shared_targets),
        station,
        Arc::new(unix_secs),
        Arc::new(std::sync::atomic::AtomicBool::new(false)),
        Arc::clone(&resend),
        Some(config.data_dir.join(qso_export::waiting::FILE_NAME)),
        Some(already_there),
        Some(catch_up),
    );
    if let Some(store) = &engine_settings {
        let (store, shared, base, resend) = (Arc::clone(store), Arc::clone(&shared_targets), targets.clone(), Arc::clone(&resend));
        let mut changes = store.subscribe();
        tokio::spawn(async move {
            while changes.changed().await.is_ok() {
                let reports = store.reports();
                let next = live_targets(&base, &reports);
                if let Ok(mut current) = shared.write() {
                    *current = next;
                }
                if let Ok(mut current) = resend.write() {
                    *current = resend_targets(&reports);
                }
            }
        });
    }
    // paesi e QSO gia' fatti si leggono una volta sola, prima di avviare il motore
    let log_filter = Arc::new(std::sync::RwLock::new(engine_settings.as_ref().map(|s| s.reports().log_filter).unwrap_or_default()));
    // le evidenziazioni di «nuovo» (scheda Notifiche): decidono le etichette delle decodifiche, anche «gia' lavorato»; cambiano a caldo
    let highlight_flags: engine_jtdx::enrich::SharedFlags = Arc::new(std::sync::RwLock::new(engine_settings.as_ref().map(|s| s.reports().highlights).unwrap_or_default()));
    // il database di Log4OM2: quello scelto nelle Impostazioni vince sul rilevamento automatico, non su aurora.env
    let log_sources = LogSources { files: worked_paths, logbook: Arc::clone(&logbook), log4om: Arc::clone(&log4om_choice.current), filter: Arc::clone(&log_filter) };
    let enrichment: Option<(Arc<DxccDb>, SharedWorked)> = load_dxcc(config.cty_path.as_deref()).map(|db| {
        let worked = Arc::new(std::sync::RwLock::new(load_worked(&log_sources, &db)));
        (db, worked)
    });
    // il continente di chi opera (dal nominativo di JTDX): serve a rispettare i CQ direzionali («CQ NA», «CQ DX»)
    if let Some((db, _)) = &enrichment
        && !my_call.is_empty()
        && let Some(hit) = db.lookup(&my_call)
    {
        automation.set_own_continent(Some(db.entity(hit.entity).continent.clone()));
    }
    // la regione IARU dal nominativo, una volta sola: se e' ancora «Tutte» (il valore di partenza) diventa quella del paese di chi opera.
    // Un segno nella cartella dei dati ricorda che e' stato fatto: chi poi sceglie «Tutte» a mano non se la vede cambiare.
    if let (Some((db, _)), Some(store)) = (&enrichment, &engine_settings) {
        let mark = config.data_dir.join("regione-iaru-automatica.txt");
        if !mark.exists()
            && !my_call.is_empty()
            && store.values().get("Region").is_none_or(|r| r == "ALL" || r.is_empty())
            && let Some(hit) = db.lookup(&my_call)
            && let Some(region) = iaru_region(db.entity(hit.entity))
        {
            let changes: std::collections::BTreeMap<String, String> = [("Region".to_string(), region.to_string())].into();
            match store.update(&changes) {
                Ok(()) => {
                    tracing::info!("regione IARU impostata da {my_call}: {region}");
                    let _ = std::fs::write(&mark, format!("{my_call} {region}\n"));
                }
                Err(e) => tracing::warn!("regione IARU non impostata: {e}"),
            }
        }
    }
    // le regole nuove dell'automazione: ora locale per la fascia oraria, paesi per le esclusioni, «nuovo modo» dal log come la scheda DXCC
    automation.set_local_offset(Arc::new(local_offset_secs));
    if let Some((db, worked)) = &enrichment {
        automation.set_countries((0..db.len()).filter(|&i| !db.entity(i).wae).map(|i| db.entity(i).name.clone()).collect());
        let (db, worked) = (Arc::clone(db), Arc::clone(worked));
        automation.set_new_mode_matcher(Arc::new(move |call, mode| {
            // log vuoto: tutto sarebbe «nuovo», come per le etichette delle decodifiche non si segnala nulla
            mode.is_some() && worked.read().is_ok_and(|w| !w.is_empty() && w.labels(call, None, None, mode, &db).new_mode)
        }));
    }
    // «nuovo stato» (USA): lo stato dalle ricerche QRZ.com/HamQTH gia' fatte (in memoria), gli stati lavorati dal log di Aurora e da Log4OM2
    if let Some(store) = &engine_settings {
        let (store, own, l4) = (Arc::clone(store), Arc::clone(&logbook), Arc::clone(&log4om_choice.current));
        let cache: Arc<Mutex<(u64, std::collections::BTreeMap<String, std::collections::BTreeSet<String>>)>> = Arc::default();
        automation.set_new_state_matcher(Arc::new(move |d, call, dial| {
            if !d.country.as_deref().is_some_and(|c| c.to_ascii_lowercase().starts_with("united states")) {
                return None;
            }
            let st = store.cached_state(call)?.trim().to_uppercase();
            if st.len() != 2 {
                return None;
            }
            let mut c = cache.lock().ok()?;
            let now = unix_secs();
            // gli stati lavorati si rileggono ogni 5 minuti
            if c.0 == 0 || now.saturating_sub(c.0) >= 300 {
                c.1 = worked_states(&own, &l4);
                c.0 = now.max(1);
            }
            // log senza stati: tutto sarebbe «nuovo», come per le altre novita' non si segnala nulla
            if c.1.is_empty() {
                return None;
            }
            let band = dial.and_then(rig_control::bands::amateur_band).map(str::to_ascii_lowercase);
            match c.1.get(&st) {
                None => Some((st, true)),
                Some(bands) => match band {
                    Some(b) if !bands.contains(&b) => Some((st, false)),
                    _ => None,
                },
            }
        }));
    }
    let live_log = enrichment.as_ref().map(|(db, worked)| (Arc::clone(db), Arc::clone(worked), log_sources.clone()));
    // ricevitore dei QSO dagli altri log (motore proprio): i QSO vanno solo nel log di Aurora, mai di nuovo verso i destinatari
    let log_in = engine_settings.as_ref().map(|store| {
        let own_port = config.udp_listen.port();
        let (tx, rx) = tokio::sync::watch::channel(log_in_config(&store.reports(), own_port));
        // un QSO arrivato da un altro log: la pagina del log si rilegge subito (avviso `log_in`, senza passare dal bus dei QSO registrati, che
        // li rimanderebbe fuori); si rinfrescano anche i «lavorati»
        let events = bus.events();
        let tell_screen = move || {
            let _ = events.send(Event::Notice { id: "log_in".to_string(), detail: unix_secs().to_string() });
        };
        let changed: Arc<dyn Fn() + Send + Sync> = match live_log.clone() {
            Some((db, worked, sources)) => Arc::new(move || {
                tell_screen();
                let (db, worked, sources) = (Arc::clone(&db), Arc::clone(&worked), sources.clone());
                tokio::task::spawn_blocking(move || refresh_worked(&sources, &db, &worked));
            }),
            None => Arc::new(move || tell_screen()),
        };
        let inbound = qso_export::inbound::Inbound::spawn(Arc::clone(&logbook), rx, changed);
        let store = Arc::clone(store);
        let mut changes = store.subscribe();
        tokio::spawn(async move {
            while changes.changed().await.is_ok() {
                let next = log_in_config(&store.reports(), own_port);
                tx.send_if_modified(|c| if *c == next { false } else { *c = next; true });
            }
        });
        inbound
    });
    // le schede Sequenza, Generali e Notifiche del motore proprio: dalle impostazioni di Aurora alla sequenza, alle etichette e al log
    if let Some(store) = &engine_settings {
        let r = store.reports();
        native_controls.monitor.store(!r.monitor_off_at_start, std::sync::atomic::Ordering::Relaxed);
        native_controls.set_sequence(sequence_settings(&r));
        native_controls.set_swr_limit(r.swr_limit_centi as f32 / 100.0);
        native_controls.set_ptt_lead_ms(r.tx_delay_ms);
        apply_wsjtx3_settings(&native_controls, &r);
        wire_fox_verifier(&native_controls, &bus);
        let (store, flags, filter, controls, live) = (Arc::clone(store), Arc::clone(&highlight_flags), Arc::clone(&log_filter), Arc::clone(&native_controls), live_log.clone());
        let mut changes = store.subscribe();
        tokio::spawn(async move {
            let (mut last_sequence, mut last_filter) = (sequence_settings(&r), r.log_filter);
            while changes.changed().await.is_ok() {
                let r = store.reports();
                controls.set_swr_limit(r.swr_limit_centi as f32 / 100.0);
                controls.set_ptt_lead_ms(r.tx_delay_ms);
                apply_wsjtx3_settings(&controls, &r);
                if let Ok(mut f) = flags.write() {
                    *f = r.highlights;
                }
                let sequence = sequence_settings(&r);
                if sequence != last_sequence {
                    controls.set_sequence(sequence.clone());
                    last_sequence = sequence;
                }
                if r.log_filter != last_filter {
                    if let Ok(mut f) = filter.write() {
                        *f = r.log_filter.clone();
                    }
                    last_filter = r.log_filter;
                    // il log si rilegge col filtro nuovo (fuori dal thread asincrono: legge file e basi di dati)
                    if let Some((db, worked, sources)) = live.clone() {
                        let _ = tokio::task::spawn_blocking(move || refresh_worked(&sources, &db, &worked)).await;
                    }
                }
            }
        });
    }
    let dxcc_loaded = enrichment.as_ref().map_or(0, |(db, _)| db.len());
    // il paese dei QSO messi a log, quando la ricerca QRZ.com/HamQTH non lo da'
    let cty_for_log = enrichment.as_ref().map(|(db, _)| Arc::clone(db));
    let worked_qsos = enrichment.as_ref().map_or(0, |(_, w)| w.read().map_or(0, |w| w.len()));
    let info = serde_json::json!({
        "version": aurora_core::version::APP_VERSION,
        "engine": match config.engine { EngineKind::Native => "native", EngineKind::Sim => "sim" },
        "tx_allowed": live_tx,
        "udp_listen": config.udp_listen.to_string(),
        "udp_forward": config.udp_forward.iter().map(ToString::to_string).collect::<Vec<_>>(),
        "export_udp": config.export_udp.iter().map(ToString::to_string).collect::<Vec<_>>(),
        "rig_control": config.rig_omnirig || config.rig_hamlib,
        "export_file": config.export_file.as_ref().map(|p| p.display().to_string()),
        "audio_device": config.audio_device,
        "cty_loaded": dxcc_loaded,
        "worked_qsos": worked_qsos,
        "limits": {
            "max_consecutive_cycles": config.auto_limits.max_consecutive_cycles,
            "max_per_day": config.auto_limits.max_per_day,
            "dead_man_secs": config.auto_limits.dead_man_secs,
            "run_unattended": config.auto_limits.run_unattended,
        },
    });
    let clock = clock_sync::ClockService::open(&config.data_dir.join("clock.json"), clock_sync::default_query(), Arc::new(clock_sync::SystemSetter));
    let _clock_task = clock.spawn();
    // DX Cluster: paese degli spot dal file cty.dat; nominativo di JTDX se non ne e' stato scelto uno; parte solo se acceso
    let wishlist = wishlist::WishlistService::open(&config.data_dir.join("wishlist.json"));
    // la regola «rispondi ai desiderati» dell'automazione guarda la stessa lista che avvisa
    {
        let list = Arc::clone(&wishlist);
        automation.set_wanted_matcher(Arc::new(move |d, dial| {
            wanted::alert_for_decode(&list.config(), d, dial, 0).map(|a| {
                match a.reason.as_str() {
                    "call" => "nominativo",
                    "prefix" => "prefisso",
                    "country" => "paese",
                    "grid" => "griglia",
                    other => other,
                }
                .to_string()
            })
        }));
    }
    let updates = updater::UpdateService::open(&config.data_dir.join("update.json"), env!("CARGO_PKG_VERSION"));
    // i QSO conclusi che aspettano la conferma della finestra («Richiedimi di loggare il QSO»)
    let log_prompt = Arc::new(remote_api::log_prompt::LogPrompt::new());
    let cluster = dx_cluster::ClusterService::open(&config.data_dir.join("dx-cluster.json"));
    // il livello dell'ingresso audio si regola sullo stesso dispositivo da cui viene la cascata
    // con il motore proprio il dispositivo e' quello della scheda Audio (store, poi ambiente); poi il gestore lo fa seguire a ogni cambio di ingresso
    let level_hint: Option<Option<String>> = match &engine_settings {
        Some(store) => audio_control::input_candidates(&store.audio().input, config.audio_device.as_deref()).into_iter().next().map(|(hint, _)| hint),
        None => config.audio_device.clone().map(Some),
    };
    // l'ingresso TCI o Cat4OM non e' un dispositivo di Windows: niente volume di registrazione da regolare (il livello si regola nella SDR o in Cat4OM)
    let level_hint = level_hint.filter(|h| !audio_control::is_network_input(h.as_deref()));
    let input_level = level_hint.and_then(|hint| match audio_control::find_endpoint(hint.as_deref()) {
        Ok(endpoint) => {
            let service = input_level::InputLevelService::open(Arc::new(endpoint), &config.data_dir.join("input-level.json"));
            match service.status() {
                Ok(_) => Some(service),
                Err(e) => {
                    tracing::warn!("livello dell'ingresso audio non regolabile: {e}");
                    None
                }
            }
        }
        Err(e) => {
            tracing::warn!("livello dell'ingresso audio non regolabile: {e}");
            None
        }
    });
    if let Some(service) = &input_level {
        service.spawn_auto(bus.subscribe_events());
    }
    // PSK Reporter e propagazione: spenti finche' non si accendono
    let online = online_info::OnlineService::open(&config.data_dir.join("online.json"), Arc::new(online_info::HttpFetch::new(env!("CARGO_PKG_VERSION"))));
    online::spawn_refresher(Arc::clone(&online), bus.subscribe_events());
    // chi usa LoTW (elenco pubblico dell'ARRL): la copia su disco si legge subito, il download va in un thread, mai bloccante; la copia vecchia resta se la rete manca
    let lotw: online_info::lotw::SharedLotw = Arc::default();
    online_info::lotw::spawn(Arc::clone(&lotw), config.data_dir.clone(), aurora_core::version::APP_VERSION.to_string());
    // lo storico dei messaggi ricevuti: se il file non si apre Aurora parte lo stesso e lo dice
    let history = match decode_history::HistoryStore::open(&config.data_dir.join("history.sqlite")) {
        Ok(store) => {
            let store = Arc::new(store);
            history::spawn_recorder(Arc::clone(&store), bus.subscribe_events(), config.history_days);
            Some(store)
        }
        Err(e) => {
            tracing::warn!("{e}");
            None
        }
    };
    if let Some((db, _)) = enrichment.as_ref() {
        let db = Arc::clone(db);
        cluster.set_enricher(Arc::new(move |call: &str| {
            db.lookup(call).map(|l| {
                let entity = db.entity(l.entity);
                (entity.name.clone(), entity.continent.clone())
            })
        }));
    }
    // il DX Cluster entra con il nominativo dei dati di stazione e lo segue se cambia nelle impostazioni
    cluster.set_station_call(&my_call);
    if let Some(store) = engine_settings.clone() {
        let (cluster, mut changes) = (Arc::clone(&cluster), store.subscribe());
        tokio::spawn(async move {
            while changes.changed().await.is_ok() {
                cluster.set_station_call(&store.reports().call);
            }
        });
    }
    cluster.restart();
    // Reverse Beacon Network e server spot locale: spenti di fabbrica (Impostazioni › Log, cluster e servizi)
    cluster.rbn().restart();
    let own_log = Arc::clone(&logbook);
    // i rapporti degli errori: spenti di fabbrica, si accendono in Impostazioni > Assistenza
    let rapporti = rapporti::Rapporti::avvia(&config.data_dir);
    // senza CAT la frequenza la sceglie l'operatore con le bande (`with_manual_dial`) e resta al riavvio
    let manual_file = config.data_dir.join(MANUAL_DIAL_FILE);
    let dial_hz = Arc::new(std::sync::atomic::AtomicU64::new(initial_dial(cat.backend(), std::fs::read_to_string(&manual_file).ok().and_then(|t| t.trim().parse().ok()))));
    wire_band_decoder(&digi, &cluster, &dial_hz, enrichment.as_ref().map(|(db, _)| Arc::clone(db)), &logbook, &config.data_dir);
    // QMAP: ricezione panoramica Q65 da un flusso I/Q (TCI o file); spento finche' non si sceglie la sorgente. Nominativo e locatore
    // (ipotesi AP e Doppler dell'eco) li legge dalle impostazioni della stazione a ogni uso.
    let qmap_service = qmap::QmapService::open(Some(&config.data_dir.join("qmap.json")));
    {
        let station = Arc::clone(&log_station);
        qmap_service.set_station(Arc::new(move || {
            let s = station();
            (s.call, s.grid)
        }));
    }
    // la pagina Contest: regole, contest attivo, log del contest; ascolta i QSO registrati e le decodifiche. Se un contest era attivo alla
    // chiusura, il motore riparte con la sua sequenza
    let contest_service = {
        let station = Arc::clone(&log_station);
        contest::ContestService::open(&config.data_dir, Arc::new(move || {
            let s = station();
            (s.call, s.grid)
        }), aurora_core::version::APP_VERSION)
    };
    contest_service.spawn(&bus);
    // i contest a cartella inclusi nell'installatore (sola lettura): quelli dell'utente li sostituiscono per nome
    contest_service.elenco().imposta_cartelle_incluse(config.contest_folders.clone());
    // i contest dei modi testuali distribuiti con Aurora: copiati la prima volta, senza toccare i file dell'utente
    if let Some(da) = &config.contest_defaults {
        let n = contest_service.elenco().copia_predefiniti(da);
        if n > 0 {
            tracing::info!("contest dei modi testuali: {n} file predefiniti copiati");
        }
    }
    // moltiplicatori DXCC dei contest: il paese del nominativo dal cty.dat gia' caricato
    if let Some((db, _)) = &enrichment {
        let db = Arc::clone(db);
        contest_service.imposta_paese(Arc::new(move |call: &str| db.lookup(call).map(|l| db.entity(l.entity).prefix.clone())));
        // punti per continente (YBDXPI): il continente del nominativo dal cty.dat
        if let Some((db_c, _)) = &enrichment {
            let db_c = Arc::clone(db_c);
            contest_service.imposta_continente(Arc::new(move |call: &str| db_c.lookup(call).map(|l| db_c.entity(l.entity).continent.clone())));
        }
    }
    if let Some(setup) = contest_service.setup()
        && bus.commands().try_send(aurora_core::Command::Contest(Some(setup))).is_err()
    {
        tracing::warn!("contest: la sequenza del contest attivo non e' arrivata al motore");
    }
    let state = AppState::new(bus.clone(), auth, Arc::clone(&logbook), TxPolicy::default_safe().with_live_tx(live_tx), config.secure_cookie)
        .with_station_info(info)
        .with_contest(Arc::clone(&contest_service))
        .with_open_access(config.open_access || read_open_access(&config.data_dir.join(OPEN_ACCESS_FILE)))
        .with_open_access_file(config.data_dir.join(OPEN_ACCESS_FILE))
        .with_local_trust(config.local_trust)
        .with_clock(Arc::clone(&clock))
        .with_cluster(Arc::clone(&cluster))
        .with_qmap(Arc::clone(&qmap_service))
        .with_log_prompt(Arc::clone(&log_prompt))
        .with_wishlist(Arc::clone(&wishlist))
        .with_input_level_if(input_level.clone())
        .with_update_installer_if(config.update_installer.clone().map(|h| h.0))
        .with_save_dialog_if(config.save_dialog.clone().map(|h| h.0))
        .with_crash_folder_if(config.crash_folder.clone().map(|h| h.0))
        .with_settings_backup(
            {
                let (dir, book) = (config.data_dir.clone(), Arc::clone(&logbook));
                Arc::new(move || {
                    let dest = support::desktop_dir().unwrap_or_else(|| dir.clone());
                    backup::make(&dir, &book, &dest, env!("CARGO_PKG_VERSION"))
                })
            },
            {
                let dir = config.data_dir.clone();
                Arc::new(move |bytes: Vec<u8>| backup::stage(&dir, &bytes))
            },
        )
        .with_support_bundle_if(Some({
            // il PTT si ricalcola a ogni pacchetto: la scelta in Impostazioni › Stazione › Radio puo' essere cambiata
            let config = config.clone();
            let cat = Arc::clone(&cat);
            Arc::new(move |req: remote_api::SupportRequest| {
                let ctx = support::Context {
                    data_dir: config.data_dir.clone(),
                    engine: match config.engine { EngineKind::Native => "native", EngineKind::Sim => "sim" }.to_string(),
                    ptt_method: if matches!(config.engine, EngineKind::Native) { ptt_method_for(&config, &cat) } else { "quello di JTDX".to_string() },
                    ptt_port: config.ptt_port.clone(),
                    version: aurora_core::version::APP_VERSION.to_string(),
                };
                support::build(&ctx, &req)
            }) as remote_api::SupportBundle
        }))
        .with_error_reports_if(Some(Arc::clone(&rapporti) as remote_api::ErrorReportsHandle))
        .with_online(Arc::clone(&online))
        .with_history_if(history)
        .with_lotw({
            let lotw = Arc::clone(&lotw);
            Arc::new(move |call: &str| lotw.read().ok()?.last_upload(call))
        })
        .with_updates(Arc::clone(&updates))
        .with_dxcc_if(enrichment.as_ref().map(|(db, _)| {
            let db = Arc::clone(db);
            Arc::new(move |call: &str| {
                db.lookup(call).map(|l| {
                    let e = db.entity(l.entity);
                    serde_json::json!({ "country": e.name, "continent": e.continent, "prefix": e.prefix, "wae_prefix": l.wae.map(|w| db.entity(w).prefix.clone()).unwrap_or_default(), "wae_continent": l.wae.map(|w| db.entity(w).continent.clone()).unwrap_or_default(), "cq_zone": l.cq_zone, "itu_zone": l.itu_zone, "lat": f64::from(e.lat_e2) / 100.0, "lon": f64::from(e.lon_e2) / 100.0 })
                })
            }) as remote_api::DxccProvider
        }))
        .with_ui_settings(ui_settings)
        .with_band_filters(band_filters)
        .with_stats_if(live_log.clone().map(|(db, worked, sources)| {
            Arc::new(move || {
                refresh_worked_if_changed(&sources, &db, &worked);
                match worked.read() {
                    Ok(w) => serde_json::json!({ "stats": w.stats(&db), "missing_dxcc": w.missing_dxcc(&db) }),
                    Err(_) => serde_json::json!({ "stats": serde_json::Value::Null, "missing_dxcc": [] }),
                }
            }) as Arc<dyn Fn() -> serde_json::Value + Send + Sync>
        }))
        .with_dxcc_matrix_if(live_log.clone().map(|(db, worked, sources)| {
            // la scheda rilegge le sorgenti a ogni richiesta (un QSO fatto in Log4OM2 compare anche senza riavviare Aurora)
            Arc::new(move |q: remote_api::MatrixQuery| {
                refresh_worked_if_changed(&sources, &db, &worked);
                let w = worked.read().map_err(|_| "QSO gia' fatti non disponibili".to_string())?;
                let opts = engine_jtdx::matrix::MatrixOptions { dig_with_ft8: q.dig_ft8, dig_with_ft4: q.dig_ft4, cw_row: q.cw };
                let mut out = serde_json::json!(w.matrix_with(&db, &opts));
                out["subject"] = match &q.call {
                    Some(call) => serde_json::json!(w.subject_with(call, q.grid.as_deref(), q.band.as_deref(), q.mode.as_deref(), &db, &opts)),
                    None => serde_json::Value::Null,
                };
                if q.compact
                    && let Some(map) = out.as_object_mut()
                {
                    map.remove("countries");
                }
                Ok(out)
            }) as remote_api::DxccMatrixProvider
        }))
        .with_log_station(log_station)
        .with_manual_dial({
            let dial = Arc::clone(&dial_hz);
            let file = config.data_dir.join(MANUAL_DIAL_FILE);
            let cat = Arc::clone(&cat);
            Arc::new(move |hz: u64| {
                dial.store(hz, std::sync::atomic::Ordering::Relaxed);
                if !keeps_manual_dial(cat.backend()) {
                    tracing::info!("frequenza a mano (radio configurata che non risponde, non ricordata): {hz} Hz");
                    return;
                }
                if let Err(e) = std::fs::write(&file, hz.to_string()) {
                    tracing::warn!("frequenza a mano non salvata: {e}");
                }
                tracing::info!("frequenza a mano (senza CAT): {hz} Hz");
            })
        })
        .with_log_deleted({
            let own_file = config.data_dir.join(OWN_LOG_FILE);
            // la copia di `AURORA_EXPORT_FILE` la scrive Aurora: i QSO cancellati uno per uno si tolgono anche da li'
            let copy = config.export_file.clone().filter(|f| *f != own_file);
            let live = live_log.clone();
            let settings = engine_settings.clone();
            Arc::new(move |gone: Option<Vec<logbook::LogEntry>>| {
                // HRDLOG.NET: solo i QSO cancellati uno per uno (mai «svuota il log» o «nuovo log», che arrivano senza elenco)
                if let (Some(gone), Some(service)) = (&gone, settings.as_ref().and_then(|s| s.reporting())) {
                    service.qsos_deleted(gone);
                }
                forget_in_own_file(&own_file, gone.as_deref());
                if let (Some(copy), Some(gone)) = (&copy, &gone) {
                    forget_in_own_file(copy, Some(gone));
                }
                if let Some((db, worked, sources)) = &live {
                    refresh_worked(sources, db, worked);
                }
            })
        })
        .with_log_edited({
            let own_file = config.data_dir.join(OWN_LOG_FILE);
            let copy = config.export_file.clone().filter(|f| *f != own_file);
            let live = live_log.clone();
            let settings = engine_settings.clone();
            Arc::new(move |change: logbook::LogChange| {
                if let Some(service) = settings.as_ref().and_then(|s| s.reporting()) {
                    service.qso_edited(&change.old, &change.new);
                }
                for file in std::iter::once(&own_file).chain(copy.iter()) {
                    correct_in_own_file(file, &change);
                }
                if let Some((db, worked, sources)) = &live {
                    refresh_worked(sources, db, worked);
                }
            })
        })
        .with_log_in({
            let inbound = log_in.clone();
            Arc::new(move || serde_json::json!(inbound.as_ref().map(|i| i.stats()).unwrap_or_default()))
        })
        .with_log_changed(match live_log.clone() {
            Some((db, worked, sources)) => Arc::new(move || refresh_worked(&sources, &db, &worked)),
            None => Arc::new(|| {}),
        })
        .with_log4om_if(Some({
            // il pannello Log segue il database scelto a caldo: con Log4OM2 i suoi QSO, senza il log interno di Aurora (con l'esportazione ADIF)
            let own = Arc::clone(&own_log);
            let dxcc = enrichment.as_ref().map(|(db, _)| Arc::clone(db));
            let current = Arc::clone(&log4om_choice.current);
            Arc::new(move |limit: usize| {
                if let Some(path) = current.read().ok().and_then(|p| p.clone()) {
                    return logbook::log4om::read_recent(&path, limit)
                        .map(|view| {
                            let mut v = serde_json::json!(view);
                            v["source"] = serde_json::json!("log4om");
                            v
                        })
                        .map_err(|e| e.to_string());
                }
                let country = |call: &str| dxcc.as_ref().and_then(|db| db.lookup(call).map(|l| db.entity(l.entity).name.clone())).unwrap_or_default();
                own.recent_view(limit, &country)
                    .map(|view| {
                        let mut v = serde_json::json!(view);
                        v["source"] = serde_json::json!("aurora");
                        v
                    })
                    .map_err(|e| e.to_string())
            }) as remote_api::Log4omProvider
        }))
        .with_open_dialog_if(config.open_dialog.clone().map(|h| h.0))
        .with_log4om_db(log4om_choice.control(live_log.clone()))
        // i quadrati lavorati: dagli stessi log della scheda DXCC (Aurora, file ADIF, Log4OM2), anche per banda, modo e conferma (Mappa DX);
        // senza paesi caricati, solo da Log4OM2 come prima
        .with_worked_map_if(with_states(Arc::clone(&own_log), Arc::clone(&log4om_choice.current), match (live_log.clone(), log4om_choice.current.read().ok().and_then(|p| p.clone())) {
            (Some((db, worked, sources)), _) => Some(Arc::new(move || {
                refresh_worked_if_changed(&sources, &db, &worked);
                let w = worked.read().map_err(|_| "QSO gia' fatti non disponibili".to_string())?;
                let cells = w.grid_cells();
                let mut squares: Vec<serde_json::Value> = Vec::new();
                let mut i = 0;
                while i < cells.len() {
                    let grid = cells[i].grid.clone();
                    let (mut count, mut bands) = (0u64, Vec::<String>::new());
                    while i < cells.len() && cells[i].grid == grid {
                        count += u64::from(cells[i].qsos);
                        if !bands.contains(&cells[i].band) {
                            bands.push(cells[i].band.clone());
                        }
                        i += 1;
                    }
                    squares.push(serde_json::json!({ "grid": grid, "count": count, "bands": bands }));
                }
                Ok(serde_json::json!({ "squares": squares, "cells": cells }))
            }) as remote_api::WorkedMapProvider),
            (None, Some(path)) => Some(Arc::new(move || {
                logbook::log4om::worked_squares(&path)
                    .map(|squares| serde_json::json!({ "squares": squares }))
                    .map_err(|e| e.to_string())
            }) as remote_api::WorkedMapProvider),
            // senza file dei paesi: i quadrati dal solo log di Aurora
            (None, None) => {
                let own = Arc::clone(&own_log);
                Some(Arc::new(move || {
                    let rows = own.all_qsos().map_err(|e| e.to_string())?;
                    let mut cells: std::collections::BTreeMap<(String, String, String), (u32, u32, u32)> = std::collections::BTreeMap::new();
                    for q in &rows {
                        let g = q.grid.trim().to_uppercase();
                        let b = g.as_bytes();
                        if b.len() < 4 || !(b'A'..=b'R').contains(&b[0]) || !(b'A'..=b'R').contains(&b[1]) || !b[2].is_ascii_digit() || !b[3].is_ascii_digit() {
                            continue;
                        }
                        let c = cells.entry((g[..4].to_string(), q.band.trim().to_lowercase(), q.mode.trim().to_uppercase())).or_default();
                        c.0 += 1;
                        match q.confirmed {
                            Some(true) => c.1 += 1,
                            Some(false) => c.2 += 1,
                            None => {}
                        }
                    }
                    let mut squares: Vec<serde_json::Value> = Vec::new();
                    let mut last: Option<(String, u64, Vec<String>)> = None;
                    for ((grid, band, _), (n, _, _)) in &cells {
                        match &mut last {
                            Some((g, count, bands)) if g == grid => {
                                *count += u64::from(*n);
                                if !bands.contains(band) {
                                    bands.push(band.clone());
                                }
                            }
                            _ => {
                                if let Some((g, count, bands)) = last.take() {
                                    squares.push(serde_json::json!({ "grid": g, "count": count, "bands": bands }));
                                }
                                last = Some((grid.clone(), u64::from(*n), vec![band.clone()]));
                            }
                        }
                    }
                    if let Some((g, count, bands)) = last {
                        squares.push(serde_json::json!({ "grid": g, "count": count, "bands": bands }));
                    }
                    let cells: Vec<serde_json::Value> = cells
                        .into_iter()
                        .map(|((grid, band, mode), (qsos, confirmed, unconfirmed))| serde_json::json!({ "grid": grid, "band": band, "mode": mode, "qsos": qsos, "confirmed": confirmed, "unconfirmed": unconfirmed }))
                        .collect();
                    Ok(serde_json::json!({ "squares": squares, "cells": cells }))
                }) as remote_api::WorkedMapProvider)
            }
        }))
        .with_frequencies(Arc::clone(&frequencies))
        .with_schedule(Arc::clone(&schedule))
        .with_settings_saver(settings_saver)
        .with_rules_saver(Arc::new(move |rules: &Rules| save_rules(&rules_path, rules)))
        .with_rig_if(match config.engine {
            // motore proprio: i pulsanti agiscono sul decoder; frequenza e cambio banda vanno alla radio (OmniRig) se c'e'
            EngineKind::Native => {
                // la radio e' il servizio CAT (Hamlib o OmniRig, scelto e collegato dalla scheda Radio, anche dopo l'avvio)
                let radio = Some(Arc::clone(&cat) as Arc<dyn rig_control::Rig>);
                Some(Arc::new(engine_native::NativeRig::new(Arc::clone(&native_controls), radio)) as Arc<dyn rig_control::Rig>)
            }
            EngineKind::Sim => config.rig_hamlib.then(|| Arc::clone(&cat) as Arc<dyn rig_control::Rig>),
        })
        .with_cat(Arc::clone(&cat))
        .with_rotator(Arc::clone(&rotator))
        .with_sstv(Arc::clone(&sstv))
        .with_wefax(Arc::clone(&wefax))
        .with_digi(Arc::clone(&digi))
        .with_sat(Arc::clone(&sat))
        .with_automation(automation);
    // il QMAP non cerca nelle meta' del minuto in cui la stazione trasmette
    qmap_service.set_tx_probe(state.transmitting_probe());
    // l'audio del decodificatore: con il motore proprio lo apre e lo cambia a caldo il gestore della scheda Audio (`audio_control`)
    // anche questa coda ha un tetto (30 s): senza, se il passaggio qui sotto restava indietro, ogni blocco della scheda restava in memoria
    // (rapporto del 2026-12-04: circa 10 MB al minuto con l'ingresso a 44,1 kHz, oltre 20 GB in un giorno)
    let (native_tx, captured) = audio_spectrum::queue::channel_named(audio_spectrum::queue::DEFAULT_MAX_SECS, "verso il passaggio (SSTV, WEFAX, modi testuali, motore)");
    // un passaggio in mezzo: ogni blocco va al decodificatore FT8 com'e' e, solo con l'ascolto SSTV acceso, una copia va all'SSTV.
    // Verso il motore una coda con un tetto (30 s di audio): se il motore resta fermo si buttano i blocchi vecchi invece di crescere
    let (to_engine, native_rx) = audio_spectrum::queue::channel(audio_spectrum::queue::DEFAULT_MAX_SECS);
    {
        let sstv = Arc::clone(&sstv);
        let wefax = Arc::clone(&wefax);
        let digi = Arc::clone(&digi);
        let spawned = std::thread::Builder::new().name("aurora-audio-tap".into()).spawn(move || {
            use audio_spectrum::queue::ChunkSource as _;
            loop {
                let chunk = match captured.recv_timeout(std::time::Duration::from_secs(1)) {
                    Ok(chunk) => chunk,
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                };
                sstv.feed(chunk.rate, &chunk.samples);
                wefax.feed(chunk.rate, &chunk.samples);
                digi.feed(chunk.rate, &chunk.samples);
                if to_engine.send(chunk).is_err() {
                    break;
                }
            }
        });
        if let Err(e) = spawned {
            tracing::error!("passaggio dell'audio verso l'SSTV non avviato: {e}");
        }
    }
    // la chiavetta RTL-SDR come ingresso audio (solo con il motore proprio; SDR in prova, spento di fabbrica): qui si leggono solo le
    // impostazioni. Elenco delle chiavette e sintonia partono quando servono, mai con l'SDR spento
    let sdr_manager: Option<Arc<sdr_input::SdrManager>> = engine_settings.as_ref().map(|_| {
        let sdr = sdr_input::SdrManager::system(&config.data_dir);
        sdr.follow(&bus.events());
        sdr
    });
    let audio_manager: Option<Arc<audio_control::AudioManager>> = engine_settings.as_ref().map(|store| {
        let level = input_level.clone();
        let hook: audio_control::InputHook = Arc::new(move |name| {
            if let Some(level) = &level
                && !audio_control::is_network_input(Some(name))
            {
                match audio_control::find_endpoint(Some(name)) {
                    Ok(endpoint) => level.set_control(Arc::new(endpoint)),
                    Err(e) => tracing::warn!("livello dell'ingresso audio non regolabile su {name}: {e}"),
                }
            }
        });
        let backend = Arc::new(audio_control::CpalBackend { rows: bus.spectrum(), events: bus.events(), cat: Some(Arc::clone(&cat)), sdr: sdr_manager.clone() });
        audio_control::AudioManager::new(backend, native_tx.clone(), store.audio(), config.audio_device.clone(), config.audio_out_device.clone(), &config.data_dir, hook)
    });
    let state = match (&engine_settings, &audio_manager) {
        (Some(store), Some(manager)) => {
            store.set_feature(remote_api::engine_settings::Feature::AudioControl, true);
            state.with_engine_settings(Arc::clone(store)).with_audio(Arc::clone(manager) as Arc<dyn remote_api::audio_api::AudioControl>)
        }
        _ => state,
    };
    let state = match &sdr_manager {
        Some(sdr) => {
            // frequenza e modo della stazione per il primo ricevitore; l'uscita della trasmissione, che l'ascolto in cuffia non usa mai
            let station = state.clone();
            sdr.set_station_source(Arc::new(move || station.current_status().map(|s| (s.dial_hz, s.mode))));
            if let Some(audio) = &audio_manager {
                let audio = Arc::clone(audio);
                sdr.set_tx_output_source(Arc::new(move || audio.output_name()));
            }
            state.with_sdr(Arc::new(sdr_input::SdrHandle(Arc::clone(sdr))) as Arc<dyn remote_api::sdr_api::SdrControl>)
        }
        None => state,
    };
    // scarico delle conferme da LoTW (pagina «LoTW» delle Impostazioni): solo con le impostazioni del motore proprio, spento di fabbrica
    let state = if state.engine_settings.is_some() {
        let agent = reporting::clublog::agent_name(&format!("Aurora/{}", aurora_core::version::APP_VERSION));
        let path = config.data_dir.join(reporting::lotw_download::STATE_FILE);
        state.with_lotw_download(Arc::new(reporting::lotw_download::Downloader::new(reporting::lotw_download::URL, &agent, reporting::lotw_download::TIMEOUT, Some(path))))
    } else {
        state
    };

    // collegamento della radio all'avvio (AURORA_RIG o «collega all'avvio»): in un thread, per non fermare l'avvio se la radio tarda
    {
        let forced = config.rig_hamlib || (config.rig_omnirig && config.engine == EngineKind::Native);
        let cat = Arc::clone(&cat);
        std::thread::spawn(move || {
            cat.start_up(forced);
        });
    }

    let commands = bus.take_command_rx().ok_or_else(|| StartError::Io("canale dei comandi gia' preso".into()))?;
    let io = EngineIo { events: bus.events(), spectrum: bus.spectrum(), commands };
    let mut native_live: Option<engine_native::LiveConfig> = None;
    let engine_task = match config.engine {
        EngineKind::Native => {
            // il motore proprio decodifica dall'audio della cascata (avviato piu' sotto); qui si prepara cio' che pubblica
            let (call, grid) = (my_call.clone(), my_grid.clone());
            let own_continent = enrichment.as_ref().and_then(|(db, _)| db.lookup(&call).map(|hit| db.entity(hit.entity).continent.clone()));
            let grid_db = enrichment.as_ref().map(|(db, _)| Arc::clone(db));
            let enrich = enrichment.map(|(db, worked)| Arc::new(Mutex::new(engine_jtdx::enrich::Enrichment::with_shared(db, worked).with_flags(Arc::clone(&highlight_flags)))));
            let mode_controls = Arc::clone(&native_controls);
            let (pota_online, pota_log) = (Arc::clone(&online), Arc::clone(&logbook));
            // doppione POTA al cambio di parco (#176, spento di fabbrica): il parco attuale di una stazione dagli spot gia' letti, niente rete in piu'
            {
                let online = Arc::clone(&online);
                native_controls.set_pota_park_hook(Arc::new(move |call: &str| {
                    let now_ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
                    online.current_park(call, now_ms)
                }));
            }
            // con le Automazioni accese in modo reale il motore non risponde a chi le loro regole o i filtri di Attivita' di banda escludono
            {
                let (automation, enrich, dial, controls) = (caller_automation.clone(), enrich.clone(), Arc::clone(&dial_hz), Arc::clone(&native_controls));
                native_controls.set_caller_filter(Some(Arc::new(move |call: &str, text: &str| {
                    let band = rig_control::bands::amateur_band(dial.load(std::sync::atomic::Ordering::Relaxed));
                    let (country, continent) = enrich
                        .as_ref()
                        .and_then(|e| e.lock().ok().map(|e| e.annotate_in(text, band, Some(controls.mode().name()))))
                        .map_or((None, None), |a| (a.country, a.continent));
                    let d = aurora_core::DecodedMessage { text: text.to_string(), country, continent, ..aurora_core::DecodedMessage::default() };
                    automation.refuse_caller(&d, call)
                })));
            }
            // un QSO appena registrato non e' piu' una novita' (con JTDX lo fa il suo motore: `to_qso` + `record_qso`)
            if let Some(enrich) = &enrich {
                let enrich = Arc::clone(enrich);
                let mut events = bus.subscribe_events();
                tokio::spawn(async move {
                    let mut lag = aurora_core::lag::LagWatch::new("novita' dei QSO registrati");
                    loop {
                        match events.recv().await {
                            Ok(Event::QsoLogged(q)) => {
                                if let Ok(e) = enrich.lock() {
                                    // la data del QSO se c'e' (un QSO da un log esterno o da UDP puo' essere di un altro giorno), altrimenti oggi
                                    if q.time_on_unix_ms > 0 {
                                        e.record_qso_on(&q.call, &q.grid, &q.band, &q.mode, aurora_core::adif::utc_day(q.time_on_unix_ms / 1000));
                                    } else {
                                        e.record_qso(&q.call, &q.grid, &q.band, &q.mode);
                                    }
                                }
                            }
                            Ok(_) => {}
                            Err(broadcast::error::RecvError::Lagged(n)) => lag.lost(n),
                            Err(broadcast::error::RecvError::Closed) => break,
                        }
                    }
                });
            }
            // i nominativi gia' collegati insegnano al filtro contro i falsi decode chi esiste
            let log_calls = enrich.as_ref().and_then(|e| e.lock().ok().map(|g| g.shared_worked())).map(|worked| {
                Arc::new(move || worked.read().map(|w| w.calls()).unwrap_or_default()) as Arc<dyn Fn() -> Vec<String> + Send + Sync>
            });
            // il locatore deve essere credibile per il paese del nominativo (cty.dat)
            let grid_check = grid_db.map(|db| engine_native::GridCheck::new(move |call, grid| db.grid_plausible(call, grid)));
            let lotw_of: Arc<dyn Fn(&str) -> Option<String> + Send + Sync> = Arc::new(move |text| {
                let sender = engine_jtdx::text::parse_message(text).sender?;
                lotw.read().ok()?.last_upload(&sender)
            });
            native_live = Some(engine_native::LiveConfig {
                log_calls,
                grid_check,
                lotw_of: Some(lotw_of),
                de_call: call,
                de_grid: grid,
                own_continent,
                dial_hz: Arc::clone(&dial_hz),
                controls: Arc::clone(&native_controls),
                transmitter: audio_manager.as_ref().and_then(|m| {
                    let free_tx: FreeTx = Arc::new(std::sync::atomic::AtomicBool::new(false));
                    let transmitter = build_transmitter(&config, &cat, &native_controls, &free_tx, &tx_interlock, m.build_output()?);
                    if transmitter.is_none() {
                        m.output_closed();
                    }
                    let manager = Arc::clone(m);
                    // su Windows «Lvl TX» e' il volume della scheda solo se l'utente lo sceglie, di fabbrica attenua il segnale come JTDX; altrove quel comando non c'e' e attenua sempre
                    // (senza, su Linux si trasmetteva sempre al massimo)
                    transmitter.map(|transmitter| {
                        let inner = Arc::clone(&transmitter) as Arc<dyn engine_native::TxPort>;
                        if cfg!(windows) {
                            let output: Arc<dyn Fn() -> Option<String> + Send + Sync> = Arc::new(move || manager.output_name());
                            // l'SSTV trasmette con la stessa catena: prima di partire riallinea il volume di Windows al cursore Pwr
                            let user_set = Arc::new(std::sync::atomic::AtomicBool::new(false));
                            let volume = Arc::new(WindowsVolumePort { inner: Arc::clone(&inner), output: Arc::clone(&output), controls: Arc::clone(&native_controls), user_set: Arc::clone(&user_set), started: std::sync::atomic::AtomicBool::new(true) });
                            sstv.set_tx_port(Arc::new(SstvTx { transmitter: Arc::clone(&transmitter), volume: Some(Arc::clone(&volume)), free_tx: Arc::clone(&free_tx) }));
                            digi.set_tx_port(Arc::new(DigiTx { transmitter, volume: Some(volume), free_tx: Arc::clone(&free_tx), cat: Arc::clone(&cat) }));
                            let port = WindowsVolumePort { inner, output, controls: Arc::clone(&native_controls), user_set, started: std::sync::atomic::AtomicBool::new(false) };
                            Arc::new(EngineTxPort { inner: Arc::new(port), free_tx }) as Arc<dyn engine_native::TxPort>
                        } else {
                            drop(manager);
                            sstv.set_tx_port(Arc::new(SstvTx { transmitter: Arc::clone(&transmitter), volume: None, free_tx: Arc::clone(&free_tx) }));
                            digi.set_tx_port(Arc::new(DigiTx { transmitter, volume: None, free_tx: Arc::clone(&free_tx), cat: Arc::clone(&cat) }));
                            Arc::new(EngineTxPort { inner, free_tx }) as Arc<dyn engine_native::TxPort>
                        }
                    })
                }),
                band_of: Arc::new(|hz| rig_control::bands::amateur_band(hz).map(str::to_string)),
                annotate: Arc::new(move |text, band| match &enrich {
                    Some(e) => match e.lock() {
                        Ok(e) => {
                            let mode = mode_controls.mode().name();
                            let a = e.annotate_in(text, band, Some(mode));
                            // doppioni POTA (spenti di fabbrica): un «CQ POTA» gia' lavorato torna da lavorare se oggi (UTC) non e' a log su banda e modo
                            let tag = online_info::pota::worked_tag_for_hunter(pota_online.settings().pota_dupes, text, a.tag, || {
                                let (Some(call), Some(band)) = (engine_jtdx::text::parse_message(text).sender, band) else { return true };
                                let today = logbook::adif::utc_date(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()));
                                pota_log.is_dupe_on_day(&call, band, mode, &today).unwrap_or(true)
                            });
                            // diagnosi delle etichette che mancano (issue sul paese nuovo per banda senza «NEW BAND»): le prime 40 decodifiche senza etichetta,
                            // con paese noto, finiscono nel registro con banda e modo, per capire se la banda era nota e a quale stazione si riferiva
                            if tag.is_none() && a.country.is_some() {
                                static UNTAGGED_LOGGED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
                                if UNTAGGED_LOGGED.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 40 {
                                    tracing::info!("etichetta assente: «{text}» banda {band:?} modo {mode} paese {:?}", a.country);
                                }
                            }
                            engine_native::Annotated { country: a.country, continent: a.continent, tag, unconfirmed: a.unconfirmed, last_qso: a.last_qso, state: a.state, state_novelty: a.state_novelty }
                        }
                        Err(_) => engine_native::Annotated::default(),
                    },
                    None => engine_native::Annotated::default(),
                }),
            });
            // i comandi della pagina e dell'automazione (doppio clic, CQ, STOP, frequenza Tx) arrivano al motore proprio
            let mut commands = io.commands;
            let controls = Arc::clone(&native_controls);
            
            tokio::spawn(async move {
                while let Some(command) = commands.recv().await {
                    let mapped = match command {
                        aurora_core::Command::HaltTx => engine_native::TxCommand::Halt,
                        aurora_core::Command::StopAutoTx => engine_native::TxCommand::StopAuto,
                        aurora_core::Command::Reply { decode_id } => engine_native::TxCommand::Reply { decode_id },
                        aurora_core::Command::QueueReply { decode_id } => engine_native::TxCommand::QueueReply { decode_id },
                        aurora_core::Command::SendFreeText { text, send } => engine_native::TxCommand::FreeText { text, send },
                        aurora_core::Command::CallCq { modifier } => engine_native::TxCommand::CallCq { modifier: Some(modifier).filter(|m| !m.trim().is_empty()) },
                        aurora_core::Command::SetTxFrequency { hz } => engine_native::TxCommand::SetTxFreq(hz),
                        aurora_core::Command::SetDx { call, grid } => engine_native::TxCommand::SetDx {
                            call: Some(call).filter(|c| !c.is_empty()),
                            grid: Some(grid).filter(|g| !g.is_empty()),
                            generate: true,
                        },
                        aurora_core::Command::SetReport { db } => engine_native::TxCommand::SetReport(db),
                        aurora_core::Command::Tune { on } => engine_native::TxCommand::Tune(on),
                        aurora_core::Command::LogQso => engine_native::TxCommand::LogQso,
                        aurora_core::Command::Fox(cmd) => engine_native::TxCommand::Fox(cmd),
                        aurora_core::Command::Contest(setup) => {
                            // si ricorda nei controlli, cosi' vale anche per una trasmissione che riparte da capo
                            controls.set_contest(setup);
                            continue;
                        }
                    };
                    if let Err(e) = controls.send(mapped) {
                        tracing::warn!("comando di trasmissione non consegnato: {e}");
                    }
                }
            })
        }
        EngineKind::Sim => tokio::spawn(SimEngine::new(SimConfig { seed: 1, cycle_ms: config.cycle_ms }).run(io)),
    };

    // con il motore proprio non c'e' JTDX a parlare il protocollo UDP di WSJT-X con GridTracker (e, tramite lui, Log4OM2): lo fa Aurora.
    // Destinatari, invio dell'ADIF e comandi accettati vengono dalle impostazioni di Aurora (il primo server UDP); a ogni modifica si riavvia
    // solo l'emettitore (qualche istante, senza toccare il resto).
    let udp_emitter: Arc<tokio::sync::Mutex<Option<udp_emitter::Emitter>>> = Arc::new(tokio::sync::Mutex::new(None));
    if config.engine == EngineKind::Native && config.udp_emit {
        let wanted = udp_settings(&config, engine_settings.as_deref(), &my_call, &my_grid);
        if let Some(store) = &engine_settings {
            store.set_feature(remote_api::engine_settings::Feature::UdpEmitter, true);
        }
        let inhibit: Arc<dyn udp_emitter::InhibitControl> = Arc::new(InhibitBridge { interlock: Arc::clone(&tx_interlock), controls: Arc::clone(&native_controls) });
        *udp_emitter.lock().await = start_udp_emitter(&wanted, &bus, &native_controls, &state, &inhibit).await;
        if let Some(store) = engine_settings.clone() {
            let (slot, config, bus, controls, call, grid, app) = (Arc::clone(&udp_emitter), config.clone(), bus.clone(), Arc::clone(&native_controls), my_call.clone(), my_grid.clone(), state.clone());
            let inhibit = Arc::clone(&inhibit);
            let mut changes = store.subscribe();
            let mut running = wanted;
            tokio::spawn(async move {
                while changes.changed().await.is_ok() {
                    let next = udp_settings(&config, Some(&store), &call, &grid);
                    if next == running {
                        continue;
                    }
                    let mut slot = slot.lock().await;
                    if let Some(old) = slot.take() {
                        old.shutdown().await;
                    }
                    *slot = start_udp_emitter(&next, &bus, &controls, &app, &inhibit).await;
                    running = next;
                }
            });
        }
    }

    if let Some(store) = &engine_settings {
        wire_reporting(store, &bus, &native_controls, &config.data_dir, config.tx_power.clone().unwrap_or_default(), Arc::clone(&log_prompt), &logbook, cty_for_log.clone());
        // lo stato «in onda» di HRDLOG.NET parte solo con la radio collegata
        if let (Some(service), Some(cat)) = (store.reporting(), state.cat.clone()) {
            service.set_rig_probe(Arc::new(move || cat.is_usable()));
        }
    }

    // la lista dei desiderati: guarda messaggi e spot e avvisa (anche a pagina chiusa)
    wanted::spawn_watcher(Arc::clone(&wishlist), bus.events(), Some(Arc::clone(&cluster)));
    // Lorenzo: notifiche sul telefono anche a finestra chiusa (spente di fabbrica, regole della finestra)
    lorenzo_phone::spawn(lorenzo_ui, Arc::clone(&wishlist), bus.events());

    // le nuove versioni sul repository: un controllo poco dopo l'avvio e poi ogni qualche ora
    {
        let phone = Arc::clone(&wishlist);
        updates::spawn_checker(Arc::clone(&updates), bus.events(), Arc::new(move || phone.config().notify_url), config.update_installer.clone().map(|h| h.0), Duration::from_secs(1));
    }

    // «Non decodificare a radio scollegata»: lo stato del CAT al motore ogni secondo, solo con l'opzione accesa (spenta, il motore decodifica
    // sempre e lo stato non serve). Il sistema si rilegge a ogni giro: si puo' cambiare CAT a programma aperto
    if config.engine == EngineKind::Native {
        let cat = Arc::clone(&cat);
        let controls = Arc::clone(&native_controls);
        std::thread::spawn(move || {
            loop {
                if engine_native::decode_opts::current().no_decode_without_radio {
                    observe_cat_for_decoding(&cat, &controls);
                } else {
                    controls.radio_gate.observe(false, false, 0);
                }
                std::thread::sleep(Duration::from_secs(1));
            }
        });
    }

    // la frequenza della radio per il motore proprio. Il CAT la tiene gia' in memoria (la lettura costa niente) e si rilegge ogni decimo di secondo
    // (il CAT Hamlib segue la sintonia girata a mano con letture della sola frequenza ogni 200-400 ms);
    // OmniRig la chiede a PowerShell (qualche centinaio di millisecondi a lettura): si aspetta quattro volte il tempo che e' costata, per non
    // tenere occupato il computer. Prima era ogni 3 s e il cambio di frequenza compariva in ritardo.
    if config.engine == EngineKind::Native
        && let Some(rig) = state.rig.clone()
    {
        let dial = Arc::clone(&dial_hz);
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(follow_dial_once(rig.as_ref(), &dial));
            }
        });
        // gli strumenti della radio (S-meter in ricezione; potenza, ROS, ALC in trasmissione) letti dal CAT Hamlib: il CAT limita da solo il ritmo
        // delle letture (250 ms in ricezione, 200 ms in trasmissione, un comando per giro sulle seriali lente); con OmniRig o senza radio restano spenti
        let cat = Arc::clone(&cat);
        let controls = Arc::clone(&native_controls);
        std::thread::spawn(move || {
            loop {
                if let Ok(rig) = cat.hamlib() {
                    rig.set_external_tx(controls.transmitting.load(std::sync::atomic::Ordering::Relaxed));
                }
                match rig_control::Rig::meters(cat.as_ref()) {
                    Ok(meters) => {
                        controls.set_meters(Some(meters));
                        std::thread::sleep(Duration::from_millis(100));
                    }
                    Err(_) => {
                        controls.set_meters(None);
                        std::thread::sleep(Duration::from_secs(1));
                    }
                }
            }
        });
    }

    spawn_start_on_main_frequency(state.clone(), config.data_dir.clone());
    remote_api::spawn_lotw_download(state.clone());
    // la programmazione delle bande ha senso solo se la radio e' comandabile
    if let Some(rig) = state.rig.clone() {
        spawn_scheduler(state.clone(), rig.clone());
        band_hop::spawn(state.clone(), rig.clone());
    }

    let mut app = build_router(state.clone()).route("/api/{*rest}", any(|| async { StatusCode::NOT_FOUND }));
    if let Some(ui) = &config.ui_dir {
        let index = ui.join("index.html");
        // il browser deve ricontrollare la pagina a ogni apertura: senza, dopo un aggiornamento resta quella vecchia
        app = app.fallback_service(ServeDir::new(ui).fallback(ServeFile::new(index))).layer(axum::middleware::map_response(
            |mut response: axum::response::Response| async move {
                response
                    .headers_mut()
                    .entry(axum::http::header::CACHE_CONTROL)
                    .or_insert(axum::http::HeaderValue::from_static("no-cache"));
                response
            },
        ));
    }

    // la cascata viene dall'audio; se l'ingresso non c'e' Aurora parte lo stesso e lo dice
    // il motore proprio decodifica l'audio della cascata (e in ombra, con `AURORA_NATIVE_DECODE`, si confronta con JTDX)
    // modo, frequenza e trasmissione si pubblicano subito, anche se l'ingresso audio non c'e' (il motore che decodifica parte con l'audio)
    if let Some(live) = native_live.clone() {
        engine_native::publish_status(bus.events(), live);
    }
    let start_engine = {
        let (events, dir, record, live, engine_state) = (bus.events(), config.data_dir.clone(), config.native_record, native_live.take(), state.clone());
        move |save: Option<Arc<engine_native::SaveSettings>>| {
            let engine = engine_native::start_with_save(events, native_rx, dir, record, live, save);
            engine_state.set_native_status(Arc::new(move || engine.status()));
        }
    };
    let audio = match &audio_manager {
        // motore proprio: ingresso, canali e salvataggio vengono dalla scheda Audio e si cambiano a caldo; il decodificatore parte con il primo ingresso aperto
        Some(manager) => {
            // periodi salvati e ALL.TXT oltre i giorni scelti nella scheda Audio: pulizia all'avvio e una volta al giorno
            engine_native::cleanup::spawn_daily(manager.save_settings(), config.data_dir.clone());
            manager.set_engine_starter(Box::new(move |save| start_engine(Some(save))));
            manager.open_initial_input();
            // la scheda audio della radio puo' comparire dopo (radio accesa dopo Aurora, cavo USB rimesso): si riprova da soli
            // e puo' sparire durante l'uso: ogni 5 s si controlla e, se manca, si riprova (l'avviso al massimo ogni 2 minuti)
            if manager.wants_input() {
                let m = Arc::clone(manager);
                // il decodificatore parte con il primo ingresso aperto e ha bisogno del runtime asincrono: senza, riaprire l'audio da
                // questo thread mandava Aurora in crash («there is no reactor running», 0.11.155-0.11.158)
                let runtime = tokio::runtime::Handle::current();
                std::thread::spawn(move || {
                    let _runtime = runtime.enter();
                    let mut missing = !m.has_input();
                    // Mentre l'ingresso manca, ogni tentativo enumera i dispositivi
                    // via CPAL/PulseAudio e perde connessioni lato server: si
                    // raddoppia l'attesa fino a 60 s (con l'ingresso aperto il
                    // controllo resta ogni 5 s per accorgersi subito della perdita).
                    let mut delay = std::time::Duration::from_secs(5);
                    loop {
                        std::thread::sleep(delay);
                        if m.retry_input() {
                            if missing {
                                tracing::info!("ingresso audio trovato: la ricezione riparte");
                                missing = false;
                            }
                            delay = std::time::Duration::from_secs(5);
                        } else {
                            missing = true;
                            aurora_core::notice::notice("audio_missing", "");
                            delay = std::cmp::min(delay * 2, std::time::Duration::from_secs(60));
                        }
                    }
                });
            }
            None
        }
        None => {
            let tap = config.native_decode.then(|| native_tx.clone());
            let handle = config.audio_device.as_deref().and_then(|hint| match run_capture_tapped(Some(hint), bus.spectrum(), bus.events(), tap) {
                Ok(handle) => Some(handle),
                Err(e) => {
                    tracing::warn!("cascata audio non attiva: {e}");
                    None
                }
            });
            if config.native_decode && handle.is_some() {
                start_engine(None);
            }
            handle
        }
    };

    let listener = TcpListener::bind(config.bind)
        .await
        .map_err(|e| StartError::Io(port_error(config.bind, &e)))?;
    let addr = listener.local_addr().map_err(|e| StartError::Io(e.to_string()))?;
    state.lan.set_port(addr.port());
    // nome fisso in casa (aurora.local): solo se il server e' raggiungibile dalla rete; parte in disparte per non ritardare l'avvio
    let announcer: Arc<std::sync::Mutex<Option<remote_api::lan::Announcer>>> = Arc::default();
    if !addr.ip().is_loopback() {
        let slot = Arc::clone(&announcer);
        let lan = Arc::clone(&state.lan);
        tokio::task::spawn_blocking(move || {
            let started = remote_api::lan::Announcer::start(addr.port(), &lan);
            if let Ok(mut s) = slot.lock() {
                *s = started;
            }
        });
    }

    let closing = state.clone();
    let cat_for_task = Arc::clone(&cat);
    let audio_for_task = audio_manager.clone();
    let reporting_for_task = engine_settings.as_ref().and_then(|store| store.reporting());
    let task = tokio::spawn(async move {
        let served = axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>())
            .with_graceful_shutdown(async move {
                shutdown.await;
                closing.begin_shutdown();
            })
            .await;
        if let Err(e) = served {
            tracing::error!("server terminato con errore: {e}");
        }
        engine_task.abort();
        // l'annuncio mDNS si spegne con Aurora
        if let Ok(mut s) = announcer.lock() {
            s.take();
        }
        // gli spot PSK Reporter ancora in coda partono prima di chiudere (al massimo 2 s, per non ritardare la chiusura)
        if let Some(service) = &reporting_for_task {
            service.flush_psk_now(std::time::Duration::from_secs(2)).await;
        }
        if let Some(emitter) = udp_emitter.lock().await.take() {
            emitter.shutdown().await;
        }
        if let Some(manager) = &audio_for_task {
            manager.shutdown();
        }
        drop(audio);
        // alla chiusura il PTT si spegne e la radio si libera
        let _ = tokio::task::spawn_blocking(move || cat_for_task.shutdown()).await;
        CORE_STOPPED.store(true, std::sync::atomic::Ordering::SeqCst);
    });
    {
        // radio, PTT, audio e i valori personali da togliere si rileggono a ogni rapporto
        let state = state.clone();
        let config = config.clone();
        let cat = Arc::clone(&cat);
        // la diagnostica del pacchetto di assistenza: comandi alla radio, impostazioni e stato, ambiente, interfaccia
        {
            let state = state.clone();
            let config = config.clone();
            let cat = Arc::clone(&cat);
            let controls = Arc::clone(&native_controls);
            let avvio = std::time::Instant::now();
            rapporti.imposta_diagnostica(Arc::new(move || diagnostica::raccogli(&state, &config, &cat, &controls, avvio)));
        }
        rapporti.imposta_contesto(Arc::new(move || {
            let radio = cat.config();
            let audio = state.audio.as_ref().map(|a| a.devices());
            let mut noti: Vec<String> = Vec::new();
            let mut nominativo = String::new();
            if let Some(s) = state.current_status() {
                nominativo = s.de_call.clone();
                noti.push(s.de_call);
                noti.push(s.de_grid);
            }
            rapporti::Contesto {
                versione: aurora_core::version::APP_VERSION.to_string(),
                sistema: String::new(),
                antivirus: String::new(),
                motore: match config.engine { EngineKind::Native => "native", EngineKind::Sim => "sim" }.to_string(),
                radio: if radio.rig_name.is_empty() && radio.model != 0 { format!("hamlib {}", radio.model) } else { radio.rig_name.clone() },
                ptt: if matches!(config.engine, EngineKind::Native) { ptt_method_for(&config, &cat) } else { "jtdx".to_string() },
                cat: format!("{:?}", radio.backend).to_ascii_lowercase(),
                audio_in: audio.as_ref().and_then(|a| a.input_in_use.clone()).or_else(|| config.audio_device.clone()).unwrap_or_default(),
                audio_out: audio.as_ref().and_then(|a| a.output_in_use.clone()).or_else(|| config.audio_out_device.clone()).unwrap_or_default(),
                noti,
                nominativo,
            }
        }));
    }
    Ok(RunningServer { addr, state, task })
}

/// La porta del server non si apre: se e' gia' in uso si dice da quale programma (su Windows), che di solito e' un'altra Aurora aperta.
fn port_error(bind: std::net::SocketAddr, e: &std::io::Error) -> String {
    if e.kind() != std::io::ErrorKind::AddrInUse {
        return format!("{bind}: {e}");
    }
    let who = port_owner(bind.port()).map_or_else(|| "un altro programma (forse Aurora e' gia' aperta)".to_string(), |p| format!("il programma «{p}»"));
    format!("la porta {} e' gia' usata da {who}: chiudilo o scegli un'altra porta in Impostazioni › Accesso e assistenza › Smartphone", bind.port())
}

/// Chi tiene la porta TCP in ascolto, con le API di Windows (tabella TCP di IP Helper e nome del processo), senza avviare programmi:
/// prima passava da PowerShell nascosto, che gli antivirus segnalano. Il nome e' quello del file senza `.exe` («aurora»), come `ProcessName`.
#[cfg(windows)]
fn port_owner(port: u16) -> Option<String> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::NetworkManagement::IpHelper::{GetExtendedTcpTable, MIB_TCP6ROW_OWNER_PID, MIB_TCPROW_OWNER_PID, TCP_TABLE_OWNER_PID_LISTENER};
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
    use windows::core::PWSTR;

    /// La tabella intera (dwNumEntries seguito dalle righe), letta due volte se la prima misura non basta.
    fn table(family: u32) -> Option<Vec<u8>> {
        let mut size = 0u32;
        for _ in 0..3 {
            let mut buffer = vec![0u8; size as usize + 1024];
            size = buffer.len() as u32;
            // SAFETY: buffer lungo `size` byte; la funzione scrive al piu' `size` byte o dice quanti ne servono
            let rc = unsafe { GetExtendedTcpTable(Some(buffer.as_mut_ptr().cast()), &mut size, false, family, TCP_TABLE_OWNER_PID_LISTENER, 0) };
            if rc == 0 {
                return Some(buffer);
            }
            if rc != 122 {
                // non ERROR_INSUFFICIENT_BUFFER
                return None;
            }
        }
        None
    }
    fn rows<T: Copy>(buffer: &[u8]) -> Vec<T> {
        let count = buffer.get(..4).and_then(|b| b.try_into().ok()).map(u32::from_ne_bytes).unwrap_or(0) as usize;
        // le righe iniziano dopo dwNumEntries, allineate come la struttura (4 byte per entrambe)
        let start = 4usize;
        (0..count)
            .filter_map(|i| {
                let at = start + i * size_of::<T>();
                let bytes = buffer.get(at..at + size_of::<T>())?;
                // SAFETY: `bytes` e' lungo quanto T, T e' una struttura C di soli interi (ogni sequenza di byte e' valida)
                Some(unsafe { std::ptr::read_unaligned(bytes.as_ptr().cast::<T>()) })
            })
            .collect()
    }
    let local = |p: u32| u16::from_be(p as u16);
    let pid = table(2)
        .and_then(|t| rows::<MIB_TCPROW_OWNER_PID>(&t).into_iter().find(|r| local(r.dwLocalPort) == port).map(|r| r.dwOwningPid))
        .or_else(|| table(23).and_then(|t| rows::<MIB_TCP6ROW_OWNER_PID>(&t).into_iter().find(|r| local(r.dwLocalPort) == port).map(|r| r.dwOwningPid)))?;
    // SAFETY: handle chiuso subito dopo; buffer e dimensione coerenti
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut path = [0u16; 1024];
        let mut len = path.len() as u32;
        let ok = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut len);
        let _ = CloseHandle(process);
        ok.ok()?;
        process_name(&String::from_utf16_lossy(&path[..len as usize]))
    }
}

/// Il nome del processo dal percorso dell'eseguibile: `C:\Programmi\Aurora\aurora.exe` -> `aurora`.
#[cfg_attr(not(windows), allow(dead_code))]
fn process_name(path: &str) -> Option<String> {
    let file = path.rsplit(['\\', '/']).next()?;
    let name = file.strip_suffix(".exe").or_else(|| file.strip_suffix(".EXE")).unwrap_or(file);
    (!name.is_empty()).then(|| name.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_logged_country_comes_from_cty_dat_when_missing() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../desktop/src-tauri/cty/cty.dat");
        let db = DxccDb::from_file(&path).unwrap();
        assert_eq!(country_of(&db, "9M2EZR").as_deref(), Some("West Malaysia"));
        assert_eq!(country_of(&db, "IU3ABC").as_deref(), Some("Italy"));
    }

    #[test]
    fn the_tone_shift_follows_the_ptt_of_the_rebuilt_chain() {
        // PTT dal CAT con lo split della radio: tono spostato dell'XIT (1200 -> 1700, la radio trasmette 500 Hz sotto)
        let controls = engine_native::NativeControls::default();
        install_split_probe(&controls, "cat", Arc::new(|| true));
        assert_eq!(controls.tx_audio_hz(1200), 1700);
        // catena ricostruita con il PTT su RTS (o DTR, VOX) senza riavviare: la radio non si sposta piu' al PTT, il tono non deve restare spostato
        install_split_probe(&controls, "rts", Arc::new(|| true));
        assert!(!controls.radio_split_active());
        assert_eq!(controls.tx_audio_hz(1200), 1200);
        install_split_probe(&controls, "omnirig", Arc::new(|| true));
        assert_eq!(controls.tx_audio_hz(1200), 1700);
        install_split_probe(&controls, "vox", Arc::new(|| true));
        assert_eq!(controls.tx_audio_hz(1200), 1200);
    }

    #[test]
    fn the_tone_is_shifted_only_when_the_radio_follows() {
        assert!(tone_shift_allowed("cat", "cat", true, false));
        assert!(tone_shift_allowed("omnirig", "omnirig", true, false));
        // PTT della radio passato da CAT a RTS in Impostazioni senza ricostruire la catena
        assert!(!tone_shift_allowed("cat", "rts", true, false));
        // split «Nessuno» (Fake It spento) o CAT che non lo sa fare
        assert!(!tone_shift_allowed("cat", "cat", false, false));
        // Split DX di uno spot: il VFO di trasmissione e' quello dello spot, il tono resta la frequenza Tx
        assert!(!tone_shift_allowed("cat", "cat", true, true));
        assert!(!tone_shift_allowed("rts", "rts", true, false));
    }

    #[test]
    fn the_manual_dial_counts_only_without_a_cat() {
        use rig_control::cat_config::Backend;
        // la frequenza scelta in una sessione senza radio non finisce in testata quando la radio e' configurata
        assert_eq!(initial_dial(Backend::Hamlib, Some(21_072_600)), 0);
        assert_eq!(initial_dial(Backend::Omnirig, Some(21_072_600)), 0);
        assert_eq!(initial_dial(Backend::None, Some(21_072_600)), 21_072_600);
        assert_eq!(initial_dial(Backend::None, None), 0);
        assert!(keeps_manual_dial(Backend::None));
        assert!(!keeps_manual_dial(Backend::Hamlib));
        assert!(!keeps_manual_dial(Backend::Tci));
    }

    /// Una radio che alla prima lettura va in panic e poi risponde.
    struct FlakyRig {
        reads: std::sync::atomic::AtomicU32,
    }

    impl rig_control::Rig for FlakyRig {
        fn set_frequency(&self, _hz: u64) -> Result<(), rig_control::RigError> {
            Ok(())
        }
        fn frequency(&self) -> Result<u64, rig_control::RigError> {
            match self.reads.fetch_add(1, std::sync::atomic::Ordering::SeqCst) {
                0 => panic!("lettura rotta"),
                1 => Err(rig_control::RigError("radio non collegata".into())),
                _ => Ok(50_260_000),
            }
        }
        fn set_rx_frequency(&self, _hz: u32) -> Result<(), rig_control::RigError> {
            Ok(())
        }
        fn output_attenuation(&self) -> Result<u32, rig_control::RigError> {
            Ok(0)
        }
        fn set_output_attenuation(&self, _tenths: u32) -> Result<(), rig_control::RigError> {
            Ok(())
        }
        fn set_mode(&self, _mode: &str) -> Result<(), rig_control::RigError> {
            Ok(())
        }
    }

    #[test]
    fn the_dial_follows_the_radio_after_a_broken_read() {
        let rig = FlakyRig { reads: std::sync::atomic::AtomicU32::new(0) };
        let dial = std::sync::atomic::AtomicU64::new(21_072_600);
        let wait = follow_dial_once(&rig, &dial);
        assert!(wait >= Duration::from_millis(100) && wait <= Duration::from_secs(3));
        // l'errore non cambia niente, la lettura buona arriva subito in testata
        follow_dial_once(&rig, &dial);
        assert_eq!(dial.load(std::sync::atomic::Ordering::Relaxed), 21_072_600);
        follow_dial_once(&rig, &dial);
        assert_eq!(dial.load(std::sync::atomic::Ordering::Relaxed), 50_260_000);
    }

    #[test]
    fn the_process_name_is_the_file_without_exe() {
        assert_eq!(process_name(r"C:\Program Files\Aurora\aurora.exe").as_deref(), Some("aurora"));
        assert_eq!(process_name("JTDX.EXE").as_deref(), Some("JTDX"));
        assert_eq!(process_name(r"C:\dir\"), None);
    }

    #[cfg(windows)]
    #[test]
    fn the_owner_of_a_listening_port_is_found() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("porta");
        let port = listener.local_addr().expect("indirizzo").port();
        let me = std::env::current_exe().ok().and_then(|p| process_name(&p.to_string_lossy()));
        assert_eq!(port_owner(port), me);
    }

    #[test]
    fn a_corrected_qso_is_rewritten_in_the_adif_file_and_nothing_is_left_behind() {
        let dir = std::env::temp_dir().join(format!("aurora-logmod-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("cartella");
        let file = dir.join(OWN_LOG_FILE);
        let text = "WSJT-X ADIF Export<eoh>
<call:5>K1ABX <gridsquare:4>FN42 <mode:3>FT8 <qso_date:8>20261107 <time_on:6>120015 <band:3>20m <eor>
<call:6>DL1ABC <gridsquare:4>JO31 <mode:3>FT8 <qso_date:8>20261107 <time_on:6>120115 <band:3>20m <eor>
";
        std::fs::write(&file, text).expect("file");
        let old = logbook::LogEntry { id: 1, date: "20261107".into(), time: "120015".into(), call: "K1ABX".into(), band: "20m".into(), mode: "FT8".into(), freq_hz: 0, rst_sent: String::new(), rst_rcvd: String::new(), grid: "FN42".into(), name: String::new(), qth: String::new(), state: String::new(), qsl_sent: String::new(), qsl_rcvd: String::new(), comment: String::new(), source: String::new(), ..Default::default() };
        let change = logbook::LogChange { new: logbook::LogEntry { call: "K1ABC".into(), ..old.clone() }, old, date_off: "20261107".into(), time_off: "120015".into() };
        correct_in_own_file(&file, &change);
        assert_eq!(std::fs::read_to_string(&file).expect("riletto"), text.replace("K1ABX", "K1ABC"));
        // i lavorati rileggono il file: il nominativo sbagliato non c'e' piu'
        let calls: Vec<String> = aurora_core::adif::parse_qsos(&std::fs::read_to_string(&file).expect("riletto")).into_iter().map(|q| q.call).collect();
        assert_eq!(calls, vec!["K1ABC".to_string(), "DL1ABC".to_string()]);
        // un QSO che nel file non c'e' e un file che non c'e' non creano nulla
        correct_in_own_file(&file, &change);
        correct_in_own_file(&dir.join("manca.adi"), &change);
        let left: Vec<String> = std::fs::read_dir(&dir).expect("elenco").filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        assert_eq!(left, vec![OWN_LOG_FILE.to_string()], "nessun file provvisorio rimasto");
        // anche la cancellazione riscrive il file tutto insieme
        forget_in_own_file(&file, Some(std::slice::from_ref(&change.new)));
        assert!(!std::fs::read_to_string(&file).expect("riletto").contains("K1ABC"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn config_for(engine: EngineKind) -> Config {
        let mut c = Config::defaults();
        c.engine = engine;
        c.data_dir = PathBuf::from("dati");
        c.worked_adif = Some(PathBuf::from("jtdx/wsjtx_log.adi"));
        c.export_udp = vec!["127.0.0.1:2237".parse().expect("indirizzo")];
        c
    }

    #[test]
    fn with_the_native_engine_the_qso_goes_once_to_the_udp_target_and_to_the_own_adif_file() {
        let (targets, worked) = export_targets(&config_for(EngineKind::Native));
        assert_eq!(targets, vec![Target::UdpAdif("127.0.0.1:2237".parse().expect("indirizzo")), Target::File(PathBuf::from("dati").join("aurora_log.adi"))]);
        assert_eq!(worked, vec![PathBuf::from("jtdx/wsjtx_log.adi"), PathBuf::from("dati").join("aurora_log.adi")], "i lavorati leggono anche il file di Aurora");
    }

    #[test]
    fn the_secondary_server_and_the_integrations_join_the_fixed_targets_without_duplicates() {
        use remote_api::engine_settings::{Reports, UdpDestination};
        let (targets, _) = export_targets(&config_for(EngineKind::Native));
        let log: SocketAddr = "127.0.0.1:2237".parse().expect("indirizzo");
        let own_file = Target::File(PathBuf::from("dati").join("aurora_log.adi"));
        let off = Reports::default();
        assert_eq!(live_targets(&targets, &off), vec![own_file.clone()], "l'ambiente e' solo il valore iniziale del riquadro: senza destinatari resta il file");
        let adif = UdpDestination { adif: true, ..UdpDestination::from_addr("Log4OM", log) };
        let with_list = Reports { destinations: vec![adif.clone()], ..Reports::default() };
        assert_eq!(live_targets(&targets, &with_list), vec![Target::UdpAdif(log), own_file.clone()]);
        let same = Reports { secondary: Some(log), destinations: vec![adif], ..Reports::default() };
        assert_eq!(live_targets(&targets, &same).len(), 2, "secondo server uguale a un destinatario: un solo invio");
        let n1mm = UdpDestination { n1mm: true, ..UdpDestination::from_addr("HRD", "127.0.0.1:12060".parse().expect("indirizzo")) };
        let got = live_targets(&targets, &Reports { secondary: Some("192.168.1.9:2240".parse().expect("indirizzo")), destinations: vec![n1mm], ..Reports::default() });
        assert_eq!(got.len(), 3);
        assert!(got.contains(&Target::N1mmXml("127.0.0.1:12060".parse().expect("indirizzo"))));
        assert!(got.contains(&own_file), "il file di Aurora c'e' sempre");
    }

    #[test]
    fn the_adif_auto_save_adds_one_copy_only_when_on_and_with_a_folder() {
        use remote_api::engine_settings::Reports;
        let (targets, _) = export_targets(&config_for(EngineKind::Native));
        let own_file = Target::File(PathBuf::from("dati").join("aurora_log.adi"));
        let folder = std::env::temp_dir().join("aurora-copia");
        let folder_text = folder.to_string_lossy().to_string();
        assert_eq!(live_targets(&targets, &Reports::default()), vec![own_file.clone()], "spento di fabbrica");
        let no_folder = Reports { adif_auto_save: true, ..Reports::default() };
        assert_eq!(live_targets(&targets, &no_folder), vec![own_file.clone()], "acceso senza cartella: nessuna copia");
        let off = Reports { adif_folder: folder_text.clone(), ..Reports::default() };
        assert_eq!(live_targets(&targets, &off), vec![own_file.clone()], "cartella ma casella spenta: nessuna copia");
        let on = Reports { adif_auto_save: true, adif_folder: folder_text, ..Reports::default() };
        assert_eq!(live_targets(&targets, &on), vec![own_file.clone(), Target::File(folder.join("aurora_log.adi"))], "una copia in piu'");
        let same = Reports { adif_auto_save: true, adif_folder: "dati".into(), ..Reports::default() };
        assert_eq!(live_targets(&targets, &same), vec![own_file], "stessa cartella dei dati: nessun doppione");
    }

    #[test]
    fn the_external_adif_log_is_one_more_file_and_never_a_duplicate() {
        use remote_api::engine_settings::Reports;
        let (targets, _) = export_targets(&config_for(EngineKind::Native));
        let own_file = Target::File(PathBuf::from("dati").join("aurora_log.adi"));
        let other = std::env::temp_dir().join("altro-programma.adi");
        let on = Reports { ext_adif_file: Some(other.to_string_lossy().to_string()), ..Reports::default() };
        assert_eq!(live_targets(&targets, &on), vec![own_file.clone(), Target::File(other)]);
        // lo stesso file di Aurora scritto in un altro modo: niente secondo invio
        let same = Reports { ext_adif_file: Some(if cfg!(windows) { "DATI/Aurora_Log.ADI".into() } else { "dati/aurora_log.adi".into() }), ..Reports::default() };
        assert_eq!(live_targets(&targets, &same), vec![own_file.clone()]);
        assert_eq!(live_targets(&targets, &Reports::default()), vec![own_file], "spento di fabbrica");
    }

    #[test]
    fn the_udp_emitter_follows_the_primary_server_and_the_integrations() {
        use remote_api::engine_settings::{EngineSettingsStore, Feature, UDP_DESTINATIONS};
        let dir = std::env::temp_dir().join(format!("aurora-udpset-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let store = EngineSettingsStore::open(&dir.join("settings-motore.json"), remote_api::engine_settings::defaults);
        store.set_feature(Feature::UdpEmitter, true);
        let mut c = config_for(EngineKind::Native);
        c.udp_forward = vec!["127.0.0.1:2333".parse().expect("indirizzo"), "127.0.0.1:2400".parse().expect("indirizzo")];
        let first = udp_settings(&c, Some(&store), "K1ABC", "FN42");
        assert_eq!(first.targets, vec!["127.0.0.1:2237".parse().expect("indirizzo")], "il primo server delle impostazioni; il resto dell'ambiente sta nel riquadro");
        assert!(first.destinations.is_empty());
        assert!(first.send_adif && !first.accept_requests, "ADIF al primo server acceso, comandi UDP spenti di fabbrica");
        let list = r#"[{"name":"Gruppo","host":"239.255.0.1","port":2237,"wsjtx":true,"multicast":true,"ttl":3},{"name":"Log","host":"127.0.0.1","port":2333,"adif":true}]"#;
        let changes: std::collections::BTreeMap<String, String> =
            [("UDPServerPort", "2333"), ("EnableUDP1adifSending", "false"), ("AcceptUDPRequests", "true"), (UDP_DESTINATIONS, list)].iter().map(|(k, v)| ((*k).to_string(), (*v).to_string())).collect();
        store.update(&changes).expect("valido");
        let next = udp_settings(&c, Some(&store), "K1ABC", "FN42");
        assert_ne!(first, next, "una modifica fa riavviare l'emettitore");
        assert_eq!(next.targets[0], "127.0.0.1:2333".parse().expect("indirizzo"));
        assert!(!next.send_adif && next.accept_requests);
        assert_eq!(next.destinations.len(), 1, "solo chi vuole il flusso binario o il Logged ADIF");
        assert_eq!(next.destinations[0].multicast, Some(udp_emitter::Multicast { ttl: 3, interface: None }));
        assert_eq!(udp_settings(&c, Some(&store), "K1ABC", "FN42"), next, "senza modifiche non cambia: niente riavvii inutili");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn an_explicit_log_file_is_not_duplicated_and_the_jtdx_engine_is_gone() {
        let mut c = config_for(EngineKind::Native);
        c.export_file = Some(PathBuf::from("dati").join("aurora_log.adi"));
        assert_eq!(export_targets(&c).0.len(), 2, "lo stesso file non va due volte");
        assert!(Config::from_lookup(|k| (k == "AURORA_ENGINE").then(|| "jtdx".to_string())).is_err(), "Aurora ha solo il suo motore");
    }

    #[test]
    fn the_udp_flow_options_come_from_the_environment_with_jtdx_defaults() {
        let none = Config::from_lookup(|_| None).expect("configurazione di fabbrica");
        // acceso di base (serve solo con il motore proprio e un destinatario), comandi e ADIF come in JTDX: spenti
        assert_eq!((none.udp_emit, none.udp_accept_requests, none.udp_accept_reply, none.udp_adif), (true, false, 1, false));
        let env = |key: &str| match key {
            "AURORA_UDP_EMIT" => Some("0".to_string()),
            "AURORA_UDP_ACCEPT" => Some("1".to_string()),
            "AURORA_UDP_ACCEPT_REPLY" => Some("3".to_string()),
            "AURORA_UDP_ADIF" => Some("1".to_string()),
            _ => None,
        };
        let set = Config::from_lookup(env).expect("configurazione");
        assert_eq!((set.udp_emit, set.udp_accept_requests, set.udp_accept_reply, set.udp_adif), (false, true, 3, true));
        assert!(Config::from_lookup(|k| (k == "AURORA_UDP_ACCEPT_REPLY").then(|| "4".to_string())).is_err());
        assert!(Config::from_lookup(|k| (k == "AURORA_UDP_ADIF").then(|| "si".to_string())).is_err());
    }
}

#[cfg(not(windows))]
fn port_owner(_port: u16) -> Option<String> {
    None
}

#[cfg(test)]
mod ptt_radio_guard_tests {
    use super::{adopt_radio, radio_guard};

    #[test]
    fn a_changed_radio_profile_refuses_the_commands_of_the_old_chain() {
        assert!(radio_guard("cat:Hamlib:1:COM3", "cat:Hamlib:1:COM3").is_ok());
        let e = radio_guard("cat:Hamlib:1:COM3", "cat:Hamlib:2:COM4").expect_err("radio cambiata");
        assert!(e.to_string().contains("radio cambiata"), "{e}");
    }

    #[test]
    fn with_the_ptt_off_the_chain_follows_a_radio_changed_after_the_start() {
        let stored = std::sync::Mutex::new("cat:Hamlib:3034:COM3".to_string());
        assert!(adopt_radio(&stored, false, "cat:Hamlib:3032:COM3").is_ok(), "nessun tasto giu': si passa alla radio nuova");
        assert_eq!(stored.lock().expect("radio").as_str(), "cat:Hamlib:3032:COM3");
        let e = adopt_radio(&stored, true, "cat:Hamlib:3034:COM3").expect_err("PTT acceso sulla vecchia");
        assert!(e.to_string().contains("radio cambiata"), "{e}");
        assert_eq!(stored.lock().expect("radio").as_str(), "cat:Hamlib:3032:COM3", "il rifiuto non cambia la radio ricordata");
        assert!(adopt_radio(&stored, true, "cat:Hamlib:3032:COM3").is_ok());
    }
}
