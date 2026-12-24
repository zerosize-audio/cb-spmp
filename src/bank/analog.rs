//! The analog core ([`crate::analog`]) for a group of voices.
//!
//! Everything runs with a voice in every lane on the ticks in which a voice's core has no reset, flyback,
//! sync pulse or turn through zero, which are most ticks: the frequency laws with their drift
//! ([`Drifts`]) and pitch trim, the phases ([`Clock`](super::Clock)), feedback networks, the cores' steps,
//! the moments of every waveform and the output filter ([`Stream`](super::Stream)). In a tick that has
//! such an event, which comes at a time of the voice's own, [`Cores`] steps that voice's [`AnalogCore`]
//! by itself and projects its segments one by one.
//!
//! ```
//! use cb_spmp_handover::analog::{CoreParams, CoreWave, Drift};
//! use cb_spmp_handover::bank::{Clock, Cores, Drifts, Law, Span, Stream};
//! use cb_spmp_handover::exact::V3Filter;
//! use cb_spmp_handover::lanes::Simd;
//!
//! /// Four drifting pitches, in Hz; time is in ticks of 1/96000 s.
//! struct Pitches([f64; 4], Drifts);
//!
//! impl Law for Pitches {
//!     #[inline(always)]
//!     fn frequency<S: Simd>(&self, time: S) -> S {
//!         S::new(self.0) * self.1.ratio(time * S::splat(1.0 / 96_000.0)) * S::splat(1.0 / 96_000.0)
//!     }
//! }
//!
//! let law = Pitches([110.0, 138.6, 164.8, 220.0], Drifts::new(&[1, 2, 3, 4].map(|seed| Drift::new(seed, 3.0))));
//! let params = CoreParams { jitter: 2e-4, ..CoreParams::IDEAL }.with_reset_seconds(20e-6, 96_000.0);
//! let mut cores = Cores::new([params; 4], [5, 6, 7, 8]);
//! let filter = V3Filter::new();
//! let (mut clock, mut stream, mut pieces) = (Clock::default(), Stream::default(), Vec::new());
//! for tick in 0..2_000 {
//!     clock.tick(f64::from(tick), &[Span::TICK], &law, &mut pieces);
//!     cores.tick(&pieces, None);
//!     let moments = cores.project(&[CoreWave::Saw; 4]);
//!     if let Some(voices) = stream.push(&filter, &moments) {
//!         assert!(voices.iter().all(|x| x.abs() < 1.4));
//!     }
//! }
//! ```
use super::project::{Values, centred, pair, part, place};
use super::tables::tables;
use super::{Control, Moments, Piece, Shape};
use crate::analog::{AnalogCore, CoreParams, CoreWave, Drift, Segment, ShaperSeries};
use crate::exact::{self, MOMENTS, PhasePoly};
use crate::lanes::{Group, Job, Lane, Simd, Width, run};

/// The analog cores of a group, one for each voice.
#[derive(Clone, Debug)]
pub struct Cores<const V: usize = 4> {
    /// The cores. After a [`tick`](Self::tick) each holds its segments, wraps and sync times of that tick.
    pub cores: [AnalogCore; V],
    drive: Vec<PhasePoly>,
    pulses: Vec<f64>,
    /// The voices whose last tick was quiet: one polynomial, in `whole`, and no event.
    quiet: u32,
    /// The core phases of the quiet voices over the last tick.
    whole: Piece<V>,
    /// Where the quiet voices' core phases ended.
    ends: [f64; V],
}

/// The largest change of a smooth waveform's exponent over a tick for which the 18-point rule is used.
const SWING: f64 = 1.0;
/// The largest exponent that [`exp`] takes.
const REACH: f64 = 4.0;

impl<const V: usize> Cores<V> {
    /// Cores with the imperfections `params[voice]`; `seeds[voice]` starts that voice's threshold jitter.
    #[must_use]
    pub fn new(params: [CoreParams; V], seeds: [u64; V]) -> Self {
        Self {
            cores: std::array::from_fn(|v| AnalogCore::new(params[v], seeds[v])),
            drive: Vec::with_capacity(8),
            pulses: Vec::with_capacity(16),
            quiet: 0,
            whole: Piece { c: [[0.0; V]; 8], start: [0.0; V], length: [0.0; V] },
            ends: [0.0; V],
        }
    }

    /// One tick. `pieces` are the group's drive phases over it, from a [`Clock`](super::Clock) or one
    /// variable of a [`Coupled`](super::Coupled). With `leaders`, every voice is synced by the wraps that
    /// its leader made in this tick; what a sync pulse does is set by the voice's own [`CoreParams`].
    ///
    /// No allocation once the buffers have grown to the busiest tick.
    pub fn tick(&mut self, pieces: &[Piece<V>], leaders: Option<&Self>)
    where
        Group: Width<V>,
    {
        self.quiet = 0;
        if let [piece] = pieces {
            // the voices that are not in a flyback, get no pulse, and have the whole tick in one piece
            let mut open = 0;
            let (mut theta, mut hi, mut forward, mut reverse) = ([0.0; V], [1.0; V], [1.0; V], [1.0; V]);
            for (v, core) in self.cores.iter().enumerate() {
                let pulsed = leaders.is_some_and(|leaders| !leaders.cores[v].wraps.is_empty());
                if let Some(state) = core.resting().filter(|_| !pulsed && (piece.start[v], piece.length[v]) == (0.0, 1.0)) {
                    (theta[v], hi[v]) = state;
                    let (base, mismatch) = (1.0 - core.params.jitter, core.params.tz_asym);
                    (forward[v], reverse[v]) = (base * (1.0 + mismatch), base * (1.0 - mismatch));
                    open |= 1 << v;
                }
            }
            if open != 0 {
                let (quiet, whole, ends) = run(Step { piece, theta, hi, forward, reverse });
                (self.quiet, self.whole, self.ends) = (quiet & open, whole, ends);
            }
        }
        for (v, core) in self.cores.iter_mut().enumerate() {
            if self.quiet >> v & 1 == 1 {
                let poly = PhasePoly { c: self.whole.c.map(|c| c[v]), a: 0.0, inv_l: 1.0 };
                core.quiet_tick(poly, self.ends[v]);
                continue;
            }
            self.drive.clear();
            self.drive.extend(pieces.iter().filter_map(|piece| piece.voice(v)));
            self.pulses.clear();
            if let Some(leaders) = leaders {
                self.pulses.extend(leaders.cores[v].wraps.iter().map(|wrap| wrap.0));
            }
            core.tick(&self.drive, &self.pulses);
        }
    }

    /// The moments of the last tick, voice `v` with the waveform `waves[v]`.
    ///
    /// Saw, pulse, triangle and sine of the voices whose tick was quiet are projected together by
    /// [`project`](super::project). The curved saw and the shaped sine are projected by the 18-point Gauss
    /// rule, on every tick: each voice's segments are cut at the shaped sine's peaks and into stretches
    /// short enough for the rule, and the stretches of all voices fill the lanes. What is left is projected
    /// one voice at a time: saw, pulse, triangle and sine in a tick with an event, a curved saw with `|k|`
    /// above 4 and a shaped sine with a drive above 2.
    #[must_use]
    pub fn project(&self, waves: &[CoreWave; V]) -> Moments<V>
    where
        Group: Width<V>,
    {
        let mut all = [[0.0; V]; MOMENTS];
        let mut batch = Batch::<V>::new();
        let mut kinds = [0; V];
        for (v, core) in self.cores.iter().enumerate() {
            let quiet = self.quiet >> v & 1 == 1;
            kinds[v] = match waves[v] {
                CoreWave::Saw if quiet => 1,
                CoreWave::CurvedSaw { k } if quiet && k.abs() < 1e-9 => 1,
                CoreWave::Triangle if quiet => 2,
                CoreWave::Sine if quiet => 3,
                CoreWave::Pulse { duty } if quiet && on_tick(&duty) => 4,
                CoreWave::CurvedSaw { .. } | CoreWave::ShapedSine { .. }
                    if cuts(&waves[v], &core.segments, &mut |cut| batch.push(v, &cut, &mut all)) =>
                {
                    5
                }
                _ => 0,
            };
            if kinds[v] == 0 {
                let mut mu = [0.0; MOMENTS];
                core.project(&waves[v], &mut mu);
                for (all, mu) in all.iter_mut().zip(mu) {
                    all[v] = mu;
                }
            }
        }
        batch.flush(&mut all);
        for together in 1..=4 {
            let with = |v: usize| kinds[v] == together;
            if !(0..V).any(with) {
                continue;
            }
            // the other voices get a phase that stands still, not an empty piece: a piece that is the whole
            // tick for every voice needs no placing
            let own = |k: usize, v: usize| if with(v) { self.whole.c[k][v] } else { 0.0 };
            let phase = Piece {
                c: std::array::from_fn(|k| std::array::from_fn(|v| own(k, v))),
                start: [0.0; V],
                length: [1.0; V],
            };
            let moments = match together {
                1 => super::project([&phase], &Shape::Saw),
                2 => super::project([&phase], &Shape::Triangle { symmetry: Control::constant([0.5; V]) }),
                3 => super::project([&phase], &Shape::Sine),
                _ => {
                    let duty = |k: usize, v: usize| match &waves[v] {
                        CoreWave::Pulse { duty } if with(v) => duty.c[k],
                        _ => [0.5, 0.0][k.min(1)],
                    };
                    let curve = Piece {
                        c: std::array::from_fn(|k| std::array::from_fn(|v| duty(k, v))),
                        start: [0.0; V],
                        length: [1.0; V],
                    };
                    let duty = Control { curve, still: false };
                    super::project([&phase], &Shape::Pulse { duty, level: Control::constant([1.0; V]), balanced: false })
                }
            };
            for (all, moments) in all.iter_mut().zip(moments) {
                for v in (0..V).filter(|&v| with(v)) {
                    all[v] = moments[v];
                }
            }
        }
        all
    }

    /// The moments of the last tick's sub-octave squares, `octaves[v]` octaves down for voice `v` (1 or 2).
    #[must_use]
    pub fn project_sub(&self, octaves: [i64; V]) -> Moments<V> {
        let mut all = self.gather(|v, core, mu| {
            if self.quiet >> v & 1 == 0 {
                core.project_sub(octaves[v], mu);
            }
        });
        for (v, core) in self.cores.iter().enumerate().filter(|(v, _)| self.quiet >> v & 1 == 1) {
            // no wrap in the tick: the square stays where it is, and a constant has only the moment 0
            let high = core.count_before().rem_euclid(2 * octaves[v]) < octaves[v];
            all[0][v] = if high { 1.0 } else { -1.0 };
        }
        all
    }

    /// The moments of the last tick's ideal waveform read at `ratio` times each core's phase, locked to the
    /// core with its resets.
    #[must_use]
    pub fn project_shape(&self, shape: &exact::Shape, ratio: f64) -> Moments<V> {
        self.gather(|_, core, mu| core.project_shape(shape, ratio, mu))
    }

    fn gather(&self, own: impl Fn(usize, &AnalogCore, &mut exact::Moments)) -> Moments<V> {
        let mut all = [[0.0; V]; MOMENTS];
        for (v, core) in self.cores.iter().enumerate() {
            let mut mu = [0.0; MOMENTS];
            own(v, core, &mut mu);
            for (all, mu) in all.iter_mut().zip(mu) {
                all[v] = mu;
            }
        }
        all
    }
}

/// A tick of the voices that have no event in it.
struct Step<'a, const V: usize> {
    piece: &'a Piece<V>,
    theta: [f64; V],
    hi: [f64; V],
    /// The core's gain for a drive that runs forward, and backward.
    forward: [f64; V],
    reverse: [f64; V],
}

impl<const V: usize> Job<V> for Step<'_, V> {
    /// The voices whose tick is quiet, their core phases over the tick, and where those end.
    type Output = (u32, Piece<V>, [f64; V]);

    #[inline(always)]
    fn run<S: Simd<V>>(self) -> Self::Output {
        let zero = S::splat(0.0);
        let mut c = self.piece.lanes::<S>();
        // the drive's slope is c₁ + Σ k c_k s^{k−1}: it keeps its sign on the tick if |c₁| is above the rest
        // (`BankAnalogProofs`: `drive_keeps_sign`), and the core phase then stays between its start and its
        // end (`quiet_forward`, `quiet_backward`)
        let (mut rest, mut change) = (zero, zero);
        for k in (2..8).rev() {
            rest = c[k].abs().mul_add(S::splat(k as f64), rest);
            change = change + c[k];
        }
        change = change + c[1];
        let steady = rest.below(c[1].abs());
        let (runs_forward, runs_back) = (zero.below(c[1]), c[1].below(zero));
        let gain = S::pick(runs_forward, S::new(self.forward), S::new(self.reverse));
        let theta = S::new(self.theta);
        let end = gain.mul_add(change, theta);
        let inside = S::either(S::both(runs_forward, end.below(S::new(self.hi))), S::both(runs_back, zero.below(end)));
        for c in &mut c[1..] {
            *c = *c * gain;
        }
        c[0] = theta;
        let whole = Piece::from_lanes(&c, zero, S::splat(1.0));
        (S::bits(S::both(steady, inside)), whole, end.to_array())
    }
}

/// A stretch `[start, start + size]` of the tick on which a core's waveform is
/// `level + grown · E + shrunk / (E + 1)` with `E = exp(rise · θ + from)`: the curved saw, or one side of
/// the shaped sine. The core phase `θ` is the polynomial `c` of a variable that runs over
/// `[at, at + span]` on the stretch.
#[derive(Clone, Copy)]
struct Cut {
    c: [f64; 8],
    at: f64,
    span: f64,
    start: f64,
    size: f64,
    /// `rise`, `from`, `level`, `grown` and `shrunk`.
    wave: [f64; 5],
}

/// Cuts a core's segments into stretches on which `wave` is smooth and its exponent changes by [`SWING`]
/// at most, and hands them to `out`. `false`, with nothing handed out, if the 18-point rule does not
/// serve: the waveform is not a curved saw or a shaped sine, or its exponent goes beyond [`REACH`].
fn cuts(wave: &CoreWave, segments: &[Segment], out: &mut dyn FnMut(Cut)) -> bool {
    let shaped = match *wave {
        CoreWave::CurvedSaw { k } if (1e-9..=REACH).contains(&k.abs()) => false,
        CoreWave::ShapedSine { drive } if drive > 0.0 && 2.0 * drive <= REACH => true,
        _ => return false,
    };
    for segment in segments.iter().filter(|segment| segment.a < segment.b) {
        let poly = &segment.poly;
        let (first, last) = (poly.eval(segment.a), poly.eval(segment.b));
        // a segment's phase runs one way, so it passes each of the shaped sine's peaks once at most
        let mut times = [segment.a, segment.b, segment.b, segment.b];
        let mut sides = 1;
        if shaped {
            let peaks = if first < last { [0.25, 0.75] } else { [0.75, 0.25] };
            for peak in peaks.into_iter().filter(|peak| first.min(last) < *peak && *peak < first.max(last)) {
                times[sides] = exact::solve_on_arc(poly, peak, times[sides - 1], segment.b).clamp(times[sides - 1], segment.b);
                sides += 1;
            }
        }
        for side in times[..=sides].windows(2).filter(|side| side[0] < side[1]) {
            let (low, high) = (poly.eval(side[0]), poly.eval(side[1]));
            let wave = match *wave {
                CoreWave::CurvedSaw { k } => {
                    // norm (1 − e^{−kθ}) − 1 − mean, as in `analog::project_wave`
                    let e = 1.0 - (-k).exp();
                    let norm = 2.0 / e;
                    let mean = norm * (1.0 - e / k) - 1.0;
                    [-k, 0.0, norm - 1.0 - mean, -norm, 0.0]
                }
                CoreWave::ShapedSine { drive } => {
                    // the triangle is slope · θ + offset, and
                    // tanh(d x) / tanh d = (1 − 2 / (e^{2dx} + 1)) / tanh d (`BankAnalogProofs`: `shaped_side`)
                    let middle = 0.5 * (low + high);
                    let (slope, offset) = if middle < 0.25 {
                        (4.0, 0.0)
                    } else if middle < 0.75 {
                        (-4.0, 2.0)
                    } else {
                        (4.0, -4.0)
                    };
                    [2.0 * drive * slope, 2.0 * drive * offset, 1.0 / drive.tanh(), 0.0, -2.0 / drive.tanh()]
                }
                _ => unreachable!(),
            };
            let parts = (wave[0].abs() * (high - low).abs() / SWING).ceil().clamp(1.0, 4096.0);
            let size = (side[1] - side[0]) / parts;
            for i in 0..parts as usize {
                let start = side[0] + size * i as f64;
                out(Cut { c: poly.c, at: (start - poly.a) * poly.inv_l, span: size * poly.inv_l, start, size, wave });
            }
        }
    }
    true
}

/// Stretches of any voices, one in each lane, on their way to the Gauss rule.
struct Batch<const V: usize> {
    c: [[f64; V]; 8],
    at: [f64; V],
    span: [f64; V],
    start: [f64; V],
    size: [f64; V],
    wave: [[f64; V]; 5],
    /// Whose stretch each lane holds.
    voices: [usize; V],
    filled: usize,
}

impl<const V: usize> Batch<V>
where
    Group: Width<V>,
{
    fn new() -> Self {
        Self {
            c: [[0.0; V]; 8],
            at: [0.0; V],
            span: [0.0; V],
            start: [0.0; V],
            size: [0.0; V],
            wave: [[0.0; V]; 5],
            voices: [0; V],
            filled: 0,
        }
    }

    /// Takes a stretch of `voice`; when the lanes are full, their moments are added to `all`.
    fn push(&mut self, voice: usize, cut: &Cut, all: &mut Moments<V>) {
        let lane = self.filled;
        for (c, own) in self.c.iter_mut().zip(cut.c) {
            c[lane] = own;
        }
        for (wave, own) in self.wave.iter_mut().zip(cut.wave) {
            wave[lane] = own;
        }
        (self.at[lane], self.span[lane], self.start[lane], self.size[lane]) = (cut.at, cut.span, cut.start, cut.size);
        self.voices[lane] = voice;
        self.filled += 1;
        if self.filled == V {
            self.flush(all);
        }
    }

    /// Adds the moments of the stretches that are in the lanes to `all`.
    fn flush(&mut self, all: &mut Moments<V>) {
        if self.filled == 0 {
            return;
        }
        // a lane that is left over gets the whole tick with a waveform of 0: lanes that all have the whole
        // tick need no placing
        self.start[self.filled..].fill(0.0);
        self.size[self.filled..].fill(1.0);
        self.span[self.filled..].fill(0.0);
        for wave in &mut self.wave {
            wave[self.filled..].fill(0.0);
        }
        let moments = run(Smooth(self));
        for (all, moments) in all.iter_mut().zip(moments) {
            for lane in 0..self.filled {
                all[self.voices[lane]] += moments[lane];
            }
        }
        self.filled = 0;
    }
}

/// The moments of the stretches of a [`Batch`], by the 18-point Gauss rule.
struct Smooth<'a, const V: usize>(&'a Batch<V>);

impl<const V: usize> Job<V> for Smooth<'_, V> {
    type Output = Moments<V>;

    #[inline(always)]
    fn run<S: Simd<V>>(self) -> Moments<V> {
        let tables = tables();
        let batch = self.0;
        let mut phase = [S::splat(0.0); 8];
        for (phase, c) in phase.iter_mut().zip(&batch.c) {
            *phase = S::new(*c);
        }
        let middle = centred(&part(&phase, S::new(batch.at), S::new(batch.span)));
        let [rise, from, level, grown, shrunk] = batch.wave.map(S::new);
        let mut values = Values::new();
        for (i, x) in tables.pairs.iter().enumerate() {
            // written out for both: a closure here is compiled without the vector instructions
            for (side, theta) in pair(&middle, *x).into_iter().enumerate() {
                let e = exp(rise.mul_add(theta, from));
                values.0[side][i] = grown.mul_add(e, shrunk / (e + S::splat(1.0))) + level;
            }
        }
        let mut tick = [S::splat(0.0); MOMENTS];
        place(&values.moments(tables), S::new(batch.start), S::new(batch.size), &mut tick);
        S::to_arrays(&tick)
    }
}

/// `e^x` for `|x| ≤ 4`, to a few units in the last place (`BankAnalogProofs`: `exp_by_squaring`,
/// `exp_series_rest`): the series of `e^{x/8}` to the 13th power, whose
/// rest is below `0.5¹⁴ / 14! = 7·10⁻¹⁶` of it, squared three times.
#[inline(always)]
fn exp<S: Lane>(x: S) -> S {
    const INVERSE_FACTORIALS: [f64; 14] = {
        let mut all = [1.0; 14];
        let mut k = 1;
        while k < 14 {
            all[k] = all[k - 1] / k as f64;
            k += 1;
        }
        all
    };
    let x = x * S::splat(0.125);
    let mut sum = S::splat(INVERSE_FACTORIALS[13]);
    for k in (0..13).rev() {
        sum = sum.mul_add(x, S::splat(INVERSE_FACTORIALS[k]));
    }
    let squared = sum * sum;
    let fourth = squared * squared;
    fourth * fourth
}

/// Whether the polynomial's own interval is the tick `[0, 1]`.
fn on_tick(poly: &PhasePoly) -> bool {
    (poly.a, poly.inv_l) == (0.0, 1.0)
}

/// `a + level · b` for every moment and voice: mixes what [`Cores`] projected, such as a core's saw and its
/// sub-octave.
#[must_use]
pub fn mixed<const V: usize>(a: &Moments<V>, level: [f64; V], b: &Moments<V>) -> Moments<V> {
    std::array::from_fn(|k| std::array::from_fn(|v| level[v].mul_add(b[k][v], a[k][v])))
}

/// The slow pitch drift of every voice of a group ([`Drift`]), for a [`Law`](super::Law).
#[derive(Clone, Debug)]
pub struct Drifts<const V: usize = 4> {
    /// Rate in Hz, size in cents and phase in cycles of each sine, `[sine][voice]`.
    terms: [([f64; V], [f64; V], [f64; V]); 8],
}

impl<const V: usize> Drifts<V> {
    /// The drifts of these voices.
    #[must_use]
    pub fn new(voices: &[Drift; V]) -> Self {
        let terms = std::array::from_fn(|i| {
            let term = |v: usize| voices[v].terms()[i];
            (
                std::array::from_fn(|v| term(v).0),
                std::array::from_fn(|v| term(v).1),
                std::array::from_fn(|v| term(v).2 / std::f64::consts::TAU),
            )
        });
        Self { terms }
    }

    /// The drift in cents at `seconds`.
    #[inline(always)]
    pub fn cents<S: Simd<V>>(&self, seconds: S) -> S {
        let mut cents = S::splat(0.0);
        for (rate, size, phase) in &self.terms {
            cents = S::new(*size).mul_add(S::new(*rate).mul_add(seconds, S::new(*phase)).sin_cycles(), cents);
        }
        cents
    }

    /// The factor to multiply a frequency by at `seconds`: `2^(cents / 1200)`, from its series up to the
    /// 8th power, which is exact to rounding for drifts of up to 100 cents.
    #[inline(always)]
    pub fn ratio<S: Simd<V>>(&self, seconds: S) -> S {
        let x = self.cents(seconds) * S::splat(std::f64::consts::LN_2 / 1200.0);
        let mut sum = S::splat(1.0 / 40_320.0);
        for k in [5_040.0, 720.0, 120.0, 24.0, 6.0, 2.0, 1.0, 1.0] {
            sum = sum.mul_add(x, S::splat(1.0 / k));
        }
        sum
    }
}

/// The drive that makes a core with reset time `tau` (in the unit of `1/f`) run at `f`, to first order:
/// `f · (1 + |f| τ)`.
#[inline(always)]
pub fn trimmed<S: Lane>(f: S, tau: f64) -> S {
    f.abs().mul_add(S::splat(tau), S::splat(1.0)) * f
}

/// The frequency that a core with reset time `tau` runs at when it is driven at `f`: `f / (1 + |f| τ)`
/// ([`crate::analog::flattened`]), for a network's slopes.
#[inline(always)]
pub fn flattened<S: Lane>(f: S, tau: f64) -> S {
    f / f.abs().mul_add(S::splat(tau), S::splat(1.0))
}

/// The shaped sine of [`ShaperSeries::eval`] at the phases `theta` (cycles), for a network's slopes.
#[inline(always)]
pub fn shaped<S: Lane>(series: &ShaperSeries, theta: S) -> S {
    let x = theta - theta.floor();
    let (s1, c2) = (x.sin_cycles(), x.mul_add(S::splat(2.0), S::splat(0.25)).sin_cycles());
    let mut sum = S::splat(series.b[0]) * s1;
    let (mut before, mut now) = (S::splat(0.0) - s1, s1);
    for b in &series.b[1..] {
        let next = (S::splat(2.0) * c2).mul_add(now, S::splat(0.0) - before);
        sum = S::splat(*b).mul_add(next, sum);
        before = now;
        now = next;
    }
    sum
}
