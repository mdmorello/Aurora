//! La chiavetta in rete: un server `rtl_tcp` (il programma di osmocom, o compatibili) manda l'IQ della sua chiavetta su TCP.
//!
//! Il protocollo (da `rtl_tcp.c` di osmocom): appena collegati il server manda 12 byte, `RTL0` + tipo di sintonizzatore + numero dei
//! guadagni (interi a 32 bit big-endian); poi solo byte cu8 alternati I, Q, senza altro. I comandi sono 5 byte: il codice e un intero a
//! 32 bit big-endian (i negativi, come i ppm, in complemento a due). Il server non risponde ai comandi.
//!
//! Il protocollo non ha nessuna autenticazione e niente cifratura: va usato solo in una rete di cui ci si fida (casa, VPN).
//! Una connessione persa (`Disconnected`) fa riprovare il thread di ricezione ogni 2 secondi: la riconnessione viene da sola.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::time::Duration;

use num_complex::Complex32;

use crate::source::{DirectMode, Gain, IqSource, SdrError, SourceFactory, SourceInfo, Tuning, cu8_to_f32};

/// Quanto si aspetta il collegamento e l'intestazione.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(3);

const CMD_FREQ: u8 = 0x01;
const CMD_RATE: u8 = 0x02;
const CMD_GAIN_MODE: u8 = 0x03;
const CMD_GAIN: u8 = 0x04;
const CMD_PPM: u8 = 0x05;
const CMD_DIRECT: u8 = 0x09;
const CMD_BIAS_TEE: u8 = 0x0e;

/// Il comando di 5 byte.
pub fn command(code: u8, param: u32) -> [u8; 5] {
    let p = param.to_be_bytes();
    [code, p[0], p[1], p[2], p[3]]
}

/// Dove sta il server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TcpTarget {
    pub host: String,
    pub port: u16,
    /// Il nome dato (per l'elenco degli ingressi); vuoto = `host:port`.
    pub name: String,
}

impl TcpTarget {
    pub fn label(&self) -> String {
        if self.name.trim().is_empty() { format!("{}:{}", self.host, self.port) } else { self.name.trim().to_string() }
    }
}

pub struct RtlTcpSource {
    stream: TcpStream,
    target: TcpTarget,
    tuner: u32,
    rate: u32,
    bytes: Vec<u8>,
    /// Un byte rimasto dall'ultima lettura (meta' campione): senza, I e Q si scambierebbero per sempre.
    odd: Option<u8>,
}

fn io_err(e: std::io::Error) -> SdrError {
    use std::io::ErrorKind::*;
    match e.kind() {
        ConnectionRefused | AddrNotAvailable | NotFound => SdrError::NotFound,
        ConnectionReset | ConnectionAborted | BrokenPipe | UnexpectedEof | NotConnected => SdrError::Disconnected,
        _ => SdrError::Io(e.to_string()),
    }
}

impl RtlTcpSource {
    /// Si collega, legge l'intestazione e imposta il server come chiesto.
    pub fn open(target: &TcpTarget, tuning: &Tuning) -> Result<RtlTcpSource, SdrError> {
        let addrs: Vec<SocketAddr> = (target.host.as_str(), target.port).to_socket_addrs().map_err(|e| SdrError::Io(format!("indirizzo non trovato: {e}")))?.collect();
        let mut last = SdrError::NotFound;
        let mut stream = None;
        for a in addrs {
            match TcpStream::connect_timeout(&a, CONNECT_TIMEOUT) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(e) => last = io_err(e),
            }
        }
        let mut stream = stream.ok_or(last)?;
        let _ = stream.set_nodelay(true);
        stream.set_read_timeout(Some(CONNECT_TIMEOUT)).map_err(io_err)?;
        let mut head = [0u8; 12];
        stream.read_exact(&mut head).map_err(|e| match e.kind() {
            std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut => SdrError::Other("il server non manda l'intestazione rtl_tcp".into()),
            _ => io_err(e),
        })?;
        if &head[0..4] != b"RTL0" {
            return Err(SdrError::Unsupported("non e' un server rtl_tcp (intestazione RTL0 mancante)".into()));
        }
        let tuner = u32::from_be_bytes([head[4], head[5], head[6], head[7]]);
        let mut src = RtlTcpSource { stream, target: target.clone(), tuner, rate: tuning.sample_rate, bytes: Vec::new(), odd: None };
        src.send(CMD_RATE, tuning.sample_rate)?;
        src.set_ppm(tuning.ppm)?;
        src.set_gain(tuning.gain)?;
        match tuning.direct {
            // automatico: lo decide il server (le versioni recenti lo fanno da sole sotto i 28,8 MHz)
            DirectMode::Auto => {}
            DirectMode::Off => src.send(CMD_DIRECT, 0)?,
            DirectMode::I => src.send(CMD_DIRECT, 1)?,
            DirectMode::Q => src.send(CMD_DIRECT, 2)?,
        }
        src.set_bias_tee(tuning.bias_tee)?;
        src.set_center(tuning.center_hz)?;
        Ok(src)
    }

    fn send(&mut self, code: u8, param: u32) -> Result<(), SdrError> {
        self.stream.write_all(&command(code, param)).map_err(io_err)
    }
}

impl IqSource for RtlTcpSource {
    fn info(&self) -> SourceInfo {
        let tuner = match self.tuner {
            5 => "R820T",
            6 => "R828D",
            1 => "E4000",
            _ => "?",
        };
        SourceInfo { name: format!("rtl_tcp {} ({tuner})", self.target.label()), direct_sampling: false, hf_upconverter: false }
    }

    fn sample_rate(&self) -> u32 {
        self.rate
    }

    fn read(&mut self, out: &mut [Complex32], timeout: Duration) -> Result<usize, SdrError> {
        self.stream.set_read_timeout(Some(timeout.max(Duration::from_millis(1)))).map_err(io_err)?;
        let have_odd = usize::from(self.odd.is_some());
        self.bytes.resize(out.len() * 2, 0);
        if let Some(b) = self.odd.take() {
            self.bytes[0] = b;
        }
        let n = match self.stream.read(&mut self.bytes[have_odd..]) {
            Ok(0) => return Err(SdrError::Disconnected),
            Ok(n) => n + have_odd,
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {
                if have_odd == 1 {
                    self.odd = Some(self.bytes[0]);
                }
                return Ok(0);
            }
            Err(e) => return Err(io_err(e)),
        };
        let samples = n / 2;
        if n % 2 == 1 {
            self.odd = Some(self.bytes[n - 1]);
        }
        for (o, b) in out.iter_mut().zip(self.bytes[..samples * 2].as_chunks::<2>().0) {
            *o = Complex32::new(cu8_to_f32(b[0]), cu8_to_f32(b[1]));
        }
        Ok(samples)
    }

    fn set_center(&mut self, hz: u64) -> Result<(), SdrError> {
        let hz = u32::try_from(hz).map_err(|_| SdrError::InvalidConfig(format!("frequenza {hz} Hz troppo alta per rtl_tcp")))?;
        self.send(CMD_FREQ, hz)
    }

    fn set_gain(&mut self, gain: Gain) -> Result<(), SdrError> {
        match gain {
            Gain::Auto => self.send(CMD_GAIN_MODE, 0),
            Gain::Manual(db) => {
                self.send(CMD_GAIN_MODE, 1)?;
                let tenths = if db.is_finite() { (db.clamp(0.0, 52.5) * 10.0).round() as u32 } else { 0 };
                self.send(CMD_GAIN, tenths)
            }
        }
    }

    fn set_ppm(&mut self, ppm: i32) -> Result<(), SdrError> {
        self.send(CMD_PPM, ppm as u32)
    }

    fn set_bias_tee(&mut self, on: bool) -> Result<(), SdrError> {
        self.send(CMD_BIAS_TEE, u32::from(on))
    }

    fn close(mut self: Box<Self>) {
        // il bias-T si spegne anche sul server; poi si chiude il collegamento
        let _ = self.set_bias_tee(false);
        let _ = self.stream.shutdown(std::net::Shutdown::Both);
    }
}

/// Apre il collegamento al server (dal thread di ricezione).
pub struct RtlTcpFactory {
    pub target: TcpTarget,
}

impl SourceFactory for RtlTcpFactory {
    fn open(&mut self, tuning: &Tuning) -> Result<Box<dyn IqSource>, SdrError> {
        RtlTcpSource::open(&self.target, tuning).map(|s| Box::new(s) as Box<dyn IqSource>)
    }
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    use super::*;
    use crate::source::f32_to_cu8;

    /// Un server rtl_tcp finto: manda l'intestazione e un tono, annota i comandi ricevuti, chiude dopo `limit` byte.
    fn fake_server(head: &'static [u8], limit: usize) -> (u16, Arc<Mutex<Vec<[u8; 5]>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let got = Arc::new(Mutex::new(Vec::new()));
        let g = Arc::clone(&got);
        std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            s.write_all(head).unwrap();
            let mut r = s.try_clone().unwrap();
            std::thread::spawn(move || {
                let mut cmd = [0u8; 5];
                while r.read_exact(&mut cmd).is_ok() {
                    g.lock().unwrap().push(cmd);
                }
            });
            let data: Vec<u8> = (0..limit / 2).flat_map(|k| {
                let z = Complex32::from_polar(0.5, k as f32 * 0.1);
                [f32_to_cu8(z.re), f32_to_cu8(z.im)]
            }).collect();
            // a pezzi dispari, per provare il byte rimasto a meta'
            for chunk in data.chunks(1_001) {
                if s.write_all(chunk).is_err() {
                    return;
                }
            }
            // la copia per i comandi tiene aperta la presa: la fine dei dati va detta esplicitamente
            let _ = s.shutdown(std::net::Shutdown::Write);
        });
        (port, got)
    }

    #[test]
    fn reads_the_header_sends_the_settings_and_keeps_i_and_q_in_order() {
        let (port, got) = fake_server(b"RTL0\0\0\0\x05\0\0\0\x1d", 40_000);
        let target = TcpTarget { host: "127.0.0.1".into(), port, name: String::new() };
        let tuning = Tuning { center_hz: 14_124_000, sample_rate: 1_440_000, gain: Gain::Manual(28.0), ppm: -3, bias_tee: false, direct: DirectMode::Q };
        let mut src = RtlTcpSource::open(&target, &tuning).unwrap();
        assert_eq!(src.info().name, format!("rtl_tcp 127.0.0.1:{port} (R820T)"));
        let mut all = Vec::new();
        let mut buf = vec![Complex32::new(0.0, 0.0); 4_096];
        let t0 = std::time::Instant::now();
        loop {
            assert!(t0.elapsed() < Duration::from_secs(20), "il server non chiude");
            match src.read(&mut buf, Duration::from_millis(200)) {
                Ok(n) => all.extend_from_slice(&buf[..n]),
                Err(e) => {
                    assert_eq!(e, SdrError::Disconnected, "fine del collegamento = scollegata (il ricevitore riprova)");
                    break;
                }
            }
        }
        assert_eq!(all.len(), 20_000);
        for (k, z) in all.iter().enumerate() {
            let want = Complex32::from_polar(0.5, k as f32 * 0.1);
            assert!((z - want).norm() < 0.02, "campione {k}: {z} invece di {want}");
        }
        let cmds = got.lock().unwrap().clone();
        assert!(cmds.contains(&command(CMD_RATE, 1_440_000)));
        assert!(cmds.contains(&command(CMD_PPM, (-3i32) as u32)));
        assert!(cmds.contains(&command(CMD_GAIN_MODE, 1)));
        assert!(cmds.contains(&command(CMD_GAIN, 280)));
        assert!(cmds.contains(&command(CMD_DIRECT, 2)));
        assert!(cmds.contains(&command(CMD_FREQ, 14_124_000)));
    }

    #[test]
    fn a_server_that_is_not_rtl_tcp_or_is_missing_is_an_error_not_a_panic() {
        let (port, _) = fake_server(b"HTTP/1.1 200", 0);
        let target = TcpTarget { host: "127.0.0.1".into(), port, name: "x".into() };
        assert!(matches!(RtlTcpSource::open(&target, &Tuning::default()), Err(SdrError::Unsupported(_))));
        // porta chiusa: nessun server
        let closed = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let target = TcpTarget { host: "127.0.0.1".into(), port: closed, name: String::new() };
        assert!(RtlTcpSource::open(&target, &Tuning::default()).is_err());
    }
}
