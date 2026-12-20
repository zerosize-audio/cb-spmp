-- anneal/MathProofs.lean
-- Standalone Lean 4 / Mathlib continuous-math proofs for CB-SPMP v2.2 (zero `sorry`).
import Mathlib.Analysis.SpecialFunctions.Integrals
import Mathlib.Analysis.SpecialFunctions.Sqrt
import Mathlib.Data.Real.Basic

namespace CbSpmpProofs

/-- Shifted Legendre polynomials P_d(xi) on [-1, 1] for d = 0..5 -/
noncomputable def P0 (_x : ℝ) : ℝ := 1
noncomputable def P1 (x : ℝ) : ℝ := x
noncomputable def P2 (x : ℝ) : ℝ := (3 * x^2 - 1) / 2
noncomputable def P3 (x : ℝ) : ℝ := (5 * x^3 - 3 * x) / 2
noncomputable def P4 (x : ℝ) : ℝ := (35 * x^4 - 30 * x^2 + 3) / 8
noncomputable def P5 (x : ℝ) : ℝ := (63 * x^5 - 70 * x^3 + 15 * x) / 8
noncomputable def P6 (x : ℝ) : ℝ := (231 * x^6 - 315 * x^4 + 105 * x^2 - 5) / 16
noncomputable def P7 (x : ℝ) : ℝ := (429 * x^7 - 693 * x^5 + 315 * x^3 - 35 * x) / 16

/-- Theorem 1: Exactness of the wrap-free quartic Legendre fast-path projection (mu_0 .. mu_4) -/
theorem quartic_legendre_fastpath_exact (b0 b1 b2 b3 b4 : ℝ) :
    let q := fun x : ℝ => b0 + b1 * x + b2 * x^2 + b3 * x^3 + b4 * x^4
    (1 / 2 : ℝ) * (∫ x in (-1 : ℝ)..1, P0 x * q x) = b0 + (1 / 3) * b2 + (1 / 5) * b4 ∧
    (1 / 2 : ℝ) * (∫ x in (-1 : ℝ)..1, P1 x * q x) = (1 / 3) * b1 + (1 / 5) * b3 ∧
    (1 / 2 : ℝ) * (∫ x in (-1 : ℝ)..1, P2 x * q x) = (2 / 15) * b2 + (4 / 35) * b4 ∧
    (1 / 2 : ℝ) * (∫ x in (-1 : ℝ)..1, P3 x * q x) = (2 / 35) * b3 ∧
    (1 / 2 : ℝ) * (∫ x in (-1 : ℝ)..1, P4 x * q x) = (8 / 315) * b4 := by
  dsimp [P0, P1, P2, P3, P4]
  repeat' constructor <;> norm_num [mul_add, add_mul, sub_eq_add_neg, ← pow_succ]

/-- Theorem 2: Orthogonality vanishing — `mu_5`, `mu_6`, `mu_7` vanish identically on any quartic phase ramp,
    justifying `active_moments = 5` (skipping 37.5% of filter ring FMAs with zero error). -/
theorem quartic_orthogonality_vanishing (b0 b1 b2 b3 b4 : ℝ) :
    let q := fun x : ℝ => b0 + b1 * x + b2 * x^2 + b3 * x^3 + b4 * x^4
    (∫ x in (-1 : ℝ)..1, P5 x * q x) = 0 ∧
    (∫ x in (-1 : ℝ)..1, P6 x * q x) = 0 ∧
    (∫ x in (-1 : ℝ)..1, P7 x * q x) = 0 := by
  dsimp [P5, P6, P7]
  refine ⟨?_, ?_, ?_⟩ <;> norm_num [mul_add, add_mul, sub_eq_add_neg, ← pow_succ]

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

end CbSpmpProofs
