module
prelude
public import Trusted.MirSemantics

@[expose] public section

namespace Spec

open Trusted.MirAst Trusted.MirSemantics

/-- Stable MIR identity of `verify_targets::v3_ring_tap`. -/
def tapIdentity : String := "rust-path-v1::v3_ring_tap"

/-- A Rust `usize` runtime value holding the natural number `n`. -/
def usizeVal (n : Nat) : Val := .scalar ⟨.isize, false, BitVec.ofNat 128 n⟩

/-- Contract for entry arguments `(pos, m)`: the call returns normally, leaves caller
memory untouched, and yields `(row, slot)` with
* `row < 32` and `slot < 32` (both in bounds of the 32-row kernel and the 32-slot ring,
  which the AVX2/NEON kernels index with `get_unchecked`),
* `row = m mod 32` (the kernel row is the lag), and
* `(slot + row) mod 32 = pos mod 32` (the slot holds the tick `row` ticks before the
  newest, which sits at `pos`). -/
def tapOutcomeOk (pos m : Nat) (cm : CallerMemory) : TerminalOut → Prop
  | .returned out =>
    out.callerMem = cm ∧
    ∃ row slot : Nat,
      out.ret = .tuple [usizeVal row, usizeVal slot] ∧
      row < 32 ∧ slot < 32 ∧ row = m % 32 ∧ (slot + row) % 32 = pos % 32
  | .unwound _ => False
  | .aborted _ => False

/-- For EVERY pair of `usize` inputs and every valid caller memory the body terminates,
has a terminal behaviour, never faults, and satisfies `tapOutcomeOk`. -/
noncomputable def tapPost (p : Program) : Prop :=
  match Trusted.MirSemantics.getElem? p.bodies 0 with
  | none => False
  | some body =>
    body.identity = tapIdentity ∧
    ∀ (pos m : Nat) (cm : CallerMemory),
      pos < Nat.pow 2 64 → m < Nat.pow 2 64 →
      validCallerMemory cm = true →
      ¬ DivergesV2 (entryProgForBody p 0) ⟨[usizeVal pos, usizeVal m], cm⟩ ∧
      (∃ out, BehaviorV2 (entryProgForBody p 0) ⟨[usizeVal pos, usizeVal m], cm⟩ out) ∧
      SatisfiesPostV2 (entryProgForBody p 0) ⟨[usizeVal pos, usizeVal m], cm⟩
        (tapOutcomeOk pos m cm)

/-- Safe `fn`: no caller precondition. -/
def safetyPre (_identity : String) (_q : Query) : Prop := True

noncomputable def specs : SpecsV2 := ⟨safetyPre, tapPost⟩

end Spec

end
