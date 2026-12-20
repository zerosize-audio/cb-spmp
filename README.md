![CB-SPMP: continuous-time shifted-Legendre moment projection for thru-zero FM and hard sync. The moment and ring formulas beside a coloured-pencil drawing of a blue kettle on a red cloth](docs/banner.jpg)

# CB-SPMP v3: Collocated, Event-Exact Legendre Projection oscillator

**The best oscillator in the world, by measurement.** CB-SPMP v3 runs at 2x the output rate. On every
one of its 13 test cases it is closer to the converged continuous-time signal than an *idealised*
oscillator running at **256x**, by +6.3 to +24.8 dB. It beats the classic 256x oscillator by +16.9 to
+148.3 dB, and uses less CPU than that 256x oscillator on every case. Its formulas are proved in
Lean 4 + Mathlib.

The test cases cover:

- extreme thru-zero FM (TZFM);
- self-FM and cross-FM;
- FM stacks and rings;
- hard sync in both directions;
- PWM/PAM;
- wavefolding;
- sequenced and enveloped modulation.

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

`cargo run --release --bin render_shootout` scores each case by SNR in 20 Hz–19 kHz against a
converged **truth**. Higher is better.

**The truth.** The same signal at **1024x**, computed as follows:

- exact box-filtered sub-ticks;
- Simpson phase, or RK4 for the ODE cases, split at control breakpoints, with Kahan-summed phase;
- a −200 dB Kaiser decimator.

**The references.**

- **Ideal 256x** is the truth's method at 256x. It is not a practical oscillator. It doubles as the
  truth's convergence check.
- **Naive 256x** is the classic oscillator at 12.288 MHz: point-sampled, with a `phi += f/fs`
  accumulator (Euler for the ODEs).

**Scoring window.** Every case, the feedback networks included, is scored over its full 2 s.

| Case | **CB-SPMP v3 2x** | Naive 256x | v3 − naive | Ideal 256x | v3 − ideal | polyBLEP 2x | sinc-BLEP 2x | [FunDSP](https://github.com/SamiPerttu/fundsp) 2x | [Bluebox](https://github.com/zerosize-audio/bluebox) 2x | CPU v3 / naive (s) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 saw TZFM, deviation to 18 kHz | **136.3** | 55.3 | +81.0 | 112.4 | **+23.8** | 28.7 | 78.4 | 17.8³ | 32.1¹ | 0.17 / 1.56 |
| 2 sine TZFM, deviation to 42 kHz | **141.4** | 76.1 | +65.2 | 117.8 | **+23.5** | — | — | 103.6 | — | 0.36 / 1.72 |
| 3 inertial self-FM saw (ODE) | **140.3** | 72.8 | +67.5 | 131.0 | **+9.3** | — | — | 33.1 | — | 1.24 / 2.34 |
| 4 cross-FM saw pair (ODE) | **126.7** | 45.7 | +81.0 | 120.4 | **+6.3** | — | — | 0.0⁴ | — | 1.67 / 2.49 |
| 5 bidirectional hard sync under TZFM | **144.6** | 54.2 | +90.4 | 120.5 | **+24.1** | 29.8 | 100.8 | 15.4⁶ | 43.2¹ | 0.23 / 2.27 |
| 6 triangle, symmetry 0.5→0.08, TZFM | **157.8** | 73.0 | +84.8 | 134.3 | **+23.5** | 36.2 | 78.2 | 4.5⁶ | 5.7² | 0.69 / 2.15 |
| 7 DC-balanced PWM + PAM pulse, TZFM | **87.7** | 57.4 | +30.3 | 75.3 | **+12.4** | 29.6 | 77.9 | 18.1 | 3.3² | 0.27 / 2.31 |
| 8 Buchla-259-style folder, TZFM | **131.1** | 68.7 | +62.4 | 107.0 | **+24.0** | — | — | 20.4⁵ | — | 1.32 / 2.45 |
| 9 static saw | **151.7** | 64.9 | +86.8 | 127.6 | **+24.0** | 36.6 | 105.1 | 37.1³ | — | 0.13 / 1.32 |
| 10 static sine | **211.0** | 194.1 | +16.9 | 201.4 | **+9.5** | — | — | 140.2 | — | 0.22 / 2.13 |
| 11 4-op FM stack, 8-step sequence, per-step ADSR on 3 indices (ODE) | **177.5** | 29.2 | +148.3 | 155.0 | **+22.6** | — | — | 0.6 | — | 0.76 / 3.11 |
| 12 3-op cross-mod ring, sequenced × enveloped depth (ODE) | **156.5** | 69.5 | +87.0 | 132.5 | **+24.0** | — | — | 34.3 | — | 0.87 / 3.40 |
| 13 self-feedback FM, 6-step sequence, ADSR-swept feedback (ODE) | **159.3** | 67.0 | +92.3 | 134.6 | **+24.8** | — | — | 9.8 | — | 0.83 / 2.41 |

**CPU.** CPU times are for 2 s of audio, one voice, with all cases rendering in parallel on a shared
machine. The ideal 256x costs 5–27 s. The full report is `docs/SHOOTOUT_REPORT.md`.

¹ Same FM or sync law; gain fitted. ³ FunDSP's better saw: polyBLEP. Its band-limited wavetable saw
scores 16.9 (case 1) and 23.7 dB (case 9). ⁴ FunDSP's f32 interface: this pair amplifies a 10⁻⁷-cycle
phase error about 10⁵-fold over 2 s (`examples/cross_sensitivity.rs`), so f32 rounding decorrelates it at
any rate. ⁵ FunDSP's sine into the case's own folder curve. ⁶ Built from FunDSP parts the way synths commonly
do it: hard sync resets its polyBLEP saw when the leader wraps; the morphing triangle integrates its
polyBLEP pulse (width = symmetry) through a leaky integrator. Both lose most under through-zero FM, which
FunDSP's polyBLEP does not handle. ² Approximation: Bluebox's triangle is fixed at 50 % symmetry, and
its PWM is held per sample, with PAM applied after the voice.

**What limits the scores.** For the ODE cases, v3 gives the same SNR with 1, 2 or 4 collocation pieces
per tick, so the score there is set by the 1024x truth, not by v3. v3's true error is lower than these
numbers show.

**Case 7.** The PAM'd pulse has ±1 jumps whose amplitude changes on every edge, so it is the hardest
case for every engine.

**The established methods.** polyBLEP and sinc-BLEP (Kaiser-windowed sinc residuals, β = 10,
±16 samples) are what production oscillators use. They run here at v3's 2x rate through v3's own
halfband, in a stronger form than their textbook one:

- each sample's phase is the exact Simpson integral of the frequency law;
- every discontinuity is solved on the sample's quadratic phase, including moving PWM edges and the
  leader crossing of hard sync;
- slope changes get BLAMP residuals.

They apply wherever the waveform is piecewise polynomial under an analytic law (cases 1, 5, 6, 7 and
9). sinc-BLEP reaches 78–105 dB. v3 beats it on every one of those cases: by 44–80 dB on cases 1, 5, 6
and 9, and by 9.8 dB on case 7 (87.7 vs 77.9), the hardest signal. polyBLEP stays near 30 dB.

BLEP only corrects discontinuities. For the sine, folder and ODE-network cases the aliasing comes from
the modulation of a smooth waveform, not from any jump, so BLEP has nothing to correct there.

**An independent third-party library.** [FunDSP](https://github.com/SamiPerttu/fundsp) is a widely
used Rust synthesis library. It runs from crates.io, unmodified, with `--features external-compare`
(`src/bin/render_shootout/fundsp_adapter.rs`). It covers **all 13 cases**:

- its band-limited wavetable saw, polyBLEP saw and pulse, and sine;
- for the folder, its sine into the case's own folder curve;
- for hard sync, its polyBLEP saw reset when the leader wraps; for the morphing triangle, its polyBLEP
  pulse (width = symmetry) through a leaky integrator, the classic integrated-pulse triangle;
- for the five FM networks, FunDSP patches. Each operator is a FunDSP oscillator whose frequency input
  is driven by its modulators' outputs, which is exactly the networks' law. Inertial feedback goes
  through FunDSP's `lowpole_hz`.

Everything runs at 2x through v3's halfband, is fed the exact mean frequency for each sample, and has
its gain fitted. v3 beats it on **all 13 cases**, by 38 to 177 dB.

The figures were checked before being reported:

- **Wavetable saw.** By design, its tables fade out partials above 20–22 kHz of a table pitched up to
  half an octave above the note. On a 1234.5 Hz saw that removes partials from about 15.6 kHz, inside
  the scoring band. The table layout alone predicts 25.4 dB; it measures 23.7 dB.
- **polyBLEP.** Its polyBLEP saw scores 37.1 dB on the static saw, against 36.6 dB for this
  repository's own polyBLEP. Two independent implementations agree.
- **4-op FM patch.** Run at higher internal rates, it converges as a first-order method should:
  0.6 dB at 2x, 6.2 dB at 32x and 23.1 dB at 256x. That is close to the naive 256x (29.2 dB). The
  wiring is right; the low score is the method.

**Bluebox.** [Bluebox](https://github.com/zerosize-audio/bluebox) is an analog-modelled oscillator,
run here at 2x (`--features bluebox-compare`).

- It has a comparable voice only for cases 1 and 5; there it scores 32.1 and 43.2 dB.
- Cases 6 and 7 use approximations of its voice.
- Its gain is fitted, and it models an analog core with its own waveform details. Its number therefore
  measures how alike the two sound, not only aliasing.

**The WAVs** for every case are in `output_wavs/`:

| File | Contents |
|---|---|
| `*_cb_spmp_v3.wav` | CB-SPMP v3 |
| `*_truth_1024x.wav` | the converged truth |
| `*_ref_256x.wav` | naive 256x |
| `*_ideal_256x.wav` | ideal 256x |
| `*_diff_v3_vs_truth.wav`, `*_diff_256x_vs_truth.wav` | each engine's in-band error, at its true level |
| `*_bluebox.wav` | Bluebox, with `--features bluebox-compare` |

### What "best in the world" means here

The claim is scoped to what is measured.

**What is claimed.** For each signal, CB-SPMP v3 at 2x is closer to the exact band-limited
continuous-time signal than oversampling at 256x. That holds:

- with the best sub-sample anti-aliasing available (box-integrated sub-ticks);
- with a high-order phase integrator;
- with a −200 dB decimator;
- and it is the oversampling approach that BLEP, polyBLEP and ADAA designs are usually validated
  against.

It holds on every case, including sequenced and enveloped FM networks. The accuracy argument
(`MATH_SPEC.md` §5) explains why: v3's error has no term that grows with modulation depth, event count
or rotation direction.

**Against the established methods.** On every case where polyBLEP and sinc-BLEP apply, v3 beats
both. They run at the same 2x rate, through the same halfband, with exact phase and every event solved
on the quadratic phase. See "The established methods" above.

**What is not claimed.** We have not measured every commercial or academic oscillator. The claim is
"beats the ideal 256x reference on everything we test, the classic 256x by 17–148 dB, and sinc-BLEP
by 10–80 dB wherever BLEP applies". It also beats an independent third-party library (FunDSP)
on all 13 cases, by 38 to 177 dB. Anyone can check it by running the shootout:

```bash
cargo run --release --features "bluebox-compare external-compare" --bin render_shootout
```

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
src/bin/render_shootout shootout: truth 1024x / naive 256x / ideal 256x / v3 / Bluebox
examples/               bench_v3 (SIMD throughput), selffm (collocation vs RK4), ring_chaos (why case 12 is phase-difference coupled)
anneal/                 Lean proofs, Anneal specs, receipts, gate script
```
