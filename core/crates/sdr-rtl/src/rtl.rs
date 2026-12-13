//! La chiavetta RTL-SDR vera (RTL2832U con sintonizzatore R820T/R828D: Blog V3, Blog V4 e compatibili).
//!
//! Sotto c'e' il pilota `rtlsdr-nusb` (Rust puro, WinUSB su Windows, usbfs su Linux con distacco del driver del kernel):
//! gli errori arrivano come `Result`, un sintonizzatore sconosciuto e' un errore e non un arresto del programma.
//!
//! Regola sulle onde corte:
//! - V4: ha un convertitore HF suo, il pilota lo usa da solo sotto i 28,8 MHz; il campionamento diretto resta spento;
//! - V3 e compatibili: sotto i 28,8 MHz il sintonizzatore non arriva, si usa il campionamento diretto sul ramo Q
//!   (quello cablato sulla V3); sopra si torna al sintonizzatore da soli. La soglia e' quella del pilota (28,8 MHz, il quarzo):
//!   i 10 m (28,0-28,8 MHz) sulla V3 passano quindi dal campionamento diretto.

use std::time::Duration;

use num_complex::Complex32;
use rtlsdr_nusb::{
    Device, DirectSampling, ErrorKind, GainConfig, MaybeFuture, RxStream, TunerKind,
};

use crate::source::{
    DeviceEntry, DeviceSelector, DirectMode, Gain, IqSource, SdrError, SourceFactory, SourceInfo, Tuning,
};

/// Sotto questa frequenza (Hz) la V3 usa il campionamento diretto e la V4 il convertitore HF.
pub const HF_LIMIT_HZ: u64 = 28_800_000;

fn map_err(e: rtlsdr_nusb::Error) -> SdrError {
    match e.kind() {
        ErrorKind::NotFound => SdrError::NotFound,
        ErrorKind::DeviceDisconnected => SdrError::Disconnected,
        ErrorKind::Busy => SdrError::Busy,
        ErrorKind::Unsupported => SdrError::Unsupported(e.to_string()),
        ErrorKind::InvalidConfig => SdrError::InvalidConfig(e.to_string()),
        ErrorKind::DeviceClosed | ErrorKind::StreamClosed => SdrError::Disconnected,
        ErrorKind::Usb | ErrorKind::Other => SdrError::Other(e.to_string()),
        _ => SdrError::Other(e.to_string()),
    }
}

fn gain_config(g: Gain) -> GainConfig {
    match g {
        Gain::Auto => GainConfig::Auto,
        Gain::Manual(db) => GainConfig::Manual(if db.is_finite() {
            db.clamp(0.0, 52.5)
        } else {
            0.0
        }),
    }
}

/// Le chiavette collegate (senza aprirle).
pub fn list_devices() -> Result<Vec<DeviceEntry>, SdrError> {
    let list = Device::list().wait().map_err(map_err)?;
    Ok(list
        .into_iter()
        .map(|d| {
            let name = match (d.manufacturer.as_deref(), d.product.as_deref()) {
                (Some(m), Some(p)) => format!("{m} {p}"),
                (None, Some(p)) => p.to_string(),
                _ => format!("RTL-SDR {:04x}:{:04x}", d.vid, d.pid),
            };
            DeviceEntry {
                index: d.index,
                name,
                serial: d.serial,
            }
        })
        .collect())
}

pub struct RtlSource {
    device: Device,
    stream: Option<RxStream>,
    v4: bool,
    tuner: TunerKind,
    center_hz: u64,
    sample_rate: u32,
    /// Il campionamento diretto chiesto al pilota (`Off` = solo sintonizzatore).
    direct: DirectSampling,
}

impl RtlSource {
    /// Apre la chiavetta scelta e la imposta come chiesto. Si chiama dal thread di ricezione: puo' bloccarsi.
    pub fn open(selector: &DeviceSelector, tuning: &Tuning) -> Result<RtlSource, SdrError> {
        // si apre a 100 MHz senza campionamento diretto (vale per tutte), poi si sa se e' una V4 e si imposta il resto
        let builder = Device::builder()
            .frequency_hz(100_000_000)
            .sample_rate_hz(tuning.sample_rate)
            .gain(gain_config(tuning.gain));
        let builder = match selector {
            DeviceSelector::First => builder,
            DeviceSelector::Index(i) => builder.index(*i),
            DeviceSelector::Serial(s) => builder.serial(s.clone()),
        };
        let device = builder.open().wait().map_err(map_err)?;
        let info = device.info().clone();
        let mut src = RtlSource {
            device,
            stream: None,
            v4: info.rtl_sdr_blog_v4,
            tuner: info.tuner,
            center_hz: 100_000_000,
            sample_rate: tuning.sample_rate,
            direct: direct_sampling_policy(info.rtl_sdr_blog_v4, tuning.direct),
        };
        src.device
            .set_correction_ppm(tuning.ppm)
            .wait()
            .map_err(map_err)?;
        src.device
            .set_bias_tee(tuning.bias_tee)
            .wait()
            .map_err(map_err)?;
        // a 100 MHz il cambio di ramo e' sempre valido; da qui in poi il pilota passa da solo tra sintonizzatore e
        // campionamento diretto (V3) secondo la frequenza
        src.device
            .set_direct_sampling(direct_sampling_policy(src.v4, tuning.direct))
            .wait()
            .map_err(map_err)?;
        src.set_center(tuning.center_hz)?;
        let mut stream = src.device.rx_stream().map_err(map_err)?;
        stream.start().wait().map_err(map_err)?;
        src.stream = Some(stream);
        Ok(src)
    }
}

/// Il campionamento diretto da chiedere al pilota. V4: sempre spento (ha il convertitore HF e il pilota lo usa da solo; un ramo forzato
/// lo scavalcherebbe). V3 e compatibili: di base il ramo Q, usato dal pilota solo sotto i 28,8 MHz; oppure quello scelto (I, Q, mai).
pub fn direct_sampling_policy(v4: bool, wanted: DirectMode) -> DirectSampling {
    if v4 {
        return DirectSampling::Off;
    }
    match wanted {
        DirectMode::Auto | DirectMode::Q => DirectSampling::Q,
        DirectMode::I => DirectSampling::I,
        DirectMode::Off => DirectSampling::Off,
    }
}

impl IqSource for RtlSource {
    fn info(&self) -> SourceInfo {
        let tuner = match self.tuner {
            TunerKind::R820T => "R820T",
            TunerKind::R828D => "R828D",
            #[allow(unreachable_patterns)]
            _ => "?",
        };
        let model = if self.v4 {
            "RTL-SDR Blog V4"
        } else {
            "RTL-SDR"
        };
        let hf = self.center_hz < HF_LIMIT_HZ;
        SourceInfo {
            name: format!("{model} ({tuner})"),
            direct_sampling: hf && !self.v4 && self.direct != DirectSampling::Off,
            hf_upconverter: hf && self.v4,
        }
    }

    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn read(&mut self, out: &mut [Complex32], timeout: Duration) -> Result<usize, SdrError> {
        let stream = self.stream.as_mut().ok_or(SdrError::Disconnected)?;
        stream.read(out, Some(timeout)).wait().map_err(map_err)
    }

    fn set_center(&mut self, hz: u64) -> Result<(), SdrError> {
        // il ramo (diretto o sintonizzatore) lo sceglie il pilota dalla frequenza: qui basta la frequenza
        self.device.set_frequency_hz(hz).wait().map_err(map_err)?;
        self.center_hz = hz;
        Ok(())
    }

    fn set_gain(&mut self, gain: Gain) -> Result<(), SdrError> {
        self.device
            .set_gain(gain_config(gain))
            .wait()
            .map_err(map_err)
    }

    fn set_ppm(&mut self, ppm: i32) -> Result<(), SdrError> {
        self.device
            .set_correction_ppm(ppm.clamp(-488, 488))
            .wait()
            .map_err(map_err)
    }

    fn set_bias_tee(&mut self, on: bool) -> Result<(), SdrError> {
        self.device.set_bias_tee(on).wait().map_err(map_err)
    }

    fn dropped(&self) -> u64 {
        self.stream.as_ref().map_or(0, |s| s.stats().buffers_dropped)
    }

    fn close(mut self: Box<Self>) {
        if let Some(stream) = self.stream.take() {
            let _ = stream.close().wait();
        }
        // spegne anche il bias-T
        let _ = self.device.shutdown().wait();
    }
}

/// Apre la chiavetta vera (dal thread di ricezione).
pub struct RtlFactory {
    pub selector: DeviceSelector,
}

impl SourceFactory for RtlFactory {
    fn open(&mut self, tuning: &Tuning) -> Result<Box<dyn IqSource>, SdrError> {
        RtlSource::open(&self.selector, tuning).map(|s| Box::new(s) as Box<dyn IqSource>)
    }
}
