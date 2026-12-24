//! Analog voices as a group and one by one, for `tests/analog_bank.rs` and `examples/bench_bank_analog.rs`.
use cb_spmp_handover::analog::{AnalogCore, CoreParams, CoreWave, Drift};
use cb_spmp_handover::bank::{Clock, Cores, Drifts, Law, Span, Stream, mixed, trimmed};
use cb_spmp_handover::exact::{MOMENTS, PhaseClock, PhasePoly, V3Filter, V3Stream};
use cb_spmp_handover::lanes::{Group, Simd, Width};
use cb_spmp_handover::simd::sin_cycles;

pub const RATE: f64 = 96_000.0;
/// Reset time in seconds.
pub const TAU: f64 = 18e-6;
/// Level of the sub-octave.
pub const SUB: f64 = 0.4;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wave {
    Saw,
    CurvedSaw,
    Pulse,
    Triangle,
    ShapedSine,
    Sine,
    /// A curved saw with soft sync to a leader core.
    SoftSync,
    /// A saw with its sub-octave.
    SawAndSub,
}

pub const WAVES: [Wave; 8] = [
    Wave::Saw,
    Wave::CurvedSaw,
    Wave::Pulse,
    Wave::Triangle,
    Wave::ShapedSine,
    Wave::Sine,
    Wave::SoftSync,
    Wave::SawAndSub,
];

fn core_wave(wave: Wave) -> CoreWave {
    match wave {
        Wave::Saw | Wave::SawAndSub => CoreWave::Saw,
        Wave::CurvedSaw | Wave::SoftSync => CoreWave::CurvedSaw { k: 1.2 },
        Wave::Pulse => CoreWave::Pulse { duty: PhasePoly::unit([0.37, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]) },
        Wave::Triangle => CoreWave::Triangle,
        Wave::ShapedSine => CoreWave::ShapedSine { drive: 1.5 },
        Wave::Sine => CoreWave::Sine,
    }
}

/// Every voice has imperfections of its own.
pub fn params(v: usize, wave: Wave) -> CoreParams {
    let soft = wave == Wave::SoftSync;
    CoreParams {
        jitter: 1e-4 * (1 + v % 3) as f64,
        tz_asym: 0.004 * (v as f64 - 1.5),
        sync_window: if soft { 0.35 } else { 1.0 },
        sync_amount: if soft { 0.8 } else { 1.0 },
        ..CoreParams::IDEAL
    }
    .with_reset_seconds(TAU, RATE)
}

/// Pitch, modulator and depth in Hz. Voices 4 to 7 play the notes of voices 0 to 3 a few Hz higher, so
/// that a voice costs the same in a group of four and in a group of eight.
fn hz(v: usize) -> (f64, f64, f64) {
    let (note, copy) = ((v % 4) as f64, (v / 4) as f64);
    (150.0 + 83.7 * note + 1.9 * copy, 290.0 + 141.3 * note + 2.3 * copy, 300.0 + 1_700.0 * note + 3.1 * copy)
}

fn drift(v: usize, leader: bool) -> Drift {
    Drift::new(11 + 2 * v as u64 + u64::from(leader), 3.0)
}

/// Through-zero FM with drift and the pitch trim, in Hz.
struct Fm<const V: usize> {
    pitch: [f64; V],
    modulator: [f64; V],
    depth: [f64; V],
    drifts: Drifts<V>,
}

impl<const V: usize> Fm<V> {
    fn new(leader: bool) -> Self {
        let scale = if leader { 0.5 } else { 1.0 };
        Self {
            pitch: std::array::from_fn(|v| scale * hz(v).0),
            modulator: std::array::from_fn(|v| hz(v).1),
            depth: std::array::from_fn(|v| if leader { 0.0 } else { hz(v).2 }),
            drifts: Drifts::new(&std::array::from_fn(|v| drift(v, leader))),
        }
    }
}

impl<const V: usize> Law<V> for Fm<V> {
    #[inline(always)]
    fn frequency<S: Simd<V>>(&self, time: S) -> S {
        let wave = (S::new(self.modulator) * S::splat(1.0 / RATE) * time).sin_cycles();
        let f = S::new(self.depth).mul_add(wave, S::new(self.pitch)) * self.drifts.ratio(time * S::splat(1.0 / RATE));
        trimmed(f, TAU) * S::splat(1.0 / RATE)
    }
}

/// The same law for one voice.
fn law(v: usize, leader: bool) -> impl Fn(f64) -> f64 {
    let (pitch, modulator, depth) = hz(v);
    let (pitch, depth) = if leader { (0.5 * pitch, 0.0) } else { (pitch, depth) };
    let drift = drift(v, leader);
    move |time| {
        let f = (pitch + depth * sin_cycles(modulator / RATE * time)) * drift.ratio(time / RATE);
        f * (1.0 + f.abs() * TAU) / RATE
    }
}

/// The output of a group, a sample of every voice at a time.
pub fn group<const V: usize>(filter: &V3Filter, wave: Wave, ticks: usize) -> Vec<[f64; V]>
where
    Group: Width<V>,
{
    let (own, leading) = (Fm::<V>::new(false), Fm::<V>::new(true));
    let seeds = |salt: u64| std::array::from_fn(|v| 100 * salt + v as u64);
    let mut cores = Cores::<V>::new(std::array::from_fn(|v| params(v, wave)), seeds(1));
    let mut leaders = Cores::<V>::new(std::array::from_fn(|v| params(v, Wave::Saw)), seeds(2));
    let (mut clock, mut lead, mut stream) = (Clock::<V>::default(), Clock::<V>::default(), Stream::<V>::default());
    let (mut pieces, mut leader_pieces) = (Vec::new(), Vec::new());
    let waves = [core_wave(wave); V];
    let mut out = Vec::with_capacity(ticks / 2);
    for tick in 0..ticks {
        let start = tick as f64;
        clock.tick(start, &[Span::TICK], &own, &mut pieces);
        if wave == Wave::SoftSync {
            lead.tick(start, &[Span::TICK], &leading, &mut leader_pieces);
            leaders.tick(&leader_pieces, None);
            cores.tick(&pieces, Some(&leaders));
        } else {
            cores.tick(&pieces, None);
        }
        let mut moments = cores.project(&waves);
        if wave == Wave::SawAndSub {
            moments = mixed(&moments, [SUB; V], &cores.project_sub([1; V]));
        }
        out.extend(stream.push(filter, &moments));
    }
    out
}

/// The output of voice `v` through the engine for one voice.
pub fn one(filter: &V3Filter, wave: Wave, v: usize, ticks: usize) -> Vec<f64> {
    let (own, leading) = (law(v, false), law(v, true));
    let mut core = AnalogCore::new(params(v, wave), 100 + v as u64);
    let mut leader = AnalogCore::new(params(v, Wave::Saw), 200 + v as u64);
    let (mut clock, mut lead, mut stream) = (PhaseClock::default(), PhaseClock::default(), V3Stream::default());
    let (mut pieces, mut leader_pieces, mut pulses) = (Vec::new(), Vec::new(), Vec::new());
    let core_wave = core_wave(wave);
    let mut out = Vec::with_capacity(ticks / 2);
    for tick in 0..ticks {
        let start = tick as f64;
        clock.pieces_into(start, &[(0.0, 1.0)], &own, &mut pieces);
        pulses.clear();
        if wave == Wave::SoftSync {
            lead.pieces_into(start, &[(0.0, 1.0)], &leading, &mut leader_pieces);
            leader.tick(&leader_pieces, &[]);
            pulses.extend(leader.wraps.iter().map(|wrap| wrap.0));
        }
        core.tick(&pieces, &pulses);
        let mut moments = [0.0; MOMENTS];
        core.project(&core_wave, &mut moments);
        if wave == Wave::SawAndSub {
            let mut sub = [0.0; MOMENTS];
            core.project_sub(1, &mut sub);
            for (m, s) in moments.iter_mut().zip(sub) {
                *m += SUB * s;
            }
        }
        out.extend(stream.push(filter, &moments));
    }
    out
}
