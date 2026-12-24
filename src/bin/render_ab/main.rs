//! A/B listening files for the analog-core layer, the sampled input, the short output
//! chains and the control laws: `cargo run --release --bin render_ab`.
//!
//! Every case renders an **A** and a **B** through the same engine, 48 kHz 32-bit float, to
//! `output_wavs/ab/` (`AB_OUT` overrides): `NN_slug_A_….wav`, `NN_slug_B_….wav` and
//! `NN_slug_AB.wav` (A, a gap, B), all at one gain per case. `INDEX.md` there, and
//! `docs/AB_REPORT.md`, list what each side is and the numbers measured on the way.
//! `AB_CASES=3,7` renders a subset.

use cb_spmp_handover::analog::{self, AnalogCore, CoreParams, CoreWave, Drift};
use cb_spmp_handover::control;
use cb_spmp_handover::exact::{self, Moments, OdeOsc, PhaseClock, PhasePoly, Shape, V3Filter, V3Stream, MOMENTS};
use cb_spmp_handover::input::SampledInput;
use cb_spmp_handover::lowlat::{OutFilter, OutStream, Tier};
use cb_spmp_handover::simd::sin_cycles;
use cb_spmp_handover::TzSyncMode;
use std::f64::consts::TAU;
use std::fmt::Write as _;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Instant;

mod cases;
mod network;

const FS: f64 = 48_000.0;
const FS2: f64 = 96_000.0;
const ONE: [(f64, f64); 1] = [(0.0, 1.0)];

// ------------------------------------------------------------------ output chains

#[derive(Clone, Copy, PartialEq)]
pub enum ChainKind {
    Standard,
    LowLatency,
    /// The low-latency chain with a linear-phase halfband (same amplitude response).
    LowLatencyTwin,
}

pub struct Filters {
    pub std: V3Filter,
    pub low: OutFilter,
    pub twin: OutFilter,
}

pub fn filters() -> &'static Filters {
    static F: OnceLock<Filters> = OnceLock::new();
    F.get_or_init(|| Filters { std: V3Filter::new(), low: OutFilter::low_latency(), twin: OutFilter::low_latency_linear_twin() })
}

pub enum Chain {
    Std(V3Stream),
    Short(&'static OutFilter, OutStream),
}

impl Chain {
    pub fn new(kind: ChainKind) -> Self {
        let f = filters();
        match kind {
            ChainKind::Standard => Chain::Std(V3Stream::default()),
            ChainKind::LowLatency => Chain::Short(&f.low, OutStream::new(&f.low)),
            ChainKind::LowLatencyTwin => Chain::Short(&f.twin, OutStream::new(&f.twin)),
        }
    }
    pub fn push(&mut self, mu: &Moments) -> Option<f64> {
        match self {
            Chain::Std(s) => s.push(&filters().std, mu),
            Chain::Short(f, s) => s.push(f, mu),
        }
    }
}

/// Renders `n` output samples of `C` channels: `tick(t0, mu)` fills the moments of the tick
/// `[t0, t0 + 1]` (2x ticks) for every channel.
pub fn run<const C: usize>(n: usize, kind: ChainKind, mut tick: impl FnMut(f64, &mut [Moments; C])) -> [Vec<f64>; C] {
    let mut chains: [Chain; C] = std::array::from_fn(|_| Chain::new(kind));
    let mut out: [Vec<f64>; C] = std::array::from_fn(|_| Vec::with_capacity(n));
    for j in 0..2 * n {
        let mut mu = [[0.0; MOMENTS]; C];
        tick(j as f64, &mut mu);
        for c in 0..C {
            if let Some(v) = chains[c].push(&mu[c]) {
                out[c].push(v);
            }
        }
    }
    out
}

pub fn axpy(dst: &mut Moments, w: f64, src: &Moments) {
    for d in 0..MOMENTS {
        dst[d] += w * src[d];
    }
}

// ------------------------------------------------------------------ control helpers

/// A step sequence with tanh glides of width `g` s (C∞).
pub fn glide_seq(t: f64, step: f64, values: &[f64], g: f64) -> f64 {
    let k = (t / step).round().max(1.0) as usize;
    let n = values.len();
    let (a, b) = (values[(k - 1) % n], values[k % n]);
    a + (b - a) * 0.5 * (1.0 + ((t - k as f64 * step) / g).tanh())
}

/// A per-step log-normal bump from each step start (C∞ across retriggers), peak 1 at `tp`.
pub fn step_env(t: f64, step: f64, tp: f64, s: f64) -> f64 {
    let kf = (t / step).floor() as i64;
    (kf - 3..=kf)
        .filter(|&k| k >= 0)
        .map(|k| {
            let tau = t - k as f64 * step;
            if tau <= 0.0 {
                0.0
            } else {
                let l = (tau / tp).ln();
                (-l * l / (2.0 * s * s)).exp()
            }
        })
        .sum()
}

// ------------------------------------------------------------------ the analog preset

/// One voice's analog character.
#[derive(Clone, Copy, Debug)]
pub struct Analog {
    /// Reset (flyback) time, seconds.
    pub tau: f64,
    /// RC curvature of the ramp.
    pub curve: f64,
    /// Comparator threshold jitter, cycles.
    pub jitter: f64,
    /// Thru-zero gain mismatch.
    pub asym: f64,
    /// Thru-zero offset, Hz.
    pub offset_hz: f64,
    /// Pitch drift, cents RMS.
    pub drift_cents: f64,
    /// Triangle-to-sine shaper drive; `None`: the sine output is a pure sine of the core phase.
    pub shaper: Option<f64>,
}

/// The preset every analog "B" uses: an older discrete core, in good trim.
pub const VINTAGE: Analog = Analog { tau: 15e-6, curve: 0.5, jitter: 3e-4, asym: 0.008, offset_hz: 0.6, drift_cents: 3.0, shaper: None };

/// The high-frequency trim of a saw core: the drive is raised by `1 + |f|τ`, which cancels
/// the reset time's flattening to first order (the period becomes `1/f` up to `(fτ)²`).
pub fn hf_trim(f: f64, tau: f64) -> f64 {
    f * (1.0 + f.abs() * tau)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wave {
    Saw,
    Pulse,
    Sine,
    Tri,
}

/// One oscillator, ideal (`an = None`: the engine's `project_tick` path, untouched) or
/// analog (through [`AnalogCore`]), with an optional sync leader.
pub struct Voice {
    pub an: Option<Analog>,
    pub clock: PhaseClock,
    pub lead: PhaseClock,
    pub core: AnalogCore,
    pub lead_core: AnalogCore,
    pub drift: Drift,
    pub lead_drift: Drift,
    g: Vec<PhasePoly>,
    gl: Vec<PhasePoly>,
    ev: Vec<(f64, f64)>,
    times: Vec<f64>,
}

impl Voice {
    pub fn new(an: Option<Analog>, wave: Wave, seed: u64) -> Self {
        let a = an.unwrap_or(Analog { tau: 0.0, curve: 0.0, jitter: 0.0, asym: 0.0, offset_hz: 0.0, drift_cents: 0.0, shaper: None });
        // the triangle core turns round instead of resetting: no flyback
        let saw_core = matches!(wave, Wave::Saw | Wave::Pulse);
        let params = CoreParams { reset_ticks: if saw_core { a.tau * FS2 } else { 0.0 }, jitter: a.jitter, tz_asym: a.asym, ..CoreParams::IDEAL };
        let lead_params = CoreParams { reset_ticks: a.tau * FS2, jitter: a.jitter, tz_asym: a.asym, ..CoreParams::IDEAL };
        Self {
            an,
            clock: PhaseClock::default(),
            lead: PhaseClock::default(),
            core: AnalogCore::new(params, seed.wrapping_mul(2654435761).wrapping_add(17)),
            lead_core: AnalogCore::new(lead_params, seed.wrapping_mul(40503).wrapping_add(91)),
            drift: Drift::new(seed, a.drift_cents),
            lead_drift: Drift::new(seed ^ 0x5555, a.drift_cents),
            g: Vec::with_capacity(4),
            gl: Vec::with_capacity(4),
            ev: Vec::with_capacity(16),
            times: Vec::with_capacity(16),
        }
    }

    /// The tick `[t0, t0 + 1]`: frequency `f(t)` Hz (signed), sync leader `lead(t)` Hz,
    /// pulse width `duty(t)`, `t` in seconds.
    pub fn tick(&mut self, t0: f64, f: &dyn Fn(f64) -> f64, lead: Option<&dyn Fn(f64) -> f64>, wave: Wave, duty: &dyn Fn(f64) -> f64) -> Moments {
        let duty_poly = || PhasePoly::interp(&|u| duty((t0 + u) / FS2), 0.0, 1.0);
        let mut mu = [0.0; MOMENTS];
        match self.an {
            None => {
                self.clock.pieces_into(t0, &ONE, &|t| f(t / FS2) / FS2, &mut self.g);
                self.ev.clear();
                if let Some(l) = lead {
                    self.lead.pieces_into(t0, &ONE, &|t| l(t / FS2) / FS2, &mut self.gl);
                    exact::sync_events(&self.gl, 0.0, TzSyncMode::Bidirectional, &mut self.ev);
                }
                let shape = match wave {
                    Wave::Saw => Shape::Saw,
                    Wave::Pulse => Shape::Pulse { duty: duty_poly(), pam: constant(1.0), dc_balanced: false },
                    Wave::Sine => Shape::Sine,
                    Wave::Tri => Shape::Triangle { sym: constant(0.5) },
                };
                let (m, end) = exact::project_tick(&self.g, &shape, &self.ev);
                if lead.is_some() {
                    self.clock.phi = end.rem_euclid(1.0);
                }
                mu = m;
            }
            Some(a) => {
                let saw_core = matches!(wave, Wave::Saw | Wave::Pulse);
                let drift = &self.drift;
                let law = |t: f64| {
                    let ts = t / FS2;
                    let fa = f(ts) * drift.ratio(ts) + a.offset_hz;
                    (if saw_core { hf_trim(fa, a.tau) } else { fa }) / FS2
                };
                self.clock.pieces_into(t0, &ONE, &law, &mut self.g);
                self.times.clear();
                if let Some(l) = lead {
                    let ld = &self.lead_drift;
                    let llaw = |t: f64| {
                        let ts = t / FS2;
                        hf_trim(l(ts) * ld.ratio(ts) + a.offset_hz, a.tau) / FS2
                    };
                    self.lead.pieces_into(t0, &ONE, &llaw, &mut self.gl);
                    self.lead_core.tick(&self.gl, &[]);
                    self.times.extend(self.lead_core.wraps.iter().map(|w| w.0));
                }
                self.core.tick(&self.g, &self.times);
                let cw = match wave {
                    Wave::Saw => CoreWave::CurvedSaw { k: a.curve },
                    Wave::Pulse => CoreWave::Pulse { duty: duty_poly() },
                    Wave::Sine => a.shaper.map_or(CoreWave::Sine, |drive| CoreWave::ShapedSine { drive }),
                    Wave::Tri => CoreWave::Triangle,
                };
                self.core.project(&cw, &mut mu);
            }
        }
        mu
    }
}

pub fn constant(v: f64) -> PhasePoly {
    PhasePoly::unit([v, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0])
}

// ------------------------------------------------------------------ files and measures

fn write_wav(path: &Path, ch: &[&[f64]]) -> std::io::Result<()> {
    let n = ch[0].len();
    let c = ch.len() as u16;
    let mut f = BufWriter::new(File::create(path)?);
    let data = (n * 4 * c as usize) as u32;
    f.write_all(b"RIFF")?;
    f.write_all(&(36 + data).to_le_bytes())?;
    f.write_all(b"WAVEfmt ")?;
    f.write_all(&16_u32.to_le_bytes())?;
    f.write_all(&3_u16.to_le_bytes())?;
    f.write_all(&c.to_le_bytes())?;
    f.write_all(&(FS as u32).to_le_bytes())?;
    f.write_all(&(FS as u32 * 4 * c as u32).to_le_bytes())?;
    f.write_all(&(4 * c).to_le_bytes())?;
    f.write_all(&32_u16.to_le_bytes())?;
    f.write_all(b"data")?;
    f.write_all(&data.to_le_bytes())?;
    for i in 0..n {
        for x in ch {
            f.write_all(&(x[i] as f32).to_le_bytes())?;
        }
    }
    f.flush()
}

/// `10 log₁₀(Σa² / Σ(a − b)²)` over the samples `skip … len − skip`.
pub fn snr_db(a: &[f64], b: &[f64], skip: usize) -> f64 {
    let n = a.len().min(b.len());
    let (mut s, mut e) = (0.0, 0.0);
    for i in skip..n.saturating_sub(skip) {
        s += a[i] * a[i];
        e += (a[i] - b[i]) * (a[i] - b[i]);
    }
    10.0 * (s / e.max(1e-300)).log10()
}

/// [`snr_db`] restricted to 20 Hz – 19 kHz (the band the shootout scores): Hann-windowed
/// spectra of the middle 2^16 samples.
pub fn snr_band_db(a: &[f64], b: &[f64]) -> f64 {
    let n = 1 << 16;
    let len = a.len().min(b.len());
    assert!(len >= n);
    let start = (len - n) / 2;
    let spec = |x: &dyn Fn(usize) -> f64| {
        let mut re: Vec<f64> = (0..n).map(|i| x(start + i) * (0.5 - 0.5 * (TAU * i as f64 / n as f64).cos())).collect();
        let mut im = vec![0.0; n];
        cb_spmp_handover::lowlat::fft(&mut re, &mut im, false);
        (re, im)
    };
    let (ar, ai) = spec(&|i| a[i]);
    let (dr, di) = spec(&|i| a[i] - b[i]);
    let (lo, hi) = ((20.0 * n as f64 / FS).ceil() as usize, (19_000.0 * n as f64 / FS) as usize);
    let (mut s, mut e) = (0.0, 0.0);
    for k in lo..=hi {
        s += ar[k] * ar[k] + ai[k] * ai[k];
        e += dr[k] * dr[k] + di[k] * di[k];
    }
    10.0 * (s / e.max(1e-300)).log10()
}

/// One side of a case: a label for the file name, a description, and 1 or 2 channels.
pub struct Side {
    pub label: &'static str,
    pub what: String,
    pub ch: Vec<Vec<f64>>,
}

pub struct CaseOut {
    pub sides: Vec<Side>,
    /// Measurements for the report, one per line.
    pub notes: Vec<String>,
}

pub struct Case {
    pub slug: &'static str,
    pub title: &'static str,
    pub group: &'static str,
    pub render: fn() -> CaseOut,
}

fn main() -> std::io::Result<()> {
    let out_dir = PathBuf::from(std::env::var("AB_OUT").unwrap_or_else(|_| "output_wavs/ab".into()));
    std::fs::create_dir_all(&out_dir)?;
    let pick: Option<Vec<usize>> = std::env::var("AB_CASES").ok().map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect());
    let all = cases::all();
    let mut report = String::new();
    writeln!(report, "# A/B listening files\n").unwrap();
    writeln!(report, "Rendered by `cargo run --release --bin render_ab` at 48 kHz, 32-bit float. Per case: `NN_slug_A_….wav`,").unwrap();
    writeln!(report, "`NN_slug_B_….wav` and `NN_slug_AB.wav` (A, 0.4 s of silence, B). Both sides of a case share one gain,").unwrap();
    writeln!(report, "so level differences between A and B are real.\n").unwrap();
    writeln!(report, "The analog preset used by every analog side: reset time {:.0} µs with first-order HF trim, ramp curvature k = {}, threshold jitter {:.0e} cycles, thru-zero mismatch {:.1} % and offset {} Hz, drift {} cents RMS. The sine output is a pure sine of the core phase (the triangle shaper is an option, heard only in case 04's C side).\n",
        VINTAGE.tau * 1e6, VINTAGE.curve, VINTAGE.jitter, VINTAGE.asym * 100.0, VINTAGE.offset_hz, VINTAGE.drift_cents).unwrap();
    let mut group = "";
    for (i, case) in all.iter().enumerate() {
        let num = i + 1;
        if pick.as_ref().is_some_and(|p| !p.contains(&num)) {
            continue;
        }
        let t = Instant::now();
        let mut out = (case.render)();
        let secs = t.elapsed().as_secs_f64();
        // one gain for the whole case; 10 ms fades
        let peak = out.sides.iter().flat_map(|s| s.ch.iter()).flat_map(|c| c.iter()).fold(0.0_f64, |m, x| m.max(x.abs()));
        let gain = if peak > 0.0 { 0.7 / peak } else { 1.0 };
        for side in &mut out.sides {
            for c in &mut side.ch {
                let n = c.len();
                for (k, x) in c.iter_mut().enumerate() {
                    let edge = (k.min(n - 1 - k) as f64 / 480.0).min(1.0);
                    *x *= gain * edge;
                }
            }
        }
        if case.group != group {
            group = case.group;
            writeln!(report, "## {group}\n").unwrap();
        }
        writeln!(report, "### {num:02} {}\n", case.title).unwrap();
        for side in &out.sides {
            let name = format!("{num:02}_{}_{}.wav", case.slug, side.label);
            let refs: Vec<&[f64]> = side.ch.iter().map(|c| c.as_slice()).collect();
            write_wav(&out_dir.join(&name), &refs)?;
            writeln!(report, "- `{name}`: {}", side.what).unwrap();
        }
        if out.sides.len() >= 2 {
            // A, gap, B (and any further sides) in one file
            let chn = out.sides.iter().map(|s| s.ch.len()).max().unwrap();
            let mut cat: Vec<Vec<f64>> = vec![Vec::new(); chn];
            for (si, side) in out.sides.iter().enumerate() {
                for (c, dst) in cat.iter_mut().enumerate() {
                    if si > 0 {
                        dst.extend(std::iter::repeat_n(0.0, (0.4 * FS) as usize));
                    }
                    dst.extend_from_slice(&side.ch[c.min(side.ch.len() - 1)]);
                }
            }
            let refs: Vec<&[f64]> = cat.iter().map(|c| c.as_slice()).collect();
            write_wav(&out_dir.join(format!("{num:02}_{}_AB.wav", case.slug)), &refs)?;
        }
        if !out.notes.is_empty() {
            writeln!(report).unwrap();
            for n in &out.notes {
                writeln!(report, "- {n}").unwrap();
            }
        }
        writeln!(report).unwrap();
        eprintln!("{num:02} {} ({secs:.1} s)", case.slug);
        for n in &out.notes {
            eprintln!("     {n}");
        }
    }
    std::fs::write(out_dir.join("INDEX.md"), &report)?;
    if pick.is_none() {
        std::fs::write("docs/AB_REPORT.md", &report)?;
    }
    Ok(())
}
