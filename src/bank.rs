//! Four voices at a time, a voice in every SIMD lane.
//!
//! This is the engine of [`crate::exact`] for polyphony. It computes the same numbers, for four voices
//! at once, and costs a fraction per voice: phases, events, moments, feedback networks and the output
//! filter all run with every lane in use.
//!
//! | one voice ([`crate::exact`]) | four voices |
//! |---|---|
//! | `PhasePoly` | [`Piece`] |
//! | a closure `Fn(f64) -> f64` | a [`Law`] |
//! | `spans_into` | [`spans`] |
//! | `PhaseClock` | [`Clock`] |
//! | `OdeOsc` | [`Coupled`], which solves a [`Network`] |
//! | `sync_events`, and the `sync` argument of `project_tick` | [`resets`] and [`Clock::reset`] |
//! | `Shape` | [`Shape`] |
//! | `project_tick` | [`project`] |
//! | `V3Stream` | [`Stream`] |
//! | `analog::AnalogCore`, `analog::Drift` | [`Cores`], [`Drifts`] |
//!
//! A group has four voices, or eight: every type here takes the number of voices as a parameter that is
//! 4 unless given, so `Clock`, `Stream` and `Shape` are for four and `Clock<8>`, `Stream<8>` and `Shape<8>`
//! for eight, with laws written for `S: Simd<8>`. A group of eight is one AVX-512 vector where the CPU has
//! AVX-512, and otherwise two AVX2 vectors or four NEON vectors.
//!
//! A voice never depends on its neighbours: it sounds the same alone, with the other lanes idle, as in
//! a full group, to the last bit. Voices may have breakpoints, resets and events of their own at any
//! time.
//!
//! ```
//! use cb_spmp_handover::bank::{Clock, Law, Shape, Span, Stream, project};
//! use cb_spmp_handover::exact::V3Filter;
//! use cb_spmp_handover::lanes::{Four, Simd};
//!
//! /// Through-zero FM: each voice has a pitch, a modulator and a depth, all in cycles per tick.
//! struct Fm {
//!     pitch: Four,
//!     modulator: Four,
//!     depth: Four,
//! }
//!
//! impl Law for Fm {
//!     #[inline(always)]
//!     fn frequency<S: Simd>(&self, time: S) -> S {
//!         let wave = (S::new(self.modulator) * time).sin_cycles();
//!         S::new(self.depth).mul_add(wave, S::new(self.pitch))
//!     }
//! }
//!
//! let law = Fm {
//!     pitch: [220.0, 277.2, 329.6, 440.0].map(|hz| hz / 96_000.0),
//!     modulator: [700.0 / 96_000.0; 4],
//!     depth: [3_000.0 / 96_000.0; 4],
//! };
//! let filter = V3Filter::new();
//! let (mut clock, mut stream) = (Clock::default(), Stream::default());
//! let mut pieces = Vec::with_capacity(4);
//! // two ticks for every output sample
//! for tick in 0..960 {
//!     clock.tick(f64::from(tick), &[Span::TICK], &law, &mut pieces);
//!     let moments = project(&pieces, &Shape::Saw);
//!     if let Some(voices) = stream.push(&filter, &moments) {
//!         assert!(voices.iter().all(|x| x.abs() < 1.2));
//!     }
//! }
//! ```

mod analog;
mod clock;
mod events;
mod folder;
mod network;
mod project;
mod tables;

pub use analog::{Cores, Drifts, flattened, mixed, shaped, trimmed};
pub use clock::Clock;
pub use network::{Coupled, Network};

use crate::TzSyncMode;
use crate::exact::{COLLOCATION_STAGES, HB_TAPS, MOMENTS, PhasePoly, RING_TICKS, V3Filter};
use crate::lanes::{Group, Job, Simd, Width, full, run};
use crate::verify_targets::{v3_hb_pair, v3_ring_tap};

/// One voice's moments.
type Moments1 = crate::exact::Moments;
/// The moments of one tick, `moments[d][voice]`.
pub type Moments<const V: usize = 4> = [[f64; V]; MOMENTS];

/// The frequencies of four voices.
///
/// Mark the method `#[inline(always)]`: only then does it use the machine's vectors.
pub trait Law<const V: usize = 4> {
    /// Each voice's frequency in cycles per tick at its `time` in ticks. A control law
    /// ([`Control::follow`]) returns whatever it controls instead.
    fn frequency<S: Simd<V>>(&self, time: S) -> S;
}

/// A [`Law`] made of an ordinary function of the voice and the time.
///
/// For laws that are not written for vectors. The rest of the engine still is.
#[derive(Clone, Copy, Debug)]
pub struct Each<F>(pub F);

impl<F: Fn(usize, f64) -> f64, const V: usize> Law<V> for Each<F> {
    #[cfg_attr(optimised, inline(always))]
    fn frequency<S: Simd<V>>(&self, time: S) -> S {
        let time = time.to_array();
        S::new(std::array::from_fn(|v| (self.0)(v, time[v])))
    }
}

/// A stretch of a tick, for each voice its own.
///
/// A span may be empty for some of the voices. They then sit it out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span<const V: usize = 4> {
    /// Where it starts, 0 to 1.
    pub start: [f64; V],
    /// How long it is.
    pub length: [f64; V],
}

impl<const V: usize> Span<V> {
    /// The whole tick for every voice.
    pub const TICK: Self = Self { start: [0.0; V], length: [1.0; V] };
}

/// Cuts a tick into `parts` equal parts, and each voice's also at its own breakpoints, which can come in
/// any order; those outside the tick are ignored. The spans go into `out`, which is cleared first.
///
/// A frequency law or a control may jump at a breakpoint.
pub fn spans<const V: usize>(parts: usize, breaks: [&[f64]; V], out: &mut Vec<Span<V>>) {
    out.clear();
    let parts = parts.max(1);
    for (v, breaks) in breaks.into_iter().enumerate() {
        let (mut from, mut n) = (0.0, 0);
        while from < 1.0 {
            // the next cut: a part's end or a breakpoint, whichever comes first
            let part = (1..=parts).map(|i| i as f64 / parts as f64);
            let to = part
                .chain(breaks.iter().copied().filter(|b| *b < 1.0 - 1e-12))
                .filter(|cut| *cut > from + 1e-12)
                .fold(1.0, f64::min);
            if n == out.len() {
                out.push(Span { start: [1.0; V], length: [0.0; V] });
            }
            (out[n].start[v], out[n].length[v]) = (from, to - from);
            (from, n) = (to, n + 1);
        }
    }
}

/// Four polynomials of degree 7 on a stretch of the tick: `Σ_k c[k] s^k`, where `s` runs from 0 to 1 over
/// the stretch.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C, align(32))]
pub struct Piece<const V: usize = 4> {
    /// Coefficients, `c[power][voice]`.
    pub c: [[f64; V]; 8],
    /// Where the stretch starts in the tick.
    pub start: [f64; V],
    /// How long it is; 0 if the voice has no part in it.
    pub length: [f64; V],
}

impl<const V: usize> Piece<V> {
    /// The polynomial of one voice, or `None` if it has no part in this piece.
    #[must_use]
    pub fn voice(&self, voice: usize) -> Option<PhasePoly> {
        (self.length[voice] > 0.0).then(|| PhasePoly {
            c: self.c.map(|c| c[voice]),
            a: self.start[voice],
            inv_l: 1.0 / self.length[voice],
        })
    }

    #[cfg_attr(optimised, inline(always))]
    fn lanes<S: Simd<V>>(&self) -> [S; 8] {
        let mut c = [S::splat(0.0); 8];
        for (c, own) in c.iter_mut().zip(&self.c) {
            *c = S::new(*own);
        }
        c
    }

    #[cfg_attr(optimised, inline(always))]
    fn from_lanes<S: Simd<V>>(c: &[S; 8], start: S, length: S) -> Self {
        let mut piece = Self { c: [[0.0; V]; 8], start: start.to_array(), length: length.to_array() };
        for (own, c) in piece.c.iter_mut().zip(c) {
            *own = c.to_array();
        }
        piece
    }
}

/// Four control signals over a tick: polynomials of degree 7, such as a pulse width under modulation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Control<const V: usize = 4> {
    curve: Piece<V>,
    /// The controls are constants. Known from how they were made, so that a voice's path through the engine
    /// does not depend on the values of its neighbours.
    still: bool,
}

impl<const V: usize> Control<V> {
    /// Controls that stand still.
    #[must_use]
    pub fn constant(value: [f64; V]) -> Self {
        Self { still: true, ..Self::ramp(value, value) }
    }

    /// Controls that move in a straight line over the tick.
    #[must_use]
    pub fn ramp(from: [f64; V], to: [f64; V]) -> Self {
        let mut c = [[0.0; V]; 8];
        c[0] = from;
        c[1] = std::array::from_fn(|v| to[v] - from[v]);
        Self { curve: Piece { c, start: [0.0; V], length: [1.0; V] }, still: false }
    }

    /// Controls that follow a law over the tick `[start, start + 1]`: the polynomials of degree 6 through
    /// its values at the Gauss nodes.
    #[must_use]
    pub fn follow<L: Law<V>>(start: f64, law: &L) -> Self
    where
        Group: Width<V>,
    {
        struct Follow<'a, L>(f64, &'a L);
        impl<L: Law<V>, const V: usize> Job<V> for Follow<'_, L> {
            type Output = Control<V>;
            #[inline(always)]
            fn run<S: Simd<V>>(self) -> Control<V> {
                let tables = tables::tables();
                let mut y = [S::splat(0.0); COLLOCATION_STAGES];
                for (y, node) in y.iter_mut().zip(&tables.nodes) {
                    *y = self.1.frequency(S::splat(self.0 + node));
                }
                let c = clock::through(tables, &y);
                Control { curve: Piece::from_lanes(&c, S::splat(0.0), S::splat(1.0)), still: false }
            }
        }
        run(Follow(start, law))
    }
}

/// The waveform of a group, on its voices' phases `φ` in cycles.
#[derive(Clone, Copy, Debug)]
#[allow(clippy::large_enum_variant)] // a shape is made afresh for each tick; a box would allocate
pub enum Shape<const V: usize = 4> {
    /// `2 (φ − ⌊φ⌋) − 1`.
    Saw,
    /// Rises from −1 to 1 while `φ − ⌊φ⌋ < symmetry`, then falls back. The symmetry is above 0 and below 1.
    Triangle {
        /// Where in the cycle the corner is.
        symmetry: Control<V>,
    },
    /// High while `φ − ⌊φ⌋ < duty`, times `level`. The duty is from 0 to 1.
    Pulse {
        /// Pulse width.
        duty: Control<V>,
        /// Amplitude.
        level: Control<V>,
        /// High is `2 (1 − duty)` and low `−2 duty`, so that the mean is 0 for any duty; else ±1.
        balanced: bool,
    },
    /// `sin 2πφ`.
    Sine,
    /// The wave folder `buchla259_fold_scalar(drive · sin 2πφ + bias)`.
    Folder {
        /// Drive at the start and at the end of the tick, a straight line between.
        drive: [[f64; V]; 2],
        /// Offset in front of the folder.
        bias: [f64; V],
    },
}

/// The moments of a tick that `pieces` cover.
#[must_use]
pub fn project<'a, const V: usize>(pieces: impl IntoIterator<Item = &'a Piece<V>>, shape: &Shape<V>) -> Moments<V>
where
    Group: Width<V>,
{
    let mut moments = [[0.0; V]; MOMENTS];
    run(project::Project { pieces: pieces.into_iter(), shape, moments: &mut moments });
    moments
}

/// A hard reset of one or more voices.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reset<const V: usize = 4> {
    /// When in the tick; infinity for a voice that is not reset.
    pub at: [f64; V],
    /// The phase that the voice starts from again.
    pub phase: [f64; V],
}

/// Hard sync: every wrap of a voice's leader resets the voice to `phase`.
///
/// `leaders` are the leaders' phases over the tick. The resets go into `out`, which is cleared first, each
/// voice's in time order. A wrap at the very end of a tick counts there and not again in the next one.
pub fn resets<const V: usize>(leaders: &[Piece<V>], phase: [f64; V], mode: TzSyncMode, out: &mut Vec<Reset<V>>)
where
    Group: Width<V>,
{
    struct Wraps<'a, const V: usize>(&'a [Piece<V>], [f64; V], TzSyncMode, &'a mut Vec<Reset<V>>);
    impl<const V: usize> Job<V> for Wraps<'_, V> {
        type Output = ();
        #[inline(always)]
        fn run<S: Simd<V>>(self) {
            let Self(leaders, phase, mode, out) = self;
            let mut found = [0; V];
            for piece in leaders {
                let mut wraps = events::Crossings::new(&piece.lanes::<S>());
                while let Some(wrap) = wraps.next() {
                    let at = wrap.at.mul_add(S::new(piece.length), S::new(piece.start)).to_array();
                    let way = wrap.way.to_array();
                    for v in 0..V {
                        if way[v] > 0.0 || way[v] < 0.0 && mode == TzSyncMode::Bidirectional {
                            if found[v] == out.len() {
                                out.push(Reset { at: [f64::INFINITY; V], phase });
                            }
                            out[found[v]].at[v] = at[v];
                            found[v] += 1;
                        }
                    }
                }
            }
        }
    }
    out.clear();
    run(Wraps(leaders, phase, mode, out));
}

/// The output filter of four voices: [`exact::V3Stream`](crate::exact::V3Stream) for a group.
///
/// The kernel is symmetric in time, which halves its cost: the even moments contribute the same to an
/// output 15 ticks before the middle of the kernel as to one 15 ticks after it, the odd ones the opposite
/// (`BankProofs`, `kernel_folds`).
#[derive(Clone, Debug)]
pub struct Stream<const V: usize = 4> {
    /// Outputs of the coming ticks at the 2x rate, as far as they are known: the one `m` ticks ahead is
    /// `m` slots before `now`, round the ring.
    coming: Box<[[f64; V]; RING_TICKS]>,
    now: usize,
    /// The last outputs at the 2x rate, stored twice, [`HISTORY`] apart, so that they never wrap.
    past: Box<[[f64; V]; 2 * HISTORY]>,
    next: usize,
    odd: bool,
}

const HISTORY: usize = 256;

impl<const V: usize> Default for Stream<V> {
    fn default() -> Self {
        Self {
            coming: Box::new([[0.0; V]; RING_TICKS]),
            now: 0,
            past: Box::new([[0.0; V]; 2 * HISTORY]),
            next: 0,
            odd: false,
        }
    }
}

impl<const V: usize> Stream<V> {
    /// Takes the moments of one tick. Every second tick gives a sample of each voice.
    pub fn push(&mut self, filter: &V3Filter, moments: &Moments<V>) -> Option<[f64; V]>
    where
        Group: Width<V>,
    {
        run(Push { stream: self, filter, moments })
    }

    /// Forgets one voice's past, for a voice that starts anew. The others go on.
    pub fn silence(&mut self, voice: usize) {
        for slot in self.coming.iter_mut().chain(self.past.iter_mut()) {
            slot[voice] = 0.0;
        }
    }

    /// The even and the odd half of the kernel, each applied once and used twice.
    #[cfg_attr(optimised, inline(always))]
    fn spread<S: Simd<V>, const PAIRS: usize>(&mut self, kernel: &[Moments1; RING_TICKS], moments: &Moments<V>) {
        const ROWS: usize = 4;
        for block in 0..RING_TICKS / 2 / ROWS {
            let (mut even, mut odd) = ([S::splat(0.0); ROWS], [S::splat(0.0); ROWS]);
            for d in 0..PAIRS {
                let (a, b) = (S::new(moments[2 * d]), S::new(moments[2 * d + 1]));
                for r in 0..ROWS {
                    let row = &kernel[block * ROWS + r];
                    even[r] = a.mul_add(S::splat(row[2 * d]), even[r]);
                    odd[r] = b.mul_add(S::splat(row[2 * d + 1]), odd[r]);
                }
            }
            for r in 0..ROWS {
                let ahead = block * ROWS + r;
                let near = &mut self.coming[v3_ring_tap(self.now, ahead).1];
                *near = (S::new(*near) + (even[r] + odd[r])).to_array();
                let far = &mut self.coming[v3_ring_tap(self.now, RING_TICKS - 1 - ahead).1];
                *far = (S::new(*far) + (even[r] - odd[r])).to_array();
            }
        }
    }
}

struct Push<'a, const V: usize> {
    stream: &'a mut Stream<V>,
    filter: &'a V3Filter,
    moments: &'a Moments<V>,
}

impl<const V: usize> Job<V> for Push<'_, V> {
    type Output = Option<[f64; V]>;

    #[inline(always)]
    fn run<S: Simd<V>>(self) -> Option<[f64; V]> {
        let Self { stream, filter, moments } = self;
        let kernel: &[Moments1; RING_TICKS] = filter.b.as_slice().try_into().expect("a V3Filter has 32 rows");
        // without an event the moments end with the degree of the phase
        let mut rest = S::splat(0.0);
        for mu in &moments[MOMENTS / 2..] {
            rest = rest + S::new(*mu).abs();
        }
        if S::bits(rest.at_most(S::splat(0.0))) == full::<V>() {
            stream.spread::<S, { MOMENTS / 4 }>(kernel, moments);
        } else {
            stream.spread::<S, { MOMENTS / 2 }>(kernel, moments);
        }
        let now = v3_ring_tap(stream.now, 0).1;
        let sample = std::mem::replace(&mut stream.coming[now], [0.0; V]);
        stream.now = v3_ring_tap(stream.now, 1).1;

        stream.past[stream.next] = sample;
        stream.past[stream.next + HISTORY] = sample;
        stream.next = (stream.next + 1) % HISTORY;
        stream.odd = !stream.odd;
        if stream.odd {
            return None;
        }
        let taps: &[f64; HB_TAPS] = filter.hb.as_slice().try_into().expect("a V3Filter has 255 taps");
        const MIDDLE: usize = (HB_TAPS - 1) / 2;
        // the last 255 samples, which lie in one piece
        let (newest, oldest) = v3_hb_pair(stream.next, MIDDLE);
        let window: &[[f64; V]; HB_TAPS] =
            stream.past[oldest..=newest].try_into().expect("127 samples on each side");
        // the half band has a tap in the middle and one at every odd distance from it
        let mut sums = [S::splat(0.0); 4];
        sums[0] = S::new(window[MIDDLE]) * S::splat(taps[MIDDLE]);
        for quad in 0..HB_TAPS.div_ceil(16) {
            for (r, sum) in sums.iter_mut().enumerate() {
                let k = 8 * quad + 2 * r + 1;
                let pair = S::new(window[MIDDLE - k]) + S::new(window[MIDDLE + k]);
                *sum = pair.mul_add(S::splat(taps[MIDDLE - k]), *sum);
            }
        }
        Some(((sums[0] + sums[1]) + (sums[2] + sums[3])).to_array())
    }
}
