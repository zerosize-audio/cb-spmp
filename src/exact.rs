//! CB-SPMP v3 exact projection core.
//!
//! Each 2x tick carries a **phase polynomial** `φ(u) = Σ c_k u^k`, `u ∈ [0, 1]`, of degree
//! ≤ 5 (cycles; it may run backwards: thru-zero). The tick's Legendre moments
//! `μ_d = ∫₀¹ P_d(2u − 1) · W(φ(u)) du` are computed by splitting `[0, 1]` at every event
//! (wrap, corner, pulse edge, hard-sync reset, folder kink) located on the **true** phase
//! polynomial, and integrating each smooth piece:
//!
//! * piecewise-linear waveforms (saw, triangle, pulse with linear width and PAM): on each
//!   piece the integrand is a polynomial of degree ≤ 7 + 5 = 12, so 7-point Gauss–Legendre
//!   (exact to degree 13) gives the moment **exactly** (up to rounding);
//! * smooth waveforms (sine) and the folder between its kinks: Gauss–Legendre on
//!   sub-pieces short enough (≤ 1/4 cycle of phase, scaled by drive) to converge to rounding.
//!
//! Where the phase polynomial comes from:
//! * [`PhasePoly::from_stencil`]: the v2.2 C² stencil (cubic ω through four sampled knots);
//! * [`PhasePoly::hermite`]: quintic Hermite from φ, ω, dω/dt at both tick ends; with
//!   [`PhaseClock`] (an analytic frequency law), [`LorentzSelfTzfm`] and [`CrossTzfmPair`]
//!   (feedback ODEs integrated by RK4 inside the tick), the trajectory error is O(h⁶).

use crate::{legendre_p8, IntraSamplePhase, TzSyncMode, Vec8};
use std::f64::consts::TAU;

/// Phase polynomial over one tick, `φ(u) = Σ c[k] u^k`, cycles.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PhasePoly {
    pub c: [f64; 8],
}

impl PhasePoly {
    #[inline]
    pub fn eval(&self, u: f64) -> f64 {
        self.c.iter().rev().fold(0.0, |acc, ck| acc.mul_add(u, *ck))
    }
    /// dφ/du (cycles per tick).
    #[inline]
    pub fn rate(&self, u: f64) -> f64 {
        (1..8).rev().fold(0.0, |acc, k| acc.mul_add(u, k as f64 * self.c[k]))
    }
    /// Cubic Hermite interpolant of (value, d/du) at u = 0 and u = 1.
    pub fn hermite3(y0: f64, d0: f64, y1: f64, d1: f64) -> Self {
        let dy = y1 - y0;
        Self { c: [y0, d0, 3.0 * dy - 2.0 * d0 - d1, -2.0 * dy + d0 + d1, 0.0, 0.0, 0.0, 0.0] }
    }

    /// Quintic Hermite interpolant of (φ, ω, dω/du) at u = 0 and u = 1.
    pub fn hermite(phi0: f64, w0: f64, a0: f64, phi1: f64, w1: f64, a1: f64) -> Self {
        let (c0, c1, c2) = (phi0, w0, 0.5 * a0);
        let d0 = phi1 - (c0 + c1 + c2);
        let d1 = w1 - (c1 + 2.0 * c2);
        let d2 = a1 - 2.0 * c2;
        Self {
            c: [
                c0,
                c1,
                c2,
                10.0 * d0 - 4.0 * d1 + 0.5 * d2,
                -15.0 * d0 + 7.0 * d1 - d2,
                6.0 * d0 - 3.0 * d1 + 0.5 * d2,
                0.0,
                0.0,
            ],
        }
    }

    /// The v2.2 quartic `φ(v) = φ_mid + ω_mid v + α1 v²/2 + α2 v³/6 + α3 v⁴/24`, `v = u − ½`,
    /// re-expanded in `u`.
    pub fn from_stencil(p: &IntraSamplePhase) -> Self {
        let e = [p.phi_mid, p.w_mid, 0.5 * p.a1, p.a2 / 6.0, p.a3 / 24.0];
        // Taylor shift: coefficients of Σ e_k (u − ½)^k
        let mut c = [0.0; 8];
        let binom = [[1.0, 0.0, 0.0, 0.0, 0.0], [1.0, 1.0, 0.0, 0.0, 0.0], [1.0, 2.0, 1.0, 0.0, 0.0], [1.0, 3.0, 3.0, 1.0, 0.0], [1.0, 4.0, 6.0, 4.0, 1.0]];
        for (k, ek) in e.iter().enumerate() {
            for j in 0..=k {
                c[j] += ek * binom[k][j] * (-0.5_f64).powi((k - j) as i32);
            }
        }
        c[0] = p.phi_start; // exact by construction; removes rounding drift
        Self { c }
    }

    pub fn shifted(&self, offset: f64) -> Self {
        let mut s = *self;
        s.c[0] += offset;
        s
    }
}

// ------------------------------------------------------------------ quadrature

const GL7_X: [f64; 7] = [
    -0.949_107_912_342_758_5, -0.741_531_185_599_394_4, -0.405_845_151_377_397_2, 0.0,
    0.405_845_151_377_397_2, 0.741_531_185_599_394_4, 0.949_107_912_342_758_5,
];
const GL7_W: [f64; 7] = [
    0.129_484_966_168_869_7, 0.279_705_391_489_276_7, 0.381_830_050_505_118_9, 0.417_959_183_673_469_4,
    0.381_830_050_505_118_9, 0.279_705_391_489_276_7, 0.129_484_966_168_869_7,
];

/// `μ_d += ∫_a^b P_d(2u − 1) f(u) du` by 7-point Gauss–Legendre (exact to degree 13).
#[inline]
fn gl7(mu: &mut Vec8, a: f64, b: f64, f: &dyn Fn(f64) -> f64) {
    if b <= a {
        return;
    }
    let (c, h) = (0.5 * (a + b), 0.5 * (b - a));
    for i in 0..7 {
        let u = c + h * GL7_X[i];
        let w = h * GL7_W[i] * f(u);
        let p = legendre_p8(2.0 * u - 1.0);
        for d in 0..8 {
            mu.0[d] = p[d].mul_add(w, mu.0[d]);
        }
    }
}

// ------------------------------------------------------------------ root finding

/// Roots of `dg/du` in (a, b) where it changes sign (the turning points of g), found by
/// dense sampling and bisection, appended in increasing order.
fn turning_points(g: &PhasePoly, a: f64, b: f64, out: &mut Vec<f64>) {
    const N: usize = 32;
    let mut u0 = a;
    let mut r0 = g.rate(a);
    for i in 1..=N {
        let u1 = a + (b - a) * i as f64 / N as f64;
        let r1 = g.rate(u1);
        if (r0 < 0.0 && r1 > 0.0) || (r0 > 0.0 && r1 < 0.0) {
            let (mut lo, mut hi, mut rlo) = (u0, u1, r0);
            for _ in 0..64 {
                let m = 0.5 * (lo + hi);
                let rm = g.rate(m);
                if (rm < 0.0) == (rlo < 0.0) {
                    lo = m;
                    rlo = rm;
                } else {
                    hi = m;
                }
                if hi - lo < 1e-16 {
                    break;
                }
            }
            out.push(0.5 * (lo + hi));
        }
        u0 = u1;
        r0 = r1;
    }
}

/// Solves `g(u) = target` on a monotone arc `[a, b]` that brackets it: Newton, safeguarded
/// by bisection.
fn solve_on_arc(g: &PhasePoly, target: f64, a: f64, b: f64) -> f64 {
    let (mut lo, mut hi) = (a, b);
    let inc = g.eval(b) >= g.eval(a);
    let mut u = 0.5 * (a + b);
    for _ in 0..60 {
        let f = g.eval(u) - target;
        if (f < 0.0) == inc { lo = u } else { hi = u }
        let r = g.rate(u);
        let mut next = if r != 0.0 { u - f / r } else { 0.5 * (lo + hi) };
        if !(next > lo && next < hi) {
            next = 0.5 * (lo + hi);
        }
        if (next - u).abs() < 1e-16 || hi - lo < 1e-16 {
            return next;
        }
        u = next;
    }
    u
}

/// All `u ∈ (a, b)` with `g(u) ∈ {n + off : n ∈ ℤ, off ∈ offsets}`, appended (unsorted).
fn level_crossings(g: &PhasePoly, a: f64, b: f64, offsets: &[f64], out: &mut Vec<f64>) {
    let mut cuts = vec![a];
    turning_points(g, a, b, &mut cuts);
    cuts.push(b);
    for w in cuts.windows(2) {
        let (ua, ub) = (w[0], w[1]);
        let (ga, gb) = (g.eval(ua), g.eval(ub));
        let (lo, hi) = (ga.min(gb), ga.max(gb));
        for &off in offsets {
            let mut n = (lo - off).ceil();
            while n + off < hi {
                let v = n + off;
                if v > lo {
                    out.push(solve_on_arc(g, v, ua, ub));
                }
                n += 1.0;
            }
        }
    }
}

// ------------------------------------------------------------------ waveforms

/// Waveform rendered by [`project_tick`].
#[derive(Clone, Copy, Debug)]
pub enum Shape {
    /// `2 frac(φ) − 1`.
    Saw,
    /// Rising −1 → 1 on `[0, sym)`, falling on `[sym, 1)`.
    Triangle { sym: f64 },
    /// Pulse high for `frac(φ) < d(u)`, times the PAM gain `a(u)`; `d` and `a` are
    /// polynomials in `u` (e.g. [`PhasePoly::hermite3`] of the control laws).
    /// `dc_balanced`: levels `2(1 − d), −2d` (zero mean); else `±1`.
    Pulse { duty: PhasePoly, pam: PhasePoly, dc_balanced: bool },
    /// `sin 2πφ`.
    Sine,
    /// `buchla259_fold_scalar(drive(u) · sin 2πφ + bias)`, drive linear across the tick.
    Folder { drive0: f64, drive1: f64, bias: f64 },
}

/// Max |dφ/du| over the tick (sampled).
fn max_rate(g: &PhasePoly) -> f64 {
    (0..=8).map(|i| g.rate(i as f64 / 8.0).abs()).fold(0.0, f64::max)
}

/// Moments of one tick of `shape` on phase `g`, with hard-sync events `(u, φ_init)`:
/// at each `u` the phase jumps to `φ_init` and continues with the same velocity.
/// Returns the moments and the phase at `u = 1` after the resets (unwrapped).
pub fn project_tick(g: &PhasePoly, shape: &Shape, sync: &[(f64, f64)]) -> (Vec8, f64) {
    let mut mu = Vec8::default();
    let mut seg_start = 0.0;
    let mut offset = 0.0;
    let mut cur = *g;
    for &(us, phi_init) in sync {
        if us > seg_start && us < 1.0 {
            project_segment(&cur, shape, seg_start, us, &mut mu);
            offset = phi_init - g.eval(us);
            cur = g.shifted(offset);
            seg_start = us;
        }
    }
    project_segment(&cur, shape, seg_start, 1.0, &mut mu);
    (mu, g.eval(1.0) + offset)
}

fn project_segment(g: &PhasePoly, shape: &Shape, a: f64, b: f64, mu: &mut Vec8) {
    if b - a <= 0.0 {
        return;
    }
    let mut br = vec![a];
    match *shape {
        Shape::Saw => level_crossings(g, a, b, &[0.0], &mut br),
        Shape::Triangle { sym } => level_crossings(g, a, b, &[0.0, sym], &mut br),
        Shape::Pulse { duty, .. } => {
            level_crossings(g, a, b, &[0.0], &mut br);
            let mut psi = *g;
            for k in 0..8 {
                psi.c[k] -= duty.c[k];
            }
            level_crossings(&psi, a, b, &[0.0], &mut br);
        }
        Shape::Sine => {}
        Shape::Folder { drive0, drive1, bias } => folder_kinks(g, drive0, drive1, bias, a, b, &mut br),
    }
    br.push(b);
    br.sort_by(f64::total_cmp);

    for w in br.windows(2) {
        let (pa, pb) = (w[0], w[1]);
        if pb <= pa {
            continue;
        }
        let m = 0.5 * (pa + pb);
        match *shape {
            Shape::Saw => {
                // 2(φ − k) − 1
                let k = g.eval(m).floor();
                let mut f = g.c;
                f.iter_mut().for_each(|x| *x *= 2.0);
                f[0] -= 2.0 * k + 1.0;
                poly_piece(mu, pa, pb, &f);
            }
            Shape::Triangle { sym } => {
                let pm = g.eval(m);
                let k = pm.floor();
                let (scale, off) = if pm - k < sym {
                    (2.0 / sym, -1.0 - 2.0 * k / sym)
                } else {
                    (-2.0 / (1.0 - sym), 1.0 + 2.0 * (k + sym) / (1.0 - sym))
                };
                let mut f = g.c;
                f.iter_mut().for_each(|x| *x *= scale);
                f[0] += off;
                poly_piece(mu, pa, pb, &f);
            }
            Shape::Pulse { duty, pam, dc_balanced } => {
                let pm = g.eval(m);
                let high = pm - pm.floor() < duty.eval(m);
                // level(u) · a(u), level ∈ {2(1 − d), −2d, ±1}
                let mut lvl = [0.0; 8];
                match (high, dc_balanced) {
                    (true, true) => {
                        lvl = duty.c.map(|x| -2.0 * x);
                        lvl[0] += 2.0;
                    }
                    (false, true) => lvl = duty.c.map(|x| -2.0 * x),
                    (true, false) => lvl[0] = 1.0,
                    (false, false) => lvl[0] = -1.0,
                }
                let mut f = [0.0; 15];
                for (i, li) in lvl.iter().enumerate() {
                    for (j, aj) in pam.c.iter().enumerate() {
                        f[i + j] += li * aj;
                    }
                }
                poly_piece(mu, pa, pb, &f);
            }
            Shape::Sine => smooth(mu, pa, pb, max_rate(g), &|u| (TAU * g.eval(u)).sin()),
            Shape::Folder { drive0, drive1, bias } => smooth(mu, pa, pb, max_rate(g) * (1.0 + drive0.max(drive1)), &|u| {
                let drive = drive0 + (drive1 - drive0) * u;
                crate::buchla259_fold_scalar(drive.mul_add((TAU * g.eval(u)).sin(), bias))
            }),
        }
    }
}

/// `μ_d += ∫_a^b P_d(2u − 1) f(u) du` for a polynomial `f(u) = Σ f[k] u^k`, **exactly**:
/// re-centred at the midpoint `m` (`u = m + v`, `v ∈ [−h, h]`), the product
/// `P_d(2m − 1 + 2v) · f(m + v)` is a polynomial in `v` whose integral over `[−h, h]` keeps
/// only even powers: `Σ_k 2 c_{2k} h^{2k+1} / (2k + 1)` (EngineProofs: `poly_integral_symm`,
/// `integral_shift`). No quadrature rule is involved.
fn poly_piece(mu: &mut Vec8, a: f64, b: f64, f: &[f64]) {
    if b <= a {
        return;
    }
    let (m, h) = (0.5 * (a + b), 0.5 * (b - a));
    let fv = taylor_shift(f, m);
    // Legendre P_d(x0 + 2v) as polynomials in v by the three-term recurrence
    let x0 = 2.0 * m - 1.0;
    let mut p_prev = [0.0; 8];
    let mut p_cur = [0.0; 8];
    p_prev[0] = 1.0; // P_0
    p_cur[0] = x0; // P_1 = x0 + 2v
    p_cur[1] = 2.0;
    // even-power integrals of v^k over [−h, h]
    let deg = fv.len() + 8;
    let mut iv = vec![0.0; deg];
    let mut hp = h;
    for k in 0..deg {
        if k % 2 == 0 {
            iv[k] = 2.0 * hp / (k + 1) as f64;
        }
        hp *= h;
    }
    let dot = |p: &[f64; 8]| {
        let mut s = 0.0;
        for (i, pi) in p.iter().enumerate() {
            if *pi != 0.0 {
                for (j, fj) in fv.iter().enumerate() {
                    s = (pi * fj).mul_add(iv[i + j], s);
                }
            }
        }
        s
    };
    mu.0[0] += dot(&p_prev);
    mu.0[1] += dot(&p_cur);
    for n in 1..7 {
        // P_{n+1} = ((2n+1) x P_n − n P_{n−1}) / (n+1), x = x0 + 2v
        let mut next = [0.0; 8];
        for i in 0..8 {
            let xp = x0 * p_cur[i] + if i > 0 { 2.0 * p_cur[i - 1] } else { 0.0 };
            next[i] = ((2 * n + 1) as f64 * xp - n as f64 * p_prev[i]) / (n + 1) as f64;
        }
        p_prev = p_cur;
        p_cur = next;
        mu.0[n + 1] += dot(&p_cur);
    }
}

/// Coefficients of `f(m + v)` in `v` (synthetic division / Horner).
fn taylor_shift(f: &[f64], m: f64) -> Vec<f64> {
    let mut c = f.to_vec();
    let n = c.len();
    for i in 0..n {
        for j in (i..n - 1).rev() {
            c[j] += m * c[j + 1];
        }
    }
    c
}

/// Gauss–Legendre on sub-pieces of at most a quarter cycle of the integrand's phase.
fn smooth(mu: &mut Vec8, a: f64, b: f64, rate: f64, f: &dyn Fn(f64) -> f64) {
    let n = ((rate * (b - a) / 0.25).ceil() as usize).clamp(1, 512);
    let h = (b - a) / n as f64;
    for i in 0..n {
        gl7(mu, a + i as f64 * h, a + (i + 1) as f64 * h, f);
    }
}

/// x-levels at which `buchla259_fold_scalar(x)` has a kink (cell thresholds, cell clips at
/// ±3, final clip at |0.55·acc| = 3).
fn folder_levels() -> &'static [f64] {
    static L: std::sync::OnceLock<Vec<f64>> = std::sync::OnceLock::new();
    L.get_or_init(|| {
        const THRESH: [f64; 5] = [1.0, 2.15, 3.45, 4.85, 6.35];
        const SLOPE: [f64; 5] = [2.6, 2.4, 2.3, 2.2, 2.1];
        const WEIGHT: [f64; 5] = [-1.85, 1.75, -1.70, 1.65, -1.60];
        let mut v = Vec::new();
        for i in 0..5 {
            for s in [1.0, -1.0] {
                v.push(s * THRESH[i]);
                v.push(s * (THRESH[i] + 3.0 / SLOPE[i]));
            }
        }
        // final clip: 0.55·acc(x) = ±3, acc as in buchla259_fold_scalar
        let clip = |u: f64| {
            let uc = u.clamp(-3.0, 3.0);
            let u2 = uc * uc;
            uc * (27.0 + u2) / (27.0 + 9.0 * u2)
        };
        let acc = |x: f64| {
            let mut a = 0.45 * x;
            for i in 0..5 {
                a += WEIGHT[i] * (clip((x - THRESH[i]).max(0.0) * SLOPE[i]) + clip((x + THRESH[i]).min(0.0) * SLOPE[i]));
            }
            0.55 * a
        };
        let n = 400_000;
        for lvl in [3.0, -3.0] {
            let mut x0 = -20.0;
            let mut f0 = acc(x0) - lvl;
            for i in 1..=n {
                let x1 = -20.0 + 40.0 * i as f64 / n as f64;
                let f1 = acc(x1) - lvl;
                if (f0 < 0.0) != (f1 < 0.0) {
                    let (mut lo, mut hi) = (x0, x1);
                    for _ in 0..80 {
                        let m = 0.5 * (lo + hi);
                        if (acc(m) - lvl < 0.0) == (f0 < 0.0) { lo = m } else { hi = m }
                    }
                    v.push(0.5 * (lo + hi));
                }
                x0 = x1;
                f0 = f1;
            }
        }
        v.sort_by(f64::total_cmp);
        v
    })
}

/// Times in (a, b) where `drive·sin 2πφ(u) + bias` crosses a folder kink level.
fn folder_kinks(g: &PhasePoly, drive0: f64, drive1: f64, bias: f64, a: f64, b: f64, out: &mut Vec<f64>) {
    let drive = drive0.max(drive1);
    let x = |u: f64| (drive0 + (drive1 - drive0) * u).mul_add((TAU * g.eval(u)).sin(), bias);
    let n = ((max_rate(g) * (b - a) * 64.0).ceil() as usize).clamp(16, 4096);
    for &lvl in folder_levels() {
        if lvl.abs() > drive + bias.abs() + 1e-9 {
            continue;
        }
        let mut u0 = a;
        let mut f0 = x(a) - lvl;
        for i in 1..=n {
            let u1 = a + (b - a) * i as f64 / n as f64;
            let f1 = x(u1) - lvl;
            if (f0 < 0.0) != (f1 < 0.0) {
                let (mut lo, mut hi) = (u0, u1);
                for _ in 0..64 {
                    let m = 0.5 * (lo + hi);
                    if (x(m) - lvl < 0.0) == (f0 < 0.0) { lo = m } else { hi = m }
                    if hi - lo < 1e-16 {
                        break;
                    }
                }
                out.push(0.5 * (lo + hi));
            }
            u0 = u1;
            f0 = f1;
        }
    }
}

/// Hard-sync events of a leader: every crossing of an integer (a period boundary) inside
/// the tick, in time order; `RisingEdgeOnly` keeps forward crossings only. Each event
/// resets the follower to `phi_init`.
pub fn sync_events(leader: &PhasePoly, phi_init: f64, mode: TzSyncMode, out: &mut Vec<(f64, f64)>) {
    let mut c = Vec::new();
    level_crossings(leader, 0.0, 1.0, &[0.0], &mut c);
    c.sort_by(f64::total_cmp);
    for u in c {
        if u > 0.0 && u < 1.0 && (mode == TzSyncMode::Bidirectional || leader.rate(u) > 0.0) {
            out.push((u, phi_init));
        }
    }
}

// ------------------------------------------------------------------ control sources

/// Tracks a phase driven by an analytic frequency law `ω(t)` (cycles per tick, `t` in
/// ticks) and its derivative, and emits the quintic Hermite phase of each tick.
#[derive(Clone, Copy, Debug, Default)]
pub struct PhaseClock {
    pub phi: f64,
}

impl PhaseClock {
    /// Phase polynomial over `[t0, t0 + 1]`; `law(t) = (ω, dω/dt)`.
    pub fn tick(&mut self, t0: f64, law: &dyn Fn(f64) -> (f64, f64)) -> PhasePoly {
        let (w0, a0) = law(t0);
        let (w1, a1) = law(t0 + 1.0);
        // ∫ ω over the tick: GL7 on two halves
        let mut inc = 0.0;
        for (a, b) in [(0.0, 0.5), (0.5, 1.0)] {
            let (c, h) = (0.5 * (a + b), 0.5 * (b - a));
            for i in 0..7 {
                inc += h * GL7_W[i] * law(t0 + c + h * GL7_X[i]).0;
            }
        }
        let phi0 = self.phi;
        self.phi = (phi0 + inc).rem_euclid(1.0);
        PhasePoly::hermite(phi0, w0, a0, phi0 + inc, w1, a1)
    }
}

// ------------------------------------------------------------------ collocation

/// Number of Gauss–Legendre collocation stages per tick.
pub const COLLOCATION_STAGES: usize = 7;

struct Colloc {
    /// stage times on [0, 1]
    c: [f64; COLLOCATION_STAGES],
    /// `w[j][k]`: coefficient of `u^k` in `∫₀^u ℓ_j` (ℓ_j the Lagrange basis on `c`)
    w: [[f64; 8]; COLLOCATION_STAGES],
    /// `a[i][j] = ∫₀^{c_i} ℓ_j`
    a: [[f64; COLLOCATION_STAGES]; COLLOCATION_STAGES],
}

fn colloc() -> &'static Colloc {
    static C: std::sync::OnceLock<Colloc> = std::sync::OnceLock::new();
    C.get_or_init(|| {
        let c = GL7_X.map(|x| 0.5 * (x + 1.0));
        let mut w = [[0.0; 8]; COLLOCATION_STAGES];
        for j in 0..COLLOCATION_STAGES {
            // ℓ_j(u) = Π_{m≠j} (u − c_m)/(c_j − c_m), expanded in monomials
            let mut poly = vec![1.0];
            let mut den = 1.0;
            for m in 0..COLLOCATION_STAGES {
                if m != j {
                    let mut next = vec![0.0; poly.len() + 1];
                    for (k, pk) in poly.iter().enumerate() {
                        next[k + 1] += pk;
                        next[k] -= c[m] * pk;
                    }
                    poly = next;
                    den *= c[j] - c[m];
                }
            }
            for (k, pk) in poly.iter().enumerate() {
                w[j][k + 1] = pk / den / (k + 1) as f64;
            }
        }
        let mut a = [[0.0; COLLOCATION_STAGES]; COLLOCATION_STAGES];
        for i in 0..COLLOCATION_STAGES {
            for j in 0..COLLOCATION_STAGES {
                a[i][j] = (1..8).rev().fold(0.0, |acc, k| (acc + w[j][k]) * c[i]);
            }
        }
        Colloc { c, w, a }
    })
}

/// One tick of `dy/du = f(u, y)`, `y ∈ ℝ²`, by `s = 5`-stage Gauss–Legendre collocation:
/// the solution on the tick is the degree-5 polynomial `y(u) = y₀ + Σ_j K_j ∫₀^u ℓ_j` with
/// `y'(c_i) = f(c_i, y(c_i))` at the Gauss nodes. It is of order 2s = 10 at the tick end,
/// symplectic for Hamiltonian fields, and its first component **is** the tick's phase
/// polynomial. Stage equations by Newton's method (finite-difference Jacobian of `f`).
pub fn collocation_tick(f: &dyn Fn(f64, [f64; 2]) -> [f64; 2], y0: [f64; 2]) -> [PhasePoly; 2] {
    const S: usize = COLLOCATION_STAGES;
    const N: usize = 2 * S;
    let cl = colloc();
    let f0 = f(0.0, y0);
    let mut k = [[0.0; 2]; S];
    for ki in &mut k {
        *ki = f0;
    }
    let stage_y = |k: &[[f64; 2]; S], i: usize| {
        let mut y = y0;
        for j in 0..S {
            y[0] += cl.a[i][j] * k[j][0];
            y[1] += cl.a[i][j] * k[j][1];
        }
        y
    };
    for _ in 0..40 {
        // residual G(K)_i = K_i − f(c_i, Y_i)
        let mut g = [0.0; N];
        let mut jf = [[[0.0; 2]; 2]; S]; // ∂f/∂y at each stage
        for i in 0..S {
            let y = stage_y(&k, i);
            let fy = f(cl.c[i], y);
            g[2 * i] = k[i][0] - fy[0];
            g[2 * i + 1] = k[i][1] - fy[1];
            for v in 0..2 {
                let h = 1e-7 * (1.0 + y[v].abs());
                let mut yp = y;
                let mut ym = y;
                yp[v] += h;
                ym[v] -= h;
                let (fp, fm) = (f(cl.c[i], yp), f(cl.c[i], ym));
                jf[i][0][v] = (fp[0] - fm[0]) / (2.0 * h);
                jf[i][1][v] = (fp[1] - fm[1]) / (2.0 * h);
            }
        }
        let gmax = g.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
        // Jacobian dG/dK: I − J_i a_ij
        let mut m = [[0.0; N]; N];
        for i in 0..S {
            for j in 0..S {
                for r in 0..2 {
                    for v in 0..2 {
                        m[2 * i + r][2 * j + v] = (if i == j && r == v { 1.0 } else { 0.0 }) - jf[i][r][v] * cl.a[i][j];
                    }
                }
            }
        }
        let dk = solve(m, g);
        let mut step = 0.0_f64;
        for i in 0..S {
            k[i][0] -= dk[2 * i];
            k[i][1] -= dk[2 * i + 1];
            step = step.max(dk[2 * i].abs()).max(dk[2 * i + 1].abs());
        }
        if step < 1e-17 || gmax < 1e-18 {
            break;
        }
    }
    let mut out = [PhasePoly::default(); 2];
    for v in 0..2 {
        out[v].c[0] = y0[v];
        for j in 0..S {
            for p in 1..8 {
                out[v].c[p] += k[j][v] * cl.w[j][p];
            }
        }
    }
    out
}

/// Gaussian elimination with partial pivoting.
fn solve<const N: usize>(mut m: [[f64; N]; N], mut b: [f64; N]) -> [f64; N] {
    for col in 0..N {
        let piv = (col..N).max_by(|&x, &y| m[x][col].abs().total_cmp(&m[y][col].abs())).unwrap();
        m.swap(col, piv);
        b.swap(col, piv);
        for r in col + 1..N {
            let fct = m[r][col] / m[col][col];
            for c in col..N {
                m[r][c] -= fct * m[col][c];
            }
            b[r] -= fct * b[col];
        }
    }
    let mut x = [0.0; N];
    for r in (0..N).rev() {
        let mut acc = b[r];
        for c in r + 1..N {
            acc -= m[r][c] * x[c];
        }
        x[r] = acc / m[r][r];
    }
    x
}

/// Lorentz-bounded inertial self-TZFM (MATH_SPEC §4.1) as the ODE it discretises:
/// `dφ/dt = ω_c + v(p)`, `dp/dt = (β(t)·sin 2πφ − p)/τ_d`, `v(p) = p/√(1 + (p/Ω)²)`,
/// solved per tick by [`collocation_tick`]; the collocation polynomial of φ is the tick's
/// phase.
#[derive(Clone, Copy, Debug, Default)]
pub struct LorentzSelfTzfm {
    pub phi: f64,
    pub p: f64,
}

impl LorentzSelfTzfm {
    pub fn tick(&mut self, omega_c: f64, beta0: f64, beta1: f64, tau: f64, omega_max: f64) -> PhasePoly {
        let f = |s: f64, y: [f64; 2]| {
            let beta = beta0 + (beta1 - beta0) * s;
            [omega_c + y[1] / (1.0 + (y[1] / omega_max).powi(2)).sqrt(), (beta * (TAU * y[0]).sin() - y[1]) / tau]
        };
        let [g, gp] = collocation_tick(&f, [self.phi, self.p]);
        self.phi = g.eval(1.0).rem_euclid(1.0);
        self.p = gp.eval(1.0);
        g
    }
}

/// Two cross-coupled thru-zero FM operators (MATH_SPEC §4.2) as their ODE:
/// `dφ_A/dt = ω_A + β_BA(t) sin 2πφ_B`, `dφ_B/dt = ω_B + β_AB(t) sin 2πφ_A`, solved per tick
/// by [`collocation_tick`] (symplectic: the map preserves phase-space area); returns both
/// ticks' phase polynomials.
#[derive(Clone, Copy, Debug, Default)]
pub struct CrossTzfmPair {
    pub phi_a: f64,
    pub phi_b: f64,
}

impl CrossTzfmPair {
    /// `beta_*` are `(value at tick start, value at tick end)`, linear in between.
    pub fn tick(&mut self, w_a: f64, w_b: f64, beta_ba: (f64, f64), beta_ab: (f64, f64)) -> (PhasePoly, PhasePoly) {
        let lin = |b: (f64, f64), s: f64| b.0 + (b.1 - b.0) * s;
        let f = |s: f64, y: [f64; 2]| [w_a + lin(beta_ba, s) * (TAU * y[1]).sin(), w_b + lin(beta_ab, s) * (TAU * y[0]).sin()];
        let [ga, gb] = collocation_tick(&f, [self.phi_a, self.phi_b]);
        self.phi_a = ga.eval(1.0).rem_euclid(1.0);
        self.phi_b = gb.eval(1.0).rem_euclid(1.0);
        (ga, gb)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// EngineProofs `hermite_interpolates`, on the f64 code: value, rate and its derivative
    /// at both tick ends.
    #[test]
    fn hermite_matches_theorem() {
        let g = PhasePoly::hermite(0.3, 0.7, -0.4, 1.9, 1.3, 0.25);
        let acc = |u: f64| {
            let mut s = 0.0;
            for k in 2..8 {
                s += (k * (k - 1)) as f64 * g.c[k] * u.powi(k as i32 - 2);
            }
            s
        };
        for (got, want) in [
            (g.eval(0.0), 0.3), (g.rate(0.0), 0.7), (acc(0.0), -0.4),
            (g.eval(1.0), 1.9), (g.rate(1.0), 1.3), (acc(1.0), 0.25),
        ] {
            assert!((got - want).abs() < 1e-13, "{got} vs {want}");
        }
    }

    /// EngineProofs `stencil_taylor_shift` + `phi_mid_exact`, on the f64 code: the stencil
    /// quartic re-expanded by `from_stencil` lands on the stencil's own end phase, and
    /// consecutive ticks join (the φ_mid bug broke exactly this).
    #[test]
    fn stencil_poly_is_continuous() {
        let mut st = crate::C2PhaseState::default();
        st.seed(0.0, 0.01);
        let mut prev_end: Option<f64> = None;
        for j in 0..400 {
            let w = 0.01 + 0.2 * (0.05 * j as f64).sin();
            let p = st.step(w);
            let g = PhasePoly::from_stencil(&p);
            let end = g.eval(1.0);
            let d = ((end - p.phi_end + 0.5).rem_euclid(1.0) - 0.5).abs();
            assert!(d < 1e-12, "tick {j}: poly end {end} vs stencil end {}", p.phi_end);
            if let Some(pe) = prev_end {
                let d = ((g.eval(0.0) - pe + 0.5).rem_euclid(1.0) - 0.5).abs();
                assert!(d < 1e-12, "tick {j}: start {} vs previous end {pe}", g.eval(0.0));
            }
            prev_end = Some(end);
        }
    }

    /// The closed-form piece integral agrees with 7-point Gauss–Legendre, which is exact to
    /// degree 13, on random degree-≤6 polynomials and random pieces.
    #[test]
    fn poly_piece_matches_gauss() {
        let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
        let mut rnd = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as f64 / (1u64 << 53) as f64
        };
        for _ in 0..2000 {
            let f: Vec<f64> = (0..7).map(|_| 4.0 * rnd() - 2.0).collect();
            let (x, y) = (rnd(), rnd());
            let (a, b) = (x.min(y), x.max(y));
            let (mut m1, mut m2) = (Vec8::default(), Vec8::default());
            poly_piece(&mut m1, a, b, &f);
            gl7(&mut m2, a, b, &|u| f.iter().rev().fold(0.0, |acc, c| acc * u + c));
            for d in 0..8 {
                assert!((m1.0[d] - m2.0[d]).abs() < 1e-13, "d {d}: {} vs {}", m1.0[d], m2.0[d]);
            }
        }
    }

    /// Fine RK4 of the cross-FM ODE vs the per-tick integrator.
    #[test]
    fn cross_pair_matches_fine_rk4() {
        let (wa, wb, ba, bb) = (0.0055, 0.0082, 0.05, 0.0425);
        let mut pair = CrossTzfmPair::default();
        let mut ends = Vec::new();
        for _ in 0..2000 {
            let (ga, gb) = pair.tick(wa, wb, (ba, ba), (bb, bb));
            ends.push((ga.eval(1.0), gb.eval(1.0)));
        }
        let (mut a, mut b) = (0.0_f64, 0.0_f64);
        let n = 1000;
        let h = 1.0 / n as f64;
        let rhs = |a: f64, b: f64| (wa + ba * (TAU * b).sin(), wb + bb * (TAU * a).sin());
        for t in 0..2000 {
            for _ in 0..n {
                let k1 = rhs(a, b);
                let k2 = rhs(a + 0.5 * h * k1.0, b + 0.5 * h * k1.1);
                let k3 = rhs(a + 0.5 * h * k2.0, b + 0.5 * h * k2.1);
                let k4 = rhs(a + h * k3.0, b + h * k3.1);
                a += h / 6.0 * (k1.0 + 2.0 * k2.0 + 2.0 * k3.0 + k4.0);
                b += h / 6.0 * (k1.1 + 2.0 * k2.1 + 2.0 * k3.1 + k4.1);
            }
            let d = |x: f64, y: f64| ((x - y + 0.5).rem_euclid(1.0) - 0.5).abs();
            assert!(d(ends[t].0, a) < 1e-10 && d(ends[t].1, b) < 1e-10, "tick {t}: {:?} vs {:?}", ends[t], (a, b));
        }
    }
}

#[cfg(test)]
mod cross_case_probe {
    use super::*;
    #[test]
    fn cross_case_phase_at_100ms() {
        let fs2 = 96_000.0;
        let b = |t: f64| 16_000.0 * (t / fs2 / 2.0).clamp(0.0, 1.0) / fs2;
        let mut p = CrossTzfmPair { phi_a: -523.25 / fs2, phi_b: -783.99 / fs2 };
        let mut last = (0.0, 0.0);
        for j in 0..=9600 {
            let t0 = j as f64 - 1.0;
            let (ga, gb) = p.tick(523.25 / fs2, 783.99 / fs2, (b(t0), b(t0 + 1.0)), (0.85 * b(t0), 0.85 * b(t0 + 1.0)));
            last = (ga.eval(1.0).rem_euclid(1.0), gb.eval(1.0).rem_euclid(1.0));
        }
        eprintln!("phases at t = 0.1 s: {last:?} (python RK4: 0.44497363, 0.54944672)");
    }
}
