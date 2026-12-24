//! Analog voices as a group ([`bank::Cores`](cb_spmp_handover::bank::Cores)) against the same voices one
//! by one ([`AnalogCore`](cb_spmp_handover::analog::AnalogCore)), on one core.
//!
//! Prints the CPU time of a voice for one output sample at 48 kHz, the best of several rounds that take
//! turns. `TICKS=n` sets the length of a round (default 48000 ticks = half a second of audio).
#[path = "../tests/common/analog_voices.rs"]
mod voices;

use cb_spmp_handover::exact::V3Filter;
use std::hint::black_box;
use std::time::Instant;
use voices::{WAVES, group, one};

fn main() {
    let ticks: usize = std::env::var("TICKS").ok().and_then(|v| v.parse().ok()).unwrap_or(48_000);
    let filter = V3Filter::new();
    println!("ns per voice and output sample, {}\n", cb_spmp_handover::simd::active_isa());
    println!("| analog voices | one by one | 4 together | 8 together | |\n|---|---:|---:|---:|---:|");
    for wave in WAVES {
        let separate = || (0..4).map(|v| one(&filter, wave, v, ticks).iter().sum::<f64>()).sum::<f64>();
        let four = || group::<4>(&filter, wave, ticks).iter().flatten().sum::<f64>();
        let eight = || group::<8>(&filter, wave, ticks).iter().flatten().sum::<f64>();
        let plays: [(usize, &dyn Fn() -> f64); 3] = [(4, &separate), (4, &four), (8, &eight)];
        let mut best = [f64::INFINITY; 3];
        for _ in 0..5 {
            for (best, (voices, play)) in best.iter_mut().zip(plays) {
                let start = Instant::now();
                black_box(play());
                *best = best.min(start.elapsed().as_secs_f64() * 1e9 / (voices * ticks / 2) as f64);
            }
        }
        let [one, four, eight] = best;
        println!("| {wave:?} | {one:.0} | {four:.0} | {eight:.0} | {:.1}x |", one / eight);
    }
}
