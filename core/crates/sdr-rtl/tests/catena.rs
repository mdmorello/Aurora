//! Prove della catena con segnali sintetici (nessuna chiavetta): toni SSB, banda laterale opposta, AM, FM, blocchi diversi,
//! un segnale FT8 decodificato da Aurora dopo il demodulatore, e il thread di ricezione con scollegamento a caldo.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use num_complex::Complex32;
use sdr_rtl::dsp::fir::{RealFirDecimator, kaiser_lowpass};
use sdr_rtl::fake::{FnFactory, SynthSignal, SynthSource};
use sdr_rtl::{
    AgcMode, ChainConfig, CleanConfig, NotchMode, IqSource, Mode, Passband, RxChain, RxCommand, RxConfig, RxStatus,
    SdrError,
};

const RATE: u32 = 2_400_000;
const DIAL: u64 = 14_074_000;
/// La chiavetta sta 50 kHz sopra la portante, come fa il ricevitore.
const CENTER: u64 = DIAL + 50_000;

fn chain(mode: Mode) -> RxChain {
    let cfg = ChainConfig {
        input_rate: RATE,
        carrier_offset_hz: DIAL as f64 - CENTER as f64,
        mode,
        passband: Passband::DIGITAL,
        agc: AgcMode::Off { gain_db: 0.0 },
    };
    match RxChain::new(cfg) {
        Ok(c) => c,
        Err(e) => panic!("catena: {e}"),
    }
}

/// Fa passare `seconds` di IQ del generatore nella catena, a blocchi di `block`.
fn run(src: &mut SynthSource, chain: &mut RxChain, seconds: f64, block: usize) -> Vec<f32> {
    let total = (seconds * f64::from(RATE)) as usize;
    let mut buf = vec![Complex32::new(0.0, 0.0); block];
    let mut out = Vec::new();
    let mut done = 0;
    while done < total {
        let n = block.min(total - done);
        src.generate(&mut buf[..n]);
        chain.process(&buf[..n], &mut out);
        done += n;
    }
    out
}

/// Potenza alla frequenza `f` (Goertzel) rispetto alla potenza totale.
fn power_at(x: &[f32], f: f64, rate: f64) -> (f64, f64) {
    let w = 2.0 * std::f64::consts::PI * f / rate;
    let (mut re, mut im) = (0.0f64, 0.0f64);
    for (k, &v) in x.iter().enumerate() {
        re += f64::from(v) * (w * k as f64).cos();
        im -= f64::from(v) * (w * k as f64).sin();
    }
    let n = x.len() as f64;
    let tone = 2.0 * (re * re + im * im) / (n * n);
    let total = x.iter().map(|v| f64::from(*v) * f64::from(*v)).sum::<f64>() / n;
    (tone, total)
}

/// Frequenza dominante (ricerca fine attorno al picco) nell'audio a 48 kHz.
fn dominant(x: &[f32]) -> f64 {
    let mut best = (0.0, 0.0);
    let mut f = 50.0;
    while f < 5_000.0 {
        let (p, _) = power_at(x, f, 48_000.0);
        if p > best.1 {
            best = (f, p);
        }
        f += 10.0;
    }
    let mut f = best.0 - 10.0;
    while f < best.0 + 10.0 {
        let (p, _) = power_at(x, f, 48_000.0);
        if p > best.1 {
            best = (f, p);
        }
        f += 0.25;
    }
    best.0
}

fn tone(offset_hz: f64) -> SynthSource {
    SynthSource::new(RATE, CENTER)
        .with_signal(SynthSignal::Tone {
            rf_hz: DIAL as f64 + offset_hz,
            amplitude: 0.1,
        })
        .with_noise(0.001, 7)
}

#[test]
fn tono_usb_alla_frequenza_giusta() {
    let mut c = chain(Mode::Usb);
    let out = run(&mut tone(1_000.0), &mut c, 0.5, 16_384);
    assert_eq!(out.len(), 24_000);
    let tail = &out[4_800..];
    let f = dominant(tail);
    assert!((f - 1_000.0).abs() < 1.0, "USB: tono a {f} Hz");
    let (p, total) = power_at(tail, 1_000.0, 48_000.0);
    assert!(
        p / total > 0.95,
        "USB: il tono e' solo {:.1}% della potenza",
        100.0 * p / total
    );
}

#[test]
fn tono_lsb_alla_frequenza_giusta() {
    let mut c = chain(Mode::Lsb);
    let out = run(&mut tone(-1_000.0), &mut c, 0.5, 16_384);
    let f = dominant(&out[4_800..]);
    assert!((f - 1_000.0).abs() < 1.0, "LSB: tono a {f} Hz");
}

#[test]
fn banda_laterale_opposta_tolta() {
    // lo stesso tono sotto la portante: in USB deve sparire, e viceversa
    for (mode, good, bad) in [
        (Mode::Usb, 1_500.0, -1_500.0),
        (Mode::Lsb, -1_500.0, 1_500.0),
    ] {
        let mut c1 = chain(mode);
        let wanted = run(&mut tone(good), &mut c1, 0.3, 16_384);
        let mut c2 = chain(mode);
        let unwanted = run(
            &mut SynthSource::new(RATE, CENTER).with_signal(SynthSignal::Tone {
                rf_hz: DIAL as f64 + bad,
                amplitude: 0.1,
            }),
            &mut c2,
            0.3,
            16_384,
        );
        let (pw, _) = power_at(&wanted[4_800..], 1_500.0, 48_000.0);
        let (pu, _) = power_at(&unwanted[4_800..], 1_500.0, 48_000.0);
        let rejection = 10.0 * (pw / pu.max(1e-30)).log10();
        assert!(
            rejection > 60.0,
            "{mode:?}: banda opposta attenuata solo di {rejection:.1} dB"
        );
    }
}

#[test]
fn segnali_fuori_canale_tolti() {
    // un tono forte a 30 kHz dalla portante (dentro l'IQ, fuori dal canale) non deve passare
    let mut c = chain(Mode::Usb);
    let mut src = SynthSource::new(RATE, CENTER).with_signal(SynthSignal::Tone {
        rf_hz: DIAL as f64 + 31_000.0,
        amplitude: 0.5,
    });
    let out = run(&mut src, &mut c, 0.3, 16_384);
    let rms = (out[4_800..].iter().map(|v| v * v).sum::<f32>() / (out.len() - 4_800) as f32).sqrt();
    assert!(rms < 0.5 * 1e-3, "passa {rms}");
}

#[test]
fn blocchi_di_dimensione_diversa_danno_lo_stesso_audio() {
    let mut reference = None;
    for block in [16_384usize, 1_000, 777, 65_536, 10] {
        let mut c = chain(Mode::Usb);
        let out = run(&mut tone(1_234.0), &mut c, 0.1, block);
        match &reference {
            None => reference = Some(out),
            Some(r) => {
                assert_eq!(r.len(), out.len(), "blocchi da {block}");
                let err = r
                    .iter()
                    .zip(&out)
                    .map(|(a, b)| (a - b).abs())
                    .fold(0.0f32, f32::max);
                assert!(err < 1e-5, "blocchi da {block}: errore {err}");
            }
        }
    }
}

#[test]
fn am_restituisce_la_modulante() {
    // portante con modulazione AM al 50% a 800 Hz
    let rate = f64::from(RATE);
    let track_rate = 48_000.0;
    let n = (0.5 * track_rate) as usize;
    let phase = vec![0.0f64; n];
    let amplitude: Vec<f32> = (0..n)
        .map(|k| {
            (0.1 * (1.0 + 0.5 * (2.0 * std::f64::consts::PI * 800.0 * k as f64 / track_rate).cos()))
                as f32
        })
        .collect();
    let mut src = SynthSource::new(RATE, CENTER).with_signal(SynthSignal::Track {
        rf_hz: DIAL as f64,
        start_s: 0.0,
        track_rate,
        phase,
        amplitude,
    });
    let mut c = chain(Mode::Am);
    let out = run(&mut src, &mut c, 0.45, 16_384);
    let f = dominant(&out[4_800..]);
    assert!((f - 800.0).abs() < 1.0, "AM: {f} Hz (frequenza IQ {rate})");
}

#[test]
fn fm_restituisce_la_modulante() {
    // FM con deviazione 3 kHz e modulante a 1 kHz
    let track_rate = 48_000.0;
    let n = (0.5 * track_rate) as usize;
    let beta = 3_000.0 / 1_000.0;
    let phase: Vec<f64> = (0..n)
        .map(|k| beta * (2.0 * std::f64::consts::PI * 1_000.0 * k as f64 / track_rate).sin())
        .collect();
    let amplitude = vec![0.1f32; n];
    let mut src = SynthSource::new(RATE, CENTER).with_signal(SynthSignal::Track {
        rf_hz: DIAL as f64,
        start_s: 0.0,
        track_rate,
        phase,
        amplitude,
    });
    let mut c = chain(Mode::Fm);
    let out = run(&mut src, &mut c, 0.45, 16_384);
    let tail = &out[4_800..];
    let f = dominant(tail);
    assert!((f - 1_000.0).abs() < 1.0, "FM: {f} Hz");
    // ampiezza: 3 kHz su 5 kHz di riferimento = 0.6 di picco
    let peak = tail.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!((peak - 0.6).abs() < 0.05, "FM: picco {peak}");
}

/// La traccia (fase e ampiezza a 12 kHz) di un messaggio FT8 con tono 0 a 0 Hz.
fn ft8_track(text: &str) -> (Vec<f64>, Vec<f32>) {
    let mut hashes = ft8::message::CallHashes::default();
    let bits = match ft8::message::pack(text, &mut hashes) {
        Ok(b) => b,
        Err(e) => panic!("messaggio {text}: {e:?}"),
    };
    let codeword = ft8::ldpc::encode(&ft8::crc::append_crc(&bits));
    let tones = ft8::modem::tones_from_codeword(&codeword);
    let (s, c) = ft8::modem::gfsk_iq(&tones, 0.0, ft8::modem::GFSK_BT);
    let mut phase = Vec::with_capacity(s.len());
    let mut amplitude = Vec::with_capacity(s.len());
    let mut prev = 0.0f64;
    let mut unwrapped = 0.0f64;
    for (k, (&si, &ci)) in s.iter().zip(&c).enumerate() {
        let a = (f64::from(si)).hypot(f64::from(ci));
        // fase dell'analitico cos + j sin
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
        amplitude.push(a as f32);
    }
    (phase, amplitude)
}

/// 15 s di FT8 a circa -8 dB nella catena USB (con la pulizia data e, se chiesti, impulsi forti), poi la decodifica di Aurora.
fn ft8_through(clean: CleanConfig, impulses: Option<(u64, f32)>) -> Vec<ft8::decode::Decoded> {
    let text = "CQ IU3ABC IO91";
    let audio_hz = 1_500.0;
    let (phase, amplitude) = ft8_track(text);
    // rumore complesso 0.05 per componente a 2,4 Msps; segnale a circa -8 dB in 2500 Hz
    let sigma = 0.05f64;
    let noise_2500 = 2.0 * sigma * sigma * 2_500.0 / f64::from(RATE);
    let a = (noise_2500 * 10f64.powf(-8.0 / 10.0)).sqrt() as f32;
    let amplitude: Vec<f32> = amplitude.iter().map(|x| x * a).collect();
    let mut src = SynthSource::new(RATE, CENTER)
        .with_signal(SynthSignal::Track {
            rf_hz: DIAL as f64 + audio_hz,
            start_s: 0.5,
            track_rate: 12_000.0,
            phase,
            amplitude,
        })
        .with_noise(sigma as f32, 99);
    if let Some((every, amp)) = impulses {
        src = src.with_impulses(every, amp);
    }
    let mut c = chain(Mode::Usb);
    c.set_clean(clean);
    let audio48 = run(&mut src, &mut c, 15.0, 65_536);
    assert_eq!(audio48.len(), 720_000);
    // 48 -> 12 kHz come fa il decodificatore
    let taps = kaiser_lowpass(48_000.0, 4_500.0, 6_000.0, 70.0);
    let mut dec = RealFirDecimator::new(&taps, 4);
    let mut audio12 = Vec::new();
    dec.process(&audio48, &mut audio12);
    // ritardo dei filtri (pochi ms) trascurabile per il DT; livello portato a 0.1 efficace
    let rms = (audio12.iter().map(|v| f64::from(*v) * f64::from(*v)).sum::<f64>() / audio12.len() as f64).sqrt();
    let slot: Vec<f32> = audio12.iter().map(|v| (f64::from(*v) * 0.1 / rms.max(1e-12)) as f32).collect();
    assert_eq!(slot.len(), ft8::SLOT_SAMPLES);
    let mut options = ft8::decode::Options::depth(2);
    options.threads = 1;
    let t0 = Instant::now();
    let found = ft8::decode::decode_slot(&slot, &options, &mut ft8::message::CallHashes::default());
    eprintln!(
        "FT8 ({clean:?}, impulsi {impulses:?}): {} messaggi in {:.1} s: {:?}",
        found.len(),
        t0.elapsed().as_secs_f64(),
        found.iter().map(|d| (&d.text, d.freq_hz, d.snr_db, d.dt_s)).collect::<Vec<_>>()
    );
    found
}

fn hit(found: &[ft8::decode::Decoded]) -> Option<&ft8::decode::Decoded> {
    found.iter().find(|d| d.text == "CQ IU3ABC IO91" && (d.freq_hz - 1_500.0).abs() < 5.0)
}

#[test]
fn ft8_sintetico_in_usb_viene_decodificato() {
    let found = ft8_through(CleanConfig::default(), None);
    let Some(h) = hit(&found) else { panic!("FT8 non decodificato: {found:?}") };
    assert!(h.dt_s.abs() < 0.2, "DT {}", h.dt_s);
}

/// Con soppressore, riduzione del fruscio e un notch lontano dal segnale l'FT8 si decodifica ancora e non peggiora di molto.
#[test]
fn ft8_con_la_pulizia_accesa_non_peggiora_di_molto() {
    let off = ft8_through(CleanConfig::default(), None);
    let base = hit(&off).map(|d| d.snr_db).unwrap_or_else(|| panic!("senza pulizia: {off:?}"));
    let on = ft8_through(
        CleanConfig { nb: Some(50.0), nr: Some(30.0), notch: Some(NotchMode::Manual { freq_hz: 2_600.0, width_hz: 100.0 }) },
        None,
    );
    let with = hit(&on).map(|d| d.snr_db).unwrap_or_else(|| panic!("con la pulizia: {on:?}"));
    assert!(with >= base - 3, "SNR {base} -> {with}");
}

/// Impulsi forti (scintille) ogni 2 ms: il soppressore li toglie e l'FT8 torna a decodificarsi meglio.
#[test]
fn il_soppressore_toglie_gli_impulsi() {
    let impulses = Some((4_800u64, 40.0f32));
    let off = ft8_through(CleanConfig::default(), impulses);
    let on = ft8_through(CleanConfig { nb: Some(50.0), ..CleanConfig::default() }, impulses);
    let with = hit(&on).map(|d| d.snr_db).unwrap_or_else(|| panic!("con il soppressore: {on:?}"));
    if let Some(without) = hit(&off).map(|d| d.snr_db) {
        assert!(with > without + 2, "SNR senza {without}, con {with}");
    }
}

/// Una fabbrica che conta le aperture: la prima chiavetta si "stacca" dopo un po', le seguenti no.
#[test]
fn thread_riparte_dopo_lo_scollegamento() {
    let opens = Arc::new(AtomicUsize::new(0));
    let opens_f = Arc::clone(&opens);
    let factory = FnFactory(move |t: &sdr_rtl::Tuning| {
        let k = opens_f.fetch_add(1, Ordering::SeqCst);
        let src = SynthSource::new(t.sample_rate, t.center_hz)
            .with_signal(SynthSignal::Tone {
                rf_hz: DIAL as f64 + 1_000.0,
                amplitude: 0.1,
            })
            .realtime(true);
        let src = if k == 0 {
            src.with_disconnect_after(u64::from(t.sample_rate) / 4)
        } else {
            src
        };
        Ok(Box::new(src) as Box<dyn IqSource>)
    });
    let audio_count = Arc::new(AtomicUsize::new(0));
    let ac = Arc::clone(&audio_count);
    let statuses: Arc<Mutex<Vec<RxStatus>>> = Arc::new(Mutex::new(Vec::new()));
    let st = Arc::clone(&statuses);
    let cfg = RxConfig {
        dial_hz: DIAL,
        ..RxConfig::default()
    };
    let mut h = match sdr_rtl::start(
        Box::new(factory),
        cfg,
        Arc::new(move |s: &[f32], rate: u32| {
            assert_eq!(rate, 48_000);
            ac.fetch_add(s.len(), Ordering::SeqCst);
        }),
        Arc::new(move |s: &RxStatus| {
            if let Ok(mut v) = st.lock() {
                v.push(s.clone());
            }
        }),
    ) {
        Ok(h) => h,
        Err(e) => panic!("avvio: {e}"),
    };
    let t0 = Instant::now();
    while opens.load(Ordering::SeqCst) < 2 && t0.elapsed() < Duration::from_secs(10) {
        std::thread::sleep(Duration::from_millis(50));
    }
    let before = audio_count.load(Ordering::SeqCst);
    std::thread::sleep(Duration::from_millis(400));
    h.send(RxCommand::Mode(Mode::Lsb));
    std::thread::sleep(Duration::from_millis(100));
    let after = audio_count.load(Ordering::SeqCst);
    let t_stop = Instant::now();
    h.stop();
    assert!(
        t_stop.elapsed() < Duration::from_secs(1),
        "lo stop ha atteso troppo"
    );
    assert_eq!(opens.load(Ordering::SeqCst), 2, "riaperture");
    assert!(before >= 12_000 / 2, "audio prima dello stacco: {before}");
    assert!(
        after > before + 10_000,
        "l'audio non e' ripartito: {before} -> {after}"
    );
    let v = statuses.lock().map(|v| v.clone()).unwrap_or_default();
    assert!(
        v.contains(&RxStatus::Retrying(SdrError::Disconnected)),
        "{v:?}"
    );
    assert_eq!(
        v.iter()
            .filter(|s| matches!(s, RxStatus::Running(_)))
            .count(),
        2,
        "{v:?}"
    );
    assert_eq!(v.last(), Some(&RxStatus::Stopped));
}

#[test]
fn chiavetta_assente_non_blocca_e_si_ferma_subito() {
    let factory = FnFactory(|_: &sdr_rtl::Tuning| Err(SdrError::NotFound));
    let statuses: Arc<Mutex<Vec<RxStatus>>> = Arc::new(Mutex::new(Vec::new()));
    let st = Arc::clone(&statuses);
    let t0 = Instant::now();
    let mut h = match sdr_rtl::start(
        Box::new(factory),
        RxConfig::default(),
        Arc::new(|_: &[f32], _| {}),
        Arc::new(move |s: &RxStatus| {
            if let Ok(mut v) = st.lock() {
                v.push(s.clone());
            }
        }),
    ) {
        Ok(h) => h,
        Err(e) => panic!("avvio: {e}"),
    };
    assert!(
        t0.elapsed() < Duration::from_millis(200),
        "l'avvio ha aspettato"
    );
    std::thread::sleep(Duration::from_millis(200));
    h.stop();
    assert!(t0.elapsed() < Duration::from_secs(1));
    let v = statuses.lock().map(|v| v.clone()).unwrap_or_default();
    assert!(v.contains(&RxStatus::Retrying(SdrError::NotFound)), "{v:?}");
}

/// Una sorgente che va in panic: si ferma solo il thread, con lo stato «Failed».
struct Panicking;

impl IqSource for Panicking {
    fn info(&self) -> sdr_rtl::SourceInfo {
        sdr_rtl::SourceInfo::default()
    }
    fn sample_rate(&self) -> u32 {
        RATE
    }
    fn read(&mut self, _out: &mut [Complex32], _timeout: Duration) -> Result<usize, SdrError> {
        panic!("guasto simulato del pilota")
    }
    fn set_center(&mut self, _hz: u64) -> Result<(), SdrError> {
        Ok(())
    }
    fn set_gain(&mut self, _g: sdr_rtl::Gain) -> Result<(), SdrError> {
        Ok(())
    }
    fn set_ppm(&mut self, _p: i32) -> Result<(), SdrError> {
        Ok(())
    }
    fn set_bias_tee(&mut self, _on: bool) -> Result<(), SdrError> {
        Ok(())
    }
}

#[test]
fn panic_del_pilota_ferma_solo_il_thread() {
    let factory = FnFactory(|_: &sdr_rtl::Tuning| Ok(Box::new(Panicking) as Box<dyn IqSource>));
    let statuses: Arc<Mutex<Vec<RxStatus>>> = Arc::new(Mutex::new(Vec::new()));
    let st = Arc::clone(&statuses);
    let mut h = match sdr_rtl::start(
        Box::new(factory),
        RxConfig::default(),
        Arc::new(|_: &[f32], _| {}),
        Arc::new(move |s: &RxStatus| {
            if let Ok(mut v) = st.lock() {
                v.push(s.clone());
            }
        }),
    ) {
        Ok(h) => h,
        Err(e) => panic!("avvio: {e}"),
    };
    std::thread::sleep(Duration::from_millis(300));
    h.stop();
    let v = statuses.lock().map(|v| v.clone()).unwrap_or_default();
    assert!(matches!(v.last(), Some(RxStatus::Failed(_))), "{v:?}");
}

/// Una FM con modulante sinusoidale (deviazione `dev_hz`, nota `tone_hz`) come traccia di fase a 240 kHz.
fn fm_track(dev_hz: f64, tone_hz: f64, seconds: f64) -> SynthSignal {
    let track_rate = 240_000.0;
    let n = (seconds * track_rate) as usize;
    let beta = dev_hz / tone_hz;
    let phase: Vec<f64> = (0..n).map(|k| beta * (2.0 * std::f64::consts::PI * tone_hz * k as f64 / track_rate).sin()).collect();
    SynthSignal::Track { rf_hz: DIAL as f64, start_s: 0.0, track_rate, phase, amplitude: vec![0.1f32; n] }
}

#[test]
fn fm_larga_restituisce_la_modulante_a_piena_deviazione() {
    // radiodiffusione: 60 kHz di deviazione, nota a 1 kHz; con l'FM stretta il canale da +-7 kHz la taglierebbe
    let mut src = SynthSource::new(RATE, CENTER).with_signal(fm_track(60_000.0, 1_000.0, 0.5));
    let mut c = chain(Mode::Wfm);
    let out = run(&mut src, &mut c, 0.45, 16_384);
    let tail = &out[4_800..];
    let f = dominant(tail);
    assert!((f - 1_000.0).abs() < 1.0, "FM larga: {f} Hz");
    // 60 kHz su 75 kHz di riferimento = 0.8 di picco (de-enfasi spenta)
    let peak = tail.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!((peak - 0.8).abs() < 0.06, "FM larga: picco {peak}");
    // a 3,2 Msps (non multiplo di 240 kHz) l'FM larga non si puo': la catena lo dice
    let bad = ChainConfig { input_rate: 3_072_000, carrier_offset_hz: -50_000.0, mode: Mode::Wfm, passband: Passband::DIGITAL, agc: AgcMode::Off { gain_db: 0.0 } };
    assert!(RxChain::new(bad).is_err());
    // cambiando modo a caldo senza i requisiti resta l'FM stretta
    let mut narrow = RxChain::new(ChainConfig { mode: Mode::Usb, ..bad }).unwrap();
    assert!(!narrow.set_mode(Mode::Wfm));
    assert_eq!(narrow.config().mode, Mode::Fm);
    assert!(sdr_rtl::wide_fm_supported(960_000) && sdr_rtl::wide_fm_supported(2_880_000) && !sdr_rtl::wide_fm_supported(3_072_000));
}

#[test]
fn la_de_enfasi_abbassa_gli_acuti() {
    // stessa deviazione a 300 Hz e a 6 kHz: con 50 us la nota alta esce molto piu' bassa di quella bassa
    let peak_of = |tone: f64, us: f32| {
        let mut src = SynthSource::new(RATE, CENTER).with_signal(fm_track(40_000.0, tone, 0.5));
        let mut c = chain(Mode::Wfm);
        c.set_deemphasis(us);
        let out = run(&mut src, &mut c, 0.45, 16_384);
        out[9_600..].iter().fold(0.0f32, |m, v| m.max(v.abs()))
    };
    let (low, high) = (peak_of(300.0, 50.0), peak_of(6_000.0, 50.0));
    // 50 us: polo a 3,18 kHz; a 6 kHz circa -6,6 dB rispetto a 300 Hz
    let db = 20.0 * (high / low).log10();
    assert!((-8.0..-5.0).contains(&db), "de-enfasi: {db} dB");
    let flat = 20.0 * (peak_of(6_000.0, 0.0) / peak_of(300.0, 0.0)).log10();
    assert!(flat.abs() < 1.0, "senza de-enfasi: {flat} dB");
}

#[test]
fn lo_squelch_chiude_il_rumore_e_apre_sul_segnale() {
    // solo rumore debole: con la soglia sopra il rumore l'audio tace
    let mut noise = SynthSource::new(RATE, CENTER).with_noise(0.001, 5);
    let mut c = chain(Mode::Usb);
    c.set_squelch(Some(-40.0));
    let out = run(&mut noise, &mut c, 0.3, 16_384);
    assert!(out[4_800..].iter().all(|v| v.abs() < 1e-6), "squelch chiuso sul rumore");
    assert!(c.channel_dbfs() < -40.0, "rumore {} dBFS", c.channel_dbfs());
    // un tono forte nel canale apre
    let mut tone = SynthSource::new(RATE, CENTER).with_signal(SynthSignal::Tone { rf_hz: DIAL as f64 + 1_000.0, amplitude: 0.1 }).with_noise(0.001, 5);
    let out = run(&mut tone, &mut c, 0.3, 16_384);
    let peak = out[4_800..].iter().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!(peak > 0.05, "squelch aperto: picco {peak}");
    // spento: il rumore passa
    c.set_squelch(None);
    let out = run(&mut noise, &mut c, 0.3, 16_384);
    assert!(out[4_800..].iter().any(|v| v.abs() > 1e-6));
}
