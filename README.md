![CB-SPMP: continuous-time shifted-Legendre moment projection for thru-zero FM and hard sync. The moment and ring formulas beside a painting by Anatoliy Griaznov of a blue kettle on a red cloth](docs/banner.jpg)

<sub>Banner and social card painting: Anatoliy Griaznov.</sub>

# CB-SPMP v3: Collocated, Event-Exact Legendre Projection oscillator

CB-SPMP v3 runs at 2x the output rate. All engines are scored against one reference: the same
signal rendered at **4096x**. On every one of its 17 test cases, v3 leads every popular
anti-aliasing technique (sinc-BLEP/minBLEP, polyBLEP, ADAA) and two shipped libraries' own
oscillators ([FunDSP](https://github.com/SamiPerttu/fundsp) and [Faust](https://faust.grame.fr)'s
`oscillators.lib`: wavetables, PTR, DPW) by **at least +59 dB**, and by more than +100 dB on 7 of
them. With every case's modulation depth doubled and quadrupled, v3 stays at 129 dB or better
while the popular methods fall further (see [Harder modulation](#harder-modulation)).
Its core formulas are proved in Lean 4 + Mathlib. The index arithmetic behind its unchecked SIMD
loads, and its per-tick level controller, are proved on the shipped Rust code through Anneal.
[Formal verification](#formal-verification) says what is and is not covered.

The test cases cover:

- extreme thru-zero FM (TZFM);
- self-FM and cross-FM;
- FM stacks and rings;
- hard sync in both directions;
- PWM/PAM;
- wavefolding;
- sequenced and enveloped modulation;
- complex single-voice modulation: gliding sequences, FM-of-FM modulators,
  polyrhythmic modulator sums, sequenced PWM, FM'd sync leaders (cases 14–17).

- **Math:** `MATH_SPEC.md` (full specification, accuracy argument, errata).
- **Engine:** `src/exact.rs` (v3 core) and `src/simd.rs` (AVX2/FMA and NEON kernels).
- **Polyphony:** `src/bank.rs` runs four voices at once, one in every SIMD lane, at 4.7 to 11.5 times
  the speed of separate voices, with scores at least as high on every case ([Four voices at
  once](#four-voices-at-once)).
- **Proofs:** `anneal/EngineProofs.lean` (21 theorems) and `anneal/BankProofs.lean` (19 theorems on the
  four-voice engine), both with 0 `sorry`, and Anneal proofs of the shipped Rust index and
  level-control helpers (`anneal/v3_*`).
- **Comparison:** `src/bin/render_shootout/`, writing to `output_wavs/`.
- **Analog core and playability:** `src/analog.rs`, `src/input.rs`, `src/lowlat.rs`, `src/control.rs`:
  finite reset time, jitter, thru-zero mismatch, soft sync and drift rendered on the same exact
  projection; a band-limited input for sampled modulators; a 0.19 ms minimum-phase output chain at the standard chain's stopband depth
  ([Analog core, inputs and output chains](#analog-core-inputs-and-output-chains)).
- **Coupled-mode voice:** two coupled saws with sweep-speed and loop-direction controls, 178–183 dB
  against the 4096x reference ([Coupled-mode voice](#coupled-mode-voice)).

## The idea

An anti-aliased oscillator has to produce samples of $(h * y)(t)$. Here $y(t) = W(\phi(t))$ is the
ideal continuous waveform and $h$ is a low-pass kernel.

CB-SPMP never samples $y$.

1. **Phase as polynomials.** On each 2x tick the phase is a set of degree-7 polynomials, one per piece
   between control breakpoints.
2. **Events.** The waveform's events (wraps, corners, pulse edges, sync resets, fold kinks) are
   **roots** of those polynomials.
3. **Moments.** Between events, the 16 Legendre coordinates
   $\mu_d = \int_0^1 P_d(2u-1)\,W(\phi(u))\,du$ are computed exactly for the phase polynomial:
   in closed form for the piecewise-polynomial waveforms (saw, triangle, pulse), and by 16-point
   Gauss–Legendre on sub-pieces of at most a quarter cycle for the sine and the folder (exact to
   degree 31).
4. **Filtering.** The kernel $h$ is applied in those coordinates: a 32-tick Kaiser sinc stored as a
   $32\times16$ matrix, then a halfband. Both have −202 dB stopbands.

The phase polynomials have two sources:

- **An analytic frequency law (FM, sequences, envelopes):** Gauss collocation of $\phi' = \omega$. The
  increment is Gauss quadrature, exact to degree 13.
- **A feedback network (self-FM, cross-FM, stacks, rings):** 7-stage Gauss–Legendre collocation of the
  ODE. This is order 14 and symplectic. The collocation polynomial *is* the phase, so one object
  integrates the dynamics and carries the anti-aliasing.

No step table, no integration across a discontinuity, and no locally linear phase are involved. Thru-zero,
sync and feedback need no special cases.

## Results

`cargo run --release --features external-compare,faust-compare --bin render_shootout` renders 17 cases and scores
every engine by SNR in 20 Hz–19 kHz against the **4096x reference**. Higher is better. Each 2 s
case is scored on its central 1.66 s: 8192 samples at each end are left out, so the filters'
start-up and the FFT window's edges do not enter the score. The tables below are generated from
`docs/results.csv` (a copy of `output_wavs/results.csv`) by `scripts/readme_tables.py`; the full
report is `docs/SHOOTOUT_REPORT.md`.

**The reference.** The same signal at 4096x: every sub-tick holds the waveform's exact mean over
the sub-tick; the phase follows Simpson's rule on the frequency law, or RK4 on a network's ODE,
split at control breakpoints, with Kahan-summed phase; a −200 dB Kaiser decimator brings it to
48 kHz. `TRUTH_OS` changes its rate.

**The engines compared.**

| Engine | Rate | What it is |
|---|---|---|
| **CB-SPMP v3** | 2x | this repository: exact Legendre moments of the collocated phase, −202 dB filter |
| sinc-BLEP | 2x | Kaiser-windowed sinc step residuals (β = 10, ±16 samples) with BLAMP |
| polyBLEP | 2x | 2-sample polynomial step residuals with BLAMP |
| ADAA | 2x | first-order antiderivative anti-aliasing: each sample is the waveform's exact mean over the sample, from its antiderivative; Simpson/RK4 phase |
| [FunDSP](https://github.com/SamiPerttu/fundsp) | 2x | an independent Rust synthesis library's own oscillators and patches, unmodified from crates.io (`--features external-compare`); the best of its engines per case |
| [Faust](https://faust.grame.fr) | 2x | the Faust standard library's `oscillators.lib` (Faust 2.70.3), compiled by Faust to C++ in double precision (`faust/`, `--features faust-compare`): PTR saw (`os.sawtooth`), DPW saws, pulses and triangles of orders 2–4, table and `sin` sines, the naive `lf_*` phasors, and FM patches of them; the best of its engines per case |

Every engine runs at v3's rate. sinc-BLEP, polyBLEP, FunDSP and Faust go through v3's own halfband; ADAA
gets its own −200 dB-class decimator. The BLEP engines are given the exact phase integral per sample,
and every discontinuity is solved on the sample's quadratic phase (moving PWM edges and the sync
leader's crossing included), which is stronger than their textbook form.

### Accuracy (SNR against the 4096x reference, dB)

| Case | **CB-SPMP v3 2x** | sinc-BLEP 2x | polyBLEP 2x | ADAA 2x | FunDSP 2x | Faust 2x | v3 lead |
|---|---:|---:|---:|---:|---:|---:|---:|
| 1 saw TZFM, deviation to 18 kHz | **159.8** | 78.4 | 28.7 | 30.8 | 17.8 | 14.7 | **+81.4** |
| 2 sine TZFM, deviation to 42 kHz | **165.4** | — | — | 32.9 | 103.7 | 106.4 | **+59.0** |
| 3 inertial self-FM saw (ODE) | **152.4** | — | — | 52.4 | 33.1 | 28.5 | **+100.0** |
| 4 cross-FM saw pair (ODE) | **141.3** | — | — | -0.7 | 0.0ᶠ | 0.0 | **+141.3** |
| 5 bidirectional hard sync under TZFM | **168.8** | 100.8 | 29.8 | 35.3 | 15.4ᵖ | 13.0 | **+68.0** |
| 6 triangle, symmetry 0.5→0.08, TZFM | **181.9** | 78.2 | 36.2 | 49.0 | 4.5ᵖ | — | **+103.7** |
| 7 DC-balanced PWM + PAM pulse, TZFM | **167.2** | 78.4 | 29.6 | 34.2 | 18.1 | 16.1 | **+88.8** |
| 8 Buchla-259-style folder, TZFM | **155.0** | — | — | 20.3 | 20.4 | 20.4 | **+134.6** |
| 9 static saw | **175.8** | 105.1 | 36.6 | 42.5 | 37.1 | 39.9 | **+70.7** |
| 10 static sine | **223.0** | — | — | 156.8 | 140.2 | 150.8 | **+66.2** |
| 11 4-op FM stack, 8-step sequence, per-step ADSR on 3 indices (ODE) | **193.9** | — | — | 70.2 | 0.6 | 0.0 | **+123.7** |
| 12 3-op cross-mod ring, sequenced × enveloped depth (ODE) | **180.5** | — | — | 47.1 | 34.3 | 40.9 | **+133.4** |
| 13 self-feedback FM, 6-step sequence, ADSR-swept feedback (ODE) | **182.7** | — | — | 49.3 | 9.8 | 37.9 | **+133.4** |
| 14 saw: gliding 8-step sequence, FM-of-FM modulator, per-step depth envelope × LFO | **178.8** | 108.3 | 40.1 | 45.9 | 29.8 | 26.1 | **+70.5** |
| 15 triangle: vibrato, three incommensurate modulators, swept depth under tremolo | **196.5** | 102.6 | 52.7 | 68.4 | 42.7 | 59.0 | **+93.9** |
| 16 pulse: gliding 12-step bass, sequenced PWM + LFO, AM'd modulator, enveloped depth | **179.1** | 97.2 | 41.3 | 44.9 | 31.3 | 27.3 | **+81.9** |
| 17 hard sync: FM'd TZ leader, sequenced follower with vibrato and FM | **171.5** | 93.8 | 32.5 | 38.2 | 16.5 | 14.5 | **+77.7** |

**Against each technique** (v3's lead over it, on the cases it runs on):

| Technique | Cases it runs on | v3 lead: smallest | median | largest |
|---|---:|---:|---:|---:|
| sinc-BLEP (minBLEP class) | 9 / 17 | **+68.0** | +81.4 | +103.7 |
| polyBLEP | 9 / 17 | **+131.1** | +139.0 | +145.7 |
| ADAA (1st order) | 17 / 17 | **+66.2** | +133.0 | +142.0 |
| FunDSP (wavetable, polyBLEP, patches) | 17 / 17 | **+61.7** | +147.8 | +193.3 |
| Faust `oscillators.lib` (PTR, DPW, table, naive) | 16 / 17 | **+59.0** | +143.1 | +193.9 |

"v3 lead" is v3's margin over the best other engine on that case.
"—": the method has nothing to correct there. BLEP only corrects jumps, and the sine, folder and
ODE-network signals are smooth waveforms whose aliasing comes from the modulation itself.

- **ADAA.** On case 8 the folder has no closed-form antiderivative here, so its ADAA figure is a
  point-sampled 2x. On case 4 RK4 at 2x loses the cross-FM pair entirely (see ᶠ).
- **FunDSP.** ᵖ built from FunDSP parts the way synths commonly do it: hard sync resets its polyBLEP saw
  when the leader wraps; the morphing triangle integrates its polyBLEP pulse (width = symmetry). Its
  polyBLEP assumes positive frequency, so through-zero FM costs it most. ᶠ this pair amplifies a
  10⁻⁷-cycle phase error about 10⁵-fold over 2 s (`examples/cross_sensitivity.rs`), so FunDSP's f32
  interface decorrelates it at any rate. Its independent polyBLEP saw agrees with this repository's own
  (37.1 vs 36.6 dB on the static saw), which checks the BLEP baselines.
- **Faust.** Its band-limited `sawN`, `pulsetrainN` and `triangleN` (DPW) clip |f| to at least 20 Hz
  and scale by 1/f, and `saw2ptr` takes |f|, so none of them can follow through-zero FM: they score
  0 dB on the TZFM cases. There its naive `lf_*` phasors, which take either sign of f, are its best
  engine. On the static saw its PTR saw scores 39.9 dB, in line with the polyBLEP baselines here
  (36.6 and 37.1 dB). Faust ships no band-limited hard sync and no variable-symmetry triangle.
- **Case 4, the chaotic cross-FM pair.** The pair amplifies any phase error about 10⁵-fold over
  2 s, so here v3's own error sets the score: 141.3 dB, the same against a 1024x and a 4096x
  reference. The engine splits a network's pieces by their collocation defect
  (`MATH_SPEC.md` §2.4); that took this case from 126.7 to 141 dB. It is v3's most expensive case;
  `max_level` trades that cost against accuracy (see [Real-time behaviour](#real-time-behaviour)).
- **What limits v3's other scores.** Elsewhere the reference's own error dominates: going from a
  1024x to a 4096x reference raised v3 by 12–24 dB per case. v3's true error is at or below
  these figures.

### Harder modulation

`SHOOTOUT_DEPTH=d` multiplies every case's modulation by `d`: FM deviation, sync-leader swing,
network coupling, operator indices and feedback. The table gives v3 and the best of sinc-BLEP,
polyBLEP and ADAA on each case at 1x, 2x and 4x depth, all against the 4096x reference
(`docs/sweep/`, `scripts/sweep_tables.py`). FunDSP and Faust are left out: their adapters do not
take the depth scale.

| Case | v3: 1x | 2x | 4x | best popular: 1x | 2x | 4x | v3 lead: 1x | 2x | 4x |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | **159.8** | **158.1** | **152.1** | 78.4 | 74.0 | 68.2 | +81.4 | +84.1 | +83.9 |
| 2 | **165.4** | **159.0** | **152.5** | 32.9 | 25.9 | 15.3 | +132.5 | +133.1 | +137.2 |
| 3 | **152.4** | **140.4** | **129.3** | 52.4 | 63.3 | 61.2 | +100.0 | +77.1 | +68.1 |
| 4 | **141.3** | **162.1** | **129.5** | -0.7 | -0.6 | -1.6 | +142.0 | +162.7 | +131.1 |
| 5 | **168.8** | **168.8** | **167.7** | 100.8 | 59.3 | 30.3 | +68.0 | +109.5 | +137.4 |
| 6 | **181.9** | **176.5** | **170.8** | 78.2 | 69.6 | 58.3 | +103.7 | +106.9 | +112.5 |
| 7 | **167.2** | **162.9** | **154.5** | 78.4 | 75.2 | 71.4 | +88.8 | +87.7 | +83.1 |
| 8 | **155.0** | **145.5** | **136.0** | 20.3 | 12.4 | 9.2 | +134.7 | +133.1 | +126.8 |
| 9 | **175.8** | **175.8** | **175.8** | 105.1 | 105.1 | 105.1 | +70.7 | +70.7 | +70.7 |
| 10 | **223.0** | **223.0** | **223.0** | 156.8 | 156.8 | 156.8 | +66.2 | +66.2 | +66.2 |
| 11 | **193.9** | **185.4** | **177.3** | 70.2 | 57.9 | 42.5 | +123.7 | +127.5 | +134.8 |
| 12 | **180.5** | **179.5** | **178.8** | 47.1 | 46.1 | 45.6 | +133.4 | +133.4 | +133.2 |
| 13 | **182.7** | **180.8** | **179.7** | 49.3 | 49.6 | 48.9 | +133.4 | +131.2 | +130.8 |
| 14 | **178.8** | **175.8** | **173.2** | 108.3 | 106.8 | 104.2 | +70.5 | +69.0 | +69.0 |
| 15 | **196.5** | **195.7** | **189.7** | 102.6 | 95.1 | 86.4 | +93.9 | +100.6 | +103.3 |
| 16 | **179.1** | **175.1** | **172.6** | 97.2 | 93.9 | 87.4 | +81.9 | +81.2 | +85.2 |
| 17 | **171.5** | **162.2** | **155.3** | 93.8 | 35.4 | 29.6 | +77.7 | +126.8 | +125.7 |

At 4x depth, v3 still scores 129 dB or more on every case. From 1x to 4x depth its lead over the
best popular method grows on 8 cases, is unchanged on the static cases 9 and 10, and shrinks by at
most 8 dB on cases 7, 8 and 12–14. The popular methods fail where the modulation gets hard:
sinc-BLEP on hard sync drops from 100.8 to 30.3 dB (case 5) and from 93.8 to 29.6 dB (case 17),
and ADAA on the sine TZFM drops from 32.9 to 15.3 dB (case 2).

- **What v3 loses at depth.** From 1x to 4x depth v3 loses up to 19 dB (case 8). At least part of
  that is the reference's own error, which also grows with the modulation: at 2x depth, a 4096x
  reference instead of a 1024x one raised v3's scores by 12–30 dB.
- **The two strongest feedback networks** (cases 3 and 4) at 4x depth: v3 and the reference agree to
  about 129 dB. Raising v3's resolution (level cap 8; 8 pieces per tick) changed neither score, and
  a 4x finer reference (1024x → 4096x) moved them by under 2 dB. This is consistent with the
  networks amplifying f64 rounding in every integrator alike: a floor that a finer method does
  not move. These are the two cases where v3's lead shrinks by more (by 32 and 11 dB).
- **Case 4 at 2x depth scores higher than at 1x** (162.1 vs 141.3 dB): the stronger coupling
  changes the pair's dynamics, and over these 2 s it amplifies less error.

### Measurements (CPU)

| Case | v3 2x CPU (s) | v3 real-time factor | ADAA 2x | polyBLEP 2x | sinc-BLEP 2x |
|---|---:|---:|---:|---:|---:|
| 1 | 0.12 | 16.7x | 0.04 | 0.07 | 0.08 |
| 2 | 0.14 | 14.3x | 0.05 | — | — |
| 3 | 0.83 | 2.4x | 0.08 | — | — |
| 4 | 1.98 | 1.0x | 0.18 | — | — |
| 5 | 0.18 | 11.1x | 0.04 | 0.04 | 0.08 |
| 6 | 0.49 | 4.1x | 0.05 | 0.03 | 0.04 |
| 7 | 0.25 | 8.0x | 0.07 | 0.15 | 0.19 |
| 8 | 1.25 | 1.6x | 0.03 | — | — |
| 9 | 0.11 | 18.2x | 0.03 | 0.03 | 0.04 |
| 10 | 0.10 | 20.0x | 0.04 | — | — |
| 11 | 1.05 | 1.9x | 0.11 | — | — |
| 12 | 0.83 | 2.4x | 0.09 | — | — |
| 13 | 0.85 | 2.4x | 0.22 | — | — |
| 14 | 0.20 | 10.0x | 0.08 | 0.14 | 0.19 |
| 15 | 0.53 | 3.8x | 0.09 | 0.08 | 0.08 |
| 16 | 0.94 | 2.1x | 0.67 | 0.27 | 0.28 |
| 17 | 0.21 | 9.5x | 0.07 | 0.14 | 0.11 |

Seconds of single-thread CPU to render the 2 s case, measured while all 17 cases and their 4096x
references render in parallel on a shared 4-core cloud machine, so absolute times are
pessimistic: see [Real-time behaviour](#real-time-behaviour) for single-voice figures.
"Real-time factor" is 2 s divided by v3's CPU time. BLEP and ADAA are cheaper than v3 per sample,
and 59–145 dB less accurate on the same cases. These BLEP and ADAA engines are not minimal: they
get the exact phase integral and v3's halfband. A textbook polyBLEP voice with no output filter
costs much less than its figures here.

### The WAVs

Every case writes 32-bit float WAVs to `output_wavs/`, all files of one case at one gain:

| File | Contents |
|---|---|
| `*_cb_spmp_v3.wav` | CB-SPMP v3 |
| `*_reference_4096x.wav` | the 4096x reference |
| `*_sincblep_2x.wav`, `*_polyblep_2x.wav` | the BLEP engines |
| `*_fundsp_*.wav`, `*_faust_*.wav` | FunDSP's and Faust's engines |
| `*_adaa_2x.wav` | ADAA |
| `*_diff_v3_vs_reference.wav` | v3's in-band error, at its true level |

`python3 scripts/listen.py` then builds `output_wavs/listen/*_all_engines.wav`: per case, every
engine in turn (reference, v3, sinc-BLEP, polyBLEP, ADAA, FunDSP, Faust) with a spoken name and
score before each (Kokoro neural TTS, see the script), RMS-matched to the reference;
`listen/INDEX.md` has the times.

### Scope

On all 17 cases, v3 at 2x is closer to the 4096x reference than every engine compared: sinc-BLEP
by 68–104 dB, polyBLEP by 131–146 dB, ADAA by 66–142 dB, FunDSP by 62–193 dB and Faust by
59–194 dB. The accuracy argument (`MATH_SPEC.md` §5) explains why: v3's error has no term that
grows with modulation depth, event count or rotation direction, and the depth sweep shows it.
These results cover the cases and engines in the shootout.

### What the numbers mean

- **Latency.** The output filters are linear-phase: half of the 32-tick ring kernel plus half of the
  255-tap halfband is 143 ticks at 96 kHz, about 1.5 ms (72 samples at 48 kHz). The scores align
  every engine to the reference with a fractional delay, so this latency costs nothing in the tables.
  A playable synth voice would feel it, as it would any oversampled engine's decimator.
- **CPU.** v3 costs more than BLEP or ADAA. Its cost is mostly event location and moments for the
  waveform cases, and collocation for the ODE cases.

### Prior art

Each ingredient of v3 is an established technique:

- exact sample-interval averages of the waveform: antiderivative anti-aliasing (ADAA; Parker et al.,
  2016) and its higher-order forms;
- convolving the continuous waveform with a band-limited kernel: the BLIT/BLEP family (Stilson and
  Smith, 1996; Brandt, 2001);
- a filter kernel held as per-tick polynomials: polynomial-based (Farrow-type) interpolation
  filters;
- locating discontinuities as roots of the step's dense output: event location in ODE solvers;
- Gauss–Legendre collocation (Butcher, Hairer–Wanner) with defect-based step control (Enright).

What is new here is how they fit together. The collocation polynomial that integrates the phase
(or the feedback network) is used directly as the anti-aliasing phase. The exact Legendre moments
of the continuous waveform under that polynomial are filtered in the Legendre basis. That gives one
code path, with no special cases, for thru-zero FM, hard sync in both directions, and feedback
networks. We know of no published oscillator built this way, but the novelty is in the
combination, not in new mathematics.

## Coupled-mode voice

The shootout cases modulate one oscillator's phase. The coupled-mode voice adds two performance
controls that come from the dynamics of a pair of coupled oscillators rather than from a phase law.
Its two saws exchange energy like the two levels of a driven two-mode system:

$$
z' = 2\pi i\,H(t)\,z,\qquad
H = \begin{pmatrix} f_0 + \Delta/2 - i\gamma & \kappa \\ \kappa & f_0 - \Delta/2 + i\gamma \end{pmatrix}\ \text{(Hz)},
$$

with detuning $\Delta$, coupling $\kappa$ and gain/loss $\gamma$. Each mode sounds as a saw on its
full phase $\Phi_j = \arg(z_j)/2\pi$, weighted by its share of the energy,
$y = \sum_j |z_j|^2/(|z_1|^2+|z_2|^2)\cdot\mathrm{saw}(\Phi_j)$. The full phase carries the
frequency shifts the coupling causes: the avoided crossing, and the split of the coupled modes to
$f_0 \pm \kappa$.

**The two controls:**

- **Sweep speed (Landau–Zener).** When $\Delta$ crosses zero, the energy stays in its mode with
  probability $\exp(-4\pi^2\kappa^2/|d\Delta/dt|)$. A slow sweep follows the avoided crossing, so the
  heard pitch turns back. A fast sweep jumps through it, so the pitch carries on. The same gesture,
  played at different speeds, gives different notes.
- **Loop direction (exceptional point).** At $\Delta = 0,\ \gamma = \kappa$ the two
  eigenfrequencies merge. Driving $(\Delta, \gamma)$ round a loop that encloses that point ends, from
  either starting mode, in the coupled mode at $f_0 - \kappa$ when the loop runs anticlockwise in the
  $(\Delta, \gamma)$ plane, and at $f_0 + \kappa$ when it runs clockwise.

Both effects are textbook physics (Landau and Zener, 1932; asymmetric mode switching by encircling
an exceptional point, Doppler et al., *Nature* 2016). Our prior-art searches
(`reports/Physics TZFM primitive prior art.md` and `research_notes/Physics TZFM primitive prior art/control_law_gaps.md`) found no
synthesizer or audio paper that uses either one as a control. The signal itself is still a sum of
two modulated saws: what is new is the control law, not the waveform.

**How v3 renders it.** In the frame turning at the common pitch, $z = e^{2\pi i\bar\phi}\,\tilde c$
with $\bar\phi' = f_0$, the amplitudes obey $\tilde c' = 2\pi i\,(H - f_0)\,\tilde c$. That equation
holds only the slow controls ($\Delta, \gamma, \kappa$, no pitch and no TZFM), and the full phases
are $\Phi_j = \bar\phi + \arg(\tilde c_j)/2\pi$. So:

1. one `PhaseClock` carries the pitch and its TZFM, tick by tick;
2. the amplitudes are collocated once per 32 ticks (7-stage Gauss–Legendre, as for the feedback
   networks);
3. per block, each mode's $\arg(\tilde c_j)/2\pi$ and energy weight are degree-6 interpolants on
   stretches halved until they are within $10^{-12}$;
4. per tick, both weighted saws are projected exactly in one pass
   (`exact::project_saw_mix_poly`): between wraps the integrand is a polynomial of degree ≤ 14.

**Scenes** (2 s each; `src/bin/render_shootout/coupled.rs`):

| Scene | What it plays |
|---|---|
| c1 | 330 Hz, detuning ±600 Hz, coupling 25 Hz; the detuning crosses zero at a rate rising from 0.75 to 40 sweeps/s: the pitch turns back at first, then sweeps through |
| c2 | c1 plus deep TZFM of the common pitch (287.3 Hz modulator, deviation 0 → 2.4 kHz) |
| c3 | 220 Hz, coupling 40 Hz; detuning and gain/loss driven anticlockwise round the exceptional point, 4 loops/s: each loop ends at $f_0 - \kappa$ |
| c4 | c3 driven clockwise: each loop ends at $f_0 + \kappa$ |
| c5 | c4 plus deep TZFM (173.9 Hz modulator, deviation 0 → 2 kHz) |

**Accuracy** (SNR against the 4096x reference, dB; `docs/coupled_results.csv`). The BLEP and ADAA
engines use the same amplitude dynamics, integrated by RK4 at 32 steps per 2x sample, so only the
anti-aliasing is compared:

| Scene | v3 2x | sinc-BLEP 2x | ADAA 2x | polyBLEP 2x | v3 lead |
|---|---:|---:|---:|---:|---:|
| c1 | **179.9** | 96.8 | 47.2 | 41.2 | +83.1 |
| c2 | **177.6** | 91.7 | 44.1 | 38.5 | +85.9 |
| c3 | **183.1** | 106.6 | 50.5 | 45.2 | +76.5 |
| c4 | **183.1** | 106.9 | 50.1 | 43.8 | +76.2 |
| c5 | **178.5** | 98.4 | 45.3 | 39.7 | +80.1 |

In the renders, c3's loops settle near 199 Hz and c4's near 265 Hz, in the reference and in v3 alike.

**CPU.** One voice costs 0.13–0.18 s of one core per 2 s of audio (about 7–9 % of a core), measured
single-threaded on the build machine.

**Conditioning.** Gain/loss amplifies whichever mode is winning, and with it the rounding error in
the share of the losing mode. The scenes keep the loop's net gain near $e^{23}$ between the modes.
That still picks the end mode to 99.3 % of the energy, and rounding is amplified only about 14×.
A first version used about $e^{188}$ per loop. There, a $10^{-13}$ change of the state moved the
output by −71 dB, so no two renders, the reference included, could agree beyond rounding. A synth
exposing this control should bound $\int\gamma\,dt$ in the same way.

Run it with:

```bash
COUPLED=1 ./target/release/render_shootout
```

`COUPLED_SCENES=1,3` picks scenes. The WAVs go to `output_wavs/` as `c*_reference_4096x.wav`,
`c*_cb_spmp_v3.wav`, `c*_sincblep_2x.wav`, `c*_polyblep_2x.wav` and `c*_adaa_2x.wav`, with each
scene's mode-1 energy share in `c*_mode1_share.txt`.

## Analog core, inputs and output chains

The engine above renders ideal waveforms from formulas, through a 1.5 ms linear-phase filter.
This layer is what a playable instrument needs on top of it. Everything in it reuses the exact
projection: an imperfection of a real VCO core is either an event on the phase polynomial or a
polynomial segment in time, so it costs no aliasing. `cargo run --release --bin render_ab` renders
22 A/B listening cases; [`docs/AB_REPORT.md`](docs/AB_REPORT.md) lists them with the figures quoted
here.

**Analog core** (`src/analog.rs`). `AnalogCore::tick` turns a tick's drive phase into segments on
which the core phase $\theta \in [0, 1]$ is one polynomial; any waveform is then integrated over them.

- **Finite reset time.** At the threshold the core phase sweeps back to 0 over a fixed time
  $\tau$, during which the frequency input is ignored. The period is $1/f + \tau$ and the edge
  is a ramp. The flyback is one more linear segment, so saw and pulse stay exact polynomials.
- **Threshold jitter.** The comparator trips at $1 - \sigma(1 + r)$, $r$ uniform in $[-1, 1]$
  per cycle; the ramp rate is scaled by $1 - \sigma$, which leaves the mean pitch unchanged.
- **Thru-zero mismatch.** The core advances by $(1 + a)\,d\phi$ going forward and
  $(1 - a)\,d\phi$ in reverse. The change of direction is a turning point of the drive
  polynomial, so each arc is that polynomial scaled.
- **Soft sync.** A sync pulse acts only within `sync_window` of the threshold, and resets the
  phase by `sync_amount` of the way to zero.
- **Waveforms.** Saw, RC-curved saw, comparator pulse, triangle, sine, sub-octave squares from
  flip-flops clocked by the core's own resets, and any ideal `Shape` read at a multiple of the
  core phase. The sine is a pure sine of the core phase: the core's drift and mismatch move its
  pitch and add no harmonics. A triangle through a differential-pair shaper
  (`CoreWave::ShapedSine`, how a triangle-core VCO makes its sine) is an option; at drive 1.5 its
  3rd harmonic is at −37 dB and its 5th at −40 dB.
- **Drift.** `Drift` is a fixed sum of sines with a 1/f spectrum from 0.03 to 6 Hz: an
  analytic function of time, so it enters the frequency law at no cost in accuracy.

With every imperfection off, the core's moments agree with `project_tick` to rounding
(`tests/analog.rs`).

**Sampled modulation input** (`src/input.rs`). `SampledInput` reconstructs the band-limited signal
through 48 kHz samples as one degree-11 polynomial per sample interval (a Kaiser-windowed sinc of
half-width $K$ samples in Farrow form), which `PhaseClock` integrates like any other law. It runs
$K$ samples late. A 220 Hz saw under FM (deviation to 2.5 kHz) by a 1 kHz + 7.3 kHz modulator,
given once as a formula and once as samples, agrees in 20 Hz–19 kHz to:

| $K$ (samples) | input delay | agreement |
|---:|---:|---:|
| 16 | 0.33 ms | 79.5 dB |
| 24 | 0.50 ms | 125.5 dB |
| 32 | 0.67 ms | 187.8 dB |

With a drum loop as the FM source, holding each sample for its period (what a per-sample
frequency update does) is 33.3 dB from the $K = 64$ reconstruction; the $K = 24$ input is
106.2 dB from it.

**Low-latency output chain** (`src/lowlat.rs`). `OutFilter` is the projection kernel and halfband
with their lengths as parameters; the kernel is still applied exactly, in the Legendre basis.
`OutFilter::low_latency` keeps the standard chain's stopband depth and gives up only its linear
phase: the halfband is the minimum-phase filter with the amplitude response of a 131-tap Kaiser
design (equal to $2 \times 10^{-11}$ at every frequency).

| Chain | Kernel | Halfband | Delay at 1 kHz | Worst fold-in to 0–19 kHz |
|---|---|---|---:|---:|
| standard (`V3Filter`) | 32 ticks | 255 taps, linear phase | 143 ticks (1.49 ms) | −202 dB |
| low-latency (`OutFilter::low_latency`) | 24 ticks | 131 taps, minimum phase | 18.1 ticks (0.19 ms) | −197 dB |

The low-latency chain's delay rises to 26.0 ticks at 19 kHz, and it has no pre-ringing. A
minimum-phase output cannot be compared with a linear-phase one sample by sample, so its accuracy
is measured on its linear-phase twin (the same kernel and the 131-tap design before the
conversion: the same amplitude response, so the same aliasing) against the standard chain, in
20 Hz–19 kHz:

| Signal | twin against standard chain | sinc-BLEP 2x on the shootout's case of that kind |
|---|---:|---:|
| saw under thru-zero FM | 193.8 dB | 78.4 dB (case 1) |
| static saw | 194.6 dB | 105.1 dB (case 9) |
| triangle under thru-zero FM | 192.9 dB | 78.2 dB (case 6) |

Delay matters when the oscillator's output goes through other modules back into its own FM
input. In case 16 a sine is fed back through a 6 kHz low-pass with the index rising to 3.2. Over
the last second the feedback shifts the pitch by +50 Hz with the standard chain in the loop
(1.99 ms of loop delay), by −99 Hz with the low-latency chain (0.27 ms), and by −99 Hz with no
delay at all (the low-pass solved inside the oscillator's ODE).

**Economy tier** (`lowlat::Tier::Eco`), for networks: one collocation piece per tick with the
defect bound relaxed to $10^7$, on the standard output chain. Against the standard tier, in
20 Hz–19 kHz:

| Signal | agreement | CPU, standard / economy |
|---|---:|---:|
| four-operator FM stack | 228.9 dB | 1.3x–2.0x |
| cross-modulating saw pair | 232.2 dB | 1.5x–1.6x |

The CPU ratio is the range over two runs on a shared cloud machine.

**Control laws** (`src/control.rs`).

- `expo_centre_gain`, `CentreTracker`: exponential FM, $f = f_0 e^{k\,m(t)}$, raises the mean
  frequency by $I_0(k)$ for a sine modulator (16.7 semitones at $k = 2.2$). Scaling by
  $1/I_0(k)$, or by a running estimate for any modulator, holds the pitch centre.
- `add_pm`: a phase-modulation input beside the frequency input.
- `GainBudget`: a limit on the coupled-mode voice's gain/loss integral.

**What this layer does not cover.**

- **Proofs cover the formulas, not the code.** `anneal/AnalogProofs.lean` proves 25 statements about
  this layer's formulas ([Formal verification](#formal-verification)). The sampled input and the
  filters' responses are checked by tests only, and no Anneal unit covers this layer's index code.
- **In a group.** The voice bank has the analog core as `bank::Cores`
  ([Four voices at once](#four-voices-at-once)); its formulas are in `anneal/BankAnalogProofs.lean`.
- **Analog networks are approximated in two places** (three with the shaper option, which enters a
  network's ODE as its Fourier series cut after the 9th harmonic). Inside a network's ODE the thru-zero mismatch corner is rounded over
  15 Hz, and the reset time enters as the rate $f/(1 + |f|\tau)$ with the reset edge drawn in
  the phase domain. A single `AnalogCore` has none of these. Analog networks cost about 2–3 times
  the ideal ones.
- **Jitter is noise.** It raises the noise floor, as it does in the circuit.
- **The gain budget is not needed for accuracy here.** With the amplitudes' norm held at 1 inside
  the ODE, a $10^{-13}$ change of the state moves the output by under −200 dB at 188 nepers of
  gain per loop, with or without the budget (case 18). The budget only limits how hard the
  gesture drives the pair.
- **The analog preset is a choice, not a measurement of a specific instrument.**

## Real-time behaviour

The engine is meant to run inside an audio callback:

- **No allocation after warm-up.** Every tick works in reused buffers: `PhaseClock::pieces_into`,
  `spans_into` and `OdeOsc::tick_into`. `cargo run --release --example alloc_check` counts heap
  allocations with a counting global allocator. Saw TZFM, sine TZFM, hard sync and the self-FM ODE
  voice make 0 allocations in 96 000 ticks after warm-up, and so does a group of four with every
  waveform, with hard sync and with a feedback network.
- **Bounded Newton.** Each collocation solve stops after `NEWTON_MAX_ITERATIONS` = 64 iterations in
  total, the restart included.
- **Bounded defect control.** A network's span is split into 2^level pieces. Level moves by at
  most one per tick and is capped by `OdeOsc::max_level`: default 4, never above 12. This is
  proved on the shipped Rust (`v3_next_level`, below). The worst case per span is therefore
  2^max_level pieces of at most 64 Newton steps.
- **Recovery.** If a solve gives a non-finite state or defect, the tick is retried from the saved
  state with a cold start. If that fails too, the tick outputs a held phase. A NaN defect never
  raises the level. `OdeOsc::recoveries` counts these events. It is 0 on all five ODE cases (3, 4, 11, 12, 13),
and the shootout prints any nonzero count.

`BENCH_V3=4 cargo run --release --features external-compare,faust-compare --bin render_shootout`
renders case 4's v3 voice alone. It prints the cost of every 64-sample block as a percentage of
that block's real-time budget. It also prints the defect-control level
histogram; `V3_MAX_LEVEL` caps the level. Single voice, shared cloud x86-64; SNR against the
4096x reference:

| Case | real-time factor | block cost, median | p99 | max | SNR (dB) |
|---|---:|---:|---:|---:|---:|
| 1 saw TZFM | 18.6x | 5% | 8% | 113% | 159.8 |
| 3 self-FM saw (ODE) | 3.8x | 26% | 34% | 118% | 152.4 |
| 4 cross-FM pair, `max_level` 4 (default) | 1.3x | 66% | 124% | 201% | 141.3 |
| 4 cross-FM pair, `max_level` 2 | 1.6x | 67% | 88% | 112% | 138.4 |
| 4 cross-FM pair, `max_level` 1 | 2.1x | 49% | 64% | 129% | 132.5 |
| 11 4-op FM stack (ODE) | 3.2x | 32% | 42% | 66% | 193.9 |
| 12 3-op cross-mod ring (ODE) | 3.2x | 30% | 44% | 95% | 180.5 |

The maximum is a single block, usually the first (cold caches) or a scheduler preemption on the
shared machine. p99 and max vary by tens of percent between runs: a second run of case 4 gave a
p99 of 172%. On case 4 the default level reaches 3, and its p99 block runs over budget. A
real-time voice on this pair should use `max_level` 1 or 2. That costs 3–9 dB on this chaotic
case, and still leads every popular method by more than 130 dB. The other ODE cases stay
at level 0 and are unaffected.

## SIMD

The engine is vector-shaped by design:

- the moments are a 16-lane vector;
- the Legendre recurrence updates whole coefficient vectors;
- the ring is a 512-term dot product.

`src/simd.rs` multiversions the kernels `ring_dot`, `legendre_accumulate`, `axpy_columns`,
`poly_moments`, `sine_moments`, `sin_cycles` and `matvec_cols`:

- AVX2 + FMA on x86-64, selected at run time (the ring index arithmetic is proved in bounds,
  see [Formal verification](#formal-verification));
- NEON for the ring on aarch64;
- a portable scalar fallback.

Single-voice throughput from `cargo run --release --example bench_v3`, 2 s of audio, on a shared cloud
x86-64:

| waveform | ISA | time | real-time factor | ns per output sample |
|---|---|---:|---:|---:|
| saw, TZFM | scalar | 0.121 s | 16.5x | 1263 |
| saw, TZFM | avx2+fma | 0.099 s | **20.2x** | 1029 |
| sine, TZFM | scalar | 0.141 s | 14.2x | 1466 |
| sine, TZFM | avx2+fma | 0.104 s | **19.2x** | 1086 |
| self-FM saw (ODE, 2 pieces per tick) | scalar | 0.558 s | 3.6x | 5811 |
| self-FM saw (ODE, 2 pieces per tick) | avx2+fma | 0.465 s | **4.3x** | 4844 |

The ODE voice's Newton solve is vectorised as well. The 28×28 Newton matrix
I − L·(A ⊗ J) is factorised once and stored as an explicit inverse by columns, so that every Newton
step is one `matvec_cols` SIMD kernel call. The matrix is rebuilt only when the iteration stops
contracting fast. Each piece is warm-started from the previous piece's collocation polynomial and
averages about 3 iterations. Against the earlier scalar LU path, this cut the solver's instruction
count from 627 M to 266 M (callgrind).

### Four voices at once

The kernels above speed up the work inside one voice. `src/bank.rs` turns that round: every number is a
vector of four or eight, one voice in each lane, so all of the work runs in parallel: the phases, the
events, the moments, the feedback networks and the filter. A synth plays its voices in groups of four or eight.

CPU time per voice for one output sample at 48 kHz, in ns, on one core at 2.1 GHz (AVX2 + FMA, best of
eight runs of `cargo run --release --example bench_bank`):

| Voices | One by one | Four together | |
|---|---:|---:|---:|
| saw, FM | 1052 | 112 | **9.4x** |
| saw, deep through-zero FM | 1189 | 163 | **7.3x** |
| sine, FM | 982 | 186 | **5.3x** |
| sine, deep through-zero FM | 986 | 187 | **5.3x** |
| pulse, width modulated, FM | 1463 | 158 | **9.3x** |
| triangle, symmetry modulated, FM | 3248 | 282 | **11.5x** |
| saw, hard sync, FM | 1306 | 154 | **8.5x** |
| wave folder, drive 5, FM | 15532 | 1431 | **10.9x** |
| 4-operator FM stack (ODE) | 8508 | 1819 | **4.7x** |
| cross-FM pair of saws (ODE) | 7250 | 1226 | **5.9x** |

**Eight voices at once.** Every type of the bank takes the number of voices in a group as a parameter,
4 by default or 8: `Clock<8>`, `Stream<8>`, `Shape<8>`, `Coupled<N, 8>`, and laws written for
`S: Simd<8>`. One binary holds both, and picks the vectors when it runs:

| Group | CPU with AVX-512 | CPU with AVX2 + FMA | ARM | Other |
|---|---|---|---|---|
| four | one AVX2 vector | one AVX2 vector | two NEON vectors | plain Rust |
| eight | one AVX-512 vector | two AVX2 vectors | four NEON vectors | plain Rust |

An AVX-512 instruction only runs after the CPU has reported AVX-512 (F, DQ and VL). CPU time per voice
for one output sample, in ns, on the same core (best of two runs of `bench_bank`; the last column is
four together against eight in one AVX-512 vector):

| Voices | Four together | Eight, two AVX2 vectors | Eight, one AVX-512 vector | |
|---|---:|---:|---:|---:|
| saw, FM | 97 | 90 | 63 | 1.54x |
| saw, deep through-zero FM | 142 | 127 | 82 | 1.73x |
| sine, FM | 162 | 179 | 89 | 1.82x |
| sine, deep through-zero FM | 162 | 175 | 84 | 1.93x |
| pulse, width modulated, FM | 136 | 133 | 85 | 1.60x |
| triangle, symmetry modulated, FM | 239 | 228 | 143 | 1.67x |
| saw, hard sync, FM | 142 | 131 | 86 | 1.65x |
| wave folder, drive 5, FM | 1233 | 1005 | 757 | 1.63x |
| 4-operator FM stack (ODE) | 1585 | 1498 | 1010 | 1.57x |
| cross-FM pair of saws (ODE) | 1034 | 935 | 640 | 1.62x |

- Without AVX-512 a group of eight costs between 0.81x and 1.10x of two groups of four per voice: less
  for most waveforms, 8 to 10 % more for sines.
- Every voice of a group of four or eight gives the samples of the engine for one voice to 1.4e-10 or
  better, on AVX-512, on AVX2 and in plain Rust (`tests/any_width.rs`). NEON was not run.
- AVX-512 for the kernels inside one voice was measured too and gained nothing (within 6 % either way).

**The analog core in a group.** `bank::Cores` holds an `AnalogCore` for every voice of a group of four
or eight, with reset time, threshold jitter, through-zero mismatch, soft sync to a group of leader cores
and sub-octaves. `bank::Drifts` gives a law every voice's drift, and `trimmed`, `flattened` and `shaped`
are the pitch trim, the flattening and the shaper series for laws and networks.

- With a voice in every lane, on every tick: the laws with drift and trim, the phases, feedback networks
  and the output filter.
- With a voice in every lane, on the ticks in which a voice's core has no reset, flyback, sync pulse or
  turn through zero (93 % of them in the voices below): the core's step, and the projection of its saw,
  pulse, triangle, sine or sub-octave.
- The curved saw and the shaped sine, on every tick: each voice's segments are cut at the shaped sine's
  peaks and into stretches short enough for the 18-point Gauss rule, and the stretches of all voices
  fill the lanes.
- One voice at a time: a core's step in a tick that has an event, and the saw, pulse, triangle and sine
  of such a tick.

CPU time per voice for one output sample, in ns, on the same core (best of two runs of
`cargo run --release --example bench_bank_analog`): through-zero FM voices at 150 to 400 Hz with 3 cents
of drift, 18 µs reset time, jitter and mismatch. The last column is one by one against eight together.

| Analog voices | One by one | Four together | Eight together (AVX-512) | |
|---|---:|---:|---:|---:|
| saw | 2062 | 389 | 328 | 6.3x |
| curved saw | 2457 | 603 | 473 | 5.2x |
| pulse | 2087 | 436 | 386 | 5.4x |
| triangle | 2229 | 460 | 400 | 5.6x |
| shaped sine | 5197 | 933 | 737 | 7.1x |
| sine | 2532 | 543 | 452 | 5.6x |
| curved saw, soft sync | 3882 | 777 | 619 | 6.3x |
| saw with sub-octave | 2221 | 514 | 464 | 4.8x |

Every voice of such a group gives the samples of the same analog voice through the engine for one voice
to 6.9e-11 or better, at four and at eight voices, on AVX-512, AVX2 and plain Rust
(`tests/analog_bank.rs`). The Gauss rule is used for a curved saw with `|k|` up to 4 and a shaped sine
with a drive up to 2; beyond that those are projected one voice at a time.

"One by one" already uses the kernels above. One output sample lasts 20 833 ns, so an FM saw takes 0.5 % of
that core and the FM stack 9 %. Four lanes alone would give at most 4x. The rest comes from formulas that suit vectors and need less work:

- **One polynomial and its changes.** A waveform is one polynomial for the whole piece, plus a step or a
  change of slope at each event. Each has closed-form Legendre moments, so a piece is not cut at its
  events, and the voices of a group can have different numbers of them. Only the folder is cut, at its kinks.
- **One Gauss rule.** Sines and moving triangles use 18 fixed nodes. A proved bound says when that is
  exact to rounding for the phase at hand, and when to halve the piece.
- **No matrices.** A feedback network's collocation equations are solved by iterating them. Each round
  shrinks the error to about a tenth of the piece's length times the network's stiffness, which makes this
  cheaper than Newton's method. A voice that is too stiff for it gets the one-voice Newton solver.
- **Half a filter.** The kernel is symmetric in time, so each multiplication serves two output ticks.

**Accuracy.** Against the 4096x reference a voice in a group scores the same as a voice alone, to 0.1 dB,
on 15 of the 17 cases above, and 0.1 and 0.2 dB more on cases 8 and 4 (`docs/four_voices.csv`). What the
two engines' outputs differ by is below −230 dB on 15 cases, −177 dB on the folder and −164 dB on the
chaotic pair of case 4, which amplifies any rounding. `tests/truth.rs` compares the moments with 40-digit
arithmetic: every waveform is within 10⁻¹⁵, where the engine for one voice is up to 1.2·10⁻¹³ off.

**A voice does not hear its neighbours.** It gives the same samples, to the last bit, alone with three
idle lanes as in a full group (`tests/bank.rs`, `tests/network.rs`). Breakpoints, hard resets, sync and
recovery from a bad state are each voice's own.

```rust
use cb_spmp_handover::bank::{Clock, Law, Shape, Span, Stream, project};
use cb_spmp_handover::exact::V3Filter;
use cb_spmp_handover::lanes::{Four, Simd};

/// Through-zero FM: each voice has a pitch, a modulator and a depth, all in cycles per tick.
struct Fm { pitch: Four, modulator: Four, depth: Four }

impl Law for Fm {
    #[inline(always)]
    fn frequency<S: Simd>(&self, time: S) -> S {
        let wave = (S::new(self.modulator) * time).sin_cycles();
        S::new(self.depth).mul_add(wave, S::new(self.pitch))
    }
}

let fm = Fm {
    pitch: [220.0, 277.2, 329.6, 440.0].map(|hz| hz / 96_000.0),
    modulator: [700.0 / 96_000.0; 4],
    depth: [3_000.0 / 96_000.0; 4],
};
let filter = V3Filter::new();
let (mut clock, mut stream, mut pieces) = (Clock::default(), Stream::default(), Vec::with_capacity(4));
for tick in 0..960 {                                    // two ticks for every output sample
    clock.tick(f64::from(tick), &[Span::TICK], &fm, &mut pieces);
    let moments = project(&pieces, &Shape::Saw);
    if let Some(voices) = stream.push(&filter, &moments) {
        // voices: [f64; 4], one output sample of each
    }
}
```

`src/bank.rs` starts with a table that maps each part of the one-voice API to its counterpart here. The
engine runs on AVX2 + FMA, on NEON, and on portable code elsewhere. It replaces `V3Bank`, which shared
only the output filter, about 1 % of a voice's work, and was no faster than separate voices.

## Formal verification

| | Statement | Status |
|---|---|---|
| `anneal/EngineProofs.lean` | 21 theorems on the exact formulas the engine evaluates (below) | Lean 4 + Mathlib, **0 sorry**; axioms: propext, Classical.choice, Quot.sound |
| `anneal/BankProofs.lean` | 19 theorems on the formulas of the four-voice engine (below) | Lean 4 + Mathlib, **0 sorry**; the same axioms |
| `anneal/AnalogProofs.lean` | 25 theorems on the formulas of the analog core, the control laws and the minimum-phase conversion (below) | Lean 4 + Mathlib, **0 sorry**; the same axioms |
| `anneal/BankAnalogProofs.lean` | 15 theorems on the formulas of the analog core in a group of voices (below) | Lean 4 + Mathlib, **0 sorry**; the same axioms |
| `anneal/MathProofs.lean` | Legendre moments, high-moment vanishing, Citardauq root, Lorentz bound on self-FM velocity | 0 sorry |
| `anneal/{v3_ring_tap,v3_hb_pair,v3_next_level}` | the v3 engine's own Rust helpers (`src/verify_targets.rs`), verified through their MIR by Anneal for every input (below) | receipts pass the gate |
| `anneal/{hb64,ring16,quartic}` | v2.2 Rust kernels verified through their MIR by Anneal | receipts pass the gate |
| `src/exact.rs`, `src/simd.rs`, `src/audit_tests.rs` | each theorem's identity evaluated on the f64 code; LU with pivoting; filter response; SIMD = scalar | 39 tests pass |
| `src/bank/`, `tests/` | the four-voice engine against 40-digit arithmetic, against the engine for one voice and against itself with idle lanes | 12 tests and the documentation's example pass |

The theorems in `EngineProofs.lean`, by group:

- **Projection.**
  - *ring_projection_exact*: filtering in Legendre coordinates equals the continuous convolution.
  - *ring_reversed_is_convolution*.
- **Closed-form piece integrals.**
  - *event_split*, *integral_shift*, *monomial_integral_symm*, *poly_integral_symm*.
  - *taylor_shift*, *domain_scale*.
  - *legendre_lift*: the vector recurrence that gives all 16 moments at once.
- **Phase construction.**
  - *hermite_interpolates*, *ev1_is_deriv*, *stencil_taylor_shift*.
  - *mean_removal*: the conditioning fix in the collocation polynomial.
- **Event location.**
  - *bernstein_positive*: the exact monotonicity test.
  - *q_interpolates*.
- **The sine kernel.**
  - *sin_cycles_reduce*, *sin_cycles_reflect_pos*, *sin_cycles_reflect_neg*.
- **The v2.2 handover formulas, proved wrong.**
  - *phi_mid_exact* and *phi_mid_handover_wrong*.
  - *q_handover_wrong*.

The theorems in `BankProofs.lean` hold for every setting: any phase polynomial, any number of events, any
piece. By group:

- **Events in closed form.**
  - *step_moments*, *change_moments*: the moments of a step and of a polynomial change at an event.
  - *P_two_steps*, *P_le_one*: the Legendre recurrence two degrees at a time, and its bound.
- **Waveforms as one polynomial with changes.**
  - *floor_counts_crossings*: ⌊φ⌋ over a piece is where it starts plus the wraps passed.
  - *high_is_floors* (pulse), *triangle_corner*, *triangle_wrap*, *triangle_bend*.
- **Where a crossing is found.** *newton_lands*: how far the last Newton step can be from the crossing.
- **The 18-point Gauss rule.**
  - *sine_moments_close*: what the rule leaves out of a sine's moments, for every phase polynomial.
  - *sine_moments_exact*: under the condition that the engine checks, at most 2⁻⁵⁴ in all 16 moments.
  - *parts_share*: cutting a fast piece into the number of parts that the engine computes brings every part
    under that condition.
  - *quotient_moments_close*: the same bound for a triangle whose symmetry moves.
- **From a piece to its tick.** *stretch_row*: the recurrence for the matrix is exact in every row.
- **Half the work.** *kernel_folds*, *spread_twice* (filter), *stages_fold* (collocation).
- **When the solver stops.** *rounds_left*: what is left after a round that changed little.

The Anneal units prove properties of the shipped Rust functions themselves, not of a model of
them. For every input, each function terminates and returns normally (no panic, no undefined
behaviour), and:

- **`v3_ring_tap(pos, m)`** returns `(row, slot)` with `row < 32` and `slot < 32`,
  `row = m mod 32` and `(slot + row) mod 32 = pos mod 32`. The scalar, AVX2 and NEON ring kernels
  and the four-voice `bank::Stream` take their indices from it. The kernels' `get_unchecked` loads therefore stay in
  bounds; `ring_dot` asserts the slice lengths at run time.
- **`v3_hb_pair(ypos, k)`** returns the two halfband taps `(lo, hi)`, both `< 512`, symmetric about
  the newest sample: `lo + (127 − k mod 128) + 1 ≡ ypos` and `hi + (127 + k mod 128) + 1 ≡ ypos`
  (mod 256). `V3Stream` and `bank::Stream` index their mirrored halfband buffers with it.
- **`v3_next_level(level, max_level, finer, coarser)`** returns `(r, n)` with `r ≤ min(max_level, 12)`
  and `n = 2^r`, so the shift cannot overflow. `r` is within one level of the clamped input. It
  goes up only if `finer` is set, goes down only if `coarser` is set and `finer` is not, and stays
  put if neither is set. `OdeOsc` and `bank::Coupled` take their piece counts from it.

The theorems in `AnalogProofs.lean`, by group:

- **Reset time.**
  - *reset_pitch*: a core with flyback time $\tau$ runs at $f/(1 + f\tau)$.
  - *trim_residual*, *trim_improves*: the first-order trim leaves $f (f\tau)^2/(1 + f\tau + (f\tau)^2)$, less than the untrimmed error.
- **Jitter.** *jitter_keeps_mean_period*: the rate compensation keeps the mean period at $1/f$.
- **Thru-zero mismatch.**
  - *mismatch_sharp*, *mismatch_excursion*.
  - *mismatch_smooth_close*: the smooth law of a network is within $|a|\varepsilon$ of the sharp one.
  - *mismatch_smooth_mono*: for $|a| < 1$ it adds no turning point.
- **Waveforms and drift.** *curvedPrim_deriv*, *curved_mean* (the mean the curved ramp subtracts),
  *odd_harmonic_step*, *drift_bounded*, *flip_flop_period*.
- **Exponential FM.**
  - *expo_fm_goes_sharp*: the mean of $e^{k m}$ over a zero-mean modulator is at least 1.
  - *centre_restored*, *tracker_between*, *pm_adds*.
- **Gain budget.** *budget_step_exact* (the step solves $G' = 2\pi\gamma - G/T$), *budget_step_between*,
  *budget_scale_fraction*, *budget_clamped*.
- **Minimum phase.**
  - *reflect_keeps_amplitude*: reflecting a zero into the unit circle keeps the amplitude on it.
  - *weight_scales_zeros*, *weighted_reflection*: what the radius weighting does to a zero.
  - *extrapolation_step*: one step of the extrapolation to $r = 1$ removes one order.

The theorems in `BankAnalogProofs.lean`, by group:

- **A quiet tick.**
  - *rest_bounded*, *drive_keeps_sign*: with the drive $g(s) = \sum c_k s^k$, the slope keeps the sign of
    $c_1$ on the tick if $|c_1| > \sum_{k \ge 2} k |c_k|$. This is the test of the group's step.
  - *quiet_forward*, *quiet_backward*: the core phase then stays between its start and its end, so the
    check of the end against the threshold, or against zero, holds for the whole tick.
  - *quiet_polynomial*, *quiet_end*: the core phase is the polynomial with the constant $\theta_0$ and
    the coefficients $\kappa c_k$, and ends at $\theta_0 + \kappa \sum_{k \ge 1} c_k$.
- **Waveforms of the Gauss rule.** *tanh_by_exp*, *shaped_side*, *curved_form*: one side of the shaped
  sine and the curved saw are $\text{level} + \text{grown} \cdot E + \text{shrunk}/(E + 1)$ with
  $E = e^{\text{rise} \cdot \theta + \text{from}}$.
- **The exponential.** *exp_by_squaring* ($e^x$ is three squarings of $e^{x/8}$), *exp_series_rest*
  (the series to the 13th power leaves less than $10^{-15}$ for $|x| \le 4$).
- **Drift.** *drift_ratio*, *drift_series_rest*, *hundred_cents*: the series of $2^{\text{cents}/1200}$
  to the 8th power leaves less than $10^{-16}$ for drifts of up to 100 cents.
- **Stretches.** *stretch_swing*: the number of stretches bounds the change of the exponent on each,
  for an exponent that is linear in time.

To check them, run this in a Mathlib project (see `anneal/MATHPROOFS_README.md`):

```bash
lake env lean EngineProofs.lean
lake env lean BankProofs.lean
lake env lean AnalogProofs.lean
lake env lean BankAnalogProofs.lean
```

**What is not proved.** The SNR figures are measurements against the reference. That the 18-point Gauss rule is
exact to rounding for the curved saw and the shaped sine on a stretch is measured (`tests/analog_bank.rs`),
not proved; `stretch_swing` assumes an exponent that is linear in time, which a stretch only is nearly. Gauss–Legendre
collocation's order and symplecticity are classical results: the code uses them, but they are not
re-proved here. `BankProofs` takes from the 18-point Gauss rule that it is linear, has positive weights and
is exact to degree 35; a unit test checks the last two on the shipped table. The f64 code is tied to the
theorems by tests, not by a refinement proof. The Anneal units cover
integer index and control code only. The floating-point numerics (moments, collocation, filters)
are not covered, and neither are the f64 comparisons in `OdeOsc` that compute `finer` and
`coarser`: Anneal's symbolic executor does not yet support float comparisons. Anneal
0.2.0-alpha.19 also defers source-to-binary correspondence: a receipt covers the MIR, not the
compiled machine code.

## Layout
```
src/exact.rs            v3 core: PhasePoly, PhaseClock, collocation, event location, closed-form moments, filter
src/simd.rs             AVX2/FMA + NEON kernels (ring, Legendre recurrence, moments, sin_cycles)
src/bank.rs, src/bank/  the engine for four voices at once: clock, events, moments, folder, networks, filter
src/lanes.rs            vectors of four voices: AVX2/FMA, NEON or portable
src/analog.rs           analog VCO core: reset time, jitter, thru-zero mismatch, soft sync, shaper, sub-octaves, drift
src/input.rs            band-limited reconstruction of a sampled modulator
src/lowlat.rs           low-latency output chain, economy tier for networks
src/control.rs          pitch-centred exponential FM, phase-modulation input, gain budget
src/verify_targets.rs   integer helpers the engine calls, proved by Anneal (ring/halfband indices, level control)
src/lib.rs              shared tables, v2.2 engine (kept for the errata tests)
src/audit_tests.rs      numeric audit of the v2.2 spec and implementation
src/bin/render_shootout shootout: 4096x reference / v3 / BLEP / ADAA / FunDSP / Faust; coupled.rs is the coupled-mode voice (COUPLED=1)
src/bin/render_ab       A/B listening files for the analog core, inputs, chains and control laws (docs/AB_REPORT.md)
tests/                  the analog layer (tests/analog.rs) and analog voices in groups (tests/analog_bank.rs); the four-voice engine against 40-digit arithmetic, against one voice, on portable code
examples/               bench_v3 (SIMD throughput), bench_bank and bench_bank_analog (a group of voices together or one by one), alloc_check (no allocation per tick), selffm (collocation vs RK4), ring_chaos (why case 12 is phase-difference coupled)
anneal/                 Lean proofs, Anneal specs, receipts, gate script
faust/                  Faust oscillators.lib sources and their generated C++ (the Faust comparison)
scripts/                readme_tables.py, sweep_tables.py (README tables), listen.py (listening files), reference_moments.py (40-digit reference)
docs/                   results.csv, coupled_results.csv, four_voices.csv, sweep/ (depth sweep CSVs), SHOOTOUT_REPORT.md, banner
AGENT_INSTRUCTIONS.md   the original v2.2 handover manifest (historical; superseded by this README)
```

## License
The code is [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), whichever you prefer.

The exception is `faust/gen/`, used only for the optional Faust comparison (`faust-compare`). That C++ is
generated from the Faust libraries and keeps their terms (STK-4.3, and LGPL with an exception), as
declared inside each file.
