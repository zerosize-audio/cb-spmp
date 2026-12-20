//! FunDSP (https://github.com/SamiPerttu/fundsp), an independent, widely used Rust synthesis
//! library, as an external reference: its own oscillator code, unmodified, from crates.io.
//!
//! Built only with `--features external-compare`. Each engine runs at v3's 2x rate and is
//! decimated by v3's halfband, like the BLEP engines. It is fed, per sample, the exact mean
//! frequency over that sample (the Simpson integral of the law), and its phase starts at 0.
//! FunDSP's interface is f32 (frequency in, signal out). Its gain is fitted in scoring.
//!
//! By design, FunDSP's wavetables fade partials out between 20 and 22 kHz *of the table's
//! pitch*, and it reads a cross-fade of the next two tables up (4 per octave). The top partials
//! inside the 19 kHz scoring band are therefore attenuated, which is part of its score.
//!
//! Engines per case:
//! - saw (cases 1, 9): `saw()` (band-limited wavetable) and `poly_saw::<f64>()` (polyBLEP);
//! - sine (cases 2, 10): `sine::<f64>()`;
//! - pulse (case 7): `poly_pulse::<f64>()` with the duty as its width input, then the same DC
//!   balance and PAM as the case (`pam · (pulse + 1 − 2d)`).

/// The rendered engines of one case: (engine name, output at the base rate, CPU seconds).
pub type Rendered = Vec<(&'static str, Vec<f64>, f64)>;

#[cfg(feature = "external-compare")]
pub fn render(
    idx: usize,
    n_samples: usize,
    law: &dyn Fn(f64) -> (f64, f64, f64),
    decimate: &dyn Fn(&[f64]) -> Vec<f64>,
    fs_2x: f64,
) -> Option<Rendered> {
    use fundsp::prelude::*;
    use std::time::Instant;
    let h = 1.0 / fs_2x;
    let m_total = 2 * n_samples;
    // mean frequency over 2x sample m (Simpson), and the controls at its midpoint
    let mean_hz = |m: usize| {
        let t0 = m as f64 * h;
        (law(t0).0 + 4.0 * law(t0 + 0.5 * h).0 + law(t0 + h).0) / 6.0
    };
    let run = |name: &'static str, tick: &mut dyn FnMut(usize) -> f64| {
        let t = Instant::now();
        let x: Vec<f64> = (0..m_total).map(|m| tick(m)).collect();
        let y = decimate(&x);
        (name, y, t.elapsed().as_secs_f64())
    };
    macro_rules! mono {
        ($node:expr, $phase:expr) => {{
            let mut n = $node.phase($phase);
            n.set_sample_rate(fs_2x);
            n.reset();
            move |m: usize| n.filter_mono(mean_hz(m) as f32) as f64
        }};
    }
    let out = match idx {
        0 | 8 => vec![
            // FunDSP's table saw is Σ (−1)^(i+1) sin(2πiθ)/i, which jumps at θ = ½: started at
            // θ = ½ it is the case's saw 2·frac(φ) − 1 (the same waveform, not only a delay,
            // which matters once the frequency is modulated)
            run("wavetable saw", &mut mono!(saw(), 0.5)),
            run("polyBLEP saw", &mut mono!(poly_saw::<f64>(), 0.0)),
        ],
        1 | 9 => vec![run("sine", &mut mono!(sine::<f64>(), 0.0))],
        6 => {
            let mut n = poly_pulse::<f64>().phase(0.0);
            n.set_sample_rate(fs_2x);
            n.reset();
            let mut tick = |m: usize| {
                let (_, d, pam) = law((m as f64 + 0.5) * h);
                let p = n.tick(&[mean_hz(m) as f32, d as f32].into())[0] as f64;
                pam * (p + 1.0 - 2.0 * d)
            };
            vec![run("polyBLEP pulse", &mut tick)]
        }
        _ => return None,
    };
    Some(out)
}

#[cfg(not(feature = "external-compare"))]
pub fn render(
    _idx: usize,
    _n_samples: usize,
    _law: &dyn Fn(f64) -> (f64, f64, f64),
    _decimate: &dyn Fn(&[f64]) -> Vec<f64>,
    _fs_2x: f64,
) -> Option<Rendered> {
    None
}
