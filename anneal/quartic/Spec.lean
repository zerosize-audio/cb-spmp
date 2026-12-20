module
prelude
public import Trusted.MirSemantics

@[expose] public section

namespace Spec

open Trusted.MirAst Trusted.MirSemantics

/-- Stable MIR identity of
`verify_targets::exact_quartic_legendre_moments_scaled315`. -/
def quarticIdentity : String := "rust-path-v1::exact_quartic_legendre_moments_scaled315"

/-- `sv` is a well-formed Rust `i64` runtime value. Its mathematical value is
`decodeScalar sv` (two's complement), ranging over all of `[-2^63, 2^63)`. -/
def isI64 (sv : ScalarVal) : Prop :=
  sv.width = .i64 ∧ sv.signed = true ∧ sv.wf = true

/-- `sv` is a Rust `i128` runtime value whose mathematical (two's-complement)
value is exactly the integer `x`. Because `decodeScalar` of an `i128` lies in
`[-2^127, 2^127)`, this also certifies that `x` was representable, i.e. that no
`i128` overflow/wrap-around happened. -/
def isI128Of (sv : ScalarVal) (x : Int) : Prop :=
  sv.width = .i128 ∧ sv.signed = true ∧ decodeScalar sv = x

/-- Outcome contract for inputs with mathematical values `b0..b4`
(the quartic `f(ξ) = b0 + b1 ξ + b2 ξ² + b3 ξ³ + b4 ξ⁴`):
normal return, caller memory untouched, and the five returned `i128`s
`(m0, .., m4)` are EXACTLY (as integers, no wrap-around) the 315-scaled
Legendre moments
* `m0 = 315 b0 + 105 b2 + 63 b4`, `m1 = 105 b1 + 63 b3`,
  `m2 = 42 b2 + 36 b4`, `m3 = 18 b3`, `m4 = 8 b4`;
and, stated separately as the behavioural consequences callers rely on,
* DC conservation: `b1 = b2 = b3 = b4 = 0 → (m0, .., m4) = (315 b0, 0, 0, 0, 0)`;
* parity separation: `b1 = b3 = 0 → m1 = 0 ∧ m3 = 0` (even input has no odd
  moments), and `b0 = b2 = b4 = 0 → m0 = 0 ∧ m2 = 0 ∧ m4 = 0` (odd input has
  no even moments). -/
def quarticOutcomeOk (b0 b1 b2 b3 b4 : Int) (cm : CallerMemory) : TerminalOut → Prop
  | .returned out =>
    out.callerMem = cm ∧
    ∃ (r0 r1 r2 r3 r4 : ScalarVal) (m0 m1 m2 m3 m4 : Int),
      out.ret = .tuple [.scalar r0, .scalar r1, .scalar r2, .scalar r3, .scalar r4] ∧
      isI128Of r0 m0 ∧ isI128Of r1 m1 ∧ isI128Of r2 m2 ∧ isI128Of r3 m3 ∧ isI128Of r4 m4 ∧
      m0 = 315 * b0 + 105 * b2 + 63 * b4 ∧
      m1 = 105 * b1 + 63 * b3 ∧
      m2 = 42 * b2 + 36 * b4 ∧
      m3 = 18 * b3 ∧
      m4 = 8 * b4 ∧
      ((b1 = 0 ∧ b2 = 0 ∧ b3 = 0 ∧ b4 = 0) →
        (m0 = 315 * b0 ∧ m1 = 0 ∧ m2 = 0 ∧ m3 = 0 ∧ m4 = 0)) ∧
      ((b1 = 0 ∧ b3 = 0) → (m1 = 0 ∧ m3 = 0)) ∧
      ((b0 = 0 ∧ b2 = 0 ∧ b4 = 0) → (m0 = 0 ∧ m2 = 0 ∧ m4 = 0))
  | .unwound _ => False
  | .aborted _ => False

/-- Property: for ALL five `i64` inputs and every valid caller memory, the
captured body terminates, has a terminal behavior, never faults, and every
outcome satisfies `quarticOutcomeOk`. -/
noncomputable def quarticPost (p : Program) : Prop :=
  match Trusted.MirSemantics.getElem? p.bodies 0 with
  | none => False
  | some body =>
    body.identity = quarticIdentity ∧
    ∀ (s0 s1 s2 s3 s4 : ScalarVal) (cm : CallerMemory),
      isI64 s0 → isI64 s1 → isI64 s2 → isI64 s3 → isI64 s4 →
      validCallerMemory cm = true →
      ¬ DivergesV2 (entryProgForBody p 0)
          ⟨[.scalar s0, .scalar s1, .scalar s2, .scalar s3, .scalar s4], cm⟩ ∧
      (∃ out, BehaviorV2 (entryProgForBody p 0)
          ⟨[.scalar s0, .scalar s1, .scalar s2, .scalar s3, .scalar s4], cm⟩ out) ∧
      SatisfiesPostV2 (entryProgForBody p 0)
        ⟨[.scalar s0, .scalar s1, .scalar s2, .scalar s3, .scalar s4], cm⟩
        (quarticOutcomeOk (decodeScalar s0) (decodeScalar s1) (decodeScalar s2)
          (decodeScalar s3) (decodeScalar s4) cm)

/-- Safe `fn`: no caller precondition. -/
def safetyPre (_identity : String) (_q : Query) : Prop := True

noncomputable def specs : SpecsV2 := ⟨safetyPre, quarticPost⟩

end Spec

end
