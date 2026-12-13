//! Il thread di ricezione: apre la sorgente, legge l'IQ, lo passa alla catena e consegna l'audio a 48 kHz.
//!
//! Tutto cio' che puo' bloccarsi (apertura USB, letture, cambi di frequenza) avviene qui dentro: chi avvia il ricevitore
//! non aspetta mai. Se la chiavetta si stacca il thread lo dice e riprova ad aprirla ogni [`RETRY_EVERY`], cosi' rimetterla
//! nella presa basta a ripartire. Un arresto imprevisto del pilota (panic) non porta giu' Aurora: si ferma solo questo thread.

use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use num_complex::Complex32;

use crate::dsp::{AUDIO_RATE, AgcMode, ChainConfig, CleanConfig, Mode, Passband, RxChain};
use crate::source::{DirectMode, Gain, IqSource, SdrError, SourceFactory, SourceInfo, Tuning};

/// Riceve l'audio demodulato: campioni mono e la loro frequenza (sempre 48000). Stessa forma del ricevitore TCI di Aurora.
pub type AudioSink = Arc<dyn Fn(&[f32], u32) + Send + Sync>;
/// Riceve i cambi di stato del ricevitore.
pub type StatusSink = Arc<dyn Fn(&RxStatus) + Send + Sync>;
/// Riceve l'IQ grezzo di ogni blocco letto (campioni, frequenza centrale, campioni al secondo): la registrazione e la taratura dei ppm.
/// Ritorna falso per staccarsi. Senza nessuno attaccato non costa nulla.
pub type IqTap = Box<dyn FnMut(&[Complex32], u64, u32) -> bool + Send>;
/// Ogni quanto si confrontano i campioni arrivati con quelli attesi (rete lenta, USB in difficolta').
const RATE_CHECK_EVERY: Duration = Duration::from_secs(5);
/// Sotto questa parte dei campioni attesi la sorgente e' in ritardo.
const RATE_MIN_PART: f64 = 0.9;

/// Ogni quanto si riprova ad aprire la chiavetta dopo un errore o uno scollegamento.
pub const RETRY_EVERY: Duration = Duration::from_secs(2);
/// Attesa massima di una lettura: tiene il thread pronto a fermarsi e a ricevere comandi.
const READ_TIMEOUT: Duration = Duration::from_millis(100);
/// Quanto si aspetta, alla chiusura, che il thread finisca prima di lasciarlo andare da solo.
const STOP_WAIT: Duration = Duration::from_secs(3);

/// Lo stato del ricevitore.
#[derive(Clone, Debug, PartialEq)]
pub enum RxStatus {
    Opening,
    Running(SourceInfo),
    /// Errore (chiavetta assente, staccata, occupata...): si riprova da soli.
    Retrying(SdrError),
    /// Il thread si e' fermato per un errore interno.
    Failed(String),
    Stopped,
    /// Un avviso che non ferma la ricezione (un valore rifiutato dal pilota, l'FM larga non possibile...): lo stato non cambia.
    Warning(String),
}

/// Impostazioni del ricevitore.
#[derive(Clone, Debug, PartialEq)]
pub struct RxConfig {
    /// Frequenza della portante (la "frequenza della radio", Hz).
    pub dial_hz: u64,
    /// La chiavetta si sintonizza a `dial_hz + offset_hz`: cosi' il segnale voluto sta lontano dal picco in continua al centro.
    pub offset_hz: i32,
    pub sample_rate: u32,
    pub gain: Gain,
    pub ppm: i32,
    pub bias_tee: bool,
    pub mode: Mode,
    pub passband: Passband,
    pub agc: AgcMode,
    /// Campionamento diretto (onde corte).
    pub direct: DirectMode,
    /// De-enfasi dell'FM in microsecondi (0 = spenta).
    pub deemphasis_us: f32,
    /// Squelch: soglia della potenza del canale in dBFS (`None` = spento).
    pub squelch_db: Option<f32>,
    /// Pulizia del segnale (noise blanker, riduzione del rumore, notch): spenta di base.
    pub clean: CleanConfig,
    /// Falso: il ricevitore legge e misura ma non demodula (una chiavetta tenuta pronta per un'altra banda).
    pub process: bool,
    /// Campioni IQ per lettura (16384 a 2,4 Msps = circa 7 ms).
    pub block_samples: usize,
}

impl Default for RxConfig {
    fn default() -> Self {
        RxConfig {
            dial_hz: 14_074_000,
            offset_hz: 50_000,
            sample_rate: 2_400_000,
            gain: Gain::Auto,
            ppm: 0,
            bias_tee: false,
            mode: Mode::Usb,
            passband: Passband::DIGITAL,
            agc: AgcMode::default(),
            direct: DirectMode::Auto,
            deemphasis_us: 0.0,
            squelch_db: None,
            clean: CleanConfig::default(),
            process: true,
            block_samples: 16_384,
        }
    }
}

impl RxConfig {
    fn tuning(&self) -> Tuning {
        Tuning {
            center_hz: self.center_hz(),
            sample_rate: self.sample_rate,
            gain: self.gain,
            ppm: self.ppm,
            bias_tee: self.bias_tee,
            direct: self.direct,
        }
    }

    fn center_hz(&self) -> u64 {
        (self.dial_hz as i64 + i64::from(self.offset_hz)).max(1) as u64
    }

    fn chain(&self) -> ChainConfig {
        ChainConfig {
            input_rate: self.sample_rate,
            carrier_offset_hz: self.dial_hz as f64 - self.center_hz() as f64,
            mode: self.mode,
            passband: self.passband,
            agc: self.agc,
        }
    }
}

/// Le misure del ricevitore in corsa, scritte a ogni blocco letto e lette da chi mostra lo stato (senza lucchetti).
#[derive(Debug, Default)]
pub struct RxStats {
    /// Campioni IQ letti dall'avvio (crescono finche' la chiavetta manda dati).
    samples: AtomicU64,
    /// Potenza media dell'IQ dell'ultimo blocco, in dBFS (bit di un `f32`).
    level_dbfs: AtomicU32,
    /// Parte dei campioni dell'ultimo blocco al limite del convertitore (bit di un `f32`, 0-1).
    clipped: AtomicU32,
    /// Parte del tempo passata a elaborare (catena DSP) rispetto alla durata dei campioni, media mobile (bit di un `f32`, 0-1).
    load: AtomicU32,
    /// Blocchi persi secondo il pilota (dati USB non consegnati).
    dropped: AtomicU64,
    /// Potenza del canale demodulato (dBFS, bit di un `f32`): la usa la scansione per fermarsi sui segnali.
    channel_dbfs: AtomicU32,
    /// Il ricevitore demodula (vero) o tiene solo la chiavetta pronta.
    processing: AtomicBool,
    /// Campioni al secondo arrivati nell'ultima finestra di misura (0 = non ancora misurati).
    rate_in: AtomicU32,
}

impl RxStats {
    /// Campioni letti finora.
    pub fn samples(&self) -> u64 {
        self.samples.load(Ordering::Relaxed)
    }

    /// Livello dell'ultimo blocco (dBFS) e parte dei campioni al limite; `None` prima del primo blocco.
    pub fn level(&self) -> Option<(f32, f32)> {
        if self.samples() == 0 {
            return None;
        }
        Some((f32::from_bits(self.level_dbfs.load(Ordering::Relaxed)), f32::from_bits(self.clipped.load(Ordering::Relaxed))))
    }

    /// Parte di un core usata dalla catena DSP (0-1, media degli ultimi blocchi); `None` prima del primo blocco.
    pub fn load(&self) -> Option<f32> {
        if self.samples() == 0 {
            return None;
        }
        Some(f32::from_bits(self.load.load(Ordering::Relaxed)))
    }

    /// Potenza del canale (dBFS) dell'ultimo blocco demodulato; `None` prima del primo o se il ricevitore non demodula.
    pub fn channel_dbfs(&self) -> Option<f32> {
        if self.samples() == 0 || !self.processing.load(Ordering::Relaxed) {
            return None;
        }
        Some(f32::from_bits(self.channel_dbfs.load(Ordering::Relaxed)))
    }

    /// Vero se il ricevitore demodula (falso: chiavetta tenuta pronta per un'altra banda).
    pub fn processing(&self) -> bool {
        self.processing.load(Ordering::Relaxed)
    }

    /// Campioni al secondo arrivati davvero nell'ultima misura (ogni 5 s); `None` prima.
    pub fn rate_in(&self) -> Option<u32> {
        match self.rate_in.load(Ordering::Relaxed) {
            0 => None,
            r => Some(r),
        }
    }

    pub fn set_channel_dbfs(&self, db: f32) {
        self.channel_dbfs.store(db.to_bits(), Ordering::Relaxed);
    }

    /// Blocchi persi secondo il pilota.
    pub fn dropped(&self) -> u64 {
        self.dropped.load(Ordering::Relaxed)
    }

    /// Registra il tempo di elaborazione di un blocco lungo `block_s` secondi di campioni.
    pub fn record_load(&self, busy: Duration, block_s: f64) {
        if block_s <= 0.0 {
            return;
        }
        let now = (busy.as_secs_f64() / block_s).min(1.0) as f32;
        let old = f32::from_bits(self.load.load(Ordering::Relaxed));
        // media mobile su circa 50 blocchi (un terzo di secondo a 2,4 Msps)
        let next = if old == 0.0 { now } else { old + 0.02 * (now - old) };
        self.load.store(next.to_bits(), Ordering::Relaxed);
    }

    pub fn set_dropped(&self, n: u64) {
        self.dropped.store(n, Ordering::Relaxed);
    }

    /// Registra un blocco letto.
    pub fn record(&self, block: &[Complex32]) {
        if block.is_empty() {
            return;
        }
        let (dbfs, clipped) = iq_level(block);
        self.level_dbfs.store(dbfs.to_bits(), Ordering::Relaxed);
        self.clipped.store(clipped.to_bits(), Ordering::Relaxed);
        self.samples.fetch_add(block.len() as u64, Ordering::Relaxed);
    }
}

/// Sopra questo valore (in modulo, per I o Q) un campione e' al limite del convertitore a 8 bit della chiavetta.
pub const CLIP_AT: f32 = 0.99;

/// Il livello di un blocco IQ: potenza media in dBFS (0 dBFS = un'onda piena) e parte dei campioni al limite (0-1).
pub fn iq_level(block: &[Complex32]) -> (f32, f32) {
    if block.is_empty() {
        return (-120.0, 0.0);
    }
    let mut power = 0.0f64;
    let mut clipped = 0usize;
    for z in block {
        power += f64::from(z.re * z.re + z.im * z.im);
        if z.re.abs() >= CLIP_AT || z.im.abs() >= CLIP_AT {
            clipped += 1;
        }
    }
    let mean = power / block.len() as f64;
    let dbfs = if mean > 1e-12 { (10.0 * mean.log10()) as f32 } else { -120.0 };
    (dbfs.max(-120.0), clipped as f32 / block.len() as f32)
}

/// I comandi al ricevitore in corsa.
#[derive(Clone, Debug, PartialEq)]
pub enum RxCommand {
    Dial(u64),
    Mode(Mode),
    Passband(Passband),
    Agc(AgcMode),
    Gain(Gain),
    Ppm(i32),
    BiasTee(bool),
    /// Squelch: soglia in dBFS o spento.
    Squelch(Option<f32>),
    /// De-enfasi dell'FM in microsecondi.
    Deemphasis(f32),
    /// Pulizia del segnale (noise blanker, riduzione del rumore, notch).
    Clean(CleanConfig),
    /// Demodula (vero) o tiene solo la chiavetta pronta (falso).
    Process(bool),
}

/// Il ricevitore in corsa; si ferma con `stop` o quando viene lasciato cadere.
pub struct RxHandle {
    stop: Arc<AtomicBool>,
    stats: Arc<RxStats>,
    tap: Arc<Mutex<Option<IqTap>>>,
    commands: Sender<RxCommand>,
    done: Receiver<()>,
    thread: Option<JoinHandle<()>>,
}

impl RxHandle {
    /// Manda un comando (non aspetta: lo esegue il thread alla prossima lettura).
    pub fn send(&self, cmd: RxCommand) {
        let _ = self.commands.send(cmd);
    }

    /// Le misure del ricevitore (livello, campioni letti).
    pub fn stats(&self) -> Arc<RxStats> {
        Arc::clone(&self.stats)
    }

    /// Attacca (o stacca, con `None`) chi riceve l'IQ grezzo. Falso se ce n'era gia' uno attaccato e `tap` non e' `None`.
    pub fn set_tap(&self, tap: Option<IqTap>) -> bool {
        let mut slot = self.tap.lock().unwrap_or_else(|p| p.into_inner());
        if tap.is_some() && slot.is_some() {
            return false;
        }
        *slot = tap;
        true
    }

    /// Vero se qualcuno riceve l'IQ grezzo (registrazione o taratura in corso).
    pub fn has_tap(&self) -> bool {
        self.tap.lock().map(|s| s.is_some()).unwrap_or(true)
    }

    /// Ferma il thread. Se resta bloccato nel pilota oltre qualche secondo lo si lascia andare da solo, senza aspettarlo.
    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(t) = self.thread.take() {
            match self.done.recv_timeout(STOP_WAIT) {
                Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                    let _ = t.join();
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    tracing::warn!("ricevitore SDR: il thread non si ferma, lo si lascia andare");
                }
            }
        }
    }
}

impl Drop for RxHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Avvia il ricevitore. Ritorna subito: apertura e letture avvengono nel thread `sdr-rx`.
pub fn start(
    factory: Box<dyn SourceFactory>,
    config: RxConfig,
    audio: AudioSink,
    status: StatusSink,
) -> Result<RxHandle, String> {
    // la catena si controlla subito: un'impostazione impossibile e' un errore per chi chiama, non un thread che riprova
    RxChain::new(config.chain()).map_err(|e| e.to_string())?;
    let stop = Arc::new(AtomicBool::new(false));
    let (cmd_tx, cmd_rx) = mpsc::channel();
    let (done_tx, done_rx) = mpsc::channel();
    let stop_thread = Arc::clone(&stop);
    let stats = Arc::new(RxStats::default());
    stats.processing.store(config.process, Ordering::Relaxed);
    let stats_thread = Arc::clone(&stats);
    let tap: Arc<Mutex<Option<IqTap>>> = Arc::new(Mutex::new(None));
    let tap_thread = Arc::clone(&tap);
    let thread = std::thread::Builder::new()
        .name("sdr-rx".into())
        .spawn(move || {
            let status_inner = Arc::clone(&status);
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                run(
                    factory,
                    config,
                    &audio,
                    &status_inner,
                    &stop_thread,
                    &cmd_rx,
                    &stats_thread,
                    &tap_thread,
                )
            }));
            match result {
                Ok(()) => status(&RxStatus::Stopped),
                Err(_) => status(&RxStatus::Failed(
                    "errore interno del pilota della chiavetta".into(),
                )),
            }
            let _ = done_tx.send(());
        })
        .map_err(|e| e.to_string())?;
    Ok(RxHandle {
        stop,
        stats,
        tap,
        commands: cmd_tx,
        done: done_rx,
        thread: Some(thread),
    })
}

/// Aspetta `d` controllando la richiesta di stop.
fn sleep_unless_stopped(d: Duration, stop: &AtomicBool) {
    let step = Duration::from_millis(50);
    let mut left = d;
    while !stop.load(Ordering::SeqCst) && !left.is_zero() {
        let s = left.min(step);
        std::thread::sleep(s);
        left -= s;
    }
}

/// Applica un comando: alla catena subito, alla sorgente se aperta.
fn apply(
    cmd: RxCommand,
    config: &mut RxConfig,
    chain: &mut RxChain,
    source: Option<&mut Box<dyn IqSource>>,
) -> Result<(), SdrError> {
    match cmd {
        RxCommand::Dial(hz) => {
            config.dial_hz = hz;
            if let Some(s) = source {
                s.set_center(config.center_hz())?;
            }
            // l'IQ di prima appartiene a un'altra frequenza: i filtri ripartono puliti
            chain.reset();
        }
        RxCommand::Mode(m) => {
            config.mode = m;
            if !chain.set_mode(m) {
                config.mode = Mode::Fm;
                return Err(SdrError::Unsupported("FM larga con questa frequenza di campionamento o questo spostamento: resta l'FM stretta".into()));
            }
        }
        RxCommand::Squelch(level) => {
            config.squelch_db = level;
            chain.set_squelch(level);
        }
        RxCommand::Deemphasis(us) => {
            config.deemphasis_us = us;
            chain.set_deemphasis(us);
        }
        RxCommand::Clean(c) => {
            config.clean = c;
            chain.set_clean(c);
        }
        RxCommand::Process(on) => {
            config.process = on;
            // da ferma a in uso: i filtri ripartono puliti
            chain.reset();
        }
        RxCommand::Passband(p) => {
            config.passband = p;
            chain.set_passband(p);
        }
        RxCommand::Agc(a) => {
            config.agc = a;
            chain.set_agc(a);
        }
        RxCommand::Gain(g) => {
            config.gain = g;
            if let Some(s) = source {
                s.set_gain(g)?;
            }
        }
        RxCommand::Ppm(p) => {
            config.ppm = p;
            if let Some(s) = source {
                s.set_ppm(p)?;
            }
        }
        RxCommand::BiasTee(on) => {
            config.bias_tee = on;
            if let Some(s) = source {
                s.set_bias_tee(on)?;
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn run(
    mut factory: Box<dyn SourceFactory>,
    mut config: RxConfig,
    audio: &AudioSink,
    status: &StatusSink,
    stop: &AtomicBool,
    commands: &Receiver<RxCommand>,
    stats: &RxStats,
    tap: &Mutex<Option<IqTap>>,
) {
    let mut chain = match RxChain::new(config.chain()) {
        Ok(c) => c,
        Err(e) => {
            status(&RxStatus::Failed(e.to_string()));
            return;
        }
    };
    chain.set_deemphasis(config.deemphasis_us);
    chain.set_squelch(config.squelch_db);
    chain.set_clean(config.clean);
    let rate = f64::from(config.sample_rate.max(1));
    let mut buf = vec![Complex32::new(0.0, 0.0); config.block_samples.max(256)];
    let mut out: Vec<f32> = Vec::with_capacity(buf.len() / 40 + 16);
    let mut last_error: Option<SdrError> = None;
    while !stop.load(Ordering::SeqCst) {
        // i comandi arrivati mentre la chiavetta manca valgono per la prossima apertura
        while let Ok(cmd) = commands.try_recv() {
            if let Err(e) = apply(cmd, &mut config, &mut chain, None) {
                status(&RxStatus::Warning(e.to_string()));
            }
        }
        status(&RxStatus::Opening);
        let mut source = match factory.open(&config.tuning()) {
            Ok(s) => s,
            Err(e) => {
                if last_error.as_ref() != Some(&e) {
                    tracing::info!("ricevitore SDR: {e}");
                }
                status(&RxStatus::Retrying(e.clone()));
                last_error = Some(e);
                sleep_unless_stopped(RETRY_EVERY, stop);
                continue;
            }
        };
        if source.sample_rate() != config.sample_rate {
            status(&RxStatus::Failed(format!(
                "la sorgente da' {} campioni/s invece di {}",
                source.sample_rate(),
                config.sample_rate
            )));
            source.close();
            return;
        }
        chain.reset();
        status(&RxStatus::Running(source.info()));
        let (mut window_t, mut window_n, mut slow_said) = (Instant::now(), 0u64, false);
        let failure = loop {
            if stop.load(Ordering::SeqCst) {
                break None;
            }
            let mut err = None;
            while let Ok(cmd) = commands.try_recv() {
                let was_dial = matches!(cmd, RxCommand::Dial(_));
                if let Err(e) = apply(cmd, &mut config, &mut chain, Some(&mut source)) {
                    err = Some(e);
                    break;
                }
                if was_dial {
                    // la carta del ramo (diretto, convertitore) puo' cambiare con la frequenza
                    status(&RxStatus::Running(source.info()));
                }
            }
            if let Some(e) = err {
                match e {
                    // un valore rifiutato non stacca la chiavetta: lo si dice e si va avanti
                    SdrError::InvalidConfig(_) | SdrError::Unsupported(_) => {
                        tracing::warn!("ricevitore SDR: {e}");
                        status(&RxStatus::Warning(e.to_string()));
                    }
                    other => break Some(other),
                }
            }
            match source.read(&mut buf, READ_TIMEOUT) {
                Ok(0) => {}
                Ok(n) => {
                    let t0 = Instant::now();
                    stats.record(&buf[..n]);
                    if let Ok(mut slot) = tap.try_lock()
                        && let Some(f) = slot.as_mut()
                        && !f(&buf[..n], config.center_hz(), config.sample_rate)
                    {
                        *slot = None;
                    }
                    if config.process {
                        out.clear();
                        chain.process(&buf[..n], &mut out);
                        stats.set_channel_dbfs(chain.channel_dbfs());
                    }
                    stats.processing.store(config.process, Ordering::Relaxed);
                    stats.record_load(t0.elapsed(), n as f64 / rate);
                    stats.set_dropped(source.dropped());
                    if config.process && !out.is_empty() {
                        audio(&out, AUDIO_RATE);
                    }
                    window_n += n as u64;
                }
                Err(e) => break Some(e),
            }
            // campioni arrivati contro quelli attesi: una rete o un USB che non reggono si vedono qui
            let span = window_t.elapsed();
            if span >= RATE_CHECK_EVERY {
                let got = window_n as f64 / span.as_secs_f64();
                stats.rate_in.store(got.min(f64::from(u32::MAX)).max(1.0) as u32, Ordering::Relaxed);
                let slow = got < rate * RATE_MIN_PART;
                if slow && !slow_said {
                    status(&RxStatus::Warning(format!(
                        "campioni in ritardo: arrivano {:.2} Msps invece di {:.2} (collegamento troppo lento o PC occupato)",
                        got / 1e6,
                        rate / 1e6
                    )));
                }
                slow_said = slow;
                (window_t, window_n) = (Instant::now(), 0);
            }
        };
        source.close();
        match failure {
            None => return,
            Some(e) => {
                tracing::warn!("ricevitore SDR: {e}, si riprova");
                status(&RxStatus::Retrying(e.clone()));
                last_error = Some(e);
                sleep_unless_stopped(RETRY_EVERY, stop);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_level_of_a_block_is_in_dbfs_and_counts_the_clipped_samples() {
        // onda piena: 0 dBFS; a meta' ampiezza: -6 dBFS; nessun campione al limite
        let full: Vec<Complex32> = (0..1000).map(|k| Complex32::from_polar(0.98, k as f32 * 0.1)).collect();
        let (db, clip) = iq_level(&full);
        assert!((db - 20.0 * 0.98f32.log10()).abs() < 0.01, "{db}");
        assert_eq!(clip, 0.0);
        let half: Vec<Complex32> = full.iter().map(|z| z * 0.5).collect();
        assert!((iq_level(&half).0 - (db - 6.02)).abs() < 0.05);
        // un campione su dieci al limite
        let mut hot = half.clone();
        for z in hot.iter_mut().step_by(10) {
            *z = Complex32::new(1.0, 0.0);
        }
        assert!((iq_level(&hot).1 - 0.1).abs() < 1e-6);
        assert_eq!(iq_level(&[]).0, -120.0);
        assert_eq!(iq_level(&[Complex32::new(0.0, 0.0); 8]).0, -120.0);
        let stats = RxStats::default();
        assert_eq!(stats.level(), None, "niente misura prima del primo blocco");
        stats.record(&half);
        stats.record(&half);
        assert_eq!(stats.samples(), 2000);
        let (lv, cl) = stats.level().unwrap();
        assert!((lv - iq_level(&half).0).abs() < 1e-6 && cl == 0.0);
    }
}
