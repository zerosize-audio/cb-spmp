/-
  The formulas of the four-voice engine (`src/bank/`), machine-checked with Mathlib. The theorems hold for every
  setting: any phase polynomial, any number of events, any place and length of a piece.

  1. Legendre polynomials: slopes, integrals, two steps at a time, and |P_d| ≤ 1.
  2. The moments of a step and of a change of shape at an event.
  3. Waveforms as polynomials with changes at the integers that a phase passes.
  4. Where the search for a crossing lands.
  5. The symmetries that halve the filter's and the solver's work.
  6. How little the 18-point Gauss rule leaves out of a sine and of a quotient, and into how many parts to cut.
  7. The matrix from a piece to its tick.
  8. When the solver stops.

  Integrals appear as differences of antiderivatives (`IsIntegral`) or as linear functionals with the property that
  is used, so this file needs no measure theory. The theorems are about real numbers: rounding is covered by the
  tests against 40-digit arithmetic (`tests/truth.rs`).
-/
import Mathlib.Analysis.SpecialFunctions.Trigonometric.Chebyshev.Basic
import Mathlib.Analysis.Calculus.Deriv.Polynomial
import Mathlib.Analysis.Calculus.Deriv.MeanValue
import Mathlib.Analysis.SpecialFunctions.Exponential
import Mathlib.Tactic.LinearCombination
import Mathlib.Algebra.BigOperators.Fin
import Mathlib.Analysis.Calculus.MeanValue
import Mathlib.Tactic.Linarith
import Mathlib.Topology.Order.IntermediateValue
import Mathlib.Analysis.Real.Pi.Bounds
import Mathlib.Analysis.Complex.Trigonometric
import Mathlib.Analysis.SpecialFunctions.Log.Basic
import Mathlib.Topology.Algebra.Polynomial
import Mathlib.Analysis.Complex.ExponentialBounds
import Mathlib.Topology.Algebra.InfiniteSum.NatInt

open Polynomial

namespace CbSpmp.Bank

/-! ## 1. Legendre polynomials -/

/-- The Legendre polynomials by the three-term recurrence that the engine uses. -/
noncomputable def P : ℕ → ℝ[X]
  | 0 => 1
  | 1 => X
  | n + 2 => C ((2 * n + 3 : ℝ) / (n + 2)) * X * P (n + 1) - C ((n + 1 : ℝ) / (n + 2)) * P n

lemma P_step (n : ℕ) :
    ((n : ℝ[X]) + 2) * P (n + 2) = (2 * (n : ℝ[X]) + 3) * X * P (n + 1) - ((n : ℝ[X]) + 1) * P n := by
  have h : ((n : ℝ) + 2) ≠ 0 := by positivity
  have two : (C 2 : ℝ[X]) = 2 := rfl
  have three : (C 3 : ℝ[X]) = 3 := rfl
  have e : ((n : ℝ[X]) + 2) = C ((n : ℝ) + 2) := by simp [two]
  have a : C ((n : ℝ) + 2) * C ((2 * n + 3 : ℝ) / (n + 2)) = (2 * (n : ℝ[X]) + 3) := by
    rw [← C_mul, mul_div_cancel₀ _ h]; simp [two, three]
  have b : C ((n : ℝ) + 2) * C ((n + 1 : ℝ) / (n + 2)) = ((n : ℝ[X]) + 1) := by
    rw [← C_mul, mul_div_cancel₀ _ h]; simp
  rw [P, e, mul_sub, ← mul_assoc, ← mul_assoc, ← mul_assoc, a, b]

lemma P_one (n : ℕ) : (P n).eval 1 = 1 := by
  induction n using Nat.strong_induction_on with
  | _ n ih =>
    match n with
    | 0 => simp [P]
    | 1 => simp [P]
    | n + 2 =>
      have h : ((n : ℝ) + 2) ≠ 0 := by positivity
      simp only [P, eval_sub, eval_mul, eval_C, eval_X, ih (n + 1) (by omega), ih n (by omega)]
      field_simp; ring

/-- Two relations between neighbours and their slopes. -/
lemma P_slopes (n : ℕ) :
    derivative (P (n + 1)) = X * derivative (P n) + ((n : ℝ[X]) + 1) * P n ∧
    X * derivative (P (n + 1)) = derivative (P n) + ((n : ℝ[X]) + 1) * P (n + 1) := by
  induction n with
  | zero => simp [P]
  | succ n ih =>
    obtain ⟨h1, h2⟩ := ih
    have r := P_step n
    have d := congrArg derivative r
    simp only [derivative_mul, derivative_sub, derivative_add, derivative_natCast, derivative_ofNat,
      derivative_X, derivative_one, zero_mul, mul_zero, zero_add, add_zero, mul_one] at d
    have hn : ((n : ℝ[X]) + 2) ≠ 0 := by
      have : ((n : ℝ[X]) + 2) = C ((n : ℝ) + 2) := by simp [show (C 2 : ℝ[X]) = 2 from rfl]
      rw [this]; exact C_ne_zero.mpr (by positivity)
    push_cast
    have f : derivative (P (n + 1 + 1)) = X * derivative (P (n + 1)) + ((n : ℝ[X]) + 1 + 1) * P (n + 1) := by
      apply mul_left_cancel₀ hn
      linear_combination d + ((n : ℝ[X]) + 1) * h2
    exact ⟨f, by linear_combination X * f + X * h2 - h1 - r⟩

/-- `∫ P_{n+1}` is the difference of its neighbours. -/
lemma P_gap (n : ℕ) : derivative (P (n + 2)) - derivative (P n) = (2 * (n : ℝ[X]) + 3) * P (n + 1) := by
  obtain ⟨_, h2⟩ := P_slopes n
  obtain ⟨h1, _⟩ := P_slopes (n + 1)
  push_cast at h1
  linear_combination h1 + h2

/-! ## 2. Steps and changes (`add_step`, `add_change` in `project.rs`) -/

/-- `P_{d−1}`, with `P_{−1} = 1`. -/
noncomputable def Below : ℕ → ℝ[X]
  | 0 => 1
  | d + 1 => P d

/-- What is left of the integral of `P_d(2t − 1)` from `t` to 1. -/
noncomputable def rest (d : ℕ) (t : ℝ) : ℝ :=
  ((Below d).eval (2 * t - 1) - (P (d + 1)).eval (2 * t - 1)) / (2 * (2 * d + 1))

lemma rest_one (d : ℕ) : rest d 1 = 0 := by
  have h : (2 * (1 : ℝ) - 1) = 1 := by norm_num
  unfold rest
  rw [h, P_one]
  cases d <;> simp [Below, P_one]

lemma hasDerivAt_eval_line (p : ℝ[X]) (t : ℝ) :
    HasDerivAt (fun t => p.eval (2 * t - 1)) (2 * (derivative p).eval (2 * t - 1)) t := by
  have h : HasDerivAt (fun t : ℝ => 2 * t - 1) 2 t := by
    simpa using ((hasDerivAt_id t).const_mul 2).sub_const 1
  have := (p.hasDerivAt (2 * t - 1)).comp t h
  rw [mul_comm]; exact this

lemma rest_slope (d : ℕ) (t : ℝ) : HasDerivAt (rest d) (-(P d).eval (2 * t - 1)) t := by
  have h := ((hasDerivAt_eval_line (Below d) t).fun_sub (hasDerivAt_eval_line (P (d + 1)) t)).div_const
    (2 * (2 * (d : ℝ) + 1))
  refine HasDerivAt.congr_deriv (f := rest d) h ?_
  have hd : (2 * (2 * (d : ℝ) + 1)) ≠ 0 := by positivity
  symm
  rw [eq_div_iff hd]
  cases d with
  | zero => simp [Below, P]
  | succ n =>
    have g := congrArg (eval (2 * t - 1)) (P_gap n)
    simp only [eval_sub, eval_mul, eval_add, eval_natCast, eval_ofNat] at g
    simp only [Below]
    push_cast
    linear_combination 2 * g

/-- `m = ∫_s^1 f`, said with an antiderivative. -/
def IsIntegral (s : ℝ) (f : ℝ → ℝ) (m : ℝ) : Prop :=
  ∃ G : ℝ → ℝ, (∀ t, HasDerivAt G (f t) t) ∧ m = G 1 - G s

/-- **A step.** The moments of a unit step at `s`, held to the end of the piece (`add_step`). -/
theorem step_moments (d : ℕ) (s : ℝ) : IsIntegral s (fun t => (P d).eval (2 * t - 1)) (rest d s) := by
  refine ⟨fun t => -rest d t, fun t => ?_, by simp [rest_one]⟩
  simpa using (rest_slope d t).fun_neg

/-- **A change of shape.** Moments with one more power of the time since the event come from those of the
neighbouring degrees (`add_change`). -/
theorem change_moments (d k : ℕ) (s a b : ℝ)
    (ha : IsIntegral s (fun t => (Below d).eval (2 * t - 1) * (t - s) ^ k) a)
    (hb : IsIntegral s (fun t => (P (d + 1)).eval (2 * t - 1) * (t - s) ^ k) b) :
    IsIntegral s (fun t => (P d).eval (2 * t - 1) * (t - s) ^ (k + 1))
      ((k + 1) * (a - b) / (2 * (2 * d + 1))) := by
  obtain ⟨A, hA, rfl⟩ := ha
  obtain ⟨B, hB, rfl⟩ := hb
  have hd : (2 * (2 * (d : ℝ) + 1)) ≠ 0 := by positivity
  refine ⟨fun t => (k + 1) * (A t - B t) / (2 * (2 * d + 1)) - (t - s) ^ (k + 1) * rest d t,
    fun t => ?_, ?_⟩
  · have p : HasDerivAt (fun t : ℝ => (t - s) ^ (k + 1)) (((k : ℝ) + 1) * (t - s) ^ k) t := by
      have := ((hasDerivAt_id' t).sub_const s).fun_pow (k + 1)
      simpa using this
    have h := ((((hA t).fun_sub (hB t)).const_mul ((k : ℝ) + 1)).div_const (2 * (2 * (d : ℝ) + 1))).fun_sub
      (p.fun_mul (rest_slope d t))
    refine h.congr_deriv ?_
    simp only [rest]
    field_simp
    ring
  · simp [rest_one]; ring

/-- Two degrees at a time (`legendre` in `project.rs`): the coefficients of `TWO_STEPS`. -/
theorem P_two_steps (n : ℕ) (x : ℝ) :
    (P (n + 4)).eval x =
      ((2 * n + 7) * (2 * n + 5) / ((n + 4) * (n + 3)) * x ^ 2
        - (2 * n + 7) * (2 * n + 5) / ((n + 4) * (n + 3)) *
          ((n + 3) / (2 * n + 5) * ((n + 3) / (2 * n + 7)) + (n + 2) / (2 * n + 5) * ((n + 2) / (2 * n + 3))))
        * (P (n + 2)).eval x
      - (2 * n + 7) * (2 * n + 5) / ((n + 4) * (n + 3)) *
          ((n + 2) / (2 * n + 5)) * ((n + 1) / (2 * n + 3)) * (P n).eval x := by
  have r0 := congrArg (eval x) (P_step n)
  have r1 := congrArg (eval x) (P_step (n + 1))
  have r2 := congrArg (eval x) (P_step (n + 2))
  simp only [eval_sub, eval_mul, eval_add, eval_natCast, eval_ofNat, eval_X, eval_one] at r0 r1 r2
  push_cast at r1 r2
  have h1 : ((n : ℝ) + 4) ≠ 0 := by positivity
  have h2 : ((n : ℝ) + 3) ≠ 0 := by positivity
  have h3 : (2 * (n : ℝ) + 5) ≠ 0 := by positivity
  have h4 : (2 * (n : ℝ) + 3) ≠ 0 := by positivity
  have h5 : (2 * (n : ℝ) + 7) ≠ 0 := by positivity
  have key : (P (n + 4)).eval x = ((2 * n + 7) * (2 * n + 5) * (2 * n + 3) * x ^ 2 * (P (n + 2)).eval x
      - (2 * n + 7) * (n + 2) * ((n + 2) * (P (n + 2)).eval x + (n + 1) * (P n).eval x)
      - (n + 3) ^ 2 * (2 * n + 3) * (P (n + 2)).eval x) / ((n + 4) * (n + 3) * (2 * n + 3)) := by
    rw [eq_div_iff (by positivity)]
    linear_combination (n + 3) * (2 * n + 3) * r2 + (2 * n + 7) * (2 * n + 3) * x * r1 + (2 * n + 7) * (n + 2) * r0
  rw [key]
  field_simp
  ring

lemma P_neg (n : ℕ) (x : ℝ) : (P n).eval (-x) = (-1) ^ n * (P n).eval x := by
  induction n using Nat.strong_induction_on with
  | _ n ih =>
    match n with
    | 0 => simp [P]
    | 1 => simp [P]
    | n + 2 =>
      simp only [P, eval_sub, eval_mul, eval_C, eval_X, ih (n + 1) (by omega), ih n (by omega)]
      ring

/-- Legendre's equation. -/
lemma P_equation (n : ℕ) :
    (1 - X ^ 2) * derivative (derivative (P n)) = 2 * X * derivative (P n) - (n : ℝ[X]) * ((n : ℝ[X]) + 1) * P n := by
  cases n with
  | zero => simp [P]
  | succ n =>
    obtain ⟨h1, h2⟩ := P_slopes n
    -- (1 − X²) P′ = (n + 1) (P_n − X P_{n+1})
    have a : (1 - X ^ 2) * derivative (P (n + 1)) = ((n : ℝ[X]) + 1) * (P n - X * P (n + 1)) := by
      linear_combination h1 - X * h2
    have b := congrArg derivative a
    simp only [derivative_mul, derivative_sub, derivative_add, derivative_natCast, derivative_X,
      derivative_one, derivative_X_pow, zero_mul, zero_add, add_zero, zero_sub, one_mul] at b
    push_cast at b ⊢
    simp only [map_ofNat, pow_one] at b
    linear_combination b - ((n : ℝ[X]) + 1) * h2

/-- On `[−1, 1]` no Legendre polynomial exceeds 1. -/
theorem P_le_one (n : ℕ) {x : ℝ} (hx : |x| ≤ 1) : |(P n).eval x| ≤ 1 := by
  rcases Nat.eq_zero_or_pos n with rfl | hn
  · simp [P]
  wlog h0 : 0 ≤ x generalizing x
  · have := this (x := -x) (by simpa using hx) (by linarith)
    rw [P_neg] at this
    simpa [abs_mul] using this
  -- P² + (1 − x²) P′² / (n (n + 1)) grows from x to 1, where it is 1
  let c : ℝ := n * (n + 1)
  have hc : 0 < c := by positivity
  let F : ℝ → ℝ := fun x => (P n).eval x ^ 2 + (1 - x ^ 2) * (derivative (P n)).eval x ^ 2 / c
  have dF : ∀ y, HasDerivAt F (2 * y * (derivative (P n)).eval y ^ 2 / c) y := by
    intro y
    have q : HasDerivAt (fun y : ℝ => 1 - y ^ 2) (-(2 * y)) y := by
      simpa using (((hasDerivAt_id' y).fun_pow 2).const_sub 1)
    have h := (((P n).hasDerivAt y).fun_pow 2).fun_add
      ((q.fun_mul (((derivative (P n)).hasDerivAt y).fun_pow 2)).div_const c)
    refine h.congr_deriv ?_
    have e := congrArg (eval y) (P_equation n)
    simp only [eval_sub, eval_mul, eval_add, eval_natCast, eval_ofNat, eval_X, eval_one, eval_pow] at e
    have hc' : c ≠ 0 := hc.ne'
    field_simp
    simp only [c]
    push_cast
    linear_combination 2 * (derivative (P n)).eval y * e
  have hx1 : x ≤ 1 := (abs_le.mp hx).2
  have mono : MonotoneOn F (Set.Icc 0 1) := by
    refine monotoneOn_of_deriv_nonneg (convex_Icc 0 1) (fun y _ => (dF y).continuousAt.continuousWithinAt)
      (fun y _ => (dF y).differentiableAt.differentiableWithinAt) (fun y hy => ?_)
    rw [interior_Icc] at hy
    rw [(dF y).deriv]
    have := hy.1.le
    positivity
  have h := mono ⟨h0, hx1⟩ ⟨zero_le_one, le_rfl⟩ hx1
  have h1 : F 1 = 1 := by simp [F, P_one]
  have h2 : (P n).eval x ^ 2 ≤ F x := by
    have : 0 ≤ 1 - x ^ 2 := by nlinarith
    have : 0 ≤ (1 - x ^ 2) * (derivative (P n)).eval x ^ 2 / c := by positivity
    simp only [F]; linarith
  rw [← sq_le_one_iff_abs_le_one]; linarith

/-! ## 3. Waveforms as polynomials and changes at events (`project.rs`, `events.rs`) -/

/-- **Crossings.** Where a rising phase has passed `m` integers since the start, `⌊φ⌋` has grown by `m`:
the integers passed by time `t` are those above `⌊φ 0⌋` and up to `φ t`, each at its own time `root`. So a
wave that steps at each crossing follows `⌊φ⌋`, whether or not a piece ends on an integer. -/
theorem floor_counts_crossings (φ : ℝ → ℝ) (hφ : StrictMonoOn φ (Set.Icc 0 1)) (root : ℤ → ℝ)
    (hr : ∀ n : ℤ, ⌊φ 0⌋ < n → n ≤ ⌊φ 1⌋ → root n ∈ Set.Icc (0 : ℝ) 1 ∧ φ (root n) = n)
    {t : ℝ} (ht : t ∈ Set.Icc (0 : ℝ) 1) :
    ⌊φ t⌋ - ⌊φ 0⌋ = ((Finset.Ioc ⌊φ 0⌋ ⌊φ 1⌋).filter (fun n => root n ≤ t)).card := by
  have h01 : (0 : ℝ) ∈ Set.Icc (0 : ℝ) 1 := ⟨le_rfl, zero_le_one⟩
  have h11 : (1 : ℝ) ∈ Set.Icc (0 : ℝ) 1 := ⟨zero_le_one, le_rfl⟩
  have lo : ⌊φ 0⌋ ≤ ⌊φ t⌋ := Int.floor_le_floor (hφ.monotoneOn h01 ht ht.1)
  have hi : ⌊φ t⌋ ≤ ⌊φ 1⌋ := Int.floor_le_floor (hφ.monotoneOn ht h11 ht.2)
  have e : (Finset.Ioc ⌊φ 0⌋ ⌊φ 1⌋).filter (fun n => root n ≤ t) = Finset.Ioc ⌊φ 0⌋ ⌊φ t⌋ := by
    ext n
    simp only [Finset.mem_filter, Finset.mem_Ioc]
    constructor
    · rintro ⟨⟨a, b⟩, c⟩
      obtain ⟨m, v⟩ := hr n a b
      refine ⟨a, Int.le_floor.mpr ?_⟩
      rw [← v]; exact hφ.monotoneOn m ht c
    · rintro ⟨a, b⟩
      have b' := b.trans hi
      obtain ⟨m, v⟩ := hr n a b'
      refine ⟨⟨a, b'⟩, ?_⟩
      by_contra c
      have := hφ ht m (not_le.mp c)
      rw [v] at this
      exact absurd (Int.le_floor.mp b) (not_le.mpr this)
  rw [e, Int.card_Ioc]
  omega

/-- **The pulse.** `high = ⌊φ⌋ − ⌊φ − d⌋`: 1 while the phase in its cycle is below the duty, else 0. -/
theorem high_is_floors (φ d : ℝ) (h0 : 0 ≤ d) (h1 : d ≤ 1) :
    ⌊φ⌋ - ⌊φ - d⌋ = if Int.fract φ < d then 1 else 0 := by
  have a := Int.floor_add_fract φ
  have b := Int.fract_nonneg φ
  have c := Int.fract_lt_one φ
  split_ifs with h
  · have : ⌊φ - d⌋ = ⌊φ⌋ - 1 := by
      rw [Int.floor_eq_iff]; push_cast; constructor <;> linarith
    omega
  · have : ⌊φ - d⌋ = ⌊φ⌋ := by
      rw [Int.floor_eq_iff]; constructor <;> linarith
    omega

/-- **The triangle's corners.** The falling side minus the rising side, for the same phase `x` in the cycle:
minus twice the phase since the corner, over `σ (1 − σ)`. -/
theorem triangle_corner (x σ : ℝ) (h0 : σ ≠ 0) (h1 : 1 - σ ≠ 0) :
    (1 - 2 * (x - σ) / (1 - σ)) - (-1 + 2 * x / σ) = -(2 * (x - σ) / (σ * (1 - σ))) := by
  field_simp; ring

/-- At a wrap: the rising side of the new cycle minus the falling side of the old one, with `x` the phase
since the wrap. -/
theorem triangle_wrap (x σ : ℝ) (h0 : σ ≠ 0) (h1 : 1 - σ ≠ 0) :
    (-1 + 2 * x / σ) - (1 - 2 * (x + 1 - σ) / (1 - σ)) = 2 * x / (σ * (1 - σ)) := by
  field_simp; ring

/-- `1/(σ (1 − σ))` is the sum of the two quotients that `quotient_moments_close` bounds. -/
theorem triangle_bend (x σ : ℝ) (h0 : σ ≠ 0) (h1 : 1 - σ ≠ 0) :
    x / (σ * (1 - σ)) = x / σ + x / (1 - σ) := by
  field_simp; ring

/-! ## 4. The search for a crossing (`Crossings::solve`) -/

/-- **Where Newton's method lands.** If the slope on the piece is at least `m` and bends by at most `M`, the
next iterate is within `M / (2 m³) · g(s)²` of the root. The search stops when that is below 5e-17. -/
theorem newton_lands (g g' g'' : ℝ → ℝ) (m M : ℝ) (hm : 0 < m)
    (h1 : ∀ x, HasDerivAt g (g' x) x) (h2 : ∀ x, HasDerivAt g' (g'' x) x)
    (lo : ∀ x ∈ Set.Icc (0 : ℝ) 1, m ≤ g' x) (hi : ∀ x ∈ Set.Icc (0 : ℝ) 1, |g'' x| ≤ M)
    {s r : ℝ} (hs : s ∈ Set.Icc (0 : ℝ) 1) (hr : r ∈ Set.Icc (0 : ℝ) 1) (root : g r = 0) :
    |s - g s / g' s - r| ≤ M / (2 * m ^ 3) * g s ^ 2 := by
  have cv : Convex ℝ (Set.Icc (0 : ℝ) 1) := convex_Icc 0 1
  -- the root is no further away than the phase left over the slowest speed
  have near : m * |s - r| ≤ |g s| := by
    rcases le_total r s with h | h
    · have := cv.mul_sub_le_image_sub_of_le_deriv (f := g) (C := m)
        (fun x _ => (h1 x).continuousAt.continuousWithinAt)
        (fun x _ => (h1 x).differentiableAt.differentiableWithinAt)
        (fun x hx => by rw [(h1 x).deriv]; exact lo x (interior_subset hx)) r hr s hs h
      rw [root, sub_zero] at this
      rw [abs_of_nonneg (sub_nonneg.mpr h)]
      exact this.trans (le_abs_self _)
    · have := cv.mul_sub_le_image_sub_of_le_deriv (f := g) (C := m)
        (fun x _ => (h1 x).continuousAt.continuousWithinAt)
        (fun x _ => (h1 x).differentiableAt.differentiableWithinAt)
        (fun x hx => by rw [(h1 x).deriv]; exact lo x (interior_subset hx)) s hs r hr h
      rw [root, zero_sub] at this
      rw [abs_sub_comm, abs_of_nonneg (sub_nonneg.mpr h)]
      exact this.trans (neg_le_abs _)
  -- the slope changes by at most M per unit
  have slope : ∀ x ∈ Set.Icc (0 : ℝ) 1, |g' x - g' s| ≤ M * |x - s| := by
    intro x hx
    have := Convex.norm_image_sub_le_of_norm_hasDerivWithin_le (f := g') (f' := g'') (C := M)
      (fun y _ => (h2 y).hasDerivWithinAt) (fun y hy => by simpa using hi y hy) cv hs hx
    simpa using this
  -- Taylor's remainder, by monotony on either side of s
  have M0 : 0 ≤ M := (abs_nonneg _).trans (hi s hs)
  have taylor : |g r - g s - g' s * (r - s)| ≤ M / 2 * (r - s) ^ 2 := by
    have key : ∀ e : ℝ, e = 1 ∨ e = -1 → e * (g r - g s - g' s * (r - s)) ≤ M / 2 * (r - s) ^ 2 := by
      intro e he
      let F : ℝ → ℝ := fun x => M / 2 * (x - s) ^ 2 - e * (g x - g s - g' s * (x - s))
      have dF : ∀ x, HasDerivAt F (M * (x - s) - e * (g' x - g' s)) x := by
        intro x
        have a := ((((hasDerivAt_id' x).sub_const s).fun_pow 2).const_mul (M / 2)).fun_sub
          ((((h1 x).sub_const (g s)).fun_sub (((hasDerivAt_id' x).sub_const s).const_mul (g' s))).const_mul e)
        refine a.congr_deriv ?_
        simp; ring
      have Fs : F s = 0 := by simp [F]
      have bound : ∀ x ∈ Set.Icc (0 : ℝ) 1, |e * (g' x - g' s)| ≤ M * |x - s| := by
        intro x hx
        have : |e| = 1 := by rcases he with rfl | rfl <;> simp
        rw [abs_mul, this, one_mul]; exact slope x hx
      have pos : 0 ≤ F r := by
        rcases le_total s r with h | h
        · have mono : MonotoneOn F (Set.Icc s r) := by
            refine monotoneOn_of_deriv_nonneg (convex_Icc s r)
              (fun y _ => (dF y).continuousAt.continuousWithinAt)
              (fun y _ => (dF y).differentiableAt.differentiableWithinAt) (fun y hy => ?_)
            rw [interior_Icc] at hy
            rw [(dF y).deriv]
            have := bound y ⟨hs.1.trans hy.1.le, hy.2.le.trans hr.2⟩
            rw [abs_of_pos (sub_pos.mpr hy.1)] at this
            linarith [(abs_le.mp this).2]
          rw [← Fs]; exact mono ⟨le_rfl, h⟩ ⟨h, le_rfl⟩ h
        · have anti : AntitoneOn F (Set.Icc r s) := by
            refine antitoneOn_of_deriv_nonpos (convex_Icc r s)
              (fun y _ => (dF y).continuousAt.continuousWithinAt)
              (fun y _ => (dF y).differentiableAt.differentiableWithinAt) (fun y hy => ?_)
            rw [interior_Icc] at hy
            rw [(dF y).deriv]
            have := bound y ⟨hr.1.trans hy.1.le, hy.2.le.trans hs.2⟩
            rw [abs_of_neg (sub_neg.mpr hy.2)] at this
            linarith [(abs_le.mp this).1]
          rw [← Fs]; exact anti ⟨le_rfl, h⟩ ⟨h, le_rfl⟩ h
      simp only [F] at pos
      linarith
    rw [abs_le]
    constructor
    · have := key (-1) (Or.inr rfl); linarith
    · have := key 1 (Or.inl rfl); linarith
  have gp : 0 < g' s := hm.trans_le (lo s hs)
  have e : s - g s / g' s - r = (g r - g s - g' s * (r - s)) / g' s := by
    rw [root]; field_simp; ring
  rw [e, abs_div, abs_of_pos gp, div_le_iff₀ gp]
  have sq : m ^ 2 * (r - s) ^ 2 ≤ g s ^ 2 := by
    have := mul_self_le_mul_self (by positivity) near
    calc m ^ 2 * (r - s) ^ 2 = m * |s - r| * (m * |s - r|) := by
          rw [show m * |s - r| * (m * |s - r|) = m ^ 2 * (|s - r| * |s - r|) by ring, abs_mul_abs_self]; ring
      _ ≤ |g s| * |g s| := this
      _ = g s ^ 2 := by rw [abs_mul_abs_self]; ring
  calc |g r - g s - g' s * (r - s)| ≤ M / 2 * (r - s) ^ 2 := taylor
    _ = M / (2 * m ^ 2) * (m ^ 2 * (r - s) ^ 2) := by field_simp
    _ ≤ M / (2 * m ^ 2) * g s ^ 2 := by gcongr
    _ = M / (2 * m ^ 3) * g s ^ 2 * m := by field_simp
    _ ≤ M / (2 * m ^ 3) * g s ^ 2 * g' s := by gcongr; exact lo s hs

/-! ## 5. Symmetry of the filter and of the solver's stages (`Stream::spread`, `Stages`) -/

/-- The kernel's coordinates on the tick `m` ticks ago. `I` stands for the integral over `[0, 1]`: the proofs
need only that it is linear and does not change when time runs backwards. -/
noncomputable def kernel (I : (ℝ → ℝ) →ₗ[ℝ] ℝ) (h : ℝ → ℝ) (m : ℝ) (d : ℕ) : ℝ :=
  (2 * d + 1) * I (fun u => h (m + 1 - u) * (P d).eval (2 * u - 1))

/-- **The kernel folds.** It is symmetric about 16 ticks, so the coordinates 31 − m ticks ago are those
`m` ticks ago, with the sign of the degree. -/
theorem kernel_folds (I : (ℝ → ℝ) →ₗ[ℝ] ℝ) (flip : ∀ f, I (fun u => f (1 - u)) = I f) (h : ℝ → ℝ)
    (sym : ∀ τ, h (32 - τ) = h τ) (m : ℝ) (d : ℕ) :
    kernel I h (31 - m) d = (-1) ^ d * kernel I h m d := by
  unfold kernel
  have e : (fun u => h (31 - m + 1 - (1 - u)) * (P d).eval (2 * (1 - u) - 1)) =
      (-1 : ℝ) ^ d • (fun u => h (m + 1 - u) * (P d).eval (2 * u - 1)) := by
    funext u
    have a : (31 - m + 1 - (1 - u)) = 32 - (m + 1 - u) := by ring
    have b : (2 * (1 - u) - 1) = -(2 * u - 1) := by ring
    rw [a, sym, b, P_neg]
    simp only [Pi.smul_apply, smul_eq_mul]
    ring
  rw [← flip, e, map_smul, smul_eq_mul]
  ring

/-- So one pass over the even and one over the odd degrees give both outputs. -/
theorem spread_twice (N : ℕ) (b μ : ℕ → ℝ) :
    (∑ d ∈ Finset.range (2 * N), b d * μ d =
      ∑ i ∈ Finset.range N, b (2 * i) * μ (2 * i) + ∑ i ∈ Finset.range N, b (2 * i + 1) * μ (2 * i + 1)) ∧
    (∑ d ∈ Finset.range (2 * N), (-1) ^ d * b d * μ d =
      ∑ i ∈ Finset.range N, b (2 * i) * μ (2 * i) - ∑ i ∈ Finset.range N, b (2 * i + 1) * μ (2 * i + 1)) := by
  induction N with
  | zero => simp
  | succ N ih =>
    rw [show 2 * (N + 1) = 2 * N + 1 + 1 by ring]
    simp only [Finset.sum_range_succ, ih.1, ih.2, pow_succ, pow_mul]
    constructor <;> norm_num <;> ring

/-- **The stages fold.** `a` is the Gauss matrix, whose rows and columns are symmetric:
`a_ij + a_{6−i,6−j}` is the whole integral `b_j` of the `j`-th basis function, and `b_{6−j} = b_j`.
With the coefficients that `Stages::new` makes, the two stages of a row are `middle ± even + odd`. -/
theorem stages_fold (a : Fin 7 → Fin 7 → ℝ) (b K : Fin 7 → ℝ)
    (sym : ∀ i j, a i j + a (Fin.rev i) (Fin.rev j) = b j) (even : ∀ j, b (Fin.rev j) = b j) (i : Fin 7) :
    let s j := K (Fin.rev j) + K j
    let δ j := K (Fin.rev j) - K j
    let sum (r j : Fin 7) := (a r (Fin.rev j) + a r j) / 2
    let dif (r j : Fin 7) := (a r (Fin.rev j) - a r j) / 2
    let middle := a 3 3 * K 3 + ∑ j : Fin 3, (sum 3 (j.castLE (by omega)) * s (j.castLE (by omega))
      + dif 3 (j.castLE (by omega)) * δ (j.castLE (by omega)))
    let e := (a (Fin.rev i) 3 - a 3 3) * K 3 + ∑ j : Fin 3,
      (sum (Fin.rev i) (j.castLE (by omega)) - sum 3 (j.castLE (by omega))) * s (j.castLE (by omega))
    let o := ∑ j : Fin 3,
      (dif (Fin.rev i) (j.castLE (by omega)) - dif 3 (j.castLE (by omega))) * δ (j.castLE (by omega))
    ∑ j, a (Fin.rev i) j * K j = middle + o + e ∧ ∑ j, a i j * K j = middle + o - e := by
  intro s δ sum dif middle e o
  have r0 := sym i 0; have r1 := sym i 1; have r2 := sym i 2; have r3 := sym i 3
  have r4 := sym i 4; have r5 := sym i 5; have r6 := sym i 6
  have m0 := sym 3 0; have m1 := sym 3 1; have m2 := sym 3 2; have m3 := sym 3 3
  have e0 := even 0; have e1 := even 1; have e2 := even 2
  simp only [show Fin.rev (3 : Fin 7) = 3 from rfl, show Fin.rev (0 : Fin 7) = 6 from rfl,
    show Fin.rev (1 : Fin 7) = 5 from rfl, show Fin.rev (2 : Fin 7) = 4 from rfl,
    show Fin.rev (4 : Fin 7) = 2 from rfl, show Fin.rev (5 : Fin 7) = 1 from rfl,
    show Fin.rev (6 : Fin 7) = 0 from rfl] at *
  have c0 : Fin.castLE (show 3 ≤ 7 by omega) 0 = 0 := rfl
  have c1 : Fin.castLE (show 3 ≤ 7 by omega) 1 = 1 := rfl
  have c2 : Fin.castLE (show 3 ≤ 7 by omega) 2 = 2 := rfl
  simp only [middle, e, o, sum, dif, s, δ, Fin.sum_univ_three, Fin.sum_univ_seven, c0, c1, c2,
    show Fin.rev (0 : Fin 7) = 6 from rfl, show Fin.rev (1 : Fin 7) = 5 from rfl,
    show Fin.rev (2 : Fin 7) = 4 from rfl]
  constructor
  · ring
  · linear_combination K 0 * r0 + K 1 * r1 + K 2 * r2 + K 3 * r3 + K 4 * r4 + K 5 * r5 + K 6 * r6
      - (K 0 + K 6) * m0 - (K 1 + K 5) * m1 - (K 2 + K 4) * m2 - K 3 * m3
      + K 6 * e0 + K 5 * e1 + K 4 * e2

/-! ## 6. The Gauss rule for smooth waveforms (`project.rs`: `sine`, `triangle`) -/

/-- The largest value of `T_j` on the ellipse with sum of half-axes `ρ`: `(ρ^j + ρ^−j) / 2`. -/
noncomputable def W (β : ℝ) (j : ℤ) : ℝ := (Chebyshev.T ℝ j).eval β

lemma W_step (β : ℝ) (j : ℤ) : β * W β j = (W β (j + 1) + W β (j - 1)) / 2 := by
  have := congrArg (eval β) (Chebyshev.T_add_one ℝ j)
  simp only [eval_sub, eval_mul, eval_X, eval_ofNat] at this
  simp only [W]; linarith

lemma W_pos {β : ℝ} (hβ : 1 ≤ β) (j : ℤ) : 1 ≤ W β j := by
  -- the values grow with |j|
  have grow : ∀ n : ℕ, 1 ≤ W β n ∧ W β n ≤ W β (n + 1) := by
    intro n
    induction n with
    | zero => simp [W, Chebyshev.T_zero, Chebyshev.T_one, hβ]
    | succ n ih =>
      have s := W_step β (n + 1)
      rw [show ((n : ℤ) + 1 - 1) = n by ring] at s
      push_cast
      refine ⟨ih.1.trans ih.2, ?_⟩
      nlinarith [ih.1, ih.2]
  have e : W β j = W β j.natAbs := by unfold W; rw [Chebyshev.T_natAbs]
  rw [e]; exact (grow _).1

lemma W_large {ρ : ℝ} (hρ : 1 < ρ) {N : ℕ} {j : ℤ} (hj : N ≤ j.natAbs) :
    ρ ^ N / 2 ≤ W ((ρ + ρ⁻¹) / 2) j := by
  have h0 : 0 < ρ := by linarith
  rw [W, ← Real.cosh_log h0, Chebyshev.T_real_cosh, ← Real.cosh_abs, abs_mul, abs_of_pos (Real.log_pos hρ)]
  have e : (N : ℝ) * Real.log ρ ≤ |(j : ℝ)| * Real.log ρ := by
    have : (N : ℝ) ≤ |(j : ℝ)| := by
      rw [← Int.cast_abs, Int.abs_eq_natAbs]; exact_mod_cast hj
    exact mul_le_mul_of_nonneg_right this (Real.log_pos hρ).le
  calc ρ ^ N / 2 = Real.exp (N * Real.log ρ) / 2 := by
        rw [Real.exp_natCast_mul, Real.exp_log h0]
    _ ≤ Real.exp (|(j : ℝ)| * Real.log ρ) / 2 := by gcongr
    _ ≤ Real.cosh (|(j : ℝ)| * Real.log ρ) := by
        rw [Real.cosh_eq]; have := Real.exp_pos (-(|(j : ℝ)| * Real.log ρ)); linarith

/-- `Size β p M`: the polynomial `p` is a sum of Chebyshev polynomials whose values on the ellipse add up to
at most `M`. -/
inductive Size (β : ℝ) : ℝ[X] → ℝ → Prop
  | term (c : ℝ) (j : ℤ) : Size β (C c * Chebyshev.T ℝ j) (|c| * W β j)
  | add {p q : ℝ[X]} {M N : ℝ} : Size β p M → Size β q N → Size β (p + q) (M + N)
  | mono {p : ℝ[X]} {M N : ℝ} : Size β p M → M ≤ N → Size β p N

namespace Size

variable {β : ℝ} {p q : ℝ[X]} {M N : ℝ}

lemma const (c : ℝ) : Size β (C c) |c| := by
  have := Size.term (β := β) c 0
  simpa [W, Chebyshev.T_zero] using this

lemma zero : Size β 0 0 := by simpa using const (β := β) 0

lemma scale (c : ℝ) (h : Size β p M) : Size β (C c * p) (|c| * M) := by
  induction h with
  | term a j => rw [← mul_assoc, ← C_mul, ← mul_assoc, ← abs_mul]; exact .term _ _
  | add _ _ a b => rw [mul_add, mul_add]; exact .add a b
  | mono _ le a => exact .mono a (mul_le_mul_of_nonneg_left le (abs_nonneg c))

lemma X_mul (hβ : 0 ≤ β) (h : Size β p M) : Size β (X * p) (β * M) := by
  induction h with
  | term c j =>
    have e : X * (C c * Chebyshev.T ℝ j) = C (c / 2) * Chebyshev.T ℝ (j + 1) + C (c / 2) * Chebyshev.T ℝ (j - 1) := by
      have t := Chebyshev.T_add_one ℝ j
      have two : (C (c / 2) : ℝ[X]) * 2 = C c := by
        rw [show (2 : ℝ[X]) = C 2 from rfl, ← C_mul]; congr 1; ring
      linear_combination (-C (c / 2)) * t - X * Chebyshev.T ℝ j * two
    rw [e]
    refine .mono (.add (.term _ _) (.term _ _)) (le_of_eq ?_)
    rw [abs_div, abs_two]
    linear_combination (-|c|) * W_step β j
  | add _ _ a b => rw [mul_add, mul_add]; exact .add a b
  | mono _ le a => exact .mono a (mul_le_mul_of_nonneg_left le hβ)

lemma X_pow_mul (hβ : 0 ≤ β) (k : ℕ) (h : Size β p M) : Size β (X ^ k * p) (β ^ k * M) := by
  induction k with
  | zero => simpa using h
  | succ k ih => rw [pow_succ', pow_succ', mul_assoc, mul_assoc]; exact ih.X_mul hβ

lemma sum {ι : Type*} (s : Finset ι) (f : ι → ℝ[X]) (m : ι → ℝ) (h : ∀ i ∈ s, Size β (f i) (m i)) :
    Size β (∑ i ∈ s, f i) (∑ i ∈ s, m i) := by
  classical
  induction s using Finset.induction_on with
  | empty => simpa using zero
  | insert i s hi ih =>
    rw [Finset.sum_insert hi, Finset.sum_insert hi]
    exact .add (h i (Finset.mem_insert_self i s)) (ih fun j hj => h j (Finset.mem_insert_of_mem hj))

/-- `Σ c_k x^k` over some powers, times `p`. -/
lemma poly_mul (hβ : 0 ≤ β) (s : Finset ℕ) (c : ℕ → ℝ) (h : Size β p M) :
    Size β ((∑ k ∈ s, C (c k) * X ^ k) * p) ((∑ k ∈ s, |c k| * β ^ k) * M) := by
  rw [Finset.sum_mul, Finset.sum_mul]
  refine sum s _ _ fun k _ => ?_
  rw [mul_assoc, mul_assoc]
  exact (h.X_pow_mul hβ k).scale (c k)

lemma nonneg (hβ : 1 ≤ β) (h : Size β p M) : 0 ≤ M := by
  induction h with
  | term c j => exact mul_nonneg (abs_nonneg c) (zero_le_one.trans (W_pos hβ j))
  | add _ _ a b => exact add_nonneg a b
  | mono _ le a => exact a.trans le

/-- On `[−1, 1]` the polynomial itself stays within `M`. -/
lemma bound (hβ : 1 ≤ β) (h : Size β p M) {x : ℝ} (hx : |x| ≤ 1) : |p.eval x| ≤ M := by
  induction h with
  | term c j =>
    rw [eval_mul, eval_C, abs_mul]
    refine mul_le_mul_of_nonneg_left ?_ (abs_nonneg c)
    refine le_trans ?_ (W_pos hβ j)
    obtain ⟨θ, rfl⟩ : ∃ θ, x = Real.cos θ := ⟨Real.arccos x, (Real.cos_arccos (abs_le.mp hx).1 (abs_le.mp hx).2).symm⟩
    rw [Chebyshev.T_real_cos]; exact Real.abs_cos_le_one _
  | add _ _ a b => rw [eval_add]; exact (abs_add_le _ _).trans (add_le_add a b)
  | mono _ le a => exact a.trans le

end Size

/-- What a quadrature rule with positive weights on `[−1, 1]` leaves out of the integral of a continuous
function: additive, at most `2 + 2` times the function's largest value, and 0 for polynomials up to degree
`n`. For the 18-point Gauss rule `n = 35`. -/
structure RuleError (n : ℕ) where
  E : (ℝ → ℝ) → ℝ
  add : ∀ f g : ℝ → ℝ, Continuous f → Continuous g → E (fun x => f x + g x) = E f + E g
  small : ∀ (f : ℝ → ℝ) (b : ℝ), Continuous f → (∀ x : ℝ, |x| ≤ 1 → |f x| ≤ b) → |E f| ≤ 4 * b
  exact : ∀ p : ℝ[X], p.natDegree ≤ n → E (fun x => p.eval x) = 0

lemma natDegree_P (d : ℕ) : (P d).natDegree ≤ d := by
  induction d using Nat.strong_induction_on with
  | _ d ih =>
    match d with
    | 0 => simp [P]
    | 1 => simp [P]
    | d + 2 =>
      rw [P]
      refine (natDegree_sub_le _ _).trans (max_le ?_ ?_)
      · refine (natDegree_mul_le).trans ?_
        have a : (C ((2 * (d : ℝ) + 3) / (d + 2)) * X : ℝ[X]).natDegree ≤ 1 :=
          (natDegree_C_mul_le _ _).trans natDegree_X_le
        have b := ih (d + 1) (by omega)
        omega
      · refine (natDegree_C_mul_le _ _).trans ?_
        have b := ih d (by omega)
        omega

/-- For a polynomial of size `M` the rule leaves out little: only the Chebyshev terms from degree
`n + 1 − d` on count, and on the ellipse those are large. -/
lemma rule_polynomial {n d L : ℕ} (R : RuleError n) (hL : L + d = n + 1) {ρ : ℝ} (hρ : 1 < ρ)
    {p : ℝ[X]} {M : ℝ} (h : Size ((ρ + ρ⁻¹) / 2) p M) :
    |R.E (fun x => (p * P d).eval x)| ≤ 8 / ρ ^ L * M := by
  have hpos : 0 < ρ ^ L := by positivity
  induction h with
  | term c j =>
    by_cases hj : j.natAbs + d ≤ n
    · rw [R.exact]
      · have := (Size.term c j).nonneg (β := (ρ + ρ⁻¹) / 2) (by
          have : 0 < ρ := by linarith
          rw [le_div_iff₀ two_pos, ← sub_nonneg]
          have : ρ + ρ⁻¹ - 1 * 2 = (ρ - 1) ^ 2 / ρ := by field_simp; ring
          rw [this]; positivity)
        simp only [abs_zero]; positivity
      · refine natDegree_mul_le.trans ?_
        have a : (C c * Chebyshev.T ℝ j : ℝ[X]).natDegree ≤ j.natAbs := by
          refine (natDegree_C_mul_le _ _).trans ?_
          simp [Chebyshev.natDegree_T]
        have b := natDegree_P d
        omega
    · have large := W_large hρ (N := L) (j := j) (by omega)
      have := R.small (fun x => ((C c * Chebyshev.T ℝ j) * P d).eval x) |c| (Polynomial.continuous _) (fun x hx => by
        have t : |(Chebyshev.T ℝ j).eval x| ≤ 1 := by
          obtain ⟨θ, rfl⟩ : ∃ θ, x = Real.cos θ :=
            ⟨Real.arccos x, (Real.cos_arccos (abs_le.mp hx).1 (abs_le.mp hx).2).symm⟩
          rw [Chebyshev.T_real_cos]; exact Real.abs_cos_le_one _
        have q := P_le_one d hx
        simp only [eval_mul, eval_C, abs_mul]
        calc |c| * |(Chebyshev.T ℝ j).eval x| * |(P d).eval x| ≤ |c| * 1 * 1 := by gcongr
          _ = |c| := by ring)
      refine this.trans ?_
      calc 4 * |c| = 8 / ρ ^ L * (|c| * (ρ ^ L / 2)) := by field_simp; ring
        _ ≤ 8 / ρ ^ L * (|c| * W ((ρ + ρ⁻¹) / 2) j) := by gcongr
  | @add p q M N _ _ a b =>
    have : (fun x => ((p + q) * P d).eval x) = fun x => (p * P d).eval x + (q * P d).eval x := by
      funext x; rw [add_mul, eval_add]
    rw [this, R.add _ _ (Polynomial.continuous _) (Polynomial.continuous _), mul_add]
    exact (abs_add_le _ _).trans (add_le_add a b)
  | mono _ le a => exact a.trans (by gcongr)

/-- The same for any function that polynomials of size `M` come arbitrarily close to. -/
lemma rule_limit {n d L : ℕ} (R : RuleError n) (hL : L + d = n + 1) {ρ : ℝ} (hρ : 1 < ρ)
    {f : ℝ → ℝ} (hf : Continuous f) {M : ℝ}
    (near : ∀ ε > 0, ∃ p : ℝ[X], Size ((ρ + ρ⁻¹) / 2) p M ∧ ∀ x : ℝ, |x| ≤ 1 → |f x - p.eval x| ≤ ε) :
    |R.E (fun x => f x * (P d).eval x)| ≤ 8 / ρ ^ L * M := by
  refine le_of_forall_pos_le_add fun ε hε => ?_
  obtain ⟨p, size, close⟩ := near (ε / 4) (by positivity)
  have split : (fun x => f x * (P d).eval x) =
      fun x => (p * P d).eval x + (f x - p.eval x) * (P d).eval x := by
    funext x; rw [eval_mul]; ring
  have cp : Continuous (fun x => p.eval x) := p.continuous
  have cd : Continuous (fun x => (P d).eval x) := (P d).continuous
  have cr : Continuous (fun x => (f x - p.eval x) * (P d).eval x) := by fun_prop
  rw [split, R.add _ _ (Polynomial.continuous _) cr]
  refine (abs_add_le _ _).trans (add_le_add (rule_polynomial R hL hρ size) ?_)
  refine (R.small _ (ε / 4) cr fun x hx => ?_).trans (by linarith)
  rw [abs_mul]
  calc |f x - p.eval x| * |(P d).eval x| ≤ ε / 4 * 1 :=
        mul_le_mul (close x hx) (P_le_one d hx) (abs_nonneg _) (by positivity)
    _ = ε / 4 := mul_one _

lemma one_le_half_sum {ρ : ℝ} (hρ : 1 < ρ) : 1 ≤ (ρ + ρ⁻¹) / 2 := by
  have h0 : 0 < ρ := by linarith
  have : (ρ + ρ⁻¹) / 2 - 1 = (ρ - 1) ^ 2 / (2 * ρ) := by field_simp; ring
  have : 0 ≤ (ρ - 1) ^ 2 / (2 * ρ) := by positivity
  linarith

/-- The size of a polynomial `Σ c_k x^k`, `k` in `s`, on the ellipse. -/
noncomputable def extent (ρ : ℝ) (s : Finset ℕ) (c : ℕ → ℝ) : ℝ :=
  ∑ k ∈ s, |c k| * ((ρ + ρ⁻¹) / 2) ^ k

noncomputable def poly (s : Finset ℕ) (c : ℕ → ℝ) : ℝ[X] := ∑ k ∈ s, C (c k) * X ^ k

lemma extent_nonneg {ρ : ℝ} (hρ : 1 < ρ) (s : Finset ℕ) (c : ℕ → ℝ) : 0 ≤ extent ρ s c := by
  have := one_le_half_sum hρ
  exact Finset.sum_nonneg fun k _ => by positivity

lemma size_pow {ρ : ℝ} (hρ : 1 < ρ) (s : Finset ℕ) (c : ℕ → ℝ) {q : ℝ[X]} {N : ℝ}
    (hq : Size ((ρ + ρ⁻¹) / 2) q N) (m : ℕ) :
    Size ((ρ + ρ⁻¹) / 2) (poly s c ^ m * q) (extent ρ s c ^ m * N) := by
  have := one_le_half_sum hρ
  induction m with
  | zero => simpa using hq
  | succ m ih =>
    rw [pow_succ', pow_succ', mul_assoc, mul_assoc]
    exact ih.poly_mul (by linarith) s c

lemma size_poly {ρ : ℝ} (hρ : 1 < ρ) (s : Finset ℕ) (c : ℕ → ℝ) :
    Size ((ρ + ρ⁻¹) / 2) (poly s c) (extent ρ s c) := by
  have := size_pow hρ s c (Size.const (β := (ρ + ρ⁻¹) / 2) 1) 1
  simpa using this

/-- The coefficients of `sin (a + y)` as a power series in `y`. -/
noncomputable def sinCoeff (a : ℝ) (m : ℕ) : ℝ := (Complex.exp (a * Complex.I) * Complex.I ^ m).im

lemma sinCoeff_le (a : ℝ) (m : ℕ) : |sinCoeff a m| ≤ 1 := by
  refine (Complex.abs_im_le_norm _).trans ?_
  rw [norm_mul, norm_pow, Complex.norm_I, one_pow, mul_one, Complex.norm_exp_ofReal_mul_I]

lemma sin_series (a y : ℝ) :
    HasSum (fun m : ℕ => sinCoeff a m * (y ^ m / m.factorial)) (Real.sin (a + y)) := by
  have h := (NormedSpace.expSeries_div_hasSum_exp (y * Complex.I : ℂ)).mul_left (Complex.exp (a * Complex.I))
  have g := Complex.hasSum_im h
  convert g using 1
  · funext m
    rw [sinCoeff, mul_pow, mul_div_assoc', ← Complex.ofReal_natCast, ← Complex.ofReal_pow]
    rw [show Complex.exp (a * Complex.I) * (((y ^ m : ℝ) : ℂ) * Complex.I ^ m / ((m.factorial : ℝ) : ℂ))
      = ((y ^ m / m.factorial : ℝ) : ℂ) * (Complex.exp (a * Complex.I) * Complex.I ^ m) by
        push_cast; ring]
    rw [Complex.im_ofReal_mul]; ring
  · rw [← Complex.exp_eq_exp_ℂ, ← Complex.exp_add, ← add_mul, ← Complex.ofReal_add, Complex.exp_ofReal_mul_I_im]

/-- **The sine.** For any phase polynomial `c₀ + Σ c_k x^k` (cycles), what the rule leaves out of the
integral of `sin 2πφ · P_d` is at most `8 ρ^−L e^{2πB}`, with `B = Σ |c_k| ((ρ + 1/ρ)/2)^k` and
`L = n + 1 − d`. -/
theorem sine_moments_close {n d L : ℕ} (R : RuleError n) (hL : L + d = n + 1) {ρ : ℝ} (hρ : 1 < ρ)
    (c₀ : ℝ) (s : Finset ℕ) (c : ℕ → ℝ) :
    |R.E (fun x => Real.sin (2 * Real.pi * (c₀ + (poly s c).eval x)) * (P d).eval x)| ≤
      8 / ρ ^ L * Real.exp (2 * Real.pi * extent ρ s c) := by
  set B := extent ρ s c with hB
  have B0 : 0 ≤ B := extent_nonneg hρ s c
  have τ : 0 ≤ 2 * Real.pi := by positivity
  set Y := 2 * Real.pi * B with hY
  have Y0 : 0 ≤ Y := by positivity
  have cφ : Continuous (fun x => (poly s c).eval x) := (poly s c).continuous
  have cf : Continuous (fun x => Real.sin (2 * Real.pi * (c₀ + (poly s c).eval x))) := by fun_prop
  refine rule_limit R hL hρ cf fun ε hε => ?_
  -- the tail of the exponential series at `Y`
  have es : Summable (fun m : ℕ => Y ^ m / m.factorial) := Real.summable_pow_div_factorial Y
  have tail := tendsto_sum_nat_add (fun m : ℕ => Y ^ m / (m.factorial : ℝ))
  obtain ⟨N, hN⟩ := ((tail.eventually (gt_mem_nhds hε))).exists
  let a := 2 * Real.pi * c₀
  let term : ℕ → ℝ[X] := fun m =>
    C (sinCoeff a m * ((2 * Real.pi) ^ m / m.factorial)) * (poly s c ^ m * C 1)
  refine ⟨∑ m ∈ Finset.range N, term m, ?_, ?_⟩
  · refine (Size.sum (Finset.range N) term (fun m => Y ^ m / m.factorial) fun m _ => ?_).mono ?_
    · refine ((size_pow hρ s c (Size.const 1) m).scale _).mono ?_
      have := sinCoeff_le a m
      rw [abs_mul, abs_one, mul_one, ← hB, abs_of_nonneg (by positivity : 0 ≤ (2 * Real.pi) ^ m / (m.factorial : ℝ))]
      calc |sinCoeff a m| * ((2 * Real.pi) ^ m / m.factorial) * B ^ m
          ≤ 1 * ((2 * Real.pi) ^ m / m.factorial) * B ^ m := by gcongr
        _ = Y ^ m / m.factorial := by rw [hY, mul_pow]; ring
    · exact Real.sum_le_exp_of_nonneg Y0 N
  · intro x hx
    set y := 2 * Real.pi * (poly s c).eval x with hy
    have yY : |y| ≤ Y := by
      rw [hy, abs_mul, abs_of_nonneg τ]
      exact mul_le_mul_of_nonneg_left ((size_poly hρ s c).bound (one_le_half_sum hρ) hx) τ
    have series := sin_series a y
    have e : (∑ m ∈ Finset.range N, term m).eval x = ∑ m ∈ Finset.range N, sinCoeff a m * (y ^ m / m.factorial) := by
      rw [eval_finsetSum]
      refine Finset.sum_congr rfl fun m _ => ?_
      simp only [term, eval_mul, eval_C, eval_pow, mul_one, hy, mul_pow]
      ring
    have f : Real.sin (2 * Real.pi * (c₀ + (poly s c).eval x)) = Real.sin (a + y) := by
      simp only [a, hy]; ring_nf
    rw [f, e, ← series.tsum_eq, ← series.summable.sum_add_tsum_nat_add N, add_sub_cancel_left]
    have small : ∀ m, ‖sinCoeff a (m + N) * (y ^ (m + N) / (m + N).factorial)‖ ≤ Y ^ (m + N) / (m + N).factorial := by
      intro m
      rw [Real.norm_eq_abs, abs_mul, abs_div, abs_pow, Nat.abs_cast]
      calc |sinCoeff a (m + N)| * (|y| ^ (m + N) / ((m + N).factorial : ℝ))
          ≤ 1 * (Y ^ (m + N) / ((m + N).factorial : ℝ)) := by
            gcongr
            exact sinCoeff_le a _
        _ = _ := one_mul _
    have shifted : Summable fun m => Y ^ (m + N) / ((m + N).factorial : ℝ) := (summable_nat_add_iff N).mpr es
    rw [← Real.norm_eq_abs]
    exact (tsum_of_norm_bounded shifted.hasSum small).trans hN.le

/-- With `ρ = 16` and `B ≤ 3`, the rule that the engine uses (18 nodes, exact to degree 35) computes every one of
the 16 moments of a sine to 2^−54: `½` is the scale from `[−1, 1]` to the piece. -/
theorem sine_moments_exact (R : RuleError 35) (d : ℕ) (hd : d ≤ 15) (c₀ : ℝ) (s : Finset ℕ) (c : ℕ → ℝ)
    (hB : extent 16 s c ≤ 3) :
    |1 / 2 * R.E (fun x => Real.sin (2 * Real.pi * (c₀ + (poly s c).eval x)) * (P d).eval x)| ≤ 1 / 2 ^ 54 := by
  have h := sine_moments_close R (d := d) (L := 36 - d) (by omega) (ρ := 16) (by norm_num) c₀ s c
  have pow : (16 : ℝ) ^ 21 ≤ 16 ^ (36 - d) := pow_le_pow_right₀ (by norm_num) (by omega)
  have π : 2 * Real.pi * extent 16 s c ≤ 19 := by
    have := Real.pi_lt_d2
    have := Real.pi_pos
    nlinarith
  have e : Real.exp (2 * Real.pi * extent 16 s c) ≤ 2 ^ 28 := by
    calc Real.exp (2 * Real.pi * extent 16 s c) ≤ Real.exp (19 : ℕ) := Real.exp_le_exp.mpr (by exact_mod_cast π)
      _ = Real.exp 1 ^ 19 := by rw [← Real.exp_natCast_mul, mul_one]
      _ ≤ 2.7182818286 ^ 19 := by gcongr; exact Real.exp_one_lt_d9.le
      _ ≤ 2 ^ 28 := by norm_num
  rw [abs_mul, abs_of_pos (by norm_num : (0 : ℝ) < 1 / 2)]
  calc 1 / 2 * _ ≤ 1 / 2 * (8 / 16 ^ (36 - d) * Real.exp (2 * Real.pi * extent 16 s c)) := by gcongr
    _ ≤ 1 / 2 * (8 / 16 ^ 21 * 2 ^ 28) := by gcongr
    _ ≤ 1 / 2 ^ 54 := by norm_num

/-- One power of the next theorem: a part of length `t` about `u` holds at most the share `t` of it. -/
lemma power_share {β t u : ℝ} (hβ : 2 ≤ β) (t0 : 0 ≤ t) (u0 : 0 ≤ u) (hu : u ≤ 1 - t) (m : ℕ) :
    (β * t + u) ^ (m + 1) - u ^ (m + 1) ≤ t * β ^ (m + 1) := by
  induction m with
  | zero => simp only [zero_add, pow_one]; linarith
  | succ m ih =>
    have b0 : 0 ≤ β * t + u := by positivity
    have room : u ≤ β - (β * t + u) := by nlinarith
    have small : u ^ (m + 1) ≤ u := by
      calc u ^ (m + 1) = u * u ^ m := by ring
        _ ≤ u * 1 := by gcongr; exact pow_le_one₀ u0 (by linarith)
        _ = u := mul_one u
    have large : 1 ≤ β ^ m := one_le_pow₀ (by linarith)
    calc (β * t + u) ^ (m + 1 + 1) - u ^ (m + 1 + 1)
        = (β * t + u) * ((β * t + u) ^ (m + 1) - u ^ (m + 1)) + u ^ (m + 1) * (β * t) := by ring
      _ ≤ (β * t + u) * (t * β ^ (m + 1)) + u * β ^ m * (β * t) := by
        gcongr
        exact small.trans (le_mul_of_one_le_right u0 large)
      _ = t * β ^ (m + 1) * (β * t + u + u) := by ring
      _ ≤ t * β ^ (m + 1) * β := by gcongr; linarith
      _ = t * β ^ (m + 1 + 1) := by ring

/-- **Cutting a piece.** On a part about `x₀` that is `t` times as long, the phase has the coefficients
`t^k Σ_m C(m, k) c_m x₀^(m − k)`. Their `B` is at most `t` times that of the whole piece. So a piece with bound `B`,
cut into at least `B / 3` equal parts, leaves none with more than 3 (`parts` in `project.rs`). -/
theorem parts_share (M : ℕ) (c : ℕ → ℝ) {β t x₀ : ℝ} (hβ : 2 ≤ β) (t0 : 0 ≤ t) (hx : |x₀| ≤ 1 - t) :
    ∑ k ∈ Finset.Icc 1 M, |t ^ k * ∑ m ∈ Finset.Icc 1 M, m.choose k * c m * x₀ ^ (m - k)| * β ^ k ≤
      t * ∑ m ∈ Finset.Icc 1 M, |c m| * β ^ m := by
  have β0 : 0 ≤ β := by linarith
  calc ∑ k ∈ Finset.Icc 1 M, |t ^ k * ∑ m ∈ Finset.Icc 1 M, m.choose k * c m * x₀ ^ (m - k)| * β ^ k
      ≤ ∑ k ∈ Finset.Icc 1 M, ∑ m ∈ Finset.Icc 1 M, |c m| * ((β * t) ^ k * |x₀| ^ (m - k) * m.choose k) := by
        refine Finset.sum_le_sum fun k _ => ?_
        rw [abs_mul, abs_of_nonneg (pow_nonneg t0 k)]
        calc t ^ k * |∑ m ∈ Finset.Icc 1 M, m.choose k * c m * x₀ ^ (m - k)| * β ^ k
            ≤ t ^ k * (∑ m ∈ Finset.Icc 1 M, |m.choose k * c m * x₀ ^ (m - k)|) * β ^ k := by
              gcongr; exact Finset.abs_sum_le_sum_abs _ _
          _ = _ := by
              rw [Finset.mul_sum, Finset.sum_mul]
              refine Finset.sum_congr rfl fun m _ => ?_
              rw [abs_mul, abs_mul, abs_pow, Nat.abs_cast, mul_pow]
              ring
    _ = ∑ m ∈ Finset.Icc 1 M, |c m| * ∑ k ∈ Finset.Icc 1 M, (β * t) ^ k * |x₀| ^ (m - k) * m.choose k := by
        rw [Finset.sum_comm]
        exact Finset.sum_congr rfl fun m _ => (Finset.mul_sum _ _ _).symm
    _ ≤ ∑ m ∈ Finset.Icc 1 M, |c m| * (t * β ^ m) := by
        refine Finset.sum_le_sum fun m hm => ?_
        obtain ⟨m1, mM⟩ := Finset.mem_Icc.mp hm
        refine mul_le_mul_of_nonneg_left ?_ (abs_nonneg _)
        have whole := add_pow (β * t) |x₀| m
        rw [Finset.sum_range_succ', pow_zero, one_mul, Nat.sub_zero, Nat.choose_zero_right, Nat.cast_one,
          mul_one] at whole
        have same : ∑ k ∈ Finset.Icc 1 M, (β * t) ^ k * |x₀| ^ (m - k) * m.choose k =
            ∑ k ∈ Finset.range m, (β * t) ^ (k + 1) * |x₀| ^ (m - (k + 1)) * m.choose (k + 1) := by
          rw [Finset.range_eq_Ico, Finset.sum_Ico_add' (fun k => (β * t) ^ k * |x₀| ^ (m - k) * m.choose k)]
          symm
          refine Finset.sum_subset (fun k hk => ?_) fun k hk out => ?_
          · simp only [Finset.mem_Ico, Finset.mem_Icc] at *; omega
          · simp only [Finset.mem_Ico, Finset.mem_Icc] at *
            rw [Nat.choose_eq_zero_of_lt (by omega)]; simp
        rw [same]
        obtain ⟨n, rfl⟩ := Nat.exists_eq_add_of_le' m1
        have := power_share hβ t0 (abs_nonneg x₀) hx n
        linarith
    _ = t * ∑ m ∈ Finset.Icc 1 M, |c m| * β ^ m := by
        rw [Finset.mul_sum]; exact Finset.sum_congr rfl fun m _ => by ring

/-- **A quotient.** `q / w` with `w = w₀ + Σ c_k x^k`, as on the sides of a triangle whose symmetry moves. If the
moving part of `w` stays below `κ w₀` on the ellipse, `κ < 1`, the rule leaves out at most
`8 ρ^−L Q / (w₀ (1 − κ))`, with `Q` the size of `q` there. -/
theorem quotient_moments_close {n d L : ℕ} (R : RuleError n) (hL : L + d = n + 1) {ρ : ℝ} (hρ : 1 < ρ)
    (r s : Finset ℕ) (q c : ℕ → ℝ) (w₀ κ : ℝ) (hw : 0 < w₀) (hκ : κ < 1) (moves : extent ρ s c ≤ κ * w₀)
    (f : ℝ → ℝ) (hf : Continuous f)
    (same : ∀ x : ℝ, |x| ≤ 1 → f x = (poly r q).eval x / (w₀ + (poly s c).eval x)) :
    |R.E (fun x => f x * (P d).eval x)| ≤ 8 / ρ ^ L * (extent ρ r q / (w₀ * (1 - κ))) := by
  set Q := extent ρ r q with hQ
  have Q0 : 0 ≤ Q := extent_nonneg hρ r q
  have e0 : 0 ≤ extent ρ s c := extent_nonneg hρ s c
  have κ0 : 0 ≤ κ := by
    by_contra h
    nlinarith [not_le.mp h]
  have κ1 : 0 < 1 - κ := by linarith
  refine rule_limit R hL hρ hf fun ε hε => ?_
  -- 1/w is a geometric series in −(moving part)/w₀
  obtain ⟨N, hN⟩ : ∃ N : ℕ, κ ^ N * (Q / (w₀ * (1 - κ))) ≤ ε := by
    have t := (tendsto_pow_atTop_nhds_zero_of_lt_one κ0 hκ).mul_const (Q / (w₀ * (1 - κ)))
    rw [zero_mul] at t
    obtain ⟨N, h⟩ := (t.eventually (gt_mem_nhds hε)).exists
    exact ⟨N, h.le⟩
  let term : ℕ → ℝ[X] := fun m => C ((-1) ^ m / w₀ ^ (m + 1)) * (poly s c ^ m * poly r q)
  refine ⟨∑ m ∈ Finset.range N, term m, ?_, ?_⟩
  · refine (Size.sum (Finset.range N) term (fun m => κ ^ m * (Q / w₀)) fun m _ => ?_).mono ?_
    · refine ((size_pow hρ s c (size_poly hρ r q) m).scale _).mono ?_
      rw [abs_div, abs_pow, abs_neg, abs_one, one_pow, abs_of_pos (by positivity : 0 < w₀ ^ (m + 1))]
      calc 1 / w₀ ^ (m + 1) * (extent ρ s c ^ m * Q) ≤ 1 / w₀ ^ (m + 1) * ((κ * w₀) ^ m * Q) := by gcongr
        _ = κ ^ m * (Q / w₀) := by rw [mul_pow]; field_simp; ring
    · rw [← Finset.sum_mul]
      have g : ∑ m ∈ Finset.range N, κ ^ m ≤ 1 / (1 - κ) := by
        rw [geom_sum_eq hκ.ne, ← neg_div_neg_eq, neg_sub, neg_sub]
        gcongr
        linarith [pow_nonneg κ0 N]
      calc (∑ m ∈ Finset.range N, κ ^ m) * (Q / w₀) ≤ 1 / (1 - κ) * (Q / w₀) := by gcongr
        _ = Q / (w₀ * (1 - κ)) := by field_simp
  · intro x hx
    set u := (poly s c).eval x with hu
    set v := (poly r q).eval x with hv
    have b1 := one_le_half_sum hρ
    have uB : |u| ≤ κ * w₀ := ((size_poly hρ s c).bound b1 hx).trans moves
    have vQ : |v| ≤ Q := (size_poly hρ r q).bound b1 hx
    have low : w₀ * (1 - κ) ≤ w₀ + u := by linarith [(abs_le.mp uB).1]
    have pos : 0 < w₀ + u := lt_of_lt_of_le (by positivity) low
    have e : (∑ m ∈ Finset.range N, term m).eval x = v / (w₀ + u) * (1 - (-u / w₀) ^ N) := by
      have t : ∀ m, (term m).eval x = v / w₀ * (-u / w₀) ^ m := by
        intro m
        simp only [term, eval_mul, eval_C, eval_pow, ← hu, ← hv]
        rw [div_pow, neg_pow u]; field_simp; ring
      rw [eval_finsetSum, Finset.sum_congr rfl fun m _ => t m, ← Finset.mul_sum, geom_sum_eq]
      · have : -u / w₀ - 1 = -((w₀ + u) / w₀) := by field_simp; ring
        rw [this]; field_simp; ring
      · intro h
        have : -u = w₀ := by field_simp at h; linarith
        linarith
    rw [same x hx, e]
    have : v / (w₀ + u) - v / (w₀ + u) * (1 - (-u / w₀) ^ N) = v / (w₀ + u) * (-u / w₀) ^ N := by ring
    rw [this, abs_mul, abs_div, abs_of_pos pos, abs_pow, abs_div, abs_neg, abs_of_pos hw]
    have r1 : |u| / w₀ ≤ κ := by rw [div_le_iff₀ hw]; exact uB
    calc |v| / (w₀ + u) * (|u| / w₀) ^ N ≤ Q / (w₀ * (1 - κ)) * κ ^ N := by gcongr
      _ ≤ ε := by rw [mul_comm]; exact hN

/-! ## 7. From a piece to its tick (`stretch` in `project.rs`) -/

/-- The coefficient of `P_j` in `x · Σ t_i P_i(x)`. -/
noncomputable def turned (t : ℕ → ℝ) (j : ℕ) : ℝ :=
  t (j - 1) * (j / (2 * j - 1)) + t (j + 1) * ((j + 1) / (2 * j + 3))

lemma x_mul_P (j : ℕ) (x : ℝ) :
    x * (P (j + 1)).eval x = ((j + 2) * (P (j + 2)).eval x + (j + 1) * (P j).eval x) / (2 * j + 3) := by
  have r := congrArg (eval x) (P_step j)
  simp only [eval_sub, eval_mul, eval_add, eval_natCast, eval_ofNat, eval_X, eval_one] at r
  rw [eq_div_iff (by positivity)]
  linear_combination -r

lemma x_mul_sum (t : ℕ → ℝ) (x : ℝ) (D : ℕ) :
    x * ∑ j ∈ Finset.range (D + 1), t j * (P j).eval x =
      ∑ j ∈ Finset.range (D + 1), turned t j * (P j).eval x
        + t D * ((D + 1) / (2 * D + 1)) * (P (D + 1)).eval x
        - t (D + 1) * ((D + 1) / (2 * D + 3)) * (P D).eval x := by
  induction D with
  | zero => simp [turned, P]; ring
  | succ D ih =>
    rw [Finset.sum_range_succ, mul_add, ih, Finset.sum_range_succ _ (D + 1)]
    have e := x_mul_P D x
    have e' : x * (t (D + 1) * (P (D + 1)).eval x) = t (D + 1) * (x * (P (D + 1)).eval x) := by ring
    rw [e', e, turned]
    push_cast
    have h1 : (2 * (D : ℝ) + 1) ≠ 0 := by positivity
    have h3 : (2 * (D : ℝ) + 3) ≠ 0 := by positivity
    have h5 : (2 * ((D : ℝ) + 1) + 3) ≠ 0 := by positivity
    have d1 : (2 * ((D : ℝ) + 1) - 1) = 2 * D + 1 := by ring
    have d2 : (2 * ((D : ℝ) + 1) + 1) = 2 * D + 3 := by ring
    rw [d1, d2]
    field_simp
    ring

/-- **The next row.** If two neighbouring Legendre polynomials of the tick are given by their coordinates on the
piece, `P_d(x₀ + l x) = Σ t_j P_j(x)`, the engine's recurrence gives the coordinates of the next one. So row `d`
of the matrix is exact for every `d`, any place `x₀` and any length `l`, and it ends at `j = d`. -/
theorem stretch_row (d D : ℕ) (x₀ l : ℝ) (t₀ t₁ : ℕ → ℝ) (e0 : t₁ D = 0) (e1 : t₁ (D + 1) = 0)
    (h0 : ∀ x, (P d).eval (x₀ + l * x) = ∑ j ∈ Finset.range (D + 1), t₀ j * (P j).eval x)
    (h1 : ∀ x, (P (d + 1)).eval (x₀ + l * x) = ∑ j ∈ Finset.range (D + 1), t₁ j * (P j).eval x) (x : ℝ) :
    (P (d + 2)).eval (x₀ + l * x) = ∑ j ∈ Finset.range (D + 1),
      ((2 * d + 3) / (d + 2) * (x₀ * t₁ j + l * turned t₁ j) - (d + 1) / (d + 2) * t₀ j) * (P j).eval x := by
  have s := x_mul_sum t₁ x D
  rw [e0, e1] at s
  simp only [zero_mul, add_zero, sub_zero] at s
  have split : ∑ j ∈ Finset.range (D + 1),
      ((2 * d + 3) / (d + 2) * (x₀ * t₁ j + l * turned t₁ j) - (d + 1) / (d + 2) * t₀ j) * (P j).eval x =
      (2 * d + 3) / (d + 2) * (x₀ * ∑ j ∈ Finset.range (D + 1), t₁ j * (P j).eval x
        + l * ∑ j ∈ Finset.range (D + 1), turned t₁ j * (P j).eval x)
      - (d + 1) / (d + 2) * ∑ j ∈ Finset.range (D + 1), t₀ j * (P j).eval x := by
    simp only [Finset.mul_sum, ← Finset.sum_add_distrib, ← Finset.sum_sub_distrib]
    exact Finset.sum_congr rfl fun j _ => by ring
  rw [split, ← s, ← h0, ← h1]
  simp only [P, eval_sub, eval_mul, eval_C, eval_X]
  ring

/-! ## 8. When the solver stops (`piece` in `network.rs`) -/

/-- If from here on every round shrinks the change by a factor `q < 1`, all that is left after the change
`step` is at most `q / (1 − q) · step`. -/
theorem rounds_left (K : ℕ → ℝ) (limit q step : ℝ) (q0 : 0 ≤ q) (q1 : q < 1)
    (first : |K 1 - K 0| ≤ step) (shrink : ∀ n, |K (n + 2) - K (n + 1)| ≤ q * |K (n + 1) - K n|)
    (lim : Filter.Tendsto K Filter.atTop (nhds limit)) : |K 1 - limit| ≤ q / (1 - q) * step := by
  have g : ∀ n, |K (n + 1) - K n| ≤ step * q ^ n := by
    intro n
    induction n with
    | zero => simpa using first
    | succ n ih => calc _ ≤ q * |K (n + 1) - K n| := shrink n
        _ ≤ q * (step * q ^ n) := by gcongr
        _ = step * q ^ (n + 1) := by ring
  have := dist_le_of_le_geometric_of_tendsto q step q1 (fun n => by
    rw [dist_comm, Real.dist_eq]; exact g n) lim 1
  rw [Real.dist_eq] at this
  calc _ ≤ step * q ^ 1 / (1 - q) := this
    _ = q / (1 - q) * step := by ring

#print axioms step_moments
#print axioms change_moments
#print axioms P_two_steps
#print axioms floor_counts_crossings
#print axioms high_is_floors
#print axioms triangle_corner
#print axioms triangle_wrap
#print axioms newton_lands
#print axioms kernel_folds
#print axioms spread_twice
#print axioms stages_fold
#print axioms sine_moments_exact
#print axioms parts_share
#print axioms quotient_moments_close
#print axioms stretch_row
#print axioms rounds_left

end CbSpmp.Bank
