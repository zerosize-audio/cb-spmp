-- anneal/MathProofs.lean
-- Standalone Lean 4 / Mathlib continuous-math proofs for CB-SPMP v2.2 (zero `sorry`).
import Mathlib.Analysis.SpecialFunctions.Integrals.Basic
import Mathlib.Analysis.SpecialFunctions.Sqrt
import Mathlib.Basic.Real.Basic

namespace CbSpmpProofs

/-- Standard (non-shifted) Legendre polynomials P_d(x) on [-1, 1] for d = 0..7 -/
noncomputable def P0 (_x : ℝ) : ℝ := 1
noncomputable def P1 (x : ℝ) : ℝ := x
noncomputable def P2 (x : ℝ) : ℝ := (3 * x^2 - 1) / 2
noncomputable def P3 (x : ℝ) : ℝ := (5 * x^3 - 3 * x) / 2
noncomputable def P4 (x : ℝ) : ℝ := (35 * x^4 - 30 * x^2 + 3) / 8
noncomputable def P5 (x : ℝ) : ℝ := (63 * x^5 - 70 * x^3 + 15 * x) / 8
noncomputable def P6 (x : ℝ) : ℝ := (231 * x^6 - 315 * x^4 + 105 * x^2 - 5) / 16
noncomputable def P7 (x : ℝ) : ℝ := (429 * x^7 - 693 * x^5 + 315 * x^3 - 35 * x) / 16

/-! Helper lemmas: closed-form integrals of `P_d * quartic` over [-1, 1]. -/

section Helpers
open intervalIntegral

lemma integral_P0_mul_quartic (b0 b1 b2 b3 b4 : ℝ) :
    (∫ x in (-1 : ℝ)..1, P0 x * (b0 + b1 * x + b2 * x^2 + b3 * x^3 + b4 * x^4)) =
      (2:ℝ) * b0 + ((2:ℝ)/3) * b2 + ((2:ℝ)/5) * b4 := by
  have h : ∀ x : ℝ, P0 x * (b0 + b1 * x + b2 * x^2 + b3 * x^3 + b4 * x^4) =
      ((1:ℝ) * b0) * x^0 + ((1:ℝ) * b1) * x^1 + ((1:ℝ) * b2) * x^2 + ((1:ℝ) * b3) * x^3 + ((1:ℝ) * b4) * x^4 := by
    intro x; simp only [P0]; ring
  simp only [h]
  simp (disch := (apply Continuous.intervalIntegrable; fun_prop)) only
    [integral_add, integral_const_mul, integral_pow]
  norm_num
  ring

lemma integral_P1_mul_quartic (b0 b1 b2 b3 b4 : ℝ) :
    (∫ x in (-1 : ℝ)..1, P1 x * (b0 + b1 * x + b2 * x^2 + b3 * x^3 + b4 * x^4)) =
      ((2:ℝ)/3) * b1 + ((2:ℝ)/5) * b3 := by
  have h : ∀ x : ℝ, P1 x * (b0 + b1 * x + b2 * x^2 + b3 * x^3 + b4 * x^4) =
      ((1:ℝ) * b0) * x^1 + ((1:ℝ) * b1) * x^2 + ((1:ℝ) * b2) * x^3 + ((1:ℝ) * b3) * x^4 + ((1:ℝ) * b4) * x^5 := by
    intro x; simp only [P1]; ring
  simp only [h]
  simp (disch := (apply Continuous.intervalIntegrable; fun_prop)) only
    [integral_add, integral_const_mul, integral_pow]
  norm_num
  ring

lemma integral_P2_mul_quartic (b0 b1 b2 b3 b4 : ℝ) :
    (∫ x in (-1 : ℝ)..1, P2 x * (b0 + b1 * x + b2 * x^2 + b3 * x^3 + b4 * x^4)) =
      ((4:ℝ)/15) * b2 + ((8:ℝ)/35) * b4 := by
  have h : ∀ x : ℝ, P2 x * (b0 + b1 * x + b2 * x^2 + b3 * x^3 + b4 * x^4) =
      (((-1:ℝ)/2) * b0) * x^0 + (((-1:ℝ)/2) * b1) * x^1 + (((3:ℝ)/2) * b0 + ((-1:ℝ)/2) * b2) * x^2 + (((3:ℝ)/2) * b1 + ((-1:ℝ)/2) * b3) * x^3 + (((3:ℝ)/2) * b2 + ((-1:ℝ)/2) * b4) * x^4 + (((3:ℝ)/2) * b3) * x^5 + (((3:ℝ)/2) * b4) * x^6 := by
    intro x; simp only [P2]; ring
  simp only [h]
  simp (disch := (apply Continuous.intervalIntegrable; fun_prop)) only
    [integral_add, integral_const_mul, integral_pow]
  norm_num
  ring

lemma integral_P3_mul_quartic (b0 b1 b2 b3 b4 : ℝ) :
    (∫ x in (-1 : ℝ)..1, P3 x * (b0 + b1 * x + b2 * x^2 + b3 * x^3 + b4 * x^4)) =
      ((4:ℝ)/35) * b3 := by
  have h : ∀ x : ℝ, P3 x * (b0 + b1 * x + b2 * x^2 + b3 * x^3 + b4 * x^4) =
      (((-3:ℝ)/2) * b0) * x^1 + (((-3:ℝ)/2) * b1) * x^2 + (((5:ℝ)/2) * b0 + ((-3:ℝ)/2) * b2) * x^3 + (((5:ℝ)/2) * b1 + ((-3:ℝ)/2) * b3) * x^4 + (((5:ℝ)/2) * b2 + ((-3:ℝ)/2) * b4) * x^5 + (((5:ℝ)/2) * b3) * x^6 + (((5:ℝ)/2) * b4) * x^7 := by
    intro x; simp only [P3]; ring
  simp only [h]
  simp (disch := (apply Continuous.intervalIntegrable; fun_prop)) only
    [integral_add, integral_const_mul, integral_pow]
  norm_num
  ring

lemma integral_P4_mul_quartic (b0 b1 b2 b3 b4 : ℝ) :
    (∫ x in (-1 : ℝ)..1, P4 x * (b0 + b1 * x + b2 * x^2 + b3 * x^3 + b4 * x^4)) =
      ((16:ℝ)/315) * b4 := by
  have h : ∀ x : ℝ, P4 x * (b0 + b1 * x + b2 * x^2 + b3 * x^3 + b4 * x^4) =
      (((3:ℝ)/8) * b0) * x^0 + (((3:ℝ)/8) * b1) * x^1 + (((-15:ℝ)/4) * b0 + ((3:ℝ)/8) * b2) * x^2 + (((-15:ℝ)/4) * b1 + ((3:ℝ)/8) * b3) * x^3 + (((35:ℝ)/8) * b0 + ((-15:ℝ)/4) * b2 + ((3:ℝ)/8) * b4) * x^4 + (((35:ℝ)/8) * b1 + ((-15:ℝ)/4) * b3) * x^5 + (((35:ℝ)/8) * b2 + ((-15:ℝ)/4) * b4) * x^6 + (((35:ℝ)/8) * b3) * x^7 + (((35:ℝ)/8) * b4) * x^8 := by
    intro x; simp only [P4]; ring
  simp only [h]
  simp (disch := (apply Continuous.intervalIntegrable; fun_prop)) only
    [integral_add, integral_const_mul, integral_pow]
  norm_num
  ring

lemma integral_P5_mul_quartic (b0 b1 b2 b3 b4 : ℝ) :
    (∫ x in (-1 : ℝ)..1, P5 x * (b0 + b1 * x + b2 * x^2 + b3 * x^3 + b4 * x^4)) =
      0 := by
  have h : ∀ x : ℝ, P5 x * (b0 + b1 * x + b2 * x^2 + b3 * x^3 + b4 * x^4) =
      (((15:ℝ)/8) * b0) * x^1 + (((15:ℝ)/8) * b1) * x^2 + (((-35:ℝ)/4) * b0 + ((15:ℝ)/8) * b2) * x^3 + (((-35:ℝ)/4) * b1 + ((15:ℝ)/8) * b3) * x^4 + (((63:ℝ)/8) * b0 + ((-35:ℝ)/4) * b2 + ((15:ℝ)/8) * b4) * x^5 + (((63:ℝ)/8) * b1 + ((-35:ℝ)/4) * b3) * x^6 + (((63:ℝ)/8) * b2 + ((-35:ℝ)/4) * b4) * x^7 + (((63:ℝ)/8) * b3) * x^8 + (((63:ℝ)/8) * b4) * x^9 := by
    intro x; simp only [P5]; ring
  simp only [h]
  simp (disch := (apply Continuous.intervalIntegrable; fun_prop)) only
    [integral_add, integral_const_mul, integral_pow]
  norm_num
  ring

lemma integral_P6_mul_quartic (b0 b1 b2 b3 b4 : ℝ) :
    (∫ x in (-1 : ℝ)..1, P6 x * (b0 + b1 * x + b2 * x^2 + b3 * x^3 + b4 * x^4)) =
      0 := by
  have h : ∀ x : ℝ, P6 x * (b0 + b1 * x + b2 * x^2 + b3 * x^3 + b4 * x^4) =
      (((-5:ℝ)/16) * b0) * x^0 + (((-5:ℝ)/16) * b1) * x^1 + (((105:ℝ)/16) * b0 + ((-5:ℝ)/16) * b2) * x^2 + (((105:ℝ)/16) * b1 + ((-5:ℝ)/16) * b3) * x^3 + (((-315:ℝ)/16) * b0 + ((105:ℝ)/16) * b2 + ((-5:ℝ)/16) * b4) * x^4 + (((-315:ℝ)/16) * b1 + ((105:ℝ)/16) * b3) * x^5 + (((231:ℝ)/16) * b0 + ((-315:ℝ)/16) * b2 + ((105:ℝ)/16) * b4) * x^6 + (((231:ℝ)/16) * b1 + ((-315:ℝ)/16) * b3) * x^7 + (((231:ℝ)/16) * b2 + ((-315:ℝ)/16) * b4) * x^8 + (((231:ℝ)/16) * b3) * x^9 + (((231:ℝ)/16) * b4) * x^10 := by
    intro x; simp only [P6]; ring
  simp only [h]
  simp (disch := (apply Continuous.intervalIntegrable; fun_prop)) only
    [integral_add, integral_const_mul, integral_pow]
  norm_num
  ring

lemma integral_P7_mul_quartic (b0 b1 b2 b3 b4 : ℝ) :
    (∫ x in (-1 : ℝ)..1, P7 x * (b0 + b1 * x + b2 * x^2 + b3 * x^3 + b4 * x^4)) =
      0 := by
  have h : ∀ x : ℝ, P7 x * (b0 + b1 * x + b2 * x^2 + b3 * x^3 + b4 * x^4) =
      (((-35:ℝ)/16) * b0) * x^1 + (((-35:ℝ)/16) * b1) * x^2 + (((315:ℝ)/16) * b0 + ((-35:ℝ)/16) * b2) * x^3 + (((315:ℝ)/16) * b1 + ((-35:ℝ)/16) * b3) * x^4 + (((-693:ℝ)/16) * b0 + ((315:ℝ)/16) * b2 + ((-35:ℝ)/16) * b4) * x^5 + (((-693:ℝ)/16) * b1 + ((315:ℝ)/16) * b3) * x^6 + (((429:ℝ)/16) * b0 + ((-693:ℝ)/16) * b2 + ((315:ℝ)/16) * b4) * x^7 + (((429:ℝ)/16) * b1 + ((-693:ℝ)/16) * b3) * x^8 + (((429:ℝ)/16) * b2 + ((-693:ℝ)/16) * b4) * x^9 + (((429:ℝ)/16) * b3) * x^10 + (((429:ℝ)/16) * b4) * x^11 := by
    intro x; simp only [P7]; ring
  simp only [h]
  simp (disch := (apply Continuous.intervalIntegrable; fun_prop)) only
    [integral_add, integral_const_mul, integral_pow]
  norm_num
  ring

end Helpers

/-- Theorem 1: Exactness of the wrap-free quartic Legendre fast-path projection (mu_0 .. mu_4) -/
theorem quartic_legendre_fastpath_exact (b0 b1 b2 b3 b4 : ℝ) :
    let q := fun x : ℝ => b0 + b1 * x + b2 * x^2 + b3 * x^3 + b4 * x^4
    (1 / 2 : ℝ) * (∫ x in (-1 : ℝ)..1, P0 x * q x) = b0 + (1 / 3) * b2 + (1 / 5) * b4 ∧
    (1 / 2 : ℝ) * (∫ x in (-1 : ℝ)..1, P1 x * q x) = (1 / 3) * b1 + (1 / 5) * b3 ∧
    (1 / 2 : ℝ) * (∫ x in (-1 : ℝ)..1, P2 x * q x) = (2 / 15) * b2 + (4 / 35) * b4 ∧
    (1 / 2 : ℝ) * (∫ x in (-1 : ℝ)..1, P3 x * q x) = (2 / 35) * b3 ∧
    (1 / 2 : ℝ) * (∫ x in (-1 : ℝ)..1, P4 x * q x) = (8 / 315) * b4 := by
  intro q
  simp only [q, integral_P0_mul_quartic, integral_P1_mul_quartic, integral_P2_mul_quartic,
    integral_P3_mul_quartic, integral_P4_mul_quartic]
  refine ⟨?_, ?_, ?_, ?_, ?_⟩ <;> ring

/-- Theorem 2: Orthogonality vanishing — `mu_5`, `mu_6`, `mu_7` vanish identically on any quartic phase ramp,
    justifying `active_moments = 5` (skipping 37.5% of filter ring FMAs with zero error). -/
theorem quartic_orthogonality_vanishing (b0 b1 b2 b3 b4 : ℝ) :
    let q := fun x : ℝ => b0 + b1 * x + b2 * x^2 + b3 * x^3 + b4 * x^4
    (∫ x in (-1 : ℝ)..1, P5 x * q x) = 0 ∧
    (∫ x in (-1 : ℝ)..1, P6 x * q x) = 0 ∧
    (∫ x in (-1 : ℝ)..1, P7 x * q x) = 0 := by
  intro q
  simp only [q, integral_P5_mul_quartic, integral_P6_mul_quartic, integral_P7_mul_quartic]
  exact ⟨trivial, trivial, trivial⟩

/-- Theorem 3: Citardauq cancellation-free root equivalence (`(2*delta)/(w0 + D) = (-w0 + D)/alpha`) -/
theorem citardauq_root_equivalence (w0 alpha delta D : ℝ)
    (h_disc : D^2 = w0^2 + 2 * alpha * delta)
    (h_alpha : alpha ≠ 0)
    (h_denom : w0 + D ≠ 0) :
    (2 * delta) / (w0 + D) = (-w0 + D) / alpha := by
  rw [div_eq_div_iff h_denom h_alpha]
  have h1 : (w0 + D) * (-w0 + D) = D^2 - w0^2 := by ring
  linarith [h1, h_disc]

/-- Theorem 4: Lorentz-Bounded Self-TZFM Velocity Saturation (`|p / sqrt(1 + (p/W)^2)| < W` for all `p`) -/
theorem lorentz_self_tzfm_nyquist_bound (p W : ℝ) (hW : 0 < W) :
    |p / Real.sqrt (1 + (p / W)^2)| < W := by
  have h_pos : 0 < 1 + (p / W)^2 := by positivity
  have h_sqrt_pos : 0 < Real.sqrt (1 + (p / W)^2) := Real.sqrt_pos.mpr h_pos
  rw [abs_div, abs_of_pos h_sqrt_pos, div_lt_iff₀ h_sqrt_pos]
  have h_sq : |p|^2 < (W * Real.sqrt (1 + (p / W)^2))^2 := by
    rw [sq_abs, mul_pow, Real.sq_sqrt (le_of_lt h_pos)]
    have hW2 : W^2 * (p / W)^2 = p^2 := by
      field_simp [ne_of_gt hW]
    linarith [sq_pos_of_pos hW, hW2]
  exact lt_of_pow_lt_pow_left₀ 2 (by positivity) h_sq

#print axioms quartic_legendre_fastpath_exact
#print axioms quartic_orthogonality_vanishing
#print axioms citardauq_root_equivalence
#print axioms lorentz_self_tzfm_nyquist_bound

end CbSpmpProofs
