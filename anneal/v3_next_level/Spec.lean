module
prelude
public import Trusted.MirSemantics

@[expose] public section

namespace Spec

open Trusted.MirAst Trusted.MirSemantics

/-- Stable MIR identity of `verify_targets::v3_next_level`. -/
def levelIdentity : String := "rust-path-v1::v3_next_level"

/-- A Rust `u32` runtime value holding the natural number `n`. -/
def u32Val (n : Nat) : Val := .scalar ⟨.i32, false, BitVec.ofNat 128 n⟩

/-- A Rust `usize` runtime value holding the natural number `n`. -/
def usizeVal (n : Nat) : Val := .scalar ⟨.isize, false, BitVec.ofNat 128 n⟩

/-- The effective cap: `min maxLevel 12`. -/
def capOf (maxLevel : Nat) : Nat := if maxLevel > 12 then 12 else maxLevel

/-- The current level clamped to the cap. -/
def lvlOf (level maxLevel : Nat) : Nat :=
  if level > capOf maxLevel then capOf maxLevel else level

/-- Contract for entry arguments `(level, maxLevel, finer, coarser)`, with
`cap = min maxLevel 12` and `lvl = min level cap`: the call returns normally, leaves caller
memory untouched, and yields `(r, n)` with
* `r ≤ cap` and `r ≤ 12` (the defect control never exceeds its cap, so the per-tick split
  count is bounded),
* `n = 2^r` (the shift never overflows: the span count is exactly `2^r`),
* `r = lvl ∨ r = lvl + 1 ∨ r + 1 = lvl` (at most one level per tick),
* `r = lvl + 1` only if `finer` (refine only when a defect exceeded its bound),
* `r + 1 = lvl` only if `coarser` and not `finer`, and
* `r = lvl` when neither flag is set. -/
def levelOutcomeOk (level maxLevel : Nat) (finer coarser : Bool) (cm : CallerMemory) :
    TerminalOut → Prop
  | .returned out =>
    out.callerMem = cm ∧
    ∃ r n : Nat,
      out.ret = .tuple [u32Val r, usizeVal n] ∧
      r ≤ capOf maxLevel ∧ r ≤ 12 ∧ n = 2 ^ r ∧
      (r = lvlOf level maxLevel ∨ r = lvlOf level maxLevel + 1 ∨
        r + 1 = lvlOf level maxLevel) ∧
      (r = lvlOf level maxLevel + 1 → finer = true) ∧
      (r + 1 = lvlOf level maxLevel → coarser = true ∧ finer = false) ∧
      (finer = false → coarser = false → r = lvlOf level maxLevel)
  | .unwound _ => False
  | .aborted _ => False

/-- For EVERY `u32` pair, EVERY pair of flags, and every valid caller memory, the body
terminates, has a terminal behaviour, never faults (no overflow, no shift overflow), and
satisfies `levelOutcomeOk`. -/
noncomputable def levelPost (p : Program) : Prop :=
  match Trusted.MirSemantics.getElem? p.bodies 0 with
  | none => False
  | some body =>
    body.identity = levelIdentity ∧
    ∀ (level maxLevel : Nat) (finer coarser : Bool) (cm : CallerMemory),
      level < Nat.pow 2 32 → maxLevel < Nat.pow 2 32 →
      validCallerMemory cm = true →
      ¬ DivergesV2 (entryProgForBody p 0)
          ⟨[u32Val level, u32Val maxLevel, .bool finer, .bool coarser], cm⟩ ∧
      (∃ out, BehaviorV2 (entryProgForBody p 0)
          ⟨[u32Val level, u32Val maxLevel, .bool finer, .bool coarser], cm⟩ out) ∧
      SatisfiesPostV2 (entryProgForBody p 0)
          ⟨[u32Val level, u32Val maxLevel, .bool finer, .bool coarser], cm⟩
        (levelOutcomeOk level maxLevel finer coarser cm)

/-- Safe `fn`: no caller precondition. -/
def safetyPre (_identity : String) (_q : Query) : Prop := True

noncomputable def specs : SpecsV2 := ⟨safetyPre, levelPost⟩

end Spec

end
