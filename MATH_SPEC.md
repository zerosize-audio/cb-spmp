# CB-SPMP v3 Mathematical Specification
**Collocated, Event-Exact Legendre Projection**

CB-SPMP renders an oscillator at 2x the output rate. It never samples the waveform. For every 2x tick
it computes the exact inner products of the continuous waveform with 16 Legendre polynomials. It then
applies a continuous-time anti-aliasing kernel to those numbers.

There is no oversampling and no band-limited step table. The engine never assumes the phase is locally
linear.

Theorem names in *italics* refer to `anneal/EngineProofs.lean` (Lean 4 + Mathlib, 21 theorems, 0
`sorry`), and in §6.1 to `anneal/BankProofs.lean` (19 theorems, 0 `sorry`). §7 lists the v2.2 formulas that were wrong.

---

## 1. Continuous-time projection

Base rate $f_s$ = 48 kHz. The engine runs at $2f_s$, and one period of the internal rate is one *tick*.
The ideal 2x output is the convolution of the continuous waveform $y(t) = W(\phi(t))$ with a kernel $h$:

$$y_{2\times}[n] = \int h(n-t)\,y(t)\,dt .$$

The kernel $h$ is a Kaiser-windowed sinc on $[0, 32]$ ticks, with cut-off 0.5 cycles/tick and
$\beta = 21$.

### Moment vector

Each tick $n$ is reduced to its **moment vector**:

$$\mu_d^{(n)} = \int_0^1 P_d(2u-1)\;W\big(\phi_n(u)\big)\,du, \qquad d = 0..15 .$$

### Kernel in Legendre coordinates

Split the kernel's support into ticks and expand each piece in the shifted Legendre basis:

$$h(m+1-u) = \sum_{d=0}^{15} B_{m,d}\,P_d(2u-1), \qquad B_{m,d} = (2d+1)\int_0^1 h(m+1-u)\,P_d(2u-1)\,du .$$

### Projection theorem

Substituting the expansion into the convolution gives

$$y_{2\times}[n] = \sum_{m=0}^{31}\sum_{d=0}^{15} B_{m,d}\,\mu_d^{(n-m)} .$$

This is *exact*, up to the truncation of $h$'s expansion at degree 15, which is below $10^{-13}$
(*ring_projection_exact*). A 32-slot ring holds the moment vectors. The dot product runs in AVX2/FMA
or NEON (§6).

### Halfband

A 255-tap Kaiser ($\beta = 21$) halfband decimates to 1x.

### Measured response

From the unit test `v3_filter_meets_design`:

- Ring stopband (0.79–4 cycles/tick): **−202.1 dB**.
- Halfband stopband (28–48 kHz): **−202.5 dB**.
- Passband gain error at 20 kHz: below $10^{-6}$ dB.

The remaining sections are about one thing: how to get $\phi_n$ and $\mu^{(n)}$ exactly.

## 2. Phase as piecewise polynomials

On each tick the phase is a list of polynomials, one per **piece**.

### 2.1 Piece representation

A piece covers a sub-interval $[a, a+\ell]$ of the tick. Its phase, in cycles, is

$$\phi(u) = \sum_{k\le 7} c_k s^k, \qquad s = (u-a)/\ell .$$

The phase may run backwards (thru-zero).

### 2.2 How a tick is split

A tick is split into pieces:

- at every **control breakpoint**: a sequencer step, or an envelope segment;
- and into `n_sub` equal sub-steps.

A law that jumps at a breakpoint is therefore smooth on every piece. The local variable is rescaled by
*domain_scale*.

### 2.3 Analytic frequency laws: Gauss collocation of $\phi' = \omega$

`PhaseClock` integrates a frequency law $\omega(t)$ given in cycles per tick.

**Construction.**

- On each piece, the phase polynomial's derivative interpolates $\omega$ at the 7 Gauss–Legendre nodes.
- So the phase increment over the piece is 7-point Gauss quadrature of $\omega$, exact for degree ≤ 13.
- The polynomial is exact whenever $\omega$ is a polynomial of degree ≤ 6.
- $\omega$ is only evaluated strictly inside the piece. A discontinuity at a breakpoint is therefore
  integrated exactly on both sides.

**Two numerical safeguards.**

1. *Mean removal* (*mean_removal*). The monomial Lagrange weights are ill-conditioned, so they only see
   the variation $K_j - \bar K$. The mean slope enters as $\ell\bar K s$, because
   $\sum_j\int_0^s\ell_j = s$ exactly.
2. *Exact weights.* The collocation weights are pinned to the Gauss weights. The phase is accumulated
   with Kahan compensation.

Together these took the static-sine phase drift from $5.8\cdot10^{-11}$ to $7\cdot10^{-13}$ cycles
over 2 s.

**Control signals.** Pulse width, PAM, triangle symmetry and fold drive are also expressed as
polynomials on each piece. `PhasePoly::interp` builds the degree-6 Gauss interpolant, with mean
removal.

### 2.4 Feedback networks: Gauss–Legendre collocation of an ODE

Self-FM, cross-FM rings and FM stacks are ODEs $y' = f(t, y)$, $y\in\mathbb R^N$, $N \le 4$. Each piece
is solved by **7-stage Gauss–Legendre collocation**.

**The collocation solution.** On the piece, the solution is the degree-7 polynomial

$$y(s) = y_0 + \ell\sum_{j=1}^{7}K_j\int_0^s \ell_j, \qquad K_i = f\big(a+\ell c_i,\;y(c_i)\big) .$$

- The method has order 14 at the piece end, and is symplectic for Hamiltonian fields.
- **The phase components of the collocation polynomial are used directly as the phase polynomials.**
  The same object integrates the dynamics and carries the anti-aliasing.

**Stage equations.** The stage equations are solved by Newton's method.

- The Newton matrix is $I - \ell\,A\otimes J_i$, built from each stage's own Jacobian $J_i$
  (finite-difference), factorised by partial-pivot LU and stored as an explicit inverse by columns.
  Every Newton step is then one dense $7N$-row matrix–vector product, the SIMD kernel
  `matvec_cols`. The matrix only steers the correction: the converged slopes are fixed by the
  exact residual $K - f(y(c))$, so the inverse's rounding does not reach the result.
- **Predictor.** Each piece is warm-started from the previous piece's polynomial, extrapolated to the
  new nodes. Only a previous piece at least a quarter as long as the new one is extrapolated; after a
  sliver piece (a breakpoint a rounding error after a tick start) the predictor is the initial tangent.
- **Divergence guard.** If a step is non-finite, or grows more than 4× after the second iteration,
  the solve restarts once from the tangent predictor with a fresh matrix. Step and size maxima
  propagate NaN, so a non-finite iterate can never pass the stopping rule.
- **Iteration budget.** A piece's solve takes at most `NEWTON_MAX_ITERATIONS` = 64 iterations in
  total, the restart included.
- **Recovery.** If a tick ends with a non-finite state or a NaN defect, `OdeOsc` restores the state
  saved at the tick start, drops the warm start and solves again. If the second attempt also
  fails, it outputs the tick as held constant phase and counts both failures in
  `OdeOsc::recoveries`. A NaN defect never raises the level. No shootout case triggers this.
- **Reusing the factorisation.** The previous LU factorisation is reused while the iteration contracts
  by at least 10× per step. Otherwise the matrix is rebuilt at the current iterate.

**Stopping rule.** Iteration stops when either of these holds:

- the step is at rounding level: $4\varepsilon(\max|K| + 1/64)$;
- the contraction estimate $\rho/(1-\rho)\cdot\text{step}$ is at rounding level, where $\rho$ is the
  worse of the last two ratios, so that a single lucky step is not taken for convergence.

**Measured accuracy.** On inertial self-FM, collocation matches RK4 run with 64 and with 256 sub-steps
per tick to $10^{-12}$ after 192 000 ticks. It costs about 3 Newton iterations per piece.

**Defect control.** A chaotic network amplifies every error a piece hands on. The cross-FM pair
(case 4) grows a $10^{-7}$-cycle error about $10^5$-fold over 2 s. With two pieces per tick, at
full depth ($\ell\,\|J\| \approx 0.5$), one piece's end-value error is up to $10^{-15}$ cycles
(measured against a 40-digit `mpmath` integration). That capped case 4 at 126.7 dB. The engine
now sizes its pieces from the collocation polynomial itself:

- **The indicator.** After each piece, the defect $\delta = |y'(b) - f(b, y(b))|$ of every
  phase component, an $O(\ell^7)$ quantity that costs one field evaluation.
- **The split.** Each span is cut into $2^k$ equal pieces. $k$ rises for the next tick while some
  $\delta > 1600\,\varepsilon\,(|\phi'| + 1/64)$, and falls when $512\,\delta$ is below that bound
  (halving the pieces multiplies $\delta$ by about $2^7$). $k$ moves by at most one per tick and
  never exceeds `OdeOsc::max_level` (default 4, at most 12). The comparisons give two flags, and
  `verify_targets::v3_next_level` maps the flags to the new level and $2^k$. That integer step is
  proved on the shipped Rust by Anneal (`anneal/v3_next_level`). Powers of two keep the piece length,
  and with it the Newton matrix, unchanged from tick to tick. The test
  `defect_control_splits_only_stiff_networks` checks this.
- **The output.** The fine pieces carry the trajectory, but each span is still handed to the
  moments as one degree-7 polynomial: the one whose slope interpolates the fine solution's at the
  span's 7 Gauss nodes, which is the form of a collocation polynomial. The output cost does not
  grow with the split.
- **Where it acts.** Gentle and damped networks stay at one piece per span (cases 3 and 11–13
  are unchanged). Case 4 averages about 10 pieces per tick over its 2 s and rises from 126.7 to
  141.0 dB. A bound of $300\,\varepsilon$
  reaches 143.4 dB at slightly more CPU.

**Networks used in the shootout** (Hz, $t$ in s, $s(x) = \sin 2\pi x$):

* **Lorentz-bounded inertial self-FM:**
  $\dot\phi = \omega_c + v(p)$, $\dot p = (\beta(t)\,s(\phi) - p)/\tau_d$, with
  $v(p) = p/\sqrt{1+(p/\Omega)^2}$. Therefore $|\dot\phi-\omega_c| < \Omega$
  (*lorentz_self_tzfm_nyquist_bound*, `MathProofs.lean`).
* **Cross-FM pair:**
  $\dot\phi_A = \omega_A + \beta_{BA}(t)\,s(\phi_B)$, $\dot\phi_B = \omega_B + \beta_{AB}(t)\,s(\phi_A)$.
* **4-operator stack D→C→B→A:**
  $\dot\phi_A = f + 18f e_B(t)\,s(\phi_B)$, and so on. Each index follows its own per-step ADSR.
* **Phase-difference ring A→B→C→A:**
  $\dot\phi_A = 220 + d(t)\,s(\phi_C-\phi_A)$, $\dot\phi_B = 331.7 + 0.8d\,s(\phi_A-\phi_B)$,
  $\dot\phi_C = 497.3 + 0.65d\,s(\phi_B-\phi_C)$.

**Why the ring couples through phase differences.** The field depends on phase differences only, so
the dynamics live on the 2-torus of differences, and the ring locks and unlocks but cannot become
chaotic. A ring coupled through $s(\phi)$ directly is chaotic at a depth of 400 Hz. There, a
$10^{-12}$ perturbation grows by $10^{11}$ in 2 s (`examples/ring_chaos.rs`). No reference can then be
scored against another.

## 3. Event-exact Legendre moments

A waveform $W$ is one of two kinds:

- **piecewise polynomial in $\phi$:** saw, and pulse with polynomial width and PAM;
- **smooth, or piecewise smooth:** sine, the folder between its kinks, and the triangle segments when
  the corner moves.

Its **events** are the phases where a piece of $W$ ends:

- integer crossings (wrap);
- the triangle corner $\phi - \sigma(u) \equiv 0$;
- the pulse edge $\phi - w(u) \equiv 0$;
- hard-sync resets;
- the folder's kink levels.

**Step 1: locate.** Every event is located on the *true* phase polynomial.

- First the Bernstein test (*bernstein_positive*). If the Bernstein coefficients of $\phi'$ on the
  piece all share a sign, the phase is monotone and no turning point exists. Almost every tick exits
  here.
- Otherwise, the roots of $\phi'$ split the piece into monotone arcs.
- On each arc, every level crossing is solved by Newton, safeguarded by bisection.
- Hard sync: the leader's crossings are found the same way. The follower is offset at each reset.

**Step 2: split.** The tick is split at the sorted events. *event_split* proves that the piece
integrals sum to the tick integral.

**Step 3: integrate in closed form.** Polynomial waveforms are integrated exactly.

1. On a piece $[a,b]$, re-centre at $m$ with $u = m+v$ and $v\in[-h,h]$ (*integral_shift*).
2. Expand $W(\phi(m+v))$ by a Taylor shift (*taylor_shift*), and rescale it to the piece's domain
   (*domain_scale*).
3. Then
   $$\int_{-h}^{h}P_d(2m-1+2v)\,q(v)\,dv,\qquad d = 0..15 ,$$
   is obtained for all $d$ at once by lifting the Legendre three-term recurrence to coefficient vectors:
   $q^{(d+1)} = A_d\,(x_0 + 2v)\,q^{(d)} - B_d\,q^{(d-1)}$ (*legendre_lift*).
4. Finally the symmetric-interval rule keeps only the even powers:
   $$\int_{-h}^{h}\sum_k c_kv^k\,dv = \sum_{k\text{ even}}\frac{2c_kh^{k+1}}{k+1}$$
   (*monomial_integral_symm*, *poly_integral_symm*).

This step uses no quadrature rule, so its only error is floating-point rounding.

**Step 4: smooth pieces.** Smooth pieces use 16-point Gauss–Legendre on sub-pieces of at most a
quarter cycle of the integrand's phase, which converges to rounding. The sine is evaluated by
`sin_cycles`, an exact reduction to $[-\tfrac14,\tfrac14]$ cycles (*sin_cycles_reduce*,
*sin_cycles_reflect_pos/neg*) followed by an odd Taylor polynomial to $1/25!$.

The result is $\mu^{(n)}$ for the waveform on the phase polynomials, with hard edges, corners and resets
anywhere in the tick. There can be any number of them, in either direction of rotation.

## 4. Why this is new

Each ingredient has precedent: exact sample averages from antiderivatives (ADAA), convolving the
continuous waveform with a band-limited kernel (BLIT/BLEP), polynomial-based (Farrow-type) filter
kernels, event location as roots of an integrator's dense output, and Gauss–Legendre collocation
with defect control. What is new is the combination. The collocation polynomial is itself the
anti-aliasing phase, and the exact moments under it are filtered in the Legendre basis. That
makes thru-zero FM, two-way sync and feedback networks one code path. The table compares the
popular oscillator methods:

| Method | Phase model | Discontinuities | Anti-aliasing |
|---|---|---|---|
| Oversampling | point samples, $\phi \mathrel{+}= f/f_s$ | sampled | decimation filter |
| BLEP / BLAMP / polyBLEP | locally linear at the event | tabulated residual | fixed table |
| ADAA | sample-to-sample linear | antiderivative difference | first-order sinc |
| **CB-SPMP v3** | order-14 collocation or exact Gauss collocation polynomial, curved and reversible | roots of the true polynomial, integrated in closed form | any kernel, exact in 16 Legendre coordinates, −202 dB |

The other methods all correct point samples. CB-SPMP instead computes the continuous signal's
coordinates. These need no special cases:

- thru-zero rotation;
- curved phase;
- sync in both directions;
- feedback ODEs.

Each of them changes only which polynomial the phase is, and where its roots fall.

**Measured against BLEP.** The shootout runs polyBLEP and a Kaiser sinc-BLEP (β = 10, ±16 samples)
with BLAMP, at v3's 2x rate and through v3's halfband. Each gets the exact Simpson phase integral per
sample and has every event solved on the sample's quadratic phase. Even so, a residual table only
corrects a jump's *value* and *slope*. The kernel's tail truncation and the finite table remain, and
under FM the waveform between events is a curved function of time that the table does not model. In
SNR against the 4096x reference (dB):

| case | polyBLEP | sinc-BLEP | v3 |
|---|---:|---:|---:|
| 1 saw TZFM | 28.7 | 78.4 | **159.8** |
| 5 hard sync, TZFM | 29.8 | 100.8 | **168.8** |
| 6 triangle, morphing symmetry | 36.2 | 78.2 | **181.9** |
| 7 PWM + PAM pulse | 29.6 | 78.4 | **167.2** |
| 9 static saw | 36.6 | 105.1 | **175.8** |

v3's moments carry those terms exactly, through all 16 Legendre coordinates.

**Measured against an independent library.** FunDSP 0.23, from crates.io and unmodified, runs at 2x
through v3's halfband. Results in dB against the 4096x reference:

| case | FunDSP oscillator | FunDSP | v3 |
|---|---|---:|---:|
| 1 | wavetable saw / polyBLEP saw | 16.9 / 17.8 | **159.8** |
| 2 | sine | 103.7 | **165.4** |
| 7 | polyBLEP pulse | 18.1 | **167.2** |
| 9 | wavetable saw / polyBLEP saw | 23.7 / 37.1 | **175.8** |
| 10 | sine | 140.2 | **223.0** |
| 5 | polyBLEP saw reset when the leader wraps | 15.4 | **168.8** |
| 6 | integrated polyBLEP pulse triangle | 4.5 | **181.9** |
| 3 | self-FM patch (sine → `lowpole_hz` → frequency) | 33.1 | **152.4** |
| 4 | cross-FM patch | 0.0 | **141.3** |
| 8 | sine into the case's folder | 20.4 | **155.0** |
| 11 | 4-op sine FM patch | 0.6 | **193.9** |
| 12 | 3-op ring patch (quadrature pairs) | 34.3 | **180.5** |
| 13 | feedback FM patch | 9.8 | **182.7** |

Its polyBLEP saw agrees with this repository's own polyBLEP (37.1 vs 36.6 dB on the static saw),
which checks the BLEP baselines independently.

Two further checks were made:

- **Convergence of the patches.** The 4-op patch converges when run faster: 0.6, 6.2 and 23.1 dB at
  2x, 32x and 256x. That is the first-order accumulator the patch is built from.
- **Sensitivity of the cross pair.** The pair amplifies a $10^{-7}$-cycle phase error about $10^5$-fold
  over 2 s (`examples/cross_sensitivity.rs`). FunDSP's f32 interface therefore cannot track it at any
  rate. v3, in f64 with order-14 collocation, holds 141.3 dB.

**Measured against Faust.** The Faust standard library's `oscillators.lib` (Faust 2.70.3) is
compiled by Faust to double-precision C++ (`faust/gen/`). It runs at 2x through v3's halfband and
is fed the mean frequency of the previous sample, because its phasor adds the increment before it
outputs. Results in dB against the 4096x reference:

| case | Faust oscillator (best of those run) | Faust | v3 |
|---|---|---:|---:|
| 9 | `os.saw2ptr` (PTR) / `os.sawN(3)` / `os.sawN(4)` (DPW) | 39.9 / 37.1 / 33.7 | **175.8** |
| 10 | `os.osc` (table) / `os.osci` / `os.m_oscsin` | 102.8 / 150.8 / 150.8 | **223.0** |
| 2 | `os.osci` | 106.4 | **165.4** |
| 1, 14 | `os.lf_saw` (naive) | 14.7, 26.1 | **159.8, 178.8** |
| 7, 16 | `os.lf_pulsetrain` (naive) | 16.1, 27.3 | **167.2, 179.1** |
| 15 | `os.lf_triangle` (naive) | 59.0 | **196.5** |
| 5, 17 | `os.lf_sawpos_reset` (naive sync) | 13.0, 14.5 | **168.8, 171.5** |
| 3, 4, 11–13 | FM patches of `os.m_oscsin` with `os.saw2ptr` or `os.lf_saw` outputs | 28.5, 0.0, 0.0, 40.9, 37.9 | **152.4, 141.3, 193.9, 180.5, 182.7** |

Faust's DPW and PTR oscillators clip |f| to at least 20 Hz and scale by 1/f, or take |f|, so on the
through-zero cases they score 0 dB and its naive phasors are its best engines. On case 1, near zero
frequency, `os.sawN(4)` peaks at more than 10⁴ times the signal's own peak. That is the documented DPW behaviour at
low |f|, not a fault of the adapter.

## 5. Accuracy argument

The 2x output equals the ideal $\int h(n-t)\,W(\phi(t))\,dt$ up to four errors:

1. **Phase-trajectory error.** For analytic laws, this is Gauss quadrature of $\omega$, at rounding for
   laws that are smooth on each piece. For ODEs, it is $O(\ell^{14})$ at piece ends and $O(\ell^{8})$
   inside a piece. With $\ell = 1/2$ tick it is measured below the reference's own error.
2. **Moment error.** This is rounding for polynomial waveforms, and Gauss convergence to rounding for
   smooth ones.
3. **Kernel truncation.** The 16-term Legendre expansion is accurate to $<10^{-13}$.
4. **Filter error.** The stopband is −202 dB, and the passband is flat.

None of these depends on the modulation depth, the number of events per tick, or the direction of
rotation. An oversampled oscillator's error comes from sampling, which these do. It grows with the
signal's bandwidth and only falls as a power of the oversampling factor.

## 6. SIMD design

The engine's inner loops are vector-shaped by construction.

- **Moments.** The moments form a 16-lane vector, $\mu_0..\mu_{15}$.
- **The lifted recurrence.** One recurrence step updates a whole coefficient vector.
- **The ring.** The ring is a 512-term dot product.

`src/simd.rs` multiversions these kernels:

- `ring_dot`, `legendre_accumulate`, `axpy_columns`, `poly_moments`, `sine_moments`, the vectorised
  `sin_cycles`, and `matvec_cols` (the ODE Newton step: up to 28 lanes, one column per FMA sweep);
- each has a generic `<const FUSED: bool>` body, compiled once inside an
  `#[target_feature(enable = "avx2,fma")]` wrapper, selected by runtime detection;
- `ring_dot` also has a NEON path, and there is a portable scalar fallback.

The scalar build uses separate multiply and add, because baseline x86-64 `f64::mul_add` is a software
call. `simd::set_force_scalar` switches paths for benchmarking (`examples/bench_v3.rs`).

### 6.1 Four voices at once

`src/bank/` computes the same numbers with a voice in each of four lanes. Vectors pay only if all lanes do
the same work, and event times, event counts and Newton steps differ from voice to voice. So the formulas
of §3 are rearranged: there is nothing to cut into intervals, and every quantity below is one vector
expression. Theorem names in this section refer to `anneal/BankProofs.lean`.

**A waveform is one polynomial plus its changes.** On a piece with events at $s_1, s_2, \dots$ of $[0,1]$,

$$W(\phi(s)) = p(s) + \sum_i \mathbb 1[s \ge s_i]\; q_i(s - s_i),$$

where $p$ is the waveform's formula at the start of the piece, held for all of it. The changes $q_i$ are:

| Waveform | Event | Change |
|---|---|---|
| saw $2(\phi - \lfloor\phi\rfloor) - 1$ | wrap, up or down | $\mp 2$ |
| pulse, high $= \lfloor\phi\rfloor - \lfloor\phi - d\rfloor$ (*high_is_floors*) | wrap of $\phi$ or of $\phi - d$ | a multiple of the level's polynomial |
| triangle with symmetry $\sigma$ | corner (*triangle_corner*), wrap (*triangle_wrap*) | $\mp 2(\phi - n)/(\sigma(1-\sigma))$, $\pm 2(\phi - n)/(\sigma(1-\sigma))$ |

The events are the integers that a phase passes, counted by $\lfloor\phi\rfloor$ at both ends of the piece, so
one that falls on the end of a piece counts once (*floor_counts_crossings*).

**Moments of the changes.** With $M^k_d = \int_s^1 P_d(2t-1)\,(t-s)^k\,dt$ and $P_{-1} = 1$,

$$M^0_d = \frac{P_{d-1}(2s-1) - P_{d+1}(2s-1)}{2(2d+1)}, \qquad
M^{k+1}_d = \frac{(k+1)\,(M^k_{d-1} - M^k_{d+1})}{2(2d+1)}$$

(*step_moments*, *change_moments*). A voice without a further event adds a change of height 0.

**Crossings.** Where the Bernstein coefficients of $\phi'$ have one sign, their smallest size $m$ bounds the
speed from below, and $|\phi''| \le M = \sum_k k(k-1)|c_k|$. Newton's next iterate from $s$ is then within
$\frac{M}{2m^3}(\phi(s) - n)^2$ of the crossing (*newton_lands*). The search stops when that is below
$5\cdot10^{-17}$ or the step is down to rounding, for each voice by itself. A voice whose phase may turn on the piece is
solved arc by arc with the solver of §3.

**Smooth waveforms: one Gauss rule and a bound.** The 18-point Gauss rule on a piece is exact to degree 35.
Write the phase about the middle of the piece, $\phi = c_0 + \sum_k c_k x^k$ for $x \in [-1, 1]$, and let

$$B_\rho = \sum_{k\ge1} |c_k| \left(\frac{\rho + \rho^{-1}}{2}\right)^k .$$

What the rule leaves out of $\frac12\int_{-1}^{1} \sin(2\pi\phi)\,P_d\,dx$ is at most
$4\,\rho^{-(36-d)}\,e^{2\pi B_\rho}$ (*sine_moments_close*). With $\rho = 16$ and $B_{16} \le 3$ that is less than
$2^{-54}$ for all 16 moments (*sine_moments_exact*). The engine computes $B_{16}$ and cuts a piece into
$\lceil B_{16}/3\rceil$ equal parts, none of which has more than 3 (*parts_share*). The number is capped at 512,
which a phase reaches when it moves by some 190 cycles in one tick. A triangle whose symmetry moves is a quotient of polynomials between its
corners. There the bound is $4\,\rho^{-(36-d)}\,Q/(w_0(1-\kappa))$, for a numerator of size $Q$ and a denominator
that moves by at most $\kappa w_0$ on the scale of $\rho$ (*quotient_moments_close*); the engine uses $\rho = 8$
and $\kappa = 0.9$, and halves the piece where the symmetry moves more, down to 1/64 of it. The folder is cut at its kinks, and
once inside each cell, and takes the same rule on each stretch.

**From a piece to its tick.** Every piece's moments are computed on its own $[0,1]$. With
$x_0 = 2a + \ell - 1$, $P_d(x_0 + \ell x) = \sum_{j\le d} t_{dj} P_j(x)$, so the tick's moments are
$\mu_d = \sum_j \ell\, t_{dj}\, \mu^{\text{piece}}_j$. The rows of $t$ follow from the three-term recurrence (*stretch_row*).

**Networks without matrices.** The collocation equations of §2.4 are a fixed point,
$K_j = f\big(t_j,\, y_0 + \ell\sum_i a_{ji} K_i\big)$. Iterating them shrinks the error by about
$r = \varrho(A)\,\ell\,\|\partial f/\partial y\|$ per round, and the spectral radius $\varrho(A)$ of the 7-stage
Gauss matrix is only 0.1006. The rounds need no Jacobian and run in all lanes. After a round that changed the
slopes by $\delta$, with a measured rate $q < \frac12$, what is left is at most $\frac{q}{1-q}\delta$
(*rounds_left*). A voice stops when that is at the rounding of its slopes. One that has not stopped after 32
rounds is handed to the Newton solver of §2.4 for the next 256 pieces. The first guess is the last piece's
polynomial, continued. The nodes are symmetric about the middle of the piece, which halves the
multiplications by $A$ (*stages_fold*).

**The filter.** $h$ is symmetric about 16 ticks, so $B_{31-m,d} = (-1)^d B_{m,d}$ (*kernel_folds*). The stream runs
the convolution forwards in time: the moments of a tick are added to the 32 outputs they reach, and the
even and the odd degrees' sums, each computed once, serve the outputs $m$ and $31-m$ ticks ahead as sum and
difference (*spread_twice*).

**One voice, one sound.** A voice that has no part in a span, a piece or a round gets a length or a mask of 0,
and no decision about a voice looks at another. So its samples are the same, bit for bit, whatever plays
beside it. Two rules are easy to miss: an empty piece must not touch the phase, whose compensated sum would
round again, and a voice must stop iterating when *it* is done.

**Measured.** Against 40-digit arithmetic every moment is within $10^{-15}$ (`tests/truth.rs`; the
engine for one voice: up to $1.2\cdot10^{-13}$, since it cuts at the events and shifts polynomials between
intervals). Speeds are in the README.

## 7. Errata to v2.2 (each caught by a test, now a theorem)

| v2.2 formula | Correct | Effect of the error | Theorem |
|---|---|---|---|
| $\phi_{\text{mid}} = \phi_{n-1}+\tfrac{\Delta\phi}2-\tfrac{\alpha_1}{24}-\tfrac{\alpha_3}{1920}$ | $\ldots-\tfrac{\alpha_1}{8}-\tfrac{\alpha_3}{384}$ | phase discontinuous across ticks (0.08 cycles under FM) | *phi_mid_exact*, *phi_mid_handover_wrong* |
| $q_\alpha = 2\phi_s-4\phi_m+2\phi_e$ | $4\phi_s-8\phi_m+4\phi_e$ | the event quadratic misses $\phi_e$, so crossing times are wrong | *q_interpolates*, *q_handover_wrong* |
| kernel stored in design order | stored reversed (slot $15-m$) | the ring ran the kernel backwards: −5.6 dB stopband | *ring_reversed_is_convolution* |
| halfband pair $k$ × tap $k$, centre at delay index 31 | tap $31-k$, index 30 | passband −26…+1.5 dB, stopband +2 dB | Anneal hb64 index contract + response test |
| "C² Catmull–Rom" stencil | the 4-knot cubic is only $C^1$ | claim only | audit test |
| triangle corner search | end index clamped | infinite loop at a corner apex | audit test |

## 8. Errors found in the reference and in v3 during development

These are kept here because they show what the comparison is sensitive to.

**In the 1024x truth.** The RK4 step was computed as $(t+h)-t$, and phase was summed without
compensation. Its phase error was $1.9\cdot10^{-8}$ cycles, while v3's was $2\cdot10^{-12}$.

- Fixed with exact step offsets, splitting at breakpoints, and Kahan sums.
- Case 11 went from a spurious 77.5 dB to 177.5 dB.

**In the v3 LU solve.** `lu_solve` interleaved the row swaps with elimination, but the factorisation
swaps whole rows, multipliers included.

- The solution was wrong whenever a later column pivoted. That happens on stiff self-FM pieces, where
  it cost over 100 dB on cases 3 and 13.
- Covered by the test `lu_solves_pivoted_systems`.

**In the warm-started ODE solve.** A sequencer breakpoint fell $7\cdot10^{-12}$ ticks after a tick
start. The next 0.5-tick piece then extrapolated that sliver's degree-7 polynomial by a factor of
$7\cdot10^{10}$, and the overflow became NaN. `f64::max` drops NaN, so the step measured 0 and the
iteration "converged". Case 11 went silent at 0.42 s, and the SNR formula's floor showed it as 3044 dB.

- Fixed three ways: the sliver predictor is refused, step maxima propagate NaN, and divergence
  restarts the solve.
- Covered by the test `collocation_survives_sliver_pieces`.

**In the comparison.** The coarse delay search stepped in whole samples. A half-integer delay, on a
signal with strong content near the band edge, could lock one modulation period away. The search now
uses a quarter-sample grid before refining.

**In the BLEP competitors.** At first, sinc-BLEP's hard sync scored 49 dB. Its leader crossing and
reset phase were interpolated linearly within the sample. On the quadratic phase model the other
waveforms use, it scores 100.8 dB. Every competitor is given the same exact phase and event solving
as v3's own analytic laws, so that the comparison measures the method, not its implementation.

**In the truth's pulse (cases 7 and 16).** The truth held the PWM width and the PAM at each
sub-tick's midpoint. A moving edge then lands up to $h\,|d'|/2$ cycles off, a first-order error at
every edge. It capped v3's measured score on case 7 at 87.7 dB. Against a 4096x truth the same v3
output scored 99.8 dB, which exposed the error: the truth's floor had moved, not v3.

- Fixed with an exact identity. The DC-balanced pulse is
  $2\,(\operatorname{frac}(\phi-d)-\operatorname{frac}(\phi))$. With $\phi$, $d$ and the PAM
  gain linear across a sub-tick, each piece between wraps is a quadratic, which Simpson's rule
  integrates exactly (`lin_frac_mean`).
- Case 7 moved from 87.7 to 143.3 dB (167.2 dB against a 4096x truth); case 16 moved from 121.3 to
  154.4 dB. The ideal 256x uses the same method and rose with it.
