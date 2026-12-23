//! The four-voice engine against moments from 40-digit arithmetic (`scripts/reference_moments.py`).

use cb_spmp_handover::bank::{Control, Piece, Shape, project};
use cb_spmp_handover::exact::{self, PhasePoly};
use cb_spmp_handover::lanes::Four;
use cb_spmp_handover::simd::set_force_scalar;

#[allow(clippy::excessive_precision, clippy::unreadable_literal)]
#[path = "truth/reference_moments.rs"]
mod reference_moments;
use reference_moments::{BIAS, DRIVE, DUTY, LEVEL, MOMENTS, PHASES, PLACES, STEADY};

const NAMES: [&str; 7] = ["saw", "sine", "pulse", "square", "triangle", "steady triangle", "folder"];

/// The four voices from `first` on.
fn four<T: Copy>(all: &[T; 8], first: usize) -> [T; 4] {
    std::array::from_fn(|v| all[first + v])
}

fn ramp(ends: &[[f64; 2]; 8], first: usize) -> [Four; 2] {
    let ends = four(ends, first);
    [ends.map(|e| e[0]), ends.map(|e| e[1])]
}

/// The only test in this file, because it switches the vector code off for the whole process.
#[test]
fn moments_are_exact_to_rounding() {
    for portable in [false, true] {
        set_force_scalar(portable);
        println!("{}", if portable { "portable code" } else { "vector code" });
        check();
    }
}

fn check() {
    let (mut worst, mut worst_of_one) = ([0.0_f64; 7], [0.0_f64; 7]);
    for first in [0, 4] {
        let (phases, places) = (four(&PHASES, first), four(&PLACES, first));
        let piece = Piece {
            c: std::array::from_fn(|k| phases.map(|c| c[k])),
            start: places.map(|p| p[0]),
            length: places.map(|p| p[1]),
        };
        let [duty, level, drive] = [&DUTY, &LEVEL, &DRIVE].map(|c| ramp(c, first));
        let steady = Control::constant(four(&STEADY, first));
        let moving = Control::ramp(duty[0], duty[1]);
        let shapes = [
            Shape::Saw,
            Shape::Sine,
            Shape::Pulse { duty: moving, level: Control::ramp(level[0], level[1]), balanced: true },
            Shape::Pulse { duty: steady, level: Control::constant([1.0; 4]), balanced: false },
            Shape::Triangle { symmetry: moving },
            Shape::Triangle { symmetry: steady },
            Shape::Folder { drive, bias: four(&BIAS, first) },
        ];
        for (i, shape) in shapes.iter().enumerate() {
            let moments = project([&piece], shape);
            for v in 0..4 {
                let line = |[a, b]: [f64; 2]| PhasePoly::unit([a, b - a, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
                let still = |x: f64| line([x, x]);
                let at = first + v;
                let one = match i {
                    0 => exact::Shape::Saw,
                    1 => exact::Shape::Sine,
                    2 => {
                        exact::Shape::Pulse { duty: line(DUTY[at]), pam: line(LEVEL[at]), dc_balanced: true }
                    }
                    3 => exact::Shape::Pulse { duty: still(STEADY[at]), pam: still(1.0), dc_balanced: false },
                    4 => exact::Shape::Triangle { sym: line(DUTY[at]) },
                    5 => exact::Shape::Triangle { sym: still(STEADY[at]) },
                    _ => exact::Shape::Folder { drive0: DRIVE[at][0], drive1: DRIVE[at][1], bias: BIAS[at] },
                };
                let (own, _) = exact::project_tick(&[piece.voice(v).unwrap()], &one, &[]);
                let (mut off, mut off_of_one) = (0.0_f64, 0.0_f64);
                for d in 0..exact::MOMENTS {
                    off = off.max((moments[d][v] - MOMENTS[at][i][d]).abs());
                    off_of_one = off_of_one.max((own[d] - MOMENTS[at][i][d]).abs());
                }
                worst[i] = worst[i].max(off);
                worst_of_one[i] = worst_of_one[i].max(off_of_one);
            }
        }
    }
    for i in 0..7 {
        println!("{:16} four voices {:.1e}, engine for one {:.1e}", NAMES[i], worst[i], worst_of_one[i]);
    }
    assert!(worst.iter().all(|x| *x < 3e-15), "{worst:?}");
}
