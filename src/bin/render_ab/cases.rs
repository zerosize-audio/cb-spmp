//! The A/B cases.

use super::network::{Net, NetSpec};
use super::*;

pub fn all() -> Vec<Case> {
    const BASIC: &str = "Basic waves: ideal core (A) against analog core (B)";
    const SYNC: &str = "Sync";
    const FM: &str = "Frequency and phase modulation";
    const INPUT: &str = "Sampled modulation input";
    const CHAIN: &str = "Output chains";
    const COUPLED: &str = "Coupled-mode voice";
    const NET: &str = "Multi-VCO cross-modulation: ideal (A) against analog (B)";
    vec![
        Case { slug: "saw_bass", title: "Saw, bass line", group: BASIC, render: saw_bass },
        Case { slug: "saw_sweep", title: "Saw, 60 Hz to 6 kHz sweep", group: BASIC, render: saw_sweep },
        Case { slug: "pulse_pwm", title: "Pulse with slow PWM", group: BASIC, render: pulse_pwm },
        Case { slug: "sine", title: "Sine: ideal (A), analog core (B), analog core through a triangle shaper (C)", group: BASIC, render: sine },
        Case { slug: "unison7", title: "Seven-voice unison saw (stereo)", group: BASIC, render: unison },
        Case { slug: "sub_stack", title: "Saw with two sub-octaves and an octave up from one core", group: BASIC, render: sub_stack },
        Case { slug: "hard_sync", title: "Hard sync sweep", group: SYNC, render: hard_sync },
        Case { slug: "soft_sync", title: "Hard sync (A) against soft sync (B), both analog", group: SYNC, render: soft_sync },
        Case { slug: "partial_sync", title: "Hard sync (A) against half-way reset (B), both analog", group: SYNC, render: partial_sync },
        Case { slug: "saw_tzfm", title: "Saw, thru-zero FM with rising index", group: FM, render: saw_tzfm },
        Case { slug: "fm_bell", title: "Two-operator FM bells, ratio 3.5", group: FM, render: fm_bell },
        Case { slug: "expo_fm_centre", title: "Exponential FM: pitch centre drifting (A) against held (B)", group: FM, render: expo_fm },
        Case { slug: "fm_vs_pm", title: "One modulator into the FM input (A) and the PM input (B)", group: FM, render: fm_vs_pm },
        Case { slug: "sampled_null", title: "Modulator as a formula (A) against the same modulator as 48 kHz samples (B)", group: INPUT, render: sampled_null },
        Case { slug: "external_audio_fm", title: "A drum loop as FM source: sample-and-hold (A) against band-limited input (B)", group: INPUT, render: external_audio },
        Case { slug: "feedback_loop", title: "Self-FM through an external loop: standard chain (A), low-latency chain (B), no delay (C)", group: CHAIN, render: feedback_loop },
        Case { slug: "eco_tier", title: "Four-operator FM stack: standard (A) against economy tier (B)", group: CHAIN, render: eco_tier },
        Case { slug: "coupled_gain", title: "Exceptional-point loops driven too hard: unbounded (A) against bounded gain (B)", group: COUPLED, render: coupled_gain },
        Case { slug: "cross_pair", title: "Two VCOs cross-modulating (stereo)", group: NET, render: cross_pair },
        Case { slug: "ring3", title: "Three-VCO ring, locking and unlocking (stereo)", group: NET, render: ring3 },
        Case { slug: "matrix4", title: "Four VCOs, full modulation matrix (stereo)", group: NET, render: matrix4 },
        Case { slug: "six_vco", title: "Six VCOs: four-VCO matrix driving a synced, FM'd saw and a PWM bass with sub (stereo)", group: NET, render: six_vco },
    ]
}

fn secs(d: f64) -> usize {
    (d * FS) as usize
}

fn no_duty(_: f64) -> f64 {
    0.5
}

/// One voice, ideal or analog, mono.
fn single(dur: f64, an: Option<Analog>, wave: Wave, f: &dyn Fn(f64) -> f64, lead: Option<&dyn Fn(f64) -> f64>, duty: &dyn Fn(f64) -> f64, setup: &dyn Fn(&mut Voice)) -> Vec<f64> {
    let mut v = Voice::new(an, wave, 11);
    setup(&mut v);
    let [out] = run::<1>(secs(dur), ChainKind::Standard, |t0, mu| mu[0] = v.tick(t0, f, lead, wave, duty));
    out
}

fn ideal_vs_analog(dur: f64, wave: Wave, f: &dyn Fn(f64) -> f64, lead: Option<&dyn Fn(f64) -> f64>, duty: &dyn Fn(f64) -> f64) -> CaseOut {
    let a = single(dur, None, wave, f, lead, duty, &|_| {});
    let b = single(dur, Some(VINTAGE), wave, f, lead, duty, &|_| {});
    CaseOut {
        sides: vec![
            Side { label: "A_ideal", what: "ideal core (the engine as it was)".into(), ch: vec![a] },
            Side { label: "B_analog", what: "analog core".into(), ch: vec![b] },
        ],
        notes: vec![],
    }
}

// ------------------------------------------------------------------ basic waves

fn saw_bass() -> CaseOut {
    let f = |t: f64| glide_seq(t, 0.5, &[55.0, 82.41, 65.41, 98.0, 73.42, 110.0, 61.74, 87.31], 0.004);
    ideal_vs_analog(4.0, Wave::Saw, &f, None, &no_duty)
}

fn saw_sweep() -> CaseOut {
    let dur = 5.0;
    let f = |t: f64| 60.0 * 100.0_f64.powf(t / dur);
    let mut out = ideal_vs_analog(dur, Wave::Saw, &f, None, &no_duty);
    let tau = VINTAGE.tau;
    let cents = |f: f64| 1200.0 * (analog::flattened(hf_trim(f, tau), tau) / f).log2();
    out.notes.push(format!(
        "Pitch of the analog core against nominal, from the reset time after the first-order trim: {:.2} cents at 1 kHz, {:.1} at 3 kHz, {:.1} at 6 kHz. Untrimmed it would be {:.0} cents flat at 1 kHz.",
        cents(1000.0), cents(3000.0), cents(6000.0), -1200.0 * (analog::flattened(1000.0, tau) / 1000.0).log2()
    ));
    out
}

fn pulse_pwm() -> CaseOut {
    let f = |t: f64| glide_seq(t, 0.75, &[110.0, 130.81, 98.0, 146.83], 0.004);
    let duty = |t: f64| 0.5 + 0.42 * (TAU * 0.6 * t).sin();
    ideal_vs_analog(4.5, Wave::Pulse, &f, None, &duty)
}

fn sine() -> CaseOut {
    let f = |t: f64| glide_seq(t, 0.6, &[220.0, 277.18, 329.63, 440.0, 164.81, 196.0], 0.004);
    let mut out = ideal_vs_analog(4.2, Wave::Sine, &f, None, &no_duty);
    out.sides[1].what = "analog core, sine output: a pure sine of the core phase, with the core's drift and offset".into();
    const DRIVE: f64 = 1.5;
    let c = single(4.2, Some(Analog { shaper: Some(DRIVE), ..VINTAGE }), Wave::Sine, &f, None, &no_duty, &|_| {});
    out.sides.push(Side { label: "C_shaper", what: "the option: the core's triangle through a differential-pair shaper (drive 1.5), as a triangle-core VCO makes its sine".into(), ch: vec![c] });
    out.notes.push("B's sine has no harmonics of its own: it differs from A in pitch only (drift, offset, reset-time flattening).".into());
    // the shaper's harmonics, by direct Fourier integrals
    let n = 1 << 16;
    let h = |k: usize| {
        let (mut s, mut c) = (0.0, 0.0);
        for i in 0..n {
            let th = (i as f64 + 0.5) / n as f64;
            let y = analog::shaped_sine(th, DRIVE);
            s += y * (TAU * k as f64 * th).sin();
            c += y * (TAU * k as f64 * th).cos();
        }
        2.0 * s.hypot(c) / n as f64
    };
    let h1 = h(1);
    let db = |k: usize| 20.0 * (h(k) / h1).log10();
    out.notes.push(format!("C, the shaped sine's harmonics relative to its fundamental: 3rd {:.1} dB, 5th {:.1} dB, 7th {:.1} dB (no even harmonics).", db(3), db(5), db(7)));
    out
}

fn unison() -> CaseOut {
    let dur = 6.0;
    let root = |t: f64| glide_seq(t, 1.5, &[110.0, 87.31, 130.81, 98.0], 0.006);
    let cents = [-19.0, -12.0, -5.0, 0.0, 6.0, 11.0, 18.0];
    let render = |an: Option<Analog>| {
        let mut voices: Vec<Voice> = (0..7).map(|i| Voice::new(an, Wave::Saw, 100 + i as u64)).collect();
        for (i, v) in voices.iter_mut().enumerate() {
            v.clock.phi = (0.137 + 0.618 * i as f64).fract(); // the same start phases on both sides
        }
        let [l, r] = run::<2>(secs(dur), ChainKind::Standard, |t0, mu| {
            for (i, v) in voices.iter_mut().enumerate() {
                let k = 2.0_f64.powf(cents[i] / 1200.0);
                let m = v.tick(t0, &|t| k * root(t), None, Wave::Saw, &no_duty);
                let pan = i as f64 / 6.0;
                axpy(&mut mu[0], (1.0 - pan).sqrt() / 2.6, &m);
                axpy(&mut mu[1], pan.sqrt() / 2.6, &m);
            }
        });
        vec![l, r]
    };
    CaseOut {
        sides: vec![
            Side { label: "A_ideal", what: "seven ideal saws at fixed detunes: the beating repeats exactly".into(), ch: render(None) },
            Side { label: "B_analog", what: "seven analog cores at the same detunes and start phases, each with its own drift and jitter".into(), ch: render(Some(VINTAGE)) },
        ],
        notes: vec![],
    }
}

fn sub_stack() -> CaseOut {
    let dur = 4.0;
    let f = |t: f64| glide_seq(t, 1.0, &[130.81, 174.61, 155.56, 196.0], 0.004);
    let n = secs(dur);
    // ideal: four clocks on the same law at ratios 1, 1/2, 1/4, 2 (their phases stay locked
    // because every one is the exact integral of the law)
    let mut clocks = [PhaseClock::default(); 4];
    let ratios = [1.0, 0.5, 0.25, 2.0];
    let gains = [0.5, 0.35, 0.25, 0.2];
    let sq = Shape::Pulse { duty: constant(0.5), pam: constant(1.0), dc_balanced: false };
    let [a] = run::<1>(n, ChainKind::Standard, |t0, mu| {
        for i in 0..4 {
            let g = clocks[i].pieces(t0, &ONE, &|t| ratios[i] * f(t / FS2) / FS2);
            let shape = if i == 1 || i == 2 { sq } else { Shape::Saw };
            axpy(&mut mu[0], gains[i], &exact::project_tick(&g, &shape, &[]).0);
        }
    });
    // analog: one core; the subs are its flip-flops, the octave is the saw read at 2θ
    let an = VINTAGE;
    let mut v = Voice::new(Some(an), Wave::Saw, 11);
    let mut g = Vec::new();
    let [b] = run::<1>(n, ChainKind::Standard, |t0, mu| {
        let drift = &v.drift;
        v.clock.pieces_into(t0, &ONE, &|t| hf_trim(f(t / FS2) * drift.ratio(t / FS2) + an.offset_hz, an.tau) / FS2, &mut g);
        v.core.tick(&g, &[]);
        let mut m = [0.0; MOMENTS];
        v.core.project(&CoreWave::CurvedSaw { k: an.curve }, &mut m);
        axpy(&mut mu[0], gains[0], &m);
        for (div, gain) in [(1, gains[1]), (2, gains[2])] {
            let mut m = [0.0; MOMENTS];
            v.core.project_sub(div, &mut m);
            axpy(&mut mu[0], gain, &m);
        }
        let mut m = [0.0; MOMENTS];
        v.core.project_shape(&Shape::Saw, 2.0, &mut m);
        axpy(&mut mu[0], gains[3], &m);
    });
    CaseOut {
        sides: vec![
            Side { label: "A_ideal", what: "four ideal oscillators at ratios 1, 1/2, 1/4 and 2 on one frequency law".into(), ch: vec![a] },
            Side { label: "B_analog", what: "one analog core: the sub-octaves are flip-flops clocked by its resets, the octave up is its ramp read at twice the phase".into(), ch: vec![b] },
        ],
        notes: vec![],
    }
}

// ------------------------------------------------------------------ sync

const SYNC_DUR: f64 = 5.0;

fn sync_follower(t: f64) -> f64 {
    150.0 * 12.0_f64.powf(t / SYNC_DUR)
}

fn sync_leader(_: f64) -> f64 {
    110.0
}

fn hard_sync() -> CaseOut {
    ideal_vs_analog(SYNC_DUR, Wave::Saw, &sync_follower, Some(&sync_leader), &no_duty)
}

fn sync_variant(window: f64, amount: f64) -> Vec<f64> {
    single(SYNC_DUR, Some(VINTAGE), Wave::Saw, &sync_follower, Some(&sync_leader), &no_duty, &|v| {
        v.core.params.sync_window = window;
        v.core.params.sync_amount = amount;
    })
}

fn soft_sync() -> CaseOut {
    CaseOut {
        sides: vec![
            Side { label: "A_hard", what: "analog core, hard sync: every leader pulse resets the follower".into(), ch: vec![sync_variant(1.0, 1.0)] },
            Side { label: "B_soft", what: "analog core, soft sync: a pulse resets the follower only within the last 35 % of its ramp, so it locks to whole ratios and steps between them".into(), ch: vec![sync_variant(0.35, 1.0)] },
        ],
        notes: vec![],
    }
}

fn partial_sync() -> CaseOut {
    CaseOut {
        sides: vec![
            Side { label: "A_hard", what: "analog core, hard sync".into(), ch: vec![sync_variant(1.0, 1.0)] },
            Side { label: "B_half", what: "analog core, every pulse resets the ramp half-way to zero".into(), ch: vec![sync_variant(1.0, 0.5)] },
        ],
        notes: vec![],
    }
}

// ------------------------------------------------------------------ FM, PM

fn saw_tzfm() -> CaseOut {
    let dur = 5.0;
    let f = |t: f64| {
        let f0 = glide_seq(t, 1.25, &[110.0, 146.83, 98.0, 130.81], 0.005);
        let dev = 3200.0 * (t / dur) * (0.55 + 0.45 * (TAU * 0.8 * t).sin());
        f0 + dev * (TAU * 331.7 * t).sin()
    };
    ideal_vs_analog(dur, Wave::Saw, &f, None, &no_duty)
}

fn bell_root(t: f64) -> f64 {
    glide_seq(t, 1.0, &[220.0, 261.63, 329.63, 196.0, 293.66], 0.003)
}

fn bell_depth(t: f64, _: f64) -> f64 {
    1.0 + 13.0 * step_env(t, 1.0, 0.012, 1.1)
}

/// A network case: A ideal, B analog, with the given outputs `(vco, wave, left, right)`.
fn net_case(dur: f64, spec: NetSpec, outs: &[(usize, Wave, f64, f64)], stereo: bool) -> CaseOut {
    let render = |an: Option<Analog>| {
        let mut net = Net::new(spec, an, Tier::Standard, 5, dur);
        let [l, r] = run::<2>(secs(dur), ChainKind::Standard, |t0, mu| {
            net.tick(t0);
            for &(k, wave, gl, gr) in outs {
                let mut m = [0.0; MOMENTS];
                net.project(k, wave, 1.0, &mut m);
                axpy(&mut mu[0], gl, &m);
                axpy(&mut mu[1], gr, &m);
            }
        });
        (if stereo { vec![l, r] } else { vec![l] }, net.osc.recoveries)
    };
    let t = Instant::now();
    let (a, ra) = render(None);
    let ta = t.elapsed().as_secs_f64();
    let t = Instant::now();
    let (b, rb) = render(Some(VINTAGE));
    let tb = t.elapsed().as_secs_f64();
    let mut notes = vec![format!("CPU for {dur} s of audio, one core of a shared cloud machine: ideal {ta:.1} s, analog {tb:.1} s.")];
    if ra + rb > 0 {
        notes.push(format!("Collocation recoveries: {ra} (A), {rb} (B)."));
    }
    CaseOut {
        sides: vec![
            Side { label: "A_ideal", what: "ideal: sine coupling, ideal saws and sines".into(), ch: a },
            Side { label: "B_analog", what: "analog: shaped-triangle sines as the coupling signal, thru-zero mismatch and offset, reset-time flattening inside the loop, per-VCO drift, saws with their reset edge".into(), ch: b },
        ],
        notes,
    }
}

fn fm_bell() -> CaseOut {
    let spec = NetSpec {
        ratios: [1.0, 3.5, 0.0, 0.0],
        m: [[0.0, 1.0, 0.0, 0.0], [0.0; 4], [0.0; 4], [0.0; 4]],
        diff: false,
        root: bell_root,
        depth: bell_depth,
    };
    net_case(5.0, spec, &[(0, Wave::Sine, 1.0, 1.0)], false)
}

fn expo_fm() -> CaseOut {
    let dur = 5.0;
    let k = |t: f64| 2.2 * (t / dur);
    let m = |t: f64| (TAU * 55.0 * t).sin();
    let a = single(dur, None, Wave::Saw, &|t| 220.0 * (k(t) * m(t)).exp(), None, &no_duty, &|_| {});
    let b = single(dur, None, Wave::Saw, &|t| 220.0 * (k(t) * m(t)).exp() * control::expo_centre_gain(k(t)), None, &no_duty, &|_| {});
    let sharp = 12.0 * (1.0 / control::expo_centre_gain(2.2)).log2();
    CaseOut {
        sides: vec![
            Side { label: "A_plain", what: "exponential FM of a 220 Hz saw by a 55 Hz sine, index rising to 2.2 (±3.2 octaves): the mean frequency climbs with the index".into(), ch: vec![a] },
            Side { label: "B_centred", what: "the same with the frequency scaled by 1/I0(index): the mean frequency stays at 220 Hz".into(), ch: vec![b] },
        ],
        notes: vec![format!("At the end of A the mean frequency is I0(2.2) = {:.3} times 220 Hz, {sharp:.1} semitones sharp; in B it is 220 Hz throughout.", 1.0 / control::expo_centre_gain(2.2))],
    }
}

fn fm_vs_pm() -> CaseOut {
    let dur = 5.0;
    let f0 = |t: f64| glide_seq(t, 1.25, &[110.0, 130.81, 98.0, 146.83], 0.004);
    // a rich modulator with a slow component (an LFO left in the patch, or a DC offset)
    let m = |t: f64| (TAU * 220.7 * t + 1.5 * (TAU * 331.0 * t).sin()).sin() + 0.5 * (TAU * 0.4 * t).sin();
    let depth = |t: f64| t / dur;
    let a = single(dur, None, Wave::Saw, &|t| f0(t) + 330.0 * depth(t) * m(t), None, &no_duty, &|_| {});
    let mut clock = PhaseClock::default();
    let [b] = run::<1>(secs(dur), ChainKind::Standard, |t0, mu| {
        let mut g = clock.pieces(t0, &ONE, &|t| f0(t / FS2) / FS2);
        control::add_pm(&mut g, &|u| {
            let t = (t0 + u) / FS2;
            1.5 * depth(t) * m(t)
        });
        mu[0] = exact::project_tick(&g, &Shape::Saw, &[]).0;
    });
    CaseOut {
        sides: vec![
            Side { label: "A_fm", what: "the modulator into the frequency input (deviation to 330 Hz): its slow 0.4 Hz component bends the pitch by up to 165 Hz".into(), ch: vec![a] },
            Side { label: "B_pm", what: "the same modulator into the phase input (index to 1.5 cycles): the slow component only shifts the phase, and the pitch holds".into(), ch: vec![b] },
        ],
        notes: vec![],
    }
}

// ------------------------------------------------------------------ sampled input

fn sampled_null() -> CaseOut {
    let dur = 3.0;
    let n = secs(dur);
    let m = |ts: f64| 0.7 * (TAU * 1000.0 * ts).sin() + 0.3 * (TAU * 7300.0 * ts + 1.0).sin();
    let dev = |ts: f64| 2500.0 * (ts / dur);
    let analytic = |k: usize| {
        let mut clock = PhaseClock::default();
        let [o] = run::<1>(n, ChainKind::Standard, |t0, mu| {
            let g = clock.pieces(t0, &ONE, &|t| (220.0 + dev(t / FS2) * m(t / FS2 - k as f64 / FS)) / FS2);
            mu[0] = exact::project_tick(&g, &Shape::Saw, &[]).0;
        });
        o
    };
    let sampled = |k: usize| {
        let mut clock = PhaseClock::default();
        let mut inp = SampledInput::new(k);
        // the input has been running before the note starts
        let pre = 2 * k + 8;
        for i in 0..pre {
            inp.push(m((i as f64 - pre as f64) / FS));
        }
        let [o] = run::<1>(n, ChainKind::Standard, |t0, mu| {
            let j = t0 as usize;
            if j.is_multiple_of(2) {
                inp.push(m((j / 2) as f64 / FS));
            }
            let g = clock.pieces(t0, &ONE, &|t| (220.0 + dev(t / FS2) * inp.eval(t / 2.0 - k as f64 + pre as f64)) / FS2);
            mu[0] = exact::project_tick(&g, &Shape::Saw, &[]).0;
        });
        o
    };
    let (a, b) = (analytic(24), sampled(24));
    let mut notes = vec![];
    for k in [16, 24, 32] {
        let s = if k == 24 { snr_band_db(&a, &b) } else { snr_band_db(&analytic(k), &sampled(k)) };
        notes.push(format!("Kernel half-width K = {k} samples ({:.2} ms of input delay): the two outputs agree to {s:.1} dB (20 Hz – 19 kHz).", k as f64 / 48.0));
    }
    let diff: Vec<f64> = a.iter().zip(&b).map(|(x, y)| x - y).collect();
    CaseOut {
        sides: vec![
            Side { label: "A_formula", what: "a 220 Hz saw, FM (deviation rising to 2.5 kHz) by a 1 kHz + 7.3 kHz modulator given as a formula".into(), ch: vec![a] },
            Side { label: "B_samples", what: "the same modulator given as 48 kHz samples through the band-limited input (K = 24)".into(), ch: vec![b] },
            Side { label: "diff", what: "A minus B at the same gain".into(), ch: vec![diff] },
        ],
        notes,
    }
}

/// A deterministic drum loop at 48 kHz (kick, snare, hat), about ±1.
fn drum_loop(n: usize) -> Vec<f64> {
    let mut seed = 0x1234_5678_9abc_def1_u64;
    let mut noise = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 11) as f64 / (1u64 << 52) as f64 - 1.0
    };
    let mut x = vec![0.0; n];
    let (mut lp, mut hp_state) = (0.0, 0.0);
    for (i, v) in x.iter_mut().enumerate() {
        let t = i as f64 / FS;
        let beat = t % 0.5;
        let kick = (TAU * (50.0 * beat + 100.0 * 0.03 * (1.0 - (-beat / 0.03).exp()))).sin() * (-beat / 0.12).exp();
        let sb = (t + 0.25) % 0.5;
        let w = noise();
        lp += 0.45 * (w - lp);
        let snare = if t >= 0.25 { lp * (-sb / 0.07).exp() } else { 0.0 };
        let hb = t % 0.125;
        hp_state += 0.6 * (w - hp_state);
        let hat = (w - hp_state) * (-hb / 0.012).exp() * 0.35;
        *v = 0.9 * kick + 0.7 * snare + hat;
    }
    x
}

fn external_audio() -> CaseOut {
    let dur = 4.0;
    let n = secs(dur);
    let drums = drum_loop(n + 200);
    const D: usize = 64; // common input delay, samples
    let at = |i: i64| if i >= 0 && (i as usize) < drums.len() { drums[i as usize] } else { 0.0 };
    let law_f = |m: f64| (180.0 + 1400.0 * m) / FS2;
    let hold = {
        let mut clock = PhaseClock::default();
        let [o] = run::<1>(n, ChainKind::Standard, |t0, mu| {
            // the frequency is whatever the newest sample says, held until the next one
            let g = clock.pieces(t0, &ONE, &|t| law_f(at((t / 2.0).floor() as i64 - D as i64)));
            mu[0] = exact::project_tick(&g, &Shape::Sine, &[]).0;
        });
        o
    };
    let band = |k: usize| {
        let mut clock = PhaseClock::default();
        let mut inp = SampledInput::new(k);
        let [o] = run::<1>(n, ChainKind::Standard, |t0, mu| {
            let j = t0 as usize;
            if j.is_multiple_of(2) {
                inp.push(at((j / 2) as i64 - (D - k) as i64));
            }
            let g = clock.pieces(t0, &ONE, &|t| law_f(inp.eval(t / 2.0 - k as f64)));
            mu[0] = exact::project_tick(&g, &Shape::Sine, &[]).0;
        });
        o
    };
    let (b, truth) = (band(24), band(64));
    let notes = vec![format!(
        "Against the K = 64 reconstruction of the same samples: sample-and-hold {:.1} dB, band-limited input (K = 24) {:.1} dB. The hold's half-sample delay is part of its error.",
        snr_band_db(&truth, &hold), snr_band_db(&truth, &b)
    )];
    CaseOut {
        sides: vec![
            Side { label: "A_hold", what: "a 180 Hz sine, FM (deviation 1.4 kHz) by a drum loop given as 48 kHz samples, each sample held for its period".into(), ch: vec![hold] },
            Side { label: "B_bandlimited", what: "the same samples through the band-limited input (K = 24)".into(), ch: vec![b] },
            Side { label: "modulator", what: "the drum loop itself".into(), ch: vec![drums[..n].to_vec()] },
        ],
        notes,
    }
}

// ------------------------------------------------------------------ output chains

fn loop_f0(t: f64) -> f64 {
    glide_seq(t, 1.25, &[110.0, 164.81, 130.81, 98.0], 0.004)
}

const LOOP_DUR: f64 = 5.0;
const LOOP_LP_HZ: f64 = 6000.0;

fn loop_beta(t: f64) -> f64 {
    3.2 * loop_f0(t) * (t / LOOP_DUR).powi(2)
}

/// A sine whose 48 kHz output goes through a one-pole low-pass (the "other module") back
/// into its FM input through the sampled input.
fn loop_fm(kind: ChainKind, k: usize, edge: f64) -> Vec<f64> {
    let n = secs(LOOP_DUR);
    let mut chain = Chain::new(kind);
    let mut inp = SampledInput::for_band(k, edge);
    let mut clock = PhaseClock::default();
    let a = 1.0 - (-TAU * LOOP_LP_HZ / FS).exp();
    let mut z = 0.0;
    let mut out = Vec::with_capacity(n);
    for j in 0..2 * n {
        let t0 = j as f64;
        let g = clock.pieces(t0, &ONE, &|t| (loop_f0(t / FS2) + loop_beta(t / FS2) * inp.eval(t / 2.0 - 1.0 - k as f64)) / FS2);
        let (mu, _) = exact::project_tick(&g, &Shape::Sine, &[]);
        if let Some(v) = chain.push(&mu) {
            out.push(v);
            z += a * (v - z);
            inp.push(z);
        }
    }
    out
}

fn feedback_loop() -> CaseOut {
    let n = secs(LOOP_DUR);
    let a = loop_fm(ChainKind::Standard, 24, 20.0 / 48.0);
    let b = loop_fm(ChainKind::LowLatency, 4, 0.125);
    // the same loop with no delay: the low-pass is a state of the ODE
    let mut o = OdeOsc::<2>::new([0.0, 0.0], [true, false]);
    let wc = TAU * LOOP_LP_HZ;
    let f = |t: f64, y: &[f64; 2]| {
        let ts = t / FS2;
        [(loop_f0(ts) + loop_beta(ts) * y[1]) / FS2, wc * (sin_cycles(y[0]) - y[1]) / FS2]
    };
    let sp = exact::spans(2, &[]);
    let mut p = Vec::new();
    let mut g = Vec::new();
    let [c] = run::<1>(n, ChainKind::Standard, |t0, mu| {
        o.tick_into(t0, &sp, &f, &mut p);
        g.clear();
        g.extend(p.iter().map(|q| q[0]));
        mu[0] = exact::project_tick(&g, &Shape::Sine, &[]).0;
    });
    // feedback FM shifts the pitch by the index times the mean of the fed-back signal
    let shift = |x: &[f64]| loop_beta(4.5) * x[4 * FS as usize..].iter().sum::<f64>() / FS;
    let (sa, sb, sc) = (shift(&a), shift(&b), shift(&c));
    let fl = filters();
    let d_std = 143.0 / 2.0;
    let d_low = fl.low.group_delay(1000.0 / FS2) / 2.0;
    let notes = vec![
        format!("Loop delay in A: {:.1} samples of output chain + 24 of input reconstruction = {:.2} ms.", d_std, (d_std + 24.0) / 48.0),
        format!("Loop delay in B: {:.1} samples of output chain (at 1 kHz) + 4 of input reconstruction = {:.2} ms.", d_low, (d_low + 4.0) / 48.0),
        format!("Pitch shift the feedback causes over the last second (index times the mean of the output; the low-pass passes the mean unchanged): A {sa:+.0} Hz, B {sb:+.0} Hz, C (no delay) {sc:+.0} Hz."),
        format!("Low-latency chain, measured: group delay {:.2} / {:.2} / {:.2} ticks at 1 / 10 / 19 kHz (standard chain: 143 at every frequency); passband flat to 1e-4 dB to 19 kHz; worst fold-in to the audio band -197 dB (standard: -202 dB).", fl.low.group_delay(1000.0 / FS2), fl.low.group_delay(10_000.0 / FS2), fl.low.group_delay(19_000.0 / FS2)),
        "Its accuracy, measured on the chain's linear-phase twin (the same amplitude response to 2e-11, so the same aliasing; a constant delay, so it can be compared sample by sample) against the standard chain, 20 Hz – 19 kHz:".to_string(),
    ];
    let mut notes = notes;
    for (name, blep, law, shape) in twin_signals() {
        let render = |kind: ChainKind| {
            let mut clock = PhaseClock::default();
            let [o] = run::<1>(secs(3.0), kind, |t0, mu| {
                let g = clock.pieces(t0, &ONE, &law);
                mu[0] = exact::project_tick(&g, &shape, &[]).0;
            });
            o
        };
        // the twin is 143 − 77 = 66 ticks = 33 samples earlier than the standard chain
        let (s, t) = (render(ChainKind::Standard), render(ChainKind::LowLatencyTwin));
        notes.push(format!("{name}: {:.1} dB. {blep}", snr_band_db(&s[33..], &t)));
    }
    let notes = notes;
    CaseOut {
        sides: vec![
            Side { label: "A_standard", what: "a sine fed back into its own FM input through a 6 kHz low-pass, index rising to 3.2: standard output chain and input (K = 24)".into(), ch: vec![a] },
            Side { label: "B_lowlatency", what: "the same loop on the low-latency chain, input with K = 4 for the loop's 6 kHz band".into(), ch: vec![b] },
            Side { label: "C_nodelay", what: "the same loop with no delay at all (the low-pass solved inside the oscillator's ODE): what an analog patch does".into(), ch: vec![c] },
        ],
        notes,
    }
}

fn stack_root(t: f64) -> f64 {
    glide_seq(t, 0.5, &[110.0, 164.81, 130.81, 196.0, 98.0, 146.83, 220.0, 123.47], 0.003)
}

type Law = Box<dyn Fn(f64) -> f64>;

/// Signals for the low-latency chain's accuracy, after the shootout's cases 1, 9 and 6.
fn twin_signals() -> Vec<(&'static str, &'static str, Law, Shape)> {
    vec![
        ("A saw under thru-zero FM (911.3 Hz, deviation 9 kHz at 2741.9 Hz)", "The shootout's sinc-BLEP scores 78.4 dB on its thru-zero FM saw (case 1).", Box::new(|t| (911.3 + 9000.0 * (TAU * 2741.9 * t / FS2).sin()) / FS2), Shape::Saw),
        ("A static saw at 1244.5 Hz", "The shootout's sinc-BLEP scores 105.1 dB on its static saw (case 9).", Box::new(|_| 1244.5 / FS2), Shape::Saw),
        ("A triangle under thru-zero FM (523.3 Hz, deviation 6 kHz at 1871 Hz)", "The shootout's sinc-BLEP scores 78.2 dB on its thru-zero FM triangle (case 6).", Box::new(|t| (523.3 + 6000.0 * (TAU * 1871.0 * t / FS2).sin()) / FS2), Shape::Triangle { sym: constant(0.5) }),
    ]
}

fn stack_depth(t: f64, _: f64) -> f64 {
    0.4 + 5.0 * step_env(t, 0.5, 0.02, 0.9)
}

const STACK: NetSpec = NetSpec {
    ratios: [1.0, 2.0, 3.51, 5.015],
    m: [[0.0, 2.2, 0.0, 0.0], [0.0, 0.0, 1.4, 0.0], [0.0, 0.0, 0.0, 0.9], [0.0; 4]],
    diff: false,
    root: stack_root,
    depth: stack_depth,
};

fn eco_tier() -> CaseOut {
    let dur = 4.0;
    let n = secs(dur);
    let render = |spec: NetSpec, tier: Tier, wave: Wave| {
        let mut net = Net::new(spec, None, tier, 5, dur);
        let kind = ChainKind::Standard;
        let t = Instant::now();
        let [o] = run::<1>(n, kind, |t0, mu| {
            net.tick(t0);
            net.project(0, wave, 1.0, &mut mu[0]);
        });
        (o, t.elapsed().as_secs_f64())
    };
    let align = |std: &[f64], eco: &[f64]| snr_band_db(std, eco);
    let (a, ta) = render(STACK, Tier::Standard, Wave::Sine);
    let (b, tb) = render(STACK, Tier::Eco, Wave::Sine);
    let mut notes = vec![format!("This FM stack: economy tier within {:.1} dB of the standard tier (20 Hz – 19 kHz); CPU {:.2} s against {:.2} s for {dur} s of audio ({:.1}x).", align(&a, &b), tb, ta, ta / tb)];
    let pair = NetSpec { ratios: [1.0, 1.498, 0.0, 0.0], m: [[0.0, 1.0, 0.0, 0.0], [0.85, 0.0, 0.0, 0.0], [0.0; 4], [0.0; 4]], diff: false, root: |_| 196.0, depth: |t, d| 2.0 * t / d };
    let (pa, tpa) = render(pair, Tier::Standard, Wave::Saw);
    let (pb, tpb) = render(pair, Tier::Eco, Wave::Saw);
    notes.push(format!("A cross-modulating saw pair (index to 2): within {:.1} dB; CPU {:.2} s against {:.2} s ({:.1}x).", align(&pa, &pb), tpb, tpa, tpa / tpb));
    notes.push("These timings were taken single-threaded on a shared 4-core cloud machine.".into());
    CaseOut {
        sides: vec![
            Side { label: "A_standard", what: "a four-operator FM stack (ratios 1 : 2 : 3.51 : 5.015) on an eight-note sequence, standard tier".into(), ch: vec![a] },
            Side { label: "B_eco", what: "the same on the economy tier: one collocation piece per tick, defect bound 1e7; the same output chain".into(), ch: vec![b] },
        ],
        notes,
    }
}

// ------------------------------------------------------------------ coupled-mode voice

/// Two coupled saws driven clockwise round the exceptional point, 4 loops per second, with
/// the gain/loss `hot` times the coupling at its peak (the shootout's scene uses 1.1).
/// `budget`: `(G_max, leak)` of a [`control::GainBudget`], if any. `perturb_at`: a time
/// (in loops) at which 1e-13 is added to two components of the state. Returns the audio and the largest `2π∫γ dt` applied over one loop.
fn coupled(dur: f64, hot: f64, budget: Option<(f64, f64)>, perturb_at: Option<f64>) -> (Vec<f64>, f64) {
    let nsub = 1;
    let n = secs(dur);
    let kappa = 40.0;
    let mut o = OdeOsc::<4>::new([1.0, 0.0, 0.0, 0.0], [false; 4]);
    let mut clock = PhaseClock::default();
    let mut bud = budget.map(|(g, l)| control::GainBudget::new(g, l));
    let scale = std::cell::Cell::new(1.0);
    let gamma = |ts: f64| 0.5 * hot * kappa * (1.0 - (TAU * 4.0 * ts).cos());
    let f = |t: f64, y: &[f64; 4]| {
        let th = -4.0 * t / FS2;
        let d = 250.0 * (TAU * th).sin();
        let g = scale.get() * gamma(t / FS2);
        let a = [
            g * y[0] - 0.5 * d * y[1] - kappa * y[3],
            g * y[1] + 0.5 * d * y[0] + kappa * y[2],
            -g * y[2] + 0.5 * d * y[3] - kappa * y[1],
            -g * y[3] - 0.5 * d * y[2] + kappa * y[0],
        ];
        // the output only depends on the ratio of the modes: keep the norm at 1
        let p = y[0] * y[0] + y[1] * y[1] + y[2] * y[2] + y[3] * y[3];
        let lam = (y[0] * a[0] + y[1] * a[1] + y[2] * a[2] + y[3] * a[3]) / p;
        std::array::from_fn(|i| TAU * (a[i] - lam * y[i]) / FS2)
    };
    let sp = exact::spans(nsub, &[]);
    let mut p = Vec::new();
    let refs = [std::cell::Cell::new(0.0), std::cell::Cell::new(0.0)];
    let (mut applied, mut worst) = (0.0_f64, 0.0_f64);
    let [out] = run::<1>(n, ChainKind::Standard, |t0, mu| {
        let ts = (t0 + 0.5) / FS2;
        if let Some(b) = bud.as_mut() {
            scale.set(b.scale(gamma(ts)));
            b.advance(scale.get() * gamma(ts), 1.0 / FS2);
        }
        applied += TAU * scale.get() * gamma(ts) / FS2;
        if (t0 as usize + 1).is_multiple_of(FS2 as usize / 4) {
            worst = worst.max(applied);
            applied = 0.0;
        }
        if perturb_at.is_some_and(|k| t0 as usize == (k * FS2 / 4.0) as usize) {
            o.y[1] += 1e-13;
            o.y[2] += 1e-13;
        }
        o.tick_into(t0, &sp, &f, &mut p);
        let piece = |u: f64| p.iter().find(|q| u < q[0].domain().1).unwrap_or(p.last().unwrap());
        let gbar = clock.tick(t0, &|_| 220.0 / FS2);
        let mut terms = [(gbar, gbar); 2];
        for m in 0..2 {
            let arg = PhasePoly::interp(
                &|u| {
                    let q = piece(u);
                    let a = q[2 * m + 1].eval(u).atan2(q[2 * m].eval(u)) / TAU;
                    let a = a + (refs[m].get() - a).round();
                    refs[m].set(a);
                    a
                },
                0.0,
                1.0,
            );
            let w = PhasePoly::interp(
                &|u| {
                    let q = piece(u);
                    let e: [f64; 4] = std::array::from_fn(|i| q[i].eval(u));
                    let (p1, p2) = (e[0] * e[0] + e[1] * e[1], e[2] * e[2] + e[3] * e[3]);
                    (if m == 0 { p1 } else { p2 }) / (p1 + p2)
                },
                0.0,
                1.0,
            );
            let mut ph = gbar;
            for k in 0..8 {
                ph.c[k] += arg.c[k];
            }
            terms[m] = (ph, w);
        }
        exact::project_saw_mix_poly(&terms, 0.0, 1.0, &mut mu[0]);
    });
    (out, worst)
}

fn coupled_gain() -> CaseOut {
    let dur = 4.0;
    let hot = 6.0;
    let budget = Some((20.0, 0.25));
    // the README's own measure of conditioning: how far a 1e-13 change of the state moves
    // the output; the worst of five points round a loop
    let sensitivity = |hot: f64, budget: Option<(f64, f64)>| {
        let (base, g) = coupled(dur, hot, budget, None);
        let worst = [4.1, 4.3, 4.5, 4.7, 4.9].iter().map(|&k| -snr_db(&base, &coupled(dur, hot, budget, Some(k)).0, 4800)).fold(f64::NEG_INFINITY, f64::max);
        (base, g, worst)
    };
    let (_, gr, sr) = sensitivity(1.1, None);
    let (a, ga, sa) = sensitivity(hot, None);
    let (b, gb, sb) = sensitivity(hot, budget);
    let notes = vec![
        "Conditioning, measured as in the README: 1e-13 is added to the state at five points round a loop, and the change of the output is given relative to the signal (the worst of the five).".to_string(),
        format!("The shootout's loop (gain/loss peaking at 1.1 times the coupling, 2π∫γ dt = {gr:.0} nepers per loop): {sr:.0} dB."),
        format!("A, gain/loss peaking at {hot} times the coupling, no limit ({ga:.0} nepers per loop): {sa:.0} dB."),
        format!("B, the same request through a gain budget (G_max = 20 nepers, leak 0.25 s; {gb:.0} nepers applied per loop): {sb:.0} dB."),
        "So this render is well conditioned with or without the budget: it keeps the amplitudes' norm at 1 inside the ODE (the output depends only on their ratio), and in that form the flow contracts onto the winning mode. The budget is not needed for accuracy here; what it changes is the sound, by limiting how hard the gesture can drive the pair.".to_string(),
    ];
    CaseOut {
        sides: vec![
            Side { label: "A_unbounded", what: "two coupled saws at 220 Hz driven round the exceptional point 4 times a second, gain/loss peaking at 6 times the coupling".into(), ch: vec![a] },
            Side { label: "B_budget", what: "the same gesture with the gain/loss through `control::GainBudget`".into(), ch: vec![b] },
        ],
        notes,
    }
}

// ------------------------------------------------------------------ networks

fn pair_root(t: f64) -> f64 {
    glide_seq(t, 1.5, &[98.0, 130.81, 82.41, 146.83], 0.006)
}

fn pair_depth(t: f64, dur: f64) -> f64 {
    (0.2 + 5.5 * (t / dur)) * (0.35 + 0.65 * step_env(t, 0.375, 0.03, 0.9))
}

fn cross_pair() -> CaseOut {
    let spec = NetSpec {
        ratios: [1.0, 1.498, 0.0, 0.0],
        m: [[0.0, 1.0, 0.0, 0.0], [0.85, 0.0, 0.0, 0.0], [0.0; 4], [0.0; 4]],
        diff: false,
        root: pair_root,
        depth: pair_depth,
    };
    net_case(6.0, spec, &[(0, Wave::Saw, 0.8, 0.2), (1, Wave::Saw, 0.2, 0.8)], true)
}

fn ring_root(t: f64) -> f64 {
    glide_seq(t, 2.0, &[110.0, 82.41, 123.47], 0.01)
}

fn ring_depth(t: f64, _: f64) -> f64 {
    let lvl = glide_seq(t, 0.5, &[0.35, 1.0, 0.6, 0.85], 0.004);
    4.5 * lvl * (0.3 + 0.7 * step_env(t, 0.5, 0.02, 1.0))
}

fn ring3() -> CaseOut {
    let spec = NetSpec {
        ratios: [1.0, 1.5077, 2.2605, 0.0],
        m: [[0.0, 0.0, 1.0, 0.0], [0.8, 0.0, 0.0, 0.0], [0.0, 0.65, 0.0, 0.0], [0.0; 4]],
        diff: true,
        root: ring_root,
        depth: ring_depth,
    };
    net_case(6.0, spec, &[(0, Wave::Saw, 0.6, 0.1), (1, Wave::Sine, 0.3, 0.3), (2, Wave::Saw, 0.1, 0.6)], true)
}

fn matrix_root(t: f64) -> f64 {
    glide_seq(t, 1.0, &[82.41, 110.0, 73.42, 98.0, 61.74, 92.5, 123.47, 65.41], 0.005)
}

fn matrix_depth(t: f64, dur: f64) -> f64 {
    (0.15 + 3.2 * (t / dur).powf(1.5)) * (0.3 + 0.7 * step_env(t, 0.25, 0.02, 1.0)) * (0.75 + 0.25 * (TAU * 0.31 * t).sin())
}

const MATRIX: NetSpec = NetSpec {
    ratios: [1.0, 1.4983, 2.0052, 3.0071],
    m: [[0.25, 1.1, 0.0, 0.6], [0.9, 0.0, 1.0, 0.0], [0.0, 0.7, 0.2, 1.2], [1.0, 0.0, 0.8, 0.0]],
    diff: false,
    root: matrix_root,
    depth: matrix_depth,
};

fn matrix4() -> CaseOut {
    net_case(8.0, MATRIX, &[(0, Wave::Saw, 0.55, 0.1), (1, Wave::Saw, 0.1, 0.55), (2, Wave::Sine, 0.3, 0.15), (3, Wave::Sine, 0.15, 0.3)], true)
}

fn six_vco() -> CaseOut {
    let dur = 8.0;
    let n = secs(dur);
    let render = |an: Option<Analog>| {
        let mut net = Net::new(MATRIX, an, Tier::Standard, 9, dur);
        // VCO 5: a saw at 2.5x the root, hard-synced to VCO 1, thru-zero FM'd by VCO 3's sine
        // VCO 6: a pulse an octave below the root, its width swept by VCO 4's sine, with a sub
        let a = an.unwrap_or(Analog { tau: 0.0, curve: 0.0, jitter: 0.0, asym: 0.0, offset_hz: 0.0, drift_cents: 0.0, shaper: None });
        let params = CoreParams { reset_ticks: a.tau * FS2, jitter: a.jitter, tz_asym: a.asym, ..CoreParams::IDEAL };
        let (mut c5, mut c6) = (PhaseClock::default(), PhaseClock::default());
        let (mut k5, mut k6) = (AnalogCore::new(params, 51), AnalogCore::new(params, 61));
        let (d5, d6) = (Drift::new(505, a.drift_cents), Drift::new(606, a.drift_cents));
        let (mut g, mut lead, mut ev, mut times) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let wave = |x: f64| a.shaper.map_or_else(|| sin_cycles(x), |d| analog::shaped_sine(x, d));
        let [l, r] = run::<2>(n, ChainKind::Standard, |t0, mu| {
            net.tick(t0);
            for (k, w, gl, gr) in [(0, Wave::Saw, 0.3, 0.05), (1, Wave::Saw, 0.05, 0.3), (2, Wave::Sine, 0.15, 0.1), (3, Wave::Sine, 0.1, 0.15)] {
                let mut m = [0.0; MOMENTS];
                net.project(k, w, 1.0, &mut m);
                axpy(&mut mu[0], gl, &m);
                axpy(&mut mu[1], gr, &m);
            }
            // VCO 5
            let net_ref = &net;
            let dev = |ts: f64| 900.0 * (0.1 + 0.9 * (ts / dur)) * (0.4 + 0.6 * step_env(ts, 0.5, 0.03, 1.0));
            let law5 = |t: f64| {
                let ts = t / FS2;
                let f = (2.5 * matrix_root(ts) + dev(ts) * wave(net_ref.phase(2, t - t0))) * d5.ratio(ts) + a.offset_hz;
                hf_trim(f, a.tau) / FS2
            };
            c5.pieces_into(t0, &ONE, &law5, &mut g);
            net.comp(0, &mut lead);
            ev.clear();
            exact::sync_events(&lead, 0.0, TzSyncMode::RisingEdgeOnly, &mut ev);
            times.clear();
            times.extend(ev.iter().map(|e| e.0));
            k5.tick(&g, &times);
            let mut m = [0.0; MOMENTS];
            k5.project(&CoreWave::CurvedSaw { k: a.curve }, &mut m);
            axpy(&mut mu[0], 0.22, &m);
            axpy(&mut mu[1], 0.22, &m);
            // VCO 6
            let law6 = |t: f64| {
                let ts = t / FS2;
                hf_trim(0.5 * matrix_root(ts) * d6.ratio(ts) + a.offset_hz, a.tau) / FS2
            };
            c6.pieces_into(t0, &ONE, &law6, &mut g);
            k6.tick(&g, &[]);
            let duty = PhasePoly::interp(&|u| 0.5 + 0.38 * wave(net_ref.phase(3, u)), 0.0, 1.0);
            let mut m = [0.0; MOMENTS];
            k6.project(&CoreWave::Pulse { duty }, &mut m);
            let mut s = [0.0; MOMENTS];
            k6.project_sub(1, &mut s);
            for c in 0..2 {
                axpy(&mut mu[c], 0.2, &m);
                axpy(&mut mu[c], 0.18, &s);
            }
        });
        vec![l, r]
    };
    CaseOut {
        sides: vec![
            Side { label: "A_ideal", what: "ideal: the four-VCO matrix of case 21, plus a saw at 2.5x the root hard-synced to VCO 1 and thru-zero FM'd by VCO 3, plus a pulse an octave down with its width driven by VCO 4 and a sub-octave square".into(), ch: render(None) },
            Side { label: "B_analog", what: "the same patch on analog cores: reset times, curved ramps, jitter, thru-zero mismatch, shaped sines, six independent drifts".into(), ch: render(Some(VINTAGE)) },
        ],
        notes: vec![],
    }
}
