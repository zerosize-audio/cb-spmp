//! A network of up to four cross-modulating VCOs as one ODE, ideal or analog.

use super::*;

/// `φ_i' = r_i·root(t)·(1 + depth(t)·Σ_j m[i][j]·w(φ_j))` (or `w(φ_j − φ_i)` with `diff`).
#[derive(Clone, Copy)]
pub struct NetSpec {
    /// Frequency ratios to the root; 0 leaves the oscillator out.
    pub ratios: [f64; 4],
    /// Modulation matrix: row `i` is what modulates VCO `i`.
    pub m: [[f64; 4]; 4],
    /// Phase-difference (Kuramoto) coupling instead of direct.
    pub diff: bool,
    pub root: fn(f64) -> f64,
    /// Modulation depth at `(t, duration)`.
    pub depth: fn(f64, f64) -> f64,
}

pub struct Net {
    pub spec: NetSpec,
    pub an: Option<Analog>,
    pub osc: OdeOsc<4>,
    drifts: [Drift; 4],
    pub pieces: Vec<[PhasePoly; 4]>,
    sp: Vec<(f64, f64)>,
    cuts: Vec<f64>,
    cores: [AnalogCore; 4],
    g: Vec<PhasePoly>,
    nsub: usize,
    pub dur: f64,
    series: analog::ShaperSeries,
}

impl Net {
    pub fn new(spec: NetSpec, an: Option<Analog>, tier: Tier, seed: u64, dur: f64) -> Self {
        let mut osc = OdeOsc::<4>::new([0.0; 4], [true; 4]);
        tier.apply(&mut osc);
        let cents = an.map_or(0.0, |a| a.drift_cents);
        Self {
            spec,
            an,
            osc,
            drifts: std::array::from_fn(|i| Drift::new(seed * 31 + i as u64 + 1, cents)),
            pieces: Vec::with_capacity(16),
            sp: Vec::with_capacity(16),
            cuts: Vec::with_capacity(16),
            cores: std::array::from_fn(|i| AnalogCore::new(CoreParams::IDEAL, i as u64 + 1)),
            g: Vec::with_capacity(16),
            nsub: tier.network_substeps(),
            dur,
            series: analog::ShaperSeries::new(an.map_or(1.5, |a| a.shaper)),
        }
    }

    /// Integrates the tick `[t0, t0 + 1]`.
    pub fn tick(&mut self, t0: f64) {
        let (spec, an, dur) = (self.spec, self.an, self.dur);
        // drift moves by parts in 1e9 per tick: linear across the tick, not 32 sines per
        // evaluation of the right-hand side
        let dr0: [f64; 4] = std::array::from_fn(|i| self.drifts[i].ratio(t0 / FS2));
        let dr1: [f64; 4] = std::array::from_fn(|i| self.drifts[i].ratio((t0 + 1.0) / FS2));
        let series = self.series;
        let f = |t: f64, y: &[f64; 4]| {
            let ts = t / FS2;
            let root = (spec.root)(ts);
            let d = (spec.depth)(ts, dur);
            let w = |x: f64| match an {
                Some(_) => series.eval(x),
                None => sin_cycles(x),
            };
            let s = y.map(w);
            let mut out = [0.0; 4];
            for i in 0..4 {
                if spec.ratios[i] == 0.0 {
                    continue;
                }
                let mut acc = 0.0;
                for j in 0..4 {
                    if spec.m[i][j] != 0.0 {
                        acc += spec.m[i][j] * if spec.diff { w(y[j] - y[i]) } else { s[j] };
                    }
                }
                let mut r = spec.ratios[i] * root * (1.0 + d * acc);
                if let Some(a) = an {
                    r = r * (dr0[i] + (dr1[i] - dr0[i]) * (t - t0)) + a.offset_hz;
                    r = analog::tz_mismatch(r, a.asym, 15.0);
                    r = analog::flattened(hf_trim(r, a.tau), a.tau);
                }
                out[i] = r / FS2;
            }
            out
        };
        exact::spans_into(self.nsub, &[], &mut self.cuts, &mut self.sp);
        self.osc.tick_into(t0, &self.sp, &f, &mut self.pieces);
    }

    /// Component `k`'s phase pieces of the last tick.
    pub fn comp(&self, k: usize, out: &mut Vec<PhasePoly>) {
        out.clear();
        out.extend(self.pieces.iter().map(|p| p[k]));
    }

    /// Component `k`'s phase rate (cycles per tick) at `u` of the last tick.
    pub fn rate(&self, k: usize, u: f64) -> f64 {
        let p = self.pieces.iter().find(|p| u < p[k].domain().1).unwrap_or(self.pieces.last().unwrap());
        p[k].rate(u)
    }

    /// Component `k`'s phase at `u` of the last tick.
    pub fn phase(&self, k: usize, u: f64) -> f64 {
        let p = self.pieces.iter().find(|p| u < p[k].domain().1).unwrap_or(self.pieces.last().unwrap());
        p[k].eval(u)
    }

    /// Adds `gain` times VCO `k`'s `wave` (saw or sine) to `mu`. Analog: the saw has the
    /// reset time's falling edge (the fraction `|rate|·τ` of each cycle), the sine is the
    /// shaped triangle.
    pub fn project(&mut self, k: usize, wave: Wave, gain: f64, mu: &mut Moments) {
        let mut g = std::mem::take(&mut self.g);
        self.comp(k, &mut g);
        let mut m = [0.0; MOMENTS];
        match (self.an, wave) {
            (None, Wave::Sine) => m = exact::project_tick(&g, &Shape::Sine, &[]).0,
            (None, _) => m = exact::project_tick(&g, &Shape::Saw, &[]).0,
            (Some(a), Wave::Sine) => {
                self.cores[k].tick(&g, &[]);
                self.cores[k].project(&CoreWave::ShapedSine { drive: a.shaper }, &mut m);
            }
            (Some(a), _) => {
                let tau = a.tau * FS2;
                let sym = PhasePoly::interp(&|u| 1.0 - (self.rate(k, u).abs() * tau).min(0.5), 0.0, 1.0);
                m = exact::project_tick(&g, &Shape::Triangle { sym }, &[]).0;
            }
        }
        axpy(mu, gain, &m);
        self.g = g;
    }
}
