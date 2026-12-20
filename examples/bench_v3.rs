//! Single-voice v3 throughput, vector kernels vs forced-scalar, on representative laws.
//! `TICKS=n` sets the length (default 192000 ticks = 2 s of audio).
use cb_spmp_handover::exact::{self, OdeOsc, PhaseClock, Shape, V3Filter, V3Stream};
use cb_spmp_handover::simd;
use std::f64::consts::TAU;
use std::time::Instant;

fn run(filt: &V3Filter, shape: Shape, ticks: usize) -> (f64, f64) {
    let law = |t: f64| (911.3 + 9000.0 * (TAU * 2741.9 * t / 96_000.0).sin()) / 96_000.0;
    let mut clock = PhaseClock::default();
    let mut st = V3Stream::default();
    let mut acc = 0.0;
    let t = Instant::now();
    for j in 0..ticks {
        let g = clock.pieces(j as f64, &[(0.0, 1.0)], &law);
        let (mu, _) = exact::project_tick(&g, &shape, &[]);
        if let Some(v) = st.push(filt, &mu) {
            acc += v;
        }
    }
    (t.elapsed().as_secs_f64(), acc)
}

/// Inertial self-FM (an ODE voice): collocation on 2 sub-steps per tick, saw output.
fn run_ode(filt: &V3Filter, ticks: usize) -> (f64, f64) {
    let fs2 = 96_000.0;
    let lor = |p: f64| p / (1.0 + (p / (0.44 * fs2)).powi(2)).sqrt();
    let f = |t: f64, y: &[f64; 2]| {
        let beta = 6.0 * 220.0 * (0.5 + 0.5 * (TAU * 0.7 * t / fs2).sin());
        [(220.0 + lor(y[1])) / fs2, (beta * cb_spmp_handover::simd::sin_cycles(y[0]) - y[1]) / 2.5]
    };
    let mut o = OdeOsc::new([0.0, 0.0], [true, false]);
    let sp = exact::spans(2, &[]);
    let mut st = V3Stream::default();
    let mut acc = 0.0;
    let t = Instant::now();
    for j in 0..ticks {
        let p = o.tick(j as f64, &sp, &f);
        let g: Vec<_> = p.iter().map(|q| q[0]).collect();
        let (mu, _) = exact::project_tick(&g, &Shape::Saw, &[]);
        if let Some(v) = st.push(filt, &mu) {
            acc += v;
        }
    }
    (t.elapsed().as_secs_f64(), acc)
}

fn main() {
    let filt = V3Filter::new();
    let ticks: usize = std::env::var("TICKS").ok().and_then(|v| v.parse().ok()).unwrap_or(192_000);
    let audio_s = ticks as f64 / 96_000.0;
    println!("| waveform | ISA | time for {audio_s:.1} s of audio | real-time factor | ns / output sample |");
    println!("|---|---|---:|---:|---:|");
    for (name, shape) in [("saw, TZFM", Shape::Saw), ("sine, TZFM", Shape::Sine)] {
        for scalar in [true, false] {
            simd::set_force_scalar(scalar);
            let _ = run(&filt, shape, ticks / 10); // warm-up
            let (s, acc) = run(&filt, shape, ticks);
            println!(
                "| {name} | {} | {s:.3} s | {:.1}x | {:.0} | <!-- {acc:.6} -->",
                simd::active_isa(),
                audio_s / s,
                s * 1e9 / (ticks as f64 / 2.0)
            );
        }
    }
    for scalar in [true, false] {
        simd::set_force_scalar(scalar);
        let _ = run_ode(&filt, ticks / 10);
        let (s, acc) = run_ode(&filt, ticks);
        println!(
            "| self-FM saw (ODE) | {} | {s:.3} s | {:.1}x | {:.0} | <!-- {acc:.6} -->",
            simd::active_isa(),
            audio_s / s,
            s * 1e9 / (ticks as f64 / 2.0)
        );
    }
    simd::set_force_scalar(false);
}
