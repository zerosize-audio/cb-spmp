/-
  The formulas of the analog core, the control laws and the low-latency output chain
  (`src/analog.rs`, `src/control.rs`, `src/lowlat.rs`), machine-checked with Mathlib.

  1. Reset time: the pitch of a core with a finite flyback, and what the first-order trim leaves.
  2. Threshold jitter: the rate compensation that keeps the mean period.
  3. Thru-zero mismatch: the smooth law of a network against the sharp law of a core.
  4. The curved ramp's mean, the shaper's harmonic recurrence, the bound on drift.
  5. Exponential FM raises the mean frequency; the tracker's estimate stays inside its inputs.
  6. The gain budget's step is the exact solution of its leak, and its scale is a fraction.
  7. Minimum phase: reflecting a zero keeps the amplitude on the unit circle; the radius
     weighting moves zeros by a factor; one extrapolation step removes one order.

  The theorems are about real numbers. Rounding, the windowed-sinc input (`src/input.rs`) and the
  filters' responses are covered by `tests/analog.rs`, not here.
-/
import Mathlib.Analysis.SpecialFunctions.Trigonometric.Basic
import Mathlib.Analysis.SpecialFunctions.Exp
import Mathlib.Analysis.SpecialFunctions.ExpDeriv
import Mathlib.Analysis.SpecialFunctions.Sqrt
import Mathlib.Analysis.Calculus.Deriv.Basic
import Mathlib.Algebra.BigOperators.Field
import Mathlib.Algebra.Order.BigOperators.Ring.Finset
import Mathlib.Algebra.Polynomial.Eval.Defs
import Mathlib.Tactic.LinearCombination
import Mathlib.Tactic.FieldSimp
import Mathlib.Tactic.Linarith
import Mathlib.Tactic.Positivity

open Finset

namespace CbSpmp.Analog

/-! ## 1. Reset time (`AnalogCore`, `analog::flattened`, the trim of `render_ab`) -/

/-- A core driven at `f` ramps for `1/f` and flies back for `τ`: it runs at `f/(1 + fτ)`. -/
theorem reset_pitch (f τ : ℝ) (hf : 0 < f) (hτ : 0 ≤ τ) : 1 / (1 / f + τ) = f / (1 + f * τ) := by
  have h : 1 + f * τ ≠ 0 := by positivity
  field_simp

/-- Driving the core at `f(1 + fτ)` instead of `f` leaves it flat by exactly
    `f·(fτ)²/(1 + fτ + (fτ)²)`: the trim removes the first order in `fτ`. -/
theorem trim_residual (f τ : ℝ) (hf : 0 < f) (hτ : 0 ≤ τ) :
    f * (1 + f * τ) / (1 + f * (1 + f * τ) * τ) - f
      = -(f * (f * τ) ^ 2 / (1 + f * τ + (f * τ) ^ 2)) := by
  have h1 : 1 + f * (1 + f * τ) * τ ≠ 0 := by positivity
  have h2 : 1 + f * τ + (f * τ) ^ 2 ≠ 0 := by positivity
  field_simp
  ring

/-- The untrimmed core is always flat, and the trimmed core is flat by less. -/
theorem trim_improves (f τ : ℝ) (hf : 0 < f) (hτ : 0 < τ) :
    f * (f * τ) ^ 2 / (1 + f * τ + (f * τ) ^ 2) < f - f / (1 + f * τ) := by
  have hx : 0 < f * τ := mul_pos hf hτ
  have h1 : (0 : ℝ) < 1 + f * τ := by positivity
  have h2 : (0 : ℝ) < 1 + f * τ + (f * τ) ^ 2 := by positivity
  have e : f - f / (1 + f * τ) = f * (f * τ) / (1 + f * τ) := by field_simp; ring
  rw [e, div_lt_div_iff₀ h2 h1]
  have : 0 < f * (f * τ) := mul_pos hf hx
  nlinarith [mul_pos this hx, mul_pos (mul_pos this hx) hx, mul_pos this h1]

/-! ## 2. Threshold jitter (`AnalogCore::tick`) -/

/-- The comparator trips at `1 − σ(1 + r)` and the ramp runs at `(1 − σ)f`. Over any cycles whose
    `r` sum to zero the mean period is `1/f`: jitter does not move the pitch. -/
theorem jitter_keeps_mean_period {ι : Type*} (s : Finset ι) (hs : s.Nonempty) (r : ι → ℝ)
    (σ f : ℝ) (hσ : σ ≠ 1) (hf : f ≠ 0) (hr : ∑ i ∈ s, r i = 0) :
    (∑ i ∈ s, (1 - σ * (1 + r i)) / ((1 - σ) * f)) / (s.card : ℝ) = 1 / f := by
  have hc : (s.card : ℝ) ≠ 0 := by exact_mod_cast (Finset.card_pos.mpr hs).ne'
  have h1 : (1 : ℝ) - σ ≠ 0 := sub_ne_zero.mpr (Ne.symm hσ)
  have e : ∑ i ∈ s, (1 - σ * (1 + r i)) / ((1 - σ) * f)
      = ((s.card : ℝ) * (1 - σ) - σ * ∑ i ∈ s, r i) / ((1 - σ) * f) := by
    rw [← Finset.sum_div]
    congr 1
    have : ∀ i ∈ s, 1 - σ * (1 + r i) = (1 - σ) - σ * r i := fun i _ => by ring
    rw [Finset.sum_congr rfl this, Finset.sum_sub_distrib, ← Finset.mul_sum]
    simp
    ring
  rw [e, hr]
  field_simp
  ring

/-! ## 3. Thru-zero mismatch (`AnalogCore`, `analog::tz_mismatch`) -/

/-- The sharp law of a core, `(1 + a)f` forward and `(1 − a)f` in reverse, is `f + a|f|`. -/
theorem mismatch_sharp (f a : ℝ) :
    f + a * |f| = if 0 ≤ f then (1 + a) * f else (1 - a) * f := by
  split_ifs with h
  · rw [abs_of_nonneg h]; ring
  · rw [abs_of_neg (not_le.mp h)]; ring

/-- An excursion of `d` forward and back leaves the core `2ad` ahead. -/
theorem mismatch_excursion (a d : ℝ) : (1 + a) * d - (1 - a) * d = 2 * a * d := by ring

/-- The smooth law of a network, `f + a√(f² + ε²)`, is within `|a|ε` of the sharp one. -/
theorem mismatch_smooth_close (f a ε : ℝ) (hε : 0 ≤ ε) :
    |(f + a * Real.sqrt (f ^ 2 + ε ^ 2)) - (f + a * |f|)| ≤ |a| * ε := by
  have lo : |f| ≤ Real.sqrt (f ^ 2 + ε ^ 2) := by
    apply Real.le_sqrt_of_sq_le
    rw [sq_abs]; nlinarith [sq_nonneg ε]
  have hi : Real.sqrt (f ^ 2 + ε ^ 2) ≤ |f| + ε := by
    apply Real.sqrt_le_iff.mpr
    refine ⟨by positivity, ?_⟩
    have : (|f| + ε) ^ 2 = f ^ 2 + 2 * |f| * ε + ε ^ 2 := by
      rw [add_sq, sq_abs]
    rw [this]
    nlinarith [mul_nonneg (abs_nonneg f) hε]
  have e : (f + a * Real.sqrt (f ^ 2 + ε ^ 2)) - (f + a * |f|)
      = a * (Real.sqrt (f ^ 2 + ε ^ 2) - |f|) := by ring
  rw [e, abs_mul]
  apply mul_le_mul_of_nonneg_left _ (abs_nonneg a)
  rw [abs_of_nonneg (sub_nonneg.mpr lo)]
  linarith

/-- With `|a| < 1` the smooth law is strictly increasing in `f`: the rounded corner adds no
    turning point to a network's rate. -/
theorem mismatch_smooth_mono (a ε : ℝ) (ha : |a| < 1) (hε : 0 < ε) :
    StrictMono (fun f : ℝ => f + a * Real.sqrt (f ^ 2 + ε ^ 2)) := by
  intro x y hxy
  simp only
  set sx := Real.sqrt (x ^ 2 + ε ^ 2)
  set sy := Real.sqrt (y ^ 2 + ε ^ 2)
  have hsx : 0 < sx := Real.sqrt_pos.mpr (by positivity)
  have hsy : 0 < sy := Real.sqrt_pos.mpr (by positivity)
  have ex : sx ^ 2 = x ^ 2 + ε ^ 2 := Real.sq_sqrt (by positivity)
  have ey : sy ^ 2 = y ^ 2 + ε ^ 2 := Real.sq_sqrt (by positivity)
  have ax : |x| < sx := by
    by_contra h
    have h := not_lt.mp h
    nlinarith [sq_abs x, sq_pos_of_pos hε, mul_nonneg (sub_nonneg.mpr h) (add_nonneg (abs_nonneg x) hsx.le)]
  have ay : |y| < sy := by
    by_contra h
    have h := not_lt.mp h
    nlinarith [sq_abs y, sq_pos_of_pos hε, mul_nonneg (sub_nonneg.mpr h) (add_nonneg (abs_nonneg y) hsy.le)]
  -- |sy − sx| < y − x
  have key : |sy - sx| < y - x := by
    have hsum : 0 < sy + sx := by positivity
    have hyx : 0 < y - x := sub_pos.mpr hxy
    have e : (sy - sx) * (sy + sx) = (y - x) * (y + x) := by nlinarith
    have b : |y + x| < sy + sx := by
      calc |y + x| ≤ |y| + |x| := abs_add_le y x
        _ < sy + sx := by linarith
    have m : |sy - sx| * (sy + sx) = (y - x) * |y + x| := by
      have := congrArg abs e
      rw [abs_mul, abs_mul, abs_of_pos hsum, abs_of_pos hyx] at this
      exact this
    by_contra hcon
    have hcon := not_lt.mp hcon
    nlinarith [mul_le_mul_of_nonneg_right hcon hsum.le, mul_lt_mul_of_pos_left b hyx]
  have : |a * (sy - sx)| < y - x := by
    rw [abs_mul]
    calc |a| * |sy - sx| ≤ 1 * |sy - sx| := mul_le_mul_of_nonneg_right ha.le (abs_nonneg _)
      _ < y - x := by simpa using key
  have := (abs_lt.mp this).1
  nlinarith

/-! ## 4. Waveforms and drift -/

/-- An antiderivative of the curved ramp `2(1 − e^{−kθ})/(1 − e^{−k}) − 1`. -/
noncomputable def curvedPrim (k θ : ℝ) : ℝ :=
  2 / (1 - Real.exp (-k)) * (θ + Real.exp (-k * θ) / k) - θ

theorem curvedPrim_deriv (k θ : ℝ) (hk : k ≠ 0) :
    HasDerivAt (curvedPrim k) (2 / (1 - Real.exp (-k)) * (1 - Real.exp (-k * θ)) - 1) θ := by
  have h1 : HasDerivAt (fun θ : ℝ => -k * θ) (-k) θ := by
    simpa using (hasDerivAt_id' θ).const_mul (-k)
  have h2 : HasDerivAt (fun θ : ℝ => Real.exp (-k * θ) / k) (Real.exp (-k * θ) * -k / k) θ :=
    h1.exp.div_const k
  have h3 := (((hasDerivAt_id' θ).add h2).const_mul (2 / (1 - Real.exp (-k)))).sub (hasDerivAt_id' θ)
  have e : Real.exp (-k * θ) * -k / k = -Real.exp (-k * θ) := by field_simp
  have hf : curvedPrim k = fun θ => 2 / (1 - Real.exp (-k)) * (θ + Real.exp (-k * θ) / k) - θ := rfl
  rw [hf]
  refine h3.congr_deriv ?_
  rw [e]; ring

/-- The mean of the curved ramp over a cycle, which `CoreWave::CurvedSaw` subtracts:
    `2/e · (1 − e/k) − 1` with `e = 1 − e^{−k}`. -/
theorem curved_mean (k : ℝ) (hk : k ≠ 0) :
    curvedPrim k 1 - curvedPrim k 0
      = 2 / (1 - Real.exp (-k)) * (1 - (1 - Real.exp (-k)) / k) - 1 := by
  simp only [curvedPrim, mul_one, mul_zero, Real.exp_zero]
  field_simp
  ring

/-- `ShaperSeries::eval`: odd harmonics two at a time, from `sin x` and `cos 2x`. -/
theorem odd_harmonic_step (y x : ℝ) :
    Real.sin (y + 2 * x) = 2 * Real.cos (2 * x) * Real.sin y - Real.sin (y - 2 * x) := by
  rw [Real.sin_add, Real.sin_sub]; ring

/-- A sum of sines, like `Drift`, stays within the sum of its amplitudes. -/
theorem drift_bounded {ι : Type*} (s : Finset ι) (A w p : ι → ℝ) (t : ℝ) :
    |∑ i ∈ s, A i * Real.sin (w i * t + p i)| ≤ ∑ i ∈ s, |A i| := by
  refine (Finset.abs_sum_le_sum_abs _ _).trans (Finset.sum_le_sum fun i _ => ?_)
  rw [abs_mul]
  calc |A i| * |Real.sin (w i * t + p i)| ≤ |A i| * 1 :=
        mul_le_mul_of_nonneg_left (Real.abs_sin_le_one _) (abs_nonneg _)
    _ = |A i| := mul_one _

/-- A sub-octave flip-flop clocked by the core's resets: two resets give back its state. -/
theorem flip_flop_period (n : ℕ) : (-1 : ℝ) ^ (n + 2) = (-1) ^ n := by
  rw [pow_add]; norm_num

/-! ## 5. Exponential FM (`control::expo_centre_gain`, `control::CentreTracker`) -/

/-- Exponential FM by a zero-mean modulator raises the mean frequency: the mean of `e^{k·m}` is
    at least 1, at any index `k`. -/
theorem expo_fm_goes_sharp {ι : Type*} (s : Finset ι) (hs : s.Nonempty) (m : ι → ℝ) (k : ℝ)
    (hm : ∑ i ∈ s, m i = 0) : 1 ≤ (∑ i ∈ s, Real.exp (k * m i)) / (s.card : ℝ) := by
  have hc : (0 : ℝ) < s.card := by exact_mod_cast Finset.card_pos.mpr hs
  rw [le_div_iff₀ hc, one_mul]
  have h : ∑ i ∈ s, (k * m i + 1) ≤ ∑ i ∈ s, Real.exp (k * m i) :=
    Finset.sum_le_sum fun i _ => Real.add_one_le_exp _
  have e : ∑ i ∈ s, (k * m i + 1) = (s.card : ℝ) := by
    rw [Finset.sum_add_distrib, ← Finset.mul_sum, hm]; simp
  linarith

/-- Scaling the base frequency by the reciprocal of that mean puts the mean frequency back. -/
theorem centre_restored (f₀ mean : ℝ) (h : mean ≠ 0) : f₀ * (1 / mean) * mean = f₀ := by
  field_simp

/-- One step of the tracker, `mean + a(x − mean)` with `0 ≤ a ≤ 1`, lies between the old
    estimate and the input. -/
theorem tracker_between (mean x a lo hi : ℝ) (ha0 : 0 ≤ a) (ha1 : a ≤ 1)
    (hm : lo ≤ mean ∧ mean ≤ hi) (hx : lo ≤ x ∧ x ≤ hi) :
    lo ≤ mean + a * (x - mean) ∧ mean + a * (x - mean) ≤ hi := by
  constructor
  · nlinarith [mul_nonneg ha0 (sub_nonneg.mpr hx.1), mul_nonneg (sub_nonneg.mpr ha1) (sub_nonneg.mpr hm.1)]
  · nlinarith [mul_nonneg ha0 (sub_nonneg.mpr hx.2), mul_nonneg (sub_nonneg.mpr ha1) (sub_nonneg.mpr hm.2)]

/-- A phase-modulation input adds to the phase polynomial coefficient by coefficient
    (`control::add_pm`). -/
theorem pm_adds {n : ℕ} (c p : Fin n → ℝ) (u : ℝ) :
    ∑ i, (c i + p i) * u ^ (i : ℕ) = ∑ i, c i * u ^ (i : ℕ) + ∑ i, p i * u ^ (i : ℕ) := by
  rw [← Finset.sum_add_distrib]
  exact Finset.sum_congr rfl fun i _ => by ring

/-! ## 6. The gain budget (`control::GainBudget`) -/

/-- `GainBudget::advance` is the exact solution of `G' = 2πγ − G/T` for a constant `γ`:
    with `target = 2πγT`, `G(t) = target + (G₀ − target)e^{−t/T}`. -/
theorem budget_step_exact (G₀ target T t : ℝ) (hT : T ≠ 0) :
    HasDerivAt (fun t => target + (G₀ - target) * Real.exp (-t / T))
      (target / T - (target + (G₀ - target) * Real.exp (-t / T)) / T) t := by
  have h1 : HasDerivAt (fun t : ℝ => -t / T) (-1 / T) t := by
    simpa using ((hasDerivAt_id t).neg).div_const T
  have h2 := ((h1.exp).const_mul (G₀ - target)).const_add target
  convert h2 using 1
  field_simp
  ring

/-- The step moves `G` towards its target and never past it. -/
theorem budget_step_between (G₀ target T t : ℝ) (hT : 0 < T) (ht : 0 ≤ t) :
    |target + (G₀ - target) * Real.exp (-t / T) - target| ≤ |G₀ - target| := by
  have h0 : 0 < Real.exp (-t / T) := Real.exp_pos _
  have h1 : Real.exp (-t / T) ≤ 1 := by
    apply Real.exp_le_one_iff.mpr
    have : 0 ≤ t / T := div_nonneg ht hT.le
    rw [neg_div]; linarith
  rw [add_sub_cancel_left, abs_mul, abs_of_pos h0]
  nlinarith [abs_nonneg (G₀ - target)]

/-- `GainBudget::scale` is a fraction: it can only reduce the requested gain. -/
theorem budget_scale_fraction (x : ℝ) : 0 ≤ max (1 - x ^ 2) 0 ∧ max (1 - x ^ 2) 0 ≤ 1 := by
  refine ⟨le_max_right _ _, max_le ?_ zero_le_one⟩
  nlinarith [sq_nonneg x]

/-- The clamp at the end of `advance` keeps `|G| ≤ G_max`. -/
theorem budget_clamped (g gmax : ℝ) (h : 0 ≤ gmax) : |max (-gmax) (min g gmax)| ≤ gmax := by
  rw [abs_le]
  exact ⟨le_max_left _ _, max_le (by linarith) (min_le_right _ _)⟩

/-! ## 7. Minimum phase (`lowlat::minimum_phase`) -/

/-- Reflecting a zero `ρ = a + ib` into `1/ρ̄` keeps the amplitude on the unit circle, up to
    the constant `|ρ|`: for `z = x + iy` with `|z| = 1`, `|z − ρ|² = |ρ̄z − 1|²`, and
    `|ρ̄z − 1| = |ρ|·|z − 1/ρ̄|`. This is why the minimum-phase halfband has the amplitude
    response of the linear-phase one. -/
theorem reflect_keeps_amplitude (x y a b : ℝ) (hz : x ^ 2 + y ^ 2 = 1) :
    (x - a) ^ 2 + (y - b) ^ 2 = (a * x + b * y - 1) ^ 2 + (a * y - b * x) ^ 2 := by
  linear_combination (-(a ^ 2 + b ^ 2) + 1) * hz

/-- Weighting the taps by `rⁿ` scales every zero by `1/r`: `Σ hₙ rⁿ zⁿ = H(rz)`. -/
theorem weight_scales_zeros {n : ℕ} (h : Fin n → ℝ) (r z : ℝ) :
    ∑ i, (h i * r ^ (i : ℕ)) * z ^ (i : ℕ) = ∑ i, h i * (r * z) ^ (i : ℕ) :=
  Finset.sum_congr rfl fun i _ => by rw [mul_pow]; ring

/-- So a zero at `ρ` outside the circle (weighted: `ρr`) comes back, after reflection and the
    removal of the weight, at `1/(ρr²)` where the exact construction puts it at `1/ρ`: off by
    `(1 − r²)/(ρr²)`, which vanishes as `r → 1`. -/
theorem weighted_reflection (ρ r : ℝ) (hρ : ρ ≠ 0) (hr : r ≠ 0) :
    (ρ * r)⁻¹ / r - 1 / ρ = (1 - r ^ 2) / (ρ * r ^ 2) := by
  field_simp

/-- One step of the extrapolation to `r = 1`: from two values of `t(ε) = c₀ + c·εʲ`, at `ε` and
    `ε/2`, it returns `c₀`. -/
theorem extrapolation_step (c₀ c ε : ℝ) (j : ℕ) (hj : 1 ≤ j) :
    let x := c₀ + c * (ε / 2) ^ j
    let y := c₀ + c * ε ^ j
    x + (x - y) / ((2 : ℝ) ^ j - 1) = c₀ := by
  intro x y
  have h2 : (1 : ℝ) < 2 ^ j := one_lt_pow₀ (by norm_num) (by omega)
  have h : (2 : ℝ) ^ j - 1 ≠ 0 := by linarith
  have h2' : (2 : ℝ) ^ j ≠ 0 := by positivity
  simp only [x, y, div_pow]
  field_simp
  ring

end CbSpmp.Analog
