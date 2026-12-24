//! Four phases that follow frequency laws.

use super::events::value;
use super::project::part;
use super::tables::{Tables, tables};
use super::{Law, Piece, Reset, Span};
use crate::exact::COLLOCATION_STAGES;
use crate::lanes::{Group, Job, Lane, Simd, Width, run};

/// Four phases, each driven by its voice's frequency: [`exact::PhaseClock`](crate::exact::PhaseClock)
/// for four voices.
///
/// On every span the phase is the polynomial whose slope passes through the frequency at the seven
/// Gauss nodes, so its increment is a quadrature of order 14.
#[derive(Clone, Copy, Debug)]
pub struct Clock<const V: usize = 4> {
    /// The phases in cycles.
    pub phase: [f64; V],
    /// What rounding has taken from them so far (Kahan's sum).
    lost: [f64; V],
}

impl<const V: usize> Default for Clock<V> {
    fn default() -> Self {
        Self::new([0.0; V])
    }
}

impl<const V: usize> Clock<V> {
    /// Clocks that start at `phase` (cycles).
    #[must_use]
    pub fn new(phase: [f64; V]) -> Self {
        Self { phase, lost: [0.0; V] }
    }

    /// The phases over the tick `[start, start + 1]`, a piece for each span, into `pieces`, which is
    /// cleared first.
    pub fn tick<L: Law<V>>(&mut self, start: f64, spans: &[Span<V>], law: &L, pieces: &mut Vec<Piece<V>>)
    where
        Group: Width<V>,
    {
        pieces.clear();
        run(Tick { clock: self, start, spans, law, pieces });
    }

    /// Applies `resets` to the tick that [`tick`](Self::tick) has just made: a voice jumps to its new phase
    /// and goes on at the same speed.
    ///
    /// The pieces, cut at the resets, go into `out`, which is cleared first.
    pub fn reset(&mut self, pieces: &[Piece<V>], resets: &[Reset<V>], out: &mut Vec<Piece<V>>)
    where
        Group: Width<V>,
    {
        out.clear();
        run(Cut { clock: self, pieces, resets, out });
    }
}

struct Cut<'a, const V: usize> {
    clock: &'a mut Clock<V>,
    pieces: &'a [Piece<V>],
    resets: &'a [Reset<V>],
    out: &'a mut Vec<Piece<V>>,
}

impl<const V: usize> Job<V> for Cut<'_, V> {
    type Output = ();

    #[inline(always)]
    fn run<S: Simd<V>>(self) {
        let zero = S::splat(0.0);
        // what the resets so far have added to each voice's phase, and where that leaves it in the end
        let (mut offset, mut end) = (zero, zero);
        let mut taken = [0; V];
        for piece in self.pieces {
            let (start, length) = (S::new(piece.start), S::new(piece.length));
            let g = piece.lanes::<S>();
            let mut from = zero;
            loop {
                // each voice's next reset on this piece
                let (mut to, mut phase, mut any) = ([1.0; V], [f64::NAN; V], false);
                for v in 0..V {
                    let Some(reset) = self.resets.get(taken[v]) else { continue };
                    if piece.length[v] > 0.0 && reset.at[v] <= piece.start[v] + piece.length[v] {
                        to[v] = ((reset.at[v] - piece.start[v]) / piece.length[v]).clamp(0.0, 1.0);
                        phase[v] = reset.phase[v];
                        taken[v] += 1;
                        any = true;
                    }
                }
                let to = S::new(to).max(from);
                let size = to - from;
                let mut c = part(&g, from, size);
                c[0] = c[0] + offset;
                self.out.push(Piece::from_lanes(&c, from.mul_add(length, start), size * length));
                let there = value(&g, to);
                let phase = S::new(phase);
                offset = S::pick(phase.at_most(phase), phase - there, offset);
                end = S::pick(zero.below(length), there + offset, end);
                if !any {
                    break;
                }
                from = to;
            }
        }
        let end = (end - end.floor()).to_array();
        for v in 0..V {
            // the others have not moved
            if taken[v] > 0 {
                (self.clock.phase[v], self.clock.lost[v]) = (end[v], 0.0);
            }
        }
    }
}

struct Tick<'a, L, const V: usize> {
    clock: &'a mut Clock<V>,
    start: f64,
    spans: &'a [Span<V>],
    law: &'a L,
    pieces: &'a mut Vec<Piece<V>>,
}

impl<L: Law<V>, const V: usize> Job<V> for Tick<'_, L, V> {
    type Output = ();

    #[inline(always)]
    fn run<S: Simd<V>>(self) {
        let tables = tables();
        let (mut phase, mut lost) = (S::new(self.clock.phase), S::new(self.clock.lost));
        for span in self.spans {
            let (start, length) = (S::new(span.start), S::new(span.length));
            let mut slopes = [S::splat(0.0); COLLOCATION_STAGES];
            for (slope, node) in slopes.iter_mut().zip(&tables.nodes) {
                let time = S::splat(self.start) + start;
                *slope = self.law.frequency(length.mul_add(S::splat(*node), time));
            }
            let mut c = integral(tables, length, &slopes);
            c[0] = phase;
            (phase, lost) = advance(&c, length, phase, lost);
            self.pieces.push(Piece::from_lanes(&c, start, length));
        }
        self.clock.phase = (phase - phase.floor()).to_array();
        self.clock.lost = lost.to_array();
    }
}

/// The value at the end of a piece that starts at `from`, by a compensated sum. An empty piece changes
/// nothing, not even the rounding.
#[cfg_attr(optimised, inline(always))]
pub(super) fn advance<S: Lane>(c: &[S; 8], length: S, from: S, lost: S) -> (S, S) {
    let mut step = c[7];
    for k in (1..7).rev() {
        step = step + c[k];
    }
    let step = step - lost;
    let to = from + step;
    let some = S::splat(0.0).below(length);
    (S::pick(some, to, from), S::pick(some, (to - from) - step, lost))
}

/// Coefficients of `length · Σ_j slope_j ∫₀^s ℓ_j`, the first one 0.
///
/// The mean slope goes in exactly, because the integrals add up to `s`; the weights, which are badly
/// conditioned, see only what differs from it.
#[cfg_attr(optimised, inline(always))]
pub(super) fn integral<S: Lane>(tables: &Tables, length: S, slopes: &[S; COLLOCATION_STAGES]) -> [S; 8] {
    let mean = mean(slopes);
    let mut c = [S::splat(0.0); 8];
    c[1] = length * mean;
    for (slope, row) in slopes.iter().zip(&tables.integrals) {
        let rest = length * (*slope - mean);
        for k in 1..8 {
            c[k] = rest.mul_add(S::splat(row[k]), c[k]);
        }
    }
    c
}

#[cfg_attr(optimised, inline(always))]
fn mean<S: Lane>(x: &[S; COLLOCATION_STAGES]) -> S {
    let mut sum = x[0];
    for x in &x[1..] {
        sum = sum + *x;
    }
    // divided, not multiplied by 1/7: that would be a systematic error of the pitch
    sum / S::splat(COLLOCATION_STAGES as f64)
}

/// The polynomial of degree 6 that takes the values `y` at the Gauss nodes.
#[cfg_attr(optimised, inline(always))]
pub(super) fn through<S: Lane>(tables: &Tables, y: &[S; COLLOCATION_STAGES]) -> [S; 8] {
    let mean = mean(y);
    let mut c = [S::splat(0.0); 8];
    c[0] = mean;
    for (y, row) in y.iter().zip(&tables.integrals) {
        let rest = *y - mean;
        for k in 0..7 {
            // the slope of the integral
            c[k] = rest.mul_add(S::splat(row[k + 1] * (k + 1) as f64), c[k]);
        }
    }
    c
}
