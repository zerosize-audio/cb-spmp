# CB-SPMP v3 Mathematical Specification
**Collocated, Event-Exact Legendre Projection** (Chebyshev–Bessel / Shifted-Legendre Spectral Pullback & Moment Projection, v3)

The engine renders an oscillator at 2x the output rate by computing, for every 2x tick, the exact
inner products of the continuous waveform with a polynomial basis, and filtering those numbers with a
continuous-time kernel. There is no oversampling, no band-limited step table and no assumption that the
phase is locally linear. v3 replaces the v2.2 phase model and moment integrators; the projection ring and
halfband decimator (§1) are unchanged. §6 lists the v2.2 formulas that were wrong.

Theorem names in *italics* refer to `anneal/EngineProofs.lean` (Lean 4 + Mathlib, 0 `sorry`).

---

## 1. Continuous-time projection ring

Base rate $f_s$ (48 kHz), internal rate $2f_s$ (period $T_2$, one *tick*). The ideal 2x output is the
convolution of the continuous waveform $y(t) = W(\phi(t))$ with a Kaiser-windowed sinc
($f_c = 0.415$ of the 2x rate, $\beta = 12.2$, support $L = 16$ ticks):

$$y_{2\times}[n] = \int h(\tau)\, y\big((n-\tau)T_2\big)\, d\tau .$$

Split the support into ticks and expand $h$ on each tick in the shifted Legendre basis
$P_d^*(u) = P_d(2u-1)$, $d = 0..7$ (orthogonal on $[0,1]$, $\int_0^1 P_j^* P_k^* = \delta_{jk}/(2k+1)$):

$$A_{m,d} = \frac{(2d+1)\int_0^1 h(m-8+u)\,P_d(2u-1)\,du}{\sum_r (\ldots)_{r,0}} .$$

Each tick $n$ is reduced to its **moment vector**

$$\mu_d^{(n)} = \int_0^1 P_d(2u-1)\; W\big(\phi_n(u)\big)\,du, \qquad d = 0..7,$$

and the 2x output is $\sum_{m=0}^{15}\sum_{d=0}^{7} A_{m,d}\,\mu_d^{(n-15+m)}$ (16-slot ring). In the
ring's lane-wise dot product the kernel is stored reversed (slot $15-m$); *ring_reversed_is_convolution*
proves that this is the convolution in design order. Measured response of the implemented pipeline:
passband −0.0033 dB at 20 kHz, stopband (76–116 kHz) −125.5 dB. A 127-tap halfband (32 odd pairs,
$\beta = 12.7$, stopband −125.5 dB) decimates to 1x; the odd pair $k$ multiplies tap $31-k$.

**What v3 changes is how $\phi_n$ and $\mu^{(n)}$ are obtained.**

## 2. Phase as a per-tick polynomial

On tick $n$ the phase is a polynomial $\phi_n(u) = \sum_{k\le 7} c_k u^k$ in cycles ($u\in[0,1]$),
allowed to run backwards (thru-zero). Three sources:

### 2.1 Analytic frequency law: quintic Hermite
For a frequency law $\omega(t)$ (cycles/tick) with derivative $\dot\omega(t)$, the tick's phase increment
$\Delta\phi = \int_0^1\omega$ is integrated by two-panel 7-point Gauss–Legendre, and $\phi_n$ is the quintic
matching $(\phi,\ \omega,\ \dot\omega)$ at both ends:

$$c_0=\phi_0,\; c_1=\omega_0,\; c_2=\tfrac12\dot\omega_0,\quad
\begin{aligned}
c_3 &= 10d_0 - 4d_1 + \tfrac12 d_2\\ c_4 &= -15d_0 + 7d_1 - d_2\\ c_5 &= 6d_0 - 3d_1 + \tfrac12 d_2
\end{aligned}$$

with $d_0 = \phi_1-(\phi_0+\omega_0+\tfrac12\dot\omega_0)$, $d_1 = \omega_1-(\omega_0+\dot\omega_0)$,
$d_2 = \dot\omega_1-\dot\omega_0$. *hermite_interpolates* proves the six end conditions (with Mathlib's
`deriv`). The trajectory error is $O(h^6)$ per tick, and consecutive ticks join with $C^2$ continuity.

### 2.2 Feedback ODEs: Gauss–Legendre collocation
Self-FM and cross-FM are ordinary differential equations on the tick:

* **Lorentz-bounded inertial self-FM**: $\dot\phi = \omega_c + v(p)$, $\dot p = (\beta(t)\sin 2\pi\phi - p)/\tau_d$,
  $v(p) = p/\sqrt{1+(p/\Omega)^2}$, so $|\dot\phi-\omega_c| < \Omega$ for every $p$ (*lorentz_self_tzfm_nyquist_bound*,
  `MathProofs.lean`).
* **Cross-FM pair**: $\dot\phi_A = \omega_A + \beta_{BA}(t)\sin 2\pi\phi_B$, $\dot\phi_B = \omega_B + \beta_{AB}(t)\sin 2\pi\phi_A$.

Each tick is solved by **$s=7$-stage Gauss–Legendre collocation**: the solution is the degree-7
polynomial $y(u) = y_0 + \sum_j K_j\int_0^u \ell_j$ ($\ell_j$ the Lagrange basis on the Gauss nodes $c_j$)
with $y'(c_i) = f(c_i, y(c_i))$; the stage equations are solved by Newton's method. The method has order
$2s = 14$ at the tick end and is symplectic: for the cross pair, whose flow preserves phase-space area,
the discrete map preserves it too. **The collocation polynomial of $\phi$ is used directly as the tick's
phase polynomial**: the same object solves the ODE and carries the moment projection, so there is no
separate interpolation step between the dynamics and the anti-aliasing.

### 2.3 Sampled frequency (v2.2 compatibility)
`PhasePoly::from_stencil` re-expands the v2.2 stencil quartic (§6) in $u$
(*stencil_taylor_shift*); with the corrected $\phi_{\text{mid}}$ it is continuous across ticks.

## 3. Event-exact Legendre moments

Waveform $W$ is piecewise polynomial in $\phi$ (saw, triangle, pulse with polynomial width and PAM) or
smooth (sine; the folder between kinks). Its **events** are the phases where a piece ends: integer
crossings (wrap), the triangle corner $\phi \equiv s$, the pulse edge $\phi - d(u) \equiv 0$, hard-sync
resets, and the folder's kink levels.

1. **Locate** every event on the *true* phase polynomial: split $[0,1]$ at the roots of $\phi_n'$
   (bracketed by sampling and bisection), so each arc is monotone; on each arc every level crossing is
   bracketed and solved by safeguarded Newton (bisection fallback). Hard sync: the leader's crossings are
   found the same way; the follower's phase polynomial is offset at each reset.
2. **Split** $[0,1]$ at the sorted events. *event_split* proves that the piece integrals sum to the tick
   integral for any integrable integrand.
3. **Integrate each piece in closed form** (piecewise-polynomial waveforms). On a piece $[a,b]$ the
   integrand $P_d(2u-1)\,W(\phi_n(u))$ is a polynomial. Re-centre at $m = (a+b)/2$, $u = m+v$,
   $v\in[-h,h]$ (*integral_shift*); expand $W(\phi_n(m+v))$ by a Taylor shift (*taylor_shift*) and
   $P_d(2m-1+2v)$ by the three-term recurrence in $v$; then

$$\int_{-h}^{h}\sum_k c_k v^k\,dv = \sum_{k\ \text{even}} \frac{2c_k h^{k+1}}{k+1}$$

   (*monomial_integral_symm*, *poly_integral_symm*). This is exact: no quadrature rule is involved, and the
   only error is floating-point rounding. The symmetric form avoids the cancellation of
   $b^{k+1}-a^{k+1}$ on short pieces.
4. **Smooth pieces** (sine, folder between kinks) use 7-point Gauss–Legendre on sub-pieces of at most a
   quarter cycle of the integrand's phase, which converges to rounding.

The result is the exact $\mu^{(n)}$ for the waveform on the phase polynomial: hard edges, corners and
resets anywhere in the tick, any number of them, in either direction of rotation.

## 4. Why this is different

Band-limited step/ramp corrections (BLEP, BLAMP, polyBLEP) and antiderivative anti-aliasing correct
*point samples* with residuals that assume locally linear phase and a fixed kernel. Oversampling
approximates the continuous signal by density. CB-SPMP v3 does neither: it computes the continuous
signal's exact coordinates in a polynomial basis, along a phase that is the exact (Hermite) or
order-14 symplectic (collocation) trajectory, and applies the anti-aliasing filter in those
coordinates. Thru-zero rotation, curved phase, hard sync and feedback ODEs need no special cases;
they only change where the events are and what polynomial the phase is.

## 5. Verification

| Layer | What | Where |
|---|---|---|
| Lean/Mathlib | 13 theorems on the formulas the engine evaluates (§1–§3, §6) | `anneal/EngineProofs.lean` |
| Lean/Mathlib | Legendre fast path (Thm 3.1 of v2.2), orthogonality, Citardauq root, Lorentz bound | `anneal/MathProofs.lean` |
| Anneal (Rust MIR → Lean) | halfband pair indices, ring lane offsets, scaled quartic moments | `anneal/{hb64,ring16,quartic}`, receipts |
| Rust tests | the theorems' identities evaluated on the f64 code; moments vs an independent event-located quadrature; filter responses | `src/audit_tests.rs`, `src/exact.rs` |

## 6. Errata to v2.2 (each caught by a test, now a theorem)

| v2.2 formula | Correct | Effect of the error | Theorem |
|---|---|---|---|
| $\phi_{\text{mid}} = \phi_{n-1}+\tfrac{\Delta\phi}2-\tfrac{\alpha_1}{24}-\tfrac{\alpha_3}{1920}$ | $\ldots-\tfrac{\alpha_1}{8}-\tfrac{\alpha_3}{384}$ | phase discontinuous across ticks (0.08 cycles under FM) | *phi_mid_exact*, *phi_mid_handover_wrong* |
| $q_\alpha = 2\phi_s-4\phi_m+2\phi_e$ | $4\phi_s-8\phi_m+4\phi_e$ | event quadratic misses $\phi_e$; wrong crossing times | *q_interpolates*, *q_handover_wrong* |
| kernel stored in design order | stored reversed (slot $15-m$) | ring ran the kernel backwards: −5.6 dB stopband | *ring_reversed_is_convolution* |
| halfband pair $k$ × tap $k$, centre at delay index 31 | tap $31-k$, index 30 | passband −26…+1.5 dB, stopband +2 dB | (Anneal hb64 index contract + response test) |
| "C² Catmull–Rom" stencil | the 4-knot cubic is only $C^1$: $\omega'$ jumps at knots | — (claim only) | audit test `spec2_smoothness_class_of_phase` |
| triangle corner search | end index clamped | infinite loop at a corner apex | audit test `triangle_integrator_terminates_at_corner_apex` |
