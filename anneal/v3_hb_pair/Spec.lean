module
prelude
public import Trusted.MirSemantics

@[expose] public section

namespace Spec

open Trusted.MirAst Trusted.MirSemantics

/-- Stable MIR identity of `verify_targets::v3_hb_pair`. -/
def pairIdentity : String := "rust-path-v1::v3_hb_pair"

/-- A Rust `usize` runtime value holding the natural number `n`. -/
def usizeVal (n : Nat) : Val := .scalar ⟨.isize, false, BitVec.ofNat 128 n⟩

/-- Contract for entry arguments `(ypos, k)`, with `k' = k mod 128`: the call returns
normally, leaves caller memory untouched, and yields `(lo, hi)` with
* `lo < 512` and `hi < 512` (in bounds of the bank's twice-stored 512-entry history), and
* `(lo + (127 − k') + 1) mod 256 = ypos mod 256` and
  `(hi + (127 + k') + 1) mod 256 = ypos mod 256`: `lo` and `hi` hold the samples
  `127 − k'` and `127 + k'` ticks before the newest (written at `ypos − 1`), the two taps
  of the 255-tap halfband symmetric about its centre 127. -/
def pairOutcomeOk (ypos k : Nat) (cm : CallerMemory) : TerminalOut → Prop
  | .returned out =>
    out.callerMem = cm ∧
    ∃ lo hi : Nat,
      out.ret = .tuple [usizeVal lo, usizeVal hi] ∧
      lo < 512 ∧ hi < 512 ∧
      (lo + (127 - k % 128) + 1) % 256 = ypos % 256 ∧
      (hi + (127 + k % 128) + 1) % 256 = ypos % 256
  | .unwound _ => False
  | .aborted _ => False

/-- For EVERY pair of `usize` inputs and every valid caller memory the body terminates,
has a terminal behaviour, never faults, and satisfies `pairOutcomeOk`. -/
noncomputable def pairPost (p : Program) : Prop :=
  match Trusted.MirSemantics.getElem? p.bodies 0 with
  | none => False
  | some body =>
    body.identity = pairIdentity ∧
    ∀ (ypos k : Nat) (cm : CallerMemory),
      ypos < Nat.pow 2 64 → k < Nat.pow 2 64 →
      validCallerMemory cm = true →
      ¬ DivergesV2 (entryProgForBody p 0) ⟨[usizeVal ypos, usizeVal k], cm⟩ ∧
      (∃ out, BehaviorV2 (entryProgForBody p 0) ⟨[usizeVal ypos, usizeVal k], cm⟩ out) ∧
      SatisfiesPostV2 (entryProgForBody p 0) ⟨[usizeVal ypos, usizeVal k], cm⟩
        (pairOutcomeOk ypos k cm)

/-- Safe `fn`: no caller precondition. -/
def safetyPre (_identity : String) (_q : Query) : Prop := True

noncomputable def specs : SpecsV2 := ⟨safetyPre, pairPost⟩

end Spec

end
