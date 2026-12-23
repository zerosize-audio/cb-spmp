//! The four-voice engine against the engine for one voice.

use cb_spmp_handover::TzSyncMode;
use cb_spmp_handover::bank::{
    Clock, Control, Each, Law, Moments, Piece, Reset, Shape, Span, Stream, project, resets, spans,
};
use cb_spmp_handover::exact::{self, PhaseClock, PhasePoly, V3Filter, V3Stream};
use cb_spmp_handover::lanes::{Four, Simd};
use std::f64::consts::TAU;

/// 2x ticks per second.
const RATE: f64 = 96_000.0;

/// Through-zero FM with a second modulator on the first; everything in Hz.
#[derive(Clone, Copy)]
struct Fm {
    pitch: Four,
    modulator: Four,
    depth: Four,
    wobble: Four,
}

impl Law for Fm {
    #[inline(always)]
    fn frequency<S: Simd>(&self, time: S) -> S {
        let time = time * S::splat(1.0 / RATE);
        let wobble = (S::new(self.wobble) * time).sin_cycles();
        let wave = S::new(self.modulator).mul_add(time, wobble * S::splat(0.3)).sin_cycles();
        S::new(self.depth).mul_add(wave, S::new(self.pitch)) * S::splat(1.0 / RATE)
    }
}

impl Fm {
    fn voice(&self, v: usize, time: f64) -> f64 {
        let time = time * (1.0 / RATE);
        let wobble = (TAU * self.wobble[v] * time).sin();
        let wave = (TAU * (self.modulator[v] * time + 0.3 * wobble)).sin();
        (self.pitch[v] + self.depth[v] * wave) / RATE
    }

    /// Only one voice, the others silent at 0 Hz.
    fn alone(&self, v: usize) -> Self {
        let only = |x: Four| std::array::from_fn(|i| if i == v { x[i] } else { 0.0 });
        Self {
            pitch: only(self.pitch),
            modulator: only(self.modulator),
            depth: only(self.depth),
            wobble: only(self.wobble),
        }
    }
}

const LAW: Fm = Fm {
    pitch: [911.3, 55.0, 3_520.0, 220.0],
    modulator: [2_741.9, 97.0, 6_180.3, 440.7],
    depth: [18_000.0, 400.0, 30_000.0, 0.0],
    wobble: [3.1, 5.3, 211.0, 0.0],
};

const LEADER: Fm = Fm {
    pitch: [483.1, 1_500.0, 220.0, 9_000.0],
    modulator: [613.0, 3.1, 50.0, 7_000.0],
    depth: [2_400.0, 4_000.0, 0.0, 15_000.0],
    wobble: [0.0, 0.0, 0.0, 17.0],
};

fn duty(v: usize, time: f64) -> f64 {
    0.5 + [0.45, 0.2, 0.3, 0.0][v] * (TAU * [610.0, 3.0, 4_000.0, 0.0][v] * time / RATE).sin()
}

fn level(v: usize, time: f64) -> f64 {
    1.0 + [0.3, 0.0, 0.5, 0.0][v] * (TAU * 140.0 * time / RATE).sin()
}

fn shapes(tick: f64) -> [(&'static str, Shape, [exact::Shape; 4]); 7] {
    let control = |f: fn(usize, f64) -> f64| Control::follow(tick, &Each(f));
    let one = |f: fn(usize, f64) -> f64, v: usize| PhasePoly::interp(&|u| f(v, tick + u), 0.0, 1.0);
    let (d, l) = (control(duty), control(level));
    let drive = [[1.0, 3.0, 9.5, 4.0], [1.1, 3.0, 9.4, 4.5]];
    let bias = [0.18, 0.0, -0.3, 0.1];
    [
        ("saw", Shape::Saw, [exact::Shape::Saw; 4]),
        ("sine", Shape::Sine, [exact::Shape::Sine; 4]),
        (
            "triangle",
            Shape::Triangle { symmetry: d },
            std::array::from_fn(|v| exact::Shape::Triangle { sym: one(duty, v) }),
        ),
        (
            "pulse",
            Shape::Pulse { duty: d, level: l, balanced: true },
            std::array::from_fn(|v| exact::Shape::Pulse {
                duty: one(duty, v),
                pam: one(level, v),
                dc_balanced: true,
            }),
        ),
        (
            "square",
            Shape::Pulse {
                duty: Control::constant([0.5; 4]),
                level: Control::constant([1.0; 4]),
                balanced: false,
            },
            [exact::Shape::Pulse {
                duty: PhasePoly::unit([0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
                pam: PhasePoly::unit([1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
                dc_balanced: false,
            }; 4],
        ),
        (
            "steady triangle",
            Shape::Triangle { symmetry: Control::constant([0.5, 0.08, 0.7, 0.3]) },
            [0.5, 0.08, 0.7, 0.3].map(|s| exact::Shape::Triangle {
                sym: PhasePoly::unit([s, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            }),
        ),
        (
            "folder",
            Shape::Folder { drive, bias },
            std::array::from_fn(|v| exact::Shape::Folder {
                drive0: drive[0][v],
                drive1: drive[1][v],
                bias: bias[v],
            }),
        ),
    ]
}

/// The pieces of one voice's phase over a tick, and its resets.
type Alone = (Vec<PhasePoly>, Vec<(f64, f64)>);

/// The largest difference of any moment.
fn apart(group: &Moments, voices: &[exact::Moments; 4]) -> f64 {
    let mut worst = 0.0_f64;
    for v in 0..4 {
        for d in 0..exact::MOMENTS {
            worst = worst.max((group[d][v] - voices[v][d]).abs());
        }
    }
    worst
}

/// Breakpoints of each voice in a tick: some have several, some none, one beside the tick's start.
fn breaks(tick: usize) -> [Vec<f64>; 4] {
    [
        if tick.is_multiple_of(7) { vec![0.31] } else { vec![] },
        if tick.is_multiple_of(5) { vec![0.8, 0.2, 1.7] } else { vec![] },
        if tick.is_multiple_of(11) { vec![3e-9] } else { vec![] },
        vec![],
    ]
}

/// Every waveform, under deep through-zero FM, with breakpoints and hard sync: the moments of four voices
/// together are those of four separate ones.
#[test]
fn moments_match_the_engine_for_one_voice() {
    for parts in [1, 2] {
        for sync in [false, true] {
            let mut worst = [0.0_f64; 7];
            let (mut clock, mut lead) = (Clock::default(), Clock::default());
            let mut clocks = [PhaseClock::default(); 4];
            let mut phase_off = 0.0_f64;
            let (mut group, mut pieces, mut cut, mut leader, mut hits) =
                (vec![], vec![], vec![], vec![], vec![]);
            for tick in 0..1500 {
                let start = tick as f64;
                let breaks = breaks(tick);
                spans(parts, [&breaks[0], &breaks[1], &breaks[2], &breaks[3]], &mut group);
                clock.tick(start, &group, &LAW, &mut pieces);
                let whole = pieces.clone();
                if sync {
                    lead.tick(start, &group, &LEADER, &mut leader);
                    resets(&leader, [0.0, 0.25, 0.5, 0.0], TzSyncMode::Bidirectional, &mut hits);
                    clock.reset(&pieces, &hits, &mut cut);
                    std::mem::swap(&mut pieces, &mut cut);
                }
                // each voice's pieces and resets
                let mut alone: [Alone; 4] = Default::default();
                for (v, (own, sync_at)) in alone.iter_mut().enumerate() {
                    let spans = exact::spans(parts, &breaks[v]);
                    *own = clocks[v].pieces(start, &spans, &|t| LAW.voice(v, t));
                    let one = |pieces: &[Piece]| pieces.iter().filter_map(|p| p.voice(v)).collect::<Vec<_>>();
                    // the phases agree; from here on both engines get the same ones
                    for (a, b) in own.iter().zip(&one(&whole)) {
                        assert_eq!((a.a, a.inv_l), (b.a, b.inv_l));
                        for i in 0..=8 {
                            let u = a.a + f64::from(i) / 8.0 / a.inv_l;
                            phase_off = phase_off.max((a.eval(u) - b.eval(u)).abs());
                        }
                    }
                    *own = one(&whole);
                    if sync {
                        exact::sync_events(
                            &one(&leader),
                            [0.0, 0.25, 0.5, 0.0][v],
                            TzSyncMode::Bidirectional,
                            sync_at,
                        );
                    }
                }
                let mut ends = [0.0; 4];
                for (i, (_, shape, each)) in shapes(start).iter().enumerate() {
                    if i == 6 && tick > 300 {
                        continue; // the folder for one voice is slow
                    }
                    let mu = project(&pieces, shape);
                    let voices = std::array::from_fn(|v| {
                        let (mu, end) = exact::project_tick(&alone[v].0, &each[v], &alone[v].1);
                        ends[v] = end;
                        mu
                    });
                    let off = apart(&mu, &voices);
                    worst[i] = worst[i].max(off);
                }
                for v in 0..4 {
                    if sync {
                        let off = clock.phase[v] - ends[v];
                        phase_off = phase_off.max((off - off.round()).abs());
                    }
                    clocks[v].phi = clock.phase[v];
                }
            }
            println!(
                "{parts} parts, sync {sync}: phases {phase_off:.1e}, moments {}",
                worst.map(|x| format!("{x:.1e} ")).concat()
            );
            assert!(phase_off < 1e-12, "{phase_off:e}");
            // the engine for one voice gives the folder's cells fewer nodes than they need
            // (`tests/truth.rs` says which of the two is right)
            assert!(worst[6] < 1e-7, "{parts} parts, sync {sync}: {worst:?}");
            assert!(worst[..6].iter().all(|x| *x < 1e-11), "{parts} parts, sync {sync}: {worst:?}");
        }
    }
}

/// The filter gives what the filter for one voice gives.
#[test]
fn stream_matches_the_filter_for_one_voice() {
    let filter = V3Filter::new();
    let mut stream = Stream::default();
    let mut streams: [V3Stream; 4] = std::array::from_fn(|_| V3Stream::default());
    let mut seed = 0x9e37_79b9_u64;
    let mut random = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 11) as f64 / (1u64 << 53) as f64 - 0.5
    };
    let mut worst = 0.0_f64;
    for tick in 0..3000 {
        // every third tick has only the lower half of the moments, as one without an event
        let used = if tick % 3 == 0 { 8 } else { 16 };
        let mu: Moments =
            std::array::from_fn(|d| std::array::from_fn(|_| if d < used { random() } else { 0.0 }));
        let group = stream.push(&filter, &mu);
        for (v, stream) in streams.iter_mut().enumerate() {
            let own = stream.push(&filter, &mu.map(|mu| mu[v]));
            assert_eq!(own.is_some(), group.is_some());
            if let (Some(own), Some(group)) = (own, group) {
                worst = worst.max((own - group[v]).abs());
            }
        }
    }
    println!("filter: {worst:.1e}");
    assert!(worst < 2e-14, "{worst:e}");
}

/// A voice sounds the same with idle lanes beside it as in a group, to the last bit.
#[test]
fn a_voice_does_not_hear_its_neighbours() {
    let filter = V3Filter::new();
    let play = |law: &Fm, leader: &Fm, own: Option<usize>, shape: usize| {
        let (mut clock, mut lead, mut stream) = (Clock::default(), Clock::default(), Stream::default());
        let (mut group, mut pieces, mut cut, mut leader_pieces, mut hits) =
            (vec![], vec![], vec![], vec![], vec![]);
        let mut out = Vec::new();
        for tick in 0..2000 {
            let mut breaks = breaks(tick);
            if let Some(own) = own {
                for (v, breaks) in breaks.iter_mut().enumerate() {
                    if v != own {
                        breaks.clear();
                    }
                }
            }
            spans(1, [&breaks[0], &breaks[1], &breaks[2], &breaks[3]], &mut group);
            clock.tick(tick as f64, &group, law, &mut pieces);
            lead.tick(tick as f64, &group, leader, &mut leader_pieces);
            resets(&leader_pieces, [0.0; 4], TzSyncMode::RisingEdgeOnly, &mut hits);
            if !hits.is_empty() {
                clock.reset(&pieces, &hits, &mut cut);
                std::mem::swap(&mut pieces, &mut cut);
            }
            let mu = project(&pieces, &shapes(tick as f64)[shape].1);
            out.extend(stream.push(&filter, &mu));
        }
        out
    };
    for shape in 0..7 {
        let together = play(&LAW, &LEADER, None, shape);
        for v in 0..4 {
            let alone = play(&LAW.alone(v), &LEADER.alone(v), Some(v), shape);
            for (n, (a, b)) in together.iter().zip(&alone).enumerate() {
                assert!(a[v] == b[v], "shape {shape}, voice {v}, sample {n}: {} and {}", a[v], b[v]);
            }
        }
    }
}

/// Each voice gets its own spans, and nothing is lost between them.
#[test]
fn spans_cover_every_voices_tick() {
    let mut out = Vec::new();
    spans(2, [&[0.3, 0.1], &[], &[0.5, 1e-13, -4.0], &[2.0]], &mut out);
    let voice = |v: usize| -> Vec<(f64, f64)> {
        out.iter().filter(|s: &&Span| s.length[v] > 0.0).map(|s| (s.start[v], s.length[v])).collect()
    };
    assert_eq!(voice(0).len(), 4);
    assert_eq!(voice(1), [(0.0, 0.5), (0.5, 0.5)]);
    assert_eq!(voice(2), [(0.0, 0.5), (0.5, 0.5)]);
    for v in 0..4 {
        let mut at = 0.0;
        for (start, length) in voice(v) {
            assert_eq!(start, at);
            at = start + length;
        }
        assert_eq!(at, 1.0);
    }
}

/// A leader that wraps exactly on a tick's end resets there, once.
#[test]
fn a_wrap_on_the_tick_boundary_counts_once() {
    let mut lead = Clock::default();
    let (mut pieces, mut hits) = (Vec::<Piece>::new(), Vec::<Reset>::new());
    let mut count = [0; 4];
    for tick in 0..1000 {
        // exact binary frequencies: every wrap falls on a boundary
        lead.tick(f64::from(tick), &[Span::TICK], &Each(|v, _| [0.25, -0.25, 0.125, 1.0][v]), &mut pieces);
        resets(&pieces, [0.0; 4], TzSyncMode::Bidirectional, &mut hits);
        for hit in &hits {
            for v in 0..4 {
                count[v] += usize::from(hit.at[v] <= 1.0);
            }
        }
    }
    assert_eq!(count, [250, 250, 125, 1000]);
}
