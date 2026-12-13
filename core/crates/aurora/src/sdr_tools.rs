//! Gli strumenti dell'SDR (secondo giro, tutti spenti finche' non si usano): registrazione e riascolto, taratura guidata dei ppm,
//! memorie e scansione. Nessuno di questi scrive qualcosa alla radio: cambiano solo la frequenza dell'SDR.

use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use remote_api::sdr_api::{PPM_LIMIT, SdrCalibration, SdrIqFormat, SdrRecStatus, SdrRecordingFile, SdrState, SdrTuning};
use sdr_rtl::calib::CarrierMeter;
use sdr_rtl::fake::{FileSource, FnFactory, IqFormat};
use sdr_rtl::record::{IqRecorder, RecState, WavWriter};
use sdr_rtl::{AUDIO_RATE, IqSource, RxConfig, SourceFactory};
use serde_json::{Value, json};

use super::{SdrManager, Tuner, lock, now_ms, plan_for};

/// L'inizio del nome di ogni file registrato da Aurora: solo questi si elencano e si cancellano.
pub(super) const REC_PREFIX: &str = "aurora-sdr-";
/// La cartella delle registrazioni dentro quella dei dati, se non se ne sceglie un'altra.
pub(super) const REC_DIR: &str = "sdr-registrazioni";
/// Dopo un cambio di frequenza si aspetta che i filtri si riempiano prima di misurare.
const SETTLE: Duration = Duration::from_millis(300);

/// La registrazione dell'IQ in corso: le misure le scrive il thread di ricezione.
pub(super) struct RecIq {
    state: Arc<RecState>,
    file: String,
    rate: u32,
}

/// La scansione in corso.
pub(super) struct ScanRun {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

/// Una data e ora UTC compatta (AAAAMMGG-HHMMSS) per i nomi dei file.
fn stamp(ms: u64) -> String {
    let secs = ms / 1000;
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    // da giorni dal 1970 a data civile (H. Hinnant)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}{m:02}{d:02}-{:02}{:02}{:02}", rem / 3600, rem / 60 % 60, rem % 60)
}

/// Un nome di file accettabile: fatto da Aurora (prefisso), senza cartelle ne' «..», con un'estensione nota.
pub(super) fn valid_name(name: &str) -> bool {
    name.starts_with(REC_PREFIX)
        && name.len() <= 120
        && !name.contains("..")
        && name.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
        && ["cu8", "cf32", "wav"].iter().any(|e| name.rsplit_once('.').is_some_and(|(_, x)| x == *e))
}

fn sidecar_of(name: &str) -> String {
    match name.rsplit_once('.') {
        Some((stem, _)) => format!("{stem}.json"),
        None => format!("{name}.json"),
    }
}

fn mode_word(m: &str) -> String {
    let m = m.trim().to_ascii_uppercase();
    if m.is_empty() { "FT8".into() } else { m }
}

impl SdrManager {
    /// La cartella delle registrazioni (creata se manca).
    fn recordings_dir(&self) -> Result<std::path::PathBuf, String> {
        let dir = match self.current_settings().recording.folder {
            Some(f) => std::path::PathBuf::from(f),
            None => lock(&self.data_dir).clone().map(|d| d.join(REC_DIR)).ok_or_else(|| "no_folder".to_string())?,
        };
        fs::create_dir_all(&dir).map_err(|e| format!("io: {e}"))?;
        Ok(dir)
    }

    /// Un nome libero per un file nuovo.
    fn new_name(&self, dir: &std::path::Path, kind: &str, khz: u64, ext: &str) -> String {
        let base = format!("{REC_PREFIX}{kind}-{}-{khz}k", stamp(now_ms()));
        let mut name = format!("{base}.{ext}");
        let mut n = 2;
        while dir.join(&name).exists() || dir.join(sidecar_of(&name)).exists() {
            name = format!("{base}-{n}.{ext}");
            n += 1;
        }
        name
    }

    fn write_sidecar(dir: &std::path::Path, name: &str, meta: &Value) -> Result<(), String> {
        let text = serde_json::to_vec_pretty(meta).map_err(|e| format!("io: {e}"))?;
        fs::write(dir.join(sidecar_of(name)), text).map_err(|e| format!("io: {e}"))
    }

    /// La registrazione in corso (IQ o audio); una finita da sola si toglie e il suo errore resta da mostrare.
    pub(super) fn recording_status(&self) -> Option<SdrRecStatus> {
        {
            let mut slot = lock(&self.rec_iq);
            if let Some(r) = slot.as_ref() {
                if r.state.finished.load(Ordering::SeqCst) {
                    if let Some(e) = r.state.error() {
                        *lock(&self.rec_error) = Some(e);
                    }
                    *slot = None;
                } else {
                    let samples = r.state.samples.load(Ordering::Relaxed);
                    return Some(SdrRecStatus {
                        kind: "iq".into(),
                        file: r.file.clone(),
                        bytes: r.state.bytes.load(Ordering::Relaxed),
                        seconds: (samples as f64 / f64::from(r.rate.max(1))) as f32,
                        dropped: r.state.dropped.load(Ordering::Relaxed),
                    });
                }
            }
        }
        let wav = lock(&self.monitor.wav);
        wav.as_ref().map(|w| SdrRecStatus {
            kind: "audio".into(),
            file: w.path().file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            bytes: w.bytes(),
            seconds: (w.samples() as f64 / f64::from(AUDIO_RATE)) as f32,
            dropped: 0,
        })
    }

    /// Stacca la registrazione dell'IQ da tutti i ricevitori (il file si chiude).
    pub(super) fn stop_iq(&self) {
        if let Some(a) = lock(&self.active).as_ref() {
            if let Some(h) = a.handle.as_ref() {
                h.set_tap(None);
            }
            for (_, h) in &a.others {
                h.set_tap(None);
            }
        }
        if let Some(r) = lock(&self.rec_iq).take()
            && let Some(e) = r.state.error()
        {
            *lock(&self.rec_error) = Some(e);
        }
    }

    /// Ferma tutte le registrazioni (chiusura dell'ingresso, SDR spento, riapertura).
    pub(super) fn stop_recordings(&self) {
        if lock(&self.rec_iq).is_some() {
            self.stop_iq();
        }
        if let Some(mut w) = lock(&self.monitor.wav).take() {
            w.finish();
        }
    }

    /// Avvia o ferma una registrazione: `iq` (campioni grezzi, dal ricevitore in uso) o `audio` (WAV dell'audio demodulato).
    pub(super) fn record(self: &Arc<Self>, kind: &str, run: bool) -> Result<(), String> {
        if !self.enabled() {
            return Err("sdr_off".into());
        }
        match (kind, run) {
            ("iq", false) => {
                self.stop_iq();
                Ok(())
            }
            ("audio", false) => {
                if let Some(mut w) = lock(&self.monitor.wav).take() {
                    w.finish();
                }
                Ok(())
            }
            ("iq", true) => self.start_iq(),
            ("audio", true) => self.start_audio(),
            _ => Err("bad_kind".into()),
        }
    }

    fn start_iq(self: &Arc<Self>) -> Result<(), String> {
        if self.recording_status().is_some_and(|r| r.kind == "iq") {
            return Err("busy".into());
        }
        if lock(&self.playback).is_some() {
            return Err("playback".into());
        }
        let st = self.status_now();
        if st.state != SdrState::Connected {
            return Err("no_receiver".into());
        }
        let settings = self.current_settings();
        let dir = self.recordings_dir()?;
        let (format, ext, fmt_word) = match settings.recording.iq_format {
            SdrIqFormat::Cu8 => (IqFormat::Cu8, "cu8", "cu8"),
            SdrIqFormat::Cf32 => (IqFormat::Cf32, "cf32", "cf32"),
        };
        let rate = settings.sample_rate;
        let center = (st.dial_hz as i64 + i64::from(settings.offset_hz)).max(1) as u64;
        let name = self.new_name(&dir, "iq", st.dial_hz / 1000, ext);
        let path = dir.join(&name);
        let max_bytes = u64::from(settings.recording.max_mb) * 1_000_000;
        let mut rec = IqRecorder::start(&path, format, rate, max_bytes, u64::from(settings.recording.max_seconds)).map_err(|e| format!("io: {e}"))?;
        let state = rec.state();
        // la registrazione si chiude se la chiavetta cambia frequenza: un file IQ vale per un centro solo
        let tap: sdr_rtl::IqTap = Box::new(move |block, c, _r| c == center && rec.push(block));
        let attached = lock(&self.active).as_ref().and_then(|a| a.handle.as_ref()).is_some_and(|h| h.set_tap(Some(tap)));
        if !attached {
            let _ = fs::remove_file(&path);
            return Err("busy".into());
        }
        let meta = json!({
            "created_by": "Aurora",
            "kind": "iq",
            "format": fmt_word,
            "sample_rate": rate,
            "center_hz": center,
            "dial_hz": st.dial_hz,
            "mode": mode_word(&lock(&self.tuner).mode),
            "created_ms": now_ms(),
        });
        Self::write_sidecar(&dir, &name, &meta)?;
        *lock(&self.rec_error) = None;
        *lock(&self.rec_iq) = Some(RecIq { state, file: name.clone(), rate });
        tracing::info!("SDR: registrazione IQ avviata ({name})");
        Ok(())
    }

    fn start_audio(self: &Arc<Self>) -> Result<(), String> {
        if lock(&self.monitor.wav).is_some() {
            return Err("busy".into());
        }
        if lock(&self.active).as_ref().and_then(|a| a.handle.as_ref()).is_none() {
            return Err("no_receiver".into());
        }
        let settings = self.current_settings();
        let st = self.status_now();
        let dir = self.recordings_dir()?;
        let name = self.new_name(&dir, "audio", st.dial_hz / 1000, "wav");
        let max_bytes = u64::from(settings.recording.max_mb) * 1_000_000;
        let w = WavWriter::create(&dir.join(&name), AUDIO_RATE, max_bytes, u64::from(settings.recording.max_seconds)).map_err(|e| format!("io: {e}"))?;
        let meta = json!({
            "created_by": "Aurora",
            "kind": "audio",
            "format": "wav",
            "sample_rate": AUDIO_RATE,
            "center_hz": 0,
            "dial_hz": st.dial_hz,
            "mode": mode_word(&lock(&self.tuner).mode),
            "created_ms": now_ms(),
        });
        Self::write_sidecar(&dir, &name, &meta)?;
        *lock(&self.monitor.wav_error) = None;
        *lock(&self.monitor.wav) = Some(w);
        tracing::info!("SDR: registrazione dell'audio avviata ({name})");
        Ok(())
    }

    /// Le registrazioni fatte da Aurora: un file con il prefisso giusto e la sua descrizione `created_by: Aurora` accanto.
    pub(super) fn list_recordings(&self) -> Result<Vec<SdrRecordingFile>, String> {
        let dir = self.recordings_dir()?;
        let mut out = Vec::new();
        for entry in fs::read_dir(&dir).map_err(|e| format!("io: {e}"))?.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !valid_name(&name) {
                continue;
            }
            let Ok(meta) = fs::symlink_metadata(entry.path()) else { continue };
            if !meta.is_file() {
                continue;
            }
            let Some(info) = fs::read(dir.join(sidecar_of(&name))).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()) else { continue };
            if info.get("created_by").and_then(Value::as_str) != Some("Aurora") {
                continue;
            }
            let kind = info.get("kind").and_then(Value::as_str).unwrap_or("").to_string();
            let format = info.get("format").and_then(Value::as_str).unwrap_or("").to_string();
            let rate = info.get("sample_rate").and_then(Value::as_u64).unwrap_or(0) as u32;
            let bytes = meta.len();
            let per = match format.as_str() {
                "cu8" => 2.0,
                "cf32" => 8.0,
                _ => 2.0,
            };
            let payload = if kind == "audio" { bytes.saturating_sub(44) } else { bytes };
            let seconds = if rate > 0 { (payload as f64 / per / f64::from(rate)) as f32 } else { 0.0 };
            out.push(SdrRecordingFile {
                name,
                kind,
                format,
                bytes,
                seconds,
                sample_rate: rate,
                center_hz: info.get("center_hz").and_then(Value::as_u64).unwrap_or(0),
                dial_hz: info.get("dial_hz").and_then(Value::as_u64).unwrap_or(0),
                mode: info.get("mode").and_then(Value::as_str).unwrap_or("").to_string(),
                created_ms: info.get("created_ms").and_then(Value::as_u64).unwrap_or(0),
            });
        }
        out.sort_by(|a, b| b.created_ms.cmp(&a.created_ms).then_with(|| b.name.cmp(&a.name)));
        Ok(out)
    }

    /// Cancella una registrazione: solo un file di Aurora (prefisso e descrizione), un file vero (non un collegamento) dentro la cartella
    /// scelta, non quello in registrazione o in riascolto.
    pub(super) fn delete_recording(&self, name: &str) -> Result<(), String> {
        if !valid_name(name) {
            return Err("bad_name".into());
        }
        let dir = self.recordings_dir()?;
        if !self.list_recordings()?.iter().any(|r| r.name == name) {
            return Err("not_found".into());
        }
        let busy = self.recording_status().is_some_and(|r| r.file == name) || lock(&self.playback).as_deref() == Some(name);
        if busy {
            return Err("in_use".into());
        }
        let path = dir.join(name);
        let canon_dir = fs::canonicalize(&dir).map_err(|e| format!("io: {e}"))?;
        let canon = fs::canonicalize(&path).map_err(|_| "not_found".to_string())?;
        if canon.parent() != Some(canon_dir.as_path()) || !fs::symlink_metadata(&path).is_ok_and(|m| m.is_file()) {
            return Err("not_found".into());
        }
        fs::remove_file(&path).map_err(|e| format!("io: {e}"))?;
        let side = dir.join(sidecar_of(name));
        if fs::symlink_metadata(&side).is_ok_and(|m| m.is_file()) {
            let _ = fs::remove_file(side);
        }
        tracing::info!("SDR: registrazione cancellata ({name})");
        Ok(())
    }

    /// Riascolta una registrazione IQ come sorgente (al ritmo del tempo reale, a ripetizione), sulla frequenza e nel modo registrati;
    /// `None` torna alla chiavetta.
    pub(super) fn play(self: &Arc<Self>, name: Option<String>) -> Result<(), String> {
        if !self.enabled() {
            return Err("sdr_off".into());
        }
        let Some(name) = name else {
            if lock(&self.playback).is_some() {
                self.reopen();
                *lock(&self.tuning) = SdrTuning::Station;
                self.follow_station();
            }
            return Ok(());
        };
        if lock(&self.active).is_none() {
            return Err("no_input".into());
        }
        if self.recording_status().is_some_and(|r| r.kind == "iq") {
            return Err("busy".into());
        }
        let file = self.list_recordings()?.into_iter().find(|r| r.name == name).ok_or_else(|| "not_found".to_string())?;
        let format = match (file.kind.as_str(), file.format.as_str()) {
            ("iq", "cu8") => IqFormat::Cu8,
            ("iq", "cf32") => IqFormat::Cf32,
            _ => return Err("bad_file".into()),
        };
        let offset = file.center_hz as i64 - file.dial_hz as i64;
        if file.sample_rate == 0 || file.dial_hz == 0 || offset.abs() > i64::from(i32::MAX) {
            return Err("bad_file".into());
        }
        self.stop_scan_quiet();
        let settings = self.current_settings();
        let path = self.recordings_dir()?.join(&file.name);
        let rate = file.sample_rate;
        let plan = plan_for(&file.mode, file.dial_hz, &settings);
        let cfg = RxConfig {
            dial_hz: file.dial_hz,
            offset_hz: offset as i32,
            sample_rate: rate,
            mode: plan.mode,
            passband: plan.passband,
            agc: plan.agc,
            squelch_db: plan.squelch,
            clean: plan.clean,
            deemphasis_us: settings.fm.deemphasis_us as f32,
            ..RxConfig::default()
        };
        let factory: Box<dyn SourceFactory> = Box::new(FnFactory(move |_t: &sdr_rtl::Tuning| {
            FileSource::open(&path, format, rate, true).map(|f| Box::new(f.realtime(true)) as Box<dyn IqSource>)
        }));
        let mut slot = lock(&self.active);
        let a = slot.as_mut().ok_or_else(|| "no_input".to_string())?;
        a.stop_all();
        *lock(&self.stats) = None;
        lock(&self.receivers).clear();
        let handle = sdr_rtl::start(factory, cfg, Arc::clone(&a.audio), Arc::clone(&a.status)).map_err(|_| "bad_file".to_string())?;
        *lock(&self.stats) = Some(handle.stats());
        a.handle = Some(handle);
        drop(slot);
        *lock(&self.tuning) = SdrTuning::Playback;
        *lock(&self.memory) = None;
        *lock(&self.playback) = Some(file.name.clone());
        let mut t = Tuner::default();
        t.update(file.dial_hz, &file.mode, &settings);
        *lock(&self.tuner) = t;
        {
            let mut st = lock(&self.status);
            st.dial_hz = file.dial_hz;
            st.mode = Some(super::mode_name(plan.mode).to_string());
        }
        tracing::info!("SDR: riascolto di {}", file.name);
        Ok(())
    }

    /// La taratura dei ppm: porta l'SDR sulla portante nota (solo l'SDR, mai la radio), la misura per `seconds` e torna dov'era. Propone
    /// la correzione senza applicarla.
    pub(super) fn calibrate(self: &Arc<Self>, reference_hz: u64, seconds: f32) -> Result<SdrCalibration, String> {
        if !self.enabled() {
            return Err("sdr_off".into());
        }
        if self.monitor.muted.load(Ordering::Relaxed) {
            return Err("transmitting".into());
        }
        if lock(&self.playback).is_some() {
            return Err("playback".into());
        }
        if lock(&self.scan).is_some() || self.recording_status().is_some_and(|r| r.kind == "iq") {
            return Err("busy".into());
        }
        if self.status_now().state != SdrState::Connected {
            return Err("no_receiver".into());
        }
        let settings = self.current_settings();
        let before = (*lock(&self.tuning), *lock(&self.memory));
        self.tune_to(SdrTuning::Calibration, reference_hz, "USB");
        std::thread::sleep(SETTLE);
        let meter = Arc::new(Mutex::new(CarrierMeter::new(reference_hz as f64, f64::from(seconds), settings.sample_rate)));
        let m = Arc::clone(&meter);
        let tap: sdr_rtl::IqTap = Box::new(move |block, center, rate| {
            let mut g = lock(&m);
            g.push(block, center, rate);
            !g.done()
        });
        let attached = lock(&self.active).as_ref().and_then(|a| a.handle.as_ref()).is_some_and(|h| h.set_tap(Some(tap)));
        let mut outcome = if attached { Ok(()) } else { Err("busy".to_string()) };
        if attached {
            let deadline = Instant::now() + Duration::from_secs_f32(seconds * 2.0 + 3.0);
            while !lock(&meter).done() {
                if self.monitor.muted.load(Ordering::Relaxed) {
                    outcome = Err("transmitting".into());
                    break;
                }
                if Instant::now() > deadline {
                    break;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            if let Some(h) = lock(&self.active).as_ref().and_then(|a| a.handle.as_ref())
                && !lock(&meter).done()
            {
                h.set_tap(None);
            }
        }
        // si torna dov'era: la stazione o la memoria
        match before {
            (SdrTuning::Memory, Some(i)) => match settings.memories.get(i) {
                Some(mem) => {
                    self.tune_to(SdrTuning::Memory, mem.freq_hz, &mem.mode);
                    *lock(&self.memory) = Some(i);
                }
                None => self.follow_station(),
            },
            _ => self.follow_station(),
        }
        outcome?;
        let reading = lock(&meter).reading().ok_or_else(|| "no_samples".to_string())?;
        Ok(SdrCalibration {
            reference_hz,
            measured_hz: reading.measured_hz,
            error_ppm: reading.error_ppm,
            snr_db: reading.snr_db,
            found: reading.found(),
            current_ppm: settings.ppm,
            suggested_ppm: CarrierMeter::suggested_ppm(settings.ppm, reading.error_ppm, PPM_LIMIT),
        })
    }

    /// Ferma la scansione (se c'e') e resta sulla memoria dove era arrivata.
    pub(super) fn stop_scan_quiet(&self) {
        let run = lock(&self.scan).take();
        if let Some(mut r) = run {
            r.stop.store(true, Ordering::SeqCst);
            if let Some(t) = r.thread.take()
                && t.thread().id() != std::thread::current().id()
            {
                let _ = t.join();
            }
        }
        self.scan_on_signal.store(false, Ordering::Relaxed);
        let mut tuning = lock(&self.tuning);
        if *tuning == SdrTuning::Scan {
            *tuning = SdrTuning::Memory;
        }
    }

    /// Memorie e scansione: `tune` (una memoria), `follow` (torna alla stazione), `start`, `stop`.
    pub(super) fn scanner(self: &Arc<Self>, action: &str, index: Option<usize>) -> Result<(), String> {
        if !self.enabled() {
            return Err("sdr_off".into());
        }
        let settings = self.current_settings();
        if action == "follow" {
            self.stop_scan_quiet();
            if lock(&self.playback).is_none() {
                self.follow_station();
            }
            return Ok(());
        }
        if action == "stop" {
            self.stop_scan_quiet();
            return Ok(());
        }
        if lock(&self.active).as_ref().and_then(|a| a.handle.as_ref()).is_none() {
            return Err("no_receiver".into());
        }
        if settings.rx_split.enabled {
            return Err("rx_split".into());
        }
        if lock(&self.playback).is_some() {
            return Err("playback".into());
        }
        if self.monitor.muted.load(Ordering::Relaxed) {
            return Err("transmitting".into());
        }
        match action {
            "tune" => {
                let i = index.ok_or_else(|| "bad_action".to_string())?;
                let mem = settings.memories.get(i).ok_or_else(|| "no_memories".to_string())?;
                self.stop_scan_quiet();
                self.tune_to(SdrTuning::Memory, mem.freq_hz, &mem.mode);
                *lock(&self.memory) = Some(i);
                Ok(())
            }
            "start" => {
                if settings.memories.is_empty() {
                    return Err("no_memories".into());
                }
                if lock(&self.scan).is_some() {
                    return Ok(());
                }
                let first = index.or_else(|| lock(&self.memory).map(|i| i + 1)).unwrap_or(0) % settings.memories.len();
                self.start_scan(first)
            }
            _ => Err("bad_action".into()),
        }
    }

    fn start_scan(self: &Arc<Self>, first: usize) -> Result<(), String> {
        let stop = Arc::new(AtomicBool::new(false));
        let weak = Arc::downgrade(self);
        let my_stop = Arc::clone(&stop);
        *lock(&self.tuning) = SdrTuning::Scan;
        self.threads.fetch_add(1, Ordering::Relaxed);
        let thread = std::thread::Builder::new()
            .name("sdr-scanner".into())
            .spawn(move || scan_loop(weak, my_stop, first))
            .map_err(|e| format!("io: {e}"))?;
        *lock(&self.scan) = Some(ScanRun { stop, thread: Some(thread) });
        tracing::info!("SDR: scansione delle memorie avviata");
        Ok(())
    }
}

/// Aspetta `d` a passi brevi; falso se nel frattempo si deve smettere.
fn wait(d: Duration, stop: &AtomicBool) -> bool {
    let t0 = Instant::now();
    while t0.elapsed() < d {
        if stop.load(Ordering::SeqCst) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(25).min(d));
    }
    !stop.load(Ordering::SeqCst)
}

/// Il giro della scansione: memoria dopo memoria, con la sosta; con lo squelch resta finche' c'e' segnale (piu' l'attesa).
fn scan_loop(weak: std::sync::Weak<SdrManager>, stop: Arc<AtomicBool>, first: usize) {
    let mut idx = first;
    loop {
        let Some(m) = weak.upgrade() else { break };
        let settings = m.current_settings();
        let ok = !stop.load(Ordering::SeqCst)
            && m.enabled()
            && !settings.memories.is_empty()
            && !settings.rx_split.enabled
            && !m.monitor.muted.load(Ordering::Relaxed)
            && *lock(&m.tuning) == SdrTuning::Scan
            && lock(&m.active).as_ref().and_then(|a| a.handle.as_ref()).is_some();
        if !ok {
            break;
        }
        idx %= settings.memories.len();
        let mem = settings.memories[idx].clone();
        m.tune_to(SdrTuning::Scan, mem.freq_hz, &mem.mode);
        *lock(&m.memory) = Some(idx);
        m.scan_on_signal.store(false, Ordering::Relaxed);
        drop(m);
        if !wait(SETTLE, &stop) {
            break;
        }
        let dwell = Duration::from_millis(u64::from(settings.scanner.dwell_ms));
        if settings.scanner.squelch_stop {
            let hold = Duration::from_millis(u64::from(settings.scanner.hold_ms));
            let t0 = Instant::now();
            let mut last_signal: Option<Instant> = None;
            loop {
                let Some(m) = weak.upgrade() else { return };
                let level = lock(&m.stats).as_ref().and_then(|s| s.channel_dbfs());
                let on = level.is_some_and(|l| l >= settings.scanner.squelch_db);
                if on {
                    last_signal = Some(Instant::now());
                }
                m.scan_on_signal.store(last_signal.is_some(), Ordering::Relaxed);
                drop(m);
                let done = match last_signal {
                    Some(t) => t.elapsed() > hold,
                    None => t0.elapsed() > dwell,
                };
                if done || !wait(Duration::from_millis(100), &stop) {
                    break;
                }
            }
        } else if !wait(dwell, &stop) {
            break;
        }
        if stop.load(Ordering::SeqCst) {
            break;
        }
        idx += 1;
    }
    // finita da sola (trasmissione, SDR spento, ingresso chiuso): si toglie e resta sull'ultima memoria
    if let Some(m) = weak.upgrade() {
        let mine = lock(&m.scan).as_ref().is_some_and(|r| Arc::ptr_eq(&r.stop, &stop));
        if mine {
            lock(&m.scan).take();
            m.scan_on_signal.store(false, Ordering::Relaxed);
            let mut tuning = lock(&m.tuning);
            if *tuning == SdrTuning::Scan {
                *tuning = SdrTuning::Memory;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_stamps() {
        assert_eq!(stamp(0), "19700101-000000");
        assert_eq!(stamp(1_765_630_000_000), "20251213-124640");
        assert!(valid_name("aurora-sdr-iq-20261213-101500-14074k.cu8"));
        assert!(valid_name("aurora-sdr-audio-20261213-101500-14074k-2.wav"));
        assert!(!valid_name("aurora-sdr-iq-x.json"), "la descrizione non si cancella da sola");
        assert!(!valid_name("altro.cu8"));
        assert!(!valid_name("aurora-sdr-../x.cu8"));
        assert!(!valid_name("aurora-sdr-a\\b.cu8"));
        assert_eq!(sidecar_of("aurora-sdr-iq-1.cu8"), "aurora-sdr-iq-1.json");
    }
}
