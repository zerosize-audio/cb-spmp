//! Feedback networks: the four-voice solver against the solver for one voice.

use cb_spmp_handover::bank::{Coupled, Network, Piece, Shape, Span, project, spans};
use cb_spmp_handover::exact::{self, OdeOsc, PhasePoly};
use cb_spmp_handover::lanes::{Four, Simd};
use cb_spmp_handover::simd::sin_cycles;

const RATE: f64 = 96_000.0;

/// Four operators, D → C → B → A, with indices on a slow envelope.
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

/// Two operators that modulate each other.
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

/// An operator that modulates itself through a lag of `lag` ticks: phase and lagged signal.
struct Inertia {
    pitch: Four,
    index: Four,
    lag: Four,
}

impl Network<2> for Inertia {
    type Controls<S: Simd> = ();
    #[inline(always)]
    fn controls<S: Simd>(&self, _: S) {}
    #[inline(always)]
    fn slopes<S: Simd>(&self, (): &(), y: &[S; 2]) -> [S; 2] {
        let pitch = S::new(self.pitch);
        let drive = S::new(self.index) * pitch;
        [
            (pitch + y[1]) * S::splat(1.0 / RATE),
            drive.mul_add(y[0].sin_cycles(), S::splat(0.0) - y[1]) / S::new(self.lag),
        ]
    }
}

/// The largest difference between the phases of a group and of four separate voices, looked at all over each
/// tick, and between the moments of a sine on the first phase.
fn compare<const N: usize, W: Network<N>>(
    network: &W,
    one: impl Fn(usize, f64, &[f64; N]) -> [f64; N],
    phases: [bool; N],
    (parts, adaptive): (usize, bool),
    ticks: usize,
) -> (f64, f64, Coupled<N>) {
    let begin = |v: usize| -> [f64; N] {
        std::array::from_fn(|i| if phases[i] { 0.13 * (i + v) as f64 } else { 0.0 })
    };
    let mut group = Coupled::<N>::new(std::array::from_fn(|i| std::array::from_fn(|v| begin(v)[i])), phases);
    let mut voices: [OdeOsc<N>; 4] = std::array::from_fn(|v| OdeOsc::new(begin(v), phases));
    group.adaptive = adaptive;
    for voice in &mut voices {
        voice.adaptive = adaptive;
    }
    let (mut cuts, mut out) = (Vec::new(), Vec::new());
    let (mut off, mut heard) = (0.0_f64, 0.0_f64);
    for tick in 0..ticks {
        let breaks: [&[f64]; 4] = [
            if tick % 9 == 0 { &[0.4] } else { &[] },
            &[],
            if tick % 31 == 0 { &[1e-11, 0.7] } else { &[] },
            &[],
        ];
        spans(parts, breaks, &mut cuts);
        group.tick(tick as f64, &cuts, network, &mut out);
        let moments = project(out.iter().map(|p| &p[0]), &Shape::Sine);
        for v in 0..4 {
            let own = voices[v].tick(tick as f64, &exact::spans(parts, breaks[v]), &|t, y| one(v, t, y));
            let mine: Vec<[PhasePoly; N]> = out
                .iter()
                .filter(|p: &&[Piece; N]| p[0].length[v] > 0.0)
                .map(|p| std::array::from_fn(|i| p[i].voice(v).unwrap()))
                .collect();
            assert_eq!(own.len(), mine.len());
            for (a, b) in own.iter().zip(&mine) {
                for i in 0..N {
                    let scale = if phases[i] { 1.0 } else { 1.0 / RATE };
                    for s in 0..=6 {
                        let u = a[i].a + f64::from(s) / 6.0 / a[i].inv_l;
                        off = off.max((a[i].eval(u) - b[i].eval(u)).abs() * scale);
                    }
                }
            }
            let first: Vec<PhasePoly> = own.iter().map(|p| p[0]).collect();
            let (mu, _) = exact::project_tick(&first, &exact::Shape::Sine, &[]);
            for d in 0..exact::MOMENTS {
                heard = heard.max((mu[d] - moments[d][v]).abs());
            }
        }
    }
    (off, heard, group)
}

#[test]
fn an_fm_stack_matches() {
    let notes = [110.0, 164.8, 220.0, 440.0];
    let (off, heard, group) = compare(
        &Stack(notes),
        |v, t, y| {
            let (f, e) = (notes[v] / RATE, 0.5 + 0.5 * sin_cycles(1.3 / RATE * t));
            [
                f + 18.0 * f * e * sin_cycles(y[1]),
                2.0 * f + 10.0 * f * e * sin_cycles(y[2]),
                3.51 * f + 6.0 * f * e * sin_cycles(y[3]),
                5.015 * f,
            ]
        },
        [true; 4],
        (2, true),
        4000,
    );
    println!("stack: phases {off:.1e}, moments {heard:.1e}, level {:?}", group.level());
    assert!(off < 1e-11 && heard < 1e-11, "{off:e} {heard:e}");
    assert_eq!(group.recoveries, [0; 4]);
}

/// This pair amplifies every difference, so it gets few ticks and a wide limit.
#[test]
fn a_cross_modulated_pair_matches() {
    let depths = [400.0, 3_000.0, 9_000.0, 16_000.0];
    let (off, heard, group) = compare(
        &Pair(depths),
        |v, _, y| {
            let d = depths[v] / RATE;
            [523.25 / RATE + d * sin_cycles(y[1]), 783.99 / RATE + 0.85 * d * sin_cycles(y[0])]
        },
        [true; 2],
        (2, true),
        1500,
    );
    println!("pair: phases {off:.1e}, moments {heard:.1e}, level {:?}", group.level());
    assert!(off < 1e-10 && heard < 1e-9, "{off:e} {heard:e}");
    assert_eq!(group.recoveries, [0; 4]);
    // only the deep ones are worth splitting
    assert!(group.level()[0] == 0 && group.level()[3] >= 1, "{:?}", group.level());
}

/// A lag far below a tick is stiff: iterating cannot solve it, Newton's method does. The voices start out of
/// balance, which such a lag settles faster than a tick can show, so both solvers get the same pieces here.
#[test]
fn a_stiff_voice_gets_newtons_method() {
    let law = Inertia { pitch: [220.0; 4], index: [6.0, 3.0, 6.0, 6.0], lag: [2.5, 40.0, 0.004, 0.05] };
    let (off, heard, group) = compare(
        &law,
        |v, _, y| {
            [
                (law.pitch[v] + y[1]) / RATE,
                (law.index[v] * law.pitch[v] * sin_cycles(y[0]) - y[1]) / law.lag[v],
            ]
        },
        [true, false],
        (1, false),
        1500,
    );
    println!("self-FM: phases {off:.1e}, moments {heard:.1e}, level {:?}", group.level());
    assert!(off < 1e-9 && heard < 1e-9, "{off:e} {heard:e}");
    assert_eq!(group.recoveries, [0; 4]);
}

/// A voice sounds the same with its neighbours silent as in a group, to the last bit.
#[test]
fn a_voice_does_not_hear_its_neighbours() {
    let depths = [400.0, 3_000.0, 9_000.0, 16_000.0];
    let play = |depths: Four, busy: &dyn Fn(usize) -> bool| {
        let mut group = Coupled::<2>::new([[0.1; 4], [0.6; 4]], [true; 2]);
        let (mut cuts, mut out, mut all) = (Vec::new(), Vec::new(), Vec::new());
        for tick in 0..1200 {
            let breaks: [&[f64]; 4] =
                std::array::from_fn(|v| if busy(v) && tick % (7 + v) == 0 { &[0.37][..] } else { &[] });
            spans(1, breaks, &mut cuts);
            group.tick(tick as f64, &cuts, &Pair(depths), &mut out);
            all.push(project(out.iter().map(|p| &p[0]), &Shape::Sine));
        }
        all
    };
    let together = play(depths, &|_| true);
    for v in 0..4 {
        let only = std::array::from_fn(|i| if i == v { depths[i] } else { 0.0 });
        let alone = play(only, &|i| i == v);
        for (tick, (a, b)) in together.iter().zip(&alone).enumerate() {
            for d in 0..exact::MOMENTS {
                assert!(
                    a[d][v] == b[d][v],
                    "voice {v}, tick {tick}, moment {d}: {} and {}",
                    a[d][v],
                    b[d][v]
                );
            }
        }
    }
}

/// A network that gives no number for one voice for a while: that voice holds its state and comes back; the
/// others do not notice.
#[test]
fn a_failing_voice_recovers_alone() {
    struct Broken;
    impl Network<1> for Broken {
        type Controls<S: Simd> = S;
        #[inline(always)]
        fn controls<S: Simd>(&self, time: S) -> S {
            let bad = S::both(S::splat(10.0).at_most(time), time.below(S::splat(13.0)));
            S::pick(bad, S::new([0.0, f64::NAN, 0.0, 0.0]), S::splat(0.0))
        }
        #[inline(always)]
        fn slopes<S: Simd>(&self, bad: &S, y: &[S; 1]) -> [S; 1] {
            [y[0].sin_cycles().mul_add(S::splat(0.01), S::splat(0.02)) + *bad]
        }
    }
    let mut group = Coupled::<1>::new([[0.0; 4]], [true]);
    let mut out = Vec::new();
    for tick in 0..40 {
        let before = group.state[0];
        group.tick(f64::from(tick), &[Span::TICK], &Broken, &mut out);
        let after = group.state[0];
        assert!(after.iter().all(|y| y.is_finite()));
        assert!((after[0] - after[2]).abs() == 0.0 && (after[0] - before[0]).abs() > 0.001);
        assert_eq!(after[1] == before[1], (10..13).contains(&tick), "tick {tick}");
    }
    assert_eq!(group.recoveries, [0, 6, 0, 0]);
}
