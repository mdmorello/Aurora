//! Misura della CPU della catena: 2,4 Msps di IQ sintetici -> audio a 48 kHz, per ogni modo.
//! Da lanciare ottimizzato: `cargo run -p sdr-rtl --release --example misura_cpu`.

use std::time::Instant;

use num_complex::Complex32;
use sdr_rtl::fake::{SynthSignal, SynthSource};
use sdr_rtl::{AgcMode, ChainConfig, Mode, Passband, RxChain};

fn main() {
    let rate = 2_400_000u32;
    let seconds = 10.0;
    let block = 16_384usize;
    // l'IQ si prepara prima (un secondo, ripetuto), cosi' si misura solo la catena
    let mut src = SynthSource::new(rate, 14_124_000)
        .with_signal(SynthSignal::Tone {
            rf_hz: 14_075_000.0,
            amplitude: 0.1,
        })
        .with_noise(0.02, 1);
    let mut iq = vec![Complex32::new(0.0, 0.0); rate as usize];
    src.generate(&mut iq);
    for mode in [Mode::Usb, Mode::Lsb, Mode::Am, Mode::Fm] {
        let cfg = ChainConfig {
            input_rate: rate,
            carrier_offset_hz: -50_000.0,
            mode,
            passband: Passband::DIGITAL,
            agc: AgcMode::SLOW,
        };
        let mut chain = match RxChain::new(cfg) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("catena: {e}");
                return;
            }
        };
        let mut out = Vec::new();
        let t0 = Instant::now();
        let mut produced = 0usize;
        for _ in 0..seconds as usize {
            for b in iq.chunks(block) {
                out.clear();
                chain.process(b, &mut out);
                produced += out.len();
            }
        }
        let el = t0.elapsed().as_secs_f64();
        println!(
            "{mode:?}: stadi {:?}, {seconds} s di IQ in {:.0} ms -> {:.2}% di un core ({produced} campioni audio)",
            chain.stages(),
            el * 1e3,
            el / seconds * 100.0
        );
    }
}
