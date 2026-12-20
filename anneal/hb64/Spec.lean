module
prelude
public import Trusted.MirSemantics

@[expose] public section

namespace Spec

open Trusted.MirAst Trusted.MirSemantics

/-- Stable MIR identity of `verify_targets::hb64_circular_pair_indices`. -/
def hbIdentity : String := "rust-path-v1::hb64_circular_pair_indices"

/-- A Rust `usize` runtime value holding the natural number `n`. -/
def usizeVal (n : Nat) : Val := .scalar ⟨.isize, false, BitVec.ofNat 128 n⟩

/-- Contract on the terminal outcome for entry arguments `(writeIdx, pairK)`:
the call returns normally (no panic / abort / unwind), leaves caller memory
untouched, and yields `(i_front, i_back)` with
* `i_front < 64` and `i_back < 64` (both indices are in bounds of the 64-slot
  ring), and
* `i_front ≠ i_back` (the two symmetric taps never alias), and
* `(i_front + i_back) mod 64 = (2 * writeIdx + 1) mod 64`, i.e. the pair is
  symmetric about the half-sample point `writeIdx + 1/2` independently of
  `pairK`. -/
def hbOutcomeOk (writeIdx : Nat) (cm : CallerMemory) : TerminalOut → Prop
  | .returned out =>
    out.callerMem = cm ∧
    ∃ iFront iBack : Nat,
      out.ret = .tuple [usizeVal iFront, usizeVal iBack] ∧
      iFront < 64 ∧ iBack < 64 ∧ iFront ≠ iBack ∧
      Nat.mod (iFront + iBack) 64 = Nat.mod (2 * writeIdx + 1) 64
  | .unwound _ => False
  | .aborted _ => False

/-- Property: for EVERY pair of `usize` inputs and every valid caller memory,
the captured body terminates (`¬ DivergesV2`), has a terminal behavior, never
faults (`WellFormedV2`, part of `SatisfiesPostV2`), and every terminal outcome
satisfies `hbOutcomeOk`. -/
noncomputable def hbPost (p : Program) : Prop :=
  match Trusted.MirSemantics.getElem? p.bodies 0 with
  | none => False
  | some body =>
    body.identity = hbIdentity ∧
    ∀ (writeIdx pairK : Nat) (cm : CallerMemory),
      writeIdx < Nat.pow 2 64 → pairK < Nat.pow 2 64 →
      validCallerMemory cm = true →
      ¬ DivergesV2 (entryProgForBody p 0) ⟨[usizeVal writeIdx, usizeVal pairK], cm⟩ ∧
      (∃ out, BehaviorV2 (entryProgForBody p 0) ⟨[usizeVal writeIdx, usizeVal pairK], cm⟩ out) ∧
      SatisfiesPostV2 (entryProgForBody p 0) ⟨[usizeVal writeIdx, usizeVal pairK], cm⟩
        (hbOutcomeOk writeIdx cm)

/-- `hb64_circular_pair_indices` is a safe `fn`: no caller precondition. -/
def safetyPre (_identity : String) (_q : Query) : Prop := True

noncomputable def specs : SpecsV2 := ⟨safetyPre, hbPost⟩

end Spec

end
