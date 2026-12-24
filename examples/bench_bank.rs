//! The voices of one group ([`bank`]) against the same voices one by one ([`exact`]), on one core: groups
//! of four, and groups of eight on two AVX2 vectors and on one AVX-512 vector where the machine has it.
//!
//! Prints the CPU time of a voice for one output sample at 48 kHz, the best of several rounds that
//! take turns. `TICKS=n` sets the length of a round (default 48000 ticks = half a second of audio).
use cb_spmp_handover::TzSyncMode;
use cb_spmp_handover::bank::{
    Clock, Control, Coupled, Law, Network, Shape, Span, Stream, project, resets, spans,
};
use cb_spmp_handover::exact::{self, OdeOsc, PhaseClock, PhasePoly, V3Filter, V3Stream};
use cb_spmp_handover::lanes::{Group, Simd, Width, set_avoid_avx512};
use cb_spmp_handover::simd::sin_cycles;
use std::hint::black_box;
use std::time::Instant;

const RATE: f64 = 96_000.0;

/// Four values for a group of any width: voice `v` gets `x[v mod 4]`.
const fn wide<const V: usize>(x: [f64; 4]) -> [f64; V] {
    let mut out = [0.0; V];
    let mut v = 0;
    while v < V {
        out[v] = x[v % 4];
        v += 1;
    }
    out
}

/// Through-zero FM, everything in Hz.
struct Fm<const V: usize> {
    pitch: [f64; V],
    modulator: [f64; V],
    depth: [f64; V],
}

impl<const V: usize> Law<V> for Fm<V> {
    #[inline(always)]
    fn frequency<S: Simd<V>>(&self, time: S) -> S {
        let wave = (S::new(self.modulator) * S::splat(1.0 / RATE) * time).sin_cycles();
        S::new(self.depth).mul_add(wave, S::new(self.pitch)) * S::splat(1.0 / RATE)
    }
}

impl<const V: usize> Fm<V> {
    /// The same law for one voice.
    fn voice(&self, v: usize) -> impl Fn(f64) -> f64 + use<V> {
        let (pitch, modulator, depth) =
            (self.pitch[v] / RATE, self.modulator[v] / RATE, self.depth[v] / RATE);
        move |time| pitch + depth * sin_cycles(modulator * time)
    }
}

/// A slow law for pulse width and symmetry.
struct Lfo;

impl<const V: usize> Law<V> for Lfo {
    #[inline(always)]
    fn frequency<S: Simd<V>>(&self, time: S) -> S {
        let hz = S::new(wide([3.0, 0.7, 5.1, 610.0]));
        (hz * S::splat(1.0 / RATE) * time).sin_cycles().mul_add(S::splat(0.4), S::splat(0.5))
    }
}

fn lfo(v: usize) -> impl Fn(f64) -> f64 {
    let hz = [3.0, 0.7, 5.1, 610.0][v % 4] / RATE;
    move |time| 0.5 + 0.4 * sin_cycles(hz * time)
}

const fn notes<const V: usize>() -> Fm<V> {
    Fm {
    pitch: wide([220.0, 277.18, 329.63, 440.0]),
    modulator: wide([440.0, 554.37, 659.26, 880.0]),
    depth: wide([1_100.0, 1_400.0, 1_600.0, 2_200.0]),
    }
}
const fn deep<const V: usize>() -> Fm<V> {
    Fm {
    pitch: wide([911.3, 923.1, 935.0, 946.8]),
    modulator: wide([2_741.9, 2_741.9, 2_741.9, 2_741.9]),
    depth: wide([18_000.0, 18_000.0, 18_000.0, 18_000.0]),
    }
}
const fn leading<const V: usize>() -> Fm<V> {
    Fm { pitch: wide([110.0, 138.6, 164.8, 220.0]), modulator: wide([55.0; 4]), depth: wide([60.0, 70.0, 80.0, 110.0]) }
}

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
struct Stack<const V: usize>([f64; V]);

impl<const V: usize> Network<4, V> for Stack<V> {
    type Controls<S: Simd<V>> = S;

    #[inline(always)]
    fn controls<S: Simd<V>>(&self, time: S) -> S {
        (time * S::splat(1.3 / RATE)).sin_cycles().mul_add(S::splat(0.5), S::splat(0.5))
    }

    #[inline(always)]
    fn slopes<S: Simd<V>>(&self, index: &S, y: &[S; 4]) -> [S; 4] {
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
struct Pair<const V: usize>([f64; V]);

impl<const V: usize> Network<2, V> for Pair<V> {
    type Controls<S: Simd<V>> = ();

    #[inline(always)]
    fn controls<S: Simd<V>>(&self, _: S) {}

    #[inline(always)]
    fn slopes<S: Simd<V>>(&self, (): &(), y: &[S; 2]) -> [S; 2] {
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
    voices: [F; 4],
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

/// The voices of a network as a group.
fn group_network<const N: usize, const V: usize, W: Network<N, V>>(
    filter: &V3Filter,
    network: &W,
    shape: &Shape<V>,
    ticks: usize,
) -> f64
where
    Group: Width<V>,
{
    let (mut group, mut stream) = (Coupled::<N, V>::new([[0.0; V]; N], [true; N]), Stream::<V>::default());
    let (mut halves, mut pieces) = (Vec::new(), Vec::with_capacity(4));
    spans(2, [&[]; V], &mut halves);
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
fn separate(filter: &V3Filter, law: &Fm<4>, wave: Wave, ticks: usize) -> f64 {
    let mut sum = 0.0;
    for v in 0..4 {
        let (mut clock, mut lead, mut stream) =
            (PhaseClock::default(), PhaseClock::default(), V3Stream::default());
        let (mut pieces, mut leader, mut hits) = (Vec::new(), Vec::new(), Vec::new());
        let (own, leader_law, lfo) = (law.voice(v), leading::<4>().voice(v), lfo(v));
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

/// The same voices as a group.
fn group<const V: usize>(filter: &V3Filter, law: &Fm<V>, wave: Wave, ticks: usize) -> f64
where
    Group: Width<V>,
{
    let mut sum = 0.0;
    let (mut clock, mut lead, mut stream) = (Clock::<V>::default(), Clock::<V>::default(), Stream::<V>::default());
    let (mut pieces, mut leader, mut hits, mut cut) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for tick in 0..ticks {
        let start = tick as f64;
        clock.tick(start, &[Span::TICK], law, &mut pieces);
        if wave == Wave::Sync {
            lead.tick(start, &[Span::TICK], &leading::<V>(), &mut leader);
            resets(&leader, [0.0; V], TzSyncMode::Bidirectional, &mut hits);
            if !hits.is_empty() {
                clock.reset(&pieces, &hits, &mut cut);
                std::mem::swap(&mut pieces, &mut cut);
            }
        }
        let shape: Shape<V> = match wave {
            Wave::Saw | Wave::Sync => Shape::Saw,
            Wave::Sine => Shape::Sine,
            Wave::Pulse => Shape::Pulse {
                duty: Control::follow(start, &Lfo),
                level: Control::constant([1.0; V]),
                balanced: true,
            },
            Wave::Triangle => Shape::Triangle { symmetry: Control::follow(start, &Lfo) },
            Wave::Folder => Shape::Folder { drive: [[5.0; V]; 2], bias: [BIAS; V] },
        };
        let moments = project(&pieces, &shape);
        if let Some(voices) = stream.push(filter, &moments) {
            sum += voices.iter().sum::<f64>();
        }
    }
    sum
}

/// Times a case every way and prints a line of the table.
///
/// `plays` are: four voices one by one, four together, eight together. The eight are the four twice.
fn report(name: &str, ticks: usize, plays: [&dyn Fn(usize) -> f64; 3]) {
    let [separate, four, eight] = plays;
    let narrow = || {
        set_avoid_avx512(true);
        eight(ticks)
    };
    let wide = || {
        set_avoid_avx512(false);
        eight(ticks)
    };
    let times = best(7, ticks, &[(4, &|| separate(ticks)), (4, &|| four(ticks)), (8, &narrow), (8, &wide)]);
    let [(one, a), (four, b), (pair, c), (full, d)] = times[..] else { unreachable!() };
    let close = |x: f64, y: f64| (x - y).abs() < 1e-6 * ticks as f64;
    assert!(close(a, b) && close(2.0 * a, c) && close(2.0 * a, d), "{name}: {a}, {b}, {c} and {d}");
    println!("| {name} | {one:.0} | {four:.0} | {pair:.0} | {full:.0} | {:.2}x |", four / full);
}

/// Best time per voice and output sample in ns, and the sum of the output, for plays of so many voices.
fn best(rounds: usize, ticks: usize, play: &[(usize, &dyn Fn() -> f64)]) -> Vec<(f64, f64)> {
    let mut best = vec![(f64::INFINITY, 0.0); play.len()];
    for _ in 0..rounds {
        for (best, (voices, play)) in best.iter_mut().zip(play) {
            let start = Instant::now();
            let sum = black_box(play());
            let time = start.elapsed().as_secs_f64() * 1e9 / (voices * ticks / 2) as f64;
            *best = (best.0.min(time), sum);
        }
    }
    best
}

fn main() {
    let ticks: usize = std::env::var("TICKS").ok().and_then(|v| v.parse().ok()).unwrap_or(48_000);
    let filter = V3Filter::new();
    println!("ns per voice and output sample, {}\n", cb_spmp_handover::simd::active_isa());
    println!("| voices | one by one | 4 together | 8 together, two vectors of 4 | 8 together, one vector | 8 against 4 |");
    println!("|---|---:|---:|---:|---:|---:|");
    for (name, deep_fm, wave) in [
        ("saw, FM", false, Wave::Saw),
        ("saw, deep through-zero FM", true, Wave::Saw),
        ("sine, FM", false, Wave::Sine),
        ("sine, deep through-zero FM", true, Wave::Sine),
        ("pulse, width modulated, FM", false, Wave::Pulse),
        ("triangle, symmetry modulated, FM", false, Wave::Triangle),
        ("saw, hard sync, FM", false, Wave::Sync),
        ("wave folder, drive 5, FM", false, Wave::Folder),
    ] {
        let (four, eight) = if deep_fm { (deep::<4>(), deep::<8>()) } else { (notes::<4>(), notes::<8>()) };
        report(name, ticks, [
            &|n| separate(&filter, &four, wave, n),
            &|n| group(&filter, &four, wave, n),
            &|n| group(&filter, &eight, wave, n),
        ]);
    }
    let pitches = [110.0, 164.81, 220.0, 329.63];
    report("4-operator FM stack (ODE)", ticks / 4, [
        &|n| separate_network(&filter, pitches.map(stack), &exact::Shape::Sine, n),
        &|n| group_network(&filter, &Stack::<4>(wide(pitches)), &Shape::Sine, n),
        &|n| group_network(&filter, &Stack::<8>(wide(pitches)), &Shape::Sine, n),
    ]);
    let depths = [2_000.0, 2_500.0, 3_000.0, 4_000.0];
    report("cross-FM pair of saws (ODE)", ticks / 4, [
        &|n| separate_network(&filter, depths.map(pair), &exact::Shape::Saw, n),
        &|n| group_network(&filter, &Pair::<4>(wide(depths)), &Shape::Saw, n),
        &|n| group_network(&filter, &Pair::<8>(wide(depths)), &Shape::Saw, n),
    ]);
}
