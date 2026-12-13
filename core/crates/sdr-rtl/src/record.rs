//! Registrazione dell'IQ grezzo (cu8 o cf32, come li leggono `rtl_sdr` e la sorgente a file) e dell'audio demodulato (WAV).
//!
//! - L'IQ arriva dal thread di ricezione, che non deve mai aspettare il disco: i blocchi passano a un thread `sdr-rec` da una coda
//!   limitata; se il disco non regge i blocchi in piu' si contano come persi invece di rallentare la ricezione.
//! - Limiti di spazio e di durata: raggiunto uno dei due la registrazione si chiude da sola. Un errore di scrittura la chiude e si dice.
//! - Il file IQ e' grezzo (nessuna intestazione dentro, cosi' lo aprono anche gli altri programmi); frequenza, campionamento e formato
//!   stanno in un file di descrizione accanto, scritto da chi chiama.

use std::fs::File;
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use num_complex::Complex32;

use crate::fake::IqFormat;
use crate::source::f32_to_cu8;

/// Quanti blocchi possono aspettare il disco (circa 1 s a 2,4 Msps con blocchi da 16384 campioni).
const QUEUE_BLOCKS: usize = 160;

/// A che punto e' una registrazione (letto senza lucchetti da chi mostra lo stato).
#[derive(Debug, Default)]
pub struct RecState {
    pub bytes: AtomicU64,
    pub samples: AtomicU64,
    /// Blocchi persi perche' il disco non stava dietro.
    pub dropped: AtomicU64,
    /// La registrazione e' finita (limite raggiunto, errore o fermata).
    pub finished: AtomicBool,
    pub error: Mutex<Option<String>>,
}

impl RecState {
    pub fn error(&self) -> Option<String> {
        self.error.lock().map(|e| e.clone()).unwrap_or(None)
    }

    fn fail(&self, e: String) {
        if let Ok(mut slot) = self.error.lock() {
            slot.get_or_insert(e);
        }
        self.finished.store(true, Ordering::SeqCst);
    }
}

/// La registrazione dell'IQ: si nutre dal thread di ricezione con [`IqRecorder::push`].
pub struct IqRecorder {
    tx: Option<SyncSender<Vec<u8>>>,
    thread: Option<JoinHandle<()>>,
    state: Arc<RecState>,
    format: IqFormat,
    max_bytes: u64,
    max_samples: u64,
    queued_bytes: u64,
    queued_samples: u64,
}

fn writer_loop(rx: Receiver<Vec<u8>>, mut out: BufWriter<File>, state: Arc<RecState>) {
    for block in rx {
        if let Err(e) = out.write_all(&block) {
            state.fail(format!("scrittura del file non riuscita: {e}"));
            return;
        }
        state.bytes.fetch_add(block.len() as u64, Ordering::Relaxed);
    }
    if let Err(e) = out.flush() {
        state.fail(format!("scrittura del file non riuscita: {e}"));
    }
}

impl IqRecorder {
    /// Crea il file e avvia il thread che scrive. `max_bytes` e `max_seconds` sono i limiti (raggiunto uno si chiude).
    pub fn start(path: &Path, format: IqFormat, rate: u32, max_bytes: u64, max_seconds: u64) -> std::io::Result<IqRecorder> {
        let file = File::create(path)?;
        let out = BufWriter::with_capacity(1 << 20, file);
        let (tx, rx) = mpsc::sync_channel::<Vec<u8>>(QUEUE_BLOCKS);
        let state = Arc::new(RecState::default());
        let st = Arc::clone(&state);
        let thread = std::thread::Builder::new().name("sdr-rec".into()).spawn(move || writer_loop(rx, out, st))?;
        Ok(IqRecorder {
            tx: Some(tx),
            thread: Some(thread),
            state,
            format,
            max_bytes: max_bytes.max(1),
            max_samples: max_seconds.saturating_mul(u64::from(rate)).max(1),
            queued_bytes: 0,
            queued_samples: 0,
        })
    }

    pub fn state(&self) -> Arc<RecState> {
        Arc::clone(&self.state)
    }

    /// Aggiunge un blocco. Falso quando la registrazione e' finita (limite, errore): chi chiama la stacca.
    pub fn push(&mut self, block: &[Complex32]) -> bool {
        if self.state.finished.load(Ordering::SeqCst) {
            return false;
        }
        let Some(tx) = &self.tx else { return false };
        let per = self.format.bytes_per_sample() as u64;
        let room = ((self.max_bytes - self.queued_bytes.min(self.max_bytes)) / per).min(self.max_samples - self.queued_samples.min(self.max_samples));
        let n = (block.len() as u64).min(room) as usize;
        if n > 0 {
            let mut bytes = Vec::with_capacity(n * per as usize);
            for z in &block[..n] {
                match self.format {
                    IqFormat::Cu8 => {
                        bytes.push(f32_to_cu8(z.re));
                        bytes.push(f32_to_cu8(z.im));
                    }
                    IqFormat::Cf32 => {
                        bytes.extend_from_slice(&z.re.to_le_bytes());
                        bytes.extend_from_slice(&z.im.to_le_bytes());
                    }
                }
            }
            match tx.try_send(bytes) {
                Ok(()) => {
                    self.queued_bytes += n as u64 * per;
                    self.queued_samples += n as u64;
                    self.state.samples.store(self.queued_samples, Ordering::Relaxed);
                }
                Err(TrySendError::Full(_)) => {
                    self.state.dropped.fetch_add(1, Ordering::Relaxed);
                }
                Err(TrySendError::Disconnected(_)) => {
                    self.state.finished.store(true, Ordering::SeqCst);
                    return false;
                }
            }
        }
        if self.queued_bytes >= self.max_bytes || self.queued_samples >= self.max_samples {
            self.finish();
            return false;
        }
        true
    }

    /// Chiude: aspetta che il thread scriva quello che ha in coda (al massimo qualche secondo).
    pub fn finish(&mut self) {
        self.tx = None;
        if let Some(t) = self.thread.take() {
            let deadline = std::time::Instant::now() + Duration::from_secs(5);
            while !t.is_finished() && std::time::Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(10));
            }
            if t.is_finished() {
                let _ = t.join();
            } else {
                tracing::warn!("registrazione SDR: il disco non finisce di scrivere, si lascia andare");
            }
        }
        self.state.finished.store(true, Ordering::SeqCst);
    }
}

impl Drop for IqRecorder {
    fn drop(&mut self) {
        self.finish();
    }
}

/// Un file WAV mono a 16 bit; le lunghezze nell'intestazione si scrivono alla chiusura.
pub struct WavWriter {
    out: Option<BufWriter<File>>,
    path: PathBuf,
    rate: u32,
    samples: u64,
    max_samples: u64,
    max_bytes: u64,
    error: Option<String>,
}

const WAV_HEADER: u64 = 44;

impl WavWriter {
    pub fn create(path: &Path, rate: u32, max_bytes: u64, max_seconds: u64) -> std::io::Result<WavWriter> {
        let mut out = BufWriter::with_capacity(1 << 16, File::create(path)?);
        out.write_all(&wav_header(rate, 0))?;
        Ok(WavWriter { out: Some(out), path: path.to_path_buf(), rate, samples: 0, max_samples: max_seconds.saturating_mul(u64::from(rate)).max(1), max_bytes: max_bytes.max(WAV_HEADER + 2), error: None })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn samples(&self) -> u64 {
        self.samples
    }

    pub fn bytes(&self) -> u64 {
        WAV_HEADER + self.samples * 2
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// Aggiunge l'audio. Falso quando e' finita (limite o errore).
    pub fn push(&mut self, audio: &[f32]) -> bool {
        let Some(out) = self.out.as_mut() else { return false };
        let room = ((self.max_bytes - WAV_HEADER) / 2).min(self.max_samples).saturating_sub(self.samples);
        let n = (audio.len() as u64).min(room) as usize;
        let mut buf = Vec::with_capacity(n * 2);
        for &x in &audio[..n] {
            let v = if x.is_finite() { (x.clamp(-1.0, 1.0) * 32_767.0).round() as i16 } else { 0 };
            buf.extend_from_slice(&v.to_le_bytes());
        }
        if let Err(e) = out.write_all(&buf) {
            self.error = Some(format!("scrittura del file non riuscita: {e}"));
            self.finish();
            return false;
        }
        self.samples += n as u64;
        if n < audio.len() || self.samples >= self.max_samples || self.bytes() >= self.max_bytes {
            self.finish();
            return false;
        }
        true
    }

    /// Chiude e scrive le lunghezze nell'intestazione.
    pub fn finish(&mut self) {
        let Some(mut out) = self.out.take() else { return };
        let r = (|| -> std::io::Result<()> {
            out.flush()?;
            let mut f = out.into_inner().map_err(|e| e.into_error())?;
            f.seek(SeekFrom::Start(0))?;
            f.write_all(&wav_header(self.rate, self.samples))?;
            f.flush()
        })();
        if let Err(e) = r {
            self.error.get_or_insert(format!("chiusura del file non riuscita: {e}"));
        }
    }
}

impl Drop for WavWriter {
    fn drop(&mut self) {
        self.finish();
    }
}

fn wav_header(rate: u32, samples: u64) -> [u8; 44] {
    let data = (samples * 2).min(u64::from(u32::MAX) - 36) as u32;
    let mut h = [0u8; 44];
    h[0..4].copy_from_slice(b"RIFF");
    h[4..8].copy_from_slice(&(36 + data).to_le_bytes());
    h[8..12].copy_from_slice(b"WAVE");
    h[12..16].copy_from_slice(b"fmt ");
    h[16..20].copy_from_slice(&16u32.to_le_bytes());
    h[20..22].copy_from_slice(&1u16.to_le_bytes());
    h[22..24].copy_from_slice(&1u16.to_le_bytes());
    h[24..28].copy_from_slice(&rate.to_le_bytes());
    h[28..32].copy_from_slice(&(rate * 2).to_le_bytes());
    h[32..34].copy_from_slice(&2u16.to_le_bytes());
    h[34..36].copy_from_slice(&16u16.to_le_bytes());
    h[36..40].copy_from_slice(b"data");
    h[40..44].copy_from_slice(&data.to_le_bytes());
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::FileSource;
    use crate::source::IqSource;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("aurora-sdr-rec-{name}-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&d);
        d
    }

    /// L'IQ registrato in cu8 e riletto dalla sorgente a file torna uguale (a meno del passo di 1/127,5), e il limite di spazio chiude.
    #[test]
    fn iq_written_and_read_back_and_the_size_limit_stops() {
        let d = dir("iq");
        let path = d.join("prova.cu8");
        let block: Vec<Complex32> = (0..10_000).map(|k| Complex32::from_polar(0.5, k as f32 * 0.01)).collect();
        let mut rec = IqRecorder::start(&path, IqFormat::Cu8, 2_400_000, 30_000, 60).unwrap();
        assert!(rec.push(&block));
        assert!(!rec.push(&block), "15 000 campioni cu8 = 30 000 byte: limite raggiunto");
        rec.finish();
        assert_eq!(std::fs::metadata(&path).unwrap().len(), 30_000);
        let mut src = FileSource::open(&path, IqFormat::Cu8, 2_400_000, false).unwrap();
        let mut back = vec![Complex32::new(0.0, 0.0); 10_000];
        assert_eq!(src.read(&mut back, Duration::from_millis(10)).unwrap(), 10_000);
        assert!(back.iter().zip(&block).all(|(a, b)| (a - b).norm() < 0.01));
        // a fine file niente errori (il ricevitore non riprova da capo): solo campioni finiti
        let mut rest = vec![Complex32::new(0.0, 0.0); 10_000];
        assert_eq!(src.read(&mut rest, Duration::from_millis(1)).unwrap(), 5_000);
        assert_eq!(src.read(&mut rest, Duration::from_millis(1)).unwrap(), 0);
        assert!(src.ended());
        // cf32 con il limite di durata
        let path = d.join("prova.cf32");
        let mut rec = IqRecorder::start(&path, IqFormat::Cf32, 1_000, 1 << 30, 2).unwrap();
        assert!(rec.push(&block[..1_500]));
        assert!(!rec.push(&block[..1_500]), "2 s a 1000 campioni/s");
        drop(rec);
        assert_eq!(std::fs::metadata(&path).unwrap().len(), 2_000 * 8);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_wav_has_a_valid_header_and_stops_at_the_limit() {
        let d = dir("wav");
        let path = d.join("prova.wav");
        let mut w = WavWriter::create(&path, 48_000, 1 << 30, 1).unwrap();
        assert!(w.push(&vec![0.25f32; 30_000]));
        assert!(!w.push(&vec![0.25f32; 30_000]), "un secondo al massimo");
        w.finish();
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(bytes.len(), 44 + 48_000 * 2);
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(u32::from_le_bytes([bytes[40], bytes[41], bytes[42], bytes[43]]), 96_000);
        assert_eq!(i16::from_le_bytes([bytes[44], bytes[45]]), 8_192);
        let _ = std::fs::remove_dir_all(&d);
    }
}
