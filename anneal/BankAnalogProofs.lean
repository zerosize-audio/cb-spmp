/-
  The formulas of the analog core in a group of voices (`src/bank/analog.rs`), machine-checked
  with Mathlib.

  1. A quiet tick: when the drive keeps its sign, and that the core phase then stays between its
     start and its end, so that a check of the end is a check of the whole tick.
  2. The core phase of a quiet tick as one polynomial.
  3. The curved saw and one side of the shaped sine as `level + grown · E + shrunk / (E + 1)`.
  4. The exponential: the eighth power of `e^{x/8}`, and what the series to the 13th power leaves.
  5. The drift's factor `2^{cents/1200}` and what its series to the 8th power leaves.
  6. The number of stretches bounds the change of the exponent on each.

  The theorems are about real numbers. That the 18-point Gauss rule is exact to rounding on a
  stretch is measured by `tests/analog_bank.rs`, not proved here.
-/
import Mathlib.Analysis.SpecialFunctions.Trigonometric.Basic
import Mathlib.Analysis.SpecialFunctions.Exp
import Mathlib.Analysis.SpecialFunctions.Pow.Real
import Mathlib.Analysis.SpecialFunctions.Exponential
import Mathlib.Analysis.Complex.Exponential
import Mathlib.Analysis.Complex.ExponentialBounds
import Mathlib.Algebra.BigOperators.Field
import Mathlib.Algebra.Order.BigOperators.Ring.Finset
import Mathlib.Algebra.Order.Floor.Ring
import Mathlib.Tactic.LinearCombination
import Mathlib.Tactic.FieldSimp
import Mathlib.Tactic.Linarith
import Mathlib.Tactic.Positivity
import Mathlib.Tactic.NormNum

open Finset

namespace CbSpmp.BankAnalog

/-! ## 1. A quiet tick -/

/-- The part of the drive's slope that depends on the time is at most the sum of the sizes of
    its coefficients: `|Σ a_k s^{k+1}| ≤ Σ |a_k|` for `s` in `[0, 1]`. In the engine
    `a_k = (k + 2) c_{k+2}`. -/
theorem rest_bounded (n : ℕ) (a : ℕ → ℝ) (s : ℝ) (h0 : 0 ≤ s) (h1 : s ≤ 1) :
    |∑ k ∈ range n, a k * s ^ (k + 1)| ≤ ∑ k ∈ range n, |a k| := by
  refine (Finset.abs_sum_le_sum_abs _ _).trans (Finset.sum_le_sum fun k _ => ?_)
  rw [abs_mul, abs_pow, abs_of_nonneg h0]
  have : s ^ (k + 1) ≤ 1 := pow_le_one₀ h0 h1
  nlinarith [abs_nonneg (a k)]

/-- The test of `Step`: if `|c₁|` is above that sum, the slope `c₁ + Σ a_k s^{k+1}` is not zero
    anywhere on the tick and has the sign of `c₁`. -/
theorem drive_keeps_sign (n : ℕ) (a : ℕ → ℝ) (c₁ s : ℝ) (h0 : 0 ≤ s) (h1 : s ≤ 1)
    (h : ∑ k ∈ range n, |a k| < |c₁|) :
    0 < c₁ * (c₁ + ∑ k ∈ range n, a k * s ^ (k + 1)) := by
  have hr := rest_bounded n a s h0 h1
  have hlt : |∑ k ∈ range n, a k * s ^ (k + 1)| < |c₁| := lt_of_le_of_lt hr h
  rcases abs_lt.mp hlt with ⟨hl, hu⟩
  rcases le_or_gt 0 c₁ with hc | hc
  · rw [abs_of_nonneg hc] at hl hu
    have hpos : 0 < c₁ := by
      rcases hc.lt_or_eq with h' | h'
      · exact h'
      · rw [← h'] at hl hu; linarith
    exact mul_pos hpos (by linarith)
  · rw [abs_of_neg hc] at hl hu
    exact mul_pos_of_neg_of_neg hc (by linarith)

/-- A drive that rises through the tick, with a positive gain `κ`: the core phase
    `θ(s) = θ₀ + κ (g(s) − g(0))` stays between its start and its end. So `θ(1) < hi` says that the
    threshold is not reached in the tick. -/
theorem quiet_forward (g : ℝ → ℝ) (θ₀ κ s : ℝ) (hκ : 0 < κ) (hg : MonotoneOn g (Set.Icc 0 1))
    (h0 : 0 ≤ s) (h1 : s ≤ 1) :
    θ₀ ≤ θ₀ + κ * (g s - g 0) ∧ θ₀ + κ * (g s - g 0) ≤ θ₀ + κ * (g 1 - g 0) := by
  have ha : g 0 ≤ g s := hg ⟨le_refl _, zero_le_one⟩ ⟨h0, h1⟩ h0
  have hb : g s ≤ g 1 := hg ⟨h0, h1⟩ ⟨zero_le_one, le_refl _⟩ h1
  constructor <;> nlinarith

/-- The same for a drive that falls: the core phase stays between its end and its start, so
    `0 < θ(1)` says that zero is not reached in the tick. -/
theorem quiet_backward (g : ℝ → ℝ) (θ₀ κ s : ℝ) (hκ : 0 < κ) (hg : AntitoneOn g (Set.Icc 0 1))
    (h0 : 0 ≤ s) (h1 : s ≤ 1) :
    θ₀ + κ * (g 1 - g 0) ≤ θ₀ + κ * (g s - g 0) ∧ θ₀ + κ * (g s - g 0) ≤ θ₀ := by
  have ha : g s ≤ g 0 := hg ⟨le_refl _, zero_le_one⟩ ⟨h0, h1⟩ h0
  have hb : g 1 ≤ g s := hg ⟨h0, h1⟩ ⟨zero_le_one, le_refl _⟩ h1
  constructor <;> nlinarith

/-! ## 2. The core phase of a quiet tick -/

/-- With the drive `g(s) = Σ_{k ≤ n} c_k s^k`, the core phase `θ₀ + κ (g(s) − g(0))` is the
    polynomial with the constant `θ₀` and the coefficients `κ c_k` for `k ≥ 1`: what `Step`
    writes. -/
theorem quiet_polynomial (n : ℕ) (c : ℕ → ℝ) (θ₀ κ s : ℝ) :
    θ₀ + κ * ((∑ k ∈ range (n + 1), c k * s ^ k) - ∑ k ∈ range (n + 1), c k * (0 : ℝ) ^ k)
      = θ₀ + ∑ k ∈ range n, (κ * c (k + 1)) * s ^ (k + 1) := by
  rw [Finset.sum_range_succ' (fun k => c k * s ^ k), Finset.sum_range_succ' (fun k => c k * (0 : ℝ) ^ k)]
  have hz : ∑ k ∈ range n, c (k + 1) * (0 : ℝ) ^ (k + 1) = 0 :=
    Finset.sum_eq_zero fun k _ => by simp
  rw [hz]
  simp only [pow_zero, mul_one, zero_add, add_sub_cancel_right]
  rw [Finset.mul_sum]
  congr 1
  exact Finset.sum_congr rfl fun k _ => by ring

/-- Where the tick ends: `θ(1) = θ₀ + κ Σ_{k ≥ 1} c_k`. -/
theorem quiet_end (n : ℕ) (c : ℕ → ℝ) (θ₀ κ : ℝ) :
    θ₀ + ∑ k ∈ range n, (κ * c (k + 1)) * (1 : ℝ) ^ (k + 1) = θ₀ + κ * ∑ k ∈ range n, c (k + 1) := by
  rw [Finset.mul_sum]
  congr 1
  exact Finset.sum_congr rfl fun k _ => by simp

/-! ## 3. The waveforms of the Gauss rule -/

/-- `tanh y = 1 − 2 / (e^{2y} + 1)`. -/
theorem tanh_by_exp (y : ℝ) : Real.tanh y = 1 - 2 / (Real.exp (2 * y) + 1) := by
  have hpos : 0 < Real.exp y := Real.exp_pos y
  have h2 : Real.exp (2 * y) = Real.exp y * Real.exp y := by rw [← Real.exp_add]; ring_nf
  have hn : Real.exp (-y) = (Real.exp y)⁻¹ := Real.exp_neg y
  rw [Real.tanh_eq_sinh_div_cosh, Real.sinh_eq, Real.cosh_eq, hn, h2]
  field_simp
  ring

/-- One side of the shaped sine, where the triangle is `m θ + b`:
    `tanh(d (m θ + b)) / tanh d = level + shrunk / (E + 1)` with `E = exp(2 d m · θ + 2 d b)`,
    `level = 1 / tanh d` and `shrunk = −2 / tanh d`. -/
theorem shaped_side (d m b θ : ℝ) :
    Real.tanh (d * (m * θ + b)) / Real.tanh d
      = 1 / Real.tanh d + (-2 / Real.tanh d) / (Real.exp (2 * d * m * θ + 2 * d * b) + 1) := by
  have hE : 0 < Real.exp (2 * d * m * θ + 2 * d * b) + 1 := by positivity
  rw [tanh_by_exp (d * (m * θ + b))]
  have he : 2 * (d * (m * θ + b)) = 2 * d * m * θ + 2 * d * b := by ring
  rw [he]
  rcases eq_or_ne (Real.tanh d) 0 with ht | ht
  · simp [ht]
  · field_simp
    ring

/-- The curved saw less its mean: `norm (1 − e^{−kθ}) − 1 − mean = level + grown · E` with
    `E = exp(−k θ)`, `level = norm − 1 − mean` and `grown = −norm`. -/
theorem curved_form (norm mean k θ : ℝ) :
    norm * (1 - Real.exp (-k * θ)) - 1 - mean = (norm - 1 - mean) + (-norm) * Real.exp (-k * θ) := by
  ring

/-! ## 4. The exponential -/

/-- `e^x` is the eighth power of `e^{x/8}`: three squarings. -/
theorem exp_by_squaring (x : ℝ) : Real.exp x = (((Real.exp (x / 8)) ^ 2) ^ 2) ^ 2 := by
  rw [← pow_mul, ← pow_mul, ← Real.exp_natCast_mul]
  congr 1
  push_cast
  ring

/-- What the series of `e^r` to the 13th power leaves, for `|r| ≤ ½`, which is `|x| ≤ 4` before
    the division by 8: less than `10⁻¹⁵`. -/
theorem exp_series_rest (r : ℝ) (hr : |r| ≤ 1 / 2) :
    |Real.exp r - ∑ m ∈ range 14, r ^ m / (m.factorial : ℝ)| ≤ 1 / 10 ^ 15 := by
  have h1 : |r| ≤ 1 := by linarith
  have hb := Real.exp_bound h1 (n := 14) (by norm_num)
  have hp : |r| ^ 14 ≤ (1 / 2 : ℝ) ^ 14 := pow_le_pow_left₀ (abs_nonneg r) hr 14
  have hc : (0 : ℝ) ≤ ((Nat.succ 14 : ℕ) : ℝ) / ((Nat.factorial 14 : ℝ) * (14 : ℕ)) := by positivity
  have hm := mul_le_mul_of_nonneg_right hp hc
  refine hb.trans (hm.trans ?_)
  norm_num [Nat.factorial]

/-! ## 5. The drift's factor -/

/-- `2^{cents/1200} = exp(cents · ln 2 / 1200)`. -/
theorem drift_ratio (cents : ℝ) :
    (2 : ℝ) ^ (cents / 1200) = Real.exp (cents * (Real.log 2 / 1200)) := by
  rw [Real.rpow_def_of_pos (by norm_num : (0 : ℝ) < 2)]
  congr 1
  ring

/-- What the series to the 8th power leaves for an exponent of `3/50` at most, which is a drift
    of 100 cents and more: less than `10⁻¹⁶`. -/
theorem drift_series_rest (x : ℝ) (hx : |x| ≤ 3 / 50) :
    |Real.exp x - ∑ m ∈ range 9, x ^ m / (m.factorial : ℝ)| ≤ 1 / 10 ^ 16 := by
  have h1 : |x| ≤ 1 := by linarith
  have hb := Real.exp_bound h1 (n := 9) (by norm_num)
  have hp : |x| ^ 9 ≤ (3 / 50 : ℝ) ^ 9 := pow_le_pow_left₀ (abs_nonneg x) hx 9
  have hc : (0 : ℝ) ≤ ((Nat.succ 9 : ℕ) : ℝ) / ((Nat.factorial 9 : ℝ) * (9 : ℕ)) := by positivity
  have hm := mul_le_mul_of_nonneg_right hp hc
  refine hb.trans (hm.trans ?_)
  norm_num [Nat.factorial]

/-- 100 cents are inside that: `100 · ln 2 / 1200 ≤ 3/50`. -/
theorem hundred_cents : 100 * (Real.log 2 / 1200) ≤ 3 / 50 := by
  have h := Real.log_two_lt_d9
  linarith

/-! ## 6. Stretches -/

/-- A side on which the exponent changes by `a` is cut into `⌈a / swing⌉` equal stretches (one at
    least); if the exponent is linear in time, it changes by `swing` at most on each. -/
theorem stretch_swing (a swing : ℝ) (hs : 0 < swing) :
    a / (max 1 ⌈a / swing⌉₊ : ℕ) ≤ swing := by
  have hn : (0 : ℝ) < ((max 1 ⌈a / swing⌉₊ : ℕ) : ℝ) := by
    exact_mod_cast lt_of_lt_of_le Nat.zero_lt_one (le_max_left _ _)
  rw [div_le_iff₀ hn]
  have h1 : a / swing ≤ (⌈a / swing⌉₊ : ℝ) := Nat.le_ceil _
  have h2 : (⌈a / swing⌉₊ : ℝ) ≤ ((max 1 ⌈a / swing⌉₊ : ℕ) : ℝ) := by
    exact_mod_cast le_max_right _ _
  have h3 : a ≤ swing * (⌈a / swing⌉₊ : ℝ) := by
    have := (div_le_iff₀ hs).mp h1
    linarith
  nlinarith

end CbSpmp.BankAnalog
