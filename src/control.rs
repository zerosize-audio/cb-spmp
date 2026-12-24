//! Musical control laws on top of the exact phase machinery.
//!
//! * [`expo_centre_gain`], [`CentreTracker`]: exponential FM that holds its pitch centre as
//!   the index rises;
//! * [`add_pm`]: a phase-modulation input beside the frequency input;
//! * [`GainBudget`]: the gain/loss control of a coupled-mode voice, limited so that the
//!   voice stays well conditioned.

use crate::exact::PhasePoly;

/// Exponential FM, `f = f₀·e^{k·m(t)}`, raises the mean frequency: `e^{km}` averages to more
/// than 1 for any zero-mean `m`, so the note goes sharp as the index `k` rises. For a
/// sinusoidal modulator of unit amplitude the mean is the modified Bessel function `I₀(k)`;
/// this returns `1/I₀(k)`, the factor that puts the mean frequency back on `f₀` at every
/// index. (`k` in nepers: `k = ln 2 · octaves`.)
pub fn expo_centre_gain(k: f64) -> f64 {
    1.0 / crate::bessel_i0(k)
}

/// The same pitch-centre correction for a modulator of any shape (a sampled input, a
/// sum, noise): it tracks the running mean of `e^{k·m}` with a one-pole low-pass and
/// returns its reciprocal. Push once per control sample.
#[derive(Clone, Copy, Debug)]
pub struct CentreTracker {
    mean: f64,
    a: f64,
}

impl CentreTracker {
    /// `hz`: the tracker's corner frequency (well under the modulator's lowest frequency;
    /// a few Hz); `fs`: the rate `push` is called at.
    pub fn new(hz: f64, fs: f64) -> Self {
        Self { mean: 1.0, a: 1.0 - (-std::f64::consts::TAU * hz / fs).exp() }
    }

    /// Feeds the modulator value `m` at index `k`; returns the gain to apply to `f₀`.
    pub fn push(&mut self, k: f64, m: f64) -> f64 {
        self.mean += self.a * ((k * m).exp() - self.mean);
        1.0 / self.mean
    }

    pub fn gain(&self) -> f64 {
        1.0 / self.mean
    }
}

/// Adds the phase offset `pm(u)` (cycles, `u` the tick coordinate) to each drive piece: the
/// degree-6 Gauss interpolant of `pm` on the piece's own domain is added to its
/// coefficients. The clock that produced the pieces is not touched, so the offset does not
/// accumulate: this is phase modulation, beside whatever frequency modulation the law holds.
pub fn add_pm(pieces: &mut [PhasePoly], pm: &dyn Fn(f64) -> f64) {
    for g in pieces {
        let (a, b) = g.domain();
        let q = PhasePoly::interp(pm, a, b);
        for k in 0..8 {
            g.c[k] += q.c[k];
        }
    }
}

/// A budget on the gain/loss `γ` of a coupled-mode pair.
///
/// `γ` amplifies one mode and damps the other, and with them the rounding error in the
/// damped mode's share: between the modes, a stretch of gain/loss multiplies any error by
/// up to `exp(2·2π∫γ dt)`. A loop round the exceptional point needs some of that gain to
/// pick its end mode (about `e^23` in the shootout's scenes); much more makes the output
/// depend on the last digits of the state, in every renderer alike.
///
/// The budget keeps a leaky running integral `G' = 2π·γ_eff − G/T` (nepers) and scales the
/// requested `γ` by `1 − (G/G_max)²` while it pushes `|G|` further out; a `γ` that pulls
/// `G` back acts in full. Then `|G| ≤ G_max` always, and over any window of length `W` the
/// applied `2π∫γ_eff dt` is at most `G_max·(1 + W/T)` in either direction. A patch that
/// stays well inside the budget is hardly changed.
#[derive(Clone, Copy, Debug)]
pub struct GainBudget {
    pub g: f64,
    pub g_max: f64,
    /// Leak time constant `T`, seconds.
    pub leak: f64,
}

impl GainBudget {
    pub fn new(g_max: f64, leak: f64) -> Self {
        Self { g: 0.0, g_max, leak }
    }

    /// The factor to scale a requested `γ` of this sign by, now.
    pub fn scale(&self, gamma: f64) -> f64 {
        if gamma * self.g > 0.0 {
            let x = self.g / self.g_max;
            (1.0 - x * x).max(0.0)
        } else {
            1.0
        }
    }

    /// Advances the budget over `dt` seconds during which `gamma_eff` (Hz) was applied.
    pub fn advance(&mut self, gamma_eff: f64, dt: f64) {
        // exact for constant γ_eff over the step
        let e = (-dt / self.leak).exp();
        let target = std::f64::consts::TAU * gamma_eff * self.leak;
        self.g = (target + (self.g - target) * e).clamp(-self.g_max, self.g_max);
    }
}
