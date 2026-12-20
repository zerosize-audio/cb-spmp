//! Renders the CB-SPMP shootout: 10 cases (TZFM saw/sine, inertial self-FM, cross-FM pair,
//! bidirectional hard sync, variable-symmetry triangle, PWM/PAM pulse, Buchla-style folder,
//! static saw and sine), each by
//!   1. CB-SPMP v3 exact core (`exact.rs`) at 2x,
//!   2. CB-SPMP v2.2 (handover engine, bugs fixed) at 2x,
//!   3. the handover's naive 256x oscillator (point-sampled, `phi += f/fs`, 8191-tap Kaiser),
//!   4. box-averaged 256x (idealised; the truth's convergence check),
//!   5. the truth: box-averaged 1024x with Simpson / RK4 phase and a 32767-tap Kaiser,
//!   6. `zerosize-audio/bluebox` where it has an equivalent voice (`--features bluebox-compare`),
//! scores each against the truth (fractionally aligned, 20 Hz - 19 kHz SNR) and writes 32-bit
//! float WAVs and `output_wavs/SHOOTOUT_REPORT.md`. `SHOOTOUT_CASES=1,9` renders a subset;
//! `DUMP_F64=1` also dumps the v3 residual and the truth as raw f64.

use cb_spmp_handover::*;
use std::f64::consts::{PI, TAU};
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;

const FS_BASE: f64 = 48_000.0;
const FS_2X: f64 = 96_000.0;

/// Analysis band for every comparison, Hz. The upper edge stays below the reference
/// decimator's transition band (its gain is divided out up to here; see `ref_fir_gain`).
/// Sanity case: a fixed-pitch saw, where both engines should agree to their alias floors.
const STATIC_SAW_HZ: f64 = 1234.5;

const BAND_HZ: (f64, f64) = (20.0, 19_000.0);

struct Case {
    slug: &'static str,
    desc: &'static str,
    /// Self/cross-FM feedback is chaotic: two correct integrators drift apart over seconds,
    /// so only the opening window is expected to null.
    chaotic: bool,
}

fn main() -> std::io::Result<()> {
    let out_dir = Path::new("output_wavs");
    fs::create_dir_all(out_dir)?;

    println!("[1/3] Building CB-SPMP tables and the reference decimators...");
    let tables = CbSpmpTables::new();
    // Ground truth: box-averaged (exact sub-tick mean) oscillator at 1024x. The handover's
    // reference: the classic point-sampled oscillator at 256x. Box-averaged 256x is kept to
    // show that the truth has converged (truth vs box-256x must agree far below the others).
    let truth = Reference::new(1024, true);
    let naive256 = Reference::new(256, false);
    let box256 = Reference::new(256, true);

    // 2.0 seconds per WAV (96,000 samples @ 48 kHz)
    let n_samples = 96_000_usize;
    let nfft = 1 << 17;
    let g_truth = ref_fir_gain(&truth.fir, truth.os, nfft);
    let g_256 = ref_fir_gain(&naive256.fir, 256, nfft);
    let flat = vec![1.0; nfft / 2];
    let g_cb = cb_gain(&tables, nfft);

    let cases = [
        Case { slug: "01_saw_extreme_tzfm", desc: "Saw TZFM, fc 911.3 Hz, fm 2741.9 Hz, deviation 2 -> 18 kHz", chaotic: false },
        Case { slug: "02_sine_ultrasonic_tzfm", desc: "Sine TZFM, fc 613.7 Hz, fm 3411.3 Hz, deviation 4 -> 42 kHz", chaotic: false },
        Case { slug: "03_self_tzfm_inertial", desc: "Lorentz-bounded inertial self-TZFM saw, 480 Hz, beta 0 -> 14x", chaotic: true },
        Case { slug: "04_cross_2op_symplectic_tzfm", desc: "2-op cross-TZFM saws, 523.25 <-> 783.99 Hz, index 0 -> 16 kHz", chaotic: true },
        Case { slug: "05_hardsync_bidirectional_tzfm", desc: "TZ leader 483.1 Hz +-2.4 kHz hard-syncs saw 2.2 -> 8.8 kHz (bidirectional)", chaotic: false },
        Case { slug: "06_triangle_varsym_tzfm", desc: "Triangle, symmetry 0.50 -> 0.08, TZFM fc 733.1 Hz, dev 0 -> 9.5 kHz", chaotic: false },
        Case { slug: "07_pwm_pam_tzfm", desc: "DC-balanced pulse, PWM at 610 Hz, PAM at 115 Hz, TZFM fc 541.7 Hz dev 7.5 kHz", chaotic: false },
        Case { slug: "08_buchla259_wavefolder_tzfm", desc: "Buchla-259-style folder, drive 1 -> 9.5, bias 0.18, TZFM sine fc 419.3 Hz", chaotic: false },
        Case { slug: "09_static_saw_sanity", desc: "Sanity check: fixed-pitch saw at 1234.5 Hz, no modulation", chaotic: false },
        Case { slug: "10_static_sine_sanity", desc: "Sanity check: fixed-pitch sine at 1234.5 Hz, no modulation", chaotic: false },
    ];

    // SHOOTOUT_CASES=1,9 renders a subset (1-based case numbers).
    let only: Option<Vec<usize>> = std::env::var("SHOOTOUT_CASES")
        .ok()
        .map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect());
    let selected: Vec<usize> = (0..cases.len())
        .filter(|i| only.as_ref().is_none_or(|o| o.contains(&(i + 1))))
        .collect();

    println!("[2/3] Rendering {} cases (CB-SPMP, 1024x truth, naive 256x, ideal 256x, Bluebox) on all cores...", selected.len());
    struct Rendered {
        cb: Vec<f64>,
        ex: Vec<f64>,
        truth: Vec<f64>,
        naive: Vec<f64>,
        boxed: Vec<f64>,
        bb: Option<bluebox_adapter::Rendered>,
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let results = std::sync::Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map_or(4, std::num::NonZero::get);
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let j = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(&idx) = selected.get(j) else { break };
                let r = Rendered {
                    cb: render_cb_spmp_case(idx, n_samples, &tables),
                    ex: render_exact_case(idx, n_samples, &tables),
                    truth: render_reference_case(idx, n_samples, &truth),
                    naive: render_reference_case(idx, n_samples, &naive256),
                    boxed: render_reference_case(idx, n_samples, &box256),
                    bb: bluebox_adapter::try_render_bluebox_case(idx, n_samples),
                };
                println!("  -> rendered case {}: {}", idx + 1, cases[idx].slug);
                results.lock().unwrap().push((idx, r));
            });
        }
    });
    let mut results = results.into_inner().unwrap();
    results.sort_by_key(|r| r.0);

    let mut report = String::from(
        "# CB-SPMP shootout: 2x engines vs the 256x oversampled oscillator\n\n\
         **Truth** is the same oscillator at 1024x with every sub-tick holding the waveform's exact mean \
         over the sub-tick (box filter, which nulls the images a point-sampled oscillator folds back), its \
         phase advanced by Simpson's rule on the frequency law (RK4 on the self/cross-FM ODEs, exact rational \
         phase for the static tones), decimated by a 32767-tap Kaiser FIR. **Naive 256x** is the handover's \
         reference: the classic point-sampled oscillator at 12.288 MHz with the classic phase accumulator \
         `phi += f/fs` (Störmer-Verlet / two-stage momentum split for the feedback cases) and an 8191-tap \
         Kaiser decimator. **Ideal 256x** is the truth's own method run at 256x: an idealised upper bound and \
         the check that the truth has converged (not a product). **CB-SPMP v3** is the exact core \
         (`src/exact.rs`). **[Bluebox](https://github.com/zerosize-audio/bluebox)** is the analog-modelled \
         voice of `zerosize-audio/bluebox` at 2x, built with `--features bluebox-compare`. Every engine is aligned to the truth by the \
         fractional delay that minimises the in-band residual and has its own filter droop divided out. \
         Figures are SNR against the truth in 20 Hz - 19 kHz, 10 log10(truth power / error power): **higher is \
         better**. `Margin` = v3 minus naive 256x. Self- and cross-FM feedback (cases 3, 4) is sensitive to \
         initial conditions, so they are scored on 0.17 - 0.37 s only. In case 3 the operator locks onto its \
         feedback fixed point after about 70 ms (the phase stalls), so the in-band signal is small and every \
         engine's SNR there is relative to it.\n\n\
         | Case | Description | **CB-SPMP v3 2x** | Naive 256x | Margin (v3 − 256x) | Ideal 256x (truth check) | [Bluebox](https://github.com/zerosize-audio/bluebox) 2x |\n\
         | :--- | :--- | ---: | ---: | ---: | ---: | :--- |\n",
    );

    println!("[3/3] Measuring and writing WAVs...");
    for (idx, r) in &results {
        let case = &cases[*idx];
        let slug = case.slug;
        let score = |c: &Comparison| if case.chaotic { c.snr_first_db } else { c.snr_full_db };
        let cb = compare(&r.cb, &g_cb, &r.truth, &g_truth, nfft, true);
        let ex = compare(&r.ex, &g_cb, &r.truth, &g_truth, nfft, true);
        if std::env::var("DUMP_F64").is_ok() {
            eprintln!("ex: first {:.2} full {:.2} delay {:.6}", ex.snr_first_db, ex.snr_full_db, ex.delay);
            let bytes: Vec<u8> = ex.residual.iter().chain(&r.truth).flat_map(|v| v.to_le_bytes()).collect();
            fs::write(out_dir.join(format!("{slug}_resid_truth.f64")), bytes)?;
        }
        let nv = compare(&r.naive, &g_256, &r.truth, &g_truth, nfft, true);
        let bx = compare(&r.boxed, &g_256, &r.truth, &g_truth, nfft, true);
        let bb_cell = match &r.bb {
            Some((y, note)) => {
                let c = compare(y, &flat, &r.truth, &g_truth, nfft, false);
                format!("{:.1} (gain fitted; {note})", score(&c))
            }
            None => "n/a (no equivalent oscillator)".to_string(),
        };
        report.push_str(&format!(
            "| `{slug}` | {} | **{:.1}** | {:.1} | {:+.1} | {:.1} | {bb_cell} |\n",
            case.desc,
            score(&ex),
            score(&nv),
            score(&ex) - score(&nv),
            score(&bx)
        ));
        println!(
            "     case {:2}: v2.2 {:6.1} | v3 exact {:6.1} | naive 256x {:6.1} | margin {:+6.1} | ideal 256x {:6.1} dB",
            idx + 1, score(&cb), score(&ex), score(&nv), score(&ex) - score(&nv), score(&bx)
        );

        // One common gain per case (loudest file at -1 dBFS) keeps the files nullable.
        let mut pk = peak(&r.cb).max(peak(&r.ex)).max(peak(&r.truth)).max(peak(&r.naive));
        if let Some((y, _)) = &r.bb {
            pk = pk.max(peak(y));
        }
        let g = 10f64.powf(-1.0 / 20.0) / pk.max(1e-12);
        let scaled = |x: &[f64]| x.iter().map(|v| v * g).collect::<Vec<_>>();
        let w = |name: &str, x: &[f64]| write_wav_f32(&out_dir.join(format!("{slug}_{name}.wav")), &scaled(x), FS_BASE as u32);
        w("cb_spmp", &r.cb)?;
        w("cb_spmp_v3", &r.ex)?;
        w("diff_v3_vs_truth", &ex.residual)?;
        w("truth_1024x", &r.truth)?;
        w("ref_256x", &r.naive)?;
        w("cb_spmp_aligned", &cb.a_aligned)?;
        w("diff_cb_vs_truth", &cb.residual)?;
        w("diff_256x_vs_truth", &nv.residual)?;
        if let Some((y, _)) = &r.bb {
            w("bluebox", y)?;
        }
    }

    report.push_str(&format!(
        "\nDecimator droop divided out: truth {:.4} dB, naive 256x {:.4} dB at 19 kHz.\n\n\
         Files per case: `*_cb_spmp.wav` (raw output), `*_truth_1024x.wav`, `*_ref_256x.wav` (naive 256x), \
         `*_cb_spmp_aligned.wav` (CB-SPMP shifted by its measured delay and band-limited to 19 kHz, so it \
         nulls against the truth sample by sample), `*_diff_cb_vs_truth.wav` and `*_diff_256x_vs_truth.wav` \
         (in-band errors of each engine), and `*_bluebox.wav` where Bluebox has an equivalent oscillator. \
         All files of one case share one gain (loudest at -1 dBFS), so the diff files show the errors at \
         their true level.\n",
        db(g_truth[(19_000.0 * nfft as f64 / FS_BASE) as usize]),
        db(g_256[(19_000.0 * nfft as f64 / FS_BASE) as usize]),
    ));
    fs::write(out_dir.join("SHOOTOUT_REPORT.md"), &report)?;
    println!("Done: output_wavs/SHOOTOUT_REPORT.md and the WAVs.");
    Ok(())
}

#[path = "bluebox_adapter.rs"]
mod bluebox_adapter;


/// Instantaneous signed TZFM frequency law shared identically across CB-SPMP (2x), 256x Reference, and Bluebox!
#[inline(always)]
fn mod_freq_hz_at_time(case_idx: usize, t_sec: f64, dur_sec: f64) -> (f64, f64, f64) {
    let progress = (t_sec / dur_sec).clamp(0.0, 1.0);
    match case_idx {
        0 => {
            let fc = 911.3;
            let fm = 2741.9;
            let tz_depth = 2000.0 + 16_000.0 * progress;
            (fc + tz_depth * (TAU * fm * t_sec).sin(), 0.5, 1.0)
        }
        1 => {
            let fc = 613.7;
            let fm = 3411.3;
            let tz_depth = 4000.0 + 38_000.0 * progress;
            (fc + tz_depth * (TAU * fm * t_sec).sin(), 0.5, 1.0)
        }
        5 => {
            let fc = 733.1;
            let fm = 1913.7;
            let sym = 0.50 - 0.42 * progress; // morphs 0.50 -> 0.08
            (fc + (9500.0 * progress) * (TAU * fm * t_sec).sin(), sym, 1.0)
        }
        6 => {
            let fc = 541.7;
            let fm = 1619.3;
            let duty = 0.50 + 0.42 * (TAU * 610.0 * t_sec).sin();
            let pam = 0.35 + 0.65 * (0.5 + 0.5 * (TAU * 115.0 * t_sec).cos());
            (fc + 7500.0 * (TAU * fm * t_sec).sin(), duty, pam)
        }
        7 => {
            let fc = 419.3;
            let fm = 1289.7;
            let drive = 1.0 + 8.5 * progress;
            (fc + 4200.0 * (TAU * fm * t_sec).sin(), drive, 0.18)
        }
        _ => (440.0, 0.5, 1.0),
    }
}

fn render_cb_spmp_case(case_idx: usize, n_samples: usize, tables: &CbSpmpTables) -> Vec<f64> {
    let dur = (n_samples as f64) / FS_BASE;
    let mut osc = CbSpmpOscillator::default();
    let mut leader = CbSpmpOscillator::default();
    let mut cross = SymplecticCrossTzfmPair::default();
    let mut out = Vec::with_capacity(n_samples);

    // Start every phase so that φ(t = 0) = 0, as in the 256x reference: the C2 stencil's
    // history holds the frequency at 2x ticks −2, −1, 0, and the first tick integrates
    // over [−1, 0] (the knot passed to `step` is one tick ahead). Without this, the
    // zero-initialised history adds a constant phase offset that no time shift removes.
    let seed = |o: &mut CbSpmpOscillator, f_hz: &dyn Fn(f64) -> f64| {
        let w = |tick: f64| f_hz(tick / FS_2X) / FS_2X;
        o.phase = C2PhaseState {
            phi_end: (-0.5 * (w(-1.0) + w(0.0))).rem_euclid(1.0),
            w_m2: w(-2.0),
            w_m1: w(-1.0),
            w_0: w(0.0),
        };
    };
    match case_idx {
        0 | 1 | 5 | 6 | 7 => seed(&mut osc, &|t| mod_freq_hz_at_time(case_idx, t, dur).0),
        2 => seed(&mut osc, &|_| 480.0),
        8 | 9 => seed(&mut osc, &|_| STATIC_SAW_HZ),
        3 => {
            seed(&mut cross.osc_a, &|_| 523.25);
            seed(&mut cross.osc_b, &|_| 783.99);
        }
        4 => {
            seed(&mut leader, &|t| 483.1 + 2400.0 * (TAU * 719.3 * t).sin());
            seed(&mut osc, &|_| 2197.4);
        }
        _ => {}
    }

    let (_, d0, p0) = mod_freq_hz_at_time(case_idx, 0.0, dur);
    let mut prev_duty = d0;
    let mut prev_pam = p0;

    for n in 0..n_samples {
        let mut s_2x = [0.0_f64; 2];
        for sub in 0..2 {
            // Evaluate at +1 tick lookahead to center C2 stencil
            let tick = (2 * n + sub) as f64 + 1.0;
            let t_sec = tick / FS_2X;
            let prog = (t_sec / dur).clamp(0.0, 1.0);

            s_2x[sub] = match case_idx {
                0 => {
                    let (f_hz, _, _) = mod_freq_hz_at_time(0, t_sec, dur);
                    osc.tick_2x_saw_tzfm(tables, f_hz / FS_2X, &[]).0
                }
                1 => {
                    let (f_hz, _, _) = mod_freq_hz_at_time(1, t_sec, dur);
                    osc.tick_2x_sine_tzfm(tables, f_hz / FS_2X)
                }
                2 => {
                    let beta_self = (14.0 * prog * 480.0) / FS_2X;
                    let w_next = osc.step_lorentz_self_tzfm_freq(480.0 / FS_2X, beta_self, 2.5, 0.44);
                    osc.tick_2x_saw_tzfm(tables, w_next, &[]).0
                }
                3 => {
                    let depth = (16_000.0 * prog) / FS_2X;
                    let (a, b) = cross.tick_2x_cross_sine_saw(
                        tables, 523.25 / FS_2X, 783.99 / FS_2X, depth, depth * 0.85, None,
                    );
                    0.5 * (a + b)
                }
                4 => {
                    let f_lead = 483.1 + 2400.0 * (TAU * 719.3 * t_sec).sin();
                    let (_, lead_traj) = leader.tick_2x_saw_tzfm(tables, f_lead / FS_2X, &[]);
                    let mut sync_ev = [(0.0, 0.0); 4];
                    let ns = extract_tz_sync_events(&lead_traj, 0.0, TzSyncMode::Bidirectional, &mut sync_ev);
                    let f_fol = 2197.4 + 6600.0 * prog;
                    osc.tick_2x_saw_tzfm(tables, f_fol / FS_2X, &sync_ev[..ns]).0
                }
                5 => {
                    let (f_hz, sym, _) = mod_freq_hz_at_time(5, t_sec, dur);
                    osc.tick_2x_triangle_tzfm(tables, f_hz / FS_2X, sym, &[])
                }
                6 => {
                    let (f_hz, duty, pam) = mod_freq_hz_at_time(6, t_sec, dur);
                    let y = osc.tick_2x_pwm_pam_tzfm(
                        tables, f_hz / FS_2X, prev_duty, duty, prev_pam, pam, true, &[],
                    );
                    prev_duty = duty;
                    prev_pam = pam;
                    y
                }
                7 => {
                    let (f_hz, drive, bias) = mod_freq_hz_at_time(7, t_sec, dur);
                    osc.tick_2x_buchla259_tzfm(tables, f_hz / FS_2X, drive, bias)
                }
                8 => osc.tick_2x_saw_tzfm(tables, STATIC_SAW_HZ / FS_2X, &[]).0,
                9 => osc.tick_2x_sine_tzfm(tables, STATIC_SAW_HZ / FS_2X),
                _ => 0.0,
            };
        }
        out.push(0.85 * osc.decimate_2x_to_1x(tables, s_2x[0], s_2x[1]));
    }
    out
}

/// An oversampled reference oscillator: `os` x 48 kHz, point-sampled or box-averaged,
/// decimated straight to 48 kHz by one Kaiser-sinc FIR of `32·os − 1` taps (±16 output
/// samples), cut-off 22 kHz, β = 12.6.
struct Reference {
    os: usize,
    boxed: bool,
    fir: Vec<f64>,
}

impl Reference {
    fn new(os: usize, boxed: bool) -> Self {
        Self { os, boxed, fir: build_kaiser_decimator(os) }
    }
}

fn build_kaiser_decimator(os: usize) -> Vec<f64> {
    let fs_os = FS_BASE * os as f64;
    let n_taps = os * 32 - 1;
    let half = ((n_taps - 1) / 2) as f64;
    let fc = 22_000.0 / fs_os;
    let beta = 12.6;
    let i0_b = bessel_i0(beta);
    let mut h = vec![0.0_f64; n_taps];
    let mut sum = 0.0;
    for (i, val) in h.iter_mut().enumerate() {
        let t = (i as f64) - half;
        let r = (t / (half + 1.0)).clamp(-1.0, 1.0);
        let win = bessel_i0(beta * (1.0 - r * r).max(0.0).sqrt()) / i0_b;
        let arg = 2.0 * PI * fc * t;
        let sinc = if arg.abs() < 1e-12 { 1.0 } else { arg.sin() / arg };
        *val = 2.0 * fc * sinc * win;
        sum += *val;
    }
    for val in &mut h {
        *val /= sum;
    }
    h
}

/// Periodic antiderivatives (zero-mean waveforms, so each is 1-periodic and continuous).
mod antideriv {
    /// saw `2 frac(x) − 1`
    pub fn saw(x: f64) -> f64 {
        let f = x - x.floor();
        f * f - f
    }
    /// triangle rising −1 → 1 on [0, s), falling 1 → −1 on [s, 1)
    pub fn tri(x: f64, s: f64) -> f64 {
        let f = x - x.floor();
        if f < s { -f + f * f / s } else { let y = f - s; y - y * y / (1.0 - s) }
    }
    /// DC-balanced pulse: 2(1 − d) on [0, d), −2d on [d, 1)
    pub fn pulse(x: f64, d: f64) -> f64 {
        let f = x - x.floor();
        if f < d { 2.0 * (1.0 - d) * f } else { 2.0 * d * (1.0 - d) - 2.0 * d * (f - d) }
    }
}

/// Exact mean of a waveform (given by its periodic antiderivative `big_f` and its value
/// `w`) over one sub-tick whose phase moves linearly from `p0` to `p1` (unwrapped).
/// Point sample at the end of the sub-tick (the classic naive oscillator), or the exact
/// box mean over it.
fn sample(big_f: &dyn Fn(f64) -> f64, w: &dyn Fn(f64) -> f64, p0: f64, p1: f64, boxed: bool) -> f64 {
    if boxed { box_mean(big_f, w, p0, p1) } else { w(p1) }
}

fn box_mean(big_f: &dyn Fn(f64) -> f64, w: &dyn Fn(f64) -> f64, p0: f64, p1: f64) -> f64 {
    let dp = p1 - p0;
    if dp.abs() < 1e-9 {
        w(0.5 * (p0 + p1))
    } else {
        // shift both ends by the same integer to keep the arguments small
        let k = p0.floor();
        (big_f(p1 - k) - big_f(p0 - k)) / dp
    }
}

/// Streaming oversampled reference generator (a ring of the decimator's length, not a
/// buffer of the whole render).
///
/// With `boxed`, every sub-tick holds the waveform's **exact mean** over the sub-tick
/// (phase linear across it), not a point sample: for the discontinuous waveforms a point
/// sample would leave an alias floor near −62 dB (saw at 1.2 kHz) from harmonics around
/// multiples of 12.288 MHz, whereas the box mean puts a sinc zero on each of them. Smooth
/// waveforms (sine, the folder, which have no such harmonics) stay point-sampled.
fn render_reference_case(case_idx: usize, n_samples: usize, r: &Reference) -> Vec<f64> {
    let (os, boxed, fir) = (r.os, r.boxed, &r.fir);
    let fs_os = FS_BASE * os as f64;
    let dur = (n_samples as f64) / FS_BASE;
    let ring_len = fir.len().next_power_of_two();
    let mut hist = vec![0.0_f64; ring_len];
    let mut wr = 0_usize;

    let mut phi_a = 0.0_f64;
    let mut phi_b = 0.0_f64;
    let mut momentum = 0.0_f64;
    let gamma_256 = (-0.5 / (2.5 * (os as f64 / 2.0))).exp(); // CB-SPMP damping τ_d = 2.5 2x-ticks
    // Phase advance over one sub-tick [t, t + h]: accurate references integrate the
    // frequency law by Simpson's rule (error O(h⁵)); the naive oscillator is the classic
    // accumulator `f(t)·h` (a left Riemann sum, whose O(h) error follows the modulation).
    let adv = |f: &dyn Fn(f64) -> f64, t: f64| {
        let h = 1.0 / fs_os;
        if boxed { (f(t) + 4.0 * f(t + 0.5 * h) + f(t + h)) * h / 6.0 } else { f(t) * h }
    };
    let saw_mean = |p0: f64, p1: f64| sample(&antideriv::saw, &|x| 2.0 * (x - x.floor()) - 1.0, p0, p1, boxed);

    let mut out = Vec::with_capacity(n_samples);
    for n in 0..n_samples {
        for sub in 0..os {
            let tick = (n * os + sub) as f64;
            let t_sec = tick / fs_os;
            let prog = (t_sec / dur).clamp(0.0, 1.0);

            let sample_256 = match case_idx {
                0 => {
                    let p0 = phi_a;
                    phi_a += adv(&|t: f64| mod_freq_hz_at_time(0, t, dur).0, t_sec);
                    let y = saw_mean(p0, phi_a);
                    phi_a = phi_a.rem_euclid(1.0);
                    y
                }
                1 => {
                    phi_a = (phi_a + adv(&|t: f64| mod_freq_hz_at_time(1, t, dur).0, t_sec)).rem_euclid(1.0);
                    (TAU * phi_a).sin()
                }
                2 if boxed => {
                    // Accurate references integrate the self-FM ODE itself by RK4:
                    // dφ/dt = 480 + v(p), dp/dt = (β(t) sin 2πφ − p)/τ, τ = 2.5 2x ticks.
                    let (h, tau_s, vmax) = (1.0 / fs_os, 2.5 / FS_2X, 0.44 * FS_2X);
                    let rhs = |t: f64, ph: f64, p: f64| {
                        let beta = 14.0 * (t / dur).clamp(0.0, 1.0) * 480.0;
                        (480.0 + p / (1.0 + (p / vmax).powi(2)).sqrt(), (beta * (TAU * ph).sin() - p) / tau_s)
                    };
                    let p0 = phi_a;
                    let (k1, k2, k3, k4) = rk4_stages(&rhs, t_sec, h, phi_a, momentum);
                    phi_a += h / 6.0 * (k1.0 + 2.0 * k2.0 + 2.0 * k3.0 + k4.0);
                    momentum += h / 6.0 * (k1.1 + 2.0 * k2.1 + 2.0 * k3.1 + k4.1);
                    let y = saw_mean(p0, phi_a);
                    phi_a = phi_a.rem_euclid(1.0);
                    y
                }
                3 if boxed => {
                    // Accurate references integrate the cross-FM ODE itself by RK4.
                    let h = 1.0 / fs_os;
                    let rhs = |t: f64, a: f64, b: f64| {
                        let d = 16_000.0 * (t / dur).clamp(0.0, 1.0);
                        (523.25 + d * (TAU * b).sin(), 783.99 + 0.85 * d * (TAU * a).sin())
                    };
                    let (a0, b0) = (phi_a, phi_b);
                    let (k1, k2, k3, k4) = rk4_stages(&rhs, t_sec, h, phi_a, phi_b);
                    phi_a += h / 6.0 * (k1.0 + 2.0 * k2.0 + 2.0 * k3.0 + k4.0);
                    phi_b += h / 6.0 * (k1.1 + 2.0 * k2.1 + 2.0 * k3.1 + k4.1);
                    let y = 0.5 * (saw_mean(a0, phi_a) + saw_mean(b0, phi_b));
                    phi_a = phi_a.rem_euclid(1.0);
                    phi_b = phi_b.rem_euclid(1.0);
                    y
                }
                2 => {
                    // Lorentz-bounded self-TZFM, same two-stage momentum law per sub-tick
                    let beta_hz = 14.0 * prog * 480.0;
                    let vmax_hz = 0.44 * FS_2X;
                    momentum = gamma_256 * momentum + (1.0 - gamma_256) * beta_hz * (TAU * phi_a).sin();
                    momentum = gamma_256 * momentum + (1.0 - gamma_256) * beta_hz * (TAU * phi_a).sin();
                    let vel_hz = momentum / (1.0 + (momentum / vmax_hz).powi(2)).sqrt();
                    let p0 = phi_a;
                    phi_a += (480.0 + vel_hz) / fs_os;
                    let y = saw_mean(p0, phi_a);
                    phi_a = phi_a.rem_euclid(1.0);
                    y
                }
                3 => {
                    // Störmer–Verlet split per sub-tick (A half, B full, A half)
                    let depth_hz = 16_000.0 * prog;
                    let (a0, b0) = (phi_a, phi_b);
                    let wa = 523.25 + depth_hz * (TAU * phi_b).sin();
                    phi_a += 0.5 * wa / fs_os;
                    let wb = 783.99 + 0.85 * depth_hz * (TAU * phi_a).sin();
                    phi_b += wb / fs_os;
                    let wa2 = 523.25 + depth_hz * (TAU * phi_b).sin();
                    phi_a += 0.5 * wa2 / fs_os;
                    let y = 0.5 * (saw_mean(a0, phi_a) + saw_mean(b0, phi_b));
                    phi_a = phi_a.rem_euclid(1.0);
                    phi_b = phi_b.rem_euclid(1.0);
                    y
                }
                4 => {
                    // leader wraps (either direction) reset the follower to 0
                    let l0 = phi_b;
                    let l1 = l0 + adv(&|t: f64| 483.1 + 2400.0 * (TAU * 719.3 * t).sin(), t_sec);
                    let dp = adv(&|t: f64| 2197.4 + 6600.0 * (t / dur).clamp(0.0, 1.0), t_sec);
                    let y = if l1.floor() != l0.floor() && !boxed {
                        // point-sampled: hard reset to 0 at the sub-tick (the original reference)
                        phi_a = 0.0;
                        -1.0
                    } else if l1.floor() != l0.floor() {
                        let target = if l1 > l0 { l1.floor() } else { l0.floor() };
                        let alpha = (target - l0) / (l1 - l0);
                        let before = saw_mean(phi_a, phi_a + alpha * dp);
                        let after = saw_mean(0.0, (1.0 - alpha) * dp);
                        phi_a = (1.0 - alpha) * dp;
                        alpha * before + (1.0 - alpha) * after
                    } else {
                        let p0 = phi_a;
                        phi_a += dp;
                        let y = saw_mean(p0, phi_a);
                        phi_a = phi_a.rem_euclid(1.0);
                        y
                    };
                    phi_b = l1.rem_euclid(1.0);
                    y
                }
                5 => {
                    let (_, sym, _) = mod_freq_hz_at_time(5, t_sec, dur);
                    let p0 = phi_a;
                    phi_a += adv(&|t: f64| mod_freq_hz_at_time(5, t, dur).0, t_sec);
                    let w = |x: f64| {
                        let f = x - x.floor();
                        if f < sym { -1.0 + 2.0 * f / sym } else { 1.0 - 2.0 * (f - sym) / (1.0 - sym) }
                    };
                    let y = sample(&|x| antideriv::tri(x, sym), &w, p0, phi_a, boxed);
                    phi_a = phi_a.rem_euclid(1.0);
                    y
                }
                6 => {
                    let (_, duty, pam) = mod_freq_hz_at_time(6, t_sec, dur);
                    let p0 = phi_a;
                    phi_a += adv(&|t: f64| mod_freq_hz_at_time(6, t, dur).0, t_sec);
                    let w = |x: f64| if x - x.floor() < duty { 2.0 * (1.0 - duty) } else { -2.0 * duty };
                    let y = sample(&|x| antideriv::pulse(x, duty), &w, p0, phi_a, boxed);
                    phi_a = phi_a.rem_euclid(1.0);
                    y * pam
                }
                7 => {
                    let (_, drive, bias) = mod_freq_hz_at_time(7, t_sec, dur);
                    phi_a = (phi_a + adv(&|t: f64| mod_freq_hz_at_time(7, t, dur).0, t_sec)).rem_euclid(1.0);
                    buchla259_fold_scalar(drive * (TAU * phi_a).sin() + bias)
                }
                // Static tones: phase from the exact rational f/fs = 2469 / (96000·os), so no
                // accumulator rounding drifts the pitch over 10^8 sub-ticks.
                8 => {
                    let p0 = exact_static_phase(n * os + sub, os);
                    let y = saw_mean(p0, p0 + STATIC_SAW_HZ / fs_os);
                    y
                }
                9 => (TAU * exact_static_phase(n * os + sub + 1, os)).sin(),
                _ => 0.0,
            };

            hist[wr] = sample_256;
            wr = (wr + 1) & (ring_len - 1);
        }

        // Decimate os x -> 1x via the symmetric FIR dot product
        let latest = (wr + ring_len - 1) & (ring_len - 1);
        let mut acc = 0.0_f64;
        let n_taps = fir.len();
        let center = (n_taps - 1) / 2;
        acc += fir[center] * hist[(latest + ring_len - center) & (ring_len - 1)];
        for k in 0..center {
            let h_k = fir[k];
            let s1 = hist[(latest + ring_len - k) & (ring_len - 1)];
            let s2 = hist[(latest + ring_len - (n_taps - 1 - k)) & (ring_len - 1)];
            acc = h_k.mul_add(s1 + s2, acc);
        }
        out.push(0.85 * acc);
    }
    out
}

/// The four stages of one classical RK4 step of a 2-state ODE.
#[allow(clippy::type_complexity)]
fn rk4_stages(f: &dyn Fn(f64, f64, f64) -> (f64, f64), t: f64, h: f64, x: f64, y: f64) -> ((f64, f64), (f64, f64), (f64, f64), (f64, f64)) {
    let k1 = f(t, x, y);
    let k2 = f(t + 0.5 * h, x + 0.5 * h * k1.0, y + 0.5 * h * k1.1);
    let k3 = f(t + 0.5 * h, x + 0.5 * h * k2.0, y + 0.5 * h * k2.1);
    let k4 = f(t + h, x + h * k3.0, y + h * k3.1);
    (k1, k2, k3, k4)
}

/// `frac(STATIC_SAW_HZ · tick / fs_os)` computed exactly (1234.5 Hz = 2469/2 Hz).
fn exact_static_phase(tick: usize, os: usize) -> f64 {
    const _: () = assert!(STATIC_SAW_HZ == 1234.5);
    let den = 96_000 * os as u128;
    ((2469 * tick as u128) % den) as f64 / den as f64
}

/// Writes zero-dependency 32-bit IEEE Float RIFF WAV (`format_tag = 3`) so DAWs & analyzers read full dynamic range.
fn write_wav_f32(path: &Path, samples: &[f64], sample_rate: u32) -> std::io::Result<()> {
    let mut f = BufWriter::new(File::create(path)?);
    let data_bytes = (samples.len() * 4) as u32;
    let riff_size = 36 + data_bytes;

    f.write_all(b"RIFF")?;
    f.write_all(&riff_size.to_le_bytes())?;
    f.write_all(b"WAVEfmt ")?;
    f.write_all(&16_u32.to_le_bytes())?;
    f.write_all(&3_u16.to_le_bytes())?; // 3 = IEEE 32-bit float
    f.write_all(&1_u16.to_le_bytes())?; // 1 channel (Mono)
    f.write_all(&sample_rate.to_le_bytes())?;
    f.write_all(&(sample_rate * 4).to_le_bytes())?;
    f.write_all(&4_u16.to_le_bytes())?;
    f.write_all(&32_u16.to_le_bytes())?;
    f.write_all(b"data")?;
    f.write_all(&data_bytes.to_le_bytes())?;

    for &s in samples {
        f.write_all(&(s as f32).to_le_bytes())?;
    }
    f.flush()
}

fn peak(sig: &[f64]) -> f64 {
    sig.iter().fold(0.0_f64, |m, x| m.max(x.abs()))
}

fn db(x: f64) -> f64 {
    20.0 * x.abs().max(1e-300).log10()
}

/// Zero-phase amplitude response of the (symmetric) 256x reference decimator at the
/// 48 kHz FFT bins `k * 48000 / nfft`, `k < nfft/2`.
fn ref_fir_gain(fir: &[f64], os: usize, nfft: usize) -> Vec<f64> {
    let fs_os = FS_BASE * os as f64;
    let c = (fir.len() - 1) / 2;
    let k_max = (BAND_HZ.1 * nfft as f64 / FS_BASE) as usize + 2;
    let mut g = vec![1.0; nfft / 2];
    for (k, gk) in g.iter_mut().enumerate().take(k_max) {
        let w = TAU * (k as f64 * FS_BASE / nfft as f64) / fs_os;
        let mut s = fir[c];
        for j in 1..=c {
            s += 2.0 * fir[c + j] * (w * j as f64).cos();
        }
        *gk = s;
    }
    g
}

struct Comparison {
    /// Fractional delay (48 kHz samples) applied to `a` to match `b`.
    delay: f64,
    snr_full_db: f64,
    snr_first_db: f64,
    /// `a` shifted by `delay`, band-limited to `BAND_HZ`.
    a_aligned: Vec<f64>,
    /// In-band residual `a_aligned - b` (reference droop removed).
    residual: Vec<f64>,
}

/// Aligns `a` to `b` with the fractional delay (and, unless `exact_gain`, a least-squares real
/// gain) minimising their difference in `BAND_HZ`, then measures the residual.
fn compare(a: &[f64], a_gain: &[f64], b: &[f64], ref_gain: &[f64], nfft: usize, exact_gain: bool) -> Comparison {
    // Two passes: the end tapers are applied before the fractional shift, so a large shift
    // misaligns `a`'s tapers against `b`'s and biases the band-wide fit. Shift `a` by the
    // whole-sample part of the first estimate, re-taper, then fit the remainder.
    let first = compare_once(a, a_gain, b, ref_gain, nfft, exact_gain, 0.0);
    let k = first.delay.round() as isize;
    let n = a.len() as isize;
    let shifted: Vec<f64> = (0..n).map(|i| {
        let j = i + k; // a_aligned(t) = a(t + delay)
        if (0..n).contains(&j) { a[j as usize] } else { 0.0 }
    }).collect();
    let second = compare_once(&shifted, a_gain, b, ref_gain, nfft, exact_gain, 0.0);
    // third pass: taper `a` where it will land after the fractional shift
    let mut c = compare_once(&shifted, a_gain, b, ref_gain, nfft, exact_gain, second.delay);
    c.delay += k as f64;
    c
}

fn compare_once(a: &[f64], a_gain: &[f64], b: &[f64], ref_gain: &[f64], nfft: usize, exact_gain: bool, taper_shift: f64) -> Comparison {
    let n = a.len().min(b.len());
    // Smooth (raised-cosine) tapers at both ends: a hard start/stop, shifted by a fractional
    // delay and then band-limited, rings far into the signal and caps the measurable SNR
    // near 80 dB. The measurement windows below lie where both tapers are exactly 1.
    const TAPER: usize = 6000;
    // `shift`: evaluate the taper at `i + shift`, so that after `a` is advanced by `shift`
    // its taper coincides with `b`'s.
    let spec = |x: &[f64], shift: f64| {
        let mut re = vec![0.0; nfft];
        let mut im = vec![0.0; nfft];
        for i in 0..n {
            let p = i as f64 + shift;
            // zero over the first/last 256 samples: the engines' start-up transients differ
            let e = (p.min((n - 1) as f64 - p) - 256.0).max(0.0);
            let w = if e >= TAPER as f64 { 1.0 } else { 0.5 - 0.5 * (std::f64::consts::PI * e / TAPER as f64).cos() };
            re[i] = x[i] * w;
        }
        fft(&mut re, &mut im, false);
        (re, im)
    };
    let (mut ar, mut ai) = spec(a, taper_shift);
    for k in 0..nfft / 2 {
        ar[k] /= a_gain[k];
        ai[k] /= a_gain[k];
    }
    let (br, bi) = spec(b, 0.0);
    let k_lo = (BAND_HZ.0 * nfft as f64 / FS_BASE).ceil() as usize;
    let k_hi = (BAND_HZ.1 * nfft as f64 / FS_BASE) as usize;
    // reference with its decimator droop divided out
    let bc: Vec<(f64, f64)> = (0..=k_hi).map(|k| (br[k] / ref_gain[k], bi[k] / ref_gain[k])).collect();

    // cost(τ) = Σ |A e^{iωτ} − B|² over the band; maximise Re Σ A e^{iωτ} B*.
    let corr = |tau: f64| {
        let mut s = 0.0;
        for k in k_lo..=k_hi {
            let w = TAU * k as f64 / nfft as f64 * tau;
            let (c, si) = (w.cos(), w.sin());
            let (xr, xi) = (ar[k] * c - ai[k] * si, ar[k] * si + ai[k] * c);
            s += xr * bc[k].0 + xi * bc[k].1;
        }
        s
    };
    let mut best = (f64::MIN, 0.0);
    for lag in -80..=80 {
        let c = corr(lag as f64);
        if c > best.0 {
            best = (c, lag as f64);
        }
    }
    let (mut lo, mut hi) = (best.1 - 1.0, best.1 + 1.0);
    for _ in 0..60 {
        let m1 = lo + (hi - lo) / 3.0;
        let m2 = hi - (hi - lo) / 3.0;
        if corr(m1) < corr(m2) { lo = m1 } else { hi = m2 }
    }
    let mut tau = 0.5 * (lo + hi);
    // The peak of corr is flat (quadratic), so comparing values there resolves τ only to
    // about √ε (a phase error near 1e-6 rad, a false −125 dB floor). Polish τ on the root of
    // the derivative, which crosses zero linearly: corr'(τ) = −Im Σ ω_k A_k e^{iω_kτ} B_k*.
    let dcorr = |tau: f64| {
        let mut s = 0.0;
        for k in k_lo..=k_hi {
            let wk = TAU * k as f64 / nfft as f64;
            let (c, si) = ((wk * tau).cos(), (wk * tau).sin());
            let (xr, xi) = (ar[k] * c - ai[k] * si, ar[k] * si + ai[k] * c);
            s -= wk * (xi * bc[k].0 - xr * bc[k].1);
        }
        s
    };
    let (mut a0, mut a1) = (tau - 1e-3, tau + 1e-3);
    let (d0, d1) = (dcorr(a0), dcorr(a1));
    if d0 > 0.0 && d1 < 0.0 {
        for _ in 0..80 {
            let m = 0.5 * (a0 + a1);
            if dcorr(m) > 0.0 { a0 = m } else { a1 = m }
        }
        tau = 0.5 * (a0 + a1);
    }

    // aligned, band-limited spectra -> time domain
    let mut xr = vec![0.0; nfft];
    let mut xi = vec![0.0; nfft];
    let mut yr = vec![0.0; nfft];
    let mut yi = vec![0.0; nfft];
    for k in k_lo..=k_hi {
        let w = TAU * k as f64 / nfft as f64 * tau;
        let (c, si) = (w.cos(), w.sin());
        xr[k] = ar[k] * c - ai[k] * si;
        xi[k] = ar[k] * si + ai[k] * c;
        yr[k] = bc[k].0;
        yi[k] = bc[k].1;
        // Hermitian mirror for a real signal
        xr[nfft - k] = xr[k];
        xi[nfft - k] = -xi[k];
        yr[nfft - k] = yr[k];
        yi[nfft - k] = -yi[k];
    }
    fft(&mut xr, &mut xi, true);
    fft(&mut yr, &mut yi, true);
    let mut a_al: Vec<f64> = xr[..n].to_vec();
    let b_bl: Vec<f64> = yr[..n].to_vec();

    if !exact_gain {
        // least-squares gain on the interior (for engines with their own output scale)
        let (s0, s1) = (8192, n - 8192);
        let num: f64 = (s0..s1).map(|i| a_al[i] * b_bl[i]).sum();
        let den: f64 = (s0..s1).map(|i| a_al[i] * a_al[i]).sum();
        let g = if den > 0.0 { num / den } else { 1.0 };
        a_al.iter_mut().for_each(|v| *v *= g);
    }
    let residual: Vec<f64> = a_al.iter().zip(&b_bl).map(|(x, y)| x - y).collect();
    let snr = |s0: usize, s1: usize| {
        let pe: f64 = residual[s0..s1].iter().map(|x| x * x).sum();
        let pb: f64 = b_bl[s0..s1].iter().map(|x| x * x).sum();
        10.0 * (pb / pe.max(1e-300)).log10()
    };
    // interior only: the brick-wall band limit rings near the start and end of the render
    Comparison {
        delay: tau,
        snr_full_db: snr(8192, n - 8192),
        snr_first_db: snr(8192, 8192 + 9600),
        a_aligned: a_al,
        residual,
    }
}

/// In-place iterative radix-2 complex FFT (`inverse` scales by 1/n).
fn fft(re: &mut [f64], im: &mut [f64], inverse: bool) {
    let n = re.len();
    let mut j = 0_usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let sign = if inverse { 1.0 } else { -1.0 };
    let mut len = 2_usize;
    while len <= n {
        let half = len >> 1;
        for k in 0..half {
            // exact twiddles (no recurrence drift) for a clean -150 dB floor
            let ang = sign * TAU * k as f64 / len as f64;
            let (wr, wi) = (ang.cos(), ang.sin());
            for start in (0..n).step_by(len) {
                let (p, q) = (start + k, start + k + half);
                let v_r = re[q] * wr - im[q] * wi;
                let v_i = re[q] * wi + im[q] * wr;
                re[q] = re[p] - v_r;
                im[q] = im[p] - v_i;
                re[p] += v_r;
                im[p] += v_i;
            }
        }
        len <<= 1;
    }
    if inverse {
        let s = 1.0 / n as f64;
        re.iter_mut().for_each(|x| *x *= s);
        im.iter_mut().for_each(|x| *x *= s);
    }
}


// ---------------------------------------------------------------------------------------
// CB-SPMP v3 exact core
// ---------------------------------------------------------------------------------------

/// `(f, df/dt)` of a law in Hz at time `t` s, the derivative by a central difference.
fn law_d(f: &dyn Fn(f64) -> f64, t: f64) -> (f64, f64) {
    let h = 1e-4 / FS_2X;
    (f(t), (f(t + h) - f(t - h)) / (2.0 * h))
}

/// `(ω, dω/dt)` in cycles per 2x tick (per tick) at tick time `t`.
fn tick_law(f_hz: &dyn Fn(f64) -> f64, t: f64) -> (f64, f64) {
    let (f, df) = law_d(f_hz, t / FS_2X);
    (f / FS_2X, df / (FS_2X * FS_2X))
}

/// Renders a case with the v3 exact projection core ([`cb_spmp_handover::exact`]): the
/// phase of each 2x tick is the quintic Hermite of the true trajectory (analytic law, or
/// RK4 of the feedback ODE), and the tick's Legendre moments are integrated between the
/// waveform's events located on that phase. Same ring and halfband as v2.2. Tick `j`
/// covers 2x time `[j − 1, j]` (as v2.2) and every phase starts at 0 at `t = 0`.
fn render_exact_case(case_idx: usize, n_samples: usize, tables: &CbSpmpTables) -> Vec<f64> {
    use cb_spmp_handover::exact::{self, CrossTzfmPair, LorentzSelfTzfm, PhaseClock, PhasePoly, Shape};
    let dur = (n_samples as f64) / FS_BASE;
    let mut osc = CbSpmpOscillator::default();
    let mut out = Vec::with_capacity(n_samples);

    // ω law in cycles per 2x tick of tick time `t`, with its derivative per tick.
    let f_main = move |t: f64| match case_idx {
        2 => 480.0,
        4 => 2197.4 + 6600.0 * (t / dur).clamp(0.0, 1.0),
        8 | 9 => STATIC_SAW_HZ,
        _ => mod_freq_hz_at_time(case_idx, t, dur).0,
    };
    let f_lead = |t: f64| 483.1 + 2400.0 * (TAU * 719.3 * t).sin();
    let law_main = |t: f64| tick_law(&f_main, t);
    let law_lead = |t: f64| tick_law(&f_lead, t);
    // clocks start at t = −1 tick with the phase that reaches 0 at t = 0
    let start = |law: &dyn Fn(f64) -> (f64, f64)| {
        let mut c = PhaseClock::default();
        let g = c.tick(-1.0, law);
        PhaseClock { phi: -(g.eval(1.0) - g.eval(0.0)) }
    };
    let mut clock = start(&law_main);
    let mut lead = start(&law_lead);
    // the feedback is off for t < 0, so the first tick runs at the carrier frequency
    let mut selfz = LorentzSelfTzfm { phi: -480.0 / FS_2X, p: 0.0 };
    let mut cross = CrossTzfmPair { phi_a: -523.25 / FS_2X, phi_b: -783.99 / FS_2X };
    // parameter laws as cubic Hermite polynomials over the tick (`t` in ticks)
    let ctl = |k: usize, t: f64| {
        let f = |s: f64| {
            let (_, a, b) = mod_freq_hz_at_time(case_idx, s / FS_2X, dur);
            if k == 1 { a } else { b }
        };
        let d = |s: f64| (f(s + 1e-4) - f(s - 1e-4)) / 2e-4;
        PhasePoly::hermite3(f(t), d(t), f(t + 1.0), d(t + 1.0))
    };

    let mut sync = Vec::new();
    for n in 0..n_samples {
        let mut s_2x = [0.0_f64; 2];
        for sub in 0..2 {
            let j = (2 * n + sub) as f64;
            let t0 = j - 1.0;
            let prog = |t: f64| (t / FS_2X / dur).clamp(0.0, 1.0);
            let mu = match case_idx {
                0 | 8 => exact::project_tick(&clock.tick(t0, &law_main), &Shape::Saw, &[]).0,
                1 | 9 => exact::project_tick(&clock.tick(t0, &law_main), &Shape::Sine, &[]).0,
                2 => {
                    let b = |t: f64| 14.0 * prog(t) * 480.0 / FS_2X;
                    let g = selfz.tick(480.0 / FS_2X, b(t0), b(t0 + 1.0), 2.5, 0.44);
                    exact::project_tick(&g, &Shape::Saw, &[]).0
                }
                3 => {
                    let b = |t: f64| 16_000.0 * prog(t) / FS_2X;
                    let (ga, gb) = cross.tick(
                        523.25 / FS_2X, 783.99 / FS_2X,
                        (b(t0), b(t0 + 1.0)), (0.85 * b(t0), 0.85 * b(t0 + 1.0)),
                    );
                    let (ma, _) = exact::project_tick(&ga, &Shape::Saw, &[]);
                    let (mb, _) = exact::project_tick(&gb, &Shape::Saw, &[]);
                    let mut m = Vec8::default();
                    for d in 0..8 {
                        m.0[d] = 0.5 * (ma.0[d] + mb.0[d]);
                    }
                    m
                }
                4 => {
                    let gl = lead.tick(t0, &law_lead);
                    sync.clear();
                    exact::sync_events(&gl, 0.0, TzSyncMode::Bidirectional, &mut sync);
                    let g = clock.tick(t0, &law_main);
                    let (m, end) = exact::project_tick(&g, &Shape::Saw, &sync);
                    clock.phi = end.rem_euclid(1.0);
                    m
                }
                5 => {
                    let (_, sym, _) = mod_freq_hz_at_time(5, (t0 + 0.5) / FS_2X, dur);
                    exact::project_tick(&clock.tick(t0, &law_main), &Shape::Triangle { sym }, &[]).0
                }
                6 => {
                    let shape = Shape::Pulse { duty: ctl(1, t0), pam: ctl(2, t0), dc_balanced: true };
                    exact::project_tick(&clock.tick(t0, &law_main), &shape, &[]).0
                }
                7 => {
                    let (_, d0, bias) = mod_freq_hz_at_time(7, t0 / FS_2X, dur);
                    let (_, d1, _) = mod_freq_hz_at_time(7, (t0 + 1.0) / FS_2X, dur);
                    let shape = Shape::Folder { drive0: d0, drive1: d1, bias };
                    exact::project_tick(&clock.tick(t0, &law_main), &shape, &[]).0
                }
                _ => Vec8::default(),
            };
            s_2x[sub] = osc.push_moments(tables, &mu);
        }
        out.push(0.85 * osc.decimate_2x_to_1x(tables, s_2x[0], s_2x[1]));
    }
    out
}

/// Amplitude response of the CB-SPMP ring + halfband at the 48 kHz FFT bins below the band
/// edge, from the engine's own impulse responses: per moment `d` the ring's response
/// `h_d[m]` to a unit moment, and the halfband's even/odd polyphase responses. A tone
/// `e^{iθt}` (θ per 2x tick) has tick moments `e^{iθk} M_d(θ)`, `M_d = ∫₀¹ P_d(2u−1) e^{iθu} du`.
fn cb_gain(tables: &CbSpmpTables, nfft: usize) -> Vec<f64> {
    let ring_ir: Vec<Vec<f64>> = (0..8)
        .map(|d| {
            let mut o = CbSpmpOscillator::default();
            (0..24)
                .map(|m| {
                    let mut mu = Vec8::default();
                    if m == 0 {
                        mu.0[d] = 1.0;
                    }
                    o.push_moments(tables, &mu)
                })
                .collect()
        })
        .collect();
    let hb_ir = |odd: bool| -> Vec<f64> {
        let mut o = CbSpmpOscillator::default();
        (0..80)
            .map(|n| {
                let x = if n == 0 { 1.0 } else { 0.0 };
                if odd { o.decimate_2x_to_1x(tables, 0.0, x) } else { o.decimate_2x_to_1x(tables, x, 0.0) }
            })
            .collect()
    };
    let (h_e, h_o) = (hb_ir(false), hb_ir(true));
    // 8-panel Gauss–Legendre for M_d
    let (xs, ws) = gauss_legendre(16);
    let k_max = (BAND_HZ.1 * nfft as f64 / FS_BASE) as usize + 2;
    let mut g = vec![1.0; nfft / 2];
    for (k, gk) in g.iter_mut().enumerate().take(k_max) {
        let th = TAU * (k as f64 * FS_BASE / nfft as f64) / FS_2X;
        let mut m_d = [(0.0, 0.0); 8];
        for (x, w) in xs.iter().zip(&ws) {
            let u = 0.5 * (x + 1.0);
            let p = legendre_p8(*x);
            for d in 0..8 {
                m_d[d].0 += 0.5 * w * p[d] * (th * u).cos();
                m_d[d].1 += 0.5 * w * p[d] * (th * u).sin();
            }
        }
        let (mut rr, mut ri) = (0.0, 0.0);
        for d in 0..8 {
            for (m, h) in ring_ir[d].iter().enumerate() {
                let (c, s) = ((th * m as f64).cos(), -(th * m as f64).sin());
                let (ar, ai) = (m_d[d].0 * c - m_d[d].1 * s, m_d[d].0 * s + m_d[d].1 * c);
                rr += h * ar;
                ri += h * ai;
            }
        }
        let (mut hr, mut hi) = (0.0, 0.0);
        for n in 0..h_e.len() {
            let a = -2.0 * th * n as f64;
            hr += h_e[n] * a.cos() + h_o[n] * (a + th).cos();
            hi += h_e[n] * a.sin() + h_o[n] * (a + th).sin();
        }
        *gk = (rr * rr + ri * ri).sqrt() * (hr * hr + hi * hi).sqrt();
    }
    g
}

/// Gauss–Legendre nodes and weights on [−1, 1] (Newton on P_n).
fn gauss_legendre(n: usize) -> (Vec<f64>, Vec<f64>) {
    let mut xs = vec![0.0; n];
    let mut ws = vec![0.0; n];
    for i in 0..n {
        let mut x = (PI * (i as f64 + 0.75) / (n as f64 + 0.5)).cos();
        for _ in 0..100 {
            let (mut p0, mut p1) = (1.0, x);
            for k in 2..=n {
                let p2 = ((2 * k - 1) as f64 * x * p1 - (k - 1) as f64 * p0) / k as f64;
                p0 = p1;
                p1 = p2;
            }
            let dp = n as f64 * (x * p1 - p0) / (x * x - 1.0);
            let dx = p1 / dp;
            x -= dx;
            if dx.abs() < 1e-16 {
                let (mut q0, mut q1) = (1.0, x);
                for k in 2..=n {
                    let q2 = ((2 * k - 1) as f64 * x * q1 - (k - 1) as f64 * q0) / k as f64;
                    q0 = q1;
                    q1 = q2;
                }
                let dq = n as f64 * (x * q1 - q0) / (x * x - 1.0);
                xs[i] = x;
                ws[i] = 2.0 / ((1.0 - x * x) * dq * dq);
                break;
            }
        }
    }
    (xs, ws)
}


