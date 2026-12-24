//! The analog core ([`crate::analog`]) for a group of voices.
//!
//! What is the same arithmetic for every voice runs with a voice in every lane: the frequency laws with
//! their drift ([`Drifts`]) and pitch trim, the phases ([`Clock`](super::Clock)), feedback networks and
//! the output filter ([`Stream`](super::Stream)). A core's resets, flybacks and sync pulses come at
//! times of its own and in numbers of its own, so [`Cores`] steps each voice's
//! [`AnalogCore`] by itself, on that voice's polynomials of the group's pieces, and gathers the
//! moments for the group's filter.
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
use super::{Control, Moments, Piece, Shape};
use crate::analog::{AnalogCore, CoreParams, CoreWave, Drift, ShaperSeries};
use crate::exact::{self, MOMENTS, PhasePoly};
use crate::lanes::{Group, Lane, Simd, Width};

/// The analog cores of a group, one for each voice.
#[derive(Clone, Debug)]
pub struct Cores<const V: usize = 4> {
    /// The cores. After a [`tick`](Self::tick) each holds its segments, wraps and sync times of that tick.
    pub cores: [AnalogCore; V],
    drive: Vec<PhasePoly>,
    pulses: Vec<f64>,
}

impl<const V: usize> Cores<V> {
    /// Cores with the imperfections `params[voice]`; `seeds[voice]` starts that voice's threshold jitter.
    #[must_use]
    pub fn new(params: [CoreParams; V], seeds: [u64; V]) -> Self {
        Self {
            cores: std::array::from_fn(|v| AnalogCore::new(params[v], seeds[v])),
            drive: Vec::with_capacity(8),
            pulses: Vec::with_capacity(16),
        }
    }

    /// One tick. `pieces` are the group's drive phases over it, from a [`Clock`](super::Clock) or one
    /// variable of a [`Coupled`](super::Coupled). With `leaders`, every voice is synced by the wraps that
    /// its leader made in this tick; what a sync pulse does is set by the voice's own [`CoreParams`].
    ///
    /// No allocation once the buffers have grown to the busiest tick.
    pub fn tick(&mut self, pieces: &[Piece<V>], leaders: Option<&Self>) {
        for (v, core) in self.cores.iter_mut().enumerate() {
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
    /// Most ticks of most voices have no reset, flyback or sync pulse in them: the core phase is then one
    /// polynomial over the tick, and its saw, pulse, triangle or sine is projected for all such voices
    /// together, by [`project`](super::project). The other voices, and the curved saw and the shaped sine,
    /// are projected one by one.
    #[must_use]
    pub fn project(&self, waves: &[CoreWave; V]) -> Moments<V>
    where
        Group: Width<V>,
    {
        let whole: [Option<&PhasePoly>; V] = std::array::from_fn(|v| match &self.cores[v].segments[..] {
            [only] if !only.flyback && (only.a, only.b) == (0.0, 1.0) && on_tick(&only.poly) => Some(&only.poly),
            _ => None,
        });
        let kind = |v: usize| match (&waves[v], whole[v]) {
            (CoreWave::Saw, Some(_)) => 1,
            (CoreWave::Triangle, Some(_)) => 2,
            (CoreWave::Sine, Some(_)) => 3,
            (CoreWave::Pulse { duty }, Some(_)) if on_tick(duty) => 4,
            _ => 0,
        };
        let mut all = self.gather(|v, core, mu| {
            if kind(v) == 0 {
                core.project(&waves[v], mu);
            }
        });
        for together in 1..=4 {
            let with = |v: usize| kind(v) == together;
            if !(0..V).any(with) {
                continue;
            }
            let length = std::array::from_fn(|v| if with(v) { 1.0 } else { 0.0 });
            let phase = Piece {
                c: std::array::from_fn(|k| std::array::from_fn(|v| whole[v].map_or(0.0, |poly| poly.c[k]))),
                start: [0.0; V],
                length,
            };
            let shape = match together {
                1 => Shape::Saw,
                2 => Shape::Triangle { symmetry: Control::constant([0.5; V]) },
                3 => Shape::Sine,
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
                    Shape::Pulse {
                        duty: Control { curve, still: false },
                        level: Control::constant([1.0; V]),
                        balanced: false,
                    }
                }
            };
            let moments = super::project([&phase], &shape);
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
        self.gather(|v, core, mu| core.project_sub(octaves[v], mu))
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
