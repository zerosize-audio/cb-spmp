module
prelude
public import Expected
import Init.Omega
import Init.Data.Nat.Bitwise.Lemmas
import Init.Data.BitVec.Lemmas
import Anneal.MirSymExec.V2
import Anneal.MirWp.Scalars

open Trusted.MirAst Trusted.MirSemantics Anneal.MirSymExec.V2 Anneal.MirWp

namespace Proof
open Spec

/-! ## Scalar arithmetic of the shipped body -/

theorem mod32 : intWidthModulus .i32 = 4294967296 := rfl
theorem modIsize : intWidthModulus .isize = 18446744073709551616 := rfl

theorem toNat128 {n : Nat} (h : n < 18446744073709551616) :
    (BitVec.ofNat 128 n).toNat = n := by
  change n % (2 ^ 128) = n
  apply Nat.mod_eq_of_lt; omega

theorem dec32 {n : Nat} (h : n < 4294967296) :
    decodeScalar ⟨.i32, false, BitVec.ofNat 128 n⟩ = Int.ofNat n := by
  rw [decodeScalar_unsigned_of_lt (by rw [mod32, toNat128 (by omega)]; exact h), toNat128 (by omega)]

theorem gt32 {a b : Nat} (ha : a < 4294967296) (hb : b < 4294967296) :
    valBinOp? .gt (u32Val a) (u32Val b) = some (.bool (decide (a > b))) := by
  unfold valBinOp? u32Val
  rw [(evalBinOp_cmp_eq .i32 false _ _).2.2.2.2.1, dec32 ha, dec32 hb]
  simp only [Option.some.injEq, Val.bool.injEq, decide_eq_decide]
  exact Int.ofNat_lt

theorem lt32 {a b : Nat} (ha : a < 4294967296) (hb : b < 4294967296) :
    valBinOp? .lt (u32Val a) (u32Val b) = some (.bool (decide (a < b))) := by
  unfold valBinOp? u32Val
  rw [(evalBinOp_cmp_eq .i32 false _ _).2.2.1, dec32 ha, dec32 hb]
  simp only [Option.some.injEq, Val.bool.injEq, decide_eq_decide]
  exact Int.ofNat_lt

theorem add32 {a b : Nat} (ha : a < 4294967296) (hb : b < 4294967296) :
    valBinOp? .add (u32Val a) (u32Val b) = some (u32Val ((a + b) % 4294967296)) := by
  unfold valBinOp? u32Val
  rw [evalBinOp_add_unsigned_eq .i32 (by rw [mod32, toNat128 (by omega)]; exact ha)
    (by rw [mod32, toNat128 (by omega)]; exact hb), toNat128 (by omega), toNat128 (by omega), mod32]
  rfl

theorem sub32 {a b : Nat} (ha : a < 4294967296) (hb : b < 4294967296) :
    valBinOp? .sub (u32Val a) (u32Val b) =
      some (u32Val ((a + (4294967296 - b)) % 4294967296)) := by
  unfold valBinOp? u32Val
  rw [evalBinOp_sub_unsigned_eq .i32 (by rw [mod32, toNat128 (by omega)]; exact ha)
    (by rw [mod32, toNat128 (by omega)]; exact hb), toNat128 (by omega), toNat128 (by omega), mod32]
  rfl

theorem shl1 {r : Nat} (hr : r < 4294967296) :
    valBinOp? .shl (usizeVal 1) (u32Val r) =
      some (usizeVal (Nat.shiftLeft 1 (r % 64) % 18446744073709551616)) := by
  unfold valBinOp? usizeVal u32Val
  rw [evalBinOp_shl_unsigned_eq .isize .i32 (by rw [modIsize, toNat128 (by omega)]; decide)
    (by rw [mod32, toNat128 (by omega)]; exact hr), toNat128 (by omega), toNat128 (by omega), modIsize]
  rfl

theorem pow_small {r : Nat} (h : r ≤ 12) :
    Nat.shiftLeft 1 (r % 64) % 18446744073709551616 = 2 ^ r := by
  rw [Nat.mod_eq_of_lt (by omega : r < 64)]
  change (1 <<< r) % _ = _
  rw [Nat.shiftLeft_eq, Nat.one_mul]
  apply Nat.mod_eq_of_lt
  calc 2 ^ r ≤ 2 ^ 12 := Nat.pow_le_pow_right (by decide) h
    _ < 18446744073709551616 := by decide

/-! ## Value typing -/

theorem trunc_of_lt {w : IntWidth} {n : Nat} (h128 : n < 18446744073709551616)
    (h : n < intWidthModulus w) :
    truncateBits w (BitVec.ofNat 128 n) = BitVec.ofNat 128 n :=
  truncateBits_of_toNat_lt (by rw [toNat128 h128]; exact h)

theorem ck32 {n : Nat} (h : n < 4294967296) :
    checkValV2 (u32Val n) (.int .i32 false) = true := by
  unfold u32Val checkValV2 checkVal Val.ty?
  dsimp only
  have hwf : ScalarVal.wf ⟨.i32, false, BitVec.ofNat 128 n⟩ = true := by
    unfold ScalarVal.wf; dsimp only
    rw [trunc_of_lt (by omega) (by rw [mod32]; exact h)]; exact beq_self_eq_true _
  rw [hwf]; rfl

theorem ckU {n : Nat} (h : n < 18446744073709551616) :
    checkValV2 (usizeVal n) (.int .isize false) = true := by
  unfold usizeVal checkValV2 checkVal Val.ty?
  dsimp only
  have hwf : ScalarVal.wf ⟨.isize, false, BitVec.ofNat 128 n⟩ = true := by
    unfold ScalarVal.wf; dsimp only
    rw [trunc_of_lt h (by rw [modIsize]; exact h)]; exact beq_self_eq_true _
  rw [hwf]; rfl

theorem ckB (b : Bool) : checkValV2 (.bool b) .bool = true := rfl

abbrev retTy : MirTy := .struct_ ⟨3085280262, 16, 3, [0, 8]⟩
  [.int .i32 false, .int .isize false]

theorem ckStruct {a b : Nat} (ha : a < 4294967296) (hb : b < 18446744073709551616) :
    checkValV2 (.tuple [u32Val a, usizeVal b]) retTy = true := by
  change (checkValV2 (u32Val a) (.int .i32 false) &&
    (checkValV2 (usizeVal b) (.int .isize false) && true)) = true
  rw [ck32 ha, ckU hb]; rfl

/-! ## Symbolic evaluation helpers -/

theorem evB {args : List Val} {base : MemoryState} {op : BinOp} {l r : SymValV2} {lv rv : Val}
    (hl : l.evalFrom args base = some lv) (hr : r.evalFrom args base = some rv) :
    (SymValV2.binOp op l r).evalFrom args base = valBinOp? op lv rv := by
  rw [SymValV2.evalFrom_binOp, hl, hr]

theorem evStruct {args : List Val} {base : MemoryState} {ty : MirTy} {a b : SymValV2}
    {va vb : Val} (ha : a.evalFrom args base = some va) (hb : b.evalFrom args base = some vb) :
    (SymValV2.structVal ty [a, b]).evalFrom args base = some (.tuple [va, vb]) := by
  rw [SymValV2.evalFrom_structVal]
  unfold evalSymValsV2From
  dsimp only [List.foldr]
  rw [ha, hb]

/-! ## The reference function (the Rust body, transcribed) -/

def nlR (L M : Nat) : Bool → Bool → Nat
  | true, _ => if lvlOf L M < capOf M then lvlOf L M + 1 else lvlOf L M
  | false, true => if lvlOf L M > 0 then lvlOf L M - 1 else lvlOf L M
  | false, false => lvlOf L M

abbrev nlOut (L M : Nat) (F C : Bool) (cm : CallerMemory) : TerminalOut :=
  .returned ⟨.tuple [u32Val (nlR L M F C), usizeVal (2 ^ nlR L M F C)], cm⟩

theorem post_of {L M v : Nat} {F C : Bool} {cm : CallerMemory}
    (h1 : v = nlR L M F C) (h12 : v ≤ 12) :
    (.returned ⟨.tuple [u32Val v, usizeVal (Nat.shiftLeft 1 (v % 64) % 18446744073709551616)], cm⟩
      : TerminalOut) = nlOut L M F C cm := by
  rw [pow_small h12, h1]

/-! ## Tree verification-condition combinators -/

theorem hsplit {p : Program} {q : Query} {base : MemoryState} {post : TerminalOut → Prop}
    {cb : BasicBlockId → FrameState → MemoryState → Prop}
    {cc : DefId → List Val → LocalId → BasicBlockId → FrameState → MemoryState → Prop}
    {cond : SymValV2} {obs : List SymObligationV2} {tf tt : SymTreeV2} (c : Bool)
    (hObs : symObligationsHoldV2From q.args base obs)
    (hc : cond.evalFrom q.args base = some (.bool c))
    (hf : c = false → SymTreeHoldsV2From p q base post cb cc tf)
    (ht : c = true → SymTreeHoldsV2From p q base post cb cc tt) :
    SymTreeHoldsV2From p q base post cb cc (.splitBool cond obs tf tt) :=
  ⟨hObs, c, hc, hf, ht⟩

theorem hret {p : Program} {L M : Nat} {F C : Bool} {cm : CallerMemory}
    {cb : BasicBlockId → FrameState → MemoryState → Prop}
    {cc : DefId → List Val → LocalId → BasicBlockId → FrameState → MemoryState → Prop}
    {val : SymValV2} {obs : List SymObligationV2} {a b : Nat}
    (hCM : validCallerMemory cm = true)
    (hObs : symObligationsHoldV2 [u32Val L, u32Val M, .bool F, .bool C] cm obs)
    (hEv : val.evalFrom [u32Val L, u32Val M, .bool F, .bool C] (entryMemoryWithCaller cm)
      = some (.tuple [u32Val a, usizeVal b]))
    (hPost : (.returned ⟨.tuple [u32Val a, usizeVal b], cm⟩ : TerminalOut) = nlOut L M F C cm) :
    SymTreeHoldsV2 p ⟨[u32Val L, u32Val M, .bool F, .bool C], cm⟩
      (fun o => o = nlOut L M F C cm) cb cc (.ret retTy val obs .entry) :=
  SymTreeHoldsV2.ret_entry hObs hCM hEv rfl rfl hPost

