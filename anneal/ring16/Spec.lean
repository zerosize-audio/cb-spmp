module
prelude
public import Trusted.MirSemantics

@[expose] public section

namespace Spec

open Trusted.MirAst Trusted.MirSemantics

/-- Stable MIR identity of `verify_targets::ring16_simd_lane_offset`. -/
def ringIdentity : String := "rust-path-v1::ring16_simd_lane_offset"

/-- A Rust `usize` runtime value holding the natural number `n`. -/
def usizeVal (n : Nat) : Val := .scalar ⟨.isize, false, BitVec.ofNat 128 n⟩

/-- Caller obligation from the `# Safety` doc comment: the two `usize`
arguments `(d, vec_pair_idx)` satisfy `d < 8` and `vec_pair_idx < 8`.
Non-vacuous: admits exactly the 64 pairs in `0..8 × 0..8`. -/
def ringSafety (q : Query) : Prop :=
  ∃ d v : Nat, d < 8 ∧ v < 8 ∧ q.args = [usizeVal d, usizeVal v]

/-- Safety preconditions by body identity. Only `ring16_simd_lane_offset` is
`unsafe`; any other identity gets no admissible callers. -/
def safetyPre (identity : String) (q : Query) : Prop :=
  if identity = ringIdentity then ringSafety q else False

/-- Outcome contract for in-contract arguments `(d, v)`: normal return, caller
memory untouched, and the returned `usize` equals `d * 16 + v * 2` with the
two-lane `f64` load window ending in bounds of the 128-element table
(`ret + 2 ≤ 128`). -/
def ringOutcomeOk (d v : Nat) (cm : CallerMemory) : TerminalOut → Prop
  | .returned out =>
    out.callerMem = cm ∧
    ∃ r : Nat, out.ret = usizeVal r ∧ r = d * 16 + v * 2 ∧ r + 2 ≤ 128
  | .unwound _ => False
  | .aborted _ => False

/-- Property: for every in-contract `(d, v)` and every valid caller memory,
the captured body terminates, has a terminal behavior, never faults (no
`unchecked_*` UB: `WellFormedV2` is part of `SatisfiesPostV2`), and every
outcome satisfies `ringOutcomeOk`. -/
noncomputable def ringPost (p : Program) : Prop :=
  match Trusted.MirSemantics.getElem? p.bodies 0 with
  | none => False
  | some body =>
    body.identity = ringIdentity ∧ body.isUnsafe = true ∧
    ∀ (d v : Nat) (cm : CallerMemory),
      d < 8 → v < 8 → validCallerMemory cm = true →
      ¬ DivergesV2 (entryProgForBody p 0) ⟨[usizeVal d, usizeVal v], cm⟩ ∧
      (∃ out, BehaviorV2 (entryProgForBody p 0) ⟨[usizeVal d, usizeVal v], cm⟩ out) ∧
      SatisfiesPostV2 (entryProgForBody p 0) ⟨[usizeVal d, usizeVal v], cm⟩
        (ringOutcomeOk d v cm)

noncomputable def specs : SpecsV2 := ⟨safetyPre, ringPost⟩

end Spec

end
