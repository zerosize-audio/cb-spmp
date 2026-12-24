//! Analog-core voice layer on the v3 projection.
//!
//! An ideal oscillator outputs `W(frac φ)`: the phase wraps in no time and the waveform is a
//! fixed function of it. A real VCO core differs in ways that are all *events on the phase
//! polynomial* or *polynomial segments in time*, so v3 renders them with the same exact
//! moments as the ideal waveforms:
//!
//! * **finite reset time**: when the ramp reaches its threshold the capacitor discharges
//!   over a fixed time `τ`; the frequency input is ignored meanwhile, so the period is
//!   `1/f + τ` (the pitch runs flat at high frequencies) and the edge is a ramp, not a step.
//!   The flyback is a linear sweep of the core phase back to 0 over `τ`: one more segment.
//! * **threshold jitter**: the comparator trips at `1 − σ(1 + r)`, `r` uniform in `[−1, 1]`
//!   drawn per cycle; the ramp rate is scaled by `1 − σ` so the mean pitch is unchanged.
//! * **thru-zero asymmetry**: the forward and reverse current sources differ by `±a`. The
//!   core phase advances by `(1 + a)·dφ` going forward and `(1 − a)·dφ` in reverse; the
//!   change of sign is a turning point of the drive polynomial, so each arc is the drive
//!   polynomial scaled, exactly.
//! * **soft sync**: a sync pulse resets the core only when its phase is within `window` of
//!   the threshold, and only by `amount` of the way to zero.
//! * **sub-octaves**: a flip-flop clocked by the core's own resets.
//!
//! [`AnalogCore::tick`] turns a tick's drive phase pieces (from a `PhaseClock` or a
//! network) into [`Segment`]s on which the core phase `θ ∈ [0, 1]` is one polynomial with
//! no wrap inside; [`AnalogCore::project`] then integrates any [`CoreWave`] over them. With
//! [`CoreParams::IDEAL`] the segments are the ideal saw's and the moments agree with
//! `exact::project_tick` to rounding (`tests/analog.rs`).

use crate::exact::{self, Moments, PhasePoly, Shape};
use std::f64::consts::TAU;

/// One stretch `[a, b]` of a tick on which the core phase is the polynomial `poly`.
#[derive(Clone, Copy, Debug)]
pub struct Segment {
    pub poly: PhasePoly,
    pub a: f64,
    pub b: f64,
    /// Whether this is a flyback (reset in progress).
    pub flyback: bool,
}

/// Core imperfections. [`CoreParams::IDEAL`] switches all of them off.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CoreParams {
    /// Flyback time of a full reset, in 2x ticks (0: instantaneous).
    pub reset_ticks: f64,
    /// Comparator threshold jitter `σ` (cycles; 0: none).
    pub jitter: f64,
    /// Thru-zero gain mismatch `a`: forward rate `×(1 + a)`, reverse `×(1 − a)`.
    pub tz_asym: f64,
    /// Sync acts only when the core phase is within this fraction of the threshold
    /// (1: always, the hard sync; e.g. 0.3: soft sync).
    pub sync_window: f64,
    /// How far a sync pulse resets the phase towards 0 (1: fully; 0: not at all).
    pub sync_amount: f64,
}

impl CoreParams {
    pub const IDEAL: Self = Self { reset_ticks: 0.0, jitter: 0.0, tz_asym: 0.0, sync_window: 1.0, sync_amount: 1.0 };

    /// A reset time given in seconds, for a 2x tick rate `fs_2x` (Hz).
    pub fn with_reset_seconds(mut self, seconds: f64, fs_2x: f64) -> Self {
        self.reset_ticks = seconds * fs_2x;
        self
    }
}

impl Default for CoreParams {
    fn default() -> Self {
        Self::IDEAL
    }
}

/// Waveform taken from the core phase `θ ∈ [0, 1]`.
#[derive(Clone, Copy, Debug)]
pub enum CoreWave {
    /// `2θ − 1` (exact: a polynomial on every segment).
    Saw,
    /// The RC-curved ramp `2(1 − e^{−kθ})/(1 − e^{−k}) − 1` of a capacitor charged through a
    /// resistor instead of a current source (`k → 0` is the straight saw), less its mean
    /// over a cycle: the output is AC-coupled.
    CurvedSaw { k: f64 },
    /// Comparator on the ramp: `+1` while `θ < duty(u)`, else `−1`; `duty` is a polynomial
    /// on the tick `[0, 1]` (exact: constants between the comparator's crossings). During a
    /// flyback the comparator follows the falling ramp, as in the circuit.
    Pulse { duty: PhasePoly },
    /// `1 − 4|θ − ½|` (exact: linear in `θ` on both sides of the corner).
    Triangle,
    /// A triangle through a differential-pair shaper: `tanh(d·x)/tanh(d)` of the
    /// sine-phased triangle `x(θ)` (zero at `θ = 0`, peaks at `θ = ¼, ¾`). `d ≈ 1.5` is the
    /// usual trim; the residual is mostly a few percent of 3rd and 5th harmonic and the
    /// corners that remain at the peaks.
    ShapedSine { drive: f64 },
    /// `sin 2πθ`.
    Sine,
}

#[derive(Clone, Copy, Debug)]
struct Fly {
    /// Ticks of flyback left.
    left: f64,
    /// dθ/du during the flyback.
    slope: f64,
    to: f64,
}

/// A VCO core with the imperfections in [`CoreParams`]; see the module documentation.
#[derive(Clone, Debug)]
pub struct AnalogCore {
    pub params: CoreParams,
    theta: f64,
    hi: f64,
    fly: Option<Fly>,
    rng: u64,
    count: i64,
    count0: i64,
    /// The segments of the last tick, in time order, covering `[0, 1]`.
    pub segments: Vec<Segment>,
    /// The core's own wraps in the last tick: `(time, wrap count after it)`. A forward wrap
    /// counts +1, a reverse one −1. These are the events a follower syncs to.
    pub wraps: Vec<(f64, i64)>,
    /// The times at which a sync pulse acted on this core in the last tick.
    pub synced: Vec<f64>,
}

impl AnalogCore {
    pub fn new(params: CoreParams, seed: u64) -> Self {
        let mut c = Self {
            params,
            theta: 0.0,
            hi: 1.0,
            fly: None,
            rng: seed | 1,
            count: 0,
            count0: 0,
            segments: Vec::with_capacity(32),
            wraps: Vec::with_capacity(16),
            synced: Vec::with_capacity(16),
        };
        c.hi = c.next_threshold();
        c
    }

    /// The core phase and its threshold, unless a flyback is under way.
    pub(crate) fn resting(&self) -> Option<(f64, f64)> {
        self.fly.is_none().then_some((self.theta, self.hi))
    }

    /// The wrap count at the start of the last tick.
    pub(crate) fn count_before(&self) -> i64 {
        self.count0
    }

    /// A tick without a reset, flyback, sync pulse or turning point, as [`Self::tick`] would leave it: the
    /// core phase is `poly` over the whole tick and ends at `end`.
    pub(crate) fn quiet_tick(&mut self, poly: PhasePoly, end: f64) {
        self.segments.clear();
        self.wraps.clear();
        self.synced.clear();
        self.count0 = self.count;
        self.segments.push(Segment { poly, a: 0.0, b: 1.0, flyback: false });
        self.theta = end;
    }

    /// The core phase at the end of the last tick.
    pub fn phase(&self) -> f64 {
        self.theta
    }

    fn next_threshold(&mut self) -> f64 {
        if self.params.jitter <= 0.0 {
            return 1.0;
        }
        // xorshift64
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        let r = (self.rng >> 11) as f64 / (1u64 << 52) as f64 - 1.0;
        1.0 - self.params.jitter * (1.0 + r)
    }

    fn start_flyback(&mut self, from: f64, to: f64) {
        let tau = self.params.reset_ticks;
        let swing = (to - from).abs();
        if tau > 0.0 && swing > 0.0 {
            self.fly = Some(Fly { left: tau * swing, slope: (to - from).signum() / tau, to });
        } else {
            self.theta = to;
        }
    }

    /// One tick. `pieces` are the drive phase polynomials covering `[0, 1]` in order (only
    /// their increments matter); `sync` are the sync pulse times in the tick, ascending.
    /// Fills [`Self::segments`], [`Self::wraps`] and [`Self::synced`]. No allocation once
    /// those have grown to the busiest tick.
    pub fn tick(&mut self, pieces: &[PhasePoly], sync: &[f64]) {
        self.segments.clear();
        self.wraps.clear();
        self.synced.clear();
        self.count0 = self.count;
        let p = self.params;
        let base = 1.0 - p.jitter;
        let mut si = 0;
        for g in pieces {
            let (pa, pb) = g.domain();
            let mut cuts = [0.0; 9];
            let mut n = 0;
            exact::turning_points(g, pa, pb, &mut cuts, &mut n);
            let mut ci = 0;
            let mut cur = pa;
            let mut guard = 0;
            while cur < pb && guard < 8192 {
                guard += 1;
                if let Some(f) = self.fly {
                    let done = cur + f.left <= pb;
                    let end = if done { cur + f.left } else { pb };
                    while si < sync.len() && sync[si] < end {
                        si += 1; // a pulse during the flyback finds the switch already closed
                    }
                    let len = end - cur;
                    if len > 0.0 {
                        let mut c = [0.0; 8];
                        c[0] = self.theta;
                        c[1] = f.slope * len;
                        self.segments.push(Segment { poly: PhasePoly { c, a: cur, inv_l: 1.0 / len }, a: cur, b: end, flyback: true });
                    }
                    if done {
                        self.theta = f.to;
                        self.fly = None;
                    } else {
                        self.theta += f.slope * len;
                        self.fly = Some(Fly { left: f.left - len, ..f });
                    }
                    cur = end;
                    continue;
                }
                while ci < n && cuts[ci] <= cur {
                    ci += 1;
                }
                while si < sync.len() && sync[si] <= cur {
                    si += 1;
                }
                let mut stop = pb;
                let mut at_sync = false;
                if ci < n && cuts[ci] < stop {
                    stop = cuts[ci];
                }
                if si < sync.len() && sync[si] < stop {
                    stop = sync[si];
                    at_sync = true;
                }
                let fwd = g.rate(0.5 * (cur + stop)) >= 0.0;
                let k = base * if fwd { 1.0 + p.tz_asym } else { 1.0 - p.tz_asym };
                let g0 = g.eval(cur);
                let th_stop = self.theta + k * (g.eval(stop) - g0);
                let exit = if fwd && th_stop >= self.hi {
                    Some(self.hi)
                } else if !fwd && th_stop <= 0.0 {
                    Some(0.0)
                } else {
                    None
                };
                let end = match exit {
                    Some(level) => exact::solve_on_arc(g, g0 + (level - self.theta) / k, cur, stop),
                    None => stop,
                };
                if end > cur {
                    let mut c = g.c.map(|x| k * x);
                    c[0] = k * (g.c[0] - g0) + self.theta;
                    self.segments.push(Segment { poly: PhasePoly { c, a: g.a, inv_l: g.inv_l }, a: cur, b: end, flyback: false });
                }
                if exit.is_some() {
                    self.count += if fwd { 1 } else { -1 };
                    self.wraps.push((end, self.count));
                    let from = if fwd { self.hi } else { 0.0 };
                    self.hi = self.next_threshold();
                    self.theta = from;
                    self.start_flyback(from, if fwd { 0.0 } else { self.hi });
                } else {
                    self.theta = th_stop;
                    if at_sync {
                        si += 1;
                        if p.sync_amount > 0.0 && self.theta >= self.hi * (1.0 - p.sync_window) {
                            self.synced.push(stop);
                            let target = self.theta * (1.0 - p.sync_amount);
                            self.start_flyback(self.theta, target);
                        }
                    }
                }
                cur = end;
            }
        }
    }

    /// Adds the last tick's moments of `wave` to `mu`.
    pub fn project(&self, wave: &CoreWave, mu: &mut Moments) {
        for s in &self.segments {
            project_wave(s, wave, mu);
        }
    }

    /// Adds the last tick's moments of an ideal [`Shape`] read at `ratio` times the core
    /// phase (`ratio = 2`: an octave up, locked to the core, resets included).
    pub fn project_shape(&self, shape: &Shape, ratio: f64, mu: &mut Moments) {
        for s in &self.segments {
            let mut g = s.poly;
            g.c.iter_mut().for_each(|x| *x *= ratio);
            exact::project_segment(&g, shape, s.a, s.b, mu);
        }
    }

    /// Adds the last tick's moments of a sub-octave square: the flip-flop chain clocked by
    /// the core's wraps, `+1` while `count mod 2n < n`, else `−1` (`n = 1`: one octave down;
    /// `n = 2`: two). Its edges are the core's reset times, located on the phase polynomial.
    pub fn project_sub(&self, n: i64, mu: &mut Moments) {
        let level = |c: i64| if c.rem_euclid(2 * n) < n { 1.0 } else { -1.0 };
        let mut t = 0.0;
        let mut c = self.count0;
        for &(u, after) in &self.wraps {
            exact::poly_piece(mu, t, u, &[level(c)], 0.0, 1.0);
            t = u;
            c = after;
        }
        exact::poly_piece(mu, t, 1.0, &[level(c)], 0.0, 1.0);
    }
}

/// Times in `(a, b)` at which `g` crosses `value`, appended in increasing order.
fn crossings(g: &PhasePoly, a: f64, b: f64, value: f64, out: &mut [f64; 12], n: &mut usize) {
    let mut cuts = [0.0; 9];
    cuts[0] = a;
    let mut m = 1;
    exact::turning_points(g, a, b, &mut cuts, &mut m);
    cuts[m] = b;
    for w in cuts[..=m].windows(2) {
        let (da, db) = (g.eval(w[0]) - value, g.eval(w[1]) - value);
        if ((da < 0.0 && db > 0.0) || (da > 0.0 && db < 0.0)) && *n < out.len() {
            out[*n] = exact::solve_on_arc(g, value, w[0], w[1]);
            *n += 1;
        }
    }
}

/// The sine-phased triangle: 0 at `θ = 0`, `+1` at `¼`, `−1` at `¾`.
#[inline]
fn tri_sine_phase(theta: f64) -> f64 {
    let x = theta - theta.floor();
    if x < 0.25 {
        4.0 * x
    } else if x < 0.75 {
        2.0 - 4.0 * x
    } else {
        4.0 * x - 4.0
    }
}

/// The differential-pair shaper's transfer on the sine-phased triangle.
pub fn shaped_sine(theta: f64, drive: f64) -> f64 {
    (drive * tri_sine_phase(theta)).tanh() / drive.tanh()
}

/// The shaped sine as a smooth function: its Fourier series cut after the 9th harmonic
/// (the shaper is odd and quarter-wave symmetric, so only odd sine harmonics appear).
/// The corners at the peaks are what the cut removes; their harmonics above the 9th are
/// under −50 dB. This is the form for a network's right-hand side, where a corner costs
/// the collocation its order; the audible output keeps the exact [`shaped_sine`].
#[derive(Clone, Copy, Debug)]
pub struct ShaperSeries {
    /// Amplitudes of harmonics 1, 3, 5, 7, 9.
    pub b: [f64; 5],
}

impl ShaperSeries {
    pub fn new(drive: f64) -> Self {
        // quarter-wave: b_n = 8 ∫₀^{¼} S(θ) sin(2πnθ) dθ, by Gauss–Legendre (smooth there)
        let (xs, ws) = exact::gauss_legendre(32);
        let mut b = [0.0; 5];
        for (i, bn) in b.iter_mut().enumerate() {
            let n = (2 * i + 1) as f64;
            for (x, w) in xs.iter().zip(&ws) {
                let th = 0.125 * (x + 1.0);
                *bn += 8.0 * 0.125 * w * shaped_sine(th, drive) * (TAU * n * th).sin();
            }
        }
        Self { b }
    }

    #[inline]
    pub fn eval(&self, theta: f64) -> f64 {
        // sin(nx) for odd n from sin x and cos 2x (Chebyshev recurrence in steps of 2)
        let x = theta - theta.floor();
        let (s1, c2) = (crate::simd::sin_cycles(x), crate::simd::sin_cycles(2.0 * x + 0.25));
        let mut acc = self.b[0] * s1;
        let (mut prev, mut cur) = (-s1, s1); // sin(−x), sin(x)
        for bn in &self.b[1..] {
            let next = 2.0 * c2 * cur - prev;
            acc += bn * next;
            prev = cur;
            cur = next;
        }
        acc
    }
}

fn project_wave(s: &Segment, wave: &CoreWave, mu: &mut Moments) {
    let g = &s.poly;
    let (a, b) = (s.a, s.b);
    if b <= a {
        return;
    }
    // pieces between the waveform's own breakpoints on this segment
    let mut br = [0.0; 12];
    let mut n = 0;
    let each = |br: &[f64], f: &mut dyn FnMut(f64, f64)| {
        let mut lo = a;
        for &x in br {
            if x > lo {
                f(lo, x);
                lo = x;
            }
        }
        if b > lo {
            f(lo, b);
        }
    };
    match *wave {
        CoreWave::Saw => {
            let mut f = g.c.map(|x| 2.0 * x);
            f[0] -= 1.0;
            exact::poly_piece(mu, a, b, &f, g.a, g.inv_l);
        }
        CoreWave::CurvedSaw { k } => {
            if k.abs() < 1e-9 {
                return project_wave(s, &CoreWave::Saw, mu);
            }
            let e = 1.0 - (-k).exp();
            let norm = 2.0 / e;
            // mean of the ramp over θ ∈ [0, 1]
            let mean = norm * (1.0 - e / k) - 1.0;
            exact::smooth(mu, a, b, exact::max_rate(g, a, b) * (1.0 + k.abs()), &|u| norm * (1.0 - (-k * g.eval(u)).exp()) - 1.0 - mean);
        }
        CoreWave::Pulse { duty } => {
            let d = duty.on_domain(g.a, g.inv_l);
            let mut psi = *g;
            for i in 0..8 {
                psi.c[i] -= d.c[i];
            }
            crossings(&psi, a, b, 0.0, &mut br, &mut n);
            each(&br[..n], &mut |lo, hi| {
                let level = if psi.eval(0.5 * (lo + hi)) < 0.0 { 1.0 } else { -1.0 };
                exact::poly_piece(mu, lo, hi, &[level], 0.0, 1.0);
            });
        }
        CoreWave::Triangle => {
            crossings(g, a, b, 0.5, &mut br, &mut n);
            each(&br[..n], &mut |lo, hi| {
                let rising = g.eval(0.5 * (lo + hi)) < 0.5;
                let mut f = g.c.map(|x| if rising { 4.0 * x } else { -4.0 * x });
                f[0] += if rising { -1.0 } else { 3.0 };
                exact::poly_piece(mu, lo, hi, &f, g.a, g.inv_l);
            });
        }
        CoreWave::ShapedSine { drive } => {
            crossings(g, a, b, 0.25, &mut br, &mut n);
            crossings(g, a, b, 0.75, &mut br, &mut n);
            br[..n].sort_unstable_by(f64::total_cmp);
            each(&br[..n], &mut |lo, hi| {
                exact::smooth(mu, lo, hi, exact::max_rate(g, lo, hi) * 4.0 * (1.0 + drive), &|u| shaped_sine(g.eval(u), drive));
            });
        }
        CoreWave::Sine => exact::smooth(mu, a, b, exact::max_rate(g, a, b), &|u| (TAU * g.eval(u)).sin()),
    }
}

/// Slow pitch drift of one voice: a fixed sum of low-frequency sines with a `1/f` power
/// spectrum between 0.03 and 6 Hz and seeded phases. It is an analytic function of time, so
/// it enters a frequency law without costing the collocation any accuracy.
#[derive(Clone, Debug)]
pub struct Drift {
    terms: [(f64, f64, f64); 8],
}

impl Drift {
    /// `cents_rms`: the drift's RMS size in cents.
    pub fn new(seed: u64, cents_rms: f64) -> Self {
        let mut r = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
        let mut next = || {
            r ^= r << 13;
            r ^= r >> 7;
            r ^= r << 17;
            (r >> 11) as f64 / (1u64 << 53) as f64
        };
        let mut terms = [(0.0, 0.0, 0.0); 8];
        let mut power = 0.0;
        for (i, t) in terms.iter_mut().enumerate() {
            // log-spaced, each nudged off the grid so that no two voices share a rate
            let f = 0.03 * (6.0_f64 / 0.03).powf((i as f64 + 0.6 * next()) / 8.0);
            let amp = 1.0 / f.sqrt();
            *t = (f, amp, TAU * next());
            power += 0.5 * amp * amp;
        }
        let k = cents_rms / power.sqrt();
        terms.iter_mut().for_each(|t| t.1 *= k);
        Self { terms }
    }

    /// Rate (Hz), size (cents) and phase (radians) of each sine.
    pub(crate) fn terms(&self) -> &[(f64, f64, f64); 8] {
        &self.terms
    }

    /// Drift in cents at time `t` (seconds).
    pub fn cents(&self, t: f64) -> f64 {
        self.terms.iter().map(|&(f, a, p)| a * (TAU * f * t + p).sin()).sum()
    }

    /// The factor to multiply a frequency by at time `t` (seconds).
    pub fn ratio(&self, t: f64) -> f64 {
        (self.cents(t) * (std::f64::consts::LN_2 / 1200.0)).exp()
    }
}

/// The frequency a core with reset time `tau` (seconds) actually runs at when driven at `f`
/// Hz: `f/(1 + |f|τ)`. A network of such cores uses this as each oscillator's rate so that
/// the flattening feeds back through the cross-modulation.
#[inline]
pub fn flattened(f: f64, tau: f64) -> f64 {
    f / (1.0 + f.abs() * tau)
}

/// The thru-zero gain mismatch as a smooth rate law for a network's right-hand side:
/// `f + a·√(f² + ε²)`, which tends to `(1 ± a)·f` away from zero. (A [`AnalogCore`] applies
/// the sharp form exactly; inside an ODE the corner is rounded over `ε` Hz.)
#[inline]
pub fn tz_mismatch(f: f64, a: f64, eps: f64) -> f64 {
    f + a * (f * f + eps * eps).sqrt()
}
