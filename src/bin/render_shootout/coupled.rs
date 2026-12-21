//! Coupled-mode thru-zero voice: two saw oscillators that exchange energy like the two
//! levels of a driven two-mode system, rendered by CB-SPMP v3 and by the popular methods,
//! all scored against a 4096x reference (`COUPLED=1`).
//!
//! The voice is the linear two-mode system `z' = 2πi·H(t)·z` with
//!
//! ```text
//! H = [ f0 + Δ/2 − iγ      κ        ]
//!     [      κ        f0 − Δ/2 + iγ ]
//! ```
//!
//! (Hz). Writing `z_j = c_j·e^{2πiφ_j}` with the bare phases `φ_j' = f0 ± Δ/2` (thru-zero
//! when `f0 ± Δ/2` changes sign), the amplitudes `c_j` vary slowly. Each mode sounds as a saw
//! on its **full** phase `Φ_j = φ_j + arg(c_j)/2π` (which carries the frequency shifts the
//! coupling causes: the avoided crossing, the split `f0 ± κ` of the coupled modes), weighted
//! by its share of the energy: `y = Σ_j |c_j|²/(|c_1|² + |c_2|²) · saw(Φ_j)`.
//!
//! Two performance controls come out of the dynamics:
//!
//! * **sweep speed (Landau–Zener):** when the detuning `Δ` crosses zero, the energy stays in
//!   its mode with probability `exp(−4π²κ²/|dΔ/dt|)`: a slow sweep follows the avoided
//!   crossing (the heard pitch turns back), a fast one jumps it (the pitch sweeps through);
//! * **loop direction (exceptional point):** with gain/loss `γ`, the eigenfrequencies merge
//!   at `Δ = 0, γ = κ`; driving `(Δ, γ)` round a loop that encloses that point ends, whatever
//!   the state it started from, in the coupled mode at `f0 − κ` (anticlockwise in the
//!   `(Δ, γ)` plane) or `f0 + κ` (clockwise).
//!
//! The amplitude ODE in the frame of the bare phases (`θ = 2π(φ_2 − φ_1)`):
//! `c_1' = 2πiκ e^{iθ} c_2 + 2πγ c_1`, `c_2' = 2πiκ e^{−iθ} c_1 − 2πγ c_2`.

use super::*;

pub struct Scene {
    pub slug: &'static str,
    pub desc: &'static str,
}

pub const SCENES: [Scene; 5] = [
    Scene { slug: "c1_lz_sweep_speed", desc: "Two coupled saws at 330 Hz (pitches 330 +- 300 Hz), coupling 25 Hz; the detuning crosses zero at a rate rising 0.75 -> 40 sweeps/s: the pitch turns back at the avoided crossing (slow), then sweeps through it (fast)" },
    Scene { slug: "c2_lz_sweep_tzfm", desc: "c1 plus deep TZFM of the common pitch (287.3 Hz modulator, deviation 0 -> 2.4 kHz)" },
    Scene { slug: "c3_ep_loop_ccw", desc: "Two coupled saws at 220 Hz (pitches 220 +- 150 Hz), coupling 60 Hz; (detuning, gain/loss 0 -> 120 Hz) driven anticlockwise round the exceptional point, 2 loops/s: each loop ends in the coupled mode at f0 - 60 Hz" },
    Scene { slug: "c4_ep_loop_cw", desc: "c3 driven clockwise: the same path ends each loop in the coupled mode at f0 + 60 Hz" },
    Scene { slug: "c5_ep_loop_cw_tzfm", desc: "c4 plus deep TZFM of the common pitch (173.9 Hz modulator, deviation 0 -> 2 kHz)" },
];

/// `(f0, Δ, γ, κ)` in Hz at time `t` s of a `dur` s scene.
pub fn controls(scene: usize, t: f64, dur: f64) -> (f64, f64, f64, f64) {
    let prog = (t / dur).clamp(0.0, 1.0);
    let s = |x: f64| (TAU * x).sin();
    match scene {
        0 | 1 => {
            // sweep phase ψ with rate r(t) = 0.75·(40/0.75)^(t/dur): ψ = ∫r; Δ starts at its
            // maximum, far from the crossing
            let (r0, r1) = (0.75_f64, 40.0_f64);
            let k = (r1 / r0).ln() / dur;
            let psi = r0 * ((k * t).exp() - 1.0) / k;
            let dev = if scene == 1 { depth() * 2400.0 * prog } else { 0.0 };
            (330.0 + dev * s(287.3 * t), 600.0 * (TAU * psi).cos(), 0.0, 25.0)
        }
        _ => {
            // the loop Δ = D sin θ, γ = κ(1 − cos θ) encloses the exceptional point (0, κ)
            // and starts and ends each turn at the passive point (0, 0)
            let dir = if scene == 2 { 1.0 } else { -1.0 };
            let th = dir * 2.0 * t;
            let dev = if scene == 4 { depth() * 2000.0 * prog } else { 0.0 };
            let kappa = 60.0;
            (220.0 + dev * s(173.9 * t), 300.0 * s(th), kappa * (1.0 - (TAU * th).cos()), kappa)
        }
    }
}

/// `dy/dt` (per second) of the state `[φ1, φ2, Re c1, Im c1, Re c2, Im c2]`.
pub fn rhs(scene: usize, t: f64, dur: f64, y: &[f64; 6]) -> [f64; 6] {
    let (f0, d, g, k) = controls(scene, t, dur);
    let (sn, cs) = (TAU * (y[1] - y[0])).sin_cos();
    // e^{iθ} c2 and e^{−iθ} c1
    let (p, q) = (cs * y[4] - sn * y[5], sn * y[4] + cs * y[5]);
    let (r, s) = (cs * y[2] + sn * y[3], -sn * y[2] + cs * y[3]);
    [
        f0 + 0.5 * d,
        f0 - 0.5 * d,
        TAU * (-k * q + g * y[2]),
        TAU * (k * p + g * y[3]),
        TAU * (-k * s - g * y[4]),
        TAU * (k * r - g * y[5]),
    ]
}

/// Mode weights `|c_j|²/Σ|c|²`.
fn weights(x1: f64, y1: f64, x2: f64, y2: f64) -> (f64, f64) {
    let (p1, p2) = (x1 * x1 + y1 * y1, x2 * x2 + y2 * y2);
    let n = p1 + p2;
    (p1 / n, p2 / n)
}

/// `x` shifted by the integer that brings it nearest `prev` (cycles).
fn unwrap_to(prev: f64, x: f64) -> f64 {
    x + (prev - x).round()
}

/// Full phases `Φ_j = φ_j + arg(c_j)/2π` of a state, unwrapped against `prev`.
fn full_phases(y: &[f64; 6], prev: [f64; 2]) -> [f64; 2] {
    [
        unwrap_to(prev[0], y[0] + y[3].atan2(y[2]) / TAU),
        unwrap_to(prev[1], y[1] + y[5].atan2(y[4]) / TAU),
    ]
}

const START: [f64; 6] = [0.0, 0.0, 1.0, 0.0, 0.0, 0.0];

/// Rescales the amplitudes when gain/loss has moved their norm far from 1 (the system is
/// linear in them, and the output depends only on their ratios).
fn renorm(y: &mut [f64], comp: &mut [f64], from: usize) {
    let n = y[from..].iter().map(|v| v * v).sum::<f64>().sqrt();
    if !(1e-40..=1e40).contains(&n) {
        y[from..].iter_mut().for_each(|v| *v /= n);
        comp[from..].iter_mut().for_each(|v| *v /= n);
    }
}

/// CB-SPMP v3. The bare phases have no feedback from the amplitudes, so each is a
/// [`PhaseClock`] collocation of its frequency law; the amplitudes are the 4-component ODE
/// collocated per tick (one span, defect-controlled) with `θ` read off the two clocks'
/// polynomials. On each piece the full phase is the bare phase's polynomial plus the
/// degree-6 Gauss interpolant of `arg(c_j)/2π`, and each mode's saw is projected exactly
/// with its energy weight.
pub fn render_v3(scene: usize, n_samples: usize, filt: &V3Filter) -> Vec<f64> {
    let dur = n_samples as f64 / FS_BASE;
    let mut st = V3Stream::default();
    let mut out = Vec::with_capacity(n_samples);
    let mut osc = OdeOsc::<4>::new([1.0, 0.0, 0.0, 0.0], [false; 4]);
    let (mut clk1, mut clk2) = (PhaseClock::default(), PhaseClock::default());
    let sp = [(0.0, 1.0)];
    let (mut g1, mut g2): (Vec<PhasePoly>, Vec<PhasePoly>) = (Vec::with_capacity(4), Vec::with_capacity(4));
    let mut pieces: Vec<[PhasePoly; 4]> = Vec::with_capacity(16);
    let law = |sign: f64| move |t: f64| {
        let (f0, d, _, _) = controls(scene, t / FS_2X, dur);
        (f0 + sign * 0.5 * d) / FS_2X
    };
    let (law1, law2) = (law(1.0), law(-1.0));
    let span_of = |u: f64| sp.iter().position(|&(_, b)| u < b).unwrap_or(sp.len() - 1);
    for j in 0..2 * n_samples {
        let t0 = j as f64 - 1.0;
        let mut mu = [0.0; MOMENTS];
        if t0 >= 0.0 {
            clk1.pieces_into(t0, &sp, &law1, &mut g1);
            clk2.pieces_into(t0, &sp, &law2, &mut g2);
            let f = |t: f64, c: &[f64; 4]| {
                let u = t - t0;
                let i = span_of(u);
                let y = rhs(scene, t / FS_2X, dur, &[g1[i].eval(u), g2[i].eval(u), c[0], c[1], c[2], c[3]]);
                [y[2], y[3], y[4], y[5]].map(|v| v / FS_2X)
            };
            osc.tick_into(t0, &sp, &f, &mut pieces);
            for p in &pieces {
                let (a, b) = p[0].domain();
                let i = span_of(0.5 * (a + b));
                let w = |u: f64| weights(p[0].eval(u), p[1].eval(u), p[2].eval(u), p[3].eval(u));
                for (m, bare) in [&g1[i], &g2[i]].into_iter().enumerate() {
                    let (re, im) = (p[2 * m], p[2 * m + 1]);
                    let last = std::cell::Cell::new(f64::NAN);
                    let arg = PhasePoly::interp(
                        &|u: f64| {
                            let x = im.eval(u).atan2(re.eval(u)) / TAU;
                            let x = if last.get().is_nan() { x } else { unwrap_to(last.get(), x) };
                            last.set(x);
                            x
                        },
                        a,
                        b,
                    );
                    let mut full = bare.on_domain(a, 1.0 / (b - a));
                    for k in 0..8 {
                        full.c[k] += arg.c[k];
                    }
                    // the weight moves at the Rabi rate, a few thousandths of a cycle per tick:
                    // its degree-6 interpolant is exact to rounding, and the weighted saw is then
                    // a polynomial integrated in closed form
                    let wp = PhasePoly::interp(&|u: f64| if m == 0 { w(u).0 } else { w(u).1 }, a, b);
                    exact::project_saw_weighted_poly(&full, a, b, &wp, &mut mu);
                }
            }
            renorm(&mut osc.y, &mut osc.comp, 0);
        }
        if let Some(v) = st.push(filt, &mu) {
            out.push(0.85 * v);
        }
    }
    if osc.recoveries > 0 {
        eprintln!("  {}: {} ODE recoveries", SCENES[scene].slug, osc.recoveries);
    }
    out
}

/// One RK4 step of `h` s from `t`.
fn rk4(scene: usize, t: f64, h: f64, dur: f64, y: &mut [f64; 6], yc: &mut [f64; 6]) {
    let f = |t: f64, z: &[f64; 6]| rhs(scene, t, dur, z);
    let k1 = f(t, y);
    let k2 = f(t + 0.5 * h, &std::array::from_fn(|i| y[i] + 0.5 * h * k1[i]));
    let k3 = f(t + 0.5 * h, &std::array::from_fn(|i| y[i] + 0.5 * h * k2[i]));
    let k4 = f(t + h, &std::array::from_fn(|i| y[i] + h * k3[i]));
    for i in 0..6 {
        kahan_add(&mut y[i], &mut yc[i], h / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]));
    }
}

/// Wraps the bare phases and the full phases by the same integers (keeps them small).
fn wrap(y: &mut [f64; 6], full: &mut [f64; 2]) {
    for i in 0..2 {
        let k = y[i].floor();
        y[i] -= k;
        full[i] -= k;
        let kf = full[i].floor();
        full[i] -= kf;
    }
}

/// The scene at `r.os`x: RK4 per sub-tick, every sub-tick holding each mode's saw's exact
/// mean over the sub-tick (full phase linear across it) times the mode's mean energy weight
/// (trapezoid), decimated by the reference's Kaiser FIR. At `os = 2` this is first-order ADAA.
pub fn render_reference(scene: usize, n_samples: usize, r: &Reference) -> Vec<f64> {
    let (os, fir) = (r.os, &r.fir);
    let fs_os = FS_BASE * os as f64;
    let h = 1.0 / fs_os;
    let dur = n_samples as f64 / FS_BASE;
    let ring_len = fir.len().next_power_of_two();
    let mut hist = vec![0.0_f64; ring_len];
    let mut wr = 0usize;
    let (mut y, mut yc) = (START, [0.0; 6]);
    let mut full = full_phases(&y, [0.0; 2]);
    let saw_mean = |p0: f64, p1: f64| sample(&antideriv::saw, &saw_at, p0, p1, true);
    let mut out = Vec::with_capacity(n_samples);
    for n in 0..n_samples {
        for sub in 0..os {
            let t = (n * os + sub) as f64 * h;
            let (y0, f0) = (y, full);
            rk4(scene, t, h, dur, &mut y, &mut yc);
            full = full_phases(&y, f0);
            let (a1, a2) = weights(y0[2], y0[3], y0[4], y0[5]);
            let (b1, b2) = weights(y[2], y[3], y[4], y[5]);
            let v = 0.5 * (a1 + b1) * saw_mean(f0[0], full[0]) + 0.5 * (a2 + b2) * saw_mean(f0[1], full[1]);
            wrap(&mut y, &mut full);
            renorm(&mut y, &mut yc, 2);
            hist[wr] = v;
            wr = (wr + 1) & (ring_len - 1);
        }
        let latest = (wr + ring_len - 1) & (ring_len - 1);
        let n_taps = fir.len();
        let center = (n_taps - 1) / 2;
        let mut acc = 0.0;
        for k in 0..center {
            let s1 = hist[(latest + ring_len - k) & (ring_len - 1)];
            let s2 = hist[(latest + ring_len - (n_taps - 1 - k)) & (ring_len - 1)];
            acc = fir[k].mul_add(s1 + s2, acc);
        }
        out.push(0.85 * fir[center].mul_add(hist[(latest + ring_len - center) & (ring_len - 1)], acc));
    }
    out
}

/// A BLEP method at 2x: the ODE by RK4 on 32 steps per sample (so only the anti-aliasing is
/// compared), each mode's saw corrected at its wraps on the sample's quadratic full phase,
/// the correction and the sample scaled by the mode's weight, decimated by v3's halfband.
pub fn render_blep(scene: usize, n_samples: usize, b: &blep::Blep, filt: &V3Filter) -> Vec<f64> {
    let dur = n_samples as f64 / FS_BASE;
    let m_total = 2 * n_samples;
    let hs = 1.0 / (FS_2X * 32.0);
    let mut x = vec![0.0; m_total];
    let (mut y, mut yc) = (START, [0.0; 6]);
    let mut full = full_phases(&y, [0.0; 2]);
    let saw_w = |q: f64| saw_at(q);
    let saw_dw = |_: f64| 2.0;
    let saw = blep::Wave { w: &saw_w, dw: &saw_dw, levels: &[0.0] };
    for m in 1..m_total {
        let t0 = (m - 1) as f64 / FS_2X;
        let f0 = full;
        let mut fm = full;
        let mut wm = (0.0, 0.0);
        for s in 0..32 {
            rk4(scene, t0 + s as f64 * hs, hs, dur, &mut y, &mut yc);
            full = full_phases(&y, full);
            if s == 15 {
                fm = full;
                wm = weights(y[2], y[3], y[4], y[5]);
            }
        }
        let w1 = weights(y[2], y[3], y[4], y[5]);
        for (i, (am, a1)) in [(wm.0, w1.0), (wm.1, w1.1)].into_iter().enumerate() {
            blep::correct_segment(b, &mut x, m, 0.0, 1.0, f0[i], fm[i], full[i], &saw, am);
            x[m] += a1 * saw_at(full[i]);
        }
        wrap(&mut y, &mut full);
        renorm(&mut y, &mut yc, 2);
    }
    decimate_like_v3(&x, filt, n_samples)
}

/// Energy share of mode 1 at each output sample (for the report), from RK4 at 64x.
pub fn mode1_share(scene: usize, n_samples: usize) -> Vec<f64> {
    let dur = n_samples as f64 / FS_BASE;
    let hs = 1.0 / (FS_BASE * 64.0);
    let (mut y, mut yc) = (START, [0.0; 6]);
    let mut out = Vec::with_capacity(n_samples);
    for n in 0..n_samples {
        for s in 0..64 {
            rk4(scene, n as f64 / FS_BASE + s as f64 * hs, hs, dur, &mut y, &mut yc);
        }
        renorm(&mut y, &mut yc, 2);
        out.push(weights(y[2], y[3], y[4], y[5]).0);
    }
    out
}

/// Renders every scene with every engine, scores them against the 4096x reference and
/// writes the WAVs and `docs/coupled_results.csv`.
pub fn run(filt: &V3Filter, out_dir: &Path) -> std::io::Result<()> {
    let truth = Reference::new(std::env::var("TRUTH_OS").ok().and_then(|v| v.parse().ok()).unwrap_or(4096), true);
    let adaa2 = Reference::new(2, true);
    let n_samples = 96_000usize;
    let nfft = 1 << 17;
    let g_v3: Vec<f64> = (0..nfft / 2)
        .map(|k| {
            let f = k as f64 * FS_BASE / nfft as f64;
            if f <= BAND_HZ.1 + 100.0 { filt.gain(f / FS_2X) } else { 1.0 }
        })
        .collect();
    let g_hb: Vec<f64> = (0..nfft / 2)
        .map(|k| {
            let f = k as f64 * FS_BASE / nfft as f64;
            let (re, im) = filt.hb_response(f / FS_2X);
            if f <= BAND_HZ.1 + 100.0 { (re * re + im * im).sqrt() } else { 1.0 }
        })
        .collect();
    let (poly, sincb) = (blep::Blep::poly(), blep::Blep::sinc());
    let g_truth = truth.gain(nfft);
    let g_adaa = adaa2.gain(nfft);
    let only: Option<Vec<usize>> = std::env::var("COUPLED_SCENES").ok().map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect());
    let selected: Vec<usize> = (0..SCENES.len()).filter(|i| only.as_ref().is_none_or(|o| o.contains(&(i + 1)))).collect();
    println!("Coupled-mode voice: {} scenes against a {}x reference...", selected.len(), truth.os);
    let results = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|sc| {
        for &s in &selected {
            let (truth, adaa2, poly, sincb, results) = (&truth, &adaa2, &poly, &sincb, &results);
            sc.spawn(move || {
                let t = Instant::now();
                let v3 = render_v3(s, n_samples, filt);
                let cpu = t.elapsed().as_secs_f64();
                let r = (
                    s,
                    v3,
                    cpu,
                    render_reference(s, n_samples, truth),
                    render_reference(s, n_samples, adaa2),
                    render_blep(s, n_samples, poly, filt),
                    render_blep(s, n_samples, sincb, filt),
                );
                println!("  -> rendered {}", SCENES[s].slug);
                results.lock().unwrap().push(r);
            });
        }
    });
    let mut results = results.into_inner().unwrap();
    results.sort_by_key(|r| r.0);
    let mut csv = String::from("scene,slug,v3,adaa2,polyblep2,sincblep2,cpu_v3,mode1_share_min,mode1_share_max\n");
    for (s, v3, cpu, tr, ad, pb, sb) in &results {
        let slug = SCENES[*s].slug;
        let ex = compare(v3, &g_v3, tr, &g_truth.1, nfft, true);
        let sa = compare(ad, &g_adaa.1, tr, &g_truth.1, nfft, true).snr_full_db;
        let sp = compare(pb, &g_hb, tr, &g_truth.1, nfft, true).snr_full_db;
        let ss = compare(sb, &g_hb, tr, &g_truth.1, nfft, true).snr_full_db;
        let share = mode1_share(*s, n_samples);
        fs::write(out_dir.join(format!("{slug}_mode1_share.txt")), share.iter().map(|v| format!("{v:.6}\n")).collect::<String>())?;
        let (lo, hi) = share.iter().fold((1.0_f64, 0.0_f64), |(a, b), &v| (a.min(v), b.max(v)));
        println!("  {slug}: {}", SCENES[*s].desc);
        println!(
            "  {slug}: v3 {:.1} dB | ADAA 2x {sa:.1} | polyBLEP 2x {sp:.1} | sinc-BLEP 2x {ss:.1} | v3 CPU {cpu:.2} s | mode-1 share {lo:.3}..{hi:.3}",
            ex.snr_full_db
        );
        csv.push_str(&format!("{},{slug},{:.1},{sa:.1},{sp:.1},{ss:.1},{cpu:.2},{lo:.4},{hi:.4}\n", s + 1, ex.snr_full_db));
        let peak_all = peak(tr).max(1e-9);
        let norm = |x: &[f64]| x.iter().map(|v| v / peak_all * 0.9).collect::<Vec<f64>>();
        write_wav_f32(&out_dir.join(format!("{slug}_reference_4096x.wav")), &norm(tr), 48_000)?;
        write_wav_f32(&out_dir.join(format!("{slug}_cb_spmp_v3.wav")), &norm(v3), 48_000)?;
        write_wav_f32(&out_dir.join(format!("{slug}_adaa_2x.wav")), &norm(ad), 48_000)?;
        write_wav_f32(&out_dir.join(format!("{slug}_polyblep_2x.wav")), &norm(pb), 48_000)?;
        write_wav_f32(&out_dir.join(format!("{slug}_sincblep_2x.wav")), &norm(sb), 48_000)?;
    }
    fs::create_dir_all("docs")?;
    if only.is_none() {
        fs::write("docs/coupled_results.csv", csv)?;
    }
    Ok(())
}
