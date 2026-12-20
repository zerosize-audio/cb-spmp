/-
  CB-SPMP v3 engine identities, machine-checked with Mathlib.

  Each theorem pins down a formula the Rust engine evaluates, so that a wrong coefficient
  (the class of bug a numeric audit found in the v2.2 handover: φ_mid, q_α, Hermite and
  Taylor-shift coefficients) fails to compile rather than surfacing case by case in a
  shootout. Where the handover's formula was wrong, a companion theorem proves it false.
-/
import Mathlib.Analysis.SpecialFunctions.Integrals.Basic

open intervalIntegral

namespace CbSpmp

/-! ## 1. Stencil phase at the tick midpoint (`C2PhaseState::step`, `phi_mid`) -/

/-- The stencil's instantaneous frequency on a tick, `v ∈ [-1/2, 1/2]`. -/
noncomputable def omega (w a1 a2 a3 : ℝ) (v : ℝ) : ℝ :=
  w + a1 * v + a2 / 2 * v ^ 2 + a3 / 6 * v ^ 3

lemma integral_omega (w a1 a2 a3 a b : ℝ) :
    (∫ v in a..b, omega w a1 a2 a3 v) =
      w * (b - a) + a1 / 2 * (b ^ 2 - a ^ 2) + a2 / 6 * (b ^ 3 - a ^ 3)
        + a3 / 24 * (b ^ 4 - a ^ 4) := by
  have h : ∀ v : ℝ, omega w a1 a2 a3 v =
      w * v ^ 0 + a1 * v ^ 1 + a2 / 2 * v ^ 2 + a3 / 6 * v ^ 3 := by
    intro v; simp only [omega]; ring
  simp only [h]
  simp (disch := (apply Continuous.intervalIntegrable; fun_prop)) only
    [integral_add, integral_const_mul, integral_pow]
  ring

/-- **φ_mid.** With `Δφ = ∫_{-1/2}^{1/2} ω`, the phase gained over the first half tick is
`Δφ/2 − α₁/8 − α₃/384` (the formula in `C2PhaseState::step`). -/
theorem phi_mid_exact (w a1 a2 a3 : ℝ) :
    (∫ v in (-1/2 : ℝ)..0, omega w a1 a2 a3 v) =
      (∫ v in (-1/2 : ℝ)..(1/2), omega w a1 a2 a3 v) / 2 - a1 / 8 - a3 / 384 := by
  rw [integral_omega, integral_omega]; ring

/-- The handover's `Δφ/2 − α₁/24 − α₃/1920` is wrong: it fails for `ω(v) = v`. -/
theorem phi_mid_handover_wrong :
    ¬ ∀ w a1 a2 a3 : ℝ,
      (∫ v in (-1/2 : ℝ)..0, omega w a1 a2 a3 v) =
        (∫ v in (-1/2 : ℝ)..(1/2), omega w a1 a2 a3 v) / 2 - a1 / 24 - a3 / 1920 := by
  intro h
  have := h 0 1 0 0
  rw [integral_omega, integral_omega] at this
  norm_num at this

/-! ## 2. Event quadratic (`q_w0`, `q_alpha`) -/

/-- The event-location quadratic `q(u) = φ_s + q_w0·u + q_α·u²/2`, `u ∈ [0, 1]`. -/
noncomputable def q (ps qw0 qa : ℝ) (u : ℝ) : ℝ := ps + qw0 * u + qa / 2 * u ^ 2

/-- **q_α.** With `q_w0 = −3φ_s + 4φ_m − φ_e` and `q_α = 4φ_s − 8φ_m + 4φ_e`, `q` passes
through the tick's start, midpoint and end phases. -/
theorem q_interpolates (ps pm pe : ℝ) :
    let qw0 := -3 * ps + 4 * pm - pe
    let qa := 4 * ps - 8 * pm + 4 * pe
    q ps qw0 qa 0 = ps ∧ q ps qw0 qa (1/2) = pm ∧ q ps qw0 qa 1 = pe := by
  simp only [q]; refine ⟨by ring, by ring, by ring⟩

/-- The handover's `q_α = 2φ_s − 4φ_m + 2φ_e` misses the end phase whenever the phase
curves (`φ_s − 2φ_m + φ_e ≠ 0`). -/
theorem q_handover_wrong (ps pm pe : ℝ) (hcurv : ps - 2 * pm + pe ≠ 0) :
    q ps (-3 * ps + 4 * pm - pe) (2 * ps - 4 * pm + 2 * pe) 1 ≠ pe := by
  simp only [q]; intro h; apply hcurv; linarith

/-! ## 3. Taylor shift of the stencil quartic (`PhasePoly::from_stencil`) -/

/-- Re-expanding `Σ e_k (u − ½)^k` in `u`: the coefficients `from_stencil` computes as
`c_j = Σ_k e_k C(k,j) (−½)^{k−j}`. -/
theorem stencil_taylor_shift (e0 e1 e2 e3 e4 u : ℝ) :
    e0 + e1 * (u - 1/2) + e2 * (u - 1/2) ^ 2 + e3 * (u - 1/2) ^ 3 + e4 * (u - 1/2) ^ 4 =
      (e0 - e1 / 2 + e2 / 4 - e3 / 8 + e4 / 16)
      + (e1 - e2 + 3 * e3 / 4 - e4 / 2) * u
      + (e2 - 3 * e3 / 2 + 3 * e4 / 2) * u ^ 2
      + (e3 - 2 * e4) * u ^ 3
      + e4 * u ^ 4 := by
  ring

/-! ## 4. Quintic Hermite phase (`PhasePoly::hermite`) -/

/-- The quintic with the coefficients `PhasePoly::hermite` computes. -/
noncomputable def hermite (p0 w0 a0 p1 w1 a1 : ℝ) : Fin 6 → ℝ :=
  let d0 := p1 - (p0 + w0 + a0 / 2)
  let d1 := w1 - (w0 + a0)
  let d2 := a1 - a0
  ![p0, w0, a0 / 2, 10 * d0 - 4 * d1 + d2 / 2, -15 * d0 + 7 * d1 - d2, 6 * d0 - 3 * d1 + d2 / 2]

def ev (c : Fin 6 → ℝ) (u : ℝ) : ℝ :=
  c 0 + c 1 * u + c 2 * u ^ 2 + c 3 * u ^ 3 + c 4 * u ^ 4 + c 5 * u ^ 5

lemma hasDerivAt_ev (c : Fin 6 → ℝ) (u : ℝ) :
    HasDerivAt (ev c)
      (c 1 + 2 * c 2 * u + 3 * c 3 * u ^ 2 + 4 * c 4 * u ^ 3 + 5 * c 5 * u ^ 4) u := by
  have h := ((((((hasDerivAt_const u (c 0)).add ((hasDerivAt_id u).const_mul (c 1))).add
    ((hasDerivAt_pow 2 u).const_mul (c 2))).add ((hasDerivAt_pow 3 u).const_mul (c 3))).add
    ((hasDerivAt_pow 4 u).const_mul (c 4))).add ((hasDerivAt_pow 5 u).const_mul (c 5)))
  convert h using 1
  · funext x; simp [ev]
  · simp; ring

/-- `ev'` as a function, for the second derivative. -/
def ev1 (c : Fin 6 → ℝ) (u : ℝ) : ℝ :=
  c 1 + 2 * c 2 * u + 3 * c 3 * u ^ 2 + 4 * c 4 * u ^ 3 + 5 * c 5 * u ^ 4

lemma hasDerivAt_ev1 (c : Fin 6 → ℝ) (u : ℝ) :
    HasDerivAt (ev1 c) (2 * c 2 + 6 * c 3 * u + 12 * c 4 * u ^ 2 + 20 * c 5 * u ^ 3) u := by
  have h := (((((hasDerivAt_const u (c 1)).add ((hasDerivAt_id u).const_mul (2 * c 2))).add
    ((hasDerivAt_pow 2 u).const_mul (3 * c 3))).add ((hasDerivAt_pow 3 u).const_mul (4 * c 4))).add
    ((hasDerivAt_pow 4 u).const_mul (5 * c 5)))
  convert h using 1
  · funext x; simp [ev1]
  · simp; ring

/-- **Hermite.** The quintic matches phase, frequency and its rate at both tick ends; with
`deriv` the actual derivatives (not formal coefficients). -/
theorem hermite_interpolates (p0 w0 a0 p1 w1 a1 : ℝ) :
    let c := hermite p0 w0 a0 p1 w1 a1
    ev c 0 = p0 ∧ deriv (ev c) 0 = w0 ∧ deriv (ev1 c) 0 = a0 ∧
    ev c 1 = p1 ∧ deriv (ev c) 1 = w1 ∧ deriv (ev1 c) 1 = a1 := by
  intro c
  refine ⟨?_, ?_, ?_, ?_, ?_, ?_⟩
  · simp [c, ev, hermite]
  · rw [(hasDerivAt_ev c 0).deriv]; simp [c, hermite]
  · rw [(hasDerivAt_ev1 c 0).deriv]; simp [c, hermite]; ring
  · simp [c, ev, hermite]; ring
  · rw [(hasDerivAt_ev c 1).deriv]; simp [c, hermite]; ring
  · rw [(hasDerivAt_ev1 c 1).deriv]; simp [c, hermite]; ring

/-- `ev1` is the derivative of `ev`, so the second clause above is about `ev''`. -/
theorem ev1_is_deriv (c : Fin 6 → ℝ) : deriv (ev c) = ev1 c := by
  funext u; exact (hasDerivAt_ev c u).deriv

/-! ## 5. Event splitting (`project_segment`) -/

/-- **Additivity.** Splitting `[0, 1]` at sorted events `0 = t₀ ≤ … ≤ t_n = 1` and summing
the pieces' integrals gives the tick integral, for any integrable integrand — so the
moments are the exact projection whenever each piece is integrated exactly. -/
theorem event_split (f : ℝ → ℝ) (n : ℕ) (t : ℕ → ℝ) (h0 : t 0 = 0) (hn : t n = 1)
    (hint : ∀ k < n, IntervalIntegrable f MeasureTheory.volume (t k) (t (k + 1))) :
    ∑ k ∈ Finset.range n, (∫ u in t k..t (k + 1), f u) = ∫ u in (0 : ℝ)..1, f u := by
  rw [sum_integral_adjacent_intervals hint, h0, hn]

/-! ## 6. Ring kernel storage (`CbSpmpTables::new`) -/

/-- **Ring orientation.** The ring's lane-wise dot product with the kernel stored reversed
(`a[15 − m]`) is the convolution with the kernel in design order. -/
theorem ring_reversed_is_convolution (a r : ℕ → ℝ) :
    ∑ m ∈ Finset.range 16, a (15 - m) * r m = ∑ k ∈ Finset.range 16, a k * r (15 - k) := by
  rw [← Finset.sum_range_reflect]
  refine Finset.sum_congr rfl (fun k hk => ?_)
  have hk' : k < 16 := Finset.mem_range.mp hk
  congr 2; omega


/-! ## 7. Closed-form piece integrals (`poly_piece`, `taylor_shift`) -/


/-- **Re-centring.** `∫_a^b f(u) du = ∫_{−h}^{h} f(m + v) dv` with `m = (a+b)/2`,
`h = (b−a)/2` (the substitution `poly_piece` makes). -/
theorem integral_shift (f : ℝ → ℝ) (a b : ℝ) :
    (∫ u in a..b, f u) = ∫ v in -((b - a) / 2)..((b - a) / 2), f ((a + b) / 2 + v) := by
  rw [intervalIntegral.integral_comp_add_left]
  congr 1 <;> ring

/-- One monomial over a symmetric interval: `2h^{k+1}/(k+1)` for even `k`, `0` for odd `k`
(the table `iv` in `poly_piece`). -/
theorem monomial_integral_symm (h : ℝ) (k : ℕ) :
    (∫ v in -h..h, v ^ k) = if Even k then 2 * h ^ (k + 1) / (k + 1) else 0 := by
  rw [integral_pow]
  split_ifs with hk
  · have : (-h) ^ (k + 1) = -(h ^ (k + 1)) := by
      rw [neg_pow, (hk.add_one).neg_one_pow]; ring
    rw [this]; ring
  · have hodd : Odd k := Nat.not_even_iff_odd.mp hk
    have : (-h) ^ (k + 1) = h ^ (k + 1) := by
      rw [neg_pow, (hodd.add_one).neg_one_pow]; ring
    rw [this]; ring

/-- **Piece integral.** For a polynomial `Σ_{k<N} c_k v^k`, the integral over `[−h, h]` is the
finite sum `poly_piece` evaluates: exact, with no quadrature rule. -/
theorem poly_integral_symm (c : ℕ → ℝ) (N : ℕ) (h : ℝ) :
    (∫ v in -h..h, ∑ k ∈ Finset.range N, c k * v ^ k) =
      ∑ k ∈ Finset.range N, c k * (if Even k then 2 * h ^ (k + 1) / (k + 1) else 0) := by
  rw [intervalIntegral.integral_finsetSum]
  · refine Finset.sum_congr rfl (fun k _ => ?_)
    rw [intervalIntegral.integral_const_mul, monomial_integral_symm]
  · intro k _
    apply Continuous.intervalIntegrable; fun_prop

/-- **Taylor shift.** `Σ_k c_k (m + v)^k = Σ_j (Σ_k c_k C(k, j) m^{k−j}) v^j`: the shifted
coefficients `taylor_shift` produces are determined by the binomial theorem. -/
theorem taylor_shift (c : ℕ → ℝ) (N : ℕ) (m v : ℝ) :
    ∑ k ∈ Finset.range N, c k * (m + v) ^ k =
      ∑ k ∈ Finset.range N, ∑ j ∈ Finset.range (k + 1),
        (c k * (k.choose j) * m ^ (k - j)) * v ^ j := by
  refine Finset.sum_congr rfl (fun k _ => ?_)
  rw [add_comm m v, add_pow, Finset.mul_sum]
  refine Finset.sum_congr rfl (fun j _ => ?_)
  ring

end CbSpmp
