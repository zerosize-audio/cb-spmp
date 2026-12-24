//! Sampled modulation input.
//!
//! The engine's frequency laws are functions of continuous time. A modulator that arrives
//! as audio samples (another module, a DAW track, the oscillator's own output fed back) has
//! to be turned into one. [`SampledInput`] reconstructs the band-limited signal through the
//! samples with a Kaiser-windowed sinc of half-width `K` samples, held as a polynomial per
//! sample interval (a Farrow structure): on `[m, m + 1)`,
//!
//! ```text
//! x(m + τ) = Σ_j x[m + j]·h(τ − j),  j = −K + 1 … K,
//!          = Σ_p ( Σ_j x[m + j]·B[j][p] ) · P_p(2τ − 1),
//! ```
//!
//! with `B[j][p]` the Legendre coefficients (degree 11) of the kernel piece `h(τ − j)`. The
//! law is then a polynomial on every interval, which `PhaseClock` integrates by Gauss
//! quadrature, and it has no steps: a zero-order hold of the same samples puts a jump in
//! the frequency at every sample, i.e. images of the modulator around every multiple of
//! the sample rate into the FM.
//!
//! The reconstruction needs `K` samples of look-ahead, so it runs `K` samples late:
//! [`SampledInput::latency`]. `K` sets the accuracy (stopband of the images, for a
//! modulator band-limited to 20 kHz at 48 kHz): about 46 dB at `K = 8`, 85 dB at 16,
//! 123 dB at 24, 160 dB at 32.

use crate::exact::gauss_legendre;
use std::f64::consts::PI;

const DEG: usize = 11;
/// Intervals kept: the newest and the three before it.
const KEEP: usize = 4;

/// Band-limited reconstruction of a sampled signal; see the module documentation.
#[derive(Clone, Debug)]
pub struct SampledInput {
    k: usize,
    /// `b[j][p]`, `j = 0 … 2K − 1` for tap offsets `−K + 1 … K`.
    b: Vec<[f64; DEG + 1]>,
    hist: Vec<f64>,
    pos: usize,
    /// Samples pushed so far.
    n: i64,
    /// Legendre coefficients of the last `KEEP` intervals; `coef[i]` covers
    /// `[first + i, first + i + 1)`.
    coef: [[f64; DEG + 1]; KEEP],
    first: i64,
    /// One-pole high-pass (AC coupling) coefficient and state; 0 = DC-coupled.
    hp_r: f64,
    hp_x: f64,
    hp_y: f64,
}

impl SampledInput {
    /// `half_width`: the kernel half-width `K` in samples (2 … 64), for a modulator
    /// band-limited to 20 kHz at 48 kHz.
    pub fn new(half_width: usize) -> Self {
        Self::for_band(half_width, 20.0 / 48.0)
    }

    /// As [`Self::new`], for a modulator band-limited to `edge` cycles per sample
    /// (`edge < 0.5`). A narrower band leaves a wider gap to its first image, which a
    /// short kernel can then reject: at `edge = 0.125` (6 kHz at 48 kHz) `K = 4` already
    /// reaches about 90 dB. This is the setting for a feedback loop, where `K` is delay.
    pub fn for_band(half_width: usize, edge: f64) -> Self {
        let k = half_width.clamp(2, 64);
        // Kaiser β for the attenuation a 2K-tap window reaches over the transition band
        // edge → 1 − edge (Δω = 2π(1 − 2·edge))
        let atten = (2.285 * (2.0 * PI * (1.0 - 2.0 * edge.clamp(0.0, 0.49))) * (2 * k) as f64 + 8.0).min(200.0);
        let beta = if atten > 50.0 { 0.1102 * (atten - 8.7) } else { 0.5842 * (atten - 21.0).max(0.0).powf(0.4) + 0.07886 * (atten - 21.0).max(0.0) };
        let i0b = crate::bessel_i0(beta);
        let h = |x: f64| {
            let r = x / k as f64;
            if r.abs() >= 1.0 {
                return 0.0;
            }
            let win = crate::bessel_i0(beta * (1.0 - r * r).sqrt()) / i0b;
            let sinc = if x.abs() < 1e-12 { 1.0 } else { (PI * x).sin() / (PI * x) };
            sinc * win
        };
        let (xs, ws) = gauss_legendre(32);
        let mut b = vec![[0.0; DEG + 1]; 2 * k];
        for (ji, bj) in b.iter_mut().enumerate() {
            let j = ji as f64 - (k as f64 - 1.0);
            for (x, w) in xs.iter().zip(&ws) {
                let tau = 0.5 * (x + 1.0);
                let hv = h(tau - j);
                let mut p = [0.0; DEG + 1];
                legendre(*x, &mut p);
                for d in 0..=DEG {
                    bj[d] += (2 * d + 1) as f64 * 0.5 * w * hv * p[d];
                }
            }
        }
        Self { k, b, hist: vec![0.0; 2 * k], pos: 0, n: 0, coef: [[0.0; DEG + 1]; KEEP], first: -(KEEP as i64), hp_r: 0.0, hp_x: 0.0, hp_y: 0.0 }
    }

    /// AC-couples the input: a one-pole high-pass at `hz` for input sample rate `fs`, as the
    /// coupling capacitor of a hardware FM input does. A modulator with a DC offset then no
    /// longer detunes the carrier.
    pub fn ac_coupled(mut self, hz: f64, fs: f64) -> Self {
        self.hp_r = (-2.0 * PI * hz / fs).exp();
        self
    }

    /// The reconstruction's delay in input samples: after pushing sample `n`, the signal is
    /// known on `[n − K, n − K + 1)`.
    pub fn latency(&self) -> usize {
        self.k
    }

    /// Pushes the next input sample (sample index `n = 0, 1, …`).
    pub fn push(&mut self, x: f64) {
        let x = if self.hp_r > 0.0 {
            let y = self.hp_r * (self.hp_y + x - self.hp_x);
            self.hp_x = x;
            self.hp_y = y;
            y
        } else {
            x
        };
        let len = self.hist.len();
        self.hist[self.pos] = x;
        self.pos = (self.pos + 1) % len;
        let newest = self.n;
        self.n += 1;
        // the interval [m, m + 1) with m = newest − K uses x[m − K + 1 … m + K]: the whole
        // history, oldest first
        let mut c = [0.0; DEG + 1];
        for ji in 0..len {
            let v = self.hist[(self.pos + ji) % len];
            if v != 0.0 {
                let bj = &self.b[ji];
                for d in 0..=DEG {
                    c[d] += v * bj[d];
                }
            }
        }
        self.coef.rotate_left(1);
        self.coef[KEEP - 1] = c;
        self.first = newest - self.k as i64 - (KEEP as i64 - 1);
    }

    /// The reconstructed signal at time `t` in input samples. Valid on the last `KEEP`
    /// intervals, i.e. for `n − K − 4 ≤ t ≤ n − K` after `n` pushes; outside them the
    /// nearest interval's polynomial is extended.
    pub fn eval(&self, t: f64) -> f64 {
        let m = (t.floor() as i64 - self.first).clamp(0, KEEP as i64 - 1);
        let tau = t - (self.first + m) as f64;
        let mut p = [0.0; DEG + 1];
        legendre(2.0 * tau - 1.0, &mut p);
        let c = &self.coef[m as usize];
        let mut acc = 0.0;
        for d in (0..=DEG).rev() {
            acc += c[d] * p[d];
        }
        acc
    }
}

#[inline]
fn legendre(x: f64, p: &mut [f64; DEG + 1]) {
    p[0] = 1.0;
    p[1] = x;
    for n in 1..DEG {
        p[n + 1] = ((2 * n + 1) as f64 * x * p[n] - n as f64 * p[n - 1]) / (n + 1) as f64;
    }
}
