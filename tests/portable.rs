//! The portable code gives what the vector code gives, through every stage of the four-voice engine.

use cb_spmp_handover::TzSyncMode;
use cb_spmp_handover::bank::{Clock, Coupled, Each, Network, Shape, Stream, project, resets, spans};
use cb_spmp_handover::exact::V3Filter;
use cb_spmp_handover::lanes::{Four, Simd};
use cb_spmp_handover::simd::set_force_scalar;

/// A pair of operators in feedback.
struct Pair;

impl Network<2> for Pair {
    type Controls<S: Simd> = ();
    #[inline(always)]
    fn controls<S: Simd>(&self, _: S) {}
    #[inline(always)]
    fn slopes<S: Simd>(&self, (): &(), y: &[S; 2]) -> [S; 2] {
        let depth = S::new([0.002, 0.01, 0.03, 0.05]);
        [
            depth.mul_add(y[1].sin_cycles(), S::splat(0.0055)),
            depth.mul_add(y[0].sin_cycles(), S::splat(0.0081)),
        ]
    }
}

fn play() -> Vec<Four> {
    let filter = V3Filter::new();
    let (mut clock, mut lead, mut stream) = (Clock::default(), Clock::default(), Stream::default());
    let mut pair = Coupled::<2>::new([[0.0; 4]; 2], [true; 2]);
    let (mut cuts, mut pieces, mut leader, mut hits, mut reset, mut both) =
        (vec![], vec![], vec![], vec![], vec![], vec![]);
    let law = Each(|v, t: f64| 0.02 + 0.1 * (0.1 * t * (v + 1) as f64).sin());
    let leader_law = Each(|v, _| 0.011 * (v + 1) as f64);
    let mut out = Vec::new();
    for tick in 0..600 {
        spans(1 + tick % 2, [&[0.3], &[], &[0.9, 0.2], &[]], &mut cuts);
        clock.tick(tick as f64, &cuts, &law, &mut pieces);
        lead.tick(tick as f64, &cuts, &leader_law, &mut leader);
        resets(&leader, [0.0; 4], TzSyncMode::Bidirectional, &mut hits);
        clock.reset(&pieces, &hits, &mut reset);
        pair.tick(tick as f64, &cuts, &Pair, &mut both);
        let saw = project(&reset, &Shape::Saw);
        let sine = project(both.iter().map(|p| &p[1]), &Shape::Sine);
        let sum = std::array::from_fn(|d| std::array::from_fn(|v| saw[d][v] + sine[d][v]));
        out.extend(stream.push(&filter, &sum));
    }
    out
}

/// The only test in this file, because it switches the vector code off for the whole process.
#[test]
fn portable_code_gives_the_same_sound() {
    let vectors = play();
    set_force_scalar(true);
    let portable = play();
    set_force_scalar(false);
    let mut worst = 0.0_f64;
    for (a, b) in vectors.iter().zip(&portable) {
        for v in 0..4 {
            worst = worst.max((a[v] - b[v]).abs());
        }
    }
    println!("vectors against portable: {worst:.1e}");
    assert!(worst < 1e-11, "{worst:e}");
}
