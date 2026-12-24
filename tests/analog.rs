//! The analog-core layer, the sampled input, the short output chains and the control laws.

use cb_spmp_handover::analog::{AnalogCore, CoreParams, CoreWave, Drift};
use cb_spmp_handover::control;
use cb_spmp_handover::exact::{self, PhaseClock, PhasePoly, Shape, MOMENTS};
use cb_spmp_handover::input::SampledInput;
use cb_spmp_handover::lowlat::{OutFilter, OutStream};
use cb_spmp_handover::TzSyncMode;
use std::f64::consts::TAU;

const FS2: f64 = 96_000.0;

fn tzfm(t: f64) -> f64 {
    (911.3 + 9000.0 * (TAU * 2741.9 * t / FS2).sin()) / FS2
}

fn max_diff(a: &[f64; MOMENTS], b: &[f64; MOMENTS]) -> f64 {
    a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max)
}

/// With every imperfection off, the core's saw, triangle, pulse and sine are the ideal
/// waveforms' moments, through thru-zero FM.
#[test]
fn ideal_core_matches_exact_projection() {
    let mut clock = PhaseClock::default();
    let mut core = AnalogCore::new(CoreParams::IDEAL, 1);
    let half = PhasePoly::unit([0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    let one = PhasePoly::unit([1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    let mut worst = [0.0_f64; 4];
    // the pulse's second edge has its own slow crossings: compare it on a law that keeps
    // running forward (the last 20 000 ticks)
    let fwd = |t: f64| (911.3 + 700.0 * (TAU * 2741.9 * t / FS2).sin()) / FS2;
    for j in 0..40_000 {
        let law: &dyn Fn(f64) -> f64 = if j < 20_000 { &tzfm } else { &fwd };
        let g = clock.pieces(j as f64, &[(0.0, 1.0)], law);
        core.tick(&g, &[]);
        let cases: [(CoreWave, Shape); 4] = [
            (CoreWave::Saw, Shape::Saw),
            (CoreWave::Triangle, Shape::Triangle { sym: half }),
            (CoreWave::Pulse { duty: half }, Shape::Pulse { duty: half, pam: one, dc_balanced: false }),
            (CoreWave::Sine, Shape::Sine),
        ];
        for (i, (wave, shape)) in cases.iter().enumerate() {
            if i == 2 && j < 20_000 {
                continue;
            }
            let mut mu = [0.0; MOMENTS];
            core.project(wave, &mut mu);
            let (want, _) = exact::project_tick(&g, shape, &[]);
            // a wrap is a root of the phase: where the phase turns round next to an integer
            // (thru-zero), a rounding of the phase moves the root by rounding/rate, and the
            // two engines carry the phase with different roundings. Scale the step
            // waveforms' difference by the slowest wrap's rate.
            let slow = core.wraps.iter().map(|w| g[0].rate(w.0).abs()).fold(1.0_f64, f64::min);
            let d = max_diff(&mu, &want) * if i == 0 { slow } else { 1.0 };
            worst[i] = worst[i].max(d);
        }
    }
    println!("ideal core vs project_tick, worst moment difference: saw {:.2e}, triangle {:.2e}, pulse {:.2e}, sine {:.2e}", worst[0], worst[1], worst[2], worst[3]);
    // the pulse's edges move by (phase rounding)/rate, with rates down to 0.002 cycles per tick
    assert!(worst[0] < 2e-12 && worst[1] < 2e-12 && worst[2] < 2e-10 && worst[3] < 2e-12, "{worst:?}");
}

/// Ideal hard sync through the core equals `project_tick` with sync events.
#[test]
fn ideal_core_hard_sync_matches() {
    let lead_law = |t: f64| (483.1 + 2400.0 * (TAU * 719.3 * t / FS2).sin()) / FS2;
    let law = |t: f64| (2197.4 + 0.03 * t) / FS2;
    let (mut c1, mut c2, mut lead) = (PhaseClock::default(), PhaseClock::default(), PhaseClock::default());
    let mut core = AnalogCore::new(CoreParams::IDEAL, 1);
    let mut worst = 0.0_f64;
    for j in 0..20_000 {
        let t0 = j as f64;
        let gl = lead.pieces(t0, &[(0.0, 1.0)], &lead_law);
        let mut ev = Vec::new();
        exact::sync_events(&gl, 0.0, TzSyncMode::Bidirectional, &mut ev);
        let g = c1.pieces(t0, &[(0.0, 1.0)], &law);
        let (want, end) = exact::project_tick(&g, &Shape::Saw, &ev);
        c1.phi = end.rem_euclid(1.0);
        let g2 = c2.pieces(t0, &[(0.0, 1.0)], &law);
        let times: Vec<f64> = ev.iter().map(|e| e.0).collect();
        core.tick(&g2, &times);
        let mut mu = [0.0; MOMENTS];
        core.project(&CoreWave::Saw, &mut mu);
        worst = worst.max(max_diff(&mu, &want));
    }
    println!("ideal core hard sync vs project_tick: {worst:.2e}");
    assert!(worst < 1e-10, "{worst}");
}

/// A reset time τ makes the period 1/f + τ; jitter leaves the mean pitch alone; the
/// thru-zero mismatch scales a forward-running core's rate by 1 + a.
#[test]
fn reset_time_jitter_and_mismatch_set_the_pitch() {
    let f = 2000.0;
    let ticks = 96_000;
    let run = |params: CoreParams| {
        let mut clock = PhaseClock::default();
        let mut core = AnalogCore::new(params, 7);
        let mut wraps = 0usize;
        for j in 0..ticks {
            let g = clock.pieces(j as f64, &[(0.0, 1.0)], &|_| f / FS2);
            core.tick(&g, &[]);
            wraps += core.wraps.len();
        }
        wraps as f64
    };
    let tau = 20e-6;
    let got = run(CoreParams::IDEAL.with_reset_seconds(tau, FS2));
    let want = 1.0 / (1.0 / f + tau);
    assert!((got - want).abs() <= 1.0, "reset: {got} vs {want}");
    let got = run(CoreParams { jitter: 2e-3, ..CoreParams::IDEAL });
    assert!((got - f).abs() <= 2.0, "jitter: {got} vs {f}");
    let got = run(CoreParams { tz_asym: 0.01, ..CoreParams::IDEAL });
    assert!((got - 1.01 * f).abs() <= 1.0, "mismatch: {got}");
}

/// The sub-octave flip-flop: a square at half the core's rate, with zero mean.
#[test]
fn sub_octave_is_half_rate() {
    let mut clock = PhaseClock::default();
    let mut core = AnalogCore::new(CoreParams::IDEAL, 1);
    let (mut mean, mut edges, mut last) = (0.0, 0usize, 0.0);
    for j in 0..96_000 {
        let g = clock.pieces(j as f64, &[(0.0, 1.0)], &|_| 1000.0 / FS2);
        core.tick(&g, &[]);
        let mut mu = [0.0; MOMENTS];
        core.project_sub(1, &mut mu);
        mean += mu[0];
        if j > 0 && (mu[0] > 0.0) != (last > 0.0) {
            edges += 1;
        }
        last = mu[0];
    }
    assert!((mean / 96_000.0).abs() < 1e-3, "mean {mean}");
    assert!((edges as f64 - 1000.0).abs() <= 2.0, "edges {edges}");
}

/// The sampled input reconstructs band-limited tones between the samples.
#[test]
fn sampled_input_reconstructs() {
    for (k, tol) in [(16usize, 3e-4), (24, 5e-6), (32, 1e-7)] {
        let mut inp = SampledInput::new(k);
        let x = |n: f64| (TAU * 4321.7 * n / 48_000.0).sin() + 0.5 * (TAU * 17_333.1 * n / 48_000.0 + 0.3).sin();
        let mut worst = 0.0_f64;
        for n in 0..4000 {
            inp.push(x(n as f64));
            if n > 3 * k {
                for i in 0..8 {
                    let t = (n - k) as f64 + i as f64 / 8.0;
                    worst = worst.max((inp.eval(t) - x(t)).abs());
                }
            }
        }
        println!("sampled input, K = {k}: worst error {worst:.2e} ({:.0} dB)", 20.0 * worst.log10());
        assert!(worst < tol, "K = {k}: {worst}");
    }
}

/// The low-latency chain: flat passband, deep stopband, and the delays they claim.
#[test]
fn short_output_chains() {
    for (name, f) in [("low-latency", OutFilter::low_latency()), ("its linear-phase twin", OutFilter::low_latency_linear_twin())] {
        let pass = (0..=198).map(|i| 20.0 * f.gain(i as f64 * 0.001).log10()).fold((0.0_f64, 0.0_f64), |(lo, hi), g| (lo.min(g), hi.max(g)));
        // everything that folds into 0–19 kHz at 48 kHz: 29–67 kHz and 77–96 kHz … at 96 kHz
        let stop = (302..=3000)
            .map(|i| i as f64 * 0.001)
            .filter(|th| {
                let a = (th - th.round()).abs(); // after the 2x sampling
                let b = (2.0 * a - (2.0 * a).round()).abs() / 2.0; // after decimation
                b <= 0.198
            })
            .map(|th| 20.0 * f.gain(th).log10())
            .fold(f64::NEG_INFINITY, f64::max);
        let gd: Vec<f64> = [0.0005, 0.0104, 0.104, 0.198].iter().map(|th| f.group_delay(*th)).collect();
        println!("{name}: passband {:.4} … {:.4} dB, worst fold-in {stop:.1} dB, group delay (ticks) at 48 Hz {:.2}, 1 kHz {:.2}, 10 kHz {:.2}, 19 kHz {:.2}", pass.0, pass.1, gd[0], gd[1], gd[2], gd[3]);
        assert!(pass.0 > -1e-3 && pass.1 < 1e-3, "{name} passband {pass:?}");
        assert!(stop < -195.0, "{name} stopband {stop}");
    }
    // the minimum-phase halfband has the amplitude response of the linear-phase one
    let (f, twin) = (OutFilter::low_latency(), OutFilter::low_latency_linear_twin());
    let amp = |f: &OutFilter, th: f64| { let (a, b) = f.hb_response(th); a.hypot(b) };
    let worst = (0..=5000).map(|i| i as f64 * 1e-4).map(|th| (amp(&f, th) - amp(&twin, th)).abs()).fold(0.0_f64, f64::max);
    println!("minimum-phase halfband: amplitude response within {worst:.2e} of the linear-phase one");
    assert!(worst < 1e-9, "{worst}");
    // the stream implements the response: a tone's amplitude and delay
    let f = OutFilter::low_latency();
    let mut st = OutStream::new(&f);
    let hz = 1000.0;
    let mut clock = PhaseClock::default();
    let mut out = Vec::new();
    for j in 0..9600 {
        let g = clock.pieces(j as f64, &[(0.0, 1.0)], &|_| hz / FS2);
        let (mu, _) = exact::project_tick(&g, &Shape::Sine, &[]);
        if let Some(v) = st.push(&f, &mu) {
            out.push(v);
        }
    }
    let (re, im) = f.response(hz / FS2);
    let worst = (1000..out.len())
        .map(|n| {
            // output n follows tick 2n + 1, i.e. time 2n + 2 ticks
            let t = 2.0 * n as f64 + 2.0;
            (out[n] - re.hypot(im) * (TAU * hz * t / FS2 + im.atan2(re)).sin()).abs()
        })
        .fold(0.0_f64, f64::max);
    assert!(worst < 1e-9, "stream vs response: {worst}");
}

/// The smooth series of the shaper is its Fourier series: it agrees with the shaper away
/// from the corners and to about 1e-2 at them.
#[test]
fn shaper_series_matches_shaper() {
    let s = cb_spmp_handover::analog::ShaperSeries::new(1.5);
    let worst = (0..4000).map(|i| i as f64 / 4000.0).map(|th| (s.eval(th) - cb_spmp_handover::analog::shaped_sine(th, 1.5)).abs()).fold(0.0_f64, f64::max);
    println!("shaper series, worst difference {worst:.2e}; harmonics {:?}", s.b);
    assert!(worst < 2e-2, "{worst}");
    assert!((s.eval(0.3 + 7.0) - s.eval(0.3)).abs() < 1e-12);
}

#[test]
fn drift_has_its_rms() {
    let d = Drift::new(3, 4.0);
    let n = 2_000_000;
    let ms = (0..n).map(|i| d.cents(i as f64 * 1e-3).powi(2)).sum::<f64>() / n as f64;
    assert!((ms.sqrt() - 4.0).abs() < 0.4, "{}", ms.sqrt());
}

#[test]
fn control_laws() {
    // mean of e^{k sin} is I0(k)
    let k = 1.3;
    let n = 100_000;
    let mean = (0..n).map(|i| (k * (TAU * i as f64 / n as f64).sin()).exp()).sum::<f64>() / n as f64;
    assert!((mean * control::expo_centre_gain(k) - 1.0).abs() < 1e-12);
    let mut tr = control::CentreTracker::new(2.0, 48_000.0);
    let mut g = 1.0;
    for i in 0..480_000 {
        g = tr.push(k, (TAU * 220.0 * i as f64 / 48_000.0).sin());
    }
    // the tracker's 2 Hz corner leaves about 1 % of ripple from a 220 Hz modulator
    assert!((g - control::expo_centre_gain(k)).abs() < 1e-2, "{g}");
    // the gain budget: a constant request settles under the bound, and a pull back is free
    let mut b = control::GainBudget::new(20.0, 0.25);
    for _ in 0..96_000 {
        let g = 100.0 * b.scale(100.0);
        b.advance(g, 1.0 / 96_000.0);
    }
    assert!(b.g > 15.0 && b.g < 20.0, "{}", b.g);
    assert_eq!(b.scale(-100.0), 1.0);
    // phase modulation adds the offset and leaves the increment alone
    let mut clock = PhaseClock::default();
    let mut g = clock.pieces(0.0, &[(0.0, 1.0)], &|_| 0.01);
    control::add_pm(&mut g, &|u| 0.25 * u * u);
    assert!((g[0].eval(1.0) - 0.26).abs() < 1e-12);
}
