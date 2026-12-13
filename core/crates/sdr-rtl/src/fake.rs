//! Sorgenti finte per provare tutto senza chiavetta: un generatore di segnali sintetici e la lettura di un file IQ registrato.

use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::Duration;

use num_complex::Complex32;

use crate::source::{Gain, IqSource, SdrError, SourceFactory, SourceInfo, Tuning, cu8_to_f32};

/// Un segnale del generatore. Le frequenze sono quelle vere in radiofrequenza: cambiando la frequenza centrale il segnale si
/// sposta nell'IQ come con la chiavetta.
#[derive(Clone, Debug)]
pub enum SynthSignal {
    /// Portante pura.
    Tone { rf_hz: f64, amplitude: f32 },
    /// Un segnale complesso gia' pronto in banda base (fase e ampiezza campionate a `track_rate`), messo a `rf_hz`
    /// a partire da `start_s` secondi. Fase e ampiezza si interpolano linearmente: va bene per modulazioni lisce (FT8, GFSK).
    Track {
        rf_hz: f64,
        start_s: f64,
        track_rate: f64,
        phase: Vec<f64>,
        amplitude: Vec<f32>,
    },
}

/// Generatore pseudo-casuale semplice (per il rumore), sempre uguale a parita' di seme.
struct Rng(u64);

impl Rng {
    fn next_f64(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }

    fn gauss(&mut self) -> f64 {
        let u1 = self.next_f64().max(1e-300);
        let u2 = self.next_f64();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
}

/// Generatore di IQ sintetici.
pub struct SynthSource {
    rate: u32,
    center_hz: u64,
    signals: Vec<SynthSignal>,
    noise_rms: f32,
    rng: Rng,
    sample: u64,
    /// Dopo quanti campioni la "chiavetta" si stacca (per provare lo scollegamento a caldo).
    disconnect_after: Option<u64>,
    /// Se vero, `read` aspetta il tempo reale dei campioni (come la chiavetta).
    realtime: bool,
    started: std::time::Instant,
    /// Errore vero dell'oscillatore (ppm) e correzione chiesta: come una chiavetta vera, un quarzo veloce di `e` ppm mette i segnali
    /// `(e - correzione) * f` piu' in basso.
    ppm_error: f64,
    ppm_applied: i32,
    /// Impulsi (scintille): ogni quanti campioni e con che ampiezza.
    impulses: Option<(u64, f32)>,
}

impl SynthSource {
    pub fn new(rate: u32, center_hz: u64) -> Self {
        SynthSource {
            rate: rate.max(1),
            center_hz,
            signals: Vec::new(),
            noise_rms: 0.0,
            rng: Rng(0x5EED),
            sample: 0,
            disconnect_after: None,
            realtime: false,
            started: std::time::Instant::now(),
            ppm_error: 0.0,
            ppm_applied: 0,
            impulses: None,
        }
    }

    /// L'oscillatore sbaglia di `ppm` (la correzione si chiede con `set_ppm`, come alla chiavetta vera).
    pub fn with_ppm_error(mut self, ppm: f64) -> Self {
        self.ppm_error = ppm;
        self
    }

    /// Un impulso forte ogni `every` campioni (disturbo a scintille).
    pub fn with_impulses(mut self, every: u64, amplitude: f32) -> Self {
        self.impulses = Some((every.max(1), amplitude));
        self
    }

    pub fn with_signal(mut self, s: SynthSignal) -> Self {
        self.signals.push(s);
        self
    }

    /// Rumore gaussiano complesso con questo valore efficace per componente.
    pub fn with_noise(mut self, rms: f32, seed: u64) -> Self {
        self.noise_rms = rms;
        self.rng = Rng(seed);
        self
    }

    pub fn with_disconnect_after(mut self, samples: u64) -> Self {
        self.disconnect_after = Some(samples);
        self
    }

    pub fn realtime(mut self, on: bool) -> Self {
        self.realtime = on;
        self
    }

    /// Riempie `out` con i prossimi campioni.
    pub fn generate(&mut self, out: &mut [Complex32]) {
        let rate = f64::from(self.rate);
        // il centro vero, con l'errore dell'oscillatore non corretto
        let center = self.center_hz as f64 * (1.0 + (self.ppm_error - f64::from(self.ppm_applied)) * 1e-6);
        for o in out.iter_mut() {
            *o = Complex32::new(0.0, 0.0);
        }
        for s in &self.signals {
            match s {
                SynthSignal::Tone { rf_hz, amplitude } => {
                    let w = 2.0 * std::f64::consts::PI * (rf_hz - center) / rate;
                    for (k, o) in out.iter_mut().enumerate() {
                        // fase calcolata dal numero assoluto del campione: nessun accumulo di errori
                        let ph =
                            (w * (self.sample + k as u64) as f64) % (2.0 * std::f64::consts::PI);
                        *o += Complex32::new(ph.cos() as f32, ph.sin() as f32) * *amplitude;
                    }
                }
                SynthSignal::Track {
                    rf_hz,
                    start_s,
                    track_rate,
                    phase,
                    amplitude,
                } => {
                    let w = 2.0 * std::f64::consts::PI * (rf_hz - center);
                    let len = phase.len().min(amplitude.len());
                    if len < 2 {
                        continue;
                    }
                    for (k, o) in out.iter_mut().enumerate() {
                        let t = (self.sample + k as u64) as f64 / rate;
                        let x = (t - start_s) * track_rate;
                        if x < 0.0 || x >= (len - 1) as f64 {
                            continue;
                        }
                        let i = x as usize;
                        let f = x - i as f64;
                        let ph = phase[i]
                            + (phase[i + 1] - phase[i]) * f
                            + (w * t) % (2.0 * std::f64::consts::PI);
                        let a = f64::from(amplitude[i])
                            + f64::from(amplitude[i + 1] - amplitude[i]) * f;
                        *o += Complex32::new((a * ph.cos()) as f32, (a * ph.sin()) as f32);
                    }
                }
            }
        }
        if self.noise_rms > 0.0 {
            let r = f64::from(self.noise_rms);
            for o in out.iter_mut() {
                *o += Complex32::new((r * self.rng.gauss()) as f32, (r * self.rng.gauss()) as f32);
            }
        }
        if let Some((every, amp)) = self.impulses {
            for (k, o) in out.iter_mut().enumerate() {
                let n = self.sample + k as u64;
                // un impulso di 4 campioni
                if n % every < 4 {
                    *o += Complex32::new(amp, -amp * 0.5);
                }
            }
        }
        self.sample += out.len() as u64;
    }
}

impl IqSource for SynthSource {
    fn info(&self) -> SourceInfo {
        SourceInfo {
            name: "generatore sintetico".into(),
            direct_sampling: false,
            hf_upconverter: false,
        }
    }

    fn sample_rate(&self) -> u32 {
        self.rate
    }

    fn read(&mut self, out: &mut [Complex32], timeout: Duration) -> Result<usize, SdrError> {
        if let Some(limit) = self.disconnect_after
            && self.sample >= limit
        {
            return Err(SdrError::Disconnected);
        }
        let mut n = out.len();
        if let Some(limit) = self.disconnect_after {
            n = n.min((limit - self.sample) as usize);
        }
        if self.realtime {
            // non si va piu' avanti del tempo reale: si aspetta (al massimo `timeout`) che i campioni "arrivino"
            let due = std::time::Duration::from_secs_f64(
                (self.sample + n as u64) as f64 / f64::from(self.rate),
            );
            let now = self.started.elapsed();
            if due > now {
                let wait = due - now;
                if wait > timeout {
                    std::thread::sleep(timeout);
                    return Ok(0);
                }
                std::thread::sleep(wait);
            }
        }
        self.generate(&mut out[..n]);
        Ok(n)
    }

    fn set_center(&mut self, hz: u64) -> Result<(), SdrError> {
        self.center_hz = hz;
        Ok(())
    }

    fn set_gain(&mut self, _gain: Gain) -> Result<(), SdrError> {
        Ok(())
    }

    fn set_ppm(&mut self, ppm: i32) -> Result<(), SdrError> {
        self.ppm_applied = ppm;
        Ok(())
    }

    fn set_bias_tee(&mut self, _on: bool) -> Result<(), SdrError> {
        Ok(())
    }
}

/// Il formato di un file IQ registrato.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IqFormat {
    /// Byte senza segno alternati I, Q (come `rtl_sdr` li scrive).
    Cu8,
    /// `f32` little endian alternati I, Q.
    Cf32,
}

impl IqFormat {
    /// Byte per campione IQ.
    pub fn bytes_per_sample(self) -> usize {
        match self {
            IqFormat::Cu8 => 2,
            IqFormat::Cf32 => 8,
        }
    }
}

/// Legge un file IQ registrato, a ripetizione se `looped`, al ritmo del tempo reale se `realtime`.
pub struct FileSource {
    path: PathBuf,
    reader: BufReader<File>,
    format: IqFormat,
    rate: u32,
    looped: bool,
    bytes: Vec<u8>,
    /// Al ritmo del tempo reale (come la chiavetta) invece che alla velocita' del disco.
    realtime: bool,
    sent: u64,
    started: std::time::Instant,
    /// Il file e' finito (senza ripetizione): da qui in poi niente campioni, senza errori.
    ended: bool,
}

impl FileSource {
    pub fn open(
        path: &Path,
        format: IqFormat,
        rate: u32,
        looped: bool,
    ) -> Result<FileSource, SdrError> {
        let file =
            File::open(path).map_err(|e| SdrError::Io(format!("{}: {e}", path.display())))?;
        Ok(FileSource {
            path: path.to_path_buf(),
            reader: BufReader::new(file),
            format,
            rate: rate.max(1),
            looped,
            bytes: Vec::new(),
            realtime: false,
            sent: 0,
            started: std::time::Instant::now(),
            ended: false,
        })
    }

    /// I campioni escono al ritmo del tempo reale (per riascoltare una registrazione come se fosse la chiavetta).
    pub fn realtime(mut self, on: bool) -> Self {
        self.realtime = on;
        self.started = std::time::Instant::now();
        self
    }

    /// Vero quando il file (senza ripetizione) e' finito.
    pub fn ended(&self) -> bool {
        self.ended
    }
}

impl IqSource for FileSource {
    fn info(&self) -> SourceInfo {
        SourceInfo {
            name: format!("file {}", self.path.display()),
            direct_sampling: false,
            hf_upconverter: false,
        }
    }

    fn sample_rate(&self) -> u32 {
        self.rate
    }

    fn read(&mut self, out: &mut [Complex32], timeout: Duration) -> Result<usize, SdrError> {
        if self.ended {
            // finito: nessun errore (il ricevitore non deve riprovare a riaprirlo), solo silenzio
            std::thread::sleep(timeout);
            return Ok(0);
        }
        let per = self.format.bytes_per_sample();
        let mut want = out.len();
        if self.realtime {
            // non piu' avanti del tempo reale: si aspetta al massimo `timeout`
            let due = Duration::from_secs_f64((self.sent + want as u64) as f64 / f64::from(self.rate));
            let now = self.started.elapsed();
            if due > now {
                let wait = due - now;
                if wait > timeout {
                    std::thread::sleep(timeout);
                    let ahead = (now + timeout).as_secs_f64() * f64::from(self.rate);
                    want = (ahead as u64).saturating_sub(self.sent).min(want as u64) as usize;
                    if want == 0 {
                        return Ok(0);
                    }
                } else {
                    std::thread::sleep(wait);
                }
            }
        }
        let out = &mut out[..want];
        self.bytes.resize(out.len() * per, 0);
        let mut got = 0;
        while got < self.bytes.len() {
            let n = self
                .reader
                .read(&mut self.bytes[got..])
                .map_err(|e| SdrError::Io(e.to_string()))?;
            if n == 0 {
                if self.looped && got == 0 {
                    self.reader
                        .seek(SeekFrom::Start(0))
                        .map_err(|e| SdrError::Io(e.to_string()))?;
                    let again = self
                        .reader
                        .read(&mut self.bytes[got..])
                        .map_err(|e| SdrError::Io(e.to_string()))?;
                    if again == 0 {
                        return Err(SdrError::Io("file vuoto".into()));
                    }
                    got += again;
                    continue;
                }
                break;
            }
            got += n;
        }
        let samples = got / per;
        if samples == 0 {
            self.ended = true;
            return Ok(0);
        }
        self.sent += samples as u64;
        for (o, b) in out
            .iter_mut()
            .zip(self.bytes[..samples * per].chunks_exact(per))
        {
            *o = match self.format {
                IqFormat::Cu8 => Complex32::new(cu8_to_f32(b[0]), cu8_to_f32(b[1])),
                IqFormat::Cf32 => Complex32::new(
                    f32::from_le_bytes([b[0], b[1], b[2], b[3]]),
                    f32::from_le_bytes([b[4], b[5], b[6], b[7]]),
                ),
            };
        }
        Ok(samples)
    }

    fn set_center(&mut self, _hz: u64) -> Result<(), SdrError> {
        Ok(())
    }

    fn set_gain(&mut self, _gain: Gain) -> Result<(), SdrError> {
        Ok(())
    }

    fn set_ppm(&mut self, _ppm: i32) -> Result<(), SdrError> {
        Ok(())
    }

    fn set_bias_tee(&mut self, _on: bool) -> Result<(), SdrError> {
        Ok(())
    }
}

/// Fabbrica che restituisce ogni volta una sorgente costruita da una funzione (per le prove: generatore o file).
pub struct FnFactory<F>(pub F);

impl<F> SourceFactory for FnFactory<F>
where
    F: FnMut(&Tuning) -> Result<Box<dyn IqSource>, SdrError> + Send,
{
    fn open(&mut self, tuning: &Tuning) -> Result<Box<dyn IqSource>, SdrError> {
        (self.0)(tuning)
    }
}
