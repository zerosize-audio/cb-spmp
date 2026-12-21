![CB-SPMP: continuous-time shifted-Legendre moment projection for thru-zero FM and hard sync. The moment and ring formulas beside a coloured-pencil drawing of a blue kettle on a red cloth](docs/banner.jpg)

# CB-SPMP v3: Collocated, Event-Exact Legendre Projection oscillator

CB-SPMP v3 runs at 2x the output rate. On every
one of its 17 test cases it is closer to the converged continuous-time signal than an *idealised*
oscillator running at **256x**, by +9.3 to +24.7 dB. It beats the classic 256x oscillator by +16.9 to
+148.3 dB, at no more CPU than that 256x oscillator on any case. Against the popular
anti-aliasing techniques (polyBLEP, sinc-BLEP/minBLEP, ADAA, DPW, PTR, wavetables) and two shipped
libraries' own oscillators ([FunDSP](https://github.com/SamiPerttu/fundsp) and
[Faust](https://faust.grame.fr)'s `oscillators.lib`), its smallest lead on any case is +35.2 dB.
Its formulas are proved in Lean 4 + Mathlib.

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
- **Proofs:** `anneal/EngineProofs.lean` (21 theorems, 0 `sorry`).
- **Comparison:** `src/bin/render_shootout/`, writing to `output_wavs/`.

## The idea

An anti-aliased oscillator has to produce samples of $(h * y)(t)$. Here $y(t) = W(\phi(t))$ is the
ideal continuous waveform and $h$ is a low-pass kernel.

CB-SPMP never samples $y$.

1. **Phase as polynomials.** On each 2x tick the phase is a set of degree-7 polynomials, one per piece
   between control breakpoints.
2. **Events.** The waveform's events (wraps, corners, pulse edges, sync resets, fold kinks) are
   **roots** of those polynomials.
3. **Moments.** Between events, the 16 Legendre coordinates
   $\mu_d = \int_0^1 P_d(2u-1)\,W(\phi(u))\,du$ are computed **in closed form**.
4. **Filtering.** The kernel $h$ is applied in those coordinates: a 32-tick Kaiser sinc stored as a
   $32\times16$ matrix, then a halfband. Both have −202 dB stopbands.

The phase polynomials have two sources:

- **An analytic frequency law (FM, sequences, envelopes):** Gauss collocation of $\phi' = \omega$. The
  increment is Gauss quadrature, exact to degree 13.
- **A feedback network (self-FM, cross-FM, stacks, rings):** 7-stage Gauss–Legendre collocation of the
  ODE. This is order 14 and symplectic. The collocation polynomial *is* the phase, so one object
  integrates the dynamics and carries the anti-aliasing.

No step table, no quadrature of the hard waveform, and no locally linear phase are involved. Thru-zero,
sync and feedback need no special cases.

## Results

`cargo run --release --features external-compare,faust-compare --bin render_shootout` renders 17 cases and scores
every engine by SNR in 20 Hz–19 kHz against a converged **truth**. Higher is better. Every case is
scored over its full 2 s. The tables below are generated from `docs/results.csv` (a copy of `output_wavs/results.csv`) by
`scripts/readme_tables.py`; the full report is `docs/SHOOTOUT_REPORT.md`.

**The truth.** The same signal at **1024x**: exact box-filtered sub-ticks; Simpson phase, or RK4 for
the ODE cases, split at control breakpoints, with Kahan-summed phase; a −200 dB Kaiser decimator.

**The engines compared.**

| Engine | Rate | What it is |
|---|---|---|
| **CB-SPMP v3** | 2x | this repository: exact Legendre moments of the collocated phase, −202 dB filter |
| Ideal 256x | 256x | the truth's method at 256x: box-integrated sub-ticks, Simpson/RK4 phase, −200 dB decimator. Not a practical oscillator; it is the strongest oversampling reference |
| Naive 256x | 256x | the classic oscillator: point-sampled, `phi += f/fs` (Euler for the ODEs) |
| sinc-BLEP | 2x | Kaiser-windowed sinc step residuals (β = 10, ±16 samples) with BLAMP |
| polyBLEP | 2x | 2-sample polynomial step residuals with BLAMP |
| ADAA | 2x | first-order antiderivative anti-aliasing: each sample is the waveform's exact mean over the sample, from its antiderivative; Simpson/RK4 phase |
| [FunDSP](https://github.com/SamiPerttu/fundsp) | 2x | an independent Rust synthesis library's own oscillators and patches, unmodified from crates.io (`--features external-compare`); the best of its engines per case |
| [Faust](https://faust.grame.fr) | 2x | the Faust standard library's `oscillators.lib` (Faust 2.70.3), compiled by Faust to C++ in double precision (`faust/`, `--features faust-compare`): PTR saw (`os.sawtooth`), DPW saws, pulses and triangles of orders 2–4, table and `sin` sines, the naive `lf_*` phasors, and FM patches of them; the best of its engines per case |

Every 2x engine runs at v3's rate. sinc-BLEP, polyBLEP, FunDSP and Faust go through v3's own halfband; ADAA
gets its own −200 dB-class decimator. The BLEP engines are given the exact phase integral per sample,
and every discontinuity is solved on the sample's quadratic phase (moving PWM edges and the sync
leader's crossing included), which is stronger than their textbook form.

### Accuracy (SNR against the truth, dB)

| Case | **CB-SPMP v3 2x** | Ideal 256x | Naive 256x | sinc-BLEP 2x | polyBLEP 2x | ADAA 2x | FunDSP 2x | Faust 2x | v3 lead |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 saw TZFM, deviation to 18 kHz | **136.3** | 112.4 | 55.3 | 78.4 | 28.7 | 30.8 | 17.8 | 14.7 | **+23.9** |
| 2 sine TZFM, deviation to 42 kHz | **141.4** | 117.8 | 76.1 | — | — | 32.9 | 103.6 | 106.2 | **+23.6** |
| 3 inertial self-FM saw (ODE) | **140.3** | 131.0 | 72.8 | — | — | 52.4 | 33.1 | 28.5 | **+9.3** |
| 4 cross-FM saw pair (ODE) | **141.0** | 120.4 | 45.7 | — | — | -0.7 | 0.0ᶠ | 0.0 | **+20.6** |
| 5 bidirectional hard sync under TZFM | **144.6** | 120.5 | 54.2 | 100.8 | 29.8 | 35.3 | 15.4ᵖ | 13.0 | **+24.1** |
| 6 triangle, symmetry 0.5→0.08, TZFM | **157.8** | 134.3 | 73.0 | 78.2 | 36.2 | 49.0 | 4.5ᵖ | — | **+23.5** |
| 7 DC-balanced PWM + PAM pulse, TZFM | **143.3** | 119.3 | 57.4 | 78.4 | 29.6 | 34.2 | 18.1 | 16.1 | **+24.0** |
| 8 Buchla-259-style folder, TZFM | **131.1** | 107.0 | 68.7 | — | — | 20.3 | 20.4 | 20.4 | **+24.1** |
| 9 static saw | **151.7** | 127.6 | 64.9 | 105.1 | 36.6 | 42.5 | 37.1 | 39.9 | **+24.1** |
| 10 static sine | **211.0** | 201.4 | 194.1 | — | — | 156.8 | 140.2 | 150.8 | **+9.6** |
| 11 4-op FM stack, 8-step sequence, per-step ADSR on 3 indices (ODE) | **177.5** | 155.0 | 29.2 | — | — | 70.2 | 0.6 | 0.0 | **+22.5** |
| 12 3-op cross-mod ring, sequenced × enveloped depth (ODE) | **156.5** | 132.5 | 69.5 | — | — | 47.1 | 34.3 | 40.9 | **+24.0** |
| 13 self-feedback FM, 6-step sequence, ADSR-swept feedback (ODE) | **159.3** | 134.6 | 67.0 | — | — | 49.3 | 9.8 | 37.9 | **+24.7** |
| 14 saw: gliding 8-step sequence, FM-of-FM modulator, per-step depth envelope × LFO | **154.7** | 131.0 | 66.7 | 108.3 | 40.1 | 45.9 | 29.8 | 26.1 | **+23.7** |
| 15 triangle: vibrato, three incommensurate modulators, swept depth under tremolo | **177.0** | 154.0 | 79.6 | 102.6 | 52.7 | 68.4 | 42.7 | 59.0 | **+23.0** |
| 16 pulse: gliding 12-step bass, sequenced PWM + LFO, AM'd modulator, enveloped depth | **154.4** | 130.6 | 68.6 | 97.2 | 41.3 | 44.9 | 31.3 | 27.3 | **+23.8** |
| 17 hard sync: FM'd TZ leader, sequenced follower with vibrato and FM | **147.5** | 123.4 | 56.4 | 93.8 | 32.5 | 38.2 | 16.5 | 14.5 | **+24.1** |

**Against each technique** (v3's lead over it, on the cases it runs on):

| Technique | Cases it runs on | v3 lead: smallest | median | largest |
|---|---:|---:|---:|---:|
| Ideal 256x oversampling | 17 / 17 | **+9.3** | +23.8 | +24.7 |
| Naive 256x oversampling | 17 / 17 | **+16.9** | +86.8 | +148.3 |
| sinc-BLEP (minBLEP class) | 9 / 17 | **+43.8** | +57.2 | +79.6 |
| polyBLEP | 9 / 17 | **+107.6** | +114.8 | +124.3 |
| ADAA (1st order) | 17 / 17 | **+54.2** | +109.1 | +141.7 |
| FunDSP (wavetable, polyBLEP, patches) | 17 / 17 | **+37.8** | +124.9 | +176.9 |
| Faust `oscillators.lib` (PTR, DPW, table, naive) | 16 / 17 | **+35.2** | +121.5 | +177.5 |

"v3 lead" is v3's margin over the best other engine on that case, which is always the ideal 256x.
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
  2 s, so it is the one case where v3's own error, not the truth, sets the score. The engine
  splits a network's pieces by their collocation defect (`MATH_SPEC.md` §2.4). On this pair that
  takes it from 126.7 to 141.0 dB. Its CPU here (2.35 s) matches the naive 256x's only because
  all cases share the machine: run alone, it is 1.9 s against 2.4 s.
- **What limits v3's scores.** On every other case the score is set by the 1024x truth, not by
  v3. The other ODE cases give the same SNR with 1, 2 or 4 collocation pieces per tick. On the pulse case 7, v3 scores
  143.3 dB against the 1024x truth and 167.2 dB against a 4096x truth (`TRUTH_OS=4096`).

### Measurements (CPU)

| Case | v3 2x CPU (s) | v3 real-time factor | ADAA 2x | polyBLEP 2x | sinc-BLEP 2x | Naive 256x | Ideal 256x | v3 vs naive 256x |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 0.13 | 15.4x | 0.03 | 0.03 | 0.04 | 1.36 | 4.02 | 10.5x faster |
| 2 | 0.43 | 4.7x | 0.04 | — | — | 1.58 | 4.15 | 3.7x faster |
| 3 | 1.08 | 1.9x | 0.25 | — | — | 1.94 | 18.49 | 1.8x faster |
| 4 | 2.35 | 0.9x | 0.21 | — | — | 2.35 | 19.94 | 1.0x faster |
| 5 | 0.14 | 14.3x | 0.03 | 0.03 | 0.03 | 1.40 | 3.95 | 10.0x faster |
| 6 | 0.68 | 2.9x | 0.05 | 0.03 | 0.04 | 1.75 | 5.01 | 2.6x faster |
| 7 | 0.28 | 7.1x | 0.11 | 0.05 | 0.06 | 1.81 | 8.92 | 6.5x faster |
| 8 | 1.28 | 1.6x | 0.04 | — | — | 2.43 | 4.85 | 1.9x faster |
| 9 | 0.10 | 20.0x | 0.04 | 0.02 | 0.02 | 1.07 | 3.68 | 10.7x faster |
| 10 | 0.07 | 28.6x | 0.04 | — | — | 1.25 | 3.98 | 17.9x faster |
| 11 | 0.76 | 2.6x | 0.07 | — | — | 2.61 | 8.69 | 3.4x faster |
| 12 | 1.80 | 1.1x | 0.26 | — | — | 2.70 | 25.24 | 1.5x faster |
| 13 | 0.69 | 2.9x | 0.25 | — | — | 1.96 | 24.94 | 2.8x faster |
| 14 | 0.22 | 9.1x | 0.08 | 0.13 | 0.13 | 3.55 | 10.42 | 16.1x faster |
| 15 | 0.37 | 5.4x | 0.06 | 0.09 | 0.13 | 2.97 | 6.90 | 8.0x faster |
| 16 | 0.65 | 3.1x | 0.16 | 0.27 | 0.28 | 4.70 | 21.42 | 7.2x faster |
| 17 | 0.29 | 6.9x | 0.06 | 0.09 | 0.09 | 3.79 | 10.53 | 13.1x faster |

Seconds of single-thread CPU to render the 2 s case, measured while all 17 cases render in parallel on
a shared cloud machine, so absolute times are pessimistic (the single-voice benchmark in the SIMD
section below is faster). "Real-time factor" is 2 s divided by v3's CPU time. BLEP and ADAA are cheaper
than v3 per sample, and 44–127 dB less accurate on the same cases.

### The WAVs

Every case writes 32-bit float WAVs to `output_wavs/`, all files of one case at one gain:

| File | Contents |
|---|---|
| `*_cb_spmp_v3.wav` | CB-SPMP v3 |
| `*_truth_1024x.wav` | the converged truth |
| `*_ideal_256x.wav`, `*_ref_256x.wav` | ideal and naive 256x |
| `*_sincblep_2x.wav`, `*_polyblep_2x.wav` | the BLEP engines |
| `*_fundsp_*.wav`, `*_faust_*.wav` | FunDSP's and Faust's engines |
| `*_adaa_2x.wav` | ADAA |
| `*_diff_v3_vs_truth.wav`, `*_diff_256x_vs_truth.wav` | in-band errors, at their true level |

`python3 scripts/listen.py` then builds `output_wavs/listen/*_all_engines.wav`: per case, every
engine in turn (truth, v3, ideal and naive 256x, sinc-BLEP, polyBLEP, ADAA, FunDSP, Faust) with
a spoken name and score before each (Kokoro neural TTS, see the script), RMS-matched to the
truth; `listen/INDEX.md` has the times.

### Scope

On all 17 cases, v3 at 2x is closer to the truth than every engine compared: the ideal 256x by 9.3
to 24.7 dB, sinc-BLEP by 44–80 dB, polyBLEP by 108–124 dB, ADAA by 54–127 dB, FunDSP by 38–177 dB
and Faust by 35–178 dB. The accuracy argument (`MATH_SPEC.md` §5) explains why: v3's error has no
term that grows with modulation depth, event count or rotation direction. These results cover the
cases and engines in the shootout.

## SIMD

The engine is vector-shaped by design:

- the moments are a 16-lane vector;
- the Legendre recurrence updates whole coefficient vectors;
- the ring is a 512-term dot product.

`src/simd.rs` multiversions the kernels `ring_dot`, `legendre_accumulate`, `axpy_columns`,
`poly_moments`, `sine_moments`, `sin_cycles` and `matvec_cols`:

- AVX2 + FMA on x86-64, selected at run time;
- NEON for the ring on aarch64;
- a portable scalar fallback.

Single-voice throughput from `cargo run --release --example bench_v3`, 2 s of audio, on a shared cloud
x86-64:

| waveform | ISA | time | real-time factor |
|---|---|---:|---:|
| saw, TZFM | scalar | 0.164 s | 12.2x |
| saw, TZFM | avx2+fma | 0.128 s | **15.6x** |
| sine, TZFM | scalar | 0.152 s | 13.1x |
| sine, TZFM | avx2+fma | 0.126 s | **15.9x** |
| self-FM saw (ODE, 2 pieces per tick) | scalar | 0.653 s | 3.1x |
| self-FM saw (ODE, 2 pieces per tick) | avx2+fma | 0.569 s | **3.5x** |

The ODE voice's Newton solve is vectorised as well. The 28×28 Newton matrix
I − L·(A ⊗ J) is factorised once and stored as an explicit inverse by columns, so that every Newton
step is one `matvec_cols` SIMD kernel call. The matrix is rebuilt only when the iteration stops
contracting fast. Each piece is warm-started from the previous piece's collocation polynomial and
averages about 3 iterations. Against the earlier scalar LU path, this cut the solver's instruction
count from 627 M to 266 M (callgrind).

### Multi-voice bank (`V3Bank`)

`src/bank.rs` runs the output filter (32-tick Kaiser ring + 255-tap halfband) for V voices at once,
voices in SIMD lanes. It matches separate `V3Stream`s to 1e-13 (`bank_matches_streams`).
Measured with `cargo run --release --example bench_bank` (CPU seconds per voice, 2 s of audio, avx2+fma):

| | separate streams | bank | speed-up |
|---|---:|---:|---:|
| filter only, 4 voices | 0.019 s | 0.020 s | 0.9x |
| filter only, 8 voices | 0.020 s | 0.018 s | 1.1–1.2x |
| filter only, 16 voices | 0.019 s | 0.032 s | 0.6x (ring no longer fits L1) |
| whole voice, saw TZFM, 8 voices | 0.107 s | 0.107 s | 1.0x |
| whole voice, 4-op ODE FM stack, 8 voices | 0.585 s | 0.577 s | 1.0x |

The filter is about 1% of real time per voice. Per-voice cost is the event location, moments and
collocation (0.09 s for the saw, 0.56 s for the FM stack), so a synth gains from running voices on
separate threads, not from batching the filter.

## Formal verification

| | Statement | Status |
|---|---|---|
| `anneal/EngineProofs.lean` | 21 theorems on the exact formulas the engine evaluates (below) | Lean 4 + Mathlib, **0 sorry**; axioms: propext, Classical.choice, Quot.sound |
| `anneal/MathProofs.lean` | Legendre moments, high-moment vanishing, Citardauq root, Lorentz bound on self-FM velocity | 0 sorry |
| `anneal/{hb64,ring16,quartic}` | v2.2 Rust kernels verified through their MIR by Anneal | receipts pass the gate |
| `src/exact.rs`, `src/simd.rs`, `src/audit_tests.rs` | each theorem's identity evaluated on the f64 code; LU with pivoting; filter response; SIMD = scalar | 33 tests pass |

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

To check them, run this in a Mathlib project (see `anneal/MATHPROOFS_README.md`):

```bash
lake env lean EngineProofs.lean
```

**What is not proved.** The SNR figures are measurements against the reference. Gauss–Legendre
collocation's order and symplecticity are classical results: the code uses them, but they are not
re-proved here. The f64 code is tied to the theorems by tests, not by a refinement proof.

## Layout
```
src/exact.rs            v3 core: PhasePoly, PhaseClock, collocation, event location, closed-form moments, filter
src/simd.rs             AVX2/FMA + NEON kernels (ring, Legendre recurrence, moments, sin_cycles)
src/lib.rs              shared tables, v2.2 engine (kept for the errata tests)
src/audit_tests.rs      numeric audit of the v2.2 spec and implementation
src/bin/render_shootout shootout: truth 1024x / naive 256x / ideal 256x / v3 / BLEP / ADAA / FunDSP
examples/               bench_v3 (SIMD throughput), selffm (collocation vs RK4), ring_chaos (why case 12 is phase-difference coupled)
anneal/                 Lean proofs, Anneal specs, receipts, gate script
```
