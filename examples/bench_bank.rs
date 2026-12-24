//! The voices of one group ([`bank`]) against the same voices one by one ([`exact`]), on one core. A group
//! has four voices, or eight in a build with `RUSTFLAGS="--cfg lanes8"` (AVX-512).
//!
//! Prints the CPU time of a voice for one output sample at 48 kHz, the best of several rounds that
//! take turns. `TICKS=n` sets the length of a round (default 48000 ticks = half a second of audio).
use cb_spmp_handover::TzSyncMode;
use cb_spmp_handover::bank::{
    Clock, Control, Coupled, Law, Network, Shape, Span, Stream, project, resets, spans,
};
use cb_spmp_handover::exact::{self, OdeOsc, PhaseClock, PhasePoly, V3Filter, V3Stream};
use cb_spmp_handover::lanes::{Four, LANES, Simd};
use cb_spmp_handover::simd::sin_cycles;
use std::hint::black_box;
use std::time::Instant;

const RATE: f64 = 96_000.0;

/// Four values for a group of any width: voice `v` gets `x[v mod 4]`.
const fn wide(x: [f64; 4]) -> Four {
    let mut out = [0.0; LANES];
    let mut v = 0;
    while v < LANES {
        out[v] = x[v % 4];
        v += 1;
    }
    out
}

/// Through-zero FM, everything in Hz.
struct Fm {
    pitch: Four,
    modulator: Four,
    depth: Four,
}

impl Law for Fm {
    #[inline(always)]
    fn frequency<S: Simd>(&self, time: S) -> S {
        let wave = (S::new(self.modulator) * S::splat(1.0 / RATE) * time).sin_cycles();
        S::new(self.depth).mul_add(wave, S::new(self.pitch)) * S::splat(1.0 / RATE)
    }
}

impl Fm {
    /// The same law for one voice.
    fn voice(&self, v: usize) -> impl Fn(f64) -> f64 {
        let (pitch, modulator, depth) =
            (self.pitch[v] / RATE, self.modulator[v] / RATE, self.depth[v] / RATE);
        move |time| pitch + depth * sin_cycles(modulator * time)
    }
}

/// A slow law for pulse width and symmetry.
struct Lfo;

impl Law for Lfo {
    #[inline(always)]
    fn frequency<S: Simd>(&self, time: S) -> S {
        let hz = S::new(wide([3.0, 0.7, 5.1, 610.0]));
        (hz * S::splat(1.0 / RATE) * time).sin_cycles().mul_add(S::splat(0.4), S::splat(0.5))
    }
}

fn lfo(v: usize) -> impl Fn(f64) -> f64 {
    let hz = [3.0, 0.7, 5.1, 610.0][v % 4] / RATE;
    move |time| 0.5 + 0.4 * sin_cycles(hz * time)
}

const NOTES: Fm = Fm {
    pitch: wide([220.0, 277.18, 329.63, 440.0]),
    modulator: wide([440.0, 554.37, 659.26, 880.0]),
    depth: wide([1_100.0, 1_400.0, 1_600.0, 2_200.0]),
};
const DEEP: Fm = Fm {
    pitch: wide([911.3, 923.1, 935.0, 946.8]),
    modulator: wide([2_741.9, 2_741.9, 2_741.9, 2_741.9]),
    depth: wide([18_000.0, 18_000.0, 18_000.0, 18_000.0]),
};
const LEADER: Fm =
    Fm { pitch: wide([110.0, 138.6, 164.8, 220.0]), modulator: wide([55.0; 4]), depth: wide([60.0, 70.0, 80.0, 110.0]) };

#[derive(Clone, Copy, PartialEq)]
enum Wave {
    Saw,
    Sync,
    Sine,
    Pulse,
    Triangle,
    Folder,
}

const BIAS: f64 = 0.18;

/// Four operators D → C → B → A with a sine out of A; the indices follow a slow envelope.
struct Stack(Four);

impl Network<4> for Stack {
    type Controls<S: Simd> = S;

    #[inline(always)]
    fn controls<S: Simd>(&self, time: S) -> S {
        (time * S::splat(1.3 / RATE)).sin_cycles().mul_add(S::splat(0.5), S::splat(0.5))
    }

    #[inline(always)]
    fn slopes<S: Simd>(&self, index: &S, y: &[S; 4]) -> [S; 4] {
        let f = S::new(self.0) * S::splat(1.0 / RATE);
        let depth = f * *index;
        [
            (depth * S::splat(18.0)).mul_add(y[1].sin_cycles(), f),
            (depth * S::splat(10.0)).mul_add(y[2].sin_cycles(), f * S::splat(2.0)),
            (depth * S::splat(6.0)).mul_add(y[3].sin_cycles(), f * S::splat(3.51)),
            f * S::splat(5.015),
        ]
    }
}

fn stack(f: f64) -> impl Fn(f64, &[f64; 4]) -> [f64; 4] {
    let f = f / RATE;
    move |time, y| {
        let e = 0.5 + 0.5 * sin_cycles(1.3 / RATE * time);
        [
            f + 18.0 * f * e * sin_cycles(y[1]),
            2.0 * f + 10.0 * f * e * sin_cycles(y[2]),
            3.51 * f + 6.0 * f * e * sin_cycles(y[3]),
            5.015 * f,
        ]
    }
}

/// Two saws that modulate each other's frequency by up to `depth` Hz.
struct Pair(Four);

impl Network<2> for Pair {
    type Controls<S: Simd> = ();

    #[inline(always)]
    fn controls<S: Simd>(&self, _: S) {}

    #[inline(always)]
    fn slopes<S: Simd>(&self, (): &(), y: &[S; 2]) -> [S; 2] {
        let depth = S::new(self.0) * S::splat(1.0 / RATE);
        [
            depth.mul_add(y[1].sin_cycles(), S::splat(523.25 / RATE)),
            (depth * S::splat(0.85)).mul_add(y[0].sin_cycles(), S::splat(783.99 / RATE)),
        ]
    }
}

fn pair(depth: f64) -> impl Fn(f64, &[f64; 2]) -> [f64; 2] {
    let depth = depth / RATE;
    move |_, y| [523.25 / RATE + depth * sin_cycles(y[1]), 783.99 / RATE + 0.85 * depth * sin_cycles(y[0])]
}

/// Four voices of a network, one by one.
fn separate_network<const N: usize, F: Fn(f64, &[f64; N]) -> [f64; N]>(
    filter: &V3Filter,
    voices: [F; LANES],
    shape: &exact::Shape,
    ticks: usize,
) -> f64 {
    let halves = exact::spans(2, &[]);
    let mut sum = 0.0;
    for voice in voices {
        let (mut solver, mut stream) = (OdeOsc::<N>::new([0.0; N], [true; N]), V3Stream::default());
        let (mut pieces, mut first) = (Vec::with_capacity(4), Vec::with_capacity(4));
        for tick in 0..ticks {
            solver.tick_into(tick as f64, &halves, &voice, &mut pieces);
            first.clear();
            first.extend(pieces.iter().map(|p| p[0]));
            let (moments, _) = exact::project_tick(&first, shape, &[]);
            sum += stream.push(filter, &moments).unwrap_or(0.0);
        }
    }
    sum
}

/// Four voices of a network as a group.
fn group_network<const N: usize, W: Network<N>>(
    filter: &V3Filter,
    network: &W,
    shape: &Shape,
    ticks: usize,
) -> f64 {
    let (mut group, mut stream) = (Coupled::<N>::new([[0.0; LANES]; N], [true; N]), Stream::default());
    let (mut halves, mut pieces) = (Vec::new(), Vec::with_capacity(4));
    spans(2, [&[]; LANES], &mut halves);
    let mut sum = 0.0;
    for tick in 0..ticks {
        group.tick(tick as f64, &halves, network, &mut pieces);
        let moments = project(pieces.iter().map(|p| &p[0]), shape);
        if let Some(voices) = stream.push(filter, &moments) {
            sum += voices.iter().sum::<f64>();
        }
    }
    sum
}

/// Four voices through the engine for one.
fn separate(filter: &V3Filter, law: &Fm, wave: Wave, ticks: usize) -> f64 {
    let mut sum = 0.0;
    for v in 0..LANES {
        let (mut clock, mut lead, mut stream) =
            (PhaseClock::default(), PhaseClock::default(), V3Stream::default());
        let (mut pieces, mut leader, mut hits) = (Vec::new(), Vec::new(), Vec::new());
        let (own, leader_law, lfo) = (law.voice(v), LEADER.voice(v), lfo(v));
        for tick in 0..ticks {
            let start = tick as f64;
            clock.pieces_into(start, &[(0.0, 1.0)], &own, &mut pieces);
            let control = || PhasePoly::interp(&|u| lfo(start + u), 0.0, 1.0);
            let shape = match wave {
                Wave::Saw | Wave::Sync => exact::Shape::Saw,
                Wave::Sine => exact::Shape::Sine,
                Wave::Pulse => exact::Shape::Pulse {
                    duty: control(),
                    pam: PhasePoly::unit([1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
                    dc_balanced: true,
                },
                Wave::Triangle => exact::Shape::Triangle { sym: control() },
                Wave::Folder => exact::Shape::Folder { drive0: 5.0, drive1: 5.0, bias: BIAS },
            };
            hits.clear();
            if wave == Wave::Sync {
                lead.pieces_into(start, &[(0.0, 1.0)], &leader_law, &mut leader);
                exact::sync_events(&leader, 0.0, TzSyncMode::Bidirectional, &mut hits);
            }
            let (moments, end) = exact::project_tick(&pieces, &shape, &hits);
            clock.phi = end - end.floor();
            sum += stream.push(filter, &moments).unwrap_or(0.0);
        }
    }
    sum
}

/// The same four voices as a group.
fn group(filter: &V3Filter, law: &Fm, wave: Wave, ticks: usize) -> f64 {
    let mut sum = 0.0;
    let (mut clock, mut lead, mut stream) = (Clock::default(), Clock::default(), Stream::default());
    let (mut pieces, mut leader, mut hits, mut cut) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for tick in 0..ticks {
        let start = tick as f64;
        clock.tick(start, &[Span::TICK], law, &mut pieces);
        if wave == Wave::Sync {
            lead.tick(start, &[Span::TICK], &LEADER, &mut leader);
            resets(&leader, [0.0; LANES], TzSyncMode::Bidirectional, &mut hits);
            if !hits.is_empty() {
                clock.reset(&pieces, &hits, &mut cut);
                std::mem::swap(&mut pieces, &mut cut);
            }
        }
        let shape = match wave {
            Wave::Saw | Wave::Sync => Shape::Saw,
            Wave::Sine => Shape::Sine,
            Wave::Pulse => Shape::Pulse {
                duty: Control::follow(start, &Lfo),
                level: Control::constant([1.0; LANES]),
                balanced: true,
            },
            Wave::Triangle => Shape::Triangle { symmetry: Control::follow(start, &Lfo) },
            Wave::Folder => Shape::Folder { drive: [[5.0; LANES]; 2], bias: [BIAS; LANES] },
        };
        let moments = project(&pieces, &shape);
        if let Some(voices) = stream.push(filter, &moments) {
            sum += voices.iter().sum::<f64>();
        }
    }
    sum
}

/// Times both ways and prints a line of the table.
fn report(name: &str, ticks: usize, separate: &dyn Fn(usize) -> f64, group: &dyn Fn(usize) -> f64) {
    let times = best(7, ticks, &[&|| separate(ticks), &|| group(ticks)]);
    let [(one, a), (four, b)] = times[..] else { unreachable!() };
    assert!((a - b).abs() < 1e-6 * ticks as f64, "{name}: {a} and {b}");
    println!("| {name} | {one:.0} | {four:.0} | {:.1}x |", one / four);
}

/// Best time per voice and output sample in ns, and the sum of the output.
fn best(rounds: usize, ticks: usize, play: &[&dyn Fn() -> f64]) -> Vec<(f64, f64)> {
    let mut best = vec![(f64::INFINITY, 0.0); play.len()];
    for _ in 0..rounds {
        for (best, play) in best.iter_mut().zip(play) {
            let start = Instant::now();
            let sum = black_box(play());
            let time = start.elapsed().as_secs_f64() * 1e9 / (LANES * ticks / 2) as f64;
            *best = (best.0.min(time), sum);
        }
    }
    best
}

fn main() {
    let ticks: usize = std::env::var("TICKS").ok().and_then(|v| v.parse().ok()).unwrap_or(48_000);
    let filter = V3Filter::new();
    println!("ns per voice and output sample, {}\n", cb_spmp_handover::simd::active_isa());
    println!("| voices | one by one | {LANES} together | |\n|---|---:|---:|---:|");
    for (name, law, wave) in [
        ("saw, FM", &NOTES, Wave::Saw),
        ("saw, deep through-zero FM", &DEEP, Wave::Saw),
        ("sine, FM", &NOTES, Wave::Sine),
        ("sine, deep through-zero FM", &DEEP, Wave::Sine),
        ("pulse, width modulated, FM", &NOTES, Wave::Pulse),
        ("triangle, symmetry modulated, FM", &NOTES, Wave::Triangle),
        ("saw, hard sync, FM", &NOTES, Wave::Sync),
        ("wave folder, drive 5, FM", &NOTES, Wave::Folder),
    ] {
        report(name, ticks, &|n| separate(&filter, law, wave, n), &|n| group(&filter, law, wave, n));
    }
    let notes = wide([110.0, 164.81, 220.0, 329.63]);
    let sine = |n: usize| separate_network(&filter, notes.map(stack), &exact::Shape::Sine, n);
    report("4-operator FM stack (ODE)", ticks / 4, &sine, &|n| {
        group_network(&filter, &Stack(notes), &Shape::Sine, n)
    });
    let depths = wide([2_000.0, 2_500.0, 3_000.0, 4_000.0]);
    let saw = |n: usize| separate_network(&filter, depths.map(pair), &exact::Shape::Saw, n);
    report("cross-FM pair of saws (ODE)", ticks / 4, &saw, &|n| {
        group_network(&filter, &Pair(depths), &Shape::Saw, n)
    });
}
