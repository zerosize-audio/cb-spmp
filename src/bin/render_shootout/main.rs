//! Renders 32-bit IEEE Float WAV comparisons (48 kHz) & Blackman-Nuttall FFT SNR/Alias reports across 8 complex
//! Thru-Zero FM, Self-TZFM, 2-Op Symplectic Cross-TZFM, Hard-Sync, Triangle, PWM/PAM, and Buchla 259 cases.
//! Compares:
//!   1. CB-SPMP v2.2 (2x internal rate)
//!   2. Reference 256x Oversampled Regular Oscillator (12.288 MHz with 8191-tap -135 dB Kaiser-Sinc Decimator)
//!   3. `zerosize-audio/bluebox` adapter (via `--features bluebox-compare` or external CLI pipe)

use cb_spmp_handover::*;
use std::f64::consts::{PI, TAU};
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;

const FS_BASE: f64 = 48_000.0;
const FS_2X: f64 = 96_000.0;
const OVS_256: usize = 256;
const FS_256X: f64 = FS_BASE * (OVS_256 as f64); // 12.288 MHz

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

    println!("[1/3] Initializing CB-SPMP v2.2 tables & 8191-tap 256x Kaiser-Sinc decimator...");
    let tables = CbSpmpTables::new();
    let fir_256x = build_256x_kaiser_decimator();

    // 2.0 seconds per WAV showcase (96,000 samples @ 48 kHz)
    let n_samples = 96_000_usize;
    let nfft = 1 << 17;
    let ref_gain = ref_fir_gain(&fir_256x, nfft);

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

    let mut report = String::from(
        "# CB-SPMP v2.2 shootout: 2x engine vs 256x oversampled reference (vs Bluebox where it applies)\n\n\
         All figures are measured in the band 20 Hz - 19 kHz after aligning the two renders with the \
         fractional delay that minimises the residual, and after dividing out the reference \
         decimator's own passband droop. `SNR vs 256x` = 10 log10(reference power / residual power): \
         higher is better and it bounds the error of **both** renders (the 256x reference is a naive \
         oscillator and has its own alias floor). Chaotic feedback cases (self/cross-FM) are also compared \
         over a 0.2 s window starting at 0.17 s, where the trajectories have not yet diverged.\n\n\
         | Case | Description | Delay (samples) | SNR vs 256x, full (dB) | SNR vs 256x, 0.17-0.37 s (dB) | Bluebox SNR vs 256x (dB) |\n\
         | :--- | :--- | ---: | ---: | ---: | :--- |\n",
    );

    println!("[2/3] Rendering 8 complex TZFM test cases across engines...");
    // SHOOTOUT_CASES=1,9 renders a subset (1-based case numbers).
    let only: Option<Vec<usize>> = std::env::var("SHOOTOUT_CASES")
        .ok()
        .map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect());
    for (idx, case) in cases.iter().enumerate() {
        if only.as_ref().is_some_and(|o| !o.contains(&(idx + 1))) {
            continue;
        }
        let slug = case.slug;
        println!("  -> Rendering Case {}: {} ...", idx + 1, slug);
        let cb_wav = render_cb_spmp_case(idx, n_samples, &tables);
        let ref_wav = render_256x_reference_case(idx, n_samples, &fir_256x);
        let bb = bluebox_adapter::try_render_bluebox_case(idx, n_samples);

        let cmp = compare(&cb_wav, &ref_wav, &ref_gain, nfft, true);
        let bb_cell = match &bb {
            Some((y, note)) => {
                let c = compare(y, &ref_wav, &ref_gain, nfft, false);
                format!("{:.1} (gain/DC fitted; {note})", c.snr_full_db)
            }
            None => "n/a (no equivalent oscillator)".to_string(),
        };

        // One common gain per case (peak of all engines at -1 dBFS) keeps the files nullable.
        let mut peak = peak(&cb_wav).max(peak(&ref_wav));
        if let Some((y, _)) = &bb {
            peak = peak.max(self::peak(y));
        }
        let g = 10f64.powf(-1.0 / 20.0) / peak.max(1e-12);
        let scaled = |x: &[f64]| x.iter().map(|v| v * g).collect::<Vec<_>>();
        write_wav_f32(&out_dir.join(format!("{slug}_cb_spmp.wav")), &scaled(&cb_wav), FS_BASE as u32)?;
        write_wav_f32(&out_dir.join(format!("{slug}_ref_256x.wav")), &scaled(&ref_wav), FS_BASE as u32)?;
        write_wav_f32(&out_dir.join(format!("{slug}_cb_spmp_aligned.wav")), &scaled(&cmp.a_aligned), FS_BASE as u32)?;
        write_wav_f32(&out_dir.join(format!("{slug}_diff_cb_vs_256x.wav")), &scaled(&cmp.residual), FS_BASE as u32)?;
        if let Some((y, _)) = &bb {
            write_wav_f32(&out_dir.join(format!("{slug}_bluebox.wav")), &scaled(y), FS_BASE as u32)?;
        }

        let first = format!("{:.1}{}", cmp.snr_first_db, if case.chaotic { " (chaotic)" } else { "" });
        report.push_str(&format!(
            "| `{slug}` | {} | {:.3} | {:.1} | {first} | {bb_cell} |\n",
            case.desc, cmp.delay, cmp.snr_full_db
        ));
        println!("     delay {:.3}  SNR full {:.1} dB  first 0.2 s {:.1} dB", cmp.delay, cmp.snr_full_db, cmp.snr_first_db);
    }

    report.push_str(&format!(
        "\nReference decimator passband (divided out above): {:.3} dB at 15 kHz, {:.3} dB at 19 kHz.\n\n\
         Files per case: `*_cb_spmp.wav`, `*_ref_256x.wav`, `*_cb_spmp_aligned.wav` (CB-SPMP shifted by the \
         measured delay, so it nulls against the reference sample by sample), `*_diff_cb_vs_256x.wav` \
         (the in-band residual), and `*_bluebox.wav` where Bluebox has an equivalent oscillator. All files of \
         one case share one gain (loudest at -1 dBFS).\n",
        db(ref_gain[(15_000.0 * nfft as f64 / FS_BASE) as usize]),
        db(ref_gain[(19_000.0 * nfft as f64 / FS_BASE) as usize]),
    ));

    println!("[3/3] Writing quantitative report to output_wavs/SHOOTOUT_REPORT.md...");
    fs::write(out_dir.join("SHOOTOUT_REPORT.md"), &report)?;
    println!("Done! All 32-bit float WAVs and SHOOTOUT_REPORT.md are in output_wavs/.");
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

/// Builds an 8191-tap (+/-16 base samples at 256x = 12.288 MHz) Kaiser-Sinc (-135 dB, beta=12.6) decimator.
fn build_256x_kaiser_decimator() -> Vec<f64> {
    let n_taps = OVS_256 * 32 - 1; // 8191
    let half = ((n_taps - 1) / 2) as f64;
    let fc = 22_000.0 / FS_256X;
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

/// Streaming 256x reference generator (an 8192-element ring instead of a 200 MB buffer).
///
/// Every 12.288 MHz sub-tick holds the waveform's **exact mean** over the sub-tick
/// (phase linear across it), not a point sample: for the discontinuous waveforms a point
/// sample would leave an alias floor near −62 dB (saw at 1.2 kHz) from harmonics around
/// multiples of 12.288 MHz, whereas the box mean puts a sinc zero on each of them. Smooth
/// waveforms (sine, the folder, which have no such harmonics) stay point-sampled.
fn render_256x_reference_case(case_idx: usize, n_samples: usize, fir: &[f64]) -> Vec<f64> {
    let dur = (n_samples as f64) / FS_BASE;
    let ring_len = 8192_usize; // power of 2 >= 8191
    let mut hist = vec![0.0_f64; ring_len];
    let mut wr = 0_usize;

    let mut phi_a = 0.0_f64;
    let mut phi_b = 0.0_f64;
    let mut momentum = 0.0_f64;
    let gamma_256 = (-0.5 / (2.5 * 128.0_f64)).exp(); // the CB-SPMP damping τ_d = 2.5 2x-ticks
    let saw_mean = |p0: f64, p1: f64| box_mean(&antideriv::saw, &|x| 2.0 * (x - x.floor()) - 1.0, p0, p1);

    let mut out = Vec::with_capacity(n_samples);
    for n in 0..n_samples {
        for sub in 0..OVS_256 {
            let tick = (n * OVS_256 + sub) as f64;
            let t_sec = tick / FS_256X;
            let prog = (t_sec / dur).clamp(0.0, 1.0);

            let sample_256 = match case_idx {
                0 => {
                    let (f_hz, _, _) = mod_freq_hz_at_time(0, t_sec, dur);
                    let p0 = phi_a;
                    phi_a += f_hz / FS_256X;
                    let y = saw_mean(p0, phi_a);
                    phi_a = phi_a.rem_euclid(1.0);
                    y
                }
                1 => {
                    let (f_hz, _, _) = mod_freq_hz_at_time(1, t_sec, dur);
                    phi_a = (phi_a + f_hz / FS_256X).rem_euclid(1.0);
                    (TAU * phi_a).sin()
                }
                2 => {
                    // Lorentz-bounded self-TZFM, same two-stage momentum law per sub-tick
                    let beta_hz = 14.0 * prog * 480.0;
                    let vmax_hz = 0.44 * FS_2X;
                    momentum = gamma_256 * momentum + (1.0 - gamma_256) * beta_hz * (TAU * phi_a).sin();
                    momentum = gamma_256 * momentum + (1.0 - gamma_256) * beta_hz * (TAU * phi_a).sin();
                    let vel_hz = momentum / (1.0 + (momentum / vmax_hz).powi(2)).sqrt();
                    let p0 = phi_a;
                    phi_a += (480.0 + vel_hz) / FS_256X;
                    let y = saw_mean(p0, phi_a);
                    phi_a = phi_a.rem_euclid(1.0);
                    y
                }
                3 => {
                    // Störmer–Verlet split per sub-tick (A half, B full, A half)
                    let depth_hz = 16_000.0 * prog;
                    let (a0, b0) = (phi_a, phi_b);
                    let wa = 523.25 + depth_hz * (TAU * phi_b).sin();
                    phi_a += 0.5 * wa / FS_256X;
                    let wb = 783.99 + 0.85 * depth_hz * (TAU * phi_a).sin();
                    phi_b += wb / FS_256X;
                    let wa2 = 523.25 + depth_hz * (TAU * phi_b).sin();
                    phi_a += 0.5 * wa2 / FS_256X;
                    let y = 0.5 * (saw_mean(a0, phi_a) + saw_mean(b0, phi_b));
                    phi_a = phi_a.rem_euclid(1.0);
                    phi_b = phi_b.rem_euclid(1.0);
                    y
                }
                4 => {
                    // leader wraps (either direction) reset the follower to 0
                    let f_lead = 483.1 + 2400.0 * (TAU * 719.3 * t_sec).sin();
                    let f_fol = 2197.4 + 6600.0 * prog;
                    let l0 = phi_b;
                    let l1 = l0 + f_lead / FS_256X;
                    let dp = f_fol / FS_256X;
                    let y = if l1.floor() != l0.floor() {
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
                    let (f_hz, sym, _) = mod_freq_hz_at_time(5, t_sec, dur);
                    let p0 = phi_a;
                    phi_a += f_hz / FS_256X;
                    let w = |x: f64| {
                        let f = x - x.floor();
                        if f < sym { -1.0 + 2.0 * f / sym } else { 1.0 - 2.0 * (f - sym) / (1.0 - sym) }
                    };
                    let y = box_mean(&|x| antideriv::tri(x, sym), &w, p0, phi_a);
                    phi_a = phi_a.rem_euclid(1.0);
                    y
                }
                6 => {
                    let (f_hz, duty, pam) = mod_freq_hz_at_time(6, t_sec, dur);
                    let p0 = phi_a;
                    phi_a += f_hz / FS_256X;
                    let w = |x: f64| if x - x.floor() < duty { 2.0 * (1.0 - duty) } else { -2.0 * duty };
                    let y = box_mean(&|x| antideriv::pulse(x, duty), &w, p0, phi_a);
                    phi_a = phi_a.rem_euclid(1.0);
                    y * pam
                }
                7 => {
                    let (f_hz, drive, bias) = mod_freq_hz_at_time(7, t_sec, dur);
                    phi_a = (phi_a + f_hz / FS_256X).rem_euclid(1.0);
                    buchla259_fold_scalar(drive * (TAU * phi_a).sin() + bias)
                }
                8 => {
                    let p0 = phi_a;
                    phi_a += STATIC_SAW_HZ / FS_256X;
                    let y = saw_mean(p0, phi_a);
                    phi_a = phi_a.rem_euclid(1.0);
                    y
                }
                9 => {
                    phi_a = (phi_a + STATIC_SAW_HZ / FS_256X).rem_euclid(1.0);
                    (TAU * phi_a).sin()
                }
                _ => 0.0,
            };

            hist[wr] = sample_256;
            wr = (wr + 1) & (ring_len - 1);
        }

        // Decimate 256x -> 1x via 8191-tap symmetric FIR dot product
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
fn ref_fir_gain(fir: &[f64], nfft: usize) -> Vec<f64> {
    let c = (fir.len() - 1) / 2;
    let k_max = (BAND_HZ.1 * nfft as f64 / FS_BASE) as usize + 2;
    let mut g = vec![1.0; nfft / 2];
    for (k, gk) in g.iter_mut().enumerate().take(k_max) {
        let w = TAU * (k as f64 * FS_BASE / nfft as f64) / FS_256X;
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
fn compare(a: &[f64], b: &[f64], ref_gain: &[f64], nfft: usize, exact_gain: bool) -> Comparison {
    let n = a.len().min(b.len());
    // Smooth (raised-cosine) tapers at both ends: a hard start/stop, shifted by a fractional
    // delay and then band-limited, rings far into the signal and caps the measurable SNR
    // near 80 dB. The measurement windows below lie where both tapers are exactly 1.
    const TAPER: usize = 6000;
    let spec = |x: &[f64]| {
        let mut re = vec![0.0; nfft];
        let mut im = vec![0.0; nfft];
        for i in 0..n {
            let e = i.min(n - 1 - i);
            let w = if e >= TAPER { 1.0 } else { 0.5 - 0.5 * (std::f64::consts::PI * e as f64 / TAPER as f64).cos() };
            re[i] = x[i] * w;
        }
        fft(&mut re, &mut im, false);
        (re, im)
    };
    let (ar, ai) = spec(a);
    let (br, bi) = spec(b);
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
    let tau = 0.5 * (lo + hi);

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

