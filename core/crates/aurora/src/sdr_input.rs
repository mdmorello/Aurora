//! L'ingresso «RTL-SDR»: la chiavetta RTL-SDR collegata al PC fa da ricevitore, senza programmi esterni.
//!
//! - L'audio demodulato (48 kHz, mono) passa dalla stessa strada dell'ingresso TCI (`audio_spectrum::run_tci_feed`): cascata, livello
//!   d'ingresso e copia al decodificatore, senza un percorso nuovo.
//! - La «radio» qui e' la chiavetta: la sintonia segue la frequenza e il modo scelti in Aurora (lo stato della stazione, lo stesso che
//!   mostrano le bande), tradotti in comandi del ricevitore: frequenza con lo spostamento dal centro, USB/LSB/AM/FM, banda del filtro e AGC.
//!   Non si scrive nulla altrove: nessun comando parte verso una radio vera.
//! - Lo stato («collegata», «nessuna chiavetta», «riprovo») e l'elenco delle chiavette sono sempre pronti in memoria: chi li legge non aspetta
//!   mai l'USB. L'elenco si rifa' in un thread ogni pochi secondi; apertura e letture stanno nel thread `sdr-rx` del crate `sdr-rtl`.
//! - Le impostazioni della chiavetta (guadagno, ppm, bias-T, spostamento, quale chiavetta) stanno in `sdr.json` nella cartella dei dati,
//!   con chiavi proprie: un file vecchio o incompleto prende i valori di base per le chiavi che mancano.

use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard, Weak},
    time::Duration,
};

use aurora_core::{Event, SpectrumRow};
use remote_api::sdr_api::{SdrBranch, SdrControl, SdrState, SdrStatus};
use sdr_rtl::{AgcMode, DeviceEntry, DeviceSelector, Gain, Mode, Passband, RxCommand, RxConfig, RxHandle, RxStatus, SdrError, SourceFactory, SourceInfo};
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

use crate::audio_control::InputStream;

/// L'inizio del nome dell'ingresso nella scheda Audio: «RTL-SDR (nome della chiavetta)».
pub const SDR_INPUT_PREFIX: &str = "RTL-SDR";
/// Il file delle impostazioni della chiavetta, nella cartella dei dati.
pub const SETTINGS_FILE: &str = "sdr.json";
/// Ogni quanto si rifa' l'elenco delle chiavette collegate.
const DEVICE_SCAN_EVERY: Duration = Duration::from_secs(3);

/// La scelta e' l'ingresso RTL-SDR (qualunque chiavetta: il nome tra parentesi puo' cambiare da un avvio all'altro).
pub fn is_sdr_input(hint: Option<&str>) -> bool {
    hint.is_some_and(|h| h.trim().get(..SDR_INPUT_PREFIX.len()).is_some_and(|p| p.eq_ignore_ascii_case(SDR_INPUT_PREFIX)))
}

/// Il nome dell'ingresso per una chiavetta.
pub fn input_name(device_name: &str) -> String {
    format!("{SDR_INPUT_PREFIX} ({device_name})")
}

/// Le impostazioni della chiavetta. Ogni chiave manca? Vale il suo valore di base (`#[serde(default)]`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SdrSettings {
    /// Guadagno del sintonizzatore in dB; `null` = automatico.
    pub gain_db: Option<f32>,
    /// Correzione dell'oscillatore (parti per milione).
    pub ppm: i32,
    /// Alimentazione sul connettore d'antenna (preamplificatori, convertitori): spenta di base.
    pub bias_tee: bool,
    /// La chiavetta si sintonizza a frequenza + questo valore (Hz), per tenere il segnale lontano dal picco al centro.
    pub offset_hz: i32,
    /// Il numero di serie della chiavetta da aprire; `null` = la prima trovata.
    pub serial: Option<String>,
    /// Guadagno fisso (dB) dell'audio nei modi FT8/FT4/WSPR e simili, dove l'AGC resta spento.
    pub digital_gain_db: f32,
}

impl Default for SdrSettings {
    fn default() -> Self {
        SdrSettings { gain_db: None, ppm: 0, bias_tee: false, offset_hz: 50_000, serial: None, digital_gain_db: 0.0 }
    }
}

impl SdrSettings {
    /// Legge `sdr.json`; se manca o non si legge valgono i valori di base (un file rovinato si dice nel registro, non ferma l'avvio).
    pub fn load(path: &Path) -> SdrSettings {
        match std::fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|e| {
                tracing::warn!("impostazioni della chiavetta SDR non leggibili ({e}): valgono quelle di base");
                SdrSettings::default()
            }),
            Err(_) => SdrSettings::default(),
        }
    }

    /// Scrive `sdr.json` (prima un file temporaneo, poi lo scambio: mai un file a meta').
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, path)
    }

    fn gain(&self) -> Gain {
        match self.gain_db {
            Some(db) if db.is_finite() => Gain::Manual(db),
            _ => Gain::Auto,
        }
    }

    fn selector(&self) -> DeviceSelector {
        match self.serial.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            Some(s) => DeviceSelector::Serial(s.to_string()),
            None => DeviceSelector::First,
        }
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
/// gli piace, quindi guadagno fisso.
fn is_wsjt_family(mode: &str) -> bool {
    ["FT8", "FT4", "FT2", "JT", "Q65", "MSK", "FST4", "WSPR", "ECHO", "FREQCAL"].iter().any(|p| mode.starts_with(p))
}

/// Il modo di Aurora (quello dello stato della stazione) tradotto per il ricevitore.
/// - FT8, FT4, JT65/JT9/JT4, Q65, MSK144, FST4/FST4W, WSPR: USB 50-4000 Hz, AGC spento (guadagno fisso `digital_gain_db`);
/// - fonia (USB, LSB, SSB, AM, FM): 200-2900 Hz con AGC lento; «SSB» e' LSB sotto i 10 MHz e USB sopra, come d'uso;
/// - gli altri modi (CW, PSK, RTTY, SSTV, fax...): USB 50-4000 Hz con AGC lento.
pub fn plan_for(aurora_mode: &str, dial_hz: u64, digital_gain_db: f32) -> Plan {
    let m = aurora_mode.trim().to_ascii_uppercase();
    let voice = |mode| Plan { mode, passband: Passband::VOICE, agc: AgcMode::SLOW };
    match m.as_str() {
        "AM" => voice(Mode::Am),
        "FM" | "NFM" => voice(Mode::Fm),
        "LSB" => voice(Mode::Lsb),
        "USB" => voice(Mode::Usb),
        "SSB" => voice(if dial_hz < 10_000_000 { Mode::Lsb } else { Mode::Usb }),
        _ if is_wsjt_family(&m) => Plan { mode: Mode::Usb, passband: Passband::DIGITAL, agc: AgcMode::Off { gain_db: digital_gain_db } },
        _ => Plan { mode: Mode::Usb, passband: Passband::DIGITAL, agc: AgcMode::SLOW },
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
    pub fn update(&mut self, dial_hz: u64, mode: &str, digital_gain_db: f32) -> Vec<RxCommand> {
        let mut out = Vec::new();
        if dial_hz > 0 && self.dial != Some(dial_hz) {
            self.dial = Some(dial_hz);
            out.push(RxCommand::Dial(dial_hz));
        }
        if !mode.trim().is_empty() {
            let plan = plan_for(mode, self.dial.unwrap_or(dial_hz), digital_gain_db);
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
    }
}

/// Costruisce chi apre la chiavetta (la vera, o una finta nelle prove).
pub type FactoryMaker = Box<dyn Fn(&SdrSettings) -> Box<dyn SourceFactory> + Send + Sync>;
/// Elenca le chiavette collegate.
pub type DeviceLister = Box<dyn Fn() -> Result<Vec<DeviceEntry>, SdrError> + Send + Sync>;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

/// Il ricevitore in corsa e il suo numero (un ingresso vecchio chiuso dopo l'apertura di uno nuovo non deve fermare il nuovo).
struct Active {
    id: u64,
    handle: RxHandle,
}

/// Il gestore del ricevitore SDR: impostazioni, elenco delle chiavette, sintonia e stato.
pub struct SdrManager {
    settings: Mutex<SdrSettings>,
    factory: FactoryMaker,
    lister: DeviceLister,
    status: Mutex<SdrStatus>,
    devices: Mutex<Vec<DeviceEntry>>,
    tuner: Mutex<Tuner>,
    /// Ultima frequenza e ultimo modo della stazione: valgono anche per un ricevitore aperto dopo.
    station: Mutex<(u64, String)>,
    active: Mutex<Option<Active>>,
    next_id: Mutex<u64>,
}

impl SdrManager {
    pub fn new(settings: SdrSettings, factory: FactoryMaker, lister: DeviceLister) -> Arc<SdrManager> {
        Arc::new(SdrManager {
            settings: Mutex::new(settings),
            factory,
            lister,
            status: Mutex::new(SdrStatus::default()),
            devices: Mutex::new(Vec::new()),
            tuner: Mutex::new(Tuner::default()),
            station: Mutex::new((0, String::new())),
            active: Mutex::new(None),
            next_id: Mutex::new(0),
        })
    }

    /// Il gestore con la chiavetta vera e le impostazioni di `data_dir/sdr.json` (scritto con i valori di base se manca).
    pub fn system(data_dir: &Path) -> Arc<SdrManager> {
        let path: PathBuf = data_dir.join(SETTINGS_FILE);
        let settings = SdrSettings::load(&path);
        if !path.exists()
            && let Err(e) = settings.save(&path)
        {
            tracing::warn!("impostazioni della chiavetta SDR non scritte: {e}");
        }
        SdrManager::new(
            settings,
            Box::new(|s: &SdrSettings| Box::new(sdr_rtl::rtl::RtlFactory { selector: s.selector() }) as Box<dyn SourceFactory>),
            Box::new(sdr_rtl::rtl::list_devices),
        )
    }

    pub fn settings(&self) -> SdrSettings {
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
        let gain = lock(&self.settings).digital_gain_db;
        let cmds = lock(&self.tuner).update(dial_hz, mode, gain);
        if cmds.is_empty() {
            return cmds;
        }
        {
            let mut st = lock(&self.status);
            for c in &cmds {
                match c {
                    RxCommand::Dial(hz) => st.dial_hz = *hz,
                    RxCommand::Mode(m) => st.mode = Some(mode_name(*m).to_string()),
                    _ => {}
                }
            }
        }
        if let Some(a) = lock(&self.active).as_ref() {
            for c in &cmds {
                a.handle.send(c.clone());
            }
        }
        cmds
    }

    /// Le impostazioni del ricevitore per l'apertura: chiavetta da `sdr.json`, sintonia dall'ultimo stato della stazione.
    fn rx_config(&self) -> RxConfig {
        let settings = self.settings();
        let (dial, mode) = lock(&self.station).clone();
        let mut cfg = RxConfig { gain: settings.gain(), ppm: settings.ppm, bias_tee: settings.bias_tee, offset_hz: settings.offset_hz, ..RxConfig::default() };
        if dial > 0 {
            cfg.dial_hz = dial;
        }
        let plan = plan_for(if mode.is_empty() { "FT8" } else { mode.as_str() }, cfg.dial_hz, settings.digital_gain_db);
        cfg.mode = plan.mode;
        cfg.passband = plan.passband;
        cfg.agc = plan.agc;
        // il ricevitore nuovo parte gia' cosi': la sintonia ricorda questi valori e manda solo i cambi successivi
        let mut tuner = Tuner::default();
        tuner.update(cfg.dial_hz, if mode.is_empty() { "FT8" } else { mode.as_str() }, settings.digital_gain_db);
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
        let cfg = self.rx_config();
        let weak: Weak<SdrManager> = Arc::downgrade(self);
        let status: sdr_rtl::StatusSink = Arc::new(move |s: &RxStatus| {
            if let Some(m) = weak.upgrade() {
                m.set_rx_status(s);
            }
        });
        let factory = (self.factory)(&self.settings());
        let handle = sdr_rtl::start(factory, cfg, sink, status)?;
        let id = {
            let mut n = lock(&self.next_id);
            *n += 1;
            *n
        };
        *lock(&self.active) = Some(Active { id, handle });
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
            apply_rx_status(&mut lock(&self.status), &RxStatus::Stopped);
        }
    }
}

impl SdrControl for SdrManager {
    fn status(&self) -> SdrStatus {
        let mut st = lock(&self.status).clone();
        st.devices = self.input_names();
        st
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
        let s = SdrSettings::load(&path);
        assert_eq!(s, SdrSettings { ppm: 3, ..SdrSettings::default() });
        assert_eq!(s.gain(), Gain::Auto);
        assert!(!s.bias_tee, "bias-T spento di base");
        std::fs::write(&path, b"non json").unwrap();
        assert_eq!(SdrSettings::load(&path), SdrSettings::default());
        let mine = SdrSettings { gain_db: Some(28.0), serial: Some("00000001".into()), ..SdrSettings::default() };
        mine.save(&path).unwrap();
        assert_eq!(SdrSettings::load(&path), mine);
        assert_eq!(mine.selector(), DeviceSelector::Serial("00000001".into()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn aurora_modes_become_the_right_receiver_settings() {
        let ft8 = plan_for("FT8", 14_074_000, 0.0);
        assert_eq!(ft8, Plan { mode: Mode::Usb, passband: Passband::DIGITAL, agc: AgcMode::Off { gain_db: 0.0 } });
        for m in ["FT4", "WSPR", "JT65", "Q65", "MSK144", "FST4W"] {
            assert_eq!(plan_for(m, 7_074_000, 0.0), ft8, "{m}");
        }
        assert_eq!(plan_for("SSB", 7_100_000, 0.0), Plan { mode: Mode::Lsb, passband: Passband::VOICE, agc: AgcMode::SLOW });
        assert_eq!(plan_for("SSB", 14_200_000, 0.0).mode, Mode::Usb);
        assert_eq!(plan_for("am", 7_100_000, 0.0).mode, Mode::Am);
        assert_eq!(plan_for("FM", 145_500_000, 0.0).mode, Mode::Fm);
        let psk = plan_for("PSK31", 14_070_000, 0.0);
        assert_eq!((psk.mode, psk.passband, psk.agc), (Mode::Usb, Passband::DIGITAL, AgcMode::SLOW));
    }

    #[test]
    fn frequency_and_mode_changes_become_only_the_needed_commands() {
        let mut t = Tuner::default();
        assert_eq!(
            t.update(14_074_000, "FT8", 0.0),
            vec![RxCommand::Dial(14_074_000), RxCommand::Mode(Mode::Usb), RxCommand::Passband(Passband::DIGITAL), RxCommand::Agc(AgcMode::Off { gain_db: 0.0 })]
        );
        assert!(t.update(14_074_000, "FT8", 0.0).is_empty(), "lo stesso stato non rifa' i filtri");
        assert_eq!(t.update(7_074_000, "FT8", 0.0), vec![RxCommand::Dial(7_074_000)]);
        assert!(t.update(7_074_000, "FT4", 0.0).is_empty(), "FT4 si riceve come FT8");
        assert_eq!(t.update(7_100_000, "SSB", 0.0), vec![RxCommand::Dial(7_100_000), RxCommand::Mode(Mode::Lsb), RxCommand::Passband(Passband::VOICE), RxCommand::Agc(AgcMode::SLOW)]);
        assert_eq!(t.update(0, "", 0.0), Vec::<RxCommand>::new(), "stato senza frequenza ne' modo: niente");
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
}
