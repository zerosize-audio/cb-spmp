//! A group against its voices one by one: every voice of a group of four or eight gives the samples of
//! the single-voice engine, on every kind of vector that the machine has.
use cb_spmp_handover::TzSyncMode;
use cb_spmp_handover::bank::{Clock, Control, Coupled, Law, Network, Shape, Span, Stream, project, resets, spans};
use cb_spmp_handover::exact::{self, OdeOsc, PhaseClock, PhasePoly, V3Filter, V3Stream};
use cb_spmp_handover::lanes::{Group, Simd, Width, set_avoid_avx512};
use cb_spmp_handover::simd::{set_force_scalar, sin_cycles};

const RATE: f64 = 96_000.0;

fn each<const V: usize>(f: impl Fn(usize) -> f64) -> [f64; V] {
    std::array::from_fn(f)
}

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
    fn voice(&self, v: usize) -> impl Fn(f64) -> f64 + use<V> {
        let (pitch, modulator, depth) = (self.pitch[v] / RATE, self.modulator[v] / RATE, self.depth[v] / RATE);
        move |time| pitch + depth * sin_cycles(modulator * time)
    }
}

struct Lfo;

impl<const V: usize> Law<V> for Lfo {
    #[inline(always)]
    fn frequency<S: Simd<V>>(&self, time: S) -> S {
        let hz = S::new(each(|v| 0.7 + 1.3 * v as f64));
        (hz * S::splat(1.0 / RATE) * time).sin_cycles().mul_add(S::splat(0.4), S::splat(0.5))
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Wave {
    Saw,
    Sine,
    Triangle,
    Pulse,
    Sync,
    Folder,
}

/// Every voice has its own pitch, modulator and depth, some of them through zero.
fn law<const V: usize>() -> Fm<V> {
    Fm {
        pitch: each(|v| 180.0 + 97.3 * v as f64),
        modulator: each(|v| 311.0 + 173.9 * v as f64),
        depth: each(|v| 400.0 + 1_900.0 * v as f64),
    }
}

fn leading<const V: usize>() -> Fm<V> {
    Fm { pitch: each(|v| 90.0 + 31.7 * v as f64), modulator: [55.0; V], depth: each(|v| 60.0 + 20.0 * v as f64) }
}

fn group<const V: usize>(filter: &V3Filter, wave: Wave, ticks: usize) -> Vec<[f64; V]>
where
    Group: Width<V>,
{
    let (law, leader_law) = (law::<V>(), leading::<V>());
    let (mut clock, mut lead, mut stream) = (Clock::<V>::default(), Clock::<V>::default(), Stream::<V>::default());
    let (mut pieces, mut leader, mut hits, mut cut) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut out = Vec::new();
    for tick in 0..ticks {
        let start = tick as f64;
        clock.tick(start, &[Span::TICK], &law, &mut pieces);
        if wave == Wave::Sync {
            lead.tick(start, &[Span::TICK], &leader_law, &mut leader);
            resets(&leader, [0.0; V], TzSyncMode::Bidirectional, &mut hits);
            if !hits.is_empty() {
                clock.reset(&pieces, &hits, &mut cut);
                std::mem::swap(&mut pieces, &mut cut);
            }
        }
        let shape: Shape<V> = match wave {
            Wave::Saw | Wave::Sync => Shape::Saw,
            Wave::Sine => Shape::Sine,
            Wave::Pulse => {
                Shape::Pulse { duty: Control::follow(start, &Lfo), level: Control::constant([1.0; V]), balanced: true }
            }
            Wave::Triangle => Shape::Triangle { symmetry: Control::follow(start, &Lfo) },
            Wave::Folder => Shape::Folder { drive: [[5.0; V]; 2], bias: [0.18; V] },
        };
        out.extend(stream.push(filter, &project(&pieces, &shape)));
    }
    out
}

fn one(filter: &V3Filter, wave: Wave, v: usize, ticks: usize) -> Vec<f64> {
    let (law, leader_fm) = (law::<8>(), leading::<8>());
    let (own, leader_law) = (law.voice(v), leader_fm.voice(v));
    let hz = (0.7 + 1.3 * v as f64) / RATE;
    let lfo = move |time: f64| 0.5 + 0.4 * sin_cycles(hz * time);
    let (mut clock, mut lead, mut stream) = (PhaseClock::default(), PhaseClock::default(), V3Stream::default());
    let (mut pieces, mut leader, mut hits) = (Vec::new(), Vec::new(), Vec::new());
    let mut out = Vec::new();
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
            Wave::Folder => exact::Shape::Folder { drive0: 5.0, drive1: 5.0, bias: 0.18 },
        };
        hits.clear();
        if wave == Wave::Sync {
            lead.pieces_into(start, &[(0.0, 1.0)], &leader_law, &mut leader);
            exact::sync_events(&leader, 0.0, TzSyncMode::Bidirectional, &mut hits);
        }
        let (moments, end) = exact::project_tick(&pieces, &shape, &hits);
        clock.phi = end - end.floor();
        out.extend(stream.push(filter, &moments));
    }
    out
}

fn waveforms<const V: usize>(vectors: &str)
where
    Group: Width<V>,
{
    let filter = V3Filter::new();
    let ticks = 6_000;
    for wave in [Wave::Saw, Wave::Sine, Wave::Triangle, Wave::Pulse, Wave::Sync, Wave::Folder] {
        let together = group::<V>(&filter, wave, ticks);
        let mut worst = 0.0_f64;
        for v in 0..V {
            let alone = one(&filter, wave, v, ticks);
            assert_eq!(alone.len(), together.len());
            for (a, b) in alone.iter().zip(&together) {
                worst = worst.max((a - b[v]).abs());
            }
        }
        println!("{V} voices, {vectors}, {wave:?}: worst difference {worst:.1e}");
        assert!(worst < 1e-9, "{V} voices, {vectors}, {wave:?}: {worst:e}");
    }
}

/// Two saws that modulate each other's frequency, a depth for each voice.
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

fn network<const V: usize>(vectors: &str)
where
    Group: Width<V>,
{
    let filter = V3Filter::new();
    let ticks = 3_000;
    let depths: [f64; V] = each(|v| 500.0 + 450.0 * v as f64);
    let (mut group, mut stream) = (Coupled::<2, V>::new([[0.0; V]; 2], [true; 2]), Stream::<V>::default());
    let (mut halves, mut pieces) = (Vec::new(), Vec::new());
    spans(2, [&[]; V], &mut halves);
    let mut together = Vec::new();
    for tick in 0..ticks {
        group.tick(tick as f64, &halves, &Pair(depths), &mut pieces);
        together.extend(stream.push(&filter, &project(pieces.iter().map(|p| &p[0]), &Shape::Saw)));
    }
    let mut worst = 0.0_f64;
    for v in 0..V {
        let depth = depths[v] / RATE;
        let f = move |_: f64, y: &[f64; 2]| [523.25 / RATE + depth * sin_cycles(y[1]), 783.99 / RATE + 0.85 * depth * sin_cycles(y[0])];
        let (mut solver, mut stream) = (OdeOsc::<2>::new([0.0; 2], [true; 2]), V3Stream::default());
        let sp = exact::spans(2, &[]);
        let (mut pieces, mut first, mut n) = (Vec::new(), Vec::new(), 0);
        for tick in 0..ticks {
            solver.tick_into(tick as f64, &sp, &f, &mut pieces);
            first.clear();
            first.extend(pieces.iter().map(|p| p[0]));
            if let Some(x) = stream.push(&filter, &exact::project_tick(&first, &exact::Shape::Saw, &[]).0) {
                worst = worst.max((x - together[n][v]).abs());
                n += 1;
            }
        }
    }
    println!("{V} voices, {vectors}, cross-FM pair: worst difference {worst:.1e}");
    assert!(worst < 1e-8, "{V} voices, {vectors}: {worst:e}");
}

/// One test, because the choice of vectors is one setting for the whole process.
#[test]
fn every_voice_of_a_group_is_its_own_voice() {
    for (vectors, narrow, plain) in
        [("best vectors", false, false), ("vectors of four", true, false), ("plain Rust", false, true)]
    {
        set_avoid_avx512(narrow);
        set_force_scalar(plain);
        waveforms::<4>(vectors);
        waveforms::<8>(vectors);
        network::<4>(vectors);
        network::<8>(vectors);
    }
    set_avoid_avx512(false);
    set_force_scalar(false);
}
