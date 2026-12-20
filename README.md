![CB-SPMP: continuous-time shifted-Legendre moment projection for thru-zero FM and hard sync. The moment and ring formulas beside a coloured-pencil drawing of a blue kettle on a red cloth](docs/banner.jpg)

# CB-SPMP v3: Collocated, Event-Exact Legendre Projection oscillator

A thru-zero-capable audio oscillator that runs at **2x** the output rate and, on every case in its test
suite, is closer to the converged continuous-time signal than the classic oscillator run at **256x**.

- **Math:** `MATH_SPEC.md` (full specification and errata).
- **Engine:** `src/exact.rs` (v3 core), `src/lib.rs` (ring, halfband, v2.2 engine).
- **Proofs:** `anneal/`.
- **Comparison:** `src/bin/render_shootout/`, writing to `output_wavs/`.

## The idea in one paragraph

An anti-aliased oscillator has to produce samples of $(h * y)(t)$, where $y(t) = W(\phi(t))$ is the
ideal continuous waveform and $h$ is a low-pass kernel. CB-SPMP never samples $y$. On each 2x tick it
represents the phase as a polynomial and computes the eight **exact** Legendre coordinates
$\mu_d = \int_0^1 P_d(2u-1)\,W(\phi(u))\,du$ of the waveform on that tick. It then applies $h$ in those
coordinates: a 16-tick kernel stored as a $16\times 8$ matrix, followed by a halfband decimator.

The phase polynomial comes from one of two sources:

- **An analytic frequency law:** a quintic Hermite fit.
- **A feedback ODE (self-FM, cross-FM):** a symplectic 7-stage Gauss–Legendre collocation solve. The collocation polynomial *is* the phase, so the same polynomial integrates the dynamics and carries the anti-aliasing.

The waveform's **events** (wraps, corners, pulse edges, sync resets, folder kinks) are located as roots
of that polynomial. Each piece between events is then integrated in **closed form**: the integral of a
polynomial over a symmetric interval keeps only the even powers. No quadrature rule, step-residual
table or local linear-phase assumption is involved.

## The math

### 1. Projection ring
Kaiser-sinc kernel $h$ ($f_c = 0.415$ of 2x, $\beta = 12.2$, 16 ticks) in Legendre coordinates:
$A_{m,d} \propto (2d+1)\int_0^1 h(m-8+u)\,P_d(2u-1)\,du$. The 2x output is
$\sum_{m,d} A_{m,d}\,\mu_d^{(n-15+m)}$. The halfband is 127 taps with $\beta = 12.7$.

Measured end to end: −0.0033 dB at 20 kHz, −125.5 dB stopband.

### 2. Phase polynomial per tick, $\phi_n(u)=\sum_{k\le7}c_k u^k$
* **Analytic law:** $\Delta\phi = \int_0^1\omega$ (Gauss–Legendre), and the quintic Hermite fit matches $(\phi,\omega,\dot\omega)$ at both
  ends:
  $c_{0,1,2} = (\phi_0, \omega_0, \tfrac12\dot\omega_0)$,
  $c_3 = 10d_0-4d_1+\tfrac12d_2$, $c_4 = -15d_0+7d_1-d_2$, $c_5 = 6d_0-3d_1+\tfrac12d_2$, where
  $d_0 = \phi_1-\phi_0-\omega_0-\tfrac12\dot\omega_0$, $d_1 = \omega_1-\omega_0-\dot\omega_0$, $d_2 = \dot\omega_1-\dot\omega_0$.
* **Feedback ODE** $y' = f(u,y)$, $y = (\phi, p)$ or $(\phi_A,\phi_B)$:
  * Solution: $y(u) = y_0+\sum_{j=1}^{7}K_j\int_0^u\ell_j$, with $K_i = f(c_i, y(c_i))$ at the 7 Gauss nodes, solved by Newton.
  * Order 14 at the tick end, and symplectic.
  * The self-FM velocity is Lorentz-bounded: $\dot\phi = \omega_c + p/\sqrt{1+(p/\Omega)^2}$, so $|\dot\phi - \omega_c| < \Omega$.

### 3. Event-exact moments
1. Split $[0,1]$ at the roots of $\phi_n'$ so each arc is monotone.
2. On each arc, solve every level crossing $\phi_n(u) = \text{level}$ by safeguarded Newton.
3. On each piece $[a,b]$, with $m = \frac{a+b}2$ and $h = \frac{b-a}2$:

$$\int_a^b P_d(2u-1)\,W(\phi_n(u))\,du = \int_{-h}^{h} \underbrace{P_d(2m-1+2v)\,W(\phi_n(m+v))}_{\sum_k c_k v^k}\,dv = \sum_{k\text{ even}}\frac{2c_k h^{k+1}}{k+1} .$$

This is exact for saw, triangle, and pulse with polynomial width and PAM. The sine, and the folder
between its kinks, use Gauss–Legendre on quarter-cycle sub-pieces, which converges to rounding.

### How it differs from existing methods
BLEP, BLAMP, polyBLEP and antiderivative anti-aliasing all correct point samples. Their residuals
assume a straight phase line across the event, and the kernel is baked into a table. Oversampling
approximates the continuous signal by sampling density. CB-SPMP v3 instead computes the continuous
signal's exact coordinates along a curved, possibly reversing, phase polynomial, and filters in
coordinate space.

Thru-zero FM, hard sync in both directions, and feedback FM need no special-case code. Each one only
changes the phase polynomial and where the roots fall.

## Formal verification

| | Statement | Status |
|---|---|---|
| `anneal/EngineProofs.lean` | 13 theorems on the exact formulas the engine evaluates (listed below) | Lean 4.37.1 + Mathlib, **0 sorry**, axioms: propext, Classical.choice, Quot.sound |
| `anneal/MathProofs.lean` | Legendre fast-path moments, high-moment vanishing, Citardauq root, Lorentz bound | 0 sorry |
| `anneal/{hb64,ring16,quartic}` | Rust functions verified through their MIR by Anneal (index contracts, UB-freedom, exact scaled moments) | receipts `selected_unit_verified`, `taint_reasons: []`, gate passes |
| `src/exact.rs`, `src/audit_tests.rs` | each theorem's identity evaluated on the f64 code, plus independent numeric checks | 26 tests pass |

The 13 theorems in `EngineProofs.lean`:

- **Phase formulas:**
  - Stencil midpoint phase (`phi_mid_exact`).
  - Event quadratic (`q_interpolates`).
  - Taylor shift (`stencil_taylor_shift`).
  - Hermite end conditions (`hermite_interpolates`, `ev1_is_deriv`).
- **Projection:**
  - Additivity of the event split (`event_split`).
  - Re-centring (`integral_shift`).
  - Even-power integrals (`monomial_integral_symm`, `poly_integral_symm`).
  - Binomial shift (`taylor_shift`).
  - Ring orientation (`ring_reversed_is_convolution`).
- **Handover formulas proved false:** `phi_mid_handover_wrong`, `q_handover_wrong`.

To check the theorems:

```bash
lake env lean EngineProofs.lean
```

Run it in a Mathlib v4.37.1 project; see `anneal/MATHPROOFS_README.md`. For the Anneal commands, see `anneal/README.md`.

**What is not proved.** The SNR figures are measurements. Gauss–Legendre collocation's order and
symplecticity are classical results; the code uses them but they are not re-proved here. The f64 code
is tied to the theorems by tests, not by a refinement proof.

## Results

`cargo run --release --bin render_shootout` scores each case by SNR in 20 Hz–19 kHz against a
converged truth. The truth is the same oscillator at 1024x, with exact box-filtered sub-ticks, Simpson
or RK4 phase, and a 32767-tap decimator. Higher is better. The feedback cases (3, 4) are scored on
0.17–0.37 s.

| Case | **CB-SPMP v3** | Naive 256x | v3 − 256x | Ideal 256x (truth check) | [Bluebox](https://github.com/zerosize-audio/bluebox) 2x |
|---|---:|---:|---:|---:|---:|
| 1 saw, TZFM to 18 kHz deviation | **133.5** | 55.3 | +78.3 | 111.6 | 32.1 |
| 2 sine, TZFM to 42 kHz | **139.2** | 76.1 | +63.1 | 177.6 | — |
| 3 inertial self-FM saw | **105.9** | 73.8 | +32.1 | 130.2 | — |
| 4 cross-FM saw pair | **106.7** | 47.4 | +59.3 | 122.6 | — |
| 5 bidirectional hard sync | **137.3** | 54.2 | +83.1 | 117.5 | 43.2 |
| 6 triangle, variable symmetry | **132.8** | 73.0 | +59.7 | 125.6 | 5.7¹ |
| 7 PWM + PAM pulse | **78.9** | 57.6 | +21.3 | 69.0 | 3.3¹ |
| 8 Buchla-style folder | **126.1** | 68.7 | +57.4 | 107.0 | — |
| 9 static saw | **145.4** | 64.9 | +80.5 | 124.4 | — |
| 10 static sine | **205.0** | 195.4 | +9.6 | 195.4 | — |

¹ Bluebox has no exact equivalent here; an approximation of its voice is used. — means no equivalent oscillator.

**Naive 256x** is the handover's reference: the classic point-sampled oscillator at 12.288 MHz with a
`phi += f/fs` accumulator. **v3 beats it on every case.**

**Ideal 256x** is an idealised oscillator, unrelated to Bluebox, not a practical one: exact box anti-aliasing per sub-tick,
Simpson/RK4 phase, and 256x the work. It doubles as the truth's convergence check, and v3 beats it on 7
of 10 cases. Where it stays ahead:

- **Case 2:** v3 is held by the −125 dB stopband of its 16-tick kernel and 127-tap halfband. The sine
  deviates to 42 kHz, close to the 2x Nyquist frequency.
- **Cases 3 and 4:** the feedback dynamics amplify tiny differences. In case 3 the operator also locks
  onto its feedback fixed point after about 70 ms, so the in-band signal it is measured against is small.

**[Bluebox](https://github.com/zerosize-audio/bluebox).** With `--features bluebox-compare`, its analog-modelled voice at
2x scores 32.1 dB on case 1 and 43.2 dB on case 5. Those are the only cases where it has an equivalent
oscillator, and its gain is fitted. It models an analog core with its own waveform details, so this
measures how alike the two sound, not only aliasing. Cases 6 and 7 use approximations and are listed in
the report.

The WAVs for every case are in `output_wavs/`:

| File | Contents |
|---|---|
| `*_cb_spmp_v3.wav` | CB-SPMP v3 output |
| `*_ref_256x.wav` | naive 256x |
| `*_truth_1024x.wav` | the reference truth |
| `*_diff_v3_vs_truth.wav`, `*_diff_256x_vs_truth.wav` | each engine's in-band error, at its true level |
| `*_bluebox.wav` | Bluebox analog voice, with `--features bluebox-compare` |

## Layout
```
src/exact.rs            v3 core: PhasePoly, collocation, event location, closed-form moments
src/lib.rs              tables, projection ring, halfband, v2.2 engine (fixed)
src/audit_tests.rs      numeric audit of the v2.2 spec and implementation
src/verify_targets.rs   Anneal-verified kernels
src/bin/render_shootout shootout: truth / naive 256x / ideal 256x / v3 / Bluebox
anneal/                 Lean proofs, Anneal specs, receipts, gate script
```
