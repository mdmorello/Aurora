//! L'ingresso «RTL-SDR»: la chiavetta RTL-SDR collegata al PC fa da ricevitore, senza programmi esterni.
//!
//! - L'audio demodulato (48 kHz, mono) passa dalla stessa strada dell'ingresso TCI (`audio_spectrum::run_tci_feed`): cascata, livello
//!   d'ingresso e copia al decodificatore, senza un percorso nuovo.
//! - La «radio» qui e' la chiavetta: la sintonia segue la frequenza e il modo scelti in Aurora (lo stato della stazione, lo stesso che
//!   mostrano le bande), tradotti in comandi del ricevitore: frequenza con lo spostamento dal centro, USB/LSB/AM/FM, banda del filtro e AGC
//!   del gruppo di modi. Non si scrive nulla altrove: nessun comando parte verso una radio vera.
//! - Lo stato («collegata», «nessuna chiavetta», «riprovo»), il livello e l'elenco delle chiavette sono sempre pronti in memoria: chi li
//!   legge non aspetta mai l'USB. L'elenco si rifa' in un thread ogni pochi secondi; apertura e letture stanno nel thread `sdr-rx` del crate
//!   `sdr-rtl`.
//! - Le impostazioni della chiavetta (guadagno, ppm, bias-T, spostamento, quale chiavetta, AGC e bande per gruppo di modi) stanno in
//!   `sdr.json` nella cartella dei dati, con chiavi proprie: un file vecchio o incompleto prende i valori di base per le chiavi che mancano.
//!   Cambiate dalla pagina Impostazioni › RTL-SDR valgono subito: guadagno, ppm, bias-T, AGC e bande a caldo, spostamento e chiavetta
//!   riaprendo la ricezione.

use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard, Weak},
    time::{Duration, Instant},
};

use aurora_core::{Event, SpectrumRow};
pub use remote_api::sdr_api::SdrSettings;
use remote_api::sdr_api::{SdrAgc, SdrApplied, SdrBranch, SdrCheck, SdrControl, SdrDongle, SdrModeGroup, SdrState, SdrStatus, SdrTestReport};
use sdr_rtl::{AgcMode, AudioSink, Complex32, DeviceEntry, DeviceSelector, Gain, Mode, Passband, RxCommand, RxConfig, RxHandle, RxStats, RxStatus, SdrError, SourceFactory, SourceInfo, StatusSink};
use tokio::sync::broadcast;

use crate::audio_control::InputStream;

/// L'inizio del nome dell'ingresso nella scheda Audio: «RTL-SDR (nome della chiavetta)».
pub const SDR_INPUT_PREFIX: &str = "RTL-SDR";
/// Il file delle impostazioni della chiavetta, nella cartella dei dati.
pub const SETTINGS_FILE: &str = "sdr.json";
/// Ogni quanto si rifa' l'elenco delle chiavette collegate.
const DEVICE_SCAN_EVERY: Duration = Duration::from_secs(3);
/// Quanto dura la lettura della prova.
const TEST_READ: Duration = Duration::from_secs(1);
/// AGC veloce: segue in fretta i segnali che vanno e vengono.
const AGC_FAST: AgcMode = AgcMode::On { attack_ms: 5.0, decay_ms: 400.0 };
/// Sotto questo livello (dBFS) l'IQ e' debole: conviene alzare il guadagno.
pub const LEVEL_LOW_DBFS: f32 = -40.0;
/// Sopra questo livello (dBFS), o con piu' di [`CLIP_LIMIT`] campioni al limite, il guadagno e' troppo alto.
pub const LEVEL_HIGH_DBFS: f32 = -8.0;
/// Parte di campioni al limite oltre la quale il guadagno e' troppo alto (1 su mille).
pub const CLIP_LIMIT: f32 = 0.001;

/// La scelta e' l'ingresso RTL-SDR (qualunque chiavetta: il nome tra parentesi puo' cambiare da un avvio all'altro).
pub fn is_sdr_input(hint: Option<&str>) -> bool {
    hint.is_some_and(|h| h.trim().get(..SDR_INPUT_PREFIX.len()).is_some_and(|p| p.eq_ignore_ascii_case(SDR_INPUT_PREFIX)))
}

/// Il nome dell'ingresso per una chiavetta.
pub fn input_name(device_name: &str) -> String {
    format!("{SDR_INPUT_PREFIX} ({device_name})")
}

/// Legge `sdr.json`; se manca o non si legge valgono i valori di base (un file rovinato o con valori fuori dai limiti si dice nel registro,
/// non ferma l'avvio).
pub fn load_settings(path: &Path) -> SdrSettings {
    match std::fs::read(path) {
        Ok(bytes) => match serde_json::from_slice::<SdrSettings>(&bytes) {
            Ok(s) => {
                let s = s.normalized();
                match s.validate() {
                    Ok(()) => s,
                    Err(field) => {
                        tracing::warn!("impostazioni della chiavetta SDR: valore fuori dai limiti ({field}), valgono quelle di base");
                        SdrSettings::default()
                    }
                }
            }
            Err(e) => {
                tracing::warn!("impostazioni della chiavetta SDR non leggibili ({e}): valgono quelle di base");
                SdrSettings::default()
            }
        },
        Err(_) => SdrSettings::default(),
    }
}

/// Scrive `sdr.json` (prima un file temporaneo, poi lo scambio: mai un file a meta').
pub fn save_settings(settings: &SdrSettings, path: &Path) -> std::io::Result<()> {
    let text = serde_json::to_vec_pretty(settings).map_err(std::io::Error::other)?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, path)
}

fn gain_of(s: &SdrSettings) -> Gain {
    match s.gain_db {
        Some(db) if db.is_finite() => Gain::Manual(db),
        _ => Gain::Auto,
    }
}

fn selector_of(s: &SdrSettings) -> DeviceSelector {
    match s.serial.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(s) => DeviceSelector::Serial(s.to_string()),
        None => DeviceSelector::First,
    }
}

/// Come ricevere un modo di Aurora: demodulatore, banda del filtro e AGC.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plan {
    pub mode: Mode,
    pub passband: Passband,
    pub agc: AgcMode,
}

/// I modi della famiglia WSJT: il decodificatore guarda tutta la finestra fino a 4 kHz e un AGC che cambia livello dentro il periodo non
/// gli piace, quindi di base guadagno fisso.
fn is_wsjt_family(mode: &str) -> bool {
    ["FT8", "FT4", "FT2", "JT", "Q65", "MSK", "FST4", "WSPR", "ECHO", "FREQCAL"].iter().any(|p| mode.starts_with(p))
}

/// Un gruppo di modi come lo usa il ricevitore.
fn group_plan(mode: Mode, g: &SdrModeGroup, fixed_gain_db: f32) -> Plan {
    let agc = match g.agc {
        SdrAgc::Off => AgcMode::Off { gain_db: fixed_gain_db },
        SdrAgc::Slow => AgcMode::SLOW,
        SdrAgc::Fast => AGC_FAST,
    };
    Plan { mode, passband: Passband { low_hz: g.low_hz as f32, high_hz: g.high_hz as f32 }, agc }
}

/// Il modo di Aurora (quello dello stato della stazione) tradotto per il ricevitore, con AGC e banda del suo gruppo (`sdr.json`):
/// - modi digitali (FT8, FT4, JT65/JT9/JT4, Q65, MSK144, FST4/FST4W, WSPR): USB, di base 50-4000 Hz con AGC spento (guadagno fisso);
/// - fonia (USB, LSB, SSB, AM, FM): di base 200-2900 Hz con AGC lento; «SSB» e' LSB sotto i 10 MHz e USB sopra, come d'uso;
/// - gli altri modi (CW, PSK, RTTY, SSTV, fax...): USB, di base 50-4000 Hz con AGC lento.
pub fn plan_for(aurora_mode: &str, dial_hz: u64, settings: &SdrSettings) -> Plan {
    let m = aurora_mode.trim().to_ascii_uppercase();
    let g = &settings.groups;
    let fixed = settings.digital_gain_db;
    let voice = |mode| group_plan(mode, &g.voice, fixed);
    match m.as_str() {
        "AM" => voice(Mode::Am),
        "FM" | "NFM" => voice(Mode::Fm),
        "LSB" => voice(Mode::Lsb),
        "USB" => voice(Mode::Usb),
        "SSB" => voice(if dial_hz < 10_000_000 { Mode::Lsb } else { Mode::Usb }),
        _ if is_wsjt_family(&m) => group_plan(Mode::Usb, &g.digital, fixed),
        _ => group_plan(Mode::Usb, &g.other, fixed),
    }
}

/// Ricorda cosa e' gia' stato chiesto al ricevitore e manda solo i cambi: lo stato della stazione arriva spesso e un cambio di frequenza
/// rifa' da capo i filtri, quindi ripeterlo a ogni stato toglierebbe l'audio al decodificatore.
#[derive(Debug, Default, Clone)]
pub struct Tuner {
    dial: Option<u64>,
    plan: Option<Plan>,
}

impl Tuner {
    /// I comandi per portare il ricevitore su `dial_hz` in `mode` (vuoto se e' gia' li'). `dial_hz` 0 o modo vuoto: quella parte non cambia.
    pub fn update(&mut self, dial_hz: u64, mode: &str, settings: &SdrSettings) -> Vec<RxCommand> {
        let mut out = Vec::new();
        if dial_hz > 0 && self.dial != Some(dial_hz) {
            self.dial = Some(dial_hz);
            out.push(RxCommand::Dial(dial_hz));
        }
        if !mode.trim().is_empty() {
            let plan = plan_for(mode, self.dial.unwrap_or(dial_hz), settings);
            let old = self.plan;
            if old.map(|o| o.mode) != Some(plan.mode) {
                out.push(RxCommand::Mode(plan.mode));
            }
            if old.map(|o| o.passband) != Some(plan.passband) {
                out.push(RxCommand::Passband(plan.passband));
            }
            if old.map(|o| o.agc) != Some(plan.agc) {
                out.push(RxCommand::Agc(plan.agc));
            }
            self.plan = Some(plan);
        }
        out
    }
}

fn mode_name(m: Mode) -> &'static str {
    match m {
        Mode::Usb => "usb",
        Mode::Lsb => "lsb",
        Mode::Am => "am",
        Mode::Fm => "fm",
        Mode::Wfm => "wfm",
    }
}

fn branch_of(info: &SourceInfo) -> SdrBranch {
    if info.direct_sampling {
        SdrBranch::DirectSampling
    } else if info.hf_upconverter {
        SdrBranch::HfConverter
    } else {
        SdrBranch::Tuner
    }
}

/// Lo stato del thread di ricezione portato nello stato mostrato.
fn apply_rx_status(st: &mut SdrStatus, s: &RxStatus) {
    match s {
        RxStatus::Opening => {
            st.state = SdrState::Opening;
            st.message = None;
        }
        RxStatus::Running(info) => {
            st.state = SdrState::Connected;
            st.device = Some(info.name.clone());
            st.branch = Some(branch_of(info));
            st.message = None;
        }
        RxStatus::Retrying(e) => {
            st.state = if *e == SdrError::NotFound { SdrState::NoDevice } else { SdrState::Retrying };
            st.branch = None;
            st.message = Some(e.to_string());
        }
        RxStatus::Failed(m) => {
            st.state = SdrState::Failed;
            st.branch = None;
            st.message = Some(m.clone());
        }
        RxStatus::Stopped => {
            st.state = SdrState::Off;
            st.branch = None;
            st.message = None;
        }
        // un avviso non cambia lo stato: lo tiene l'elenco degli ultimi errori
        RxStatus::Warning(_) => {}
    }
}

/// Il giudizio sul livello: `low` (alza il guadagno), `good`, `high` (abbassalo: campioni al limite).
pub fn level_hint(dbfs: f32, clipped: f32) -> &'static str {
    if clipped > CLIP_LIMIT || dbfs > LEVEL_HIGH_DBFS {
        "high"
    } else if dbfs < LEVEL_LOW_DBFS {
        "low"
    } else {
        "good"
    }
}

fn empty_report() -> SdrTestReport {
    SdrTestReport {
        found: SdrCheck::Skipped,
        opened: SdrCheck::Skipped,
        samples: SdrCheck::Skipped,
        level: SdrCheck::Skipped,
        level_hint: None,
        level_dbfs: None,
        clipped: None,
        device: None,
        branch: None,
        rate: None,
        live: false,
        message: None,
    }
}

/// Cosa ha misurato la prova aprendo la chiavetta per un attimo.
struct Probe {
    info: SourceInfo,
    samples: u64,
    elapsed: Duration,
    /// Livello (dBFS) e parte dei campioni al limite.
    level: Option<(f32, f32)>,
    /// Un errore durante la lettura (la chiavetta si era aperta).
    error: Option<SdrError>,
}

/// Costruisce chi apre la chiavetta (la vera, o una finta nelle prove).
pub type FactoryMaker = Box<dyn Fn(&SdrSettings) -> Box<dyn SourceFactory> + Send + Sync>;
/// Elenca le chiavette collegate.
pub type DeviceLister = Box<dyn Fn() -> Result<Vec<DeviceEntry>, SdrError> + Send + Sync>;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

/// Il ricevitore in corsa, il suo numero (un ingresso vecchio chiuso dopo l'apertura di uno nuovo non deve fermare il nuovo) e le uscite
/// verso cascata e stato, che una riapertura riusa: l'ingresso aperto nella scheda Audio non cambia.
struct Active {
    id: u64,
    handle: RxHandle,
    audio: AudioSink,
    status: StatusSink,
}

/// Il gestore del ricevitore SDR: impostazioni, elenco delle chiavette, sintonia e stato.
pub struct SdrManager {
    settings: Mutex<SdrSettings>,
    /// Dove si salvano le impostazioni (`None` nelle prove: restano in memoria).
    file: Mutex<Option<PathBuf>>,
    factory: FactoryMaker,
    lister: DeviceLister,
    status: Mutex<SdrStatus>,
    devices: Mutex<Vec<DeviceEntry>>,
    tuner: Mutex<Tuner>,
    /// Ultima frequenza e ultimo modo della stazione: valgono anche per un ricevitore aperto dopo.
    station: Mutex<(u64, String)>,
    /// Il ricevitore acceso. Il lucchetto si tiene anche durante una riapertura (fino a 3 s): chi chiude l'ingresso aspetta.
    active: Mutex<Option<Active>>,
    /// Le misure del ricevitore acceso, a parte: chi legge lo stato non aspetta mai una riapertura.
    stats: Mutex<Option<Arc<RxStats>>>,
    next_id: Mutex<u64>,
}

impl SdrManager {
    pub fn new(settings: SdrSettings, factory: FactoryMaker, lister: DeviceLister) -> Arc<SdrManager> {
        Arc::new(SdrManager {
            settings: Mutex::new(settings),
            file: Mutex::new(None),
            factory,
            lister,
            status: Mutex::new(SdrStatus::default()),
            devices: Mutex::new(Vec::new()),
            tuner: Mutex::new(Tuner::default()),
            station: Mutex::new((0, String::new())),
            active: Mutex::new(None),
            stats: Mutex::new(None),
            next_id: Mutex::new(0),
        })
    }

    /// Il gestore con la chiavetta vera e le impostazioni di `data_dir/sdr.json` (scritto con i valori di base se manca).
    pub fn system(data_dir: &Path) -> Arc<SdrManager> {
        let path: PathBuf = data_dir.join(SETTINGS_FILE);
        let settings = load_settings(&path);
        if !path.exists()
            && let Err(e) = save_settings(&settings, &path)
        {
            tracing::warn!("impostazioni della chiavetta SDR non scritte: {e}");
        }
        let manager = SdrManager::new(
            settings,
            Box::new(|s: &SdrSettings| Box::new(sdr_rtl::rtl::RtlFactory { selector: selector_of(s) }) as Box<dyn SourceFactory>),
            Box::new(sdr_rtl::rtl::list_devices),
        );
        manager.save_to(path);
        manager
    }

    /// Da qui in poi le impostazioni cambiate si salvano in `path`.
    pub fn save_to(&self, path: PathBuf) {
        *lock(&self.file) = Some(path);
    }

    pub fn current_settings(&self) -> SdrSettings {
        lock(&self.settings).clone()
    }

    /// Rifa' l'elenco delle chiavette una volta. Un errore o un arresto del pilota lasciano l'elenco vuoto, mai Aurora ferma.
    pub fn scan_once(&self) {
        let found = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (self.lister)())) {
            Ok(Ok(list)) => list,
            Ok(Err(SdrError::NotFound)) => Vec::new(),
            Ok(Err(e)) => {
                tracing::debug!("elenco delle chiavette SDR: {e}");
                Vec::new()
            }
            Err(_) => {
                tracing::warn!("elenco delle chiavette SDR: errore interno del pilota");
                Vec::new()
            }
        };
        *lock(&self.devices) = found;
    }

    /// Avvia il thread che rifa' l'elenco ogni pochi secondi; si ferma da solo quando il gestore non c'e' piu'.
    pub fn start_device_scan(self: &Arc<Self>) {
        let weak: Weak<SdrManager> = Arc::downgrade(self);
        let spawned = std::thread::Builder::new().name("sdr-scan".into()).spawn(move || {
            loop {
                match weak.upgrade() {
                    Some(m) => m.scan_once(),
                    None => break,
                }
                std::thread::sleep(DEVICE_SCAN_EVERY);
            }
        });
        if let Err(e) = spawned {
            tracing::warn!("elenco delle chiavette SDR non avviato: {e}");
        }
    }

    /// I nomi degli ingressi RTL-SDR da mostrare: uno per chiavetta collegata, nessuno se non ce ne sono.
    pub fn input_names(&self) -> Vec<String> {
        lock(&self.devices).iter().map(|d| input_name(&d.name)).collect()
    }

    /// Segue lo stato della stazione (frequenza e modo scelti in Aurora) e ne fa la sintonia del ricevitore. Thread proprio: non tocca il runtime.
    pub fn follow(self: &Arc<Self>, events: &broadcast::Sender<Event>) {
        let mut rx = events.subscribe();
        let weak: Weak<SdrManager> = Arc::downgrade(self);
        let spawned = std::thread::Builder::new().name("sdr-tune".into()).spawn(move || {
            loop {
                match rx.blocking_recv() {
                    Ok(Event::Status(s)) => match weak.upgrade() {
                        Some(m) => {
                            m.on_station(s.dial_hz, &s.mode);
                        }
                        None => break,
                    },
                    Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
        });
        if let Err(e) = spawned {
            tracing::warn!("sintonia della chiavetta SDR non avviata: {e}");
        }
    }

    /// Manda i comandi al ricevitore acceso (se c'e') e aggiorna frequenza e modo mostrati. Vero se il ricevitore e' acceso.
    fn send(&self, cmds: &[RxCommand]) -> bool {
        {
            let mut st = lock(&self.status);
            for c in cmds {
                match c {
                    RxCommand::Dial(hz) => st.dial_hz = *hz,
                    RxCommand::Mode(m) => st.mode = Some(mode_name(*m).to_string()),
                    _ => {}
                }
            }
        }
        match lock(&self.active).as_ref() {
            Some(a) => {
                for c in cmds {
                    a.handle.send(c.clone());
                }
                true
            }
            None => false,
        }
    }

    /// La stazione e' su `dial_hz` in `mode`: si manda al ricevitore solo cio' che cambia. Ritorna i comandi mandati.
    pub fn on_station(&self, dial_hz: u64, mode: &str) -> Vec<RxCommand> {
        {
            let mut st = lock(&self.station);
            if dial_hz > 0 {
                st.0 = dial_hz;
            }
            if !mode.trim().is_empty() {
                st.1 = mode.to_string();
            }
        }
        let settings = self.current_settings();
        let cmds = lock(&self.tuner).update(dial_hz, mode, &settings);
        if !cmds.is_empty() {
            self.send(&cmds);
        }
        cmds
    }

    /// Le impostazioni del ricevitore per l'apertura (chiavetta da `sdr.json`, sintonia dall'ultimo stato della stazione) e la sintonia che
    /// le ricorda. Non cambia nulla.
    fn config_for(&self, settings: &SdrSettings) -> (RxConfig, Tuner) {
        let (dial, mode) = lock(&self.station).clone();
        let mode = if mode.is_empty() { "FT8".to_string() } else { mode };
        let mut cfg = RxConfig { gain: gain_of(settings), ppm: settings.ppm, bias_tee: settings.bias_tee, offset_hz: settings.offset_hz, ..RxConfig::default() };
        if dial > 0 {
            cfg.dial_hz = dial;
        }
        let plan = plan_for(&mode, cfg.dial_hz, settings);
        cfg.mode = plan.mode;
        cfg.passband = plan.passband;
        cfg.agc = plan.agc;
        let mut tuner = Tuner::default();
        tuner.update(cfg.dial_hz, &mode, settings);
        (cfg, tuner)
    }

    /// Come `config_for`, ma il ricevitore nuovo parte cosi': la sintonia ricorda questi valori e manda solo i cambi successivi.
    fn rx_config(&self, settings: &SdrSettings) -> RxConfig {
        let (cfg, tuner) = self.config_for(settings);
        *lock(&self.tuner) = tuner;
        let mut st = lock(&self.status);
        st.dial_hz = cfg.dial_hz;
        st.mode = Some(mode_name(cfg.mode).to_string());
        cfg
    }

    fn set_rx_status(&self, s: &RxStatus) {
        apply_rx_status(&mut lock(&self.status), s);
    }

    /// Apre l'ingresso: l'audio va alla cascata, al livello e al decodificatore (`tap`) come quello del TCI. Ritorna subito anche senza
    /// chiavetta: il ricevitore riprova da solo e lo stato dice «nessuna chiavetta».
    pub fn open(self: &Arc<Self>, name: &str, rows: broadcast::Sender<SpectrumRow>, events: broadcast::Sender<Event>, tap: audio_spectrum::queue::AudioSender) -> Result<Box<dyn InputStream>, String> {
        // un ricevitore gia' aperto lascia la chiavetta prima che la riapra il nuovo
        self.stop_active(None);
        let (feed, sink) = audio_spectrum::run_tci_feed(rows, events, Some(tap));
        let settings = self.current_settings();
        let cfg = self.rx_config(&settings);
        let weak: Weak<SdrManager> = Arc::downgrade(self);
        let status: StatusSink = Arc::new(move |s: &RxStatus| {
            if let Some(m) = weak.upgrade() {
                m.set_rx_status(s);
            }
        });
        let factory = (self.factory)(&settings);
        let handle = sdr_rtl::start(factory, cfg, Arc::clone(&sink), Arc::clone(&status))?;
        let id = {
            let mut n = lock(&self.next_id);
            *n += 1;
            *n
        };
        *lock(&self.stats) = Some(handle.stats());
        *lock(&self.active) = Some(Active { id, handle, audio: sink, status });
        tracing::info!("ingresso RTL-SDR aperto ({name})");
        Ok(Box::new(SdrInput { manager: Arc::clone(self), id, name: name.trim().to_string(), _feed: feed }))
    }

    /// Ferma il ricevitore (`Some(id)`: solo se e' ancora quello). L'attesa avviene fuori dal lucchetto.
    fn stop_active(&self, id: Option<u64>) {
        let taken = {
            let mut a = lock(&self.active);
            if a.as_ref().is_some_and(|x| id.is_none_or(|i| i == x.id)) { a.take() } else { None }
        };
        if let Some(mut a) = taken {
            a.handle.stop();
            *lock(&self.stats) = None;
            apply_rx_status(&mut lock(&self.status), &RxStatus::Stopped);
        }
    }

    /// Riapre il ricevitore acceso con le impostazioni di adesso (altra chiavetta, altro spostamento), sulla stessa uscita: l'ingresso scelto
    /// nella scheda Audio resta aperto. Vero se c'era un ricevitore da riaprire.
    fn reopen(&self) -> bool {
        let mut slot = lock(&self.active);
        let Some(mut old) = slot.take() else {
            return false;
        };
        old.handle.stop();
        *lock(&self.stats) = None;
        let settings = self.current_settings();
        let cfg = self.rx_config(&settings);
        match sdr_rtl::start((self.factory)(&settings), cfg, Arc::clone(&old.audio), Arc::clone(&old.status)) {
            Ok(handle) => {
                *lock(&self.stats) = Some(handle.stats());
                *slot = Some(Active { id: old.id, handle, audio: old.audio, status: old.status });
                tracing::info!("ricevitore RTL-SDR riaperto con le impostazioni nuove");
            }
            Err(e) => {
                tracing::warn!("ricevitore RTL-SDR non riaperto: {e}");
                apply_rx_status(&mut lock(&self.status), &RxStatus::Failed(e));
            }
        }
        true
    }

    /// Salva e applica le impostazioni nuove. Guadagno, ppm e bias-T vanno alla chiavetta, AGC e bande al gruppo del modo in uso; spostamento e
    /// chiavetta cambiati riaprono la ricezione.
    pub fn apply_settings(&self, new: SdrSettings) -> Result<SdrApplied, String> {
        let new = new.normalized();
        new.validate().map_err(|field| format!("valore non valido: {field}"))?;
        let old = self.current_settings();
        if let Some(path) = lock(&self.file).clone() {
            save_settings(&new, &path).map_err(|e| format!("{SETTINGS_FILE} non scritto: {e}"))?;
        }
        *lock(&self.settings) = new.clone();
        if old.offset_hz != new.offset_hz || old.serial != new.serial {
            let reopened = self.reopen();
            return Ok(SdrApplied { live: false, reopened });
        }
        let mut cmds = Vec::new();
        if old.gain_db != new.gain_db {
            cmds.push(RxCommand::Gain(gain_of(&new)));
        }
        if old.ppm != new.ppm {
            cmds.push(RxCommand::Ppm(new.ppm));
        }
        if old.bias_tee != new.bias_tee {
            cmds.push(RxCommand::BiasTee(new.bias_tee));
        }
        // AGC, bande e guadagno fisso: si ricalcola il piano del modo in uso, la sintonia manda solo cio' che cambia
        let mode = lock(&self.station).1.clone();
        if !mode.is_empty() {
            cmds.extend(lock(&self.tuner).update(0, &mode, &new));
        }
        let live = !cmds.is_empty() && self.send(&cmds);
        Ok(SdrApplied { live, reopened: false })
    }

    /// Apre la chiavetta per circa un secondo e ne misura i campioni; l'errore se non si apre.
    fn probe(&self, settings: &SdrSettings) -> Result<Probe, SdrError> {
        let (cfg, _) = self.config_for(settings);
        let tuning = sdr_rtl::Tuning { center_hz: (cfg.dial_hz as i64 + i64::from(cfg.offset_hz)).max(1) as u64, sample_rate: cfg.sample_rate, gain: cfg.gain, ppm: cfg.ppm, bias_tee: cfg.bias_tee, direct: cfg.direct };
        let mut factory = (self.factory)(settings);
        let mut source = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| factory.open(&tuning))) {
            Ok(r) => r?,
            Err(_) => return Err(SdrError::Other("errore interno del pilota della chiavetta".into())),
        };
        let info = source.info();
        let measure = RxStats::default();
        let mut buf = vec![Complex32::new(0.0, 0.0); 16_384];
        let cap = u64::from(tuning.sample_rate);
        let t0 = Instant::now();
        let mut err = None;
        let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            while t0.elapsed() < TEST_READ && measure.samples() < cap {
                match source.read(&mut buf, Duration::from_millis(100)) {
                    Ok(n) => measure.record(&buf[..n]),
                    Err(e) => {
                        err = Some(e);
                        break;
                    }
                }
            }
            source
        }));
        match read {
            Ok(source) => source.close(),
            Err(_) => err = Some(SdrError::Other("errore interno del pilota della chiavetta".into())),
        }
        Ok(Probe { info, samples: measure.samples(), elapsed: t0.elapsed(), level: measure.level(), error: err })
    }

    /// La prova passo per passo: chiavetta trovata, si apre, arrivano i campioni, livello. Con il ricevitore acceso guarda le sue misure per un
    /// secondo; altrimenti apre la chiavetta per un secondo e la richiude. Si blocca fino a qualche secondo.
    pub fn run_test(&self) -> SdrTestReport {
        let mut r = empty_report();
        let settings = self.current_settings();
        let stats = lock(&self.stats).clone();
        if stats.is_none() {
            // senza ricevitore acceso l'elenco si rifa' adesso (con il ricevitore acceso la chiavetta e' gia' aperta: basta quello in memoria)
            self.scan_once();
        }
        let devices = lock(&self.devices).clone();
        let status = self.status();
        // 1. trovata (con il ricevitore acceso e collegato vale anche se l'elenco non la mostra ancora)
        let connected = stats.is_some() && status.state == SdrState::Connected;
        if devices.is_empty() && !connected {
            r.found = SdrCheck::Failed;
            r.message = Some(SdrError::NotFound.to_string());
            return r;
        }
        if let Some(want) = settings.serial.as_deref()
            && !connected
            && !devices.iter().any(|d| d.serial.as_deref() == Some(want))
        {
            r.found = SdrCheck::Failed;
            r.message = Some(format!("chiavetta con numero di serie {want} non collegata"));
            return r;
        }
        r.found = SdrCheck::Ok;
        // 2. si apre
        let (samples, elapsed, level) = match stats {
            Some(stats) => {
                r.live = true;
                if !connected {
                    r.opened = SdrCheck::Failed;
                    r.message = status.message.clone();
                    return r;
                }
                r.device = status.device.clone();
                r.branch = status.branch;
                let (s0, t0) = (stats.samples(), Instant::now());
                std::thread::sleep(TEST_READ);
                (stats.samples().saturating_sub(s0), t0.elapsed(), stats.level())
            }
            None => match self.probe(&settings) {
                Ok(p) => {
                    r.device = Some(p.info.name.clone());
                    r.branch = Some(branch_of(&p.info));
                    r.message = p.error.map(|e| e.to_string());
                    (p.samples, p.elapsed, p.level)
                }
                Err(e) => {
                    r.opened = SdrCheck::Failed;
                    r.message = Some(e.to_string());
                    return r;
                }
            },
        };
        r.opened = SdrCheck::Ok;
        // 3. arrivano i campioni
        if samples == 0 {
            r.samples = SdrCheck::Failed;
            if r.message.is_none() {
                r.message = Some("nessun campione dalla chiavetta in un secondo".into());
            }
            return r;
        }
        r.samples = SdrCheck::Ok;
        let secs = elapsed.as_secs_f64();
        if secs > 0.0 {
            r.rate = Some((samples as f64 / secs).min(f64::from(u32::MAX)) as u32);
        }
        // 4. livello
        if let Some((dbfs, clipped)) = level {
            let hint = level_hint(dbfs, clipped);
            r.level = if hint == "good" { SdrCheck::Ok } else { SdrCheck::Failed };
            r.level_hint = Some(hint.to_string());
            r.level_dbfs = Some(dbfs);
            r.clipped = Some(clipped);
        }
        r
    }
}

impl SdrControl for SdrManager {
    fn status(&self) -> SdrStatus {
        let mut st = lock(&self.status).clone();
        st.devices = self.input_names();
        st.dongles = lock(&self.devices).iter().map(|d| SdrDongle { index: d.index, name: d.name.clone(), serial: d.serial.clone() }).collect();
        if let Some(stats) = lock(&self.stats).as_ref() {
            st.samples = stats.samples();
            if st.state == SdrState::Connected
                && let Some((db, clip)) = stats.level()
            {
                st.level_dbfs = Some(db);
                st.clipped = Some(clip);
            }
        }
        st
    }

    fn settings(&self) -> SdrSettings {
        self.current_settings()
    }

    fn set_settings(&self, settings: SdrSettings) -> Result<SdrApplied, String> {
        self.apply_settings(settings)
    }

    fn test(&self) -> SdrTestReport {
        self.run_test()
    }
}

/// L'ingresso RTL-SDR aperto: chiuderlo ferma il ricevitore (prima) e poi il passaggio verso cascata e decodificatore.
struct SdrInput {
    manager: Arc<SdrManager>,
    id: u64,
    name: String,
    _feed: audio_spectrum::TciFeedHandle,
}

impl InputStream for SdrInput {
    fn name(&self) -> String {
        self.name.clone()
    }
}

impl Drop for SdrInput {
    fn drop(&mut self) {
        self.manager.stop_active(Some(self.id));
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Instant;

    use audio_spectrum::queue::ChunkSource;
    use sdr_rtl::IqSource;
    use sdr_rtl::dsp::fir::{RealFirDecimator, kaiser_lowpass};
    use sdr_rtl::fake::{FnFactory, SynthSignal, SynthSource};

    use super::*;

    #[test]
    fn the_input_name_is_recognised_by_its_prefix() {
        assert!(is_sdr_input(Some("RTL-SDR (Blog V4)")));
        assert!(is_sdr_input(Some("  rtl-sdr (qualunque)")));
        assert!(!is_sdr_input(Some("TCI (dalla radio)")));
        assert!(!is_sdr_input(Some("RTL")));
        assert!(!is_sdr_input(None));
        assert_eq!(input_name("RTLSDRBlog Blog V4"), "RTL-SDR (RTLSDRBlog Blog V4)");
    }

    #[test]
    fn old_or_partial_settings_take_the_defaults() {
        let dir = std::env::temp_dir().join(format!("aurora-sdr-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(SETTINGS_FILE);
        std::fs::write(&path, br#"{"ppm": 3, "chiave_futura": 1}"#).unwrap();
        let s = load_settings(&path);
        assert_eq!(s, SdrSettings { ppm: 3, ..SdrSettings::default() });
        assert_eq!(gain_of(&s), Gain::Auto);
        assert!(!s.bias_tee, "bias-T spento di base");
        std::fs::write(&path, b"non json").unwrap();
        assert_eq!(load_settings(&path), SdrSettings::default());
        // un valore fuori dai limiti (scritto a mano) non passa: valgono quelli di base
        std::fs::write(&path, br#"{"gain_db": 80}"#).unwrap();
        assert_eq!(load_settings(&path), SdrSettings::default());
        // il file della versione precedente (senza i gruppi di modi) si legge e prende i gruppi di base
        std::fs::write(&path, br#"{"gain_db": 28.0, "ppm": 0, "bias_tee": false, "offset_hz": 50000, "serial": null, "digital_gain_db": 0.0}"#).unwrap();
        assert_eq!(load_settings(&path), SdrSettings { gain_db: Some(28.0), ..SdrSettings::default() });
        let mine = SdrSettings { gain_db: Some(28.0), serial: Some("00000001".into()), ..SdrSettings::default() };
        save_settings(&mine, &path).unwrap();
        assert_eq!(load_settings(&path), mine);
        assert_eq!(selector_of(&mine), DeviceSelector::Serial("00000001".into()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn aurora_modes_become_the_right_receiver_settings() {
        let base = SdrSettings::default();
        let ft8 = plan_for("FT8", 14_074_000, &base);
        assert_eq!(ft8, Plan { mode: Mode::Usb, passband: Passband::DIGITAL, agc: AgcMode::Off { gain_db: 0.0 } });
        for m in ["FT4", "WSPR", "JT65", "Q65", "MSK144", "FST4W"] {
            assert_eq!(plan_for(m, 7_074_000, &base), ft8, "{m}");
        }
        assert_eq!(plan_for("SSB", 7_100_000, &base), Plan { mode: Mode::Lsb, passband: Passband::VOICE, agc: AgcMode::SLOW });
        assert_eq!(plan_for("SSB", 14_200_000, &base).mode, Mode::Usb);
        assert_eq!(plan_for("am", 7_100_000, &base).mode, Mode::Am);
        assert_eq!(plan_for("FM", 145_500_000, &base).mode, Mode::Fm);
        let psk = plan_for("PSK31", 14_070_000, &base);
        assert_eq!((psk.mode, psk.passband, psk.agc), (Mode::Usb, Passband::DIGITAL, AgcMode::SLOW));
        // i gruppi scelti nella pagina: AGC e banda per gruppo, guadagno fisso dove l'AGC e' spento
        let mut mine = SdrSettings { digital_gain_db: 12.0, ..SdrSettings::default() };
        mine.groups.voice = SdrModeGroup { agc: SdrAgc::Fast, low_hz: 100, high_hz: 3_000 };
        mine.groups.other.agc = SdrAgc::Off;
        assert_eq!(plan_for("FT8", 14_074_000, &mine).agc, AgcMode::Off { gain_db: 12.0 });
        assert_eq!(plan_for("LSB", 7_100_000, &mine), Plan { mode: Mode::Lsb, passband: Passband { low_hz: 100.0, high_hz: 3_000.0 }, agc: AGC_FAST });
        assert_eq!(plan_for("RTTY", 14_080_000, &mine).agc, AgcMode::Off { gain_db: 12.0 });
    }

    #[test]
    fn frequency_and_mode_changes_become_only_the_needed_commands() {
        let base = SdrSettings::default();
        let mut t = Tuner::default();
        assert_eq!(
            t.update(14_074_000, "FT8", &base),
            vec![RxCommand::Dial(14_074_000), RxCommand::Mode(Mode::Usb), RxCommand::Passband(Passband::DIGITAL), RxCommand::Agc(AgcMode::Off { gain_db: 0.0 })]
        );
        assert!(t.update(14_074_000, "FT8", &base).is_empty(), "lo stesso stato non rifa' i filtri");
        assert_eq!(t.update(7_074_000, "FT8", &base), vec![RxCommand::Dial(7_074_000)]);
        assert!(t.update(7_074_000, "FT4", &base).is_empty(), "FT4 si riceve come FT8");
        assert_eq!(t.update(7_100_000, "SSB", &base), vec![RxCommand::Dial(7_100_000), RxCommand::Mode(Mode::Lsb), RxCommand::Passband(Passband::VOICE), RxCommand::Agc(AgcMode::SLOW)]);
        assert_eq!(t.update(0, "", &base), Vec::<RxCommand>::new(), "stato senza frequenza ne' modo: niente");
    }

    /// La traccia FT8 «CQ IU3ABC IO91» in banda base (fase e ampiezza a 12 kHz), come nelle prove del crate `sdr-rtl`.
    fn ft8_track(text: &str) -> (Vec<f64>, Vec<f32>) {
        let mut hashes = ft8::message::CallHashes::default();
        let bits = ft8::message::pack(text, &mut hashes).unwrap();
        let codeword = ft8::ldpc::encode(&ft8::crc::append_crc(&bits));
        let tones = ft8::modem::tones_from_codeword(&codeword);
        let (s, c) = ft8::modem::gfsk_iq(&tones, 0.0, ft8::modem::GFSK_BT);
        let (mut phase, mut amplitude) = (Vec::with_capacity(s.len()), Vec::with_capacity(s.len()));
        let (mut prev, mut unwrapped) = (0.0f64, 0.0f64);
        for (k, (&si, &ci)) in s.iter().zip(&c).enumerate() {
            let p = f64::from(si).atan2(f64::from(ci));
            if k == 0 {
                unwrapped = p;
            } else {
                let mut d = p - prev;
                while d > std::f64::consts::PI {
                    d -= 2.0 * std::f64::consts::PI;
                }
                while d < -std::f64::consts::PI {
                    d += 2.0 * std::f64::consts::PI;
                }
                unwrapped += d;
            }
            prev = p;
            phase.push(unwrapped);
            amplitude.push(f64::from(si).hypot(f64::from(ci)) as f32);
        }
        (phase, amplitude)
    }

    fn wait_for(what: &str, secs: u64, mut ok: impl FnMut() -> bool) {
        let t0 = Instant::now();
        while !ok() {
            assert!(t0.elapsed() < Duration::from_secs(secs), "attesa scaduta: {what}");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Da capo a fondo con la chiavetta finta: scelto l'ingresso RTL-SDR della scheda Audio, il segnale FT8 sintetico arriva alla cascata e
    /// al decodificatore e viene decodificato; la chiavetta si «stacca», lo stato lo dice e la riapertura riparte da sola; un cambio di
    /// frequenza della stazione arriva alla chiavetta.
    #[test]
    fn the_rtl_sdr_input_feeds_waterfall_and_decoder_and_survives_a_disconnect() {
        const DIAL: u64 = 14_074_000;
        const RATE: u32 = 2_400_000;
        let text = "CQ IU3ABC IO91";
        let audio_hz = 1_500.0;
        let (phase, amplitude) = ft8_track(text);
        let sigma = 0.05f64;
        let a = (2.0 * sigma * sigma * 2_500.0 / f64::from(RATE) * 10f64.powf(-8.0 / 10.0)).sqrt() as f32;
        let amplitude: Vec<f32> = amplitude.iter().map(|x| x * a).collect();
        let opens = Arc::new(AtomicUsize::new(0));
        let centers: Arc<Mutex<Vec<u64>>> = Arc::new(Mutex::new(Vec::new()));
        let (o, c) = (Arc::clone(&opens), Arc::clone(&centers));
        let factory: FactoryMaker = Box::new(move |_s: &SdrSettings| {
            let (o, c, phase, amplitude) = (Arc::clone(&o), Arc::clone(&c), phase.clone(), amplitude.clone());
            Box::new(FnFactory(move |t: &sdr_rtl::Tuning| {
                let k = o.fetch_add(1, Ordering::SeqCst);
                lock(&c).push(t.center_hz);
                match k {
                    // prima apertura: 15 s di FT8 nel rumore, poi la chiavetta si stacca
                    0 => Ok(Box::new(
                        SynthSource::new(t.sample_rate, t.center_hz)
                            .with_signal(SynthSignal::Track { rf_hz: DIAL as f64 + audio_hz, start_s: 0.5, track_rate: 12_000.0, phase: phase.clone(), amplitude: amplitude.clone() })
                            .with_noise(sigma as f32, 99)
                            .with_disconnect_after(15 * u64::from(t.sample_rate)),
                    ) as Box<dyn IqSource>),
                    // un giro senza chiavetta, poi rimessa nella presa
                    1 => Err(SdrError::NotFound),
                    _ => Ok(Box::new(SynthSource::new(t.sample_rate, t.center_hz).with_noise(0.01, 7).realtime(true)) as Box<dyn IqSource>),
                }
            })) as Box<dyn SourceFactory>
        });
        let manager = SdrManager::new(SdrSettings::default(), factory, Box::new(|| Ok(vec![DeviceEntry { index: 0, name: "Blog V4".into(), serial: None }])));
        manager.scan_once();
        assert_eq!(manager.input_names(), vec!["RTL-SDR (Blog V4)".to_string()]);
        // lo stato della stazione arriva prima dell'apertura: vale per la sintonia iniziale
        manager.on_station(DIAL, "FT8");

        let (rows, mut rows_rx) = broadcast::channel(4096);
        let (events, _) = broadcast::channel(4096);
        let (tap_tx, tap_rx) = audio_spectrum::queue::channel(60.0);
        let backend = crate::audio_control::CpalBackend { rows, events, cat: None, sdr: Some(Arc::clone(&manager)) };
        assert!(crate::audio_control::is_network_input(Some("RTL-SDR (Blog V4)")), "niente volume di Windows per la chiavetta");
        let names: Vec<String> = crate::audio_control::Backend::input_devices(&backend).into_iter().map(|d| d.name).collect();
        assert!(names.contains(&"RTL-SDR (Blog V4)".to_string()), "{names:?}");
        let input = crate::audio_control::Backend::open_input(&backend, Some("RTL-SDR (Blog V4)"), Arc::new(std::sync::atomic::AtomicU8::new(0)), tap_tx).unwrap();
        assert_eq!(input.name(), "RTL-SDR (Blog V4)");

        // 15 s di audio a 48 kHz al decodificatore (la coda dell'ingresso, la stessa della scheda audio e del TCI)
        let mut audio48 = Vec::new();
        while audio48.len() < 15 * 48_000 {
            let chunk = tap_rx.recv_timeout(Duration::from_secs(120)).expect("audio della chiavetta al decodificatore");
            assert_eq!(chunk.rate, 48_000);
            audio48.extend_from_slice(&chunk.samples);
        }
        audio48.truncate(15 * 48_000);
        assert_eq!(lock(&centers).first().copied(), Some(DIAL + 50_000), "chiavetta 50 kHz sopra la portante");
        assert!(rows_rx.try_recv().is_ok(), "righe della cascata dall'audio della chiavetta");
        // 48 -> 12 kHz e decodifica FT8
        let taps = kaiser_lowpass(48_000.0, 4_500.0, 6_000.0, 70.0);
        let mut audio12 = Vec::new();
        RealFirDecimator::new(&taps, 4).process(&audio48, &mut audio12);
        let rms = (audio12.iter().map(|v| f64::from(*v).powi(2)).sum::<f64>() / audio12.len() as f64).sqrt();
        let slot: Vec<f32> = audio12.iter().map(|v| (f64::from(*v) * 0.1 / rms.max(1e-12)) as f32).collect();
        let mut options = ft8::decode::Options::depth(2);
        options.threads = 1;
        let found = ft8::decode::decode_slot(&slot, &options, &mut ft8::message::CallHashes::default());
        let hit = found.iter().find(|d| d.text == text).unwrap_or_else(|| panic!("FT8 non decodificato: {found:?}"));
        assert!((hit.freq_hz - audio_hz as f32).abs() < 5.0, "frequenza {}", hit.freq_hz);

        // lo stacco: stato «nessuna chiavetta» (o «riprovo»), poi riapertura da sola
        wait_for("stato dopo lo stacco", 30, || matches!(manager.status().state, SdrState::NoDevice | SdrState::Retrying) || opens.load(Ordering::SeqCst) >= 2);
        wait_for("riapertura", 30, || opens.load(Ordering::SeqCst) >= 3 && manager.status().state == SdrState::Connected);
        let st = manager.status();
        assert_eq!(st.device.as_deref(), Some("generatore sintetico"), "{st:?}");
        assert_eq!(st.branch, Some(SdrBranch::Tuner));
        assert_eq!(st.devices, vec!["RTL-SDR (Blog V4)".to_string()]);

        // cambio di banda nella stazione: arriva alla chiavetta come nuova frequenza centrale (con lo spostamento)
        let sent = manager.on_station(7_074_000, "FT8");
        assert_eq!(sent, vec![RxCommand::Dial(7_074_000)]);
        wait_for("audio dopo la riapertura", 10, || tap_rx.recv_timeout(Duration::from_millis(200)).is_ok());
        assert_eq!(manager.status().dial_hz, 7_074_000);

        // chiudere l'ingresso ferma il ricevitore
        drop(input);
        assert_eq!(manager.status().state, SdrState::Off);
    }

    /// Una chiavetta finta (rumore in tempo reale) che annota i comandi ricevuti dal pilota.
    struct Recorder {
        inner: SynthSource,
        log: Arc<Mutex<Vec<String>>>,
    }

    impl IqSource for Recorder {
        fn info(&self) -> SourceInfo {
            SourceInfo { name: "chiavetta finta".into(), direct_sampling: false, hf_upconverter: false }
        }
        fn sample_rate(&self) -> u32 {
            self.inner.sample_rate()
        }
        fn read(&mut self, out: &mut [sdr_rtl::Complex32], timeout: Duration) -> Result<usize, SdrError> {
            self.inner.read(out, timeout)
        }
        fn set_center(&mut self, hz: u64) -> Result<(), SdrError> {
            lock(&self.log).push(format!("center {hz}"));
            self.inner.set_center(hz)
        }
        fn set_gain(&mut self, gain: Gain) -> Result<(), SdrError> {
            lock(&self.log).push(format!("gain {gain:?}"));
            Ok(())
        }
        fn set_ppm(&mut self, ppm: i32) -> Result<(), SdrError> {
            lock(&self.log).push(format!("ppm {ppm}"));
            Ok(())
        }
        fn set_bias_tee(&mut self, on: bool) -> Result<(), SdrError> {
            lock(&self.log).push(format!("bias {on}"));
            Ok(())
        }
    }

    /// Un gestore con la chiavetta finta: conta le aperture e annota frequenze di apertura e comandi.
    fn recording_manager(serial: Option<&str>) -> (Arc<SdrManager>, Arc<AtomicUsize>, Arc<Mutex<Vec<String>>>) {
        let opens = Arc::new(AtomicUsize::new(0));
        let log: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let (o, l) = (Arc::clone(&opens), Arc::clone(&log));
        let factory: FactoryMaker = Box::new(move |s: &SdrSettings| {
            let (o, l, serial) = (Arc::clone(&o), Arc::clone(&l), s.serial.clone());
            Box::new(FnFactory(move |t: &sdr_rtl::Tuning| {
                o.fetch_add(1, Ordering::SeqCst);
                lock(&l).push(format!("open {} {:?} ppm {} bias {} serial {:?}", t.center_hz, t.gain, t.ppm, t.bias_tee, serial));
                Ok(Box::new(Recorder { inner: SynthSource::new(t.sample_rate, t.center_hz).with_noise(0.05, 3).realtime(true), log: Arc::clone(&l) }) as Box<dyn IqSource>)
            })) as Box<dyn SourceFactory>
        });
        let serial = serial.map(str::to_string);
        let manager = SdrManager::new(SdrSettings::default(), factory, Box::new(move || Ok(vec![DeviceEntry { index: 0, name: "Blog V4".into(), serial: serial.clone() }])));
        manager.scan_once();
        (manager, opens, log)
    }

    fn open_input(manager: &Arc<SdrManager>) -> (Box<dyn InputStream>, audio_spectrum::queue::AudioReceiver) {
        let (rows, _) = broadcast::channel(4096);
        let (events, _) = broadcast::channel(4096);
        let (tap_tx, tap_rx) = audio_spectrum::queue::channel(60.0);
        let input = manager.open("RTL-SDR (Blog V4)", rows, events, tap_tx).unwrap();
        (input, tap_rx)
    }

    fn logged(log: &Mutex<Vec<String>>, what: &str) -> bool {
        lock(log).iter().any(|l| l == what)
    }

    /// Guadagno, ppm, bias-T, AGC e bande cambiati dalla pagina arrivano alla chiavetta accesa senza riaprirla; spostamento e chiavetta la
    /// riaprono sulla stessa uscita; le impostazioni si salvano in `sdr.json` e un valore sbagliato non passa.
    #[test]
    fn settings_changes_apply_hot_or_reopen_the_receiver() {
        let dir = std::env::temp_dir().join(format!("aurora-sdr-hot-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(SETTINGS_FILE);
        let (manager, opens, log) = recording_manager(Some("00000001"));
        manager.save_to(path.clone());
        manager.on_station(14_074_000, "FT8");
        let (input, tap_rx) = open_input(&manager);
        wait_for("ricevitore acceso", 10, || manager.status().state == SdrState::Connected);
        assert!(logged(&log, "open 14124000 Auto ppm 0 bias false serial None"), "{:?}", lock(&log));

        // a caldo: guadagno manuale, ppm e bias-T
        let hot = SdrSettings { gain_db: Some(30.0), ppm: 5, bias_tee: true, ..SdrSettings::default() };
        assert_eq!(manager.apply_settings(hot.clone()), Ok(SdrApplied { live: true, reopened: false }));
        wait_for("comandi a caldo", 10, || logged(&log, "gain Manual(30.0)") && logged(&log, "ppm 5") && logged(&log, "bias true"));
        assert_eq!(opens.load(Ordering::SeqCst), 1, "niente riapertura per guadagno, ppm e bias-T");
        assert_eq!(load_settings(&path), hot, "salvate in sdr.json");

        // AGC del gruppo digitale: va al ricevitore (FT8 in uso); la fonia non c'entra e non manda nulla
        let mut agc = hot.clone();
        agc.groups.digital.agc = SdrAgc::Slow;
        assert_eq!(manager.apply_settings(agc.clone()), Ok(SdrApplied { live: true, reopened: false }));
        let mut voice = agc.clone();
        voice.groups.voice.high_hz = 3_200;
        assert_eq!(manager.apply_settings(voice.clone()), Ok(SdrApplied { live: false, reopened: false }), "gruppo non in uso: niente comandi");
        // il guadagno fisso conta solo con l'AGC spento
        let mut fixed = voice.clone();
        fixed.groups.digital.agc = SdrAgc::Off;
        fixed.digital_gain_db = 6.0;
        assert_eq!(manager.apply_settings(fixed.clone()), Ok(SdrApplied { live: true, reopened: false }));
        assert_eq!(opens.load(Ordering::SeqCst), 1);

        // un valore sbagliato non passa e non cambia nulla
        assert!(manager.apply_settings(SdrSettings { gain_db: Some(60.0), ..fixed.clone() }).is_err());
        assert_eq!(manager.current_settings(), fixed);

        // spostamento dal centro: riapertura sulla stessa uscita, con i valori nuovi
        let moved = SdrSettings { offset_hz: 100_000, ..fixed.clone() };
        assert_eq!(manager.apply_settings(moved.clone()), Ok(SdrApplied { live: false, reopened: true }));
        wait_for("riapertura", 10, || opens.load(Ordering::SeqCst) == 2 && manager.status().state == SdrState::Connected);
        assert!(logged(&log, "open 14174000 Manual(30.0) ppm 5 bias true serial None"), "{:?}", lock(&log));
        wait_for("audio dopo la riapertura", 10, || tap_rx.recv_timeout(Duration::from_millis(200)).is_ok());

        // chiavetta scelta per numero di serie: un'altra riapertura
        let chosen = SdrSettings { serial: Some(" 00000001 ".into()), ..moved };
        assert_eq!(manager.apply_settings(chosen), Ok(SdrApplied { live: false, reopened: true }));
        wait_for("riapertura sulla chiavetta scelta", 10, || opens.load(Ordering::SeqCst) == 3 && manager.status().state == SdrState::Connected);
        assert_eq!(manager.current_settings().serial.as_deref(), Some("00000001"), "numero di serie ripulito");
        assert!(lock(&log).iter().any(|l| l.ends_with("serial Some(\"00000001\")")));

        // il livello arriva allo stato
        wait_for("livello", 10, || manager.status().level_dbfs.is_some());
        let st = manager.status();
        assert!(st.samples > 0);
        assert_eq!(st.dongles, vec![SdrDongle { index: 0, name: "Blog V4".into(), serial: Some("00000001".into()) }]);

        // la prova con il ricevitore acceso usa le sue misure
        let r = manager.run_test();
        assert!(r.live);
        assert_eq!((r.found, r.opened, r.samples), (SdrCheck::Ok, SdrCheck::Ok, SdrCheck::Ok), "{r:?}");
        assert_eq!(r.device.as_deref(), Some("chiavetta finta"));
        assert!(r.level_dbfs.is_some());

        drop(input);
        assert_eq!(manager.status().state, SdrState::Off);
        assert_eq!(manager.status().level_dbfs, None);
        // senza ricevitore il cambio si salva e basta
        assert_eq!(manager.apply_settings(SdrSettings::default()), Ok(SdrApplied { live: false, reopened: false }));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// La prova senza ricevitore acceso: apre la chiavetta per un attimo e dice a che passo si ferma.
    #[test]
    fn the_test_says_which_step_fails() {
        // tutto bene: rumore a circa -23 dBFS
        let (manager, opens, _log) = recording_manager(None);
        let r = manager.run_test();
        assert!(!r.live);
        assert_eq!((r.found, r.opened, r.samples, r.level), (SdrCheck::Ok, SdrCheck::Ok, SdrCheck::Ok, SdrCheck::Ok), "{r:?}");
        assert_eq!(r.level_hint.as_deref(), Some("good"));
        assert!(r.rate.is_some_and(|x| x > 0));
        assert_eq!(opens.load(Ordering::SeqCst), 1, "aperta una volta sola");

        // numero di serie scelto ma non collegato
        manager.apply_settings(SdrSettings { serial: Some("ALTRA".into()), ..SdrSettings::default() }).unwrap();
        let r = manager.run_test();
        assert_eq!((r.found, r.opened), (SdrCheck::Failed, SdrCheck::Skipped));
        assert!(r.message.as_deref().is_some_and(|m| m.contains("ALTRA")));

        // nessuna chiavetta
        let none = SdrManager::new(SdrSettings::default(), Box::new(|_s: &SdrSettings| Box::new(FnFactory(|_t: &sdr_rtl::Tuning| Err(SdrError::NotFound))) as Box<dyn SourceFactory>), Box::new(|| Ok(Vec::new())));
        let r = none.run_test();
        assert_eq!((r.found, r.opened, r.samples, r.level), (SdrCheck::Failed, SdrCheck::Skipped, SdrCheck::Skipped, SdrCheck::Skipped));

        // occupata da un altro programma (o driver sbagliato)
        let busy = SdrManager::new(
            SdrSettings::default(),
            Box::new(|_s: &SdrSettings| Box::new(FnFactory(|_t: &sdr_rtl::Tuning| Err(SdrError::Busy))) as Box<dyn SourceFactory>),
            Box::new(|| Ok(vec![DeviceEntry { index: 0, name: "Blog V3".into(), serial: None }])),
        );
        let r = busy.run_test();
        assert_eq!((r.found, r.opened, r.samples), (SdrCheck::Ok, SdrCheck::Failed, SdrCheck::Skipped));
        assert_eq!(r.message, Some(SdrError::Busy.to_string()));

        // si apre ma i campioni non arrivano
        let mute = SdrManager::new(
            SdrSettings::default(),
            Box::new(|_s: &SdrSettings| Box::new(FnFactory(|t: &sdr_rtl::Tuning| Ok(Box::new(SynthSource::new(t.sample_rate, t.center_hz).with_disconnect_after(0)) as Box<dyn IqSource>))) as Box<dyn SourceFactory>),
            Box::new(|| Ok(vec![DeviceEntry { index: 0, name: "Blog V3".into(), serial: None }])),
        );
        let r = mute.run_test();
        assert_eq!((r.opened, r.samples, r.level), (SdrCheck::Ok, SdrCheck::Failed, SdrCheck::Skipped), "{r:?}");

        // il giudizio sul livello
        assert_eq!(level_hint(-60.0, 0.0), "low");
        assert_eq!(level_hint(-25.0, 0.0), "good");
        assert_eq!(level_hint(-25.0, 0.01), "high");
        assert_eq!(level_hint(-3.0, 0.0), "high");
    }
}
