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
//! - Tutto e' in prova (beta) e spento di fabbrica (`enabled` in `sdr.json`): spento non si cerca nessuna chiavetta, non parte nessun thread
//!   e l'ingresso non compare tra quelli audio. Acceso, l'elenco delle chiavette si rifa' solo quando serve (pagina SDR aperta, elenco degli
//!   ingressi chiesto, «Aggiorna elenco») in un thread che finisce subito; la sintonia parte con il primo ricevitore.
//! - Le impostazioni della chiavetta (guadagno, ppm, bias-T, spostamento, quale chiavetta, AGC e bande per gruppo di modi) stanno in
//!   `sdr.json` nella cartella dei dati, con chiavi proprie: un file vecchio o incompleto prende i valori di base per le chiavi che mancano.
//!   Cambiate dalla pagina Impostazioni › RTL-SDR valgono subito: guadagno, ppm, bias-T, AGC e bande a caldo, spostamento e chiavetta
//!   riaprendo la ricezione.

use std::{
    collections::{BTreeMap, VecDeque},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, MutexGuard, Weak,
        atomic::{AtomicBool, AtomicU32, AtomicU8, AtomicUsize, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use aurora_core::{Event, SpectrumRow};
pub use remote_api::sdr_api::SdrSettings;
use remote_api::sdr_api::{SdrAgc, SdrApplied, SdrBranch, SdrCalibration, SdrCheck, SdrControl, SdrDirect, SdrDongle, SdrErrorEntry, SdrGroupsOn, SdrModeGroup, SdrReceiver, SdrRecordingFile, SdrState, SdrStatus, SdrTestReport, SdrTuning};
use sdr_rtl::{AgcMode, AudioSink, CleanConfig, Complex32, DeviceEntry, DeviceSelector, DirectMode, Gain, Mode, NotchMode, Passband, RxCommand, RxConfig, RxHandle, RxStats, RxStatus, SdrError, SourceFactory, SourceInfo, StatusSink};
use serde_json::{Value, json};
use tokio::sync::broadcast;

use crate::audio_control::InputStream;

#[path = "sdr_tools.rs"]
mod tools;

/// L'inizio del nome dell'ingresso nella scheda Audio: «RTL-SDR (nome della chiavetta)».
pub const SDR_INPUT_PREFIX: &str = "RTL-SDR";
/// Il file delle impostazioni della chiavetta, nella cartella dei dati.
pub const SETTINGS_FILE: &str = "sdr.json";
/// L'elenco delle chiavette si rifa' al massimo ogni tanto (solo quando qualcuno lo guarda).
const DEVICE_SCAN_EVERY: Duration = Duration::from_secs(3);
/// Quanti errori recenti si tengono per la pagina Diagnostica e i rapporti.
const ERRORS_KEPT: usize = 10;
/// Il motivo per cui l'ingresso non si apre con l'SDR spento (lo mostra la scheda Audio).
pub const DISABLED_MESSAGE: &str = "SDR spento: si accende in Impostazioni › SDR (beta) › Attivazione";
/// Ascolto in cuffia: oltre questo ritardo (secondi di audio in coda) i blocchi nuovi si saltano, cosi' la cuffia non resta indietro.
const MONITOR_MAX_LAG_S: f64 = 0.3;
/// Quanto dura la lettura della prova.
const TEST_READ: Duration = Duration::from_secs(1);
/// AGC veloce di base: segue in fretta i segnali che vanno e vengono.
#[cfg(test)]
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

fn direct_of(s: &SdrSettings) -> DirectMode {
    match s.direct_sampling {
        SdrDirect::Auto => DirectMode::Auto,
        SdrDirect::I => DirectMode::I,
        SdrDirect::Q => DirectMode::Q,
        SdrDirect::Off => DirectMode::Off,
    }
}

/// Lo squelch da usare: solo se acceso (e solo la fonia lo chiede).
fn squelch_of(s: &SdrSettings) -> Option<f32> {
    s.squelch.enabled.then_some(s.squelch.level_db)
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Il server rtl_tcp delle impostazioni.
fn tcp_target(s: &SdrSettings) -> sdr_rtl::tcp::TcpTarget {
    sdr_rtl::tcp::TcpTarget { host: s.rtl_tcp.host.clone(), port: s.rtl_tcp.port, name: s.rtl_tcp.name.clone() }
}

/// Piu' chiavette: quella assegnata alla banda di `dial_hz` (`None` se la banda non e' assegnata o le chiavette sono una sola).
fn assigned_serial(s: &SdrSettings, dial_hz: u64) -> Option<String> {
    if !s.multi.enabled {
        return None;
    }
    let band = remote_api::sdr_api::sdr_band_of(dial_hz)?;
    s.multi.assignments.iter().find(|a| a.bands.iter().any(|b| b == band)).map(|a| a.serial.clone())
}

/// La frequenza da dare all'SDR per la frequenza della stazione: con «Ricevo con l'SDR, trasmetto con la radio» piu' lo spostamento.
fn sdr_dial(s: &SdrSettings, dial_hz: u64) -> u64 {
    if s.rx_split.enabled && dial_hz > 0 { (dial_hz as i64).saturating_add(s.rx_split.shift_hz).max(1) as u64 } else { dial_hz }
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
    /// Squelch (dBFS) solo per la fonia, se acceso.
    pub squelch: Option<f32>,
    /// Pulizia del segnale del gruppo del modo (spenta di base).
    pub clean: CleanConfig,
}

/// Il gruppo di modi: digitale (famiglia WSJT), fonia o altri.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Digital,
    Voice,
    Other,
}

fn group_on(g: &SdrGroupsOn, group: Group) -> bool {
    match group {
        Group::Digital => g.digital,
        Group::Voice => g.voice,
        Group::Other => g.other,
    }
}

/// La pulizia del segnale per un gruppo di modi: ogni parte vale solo se accesa e se il gruppo e' tra i suoi.
pub fn clean_for(group: Group, s: &SdrSettings) -> CleanConfig {
    let c = &s.clean;
    let nb = (c.nb.enabled && group_on(&c.nb.groups, group)).then_some(c.nb.level);
    let nr = (c.nr.enabled && group_on(&c.nr.groups, group)).then_some(c.nr.level);
    // il notch automatico mai sui modi digitali (toglierebbe i loro toni), anche se un file scritto a mano lo chiedesse
    let notch = (c.notch.enabled && group_on(&c.notch.groups, group) && !(c.notch.auto && group == Group::Digital)).then_some(if c.notch.auto {
        NotchMode::Auto { level: c.notch.level }
    } else {
        NotchMode::Manual { freq_hz: c.notch.freq_hz as f32, width_hz: c.notch.width_hz as f32 }
    });
    CleanConfig { nb, nr, notch }
}

/// I modi della famiglia WSJT: il decodificatore guarda tutta la finestra fino a 4 kHz e un AGC che cambia livello dentro il periodo non
/// gli piace, quindi di base guadagno fisso.
fn is_wsjt_family(mode: &str) -> bool {
    ["FT8", "FT4", "FT2", "JT", "Q65", "MSK", "FST4", "WSPR", "ECHO", "FREQCAL"].iter().any(|p| mode.starts_with(p))
}

/// L'AGC scelto, con i tempi delle impostazioni.
fn agc_of(agc: SdrAgc, s: &SdrSettings) -> AgcMode {
    match agc {
        SdrAgc::Off => AgcMode::Off { gain_db: s.digital_gain_db },
        SdrAgc::Slow => AgcMode::On { attack_ms: s.agc_times.slow.attack_ms, decay_ms: s.agc_times.slow.release_ms },
        SdrAgc::Fast => AgcMode::On { attack_ms: s.agc_times.fast.attack_ms, decay_ms: s.agc_times.fast.release_ms },
    }
}

/// Un gruppo di modi come lo usa il ricevitore.
fn group_plan(mode: Mode, g: &SdrModeGroup, s: &SdrSettings, group: Group) -> Plan {
    Plan { mode, passband: Passband { low_hz: g.low_hz as f32, high_hz: g.high_hz as f32 }, agc: agc_of(g.agc, s), squelch: None, clean: clean_for(group, s) }
}

/// Il modo di Aurora (quello dello stato della stazione) tradotto per il ricevitore, con AGC e banda del suo gruppo (`sdr.json`):
/// - modi digitali (FT8, FT4, JT65/JT9/JT4, Q65, MSK144, FST4/FST4W, WSPR): USB, di base 50-4000 Hz con AGC spento (guadagno fisso);
/// - fonia (USB, LSB, SSB, AM, FM): di base 200-2900 Hz con AGC lento; «SSB» e' LSB sotto i 10 MHz e USB sopra, come d'uso;
/// - gli altri modi (CW, PSK, RTTY, SSTV, fax...): USB, di base 50-4000 Hz con AGC lento;
/// - CW a banda stretta (se acceso nella pagina): USB con il filtro attorno alla nota scelta e il suo AGC;
/// - FM larga (se accesa, e se la frequenza di campionamento lo permette) al posto dell'FM stretta; «WFM» la chiede sempre;
/// - squelch (se acceso) solo sulla fonia: sui modi digitali toglierebbe i segnali sotto il rumore.
pub fn plan_for(aurora_mode: &str, dial_hz: u64, settings: &SdrSettings) -> Plan {
    let m = aurora_mode.trim().to_ascii_uppercase();
    let g = &settings.groups;
    let squelch = squelch_of(settings);
    let voice = |mode| Plan { squelch, ..group_plan(mode, &g.voice, settings, Group::Voice) };
    let wide_ok = sdr_rtl::wide_fm_supported(settings.sample_rate);
    match m.as_str() {
        "AM" => voice(Mode::Am),
        "FM" | "NFM" => voice(if settings.fm.wide && wide_ok { Mode::Wfm } else { Mode::Fm }),
        "WFM" | "FM-W" => voice(if wide_ok { Mode::Wfm } else { Mode::Fm }),
        "LSB" => voice(Mode::Lsb),
        "USB" => voice(Mode::Usb),
        "SSB" => voice(if dial_hz < 10_000_000 { Mode::Lsb } else { Mode::Usb }),
        "CW" | "CW-R" | "CWR" if settings.cw.enabled => {
            let c = &settings.cw;
            let half = c.width_hz as f32 / 2.0;
            Plan { mode: Mode::Usb, passband: Passband { low_hz: c.pitch_hz as f32 - half, high_hz: c.pitch_hz as f32 + half }, agc: agc_of(c.agc, settings), squelch: None, clean: clean_for(Group::Other, settings) }
        }
        _ if is_wsjt_family(&m) => group_plan(Mode::Usb, &g.digital, settings, Group::Digital),
        _ => group_plan(Mode::Usb, &g.other, settings, Group::Other),
    }
}

/// Ricorda cosa e' gia' stato chiesto al ricevitore e manda solo i cambi: lo stato della stazione arriva spesso e un cambio di frequenza
/// rifa' da capo i filtri, quindi ripeterlo a ogni stato toglierebbe l'audio al decodificatore.
#[derive(Debug, Default, Clone)]
pub struct Tuner {
    dial: Option<u64>,
    plan: Option<Plan>,
    /// L'ultimo modo di Aurora chiesto (per le registrazioni).
    pub mode: String,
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
            self.mode = mode.trim().to_string();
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
            if old.map(|o| o.squelch) != Some(plan.squelch) {
                out.push(RxCommand::Squelch(plan.squelch));
            }
            // la pulizia spenta e' quella con cui parte il ricevitore: si manda solo quando cambia
            if old.map_or(CleanConfig::default(), |o| o.clean) != plan.clean {
                out.push(RxCommand::Clean(plan.clean));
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

/// Il ricevitore aperto dalla scheda Audio, il suo numero (un ingresso vecchio chiuso dopo l'apertura di uno nuovo non deve fermare il nuovo)
/// e le uscite verso cascata e stato, che una riapertura riusa: l'ingresso aperto nella scheda Audio non cambia. Senza `handle` la ricezione
/// e' ferma in attesa di «Avvia».
struct Active {
    id: u64,
    handle: Option<RxHandle>,
    /// Piu' chiavette: le altre, aperte e pronte ma senza demodulare (numero di serie e ricevitore).
    others: Vec<(String, RxHandle)>,
    audio: AudioSink,
    status: StatusSink,
}

impl Active {
    /// Ferma tutti i ricevitori (quello in uso e gli altri).
    fn stop_all(&mut self) {
        if let Some(mut h) = self.handle.take() {
            h.stop();
        }
        for (_, mut h) in self.others.drain(..) {
            h.stop();
        }
    }
}

/// Lo stato di una delle chiavette accese insieme.
#[derive(Default, Clone)]
struct RxLite {
    state: SdrState,
    message: Option<String>,
    stats: Option<Arc<RxStats>>,
}

/// Da dove leggere frequenza e modo della stazione quando la sintonia non li ha ancora visti (il primo ricevitore dopo l'accensione).
pub type StationSource = Arc<dyn Fn() -> Option<(u64, String)> + Send + Sync>;
/// Il nome dell'uscita audio della trasmissione: l'ascolto in cuffia non la usa mai.
pub type TxOutputSource = Arc<dyn Fn() -> Option<String> + Send + Sync>;
/// Apre l'uscita dell'ascolto in cuffia (`None` = predefinita) con il volume dato: la vera (`cpal`) o una finta nelle prove.
pub type MonitorOpener = Box<dyn Fn(Option<&str>, Arc<AtomicU32>) -> Result<(Box<dyn tx_native::AudioSink>, String), String> + Send + Sync>;

/// L'ascolto in cuffia aperto: l'audio a 48 kHz portato alla frequenza dell'uscita (lineare: basta per ascoltare) e accodato, saltando i
/// blocchi se la coda supera [`MONITOR_MAX_LAG_S`].
struct MonitorOut {
    sink: Box<dyn tx_native::AudioSink>,
    name: String,
    rate: u32,
    started: bool,
    appended: u64,
    pos: f64,
    scratch: Vec<f32>,
}

impl MonitorOut {
    fn push(&mut self, input: &[f32]) -> Result<(), String> {
        if self.sink.has_failed() {
            return Err(format!("{}: l'uscita non risponde piu'", self.name));
        }
        let lag = self.appended.saturating_sub(self.sink.consumed().unwrap_or(self.appended));
        if self.started && lag as f64 > MONITOR_MAX_LAG_S * f64::from(self.rate) {
            return Ok(());
        }
        let step = f64::from(sdr_rtl::AUDIO_RATE) / f64::from(self.rate.max(1));
        self.scratch.clear();
        let n = input.len();
        while n > 0 && self.pos < n as f64 {
            let i = self.pos as usize;
            let frac = (self.pos - i as f64) as f32;
            let a = input[i];
            let b = input.get(i + 1).copied().unwrap_or(a);
            self.scratch.push(a + (b - a) * frac);
            self.pos += step;
        }
        self.pos -= n as f64;
        let block = std::mem::take(&mut self.scratch);
        let len = block.len() as u64;
        let r = if self.started && self.sink.is_playing() {
            self.sink.append(block)
        } else {
            self.appended = 0;
            self.started = true;
            self.sink.start(block)
        };
        self.appended += len;
        r.map_err(|e| e.to_string())
    }
}

/// L'ascolto in cuffia condiviso con il thread di ricezione (che ci scrive l'audio).
#[derive(Default)]
struct Monitor {
    out: Mutex<Option<MonitorOut>>,
    /// La trasmissione e' in corso: niente in cuffia (l'audio della chiavetta non deve finire nella radio).
    muted: AtomicBool,
    /// «Ricevo con l'SDR, trasmetto con la radio» con il silenzio in trasmissione: in TX cascata e decodificatore ricevono zeri.
    blank_tx: AtomicBool,
    error: Mutex<Option<String>>,
    /// La registrazione dell'audio (WAV) in corso.
    wav: Mutex<Option<sdr_rtl::record::WavWriter>>,
    /// Perche' l'ultima registrazione dell'audio si e' fermata da sola.
    wav_error: Mutex<Option<String>>,
}

impl Monitor {
    /// Vero se adesso l'audio dell'SDR va sostituito dal silenzio (trasmissione in corso con la radio).
    fn blanking(&self) -> bool {
        self.blank_tx.load(Ordering::Relaxed) && self.muted.load(Ordering::Relaxed)
    }

    /// La registrazione dell'audio, se c'e'; finita (limite o errore) si chiude e lo si dice.
    fn record(&self, samples: &[f32]) {
        let Ok(mut slot) = self.wav.try_lock() else { return };
        if let Some(w) = slot.as_mut()
            && !w.push(samples)
        {
            if let Some(e) = w.error() {
                *lock(&self.wav_error) = Some(e.to_string());
            }
            *slot = None;
        }
    }

    fn feed(&self, samples: &[f32]) {
        if self.muted.load(Ordering::Relaxed) {
            return;
        }
        let Ok(mut slot) = self.out.try_lock() else { return };
        if let Some(out) = slot.as_mut()
            && let Err(e) = out.push(samples)
        {
            tracing::warn!("ascolto in cuffia dell'SDR fermato: {e}");
            *slot = None;
            *lock(&self.error) = Some(e);
        }
    }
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
    /// La ricezione aspetta «Avvia» (all'avvio se «Avvia la ricezione all'apertura» e' spento, o fermata dalla pagina).
    held: AtomicBool,
    /// Un elenco delle chiavette in corso e quando e' stato fatto l'ultimo.
    scanning: Arc<AtomicBool>,
    last_scan: Mutex<Option<Instant>>,
    /// La sintonia (thread `sdr-tune`) parte con il primo ricevitore: chi non accende l'SDR non la paga.
    events: Mutex<Option<broadcast::Sender<Event>>>,
    following: AtomicBool,
    station_source: Mutex<Option<StationSource>>,
    tx_output: Mutex<Option<TxOutputSource>>,
    monitor: Arc<Monitor>,
    monitor_opener: MonitorOpener,
    /// Gli ultimi errori e avvisi del ricevitore.
    errors: Mutex<VecDeque<SdrErrorEntry>>,
    /// Thread avviati da questo gestore (elenco e sintonia): servono alle prove («spento = nessun thread»).
    threads: AtomicUsize,
    /// Chi decide la frequenza adesso e la memoria in uso.
    tuning: Mutex<SdrTuning>,
    memory: Mutex<Option<usize>>,
    /// Piu' chiavette: la chiavetta in uso (numero di serie) e lo stato di ognuna.
    current_serial: Mutex<Option<String>>,
    receivers: Mutex<BTreeMap<String, RxLite>>,
    /// La scansione tra le memorie (thread `sdr-scanner`).
    scan: Mutex<Option<tools::ScanRun>>,
    scan_on_signal: AtomicBool,
    /// La registrazione dell'IQ in corso e l'ultimo errore di una registrazione.
    rec_iq: Mutex<Option<tools::RecIq>>,
    rec_error: Mutex<Option<String>>,
    /// La registrazione in riascolto.
    playback: Mutex<Option<String>>,
    /// La cartella dei dati (registrazioni di base); `None` nelle prove senza file.
    data_dir: Mutex<Option<PathBuf>>,
}

/// L'uscita vera dell'ascolto in cuffia: lo stesso tipo di uscita della trasmissione (`tx_native::CpalSink`), su entrambi i canali.
fn cpal_monitor(device: Option<&str>, gain: Arc<AtomicU32>) -> Result<(Box<dyn tx_native::AudioSink>, String), String> {
    let sink = tx_native::audio::CpalSink::open_with(device, gain, Arc::new(AtomicU8::new(tx_native::audio::OutputChannel::Both.code()))).map_err(|e| e.to_string())?;
    let name = sink.device_name().to_string();
    Ok((Box::new(sink), name))
}

impl SdrManager {
    pub fn new(settings: SdrSettings, factory: FactoryMaker, lister: DeviceLister) -> Arc<SdrManager> {
        SdrManager::with_monitor(settings, factory, lister, Box::new(cpal_monitor))
    }

    /// Come `new`, con chi apre l'uscita dell'ascolto in cuffia (nelle prove una finta).
    pub fn with_monitor(settings: SdrSettings, factory: FactoryMaker, lister: DeviceLister, monitor_opener: MonitorOpener) -> Arc<SdrManager> {
        let held = !settings.autostart;
        let manager = Arc::new(SdrManager {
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
            held: AtomicBool::new(held),
            scanning: Arc::new(AtomicBool::new(false)),
            last_scan: Mutex::new(None),
            events: Mutex::new(None),
            following: AtomicBool::new(false),
            station_source: Mutex::new(None),
            tx_output: Mutex::new(None),
            monitor: Arc::new(Monitor::default()),
            monitor_opener,
            errors: Mutex::new(VecDeque::new()),
            threads: AtomicUsize::new(0),
            tuning: Mutex::new(SdrTuning::Station),
            memory: Mutex::new(None),
            current_serial: Mutex::new(None),
            receivers: Mutex::new(BTreeMap::new()),
            scan: Mutex::new(None),
            scan_on_signal: AtomicBool::new(false),
            rec_iq: Mutex::new(None),
            rec_error: Mutex::new(None),
            playback: Mutex::new(None),
            data_dir: Mutex::new(None),
        });
        let split = manager.current_settings().rx_split;
        manager.monitor.blank_tx.store(split.enabled && split.mute_tx, Ordering::Relaxed);
        manager
    }

    /// Il gestore con la chiavetta vera e le impostazioni di `data_dir/sdr.json` (scritto con i valori di base se manca). Non tocca l'USB e
    /// non avvia thread: con l'SDR spento resta cosi'.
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
            Box::new(|s: &SdrSettings| {
                if s.rtl_tcp.enabled {
                    Box::new(sdr_rtl::tcp::RtlTcpFactory { target: tcp_target(s) }) as Box<dyn SourceFactory>
                } else {
                    Box::new(sdr_rtl::rtl::RtlFactory { selector: selector_of(s) }) as Box<dyn SourceFactory>
                }
            }),
            Box::new(sdr_rtl::rtl::list_devices),
        );
        manager.save_to(path);
        *lock(&manager.data_dir) = Some(data_dir.to_path_buf());
        manager
    }

    /// Da qui in poi le impostazioni cambiate si salvano in `path`.
    pub fn save_to(&self, path: PathBuf) {
        *lock(&self.file) = Some(path);
    }

    pub fn current_settings(&self) -> SdrSettings {
        lock(&self.settings).clone()
    }

    /// L'interruttore generale (spento di fabbrica).
    pub fn enabled(&self) -> bool {
        lock(&self.settings).enabled
    }

    /// Quanti thread ha avviato finora (elenco e sintonia).
    pub fn threads_started(&self) -> usize {
        self.threads.load(Ordering::Relaxed)
    }

    /// Da dove leggere frequenza e modo della stazione quando non sono ancora arrivati.
    pub fn set_station_source(&self, source: StationSource) {
        *lock(&self.station_source) = Some(source);
    }

    /// Da dove leggere il nome dell'uscita della trasmissione (l'ascolto in cuffia non la usa).
    pub fn set_tx_output_source(&self, source: TxOutputSource) {
        *lock(&self.tx_output) = Some(source);
    }

    fn push_error(&self, message: String) {
        let mut e = lock(&self.errors);
        if e.back().is_some_and(|last| last.message == message) {
            return;
        }
        if e.len() >= ERRORS_KEPT {
            e.pop_front();
        }
        e.push_back(SdrErrorEntry { at_ms: now_ms(), message });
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
        *lock(&self.last_scan) = Some(Instant::now());
    }

    /// Rifa' l'elenco in un thread che finisce subito, se l'SDR e' acceso e l'ultimo elenco ha piu' di qualche secondo. Lo chiamano solo
    /// la pagina SDR (stato), l'elenco degli ingressi e «Aggiorna elenco»: senza nessuno che guarda non si cerca nulla.
    pub fn refresh_devices(self: &Arc<Self>) {
        if !self.enabled() {
            return;
        }
        if lock(&self.last_scan).is_some_and(|t| t.elapsed() < DEVICE_SCAN_EVERY) {
            return;
        }
        if self.scanning.swap(true, Ordering::SeqCst) {
            return;
        }
        let me = Arc::clone(self);
        self.threads.fetch_add(1, Ordering::Relaxed);
        let spawned = std::thread::Builder::new().name("sdr-scan".into()).spawn(move || {
            me.scan_once();
            me.scanning.store(false, Ordering::SeqCst);
        });
        if let Err(e) = spawned {
            self.scanning.store(false, Ordering::SeqCst);
            tracing::warn!("elenco delle chiavette SDR non avviato: {e}");
        }
    }

    /// I nomi degli ingressi RTL-SDR da mostrare: uno per chiavetta collegata (con il nome dato nella pagina, se c'e'), nessuno se non ce
    /// ne sono o se l'SDR e' spento.
    pub fn input_names(self: &Arc<Self>) -> Vec<String> {
        if !self.enabled() {
            return Vec::new();
        }
        let settings = self.current_settings();
        if settings.rtl_tcp.enabled {
            // un server in rete: niente ricerca USB, l'ingresso c'e' sempre (la connessione si prova all'apertura)
            return vec![input_name(&tcp_target(&settings).label())];
        }
        self.refresh_devices();
        lock(&self.devices).iter().map(|d| input_name(settings.name_of(d.serial.as_deref()).unwrap_or(&d.name))).collect()
    }

    /// Segue lo stato della stazione (frequenza e modo scelti in Aurora) e ne fa la sintonia del ricevitore. Il thread parte solo con il primo
    /// ricevitore (`ensure_following`): qui si ricorda soltanto da dove ascoltare.
    pub fn follow(self: &Arc<Self>, events: &broadcast::Sender<Event>) {
        *lock(&self.events) = Some(events.clone());
    }

    /// Avvia la sintonia (una volta sola): thread proprio, non tocca il runtime.
    fn ensure_following(self: &Arc<Self>) {
        let Some(events) = lock(&self.events).clone() else { return };
        if self.following.swap(true, Ordering::SeqCst) {
            return;
        }
        let mut rx = events.subscribe();
        let weak: Weak<SdrManager> = Arc::downgrade(self);
        self.threads.fetch_add(1, Ordering::Relaxed);
        let spawned = std::thread::Builder::new().name("sdr-tune".into()).spawn(move || {
            loop {
                match rx.blocking_recv() {
                    Ok(Event::Status(s)) => match weak.upgrade() {
                        Some(m) => {
                            m.on_status(s.dial_hz, &s.mode, s.transmitting);
                        }
                        None => break,
                    },
                    Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
        });
        if let Err(e) = spawned {
            self.following.store(false, Ordering::SeqCst);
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
        match lock(&self.active).as_ref().and_then(|a| a.handle.as_ref()) {
            Some(h) => {
                for c in cmds {
                    h.send(c.clone());
                }
                true
            }
            None => false,
        }
    }

    /// Lo stato della stazione con la trasmissione: in trasmissione l'ascolto in cuffia tace; con «Ricevo con l'SDR, trasmetto con la
    /// radio» la sintonia dell'SDR resta ferma (la frequenza mostrata in TX puo' essere quella di trasmissione) e riparte a fine TX. Durante
    /// la trasmissione la scansione si ferma.
    pub fn on_status(&self, dial_hz: u64, mode: &str, transmitting: bool) -> Vec<RxCommand> {
        self.monitor.muted.store(transmitting, Ordering::Relaxed);
        if transmitting && lock(&self.scan).is_some() {
            self.stop_scan_quiet();
        }
        if transmitting && self.current_settings().rx_split.enabled {
            self.remember_station(dial_hz, mode);
            return Vec::new();
        }
        self.on_station(dial_hz, mode)
    }

    fn remember_station(&self, dial_hz: u64, mode: &str) {
        let mut st = lock(&self.station);
        if dial_hz > 0 {
            st.0 = dial_hz;
        }
        if !mode.trim().is_empty() {
            st.1 = mode.to_string();
        }
    }

    /// La stazione e' su `dial_hz` in `mode`: si manda al ricevitore solo cio' che cambia. Ritorna i comandi mandati. Se la frequenza
    /// la decide altro (una memoria, la scansione, il riascolto, la taratura) la stazione si ricorda soltanto.
    pub fn on_station(&self, dial_hz: u64, mode: &str) -> Vec<RxCommand> {
        self.remember_station(dial_hz, mode);
        if *lock(&self.tuning) != SdrTuning::Station {
            return Vec::new();
        }
        let settings = self.current_settings();
        let dial = sdr_dial(&settings, dial_hz);
        if dial > 0 {
            self.switch_receiver(&settings, dial);
        }
        let cmds = lock(&self.tuner).update(dial, mode, &settings);
        if !cmds.is_empty() {
            self.send(&cmds);
        }
        cmds
    }

    /// Torna a seguire la stazione (dopo una memoria, la scansione, il riascolto o la taratura): la sintonia riparte da capo.
    fn follow_station(&self) {
        *lock(&self.tuning) = SdrTuning::Station;
        *lock(&self.memory) = None;
        *lock(&self.tuner) = Tuner::default();
        let (dial, mode) = lock(&self.station).clone();
        let mode = if mode.is_empty() { "FT8".to_string() } else { mode };
        self.on_station(dial, &mode);
    }

    /// Porta l'SDR su una frequenza e un modo decisi da altro (memoria, scansione, taratura), senza toccare la stazione ne' la radio.
    fn tune_to(&self, kind: SdrTuning, dial_hz: u64, mode: &str) {
        *lock(&self.tuning) = kind;
        let settings = self.current_settings();
        self.switch_receiver(&settings, dial_hz);
        let mut t = lock(&self.tuner);
        *t = Tuner::default();
        let cmds = t.update(dial_hz, mode, &settings);
        drop(t);
        self.send(&cmds);
    }

    /// Piu' chiavette: se la banda di `dial_hz` e' assegnata a un'altra chiavetta, quella diventa la chiavetta in uso (era gia' aperta e
    /// pronta) e la sintonia riparte da capo su di lei. Vero se ha cambiato.
    fn switch_receiver(&self, settings: &SdrSettings, dial_hz: u64) -> bool {
        let Some(wanted) = assigned_serial(settings, dial_hz) else { return false };
        if lock(&self.current_serial).as_deref() == Some(wanted.as_str()) {
            return false;
        }
        // una registrazione dell'IQ vale per una chiavetta e un centro: si chiude
        if lock(&self.rec_iq).is_some() {
            self.stop_iq();
        }
        let mut current = lock(&self.current_serial);
        let mut slot = lock(&self.active);
        let Some(a) = slot.as_mut() else { return false };
        let Some(idx) = a.others.iter().position(|(s, _)| *s == wanted) else { return false };
        let (_, next) = a.others.remove(idx);
        next.send(RxCommand::Process(true));
        let stats = next.stats();
        if let Some(old) = a.handle.replace(next) {
            old.send(RxCommand::Process(false));
            a.others.push((current.clone().unwrap_or_default(), old));
        }
        *current = Some(wanted.clone());
        drop(slot);
        drop(current);
        *lock(&self.stats) = Some(stats);
        *lock(&self.tuner) = Tuner::default();
        // lo stato mostrato diventa quello della chiavetta nuova
        if let Some(r) = lock(&self.receivers).get(&wanted) {
            let mut st = lock(&self.status);
            st.state = r.state;
            st.message = r.message.clone();
        }
        tracing::info!("piu' chiavette: in uso quella della banda di {dial_hz} Hz");
        true
    }

    /// Le impostazioni del ricevitore per l'apertura (chiavetta da `sdr.json`, sintonia dall'ultimo stato della stazione) e la sintonia che
    /// le ricorda. Non cambia nulla.
    fn config_for(&self, settings: &SdrSettings) -> (RxConfig, Tuner) {
        let (mut dial, mut mode) = lock(&self.station).clone();
        if dial == 0 || mode.is_empty() {
            let source = lock(&self.station_source).clone();
            if let Some((d, m)) = source.and_then(|f| f()) {
                if dial == 0 {
                    dial = d;
                }
                if mode.is_empty() {
                    mode = m;
                }
            }
        }
        let mode = if mode.is_empty() { "FT8".to_string() } else { mode };
        let dial = sdr_dial(settings, dial);
        let mut cfg = RxConfig {
            gain: gain_of(settings),
            ppm: settings.ppm,
            bias_tee: settings.bias_tee,
            offset_hz: settings.offset_hz,
            sample_rate: settings.sample_rate,
            direct: direct_of(settings),
            deemphasis_us: settings.fm.deemphasis_us as f32,
            ..RxConfig::default()
        };
        if dial > 0 {
            cfg.dial_hz = dial;
        }
        let plan = plan_for(&mode, cfg.dial_hz, settings);
        cfg.mode = plan.mode;
        cfg.passband = plan.passband;
        cfg.agc = plan.agc;
        cfg.squelch_db = plan.squelch;
        cfg.clean = plan.clean;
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
        match s {
            RxStatus::Retrying(e) => self.push_error(e.to_string()),
            RxStatus::Failed(m) | RxStatus::Warning(m) => self.push_error(m.clone()),
            _ => {}
        }
        apply_rx_status(&mut lock(&self.status), s);
    }

    /// Avvia il ricevitore sull'uscita data (con piu' chiavette: tutte, quella della banda in uso demodula e le altre restano pronte).
    /// Errore se la catena non accetta le impostazioni.
    fn start_rx(self: &Arc<Self>, audio: &AudioSink, status: &StatusSink) -> Result<(RxHandle, Vec<(String, RxHandle)>), String> {
        let settings = self.current_settings();
        let cfg = self.rx_config(&settings);
        lock(&self.receivers).clear();
        if !settings.multi.enabled {
            *lock(&self.current_serial) = None;
            let handle = sdr_rtl::start((self.factory)(&settings), cfg, Arc::clone(audio), Arc::clone(status))?;
            *lock(&self.stats) = Some(handle.stats());
            self.open_monitor(&settings);
            return Ok((handle, Vec::new()));
        }
        let current = assigned_serial(&settings, cfg.dial_hz).or_else(|| settings.multi.assignments.first().map(|a| a.serial.clone())).unwrap_or_default();
        *lock(&self.current_serial) = Some(current.clone());
        let mut main = None;
        let mut others = Vec::new();
        for a in &settings.multi.assignments {
            let one = SdrSettings { serial: Some(a.serial.clone()), ..settings.clone() };
            let serial = a.serial.clone();
            let weak = Arc::downgrade(self);
            let main_status = Arc::clone(status);
            let sink: StatusSink = Arc::new(move |s: &RxStatus| {
                if let Some(m) = weak.upgrade() {
                    m.set_receiver_status(&serial, s);
                    if lock(&m.current_serial).as_deref() == Some(serial.as_str()) {
                        main_status(s);
                    }
                }
            });
            let is_current = a.serial == current;
            let h = match sdr_rtl::start((self.factory)(&one), RxConfig { process: is_current, ..cfg.clone() }, Arc::clone(audio), sink) {
                Ok(h) => h,
                Err(e) => {
                    // le chiavette gia' avviate si fermano con l'errore
                    for (_, mut h) in others {
                        RxHandle::stop(&mut h);
                    }
                    if let Some(mut h) = main {
                        RxHandle::stop(&mut h);
                    }
                    return Err(e);
                }
            };
            lock(&self.receivers).insert(a.serial.clone(), RxLite { state: SdrState::Opening, message: None, stats: Some(h.stats()) });
            if is_current {
                main = Some(h);
            } else {
                others.push((a.serial.clone(), h));
            }
        }
        let main = main.ok_or_else(|| "nessuna chiavetta assegnata".to_string())?;
        *lock(&self.stats) = Some(main.stats());
        self.open_monitor(&settings);
        Ok((main, others))
    }

    /// Lo stato di una delle chiavette accese insieme.
    fn set_receiver_status(&self, serial: &str, s: &RxStatus) {
        let mut all = lock(&self.receivers);
        let r = all.entry(serial.to_string()).or_default();
        let mut tmp = SdrStatus { state: r.state, message: r.message.clone(), ..SdrStatus::default() };
        apply_rx_status(&mut tmp, s);
        r.state = tmp.state;
        r.message = tmp.message;
    }

    /// Apre l'ingresso: l'audio va alla cascata, al livello e al decodificatore (`tap`) come quello del TCI. Ritorna subito anche senza
    /// chiavetta: il ricevitore riprova da solo e lo stato dice «nessuna chiavetta». Con l'SDR spento non si apre; con la ricezione in attesa
    /// di «Avvia» l'ingresso c'e' ma il ricevitore parte solo dopo.
    pub fn open(self: &Arc<Self>, name: &str, rows: broadcast::Sender<SpectrumRow>, events: broadcast::Sender<Event>, tap: audio_spectrum::queue::AudioSender) -> Result<Box<dyn InputStream>, String> {
        if !self.enabled() {
            return Err(DISABLED_MESSAGE.to_string());
        }
        // un ricevitore gia' aperto lascia la chiavetta prima che la riapra il nuovo
        self.stop_active(None);
        self.ensure_following();
        let (feed, sink) = audio_spectrum::run_tci_feed(rows, events, Some(tap));
        // l'audio va anche in cuffia, se l'ascolto e' acceso (il passaggio sopravvive alle riaperture)
        let monitor = Arc::clone(&self.monitor);
        let silence: Mutex<Vec<f32>> = Mutex::new(Vec::new());
        let audio: AudioSink = Arc::new(move |samples: &[f32], rate: u32| {
            if monitor.blanking() {
                // in trasmissione con la radio: stessa durata, solo silenzio (la cascata e il decodificatore non perdono il tempo)
                let mut z = lock(&silence);
                z.clear();
                z.resize(samples.len(), 0.0);
                sink(&z, rate);
                monitor.record(&z);
                return;
            }
            sink(samples, rate);
            monitor.record(samples);
            monitor.feed(samples);
        });
        let weak: Weak<SdrManager> = Arc::downgrade(self);
        let status: StatusSink = Arc::new(move |s: &RxStatus| {
            if let Some(m) = weak.upgrade() {
                m.set_rx_status(s);
            }
        });
        let (handle, others) = if self.held.load(Ordering::SeqCst) {
            lock(&self.status).state = SdrState::Held;
            (None, Vec::new())
        } else {
            let (h, o) = self.start_rx(&audio, &status)?;
            (Some(h), o)
        };
        let id = {
            let mut n = lock(&self.next_id);
            *n += 1;
            *n
        };
        *lock(&self.active) = Some(Active { id, handle, others, audio, status });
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
            self.stop_scan_quiet();
            self.stop_recordings();
            a.stop_all();
            *lock(&self.stats) = None;
            lock(&self.receivers).clear();
            self.close_monitor();
            apply_rx_status(&mut lock(&self.status), &RxStatus::Stopped);
            if lock(&self.playback).take().is_some() || *lock(&self.tuning) != SdrTuning::Station {
                *lock(&self.tuning) = SdrTuning::Station;
                *lock(&self.memory) = None;
            }
        }
    }

    /// Ferma la ricezione ma tiene l'ingresso aperto (in attesa di «Avvia»). Vero se c'era un ricevitore acceso.
    fn pause(&self) -> bool {
        self.stop_scan_quiet();
        self.stop_recordings();
        let (handle, others) = match lock(&self.active).as_mut() {
            Some(a) => (a.handle.take(), std::mem::take(&mut a.others)),
            None => (None, Vec::new()),
        };
        for (_, mut h) in others {
            h.stop();
        }
        lock(&self.receivers).clear();
        let Some(mut h) = handle else { return false };
        h.stop();
        *lock(&self.stats) = None;
        self.close_monitor();
        if lock(&self.playback).take().is_some() {
            *lock(&self.tuning) = SdrTuning::Station;
        }
        true
    }

    /// Avvia (`true`) o ferma (`false`) la ricezione dell'ingresso aperto, senza toccare le impostazioni.
    pub fn set_running(self: &Arc<Self>, run: bool) {
        self.held.store(!run, Ordering::SeqCst);
        if !run {
            self.pause();
            if self.enabled() {
                let mut st = lock(&self.status);
                st.state = SdrState::Held;
                st.branch = None;
            }
            return;
        }
        if !self.enabled() {
            return;
        }
        let mut slot = lock(&self.active);
        if let Some(a) = slot.as_mut()
            && a.handle.is_none()
        {
            let (audio, status) = (Arc::clone(&a.audio), Arc::clone(&a.status));
            match self.start_rx(&audio, &status) {
                Ok((h, o)) => {
                    a.handle = Some(h);
                    a.others = o;
                }
                Err(e) => {
                    self.push_error(e.clone());
                    apply_rx_status(&mut lock(&self.status), &RxStatus::Failed(e));
                }
            }
        } else if slot.is_none() {
            // nessun ingresso RTL-SDR aperto: la ricezione parte quando lo si sceglie nella scheda Audio
            lock(&self.status).state = SdrState::Off;
        }
    }

    /// Riapre il ricevitore acceso con le impostazioni di adesso (altra chiavetta, altro spostamento), sulla stessa uscita: l'ingresso scelto
    /// nella scheda Audio resta aperto. Vero se c'era un ricevitore da riaprire.
    fn reopen(self: &Arc<Self>) -> bool {
        self.stop_scan_quiet();
        self.stop_recordings();
        let mut slot = lock(&self.active);
        let Some(a) = slot.as_mut() else {
            return false;
        };
        if a.handle.is_none() {
            return false;
        }
        a.stop_all();
        *lock(&self.stats) = None;
        if lock(&self.playback).take().is_some() {
            *lock(&self.tuning) = SdrTuning::Station;
        }
        let (audio, status) = (Arc::clone(&a.audio), Arc::clone(&a.status));
        match self.start_rx(&audio, &status) {
            Ok((handle, others)) => {
                a.handle = Some(handle);
                a.others = others;
                tracing::info!("ricevitore RTL-SDR riaperto con le impostazioni nuove");
            }
            Err(e) => {
                tracing::warn!("ricevitore RTL-SDR non riaperto: {e}");
                self.push_error(e.clone());
                apply_rx_status(&mut lock(&self.status), &RxStatus::Failed(e));
            }
        }
        true
    }

    /// Apre l'ascolto in cuffia se acceso (mai sull'uscita della trasmissione); lo chiude se spento.
    fn open_monitor(&self, settings: &SdrSettings) {
        self.close_monitor();
        let m = &settings.monitor;
        if !m.enabled {
            return;
        }
        let tx = lock(&self.tx_output).clone().and_then(|f| f());
        let wanted = m.device.as_deref();
        let same_as_tx = |name: &str| tx.as_deref().is_some_and(|t| t.trim().eq_ignore_ascii_case(name.trim()));
        if wanted.is_some_and(same_as_tx) {
            *lock(&self.monitor.error) = Some("l'uscita scelta e' quella della trasmissione: per l'ascolto serve un'altra uscita".into());
            return;
        }
        let gain = Arc::new(AtomicU32::new(m.level.clamp(0.0, 1.0).to_bits()));
        match (self.monitor_opener)(wanted, gain) {
            Ok((_, name)) if same_as_tx(&name) => {
                *lock(&self.monitor.error) = Some("l'uscita predefinita e' quella della trasmissione: scegli un'altra uscita per l'ascolto".into());
            }
            Ok((sink, name)) => {
                let rate = sink.sample_rate();
                *lock(&self.monitor.out) = Some(MonitorOut { sink, name, rate, started: false, appended: 0, pos: 0.0, scratch: Vec::new() });
            }
            Err(e) => {
                tracing::warn!("ascolto in cuffia dell'SDR non aperto: {e}");
                *lock(&self.monitor.error) = Some(e);
            }
        }
    }

    fn close_monitor(&self) {
        if let Some(mut out) = lock(&self.monitor.out).take() {
            out.sink.stop();
        }
        *lock(&self.monitor.error) = None;
    }

    /// Salva e applica le impostazioni nuove. Guadagno, ppm e bias-T vanno alla chiavetta, AGC, bande, squelch e de-enfasi alla catena;
    /// spostamento, chiavetta e campionamento cambiati riaprono la ricezione; l'interruttore spento ferma tutto.
    pub fn apply_settings(self: &Arc<Self>, new: SdrSettings) -> Result<SdrApplied, String> {
        let new = new.normalized();
        new.validate().map_err(|field| format!("valore non valido: {field}"))?;
        let old = self.current_settings();
        if let Some(path) = lock(&self.file).clone() {
            save_settings(&new, &path).map_err(|e| format!("{SETTINGS_FILE} non scritto: {e}"))?;
        }
        *lock(&self.settings) = new.clone();
        self.monitor.blank_tx.store(new.rx_split.enabled && new.rx_split.mute_tx, Ordering::Relaxed);
        if !new.enabled {
            // spento: il ricevitore si ferma, la scheda Audio vede l'ingresso perso e lo chiude
            if old.enabled {
                self.pause();
                *lock(&self.devices) = Vec::new();
                *lock(&self.last_scan) = None;
                lock(&self.status).state = SdrState::Disabled;
                tracing::info!("SDR spento dalle Impostazioni");
            }
            return Ok(SdrApplied::default());
        }
        if !old.enabled {
            tracing::info!("SDR acceso dalle Impostazioni");
            self.held.store(!new.autostart, Ordering::SeqCst);
            lock(&self.status).state = SdrState::Off;
            self.refresh_devices();
            return Ok(SdrApplied::default());
        }
        if old.offset_hz != new.offset_hz || old.serial != new.serial || old.sample_rate != new.sample_rate || old.direct_sampling != new.direct_sampling || old.rtl_tcp != new.rtl_tcp || old.multi != new.multi {
            let reopened = self.reopen();
            return Ok(SdrApplied { live: false, reopened });
        }
        if old.rx_split != new.rx_split {
            // l'SDR torna a seguire la radio (con lo spostamento nuovo): memorie e scansione si fermano
            if new.rx_split.enabled {
                self.stop_scan_quiet();
            }
            if *lock(&self.tuning) != SdrTuning::Playback {
                self.follow_station();
            }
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
        if old.fm.deemphasis_us != new.fm.deemphasis_us {
            cmds.push(RxCommand::Deemphasis(new.fm.deemphasis_us as f32));
        }
        // AGC, bande, squelch, CW, FM larga e guadagno fisso: si ricalcola il piano del modo in uso, la sintonia manda solo cio' che cambia
        let mode = lock(&self.station).1.clone();
        if !mode.is_empty() {
            cmds.extend(lock(&self.tuner).update(0, &mode, &new));
        }
        let live = !cmds.is_empty() && self.send(&cmds);
        if old.monitor != new.monitor && lock(&self.active).as_ref().is_some_and(|a| a.handle.is_some()) {
            self.open_monitor(&new);
        }
        Ok(SdrApplied { live, reopened: false })
    }

    /// La sezione SDR dei rapporti: niente nomi dati alle chiavette (potrebbero contenere un nominativo) ne' uscite audio scelte.
    pub fn diagnostics_value(&self) -> Value {
        let st = self.status_now();
        let mut settings = serde_json::to_value(self.current_settings()).unwrap_or(Value::Null);
        if let Some(obj) = settings.as_object_mut() {
            let names = obj.get("names").and_then(Value::as_object).map_or(0, |n| n.len());
            obj.insert("names".into(), json!(format!("{names} nomi dati (non inclusi)")));
            // niente cartelle (hanno il nome dell'utente), indirizzi di rete o nomi delle memorie (possono avere un nominativo)
            if let Some(r) = obj.get_mut("recording").and_then(Value::as_object_mut)
                && r.get("folder").is_some_and(|f| !f.is_null())
            {
                r.insert("folder".into(), json!("(scelta)"));
            }
            if let Some(t) = obj.get_mut("rtl_tcp").and_then(Value::as_object_mut) {
                for k in ["host", "name"] {
                    if t.get(k).and_then(Value::as_str).is_some_and(|v| !v.is_empty()) {
                        t.insert(k.into(), json!("(dato)"));
                    }
                }
            }
            let mems = obj.get("memories").and_then(Value::as_array).map_or(0, Vec::len);
            obj.insert("memories".into(), json!(format!("{mems} memorie (non incluse)")));
            if let Some(m) = obj.get_mut("monitor").and_then(Value::as_object_mut)
                && m.get("device").is_some_and(|d| !d.is_null())
            {
                m.insert("device".into(), json!("(scelta)"));
            }
        }
        json!({
            "driver": sdr_rtl::DRIVER,
            "os": std::env::consts::OS,
            "state": st.state,
            "device": st.device,
            "branch": st.branch,
            "dial_hz": st.dial_hz,
            "mode": st.mode,
            "sample_rate": st.sample_rate,
            "dongles": st.dongles.iter().map(|d| json!({ "name": d.name, "serial": d.serial.is_some() })).collect::<Vec<_>>(),
            "level_dbfs": st.level_dbfs,
            "clipped": st.clipped,
            "overload": st.overload,
            "cpu_pct": st.cpu_pct,
            "dropped": st.dropped,
            "samples": st.samples,
            "message": st.message,
            "errors": st.errors,
            "monitor": st.monitor.is_some(),
            "monitor_error": st.monitor_error,
            "threads_started": self.threads_started(),
            "settings": settings,
        })
    }

    /// Lo stato (senza far partire l'elenco delle chiavette).
    pub fn status(&self) -> SdrStatus {
        self.status_now()
    }

    /// Lo stato senza far partire l'elenco delle chiavette.
    fn status_now(&self) -> SdrStatus {
        let settings = self.current_settings();
        let mut st = lock(&self.status).clone();
        st.enabled = settings.enabled;
        st.driver = sdr_rtl::DRIVER.to_string();
        st.sample_rate = settings.sample_rate;
        st.errors = lock(&self.errors).iter().cloned().collect();
        if !settings.enabled {
            st.state = SdrState::Disabled;
            return st;
        }
        let held = lock(&self.active).as_ref().is_some_and(|a| a.handle.is_none());
        if held {
            st.state = SdrState::Held;
            st.branch = None;
        } else if st.state == SdrState::Disabled {
            st.state = SdrState::Off;
        }
        st.devices = lock(&self.devices).iter().map(|d| input_name(settings.name_of(d.serial.as_deref()).unwrap_or(&d.name))).collect();
        st.dongles = lock(&self.devices)
            .iter()
            .map(|d| SdrDongle { index: d.index, name: d.name.clone(), serial: d.serial.clone(), label: settings.name_of(d.serial.as_deref()).map(str::to_string) })
            .collect();
        if let Some(stats) = lock(&self.stats).as_ref() {
            st.samples = stats.samples();
            st.dropped = stats.dropped();
            if st.state == SdrState::Connected {
                if let Some((db, clip)) = stats.level() {
                    st.level_dbfs = Some(db);
                    st.clipped = Some(clip);
                    st.overload = level_hint(db, clip) == "high";
                }
                st.cpu_pct = stats.load().map(|l| l * 100.0);
            }
        }
        st.monitor = lock(&self.monitor.out).as_ref().map(|m| m.name.clone());
        st.monitor_error = lock(&self.monitor.error).clone();
        if let Some(stats) = lock(&self.stats).as_ref()
            && st.state == SdrState::Connected
        {
            st.channel_dbfs = stats.channel_dbfs();
            st.rate_in = stats.rate_in();
        }
        let current = lock(&self.current_serial).clone();
        st.receivers = settings
            .multi
            .assignments
            .iter()
            .filter(|_| settings.multi.enabled)
            .map(|a| {
                let r = lock(&self.receivers).get(&a.serial).cloned().unwrap_or_default();
                let running = r.state == SdrState::Connected;
                SdrReceiver {
                    serial: a.serial.clone(),
                    label: settings.name_of(Some(&a.serial)).map(str::to_string),
                    bands: a.bands.clone(),
                    state: if r.stats.is_some() { r.state } else { SdrState::Off },
                    current: current.as_deref() == Some(a.serial.as_str()),
                    level_dbfs: r.stats.as_ref().filter(|_| running).and_then(|x| x.level()).map(|l| l.0),
                    cpu_pct: r.stats.as_ref().filter(|_| running).and_then(|x| x.load()).map(|l| l * 100.0),
                    message: r.message,
                }
            })
            .collect();
        st.tuning = *lock(&self.tuning);
        st.memory = *lock(&self.memory);
        st.scan_on_signal = self.scan_on_signal.load(Ordering::Relaxed);
        st.recording = self.recording_status();
        st.recording_error = lock(&self.rec_error).clone().or_else(|| lock(&self.monitor.wav_error).clone());
        st.playback = lock(&self.playback).clone();
        st.rx_split = settings.rx_split.enabled;
        st.tx_muted = self.monitor.blanking();
        st.network = settings.rtl_tcp.enabled;
        st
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
        let status = self.status_now();
        // 1. trovata (con il ricevitore acceso e collegato vale anche se l'elenco non la mostra ancora)
        let connected = stats.is_some() && status.state == SdrState::Connected;
        // un server rtl_tcp non sta nell'elenco USB: «trovata» vale se e' impostato, «si apre» dice se risponde
        let network = settings.rtl_tcp.enabled;
        if devices.is_empty() && !connected && !network {
            r.found = SdrCheck::Failed;
            r.message = Some(SdrError::NotFound.to_string());
            return r;
        }
        if let Some(want) = settings.serial.as_deref()
            && !connected
            && !network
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

/// `SdrControl` vuole `&self`: le chiamate che possono avviare thread passano dall'`Arc` del gestore.
pub struct SdrHandle(pub Arc<SdrManager>);

impl SdrControl for SdrHandle {
    fn status(&self) -> SdrStatus {
        // la pagina che guarda lo stato tiene aggiornato l'elenco delle chiavette (solo con l'SDR acceso)
        self.0.refresh_devices();
        self.0.status_now()
    }

    fn settings(&self) -> SdrSettings {
        self.0.current_settings()
    }

    fn set_settings(&self, settings: SdrSettings) -> Result<SdrApplied, String> {
        self.0.apply_settings(settings)
    }

    fn test(&self) -> SdrTestReport {
        if !self.0.enabled() {
            let mut r = empty_report();
            r.message = Some(DISABLED_MESSAGE.to_string());
            return r;
        }
        self.0.run_test()
    }

    fn scan(&self) {
        if self.0.enabled() {
            self.0.scan_once();
        }
    }

    fn set_running(&self, run: bool) {
        self.0.set_running(run);
    }

    fn diagnostics(&self) -> Value {
        self.0.diagnostics_value()
    }

    fn record(&self, kind: &str, run: bool) -> Result<SdrStatus, String> {
        self.0.record(kind, run)?;
        Ok(self.0.status_now())
    }

    fn recordings(&self) -> Result<Vec<SdrRecordingFile>, String> {
        self.0.list_recordings()
    }

    fn delete_recording(&self, name: &str) -> Result<(), String> {
        self.0.delete_recording(name)
    }

    fn playback(&self, name: Option<String>) -> Result<SdrStatus, String> {
        self.0.play(name)?;
        Ok(self.0.status_now())
    }

    fn calibrate(&self, reference_hz: u64, seconds: f32) -> Result<SdrCalibration, String> {
        self.0.calibrate(reference_hz, seconds)
    }

    fn scanner(&self, action: &str, index: Option<usize>) -> Result<SdrStatus, String> {
        self.0.scanner(action, index)?;
        Ok(self.0.status_now())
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

    /// Con l'SDR spento dalle Impostazioni l'ingresso e' perso: la scheda Audio lo chiude e non lo riapre finche' non si riaccende.
    fn is_lost(&self) -> bool {
        !self.manager.enabled()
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

    /// Le impostazioni di base con l'SDR acceso (di fabbrica e' spento).
    fn on() -> SdrSettings {
        SdrSettings { enabled: true, ..SdrSettings::default() }
    }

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
        let base = on();
        let ft8 = plan_for("FT8", 14_074_000, &base);
        assert_eq!(ft8, Plan { mode: Mode::Usb, passband: Passband::DIGITAL, agc: AgcMode::Off { gain_db: 0.0 }, squelch: None, clean: CleanConfig::default() });
        for m in ["FT4", "WSPR", "JT65", "Q65", "MSK144", "FST4W"] {
            assert_eq!(plan_for(m, 7_074_000, &base), ft8, "{m}");
        }
        assert_eq!(plan_for("SSB", 7_100_000, &base), Plan { mode: Mode::Lsb, passband: Passband::VOICE, agc: AgcMode::SLOW, squelch: None, clean: CleanConfig::default() });
        assert_eq!(plan_for("SSB", 14_200_000, &base).mode, Mode::Usb);
        assert_eq!(plan_for("am", 7_100_000, &base).mode, Mode::Am);
        assert_eq!(plan_for("FM", 145_500_000, &base).mode, Mode::Fm);
        let psk = plan_for("PSK31", 14_070_000, &base);
        assert_eq!((psk.mode, psk.passband, psk.agc), (Mode::Usb, Passband::DIGITAL, AgcMode::SLOW));
        // i gruppi scelti nella pagina: AGC e banda per gruppo, guadagno fisso dove l'AGC e' spento
        let mut mine = SdrSettings { digital_gain_db: 12.0, ..on() };
        mine.groups.voice = SdrModeGroup { agc: SdrAgc::Fast, low_hz: 100, high_hz: 3_000 };
        mine.groups.other.agc = SdrAgc::Off;
        assert_eq!(plan_for("FT8", 14_074_000, &mine).agc, AgcMode::Off { gain_db: 12.0 });
        assert_eq!(plan_for("LSB", 7_100_000, &mine), Plan { mode: Mode::Lsb, passband: Passband { low_hz: 100.0, high_hz: 3_000.0 }, agc: AGC_FAST, squelch: None, clean: CleanConfig::default() });
        assert_eq!(plan_for("RTTY", 14_080_000, &mine).agc, AgcMode::Off { gain_db: 12.0 });
    }

    #[test]
    fn frequency_and_mode_changes_become_only_the_needed_commands() {
        let base = on();
        let mut t = Tuner::default();
        assert_eq!(
            t.update(14_074_000, "FT8", &base),
            vec![RxCommand::Dial(14_074_000), RxCommand::Mode(Mode::Usb), RxCommand::Passband(Passband::DIGITAL), RxCommand::Agc(AgcMode::Off { gain_db: 0.0 }), RxCommand::Squelch(None)]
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
        let manager = SdrManager::new(on(), factory, Box::new(|| Ok(vec![DeviceEntry { index: 0, name: "Blog V4".into(), serial: None }])));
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
            self.inner.set_ppm(ppm)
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
        let manager = SdrManager::new(on(), factory, Box::new(move || Ok(vec![DeviceEntry { index: 0, name: "Blog V4".into(), serial: serial.clone() }])));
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
        let hot = SdrSettings { gain_db: Some(30.0), ppm: 5, bias_tee: true, ..on() };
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
        assert_eq!(st.dongles, vec![SdrDongle { index: 0, name: "Blog V4".into(), serial: Some("00000001".into()), label: None }]);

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
        assert_eq!(manager.apply_settings(on()), Ok(SdrApplied { live: false, reopened: false }));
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
        manager.apply_settings(SdrSettings { serial: Some("ALTRA".into()), ..on() }).unwrap();
        let r = manager.run_test();
        assert_eq!((r.found, r.opened), (SdrCheck::Failed, SdrCheck::Skipped));
        assert!(r.message.as_deref().is_some_and(|m| m.contains("ALTRA")));

        // nessuna chiavetta
        let none = SdrManager::new(on(), Box::new(|_s: &SdrSettings| Box::new(FnFactory(|_t: &sdr_rtl::Tuning| Err(SdrError::NotFound))) as Box<dyn SourceFactory>), Box::new(|| Ok(Vec::new())));
        let r = none.run_test();
        assert_eq!((r.found, r.opened, r.samples, r.level), (SdrCheck::Failed, SdrCheck::Skipped, SdrCheck::Skipped, SdrCheck::Skipped));

        // occupata da un altro programma (o driver sbagliato)
        let busy = SdrManager::new(
            on(),
            Box::new(|_s: &SdrSettings| Box::new(FnFactory(|_t: &sdr_rtl::Tuning| Err(SdrError::Busy))) as Box<dyn SourceFactory>),
            Box::new(|| Ok(vec![DeviceEntry { index: 0, name: "Blog V3".into(), serial: None }])),
        );
        let r = busy.run_test();
        assert_eq!((r.found, r.opened, r.samples), (SdrCheck::Ok, SdrCheck::Failed, SdrCheck::Skipped));
        assert_eq!(r.message, Some(SdrError::Busy.to_string()));

        // si apre ma i campioni non arrivano
        let mute = SdrManager::new(
            on(),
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

    /// Un elenco delle chiavette che conta le chiamate.
    fn counting_lister(calls: &Arc<AtomicUsize>) -> DeviceLister {
        let c = Arc::clone(calls);
        Box::new(move || {
            c.fetch_add(1, Ordering::SeqCst);
            Ok(vec![DeviceEntry { index: 0, name: "Blog V4".into(), serial: Some("00000001".into()) }])
        })
    }

    fn noise_factory(opens: &Arc<AtomicUsize>) -> FactoryMaker {
        let o = Arc::clone(opens);
        Box::new(move |_s: &SdrSettings| {
            let o = Arc::clone(&o);
            Box::new(FnFactory(move |t: &sdr_rtl::Tuning| {
                o.fetch_add(1, Ordering::SeqCst);
                Ok(Box::new(SynthSource::new(t.sample_rate, t.center_hz).with_noise(0.05, 3).realtime(true)) as Box<dyn IqSource>)
            })) as Box<dyn SourceFactory>
        })
    }

    /// Di fabbrica l'SDR e' spento: nessuna ricerca di chiavette (l'elenco non viene mai chiamato), nessun thread, nessun ingresso RTL-SDR
    /// tra quelli audio, l'apertura rifiutata con il motivo; acceso dalla pagina tutto riparte, rispento l'ingresso risulta perso.
    #[test]
    fn off_by_default_nothing_runs_and_the_switch_works_hot() {
        let calls = Arc::new(AtomicUsize::new(0));
        let opens = Arc::new(AtomicUsize::new(0));
        let manager = SdrManager::new(SdrSettings::default(), noise_factory(&opens), counting_lister(&calls));
        let (events, _) = broadcast::channel(16);
        manager.follow(&events);
        let handle = SdrHandle(Arc::clone(&manager));
        assert!(manager.input_names().is_empty());
        assert_eq!(handle.status().state, SdrState::Disabled);
        handle.scan();
        assert_eq!(handle.test().found, SdrCheck::Skipped);
        let (rows, _) = broadcast::channel(16);
        let (tap_tx, _tap_rx) = audio_spectrum::queue::channel(5.0);
        let refused = manager.open("RTL-SDR (Blog V4)", rows.clone(), events.clone(), tap_tx.clone()).err();
        assert_eq!(refused.as_deref(), Some(DISABLED_MESSAGE));
        let backend = crate::audio_control::CpalBackend { rows: rows.clone(), events: events.clone(), cat: None, sdr: Some(Arc::clone(&manager)) };
        let names: Vec<String> = crate::audio_control::Backend::input_devices(&backend).into_iter().map(|d| d.name).collect();
        assert!(!names.iter().any(|n| is_sdr_input(Some(n))), "{names:?}");
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(calls.load(Ordering::SeqCst), 0, "spento: nessuna ricerca USB");
        assert_eq!(manager.threads_started(), 0, "spento: nessun thread");
        assert_eq!(opens.load(Ordering::SeqCst), 0);

        // acceso: l'elenco si rifa' (in un thread che finisce), l'ingresso compare e si apre
        assert_eq!(manager.apply_settings(on()), Ok(SdrApplied::default()));
        wait_for("elenco dopo l'accensione", 10, || calls.load(Ordering::SeqCst) >= 1 && !manager.scanning.load(Ordering::SeqCst));
        assert_eq!(manager.input_names(), vec!["RTL-SDR (Blog V4)".to_string()]);
        let input = manager.open("RTL-SDR (Blog V4)", rows, events, tap_tx).unwrap();
        wait_for("ricevitore acceso", 10, || manager.status().state == SdrState::Connected);
        assert!(!input.is_lost());
        assert_eq!(manager.threads_started(), 2, "un elenco e la sintonia");

        // un nome alla chiavetta: compare nell'elenco degli ingressi e nello stato
        let mut named = on();
        named.names.insert("00000001".into(), "Tetto".into());
        manager.apply_settings(named.clone()).unwrap();
        assert_eq!(manager.input_names(), vec!["RTL-SDR (Tetto)".to_string()]);
        assert_eq!(handle.status().dongles[0].label.as_deref(), Some("Tetto"));
        // il rapporto non porta i nomi dati alle chiavette
        let diag = handle.diagnostics();
        assert_eq!(diag["driver"], sdr_rtl::DRIVER);
        assert!(!diag.to_string().contains("Tetto"), "{diag}");

        // rispento: il ricevitore si ferma e la scheda Audio vede l'ingresso perso
        manager.apply_settings(SdrSettings { enabled: false, ..named }).unwrap();
        assert!(input.is_lost());
        assert_eq!(manager.status().state, SdrState::Disabled);
        assert!(manager.input_names().is_empty());
        drop(input);
        assert_eq!(manager.status().state, SdrState::Disabled);
    }

    /// Spenta «Avvia la ricezione all'apertura»: l'ingresso si apre ma la chiavetta no, finche' non si preme «Avvia»; «Ferma» la rilascia.
    #[test]
    fn without_autostart_the_receiver_waits_for_start() {
        let calls = Arc::new(AtomicUsize::new(0));
        let opens = Arc::new(AtomicUsize::new(0));
        let manager = SdrManager::new(SdrSettings { autostart: false, ..on() }, noise_factory(&opens), counting_lister(&calls));
        let (input, _tap) = open_input(&manager);
        assert_eq!(manager.status().state, SdrState::Held);
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(opens.load(Ordering::SeqCst), 0, "chiavetta non aperta");
        manager.set_running(true);
        wait_for("avviato", 10, || manager.status().state == SdrState::Connected);
        assert_eq!(opens.load(Ordering::SeqCst), 1);
        manager.set_running(false);
        assert_eq!(manager.status().state, SdrState::Held);
        assert!(manager.status().level_dbfs.is_none());
        drop(input);
    }

    #[test]
    fn cw_wide_fm_squelch_and_agc_times_follow_the_settings() {
        let mut s = on();
        // CW spento: resta nel gruppo «altri modi» (tutta la finestra per il decodificatore CW)
        assert_eq!(plan_for("CW", 7_020_000, &s).passband, Passband::DIGITAL);
        s.cw.enabled = true;
        let cw = plan_for("CW", 7_020_000, &s);
        assert_eq!((cw.mode, cw.passband), (Mode::Usb, Passband { low_hz: 450.0, high_hz: 950.0 }));
        assert_eq!(cw.agc, AGC_FAST);
        // FM larga solo se accesa (e possibile)
        assert_eq!(plan_for("FM", 98_000_000, &s).mode, Mode::Fm);
        s.fm.wide = true;
        assert_eq!(plan_for("FM", 98_000_000, &s).mode, Mode::Wfm);
        // squelch solo in fonia
        s.squelch.enabled = true;
        s.squelch.level_db = -45.0;
        assert_eq!(plan_for("USB", 14_200_000, &s).squelch, Some(-45.0));
        assert_eq!(plan_for("FT8", 14_074_000, &s).squelch, None);
        // i tempi dell'AGC
        s.agc_times.slow = remote_api::sdr_api::SdrAgcTime { attack_ms: 30.0, release_ms: 1_500.0 };
        assert_eq!(plan_for("LSB", 7_100_000, &s).agc, AgcMode::On { attack_ms: 30.0, decay_ms: 1_500.0 });
        // la sintonia manda lo squelch quando cambia
        let mut t = Tuner::default();
        t.update(14_200_000, "USB", &on());
        assert_eq!(t.update(0, "USB", &s), vec![RxCommand::Agc(AgcMode::On { attack_ms: 30.0, decay_ms: 1_500.0 }), RxCommand::Squelch(Some(-45.0))]);
    }

    /// Un'uscita finta per l'ascolto in cuffia: conta i campioni ricevuti.
    struct FakeOut {
        got: Arc<AtomicUsize>,
    }

    impl tx_native::AudioSink for FakeOut {
        fn sample_rate(&self) -> u32 {
            44_100
        }
        fn start(&mut self, samples: Vec<f32>) -> Result<(), tx_native::TxError> {
            self.got.fetch_add(samples.len(), Ordering::SeqCst);
            Ok(())
        }
        fn append(&mut self, samples: Vec<f32>) -> Result<(), tx_native::TxError> {
            self.got.fetch_add(samples.len(), Ordering::SeqCst);
            Ok(())
        }
        fn is_playing(&self) -> bool {
            true
        }
        fn stop(&mut self) {}
        fn consumed(&self) -> Option<u64> {
            Some(self.got.load(Ordering::SeqCst) as u64)
        }
    }

    /// L'ascolto in cuffia: riceve l'audio portato a 44,1 kHz, tace in trasmissione e non usa mai l'uscita della trasmissione.
    #[test]
    fn the_monitor_plays_the_audio_but_never_on_the_tx_output() {
        let calls = Arc::new(AtomicUsize::new(0));
        let opens = Arc::new(AtomicUsize::new(0));
        let got = Arc::new(AtomicUsize::new(0));
        let g = Arc::clone(&got);
        let opener: MonitorOpener = Box::new(move |device: Option<&str>, _gain| {
            Ok((Box::new(FakeOut { got: Arc::clone(&g) }) as Box<dyn tx_native::AudioSink>, device.unwrap_or("Altoparlanti").to_string()))
        });
        let mut s = on();
        s.monitor.enabled = true;
        s.monitor.device = Some("Cuffie".into());
        let manager = SdrManager::with_monitor(s.clone(), noise_factory(&opens), counting_lister(&calls), opener);
        manager.set_tx_output_source(Arc::new(|| Some("USB Audio CODEC".to_string())));
        let (input, _tap) = open_input(&manager);
        wait_for("audio in cuffia", 10, || got.load(Ordering::SeqCst) > 44_100 / 2);
        assert_eq!(manager.status().monitor.as_deref(), Some("Cuffie"));
        // in trasmissione niente in cuffia
        manager.monitor.muted.store(true, Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(100));
        let before = got.load(Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(got.load(Ordering::SeqCst), before, "muto in trasmissione");
        manager.monitor.muted.store(false, Ordering::SeqCst);
        // l'uscita della trasmissione e' rifiutata, con il motivo
        let mut tx = s.clone();
        tx.monitor.device = Some("usb audio codec".into());
        manager.apply_settings(tx).unwrap();
        let st = manager.status();
        assert!(st.monitor.is_none());
        assert!(st.monitor_error.is_some_and(|e| e.contains("trasmissione")));
        drop(input);
    }

    /// Gli errori del pilota restano nell'elenco degli ultimi errori (senza ripetere lo stesso di seguito).
    #[test]
    fn recent_errors_are_kept() {
        let busy = SdrManager::new(on(), Box::new(|_s: &SdrSettings| Box::new(FnFactory(|_t: &sdr_rtl::Tuning| Err(SdrError::Busy))) as Box<dyn SourceFactory>), Box::new(|| Ok(Vec::new())));
        let (input, _tap) = open_input(&busy);
        wait_for("errore registrato", 10, || !busy.status().errors.is_empty());
        std::thread::sleep(Duration::from_millis(2_500));
        let errors = busy.status().errors;
        assert_eq!(errors.len(), 1, "lo stesso errore una volta: {errors:?}");
        assert_eq!(errors[0].message, SdrError::Busy.to_string());
        drop(input);
    }

    /// Secondo giro: un gestore con una chiavetta finta configurabile (portante, errore del quarzo) e la cartella dei dati.
    fn tool_manager(settings: SdrSettings, ppm_error: f64, carrier_hz: Option<f64>) -> (Arc<SdrManager>, Arc<Mutex<Vec<String>>>, PathBuf) {
        let log: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let l = Arc::clone(&log);
        let factory: FactoryMaker = Box::new(move |s: &SdrSettings| {
            let (l, serial) = (Arc::clone(&l), s.serial.clone());
            Box::new(FnFactory(move |t: &sdr_rtl::Tuning| {
                lock(&l).push(format!("open {} serial {:?}", t.center_hz, serial));
                let mut src = SynthSource::new(t.sample_rate, t.center_hz).with_noise(0.02, 5).with_ppm_error(ppm_error).realtime(true);
                let _ = src.set_ppm(t.ppm);
                if let Some(rf) = carrier_hz {
                    src = src.with_signal(SynthSignal::Tone { rf_hz: rf, amplitude: 0.3 });
                }
                Ok(Box::new(Recorder { inner: src, log: Arc::clone(&l) }) as Box<dyn IqSource>)
            })) as Box<dyn SourceFactory>
        });
        let manager = SdrManager::new(
            SdrSettings { enabled: true, ..settings },
            factory,
            Box::new(|| Ok(vec![DeviceEntry { index: 0, name: "Blog V4".into(), serial: Some("A".into()) }, DeviceEntry { index: 1, name: "Blog V4".into(), serial: Some("B".into()) }])),
        );
        manager.scan_once();
        let dir = std::env::temp_dir().join(format!("aurora-sdr-tools-{}-{}", std::process::id(), now_ms()));
        std::fs::create_dir_all(&dir).unwrap();
        *lock(&manager.data_dir) = Some(dir.clone());
        (manager, log, dir)
    }

    #[test]
    fn the_second_round_is_off_by_default_and_costs_nothing() {
        let d = SdrSettings::default();
        assert!(!d.clean.nb.enabled && !d.clean.nr.enabled && !d.clean.notch.enabled && !d.rtl_tcp.enabled && !d.multi.enabled && !d.rx_split.enabled && d.memories.is_empty());
        let plan = plan_for("USB", 14_200_000, &on());
        assert_eq!(plan.clean, CleanConfig::default(), "nessuna pulizia di base");
        let (manager, _, dir) = tool_manager(SdrSettings::default(), 0.0, None);
        let before = manager.threads_started();
        let (input, _rx) = open_input(&manager);
        wait_for("ricezione", 20, || manager.status().state == SdrState::Connected);
        assert_eq!(manager.threads_started(), before, "registrazione, scansione e altre chiavette non partono da sole");
        let st = manager.status();
        assert!(st.receivers.is_empty() && st.recording.is_none() && st.playback.is_none() && !st.rx_split && !st.tx_muted && st.tuning == SdrTuning::Station);
        drop(input);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn cleaning_reaches_the_receiver_only_where_chosen() {
        let mut s = on();
        s.clean.nb.enabled = true;
        s.clean.notch = remote_api::sdr_api::SdrNotch { enabled: true, auto: true, ..Default::default() };
        let digital = plan_for("FT8", 14_074_000, &s);
        assert_eq!(digital.clean.nb, None, "di base il soppressore non tocca i modi digitali");
        assert_eq!(digital.clean.notch, None, "il notch automatico mai sui modi digitali");
        let voice = plan_for("USB", 14_200_000, &s);
        assert!(voice.clean.nb.is_some());
        assert!(matches!(voice.clean.notch, Some(NotchMode::Auto { .. })));
        let mut t = Tuner::default();
        let first = t.update(14_200_000, "USB", &s);
        assert!(first.iter().any(|c| matches!(c, RxCommand::Clean(_))));
        assert!(!t.update(14_210_000, "USB", &s).iter().any(|c| matches!(c, RxCommand::Clean(_))), "la pulizia si manda solo se cambia");
    }

    #[test]
    fn receive_with_the_sdr_transmit_with_the_radio() {
        let mut s = SdrSettings::default();
        s.rx_split = remote_api::sdr_api::SdrRxSplit { enabled: true, shift_hz: 120, mute_tx: true };
        s.memories = vec![remote_api::sdr_api::SdrMemory { name: "faro".into(), freq_hz: 28_200_000, mode: "CW".into() }];
        let (manager, _, dir) = tool_manager(s, 0.0, None);
        let (input, _rx) = open_input(&manager);
        wait_for("ricezione", 20, || manager.status().state == SdrState::Connected);
        let sent = manager.on_status(14_074_000, "FT8", false);
        assert!(sent.contains(&RxCommand::Dial(14_074_120)), "lo spostamento si aggiunge: {sent:?}");
        // in trasmissione la sintonia resta ferma e l'audio va in silenzio
        assert!(manager.on_status(14_075_000, "FT8", true).is_empty());
        assert!(manager.status().tx_muted);
        // finita la trasmissione riprende dalla frequenza ricordata
        let sent = manager.on_status(14_075_000, "FT8", false);
        assert!(sent.contains(&RxCommand::Dial(14_075_120)), "{sent:?}");
        assert!(!manager.status().tx_muted);
        // memorie e scansione ferme con questa opzione
        assert_eq!(manager.scanner("tune", Some(0)), Err("rx_split".into()));
        drop(input);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn memories_and_scanning_move_only_the_sdr_and_stop_on_tx() {
        let mut s = SdrSettings::default();
        s.memories = vec![
            remote_api::sdr_api::SdrMemory { name: "uno".into(), freq_hz: 7_100_000, mode: "LSB".into() },
            remote_api::sdr_api::SdrMemory { name: "due".into(), freq_hz: 145_500_000, mode: "FM".into() },
        ];
        s.scanner.dwell_ms = 500;
        let (manager, _, dir) = tool_manager(s, 0.0, None);
        let (input, _rx) = open_input(&manager);
        wait_for("ricezione", 20, || manager.status().state == SdrState::Connected);
        manager.on_station(14_074_000, "FT8");
        manager.scanner("tune", Some(1)).unwrap();
        let st = manager.status();
        assert_eq!((st.tuning, st.memory, st.dial_hz), (SdrTuning::Memory, Some(1), 145_500_000));
        // la stazione cambia: l'SDR resta sulla memoria
        assert!(manager.on_station(21_074_000, "FT8").is_empty());
        manager.scanner("start", Some(0)).unwrap();
        assert_eq!(manager.status().tuning, SdrTuning::Scan);
        wait_for("la scansione passa alla memoria successiva", 10, || manager.status().memory == Some(1));
        // la trasmissione la ferma
        manager.on_status(21_074_000, "FT8", true);
        assert_ne!(manager.status().tuning, SdrTuning::Scan);
        manager.on_status(21_074_000, "FT8", false);
        manager.scanner("follow", None).unwrap();
        let st = manager.status();
        assert_eq!((st.tuning, st.dial_hz), (SdrTuning::Station, 21_074_000), "torna a seguire la stazione");
        drop(input);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn recording_listing_replay_and_delete() {
        let mut s = SdrSettings::default();
        s.sample_rate = 960_000;
        s.offset_hz = 50_000;
        s.recording.max_seconds = 2;
        let (manager, _, dir) = tool_manager(s, 0.0, Some(14_075_500.0));
        let (input, rx) = open_input(&manager);
        wait_for("ricezione", 20, || manager.status().state == SdrState::Connected);
        manager.on_station(14_074_000, "USB");
        manager.record("iq", true).unwrap();
        assert_eq!(manager.record("iq", true), Err("busy".into()));
        manager.record("audio", true).unwrap();
        wait_for("la registrazione IQ si ferma al limite", 20, || manager.status().recording.as_ref().is_none_or(|r| r.kind != "iq"));
        manager.record("audio", false).unwrap();
        let files = manager.list_recordings().unwrap();
        let iq = files.iter().find(|f| f.kind == "iq").expect("file IQ");
        assert!(files.iter().any(|f| f.kind == "audio" && f.format == "wav"));
        assert_eq!((iq.dial_hz, iq.center_hz, iq.sample_rate), (14_074_000, 14_124_000, 960_000));
        assert!((iq.seconds - 2.0).abs() < 0.2, "durata {}", iq.seconds);
        // un file non di Aurora non compare e non si cancella
        std::fs::write(dir.join(tools::REC_DIR).join("aurora-sdr-iq-altro.cu8"), b"xx").unwrap();
        assert!(!manager.list_recordings().unwrap().iter().any(|f| f.name == "aurora-sdr-iq-altro.cu8"));
        assert_eq!(manager.delete_recording("aurora-sdr-iq-altro.cu8"), Err("not_found".into()));
        assert_eq!(manager.delete_recording("../x.cu8"), Err("bad_name".into()));
        // riascolto: la sorgente diventa il file, sulla frequenza registrata
        manager.play(Some(iq.name.clone())).unwrap();
        let st = manager.status();
        assert_eq!((st.tuning, st.playback.as_deref(), st.dial_hz), (SdrTuning::Playback, Some(iq.name.as_str()), 14_074_000));
        assert_eq!(manager.delete_recording(&iq.name), Err("in_use".into()));
        while rx.recv_timeout(Duration::from_millis(10)).is_ok() {}
        wait_for("audio dal file", 10, || rx.recv_timeout(Duration::from_millis(200)).is_ok());
        manager.play(None).unwrap();
        assert_eq!(manager.status().playback, None);
        manager.delete_recording(&iq.name).unwrap();
        assert!(!manager.list_recordings().unwrap().iter().any(|f| f.name == iq.name));
        drop(input);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_ppm_wizard_measures_a_fast_crystal() {
        let mut s = SdrSettings::default();
        s.sample_rate = 960_000;
        let (manager, _, dir) = tool_manager(s, 23.0, Some(10_000_000.0));
        let (input, _rx) = open_input(&manager);
        wait_for("ricezione", 20, || manager.status().state == SdrState::Connected);
        manager.on_station(14_074_000, "FT8");
        let c = manager.calibrate(10_000_000, 2.0).unwrap();
        assert!(c.found, "{c:?}");
        assert!((c.suggested_ppm - 23).abs() <= 1, "segno della correzione: {c:?}");
        // applicata, la nuova misura non vede quasi piu' errore
        let mut fixed = manager.current_settings();
        fixed.ppm = c.suggested_ppm;
        manager.apply_settings(fixed).unwrap();
        let again = manager.calibrate(10_000_000, 2.0).unwrap();
        assert!(again.error_ppm.abs() < 0.5, "{again:?}");
        let st = manager.status();
        assert_eq!((st.tuning, st.dial_hz), (SdrTuning::Station, 14_074_000), "dopo la misura torna alla stazione");
        // non durante la trasmissione
        manager.on_status(14_074_000, "FT8", true);
        assert_eq!(manager.calibrate(10_000_000, 1.0).map(|_| ()), Err("transmitting".into()));
        drop(input);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_sdr_report_hides_folders_addresses_and_memory_names() {
        let mut s = on();
        s.recording.folder = Some("C:\\Utenti\\Mario\\SDR".into());
        s.rtl_tcp = remote_api::sdr_api::SdrRtlTcp { enabled: false, host: "casa-mario.lan".into(), port: 1234, name: "Soffitta".into() };
        s.memories = vec![remote_api::sdr_api::SdrMemory { name: "IU3ABC casa".into(), freq_hz: 145_500_000, mode: "FM".into() }];
        let manager = SdrManager::new(s, Box::new(|_s: &SdrSettings| Box::new(FnFactory(|_t: &sdr_rtl::Tuning| Err(SdrError::NotFound))) as Box<dyn SourceFactory>), Box::new(|| Ok(Vec::new())));
        let text = manager.diagnostics_value().to_string();
        for secret in ["Mario", "casa-mario", "Soffitta", "IU3ABC"] {
            assert!(!text.contains(secret), "{secret} nel rapporto: {text}");
        }
        assert!(text.contains("1 memorie"), "{text}");
    }

    #[test]
    fn several_dongles_follow_the_band() {
        let mut s = SdrSettings::default();
        s.multi = remote_api::sdr_api::SdrMulti {
            enabled: true,
            assignments: vec![
                remote_api::sdr_api::SdrAssign { serial: "A".into(), bands: vec!["20m".into()] },
                remote_api::sdr_api::SdrAssign { serial: "B".into(), bands: vec!["40m".into()] },
            ],
        };
        let (manager, log, dir) = tool_manager(s, 0.0, None);
        manager.on_station(14_074_000, "FT8");
        let (input, _rx) = open_input(&manager);
        wait_for("ricezione", 20, || manager.status().state == SdrState::Connected);
        wait_for("le due chiavette aperte", 20, || lock(&log).iter().any(|l| l.contains("serial Some(\"A\")")) && lock(&log).iter().any(|l| l.contains("serial Some(\"B\")")));
        let current = |m: &SdrManager| m.status().receivers.iter().find(|r| r.current).map(|r| r.serial.clone());
        assert_eq!(current(&manager).as_deref(), Some("A"));
        manager.on_station(7_074_000, "FT8");
        assert_eq!(current(&manager).as_deref(), Some("B"), "40 m va alla seconda chiavetta");
        assert_eq!(manager.status().receivers.len(), 2);
        drop(input);
        assert!(manager.status().receivers.iter().all(|r| r.state == SdrState::Off));
        let _ = std::fs::remove_dir_all(dir);
    }
}

