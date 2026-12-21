//! `V3Bank<V>` (voices in SIMD lanes) against `V` separate `V3Stream`s, on one core.
//!
//! 1. The filter chain alone, fed precomputed moments.
//! 2. Whole voices: an analytic saw under TZFM (like shootout case 1) and a 4-operator TZFM
//!    stack solved as an ODE (like case 11), `V` detuned voices rendered in lockstep.
//!
//! Prints CPU seconds per voice for 2 s of audio and the real-time factor per voice.
//! `TICKS=n` sets the length (default 192000 ticks = 2 s of audio).
use cb_spmp_handover::bank::V3Bank;
use cb_spmp_handover::exact::{self, Moments, OdeOsc, PhaseClock, Shape, V3Filter, V3Stream};
use cb_spmp_handover::simd::sin_cycles as s;
use std::f64::consts::TAU;
use std::hint::black_box;
use std::time::Instant;

const FS2: f64 = 96_000.0;

/// A voice: produces one tick's moments.
trait Voice {
    fn tick(&mut self, j: usize) -> Moments;
}

struct SawTzfm {
    clock: PhaseClock,
    fc: f64,
}
impl Voice for SawTzfm {
    fn tick(&mut self, j: usize) -> Moments {
        let fc = self.fc;
        let law = move |t: f64| (fc + 9000.0 * (TAU * 2741.9 * t / FS2).sin()) / FS2;
        let g = self.clock.pieces(j as f64, &[(0.0, 1.0)], &law);
        exact::project_tick(&g, &Shape::Saw, &[]).0
    }
}

/// 4-op stack D→C→B→A, sine out, indices on a slow LFO (the case-11 network without its
/// sequencer).
struct Fm4 {
    osc: OdeOsc<4>,
    f: f64,
    spans: Vec<(f64, f64)>,
}
impl Voice for Fm4 {
    fn tick(&mut self, j: usize) -> Moments {
        let f = self.f;
        let rhs = move |t: f64, y: &[f64; 4]| {
            let e = 0.5 + 0.5 * (TAU * 1.3 * t / FS2).sin();
            [
                (f + 18.0 * f * e * s(y[1])) / FS2,
                (2.0 * f + 10.0 * f * e * s(y[2])) / FS2,
                (3.51 * f + 6.0 * f * e * s(y[3])) / FS2,
                5.015 * f / FS2,
            ]
        };
        let p = self.osc.tick(j as f64, &self.spans, &rhs);
        let g: Vec<_> = p.iter().map(|q| q[0]).collect();
        exact::project_tick(&g, &Shape::Sine, &[]).0
    }
}

/// CPU seconds per voice: `V` voices through separate streams, then through one bank.
fn whole<const V: usize, T: Voice>(filt: &V3Filter, make: &dyn Fn(usize) -> T, ticks: usize) -> (f64, f64, f64) {
    let mut voices: Vec<T> = (0..V).map(make).collect();
    let mut streams: Vec<V3Stream> = (0..V).map(|_| V3Stream::default()).collect();
    let mut acc = 0.0;
    let t = Instant::now();
    for j in 0..ticks {
        for (v, st) in voices.iter_mut().zip(streams.iter_mut()) {
            let mu = v.tick(j);
            if let Some(y) = st.push(filt, &mu) {
                acc += y;
            }
        }
    }
    let sep = t.elapsed().as_secs_f64() / V as f64;
    let mut voices: Vec<T> = (0..V).map(make).collect();
    let mut bank = V3Bank::<V>::default();
    let t = Instant::now();
    // moments only (the per-voice work), to split the cost
    let mut mom_time = 0.0;
    for j in 0..ticks {
        let t0 = Instant::now();
        let mu: [Moments; V] = std::array::from_fn(|v| voices[v].tick(j));
        mom_time += t0.elapsed().as_secs_f64();
        if let Some(y) = bank.push(filt, &mu) {
            acc += y.iter().sum::<f64>();
        }
    }
    let bnk = t.elapsed().as_secs_f64() / V as f64;
    black_box(acc);
    (sep, bnk, mom_time / V as f64)
}

/// CPU seconds per voice for the filter alone: streams, then a bank.
fn filter_only<const V: usize>(filt: &V3Filter, pool: &[Moments], ticks: usize) -> (f64, f64) {
    let mut streams: Vec<V3Stream> = (0..V).map(|_| V3Stream::default()).collect();
    let mut acc = 0.0;
    let t = Instant::now();
    for j in 0..ticks {
        for (v, st) in streams.iter_mut().enumerate() {
            if let Some(y) = st.push(filt, &pool[(j * 7 + v) % pool.len()]) {
                acc += y;
            }
        }
    }
    let sep = t.elapsed().as_secs_f64() / V as f64;
    let mut bank = V3Bank::<V>::default();
    let t = Instant::now();
    for j in 0..ticks {
        let mu: [Moments; V] = std::array::from_fn(|v| pool[(j * 7 + v) % pool.len()]);
        if let Some(y) = bank.push(filt, &mu) {
            acc += y.iter().sum::<f64>();
        }
    }
    black_box(acc);
    (sep, t.elapsed().as_secs_f64() / V as f64)
}

fn main() {
    let filt = V3Filter::new();
    let ticks: usize = std::env::var("TICKS").ok().and_then(|v| v.parse().ok()).unwrap_or(192_000);
    let audio = ticks as f64 / FS2;
    println!("ISA: {}; {audio:.1} s of audio per voice; times are CPU seconds per voice", cb_spmp_handover::simd::active_isa());
    let mut seed = 1_u64;
    let pool: Vec<Moments> = (0..4096)
        .map(|_| {
            std::array::from_fn(|_| {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                (seed >> 11) as f64 / (1u64 << 53) as f64 - 0.5
            })
        })
        .collect();
    println!("\n| filter chain only | separate streams | bank | speed-up |\n|---|---:|---:|---:|");
    macro_rules! fo {
        ($v:literal) => {{
            let _ = filter_only::<$v>(&filt, &pool, ticks / 10);
            let (a, b) = filter_only::<$v>(&filt, &pool, ticks);
            println!("| {} voices | {a:.4} s | {b:.4} s | {:.2}x |", $v, a / b);
        }};
    }
    fo!(4);
    fo!(8);
    fo!(16);
    let spans = exact::spans(2, &[]);
    println!("\n| whole voice | voices | separate streams | bank | speed-up | per-voice moment work | bank real-time factor |\n|---|---:|---:|---:|---:|---:|---:|");
    macro_rules! wv {
        ($name:expr, $v:literal, $make:expr) => {{
            let (a, b, m) = whole::<$v, _>(&filt, $make, ticks);
            println!("| {} | {} | {a:.3} s | {b:.3} s | {:.2}x | {m:.3} s | {:.1}x |", $name, $v, a / b, audio / b);
        }};
    }
    let saw = |v: usize| SawTzfm { clock: PhaseClock::default(), fc: 911.3 * (1.0 + 0.013 * v as f64) };
    let fm4 = |v: usize| Fm4 { osc: OdeOsc::new([0.0; 4], [true; 4]), f: 110.0 * (1.0 + 0.11 * v as f64), spans: spans.clone() };
    wv!("saw, TZFM (like case 1)", 8, &saw);
    wv!("4-op FM stack, ODE (like case 11)", 8, &fm4);
}
