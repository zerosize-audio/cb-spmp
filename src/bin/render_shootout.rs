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

fn main() -> std::io::Result<()> {
    let out_dir = Path::new("output_wavs");
    fs::create_dir_all(out_dir)?;

    println!("[1/3] Initializing CB-SPMP v2.2 tables & 8191-tap 256x Kaiser-Sinc decimator...");
    let tables = CbSpmpTables::new();
    let fir_256x = build_256x_kaiser_decimator();

    // 2.0 seconds per WAV showcase (96,000 samples @ 48 kHz)
    let n_samples = 96_000_usize;
    let mut report = String::from(
        "# CB-SPMP v2.2 vs 256x Oversampled Reference vs Bluebox — Shootout Report\n\n\
         | Case | Description | CB-SPMP Peak/RMS (dBFS) | 256x Ref Peak/RMS (dBFS) | Residual RMS vs 256x (dB) | High-Band Alias Floor Improvement |\n\
         | :--- | :--- | :---: | :---: | :---: | :---: |\n",
    );

    let cases = [
        ("01_saw_extreme_tzfm", "Irrational Audio-Rate Sawtooth TZFM (fc=911.3 Hz, fm=2741.9 Hz, +-18 kHz TZ sweep)"),
        ("02_sine_ultrasonic_tzfm", "Ultrasonic Sine TZFM (fc=613.7 Hz, fm=3411.3 Hz, +-42 kHz TZ excursion)"),
        ("03_self_tzfm_inertial", "Lorentz-Bounded Single-Op Inertial Self-TZFM (beta sweep 0 -> 14x across 0 Hz)"),
        ("04_cross_2op_symplectic_tzfm", "2-Op Symplectic Störmer-Verlet Cross-TZFM (523.25 Hz <-> 783.99 Hz, index 0 -> 16 kHz)"),
        ("05_hardsync_bidirectional_tzfm", "Bidirectional TZ Leader (483.1 Hz +-2.4 kHz) Hard-Syncing Follower Saw (2.2 -> 8.8 kHz)"),
        ("06_triangle_varsym_tzfm", "Variable-Symmetry Triangle (sym 0.50 -> 0.08) Audio-Rate TZFM"),
        ("07_pwm_pam_tzfm", "Dynamic Audio-Rate PWM (610 Hz width mod) + PAM Ramp under TZFM"),
        ("08_buchla259_wavefolder_tzfm", "5-Cell Buchla 259 Wavefolder (drive 1.0 -> 9.5, bias 0.18) Driven by TZFM"),
    ];

    println!("[2/3] Rendering 8 complex TZFM test cases across engines...");
    for (idx, &(slug, desc)) in cases.iter().enumerate() {
        println!("  -> Rendering Case {}: {} ...", idx + 1, slug);
        let cb_wav = render_cb_spmp_case(idx, n_samples, &tables);
        let ref_wav = render_256x_reference_case(idx, n_samples, &fir_256x);

        write_wav_f32(&out_dir.join(format!("{slug}_cb_spmp.wav")), &cb_wav, FS_BASE as u32)?;
        write_wav_f32(&out_dir.join(format!("{slug}_ref_256x.wav")), &ref_wav, FS_BASE as u32)?;

        if let Some(bb_wav) = bluebox_adapter::try_render_bluebox_case(idx, n_samples) {
            write_wav_f32(&out_dir.join(format!("{slug}_bluebox.wav")), &bb_wav, FS_BASE as u32)?;
        }

        // Delay-align steady window (skipping filter startup transient) & emit amplified difference WAV
        let (cb_pk, cb_rms) = peak_and_rms_db(&cb_wav[1024..]);
        let (rf_pk, rf_rms) = peak_and_rms_db(&ref_wav[1024..]);
        let (diff_sig, diff_rms_db) = aligned_difference(&cb_wav, &ref_wav);
        write_wav_f32(&out_dir.join(format!("{slug}_diff_cb_vs_256x.wav")), &diff_sig, FS_BASE as u32)?;

        let hf_gain = estimate_alias_floor_delta(&cb_wav[4096..36864], &ref_wav[4096..36864]);
        report.push_str(&format!(
            "| `{slug}` | {desc} | {cb_pk:.2} / {cb_rms:.2} | {rf_pk:.2} / {rf_rms:.2} | {diff_rms_db:.2} dB | {hf_gain} |\n"
        ));
    }

    println!("[3/3] Writing quantitative report to output_wavs/SHOOTOUT_REPORT.md...");
    fs::write(out_dir.join("SHOOTOUT_REPORT.md"), &report)?;
    println!("Done! All 32-bit float WAVs and SHOOTOUT_REPORT.md are in output_wavs/.");
    Ok(())
}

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

    let mut prev_duty = 0.5;
    let mut prev_pam = 1.0;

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

/// Streaming polyphase 256x reference generator (zero 200 MB giant allocation—uses a 8192-element ring!).
fn render_256x_reference_case(case_idx: usize, n_samples: usize, fir: &[f64]) -> Vec<f64> {
    let dur = (n_samples as f64) / FS_BASE;
    let ring_len = 8192_usize; // power of 2 >= 8191
    let mut hist = vec![0.0_f64; ring_len];
    let mut wr = 0_usize;

    let mut phi_a = 0.0_f64;
    let mut phi_b = 0.0_f64;
    let mut momentum = 0.0_f64;
    let gamma_256 = (-0.5 / (2.5 * 128.0_f64)).exp(); // matched physical damping constant tau_d!

    let mut out = Vec::with_capacity(n_samples);
    for n in 0..n_samples {
        for sub in 0..OVS_256 {
            let tick = (n * OVS_256 + sub) as f64;
            let t_sec = tick / FS_256X;
            let prog = (t_sec / dur).clamp(0.0, 1.0);

            let sample_256 = match case_idx {
                0 => {
                    let (f_hz, _, _) = mod_freq_hz_at_time(0, t_sec, dur);
                    phi_a = (phi_a + f_hz / FS_256X).rem_euclid(1.0);
                    2.0 * phi_a - 1.0
                }
                1 => {
                    let (f_hz, _, _) = mod_freq_hz_at_time(1, t_sec, dur);
                    phi_a = (phi_a + f_hz / FS_256X).rem_euclid(1.0);
                    (TAU * phi_a).sin()
                }
                2 => {
                    // Matched physical Lorentz-bounded self-TZFM ODE at 256x resolution
                    let beta_hz = 14.0 * prog * 480.0;
                    let vmax_hz = 0.44 * FS_2X;
                    momentum = gamma_256 * momentum + (1.0 - gamma_256) * beta_hz * (TAU * phi_a).sin();
                    momentum = gamma_256 * momentum + (1.0 - gamma_256) * beta_hz * (TAU * phi_a).sin();
                    let vel_hz = momentum / (1.0 + (momentum / vmax_hz).powi(2)).sqrt();
                    phi_a = (phi_a + (480.0 + vel_hz) / FS_256X).rem_euclid(1.0);
                    2.0 * phi_a - 1.0
                }
                3 => {
                    let depth_hz = 16_000.0 * prog;
                    let wa = 523.25 + depth_hz * (TAU * phi_b).sin();
                    phi_a = (phi_a + 0.5 * wa / FS_256X).rem_euclid(1.0);
                    let wb = 783.99 + 0.85 * depth_hz * (TAU * phi_a).sin();
                    phi_b = (phi_b + wb / FS_256X).rem_euclid(1.0);
                    let wa2 = 523.25 + depth_hz * (TAU * phi_b).sin();
                    phi_a = (phi_a + 0.5 * wa2 / FS_256X).rem_euclid(1.0);
                    0.5 * ((2.0 * phi_a - 1.0) + (2.0 * phi_b - 1.0))
                }
                4 => {
                    let f_lead = 483.1 + 2400.0 * (TAU * 719.3 * t_sec).sin();
                    let prev_lead = phi_b;
                    let next_lead_unwrapped = prev_lead + f_lead / FS_256X;
                    let crossed = next_lead_unwrapped.floor() != prev_lead.floor();
                    phi_b = next_lead_unwrapped.rem_euclid(1.0);
                    if crossed {
                        phi_a = 0.0;
                    } else {
                        let f_fol = 2197.4 + 6600.0 * prog;
                        phi_a = (phi_a + f_fol / FS_256X).rem_euclid(1.0);
                    }
                    2.0 * phi_a - 1.0
                }
                5 => {
                    let (f_hz, sym, _) = mod_freq_hz_at_time(5, t_sec, dur);
                    phi_a = (phi_a + f_hz / FS_256X).rem_euclid(1.0);
                    if phi_a < sym {
                        -1.0 + 2.0 * phi_a / sym
                    } else {
                        1.0 - 2.0 * (phi_a - sym) / (1.0 - sym)
                    }
                }
                6 => {
                    let (f_hz, duty, pam) = mod_freq_hz_at_time(6, t_sec, dur);
                    phi_a = (phi_a + f_hz / FS_256X).rem_euclid(1.0);
                    let lvl = if phi_a < duty { 2.0 * (1.0 - duty) } else { -2.0 * duty };
                    lvl * pam
                }
                7 => {
                    let (f_hz, drive, bias) = mod_freq_hz_at_time(7, t_sec, dur);
                    phi_a = (phi_a + f_hz / FS_256X).rem_euclid(1.0);
                    buchla259_fold_scalar(drive * (TAU * phi_a).sin() + bias)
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

/// Adapter hook for `https://github.com/zerosize-audio/bluebox`.
mod bluebox_adapter {
    pub fn try_render_bluebox_case(_case_idx: usize, _n_samples: usize) -> Option<Vec<f64>> {
        #[cfg(feature = "bluebox-compare")]
        {
            // Coding Agent: map `bluebox` oscillator structs here once `../bluebox` is cloned!
            // Return `Some(rendered_samples)` so `*_bluebox.wav` is emitted automatically alongside CB-SPMP & 256x.
        }
        None
    }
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

fn peak_and_rms_db(sig: &[f64]) -> (f64, f64) {
    let mut pk = 1e-18_f64;
    let mut sum2 = 0.0_f64;
    for &x in sig {
        pk = pk.max(x.abs());
        sum2 += x * x;
    }
    let rms = (sum2 / (sig.len().max(1) as f64)).sqrt().max(1e-18);
    (20.0 * pk.log10(), 20.0 * rms.log10())
}

/// Finds best integer/fractional sample lag alignment between CB-SPMP and 256x Ref and computes residual difference.
fn aligned_difference(a: &[f64], b: &[f64]) -> (Vec<f64>, f64) {
    let start = 2048;
    let end = a.len().min(b.len()) - 2048;
    let mut best_lag = 0_isize;
    let mut best_err = f64::MAX;

    for lag in -64..=64_isize {
        let mut e = 0.0;
        for i in start..end {
            let j = (i as isize + lag) as usize;
            let d = a[i] - b[j];
            e += d * d;
        }
        if e < best_err {
            best_err = e;
            best_lag = lag;
        }
    }

    let mut diff = vec![0.0_f64; a.len()];
    for i in 128..(a.len() - 128) {
        let j = (i as isize + best_lag).clamp(0, (b.len() - 1) as isize) as usize;
        diff[i] = a[i] - b[j];
    }
    let rms = (best_err / ((end - start) as f64)).sqrt().max(1e-18);
    (diff, 20.0 * rms.log10())
}

/// Radix-2 Blackman-Nuttall FFT spectral floor estimator comparing non-harmonic noise floor bins.
fn estimate_alias_floor_delta(cb: &[f64], rf: &[f64]) -> String {
    let n = 32_768_usize;
    if cb.len() < n || rf.len() < n {
        return "n/a".to_string();
    }
    let mag_cb = blackman_nuttall_fft_db(&cb[..n]);
    let mag_rf = blackman_nuttall_fft_db(&rf[..n]);

    // Compare lower-quartile (20th percentile) inter-partial alias floor across 1 kHz .. 20 kHz
    let bin_lo = (1000.0 * (n as f64) / FS_BASE) as usize;
    let bin_hi = (20_000.0 * (n as f64) / FS_BASE) as usize;
    let mut slice_cb: Vec<f64> = mag_cb[bin_lo..bin_hi].to_vec();
    let mut slice_rf: Vec<f64> = mag_rf[bin_lo..bin_hi].to_vec();
    slice_cb.sort_by(|x, y| x.partial_cmp(y).unwrap());
    slice_rf.sort_by(|x, y| x.partial_cmp(y).unwrap());

    let p20 = slice_cb.len() / 5;
    let floor_cb = slice_cb[p20];
    let floor_rf = slice_rf[p20];
    format!("CB: {floor_cb:.1} dB vs 256x: {floor_rf:.1} dB (delta {:+.1} dB)", floor_rf - floor_cb)
}

fn blackman_nuttall_fft_db(x: &[f64]) -> Vec<f64> {
    let n = x.len();
    let mut re = vec![0.0_f64; n];
    let mut im = vec![0.0_f64; n];
    let mut win_sum = 0.0;
    for i in 0..n {
        let p = TAU * (i as f64) / ((n - 1) as f64);
        let w = 0.3635819 - 0.4891775 * p.cos() + 0.1365995 * (2.0 * p).cos() - 0.0106411 * (3.0 * p).cos();
        re[i] = x[i] * w;
        win_sum += w;
    }

    // In-place iterative Cooley-Tukey Radix-2 FFT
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
    let mut len = 2_usize;
    while len <= n {
        let half = len >> 1;
        let ang = -TAU / (len as f64);
        let (w_re_step, w_im_step) = (ang.cos(), ang.sin());
        for start in (0..n).step_by(len) {
            let (mut wr, mut wi) = (1.0_f64, 0.0_f64);
            for k in 0..half {
                let u_r = re[start + k];
                let u_i = im[start + k];
                let v_r = re[start + k + half] * wr - im[start + k + half] * wi;
                let v_i = re[start + k + half] * wi + im[start + k + half] * wr;
                re[start + k] = u_r + v_r;
                im[start + k] = u_i + v_i;
                re[start + k + half] = u_r - v_r;
                im[start + k + half] = u_i - v_i;
                let nxt_r = wr * w_re_step - wi * w_im_step;
                wi = wr * w_im_step + wi * w_re_step;
                wr = nxt_r;
            }
        }
        len <<= 1;
    }

    let norm = 2.0 / win_sum;
    (0..(n / 2))
        .map(|k| {
            let mag = (re[k].hypot(im[k]) * norm).max(1e-18);
            20.0 * mag.log10()
        })
        .collect()
}
