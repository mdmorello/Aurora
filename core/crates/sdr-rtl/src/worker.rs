//! Il thread di ricezione: apre la sorgente, legge l'IQ, lo passa alla catena e consegna l'audio a 48 kHz.
//!
//! Tutto cio' che puo' bloccarsi (apertura USB, letture, cambi di frequenza) avviene qui dentro: chi avvia il ricevitore
//! non aspetta mai. Se la chiavetta si stacca il thread lo dice e riprova ad aprirla ogni [`RETRY_EVERY`], cosi' rimetterla
//! nella presa basta a ripartire. Un arresto imprevisto del pilota (panic) non porta giu' Aurora: si ferma solo questo thread.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::JoinHandle;
use std::time::Duration;

use num_complex::Complex32;

use crate::dsp::{AUDIO_RATE, AgcMode, ChainConfig, Mode, Passband, RxChain};
use crate::source::{Gain, IqSource, SdrError, SourceFactory, SourceInfo, Tuning};

/// Riceve l'audio demodulato: campioni mono e la loro frequenza (sempre 48000). Stessa forma del ricevitore TCI di Aurora.
pub type AudioSink = Arc<dyn Fn(&[f32], u32) + Send + Sync>;
/// Riceve i cambi di stato del ricevitore.
pub type StatusSink = Arc<dyn Fn(&RxStatus) + Send + Sync>;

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
}

/// Il ricevitore in corsa; si ferma con `stop` o quando viene lasciato cadere.
pub struct RxHandle {
    stop: Arc<AtomicBool>,
    commands: Sender<RxCommand>,
    done: Receiver<()>,
    thread: Option<JoinHandle<()>>,
}

impl RxHandle {
    /// Manda un comando (non aspetta: lo esegue il thread alla prossima lettura).
    pub fn send(&self, cmd: RxCommand) {
        let _ = self.commands.send(cmd);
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
            chain.set_mode(m);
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

fn run(
    mut factory: Box<dyn SourceFactory>,
    mut config: RxConfig,
    audio: &AudioSink,
    status: &StatusSink,
    stop: &AtomicBool,
    commands: &Receiver<RxCommand>,
) {
    let mut chain = match RxChain::new(config.chain()) {
        Ok(c) => c,
        Err(e) => {
            status(&RxStatus::Failed(e.to_string()));
            return;
        }
    };
    let mut buf = vec![Complex32::new(0.0, 0.0); config.block_samples.max(256)];
    let mut out: Vec<f32> = Vec::with_capacity(buf.len() / 40 + 16);
    let mut last_error: Option<SdrError> = None;
    while !stop.load(Ordering::SeqCst) {
        // i comandi arrivati mentre la chiavetta manca valgono per la prossima apertura
        while let Ok(cmd) = commands.try_recv() {
            let _ = apply(cmd, &mut config, &mut chain, None);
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
                    }
                    other => break Some(other),
                }
            }
            match source.read(&mut buf, READ_TIMEOUT) {
                Ok(0) => {}
                Ok(n) => {
                    out.clear();
                    chain.process(&buf[..n], &mut out);
                    if !out.is_empty() {
                        audio(&out, AUDIO_RATE);
                    }
                }
                Err(e) => break Some(e),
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
