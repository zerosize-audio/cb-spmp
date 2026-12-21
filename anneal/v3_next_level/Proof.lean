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
    valBinOp? .gt (Spec.u32Val a) (Spec.u32Val b) = some (.bool (decide (a > b))) := by
  unfold valBinOp? Spec.u32Val
  rw [(evalBinOp_cmp_eq .i32 false _ _).2.2.2.2.1, dec32 ha, dec32 hb]
  simp only [Option.some.injEq, Val.bool.injEq, decide_eq_decide]
  exact Int.ofNat_lt

theorem lt32 {a b : Nat} (ha : a < 4294967296) (hb : b < 4294967296) :
    valBinOp? .lt (Spec.u32Val a) (Spec.u32Val b) = some (.bool (decide (a < b))) := by
  unfold valBinOp? Spec.u32Val
  rw [(evalBinOp_cmp_eq .i32 false _ _).2.2.1, dec32 ha, dec32 hb]
  simp only [Option.some.injEq, Val.bool.injEq, decide_eq_decide]
  exact Int.ofNat_lt

theorem add32 {a b : Nat} (ha : a < 4294967296) (hb : b < 4294967296) :
    valBinOp? .add (Spec.u32Val a) (Spec.u32Val b) = some (Spec.u32Val ((a + b) % 4294967296)) := by
  unfold valBinOp? Spec.u32Val
  rw [evalBinOp_add_unsigned_eq .i32 (by rw [mod32, toNat128 (by omega)]; exact ha)
    (by rw [mod32, toNat128 (by omega)]; exact hb), toNat128 (by omega), toNat128 (by omega), mod32]
  rfl

theorem sub32 {a b : Nat} (ha : a < 4294967296) (hb : b < 4294967296) :
    valBinOp? .sub (Spec.u32Val a) (Spec.u32Val b) =
      some (Spec.u32Val ((a + (4294967296 - b)) % 4294967296)) := by
  unfold valBinOp? Spec.u32Val
  rw [evalBinOp_sub_unsigned_eq .i32 (by rw [mod32, toNat128 (by omega)]; exact ha)
    (by rw [mod32, toNat128 (by omega)]; exact hb), toNat128 (by omega), toNat128 (by omega), mod32]
  rfl

theorem shl1 {r : Nat} (hr : r < 4294967296) :
    valBinOp? .shl (usizeVal 1) (Spec.u32Val r) =
      some (usizeVal (Nat.shiftLeft 1 (r % 64) % 18446744073709551616)) := by
  unfold valBinOp? usizeVal Spec.u32Val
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
    checkValV2 (Spec.u32Val n) (.int .i32 false) = true := by
  unfold Spec.u32Val checkValV2 checkVal Val.ty?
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
    checkValV2 (.tuple [Spec.u32Val a, usizeVal b]) retTy = true := by
  change (checkValV2 (Spec.u32Val a) (.int .i32 false) &&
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
  .returned ⟨.tuple [Spec.u32Val (nlR L M F C), usizeVal (2 ^ nlR L M F C)], cm⟩

theorem post_of {L M v : Nat} {F C : Bool} {cm : CallerMemory}
    (h1 : v = nlR L M F C) (h12 : v ≤ 12) :
    (.returned ⟨.tuple [Spec.u32Val v, usizeVal (Nat.shiftLeft 1 (v % 64) % 18446744073709551616)], cm⟩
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
    (hObs : symObligationsHoldV2 [Spec.u32Val L, Spec.u32Val M, .bool F, .bool C] cm obs)
    (hEv : val.evalFrom [Spec.u32Val L, Spec.u32Val M, .bool F, .bool C] (entryMemoryWithCaller cm)
      = some (.tuple [Spec.u32Val a, usizeVal b]))
    (hPost : (.returned ⟨.tuple [Spec.u32Val a, usizeVal b], cm⟩ : TerminalOut) = nlOut L M F C cm) :
    SymTreeHoldsV2 p ⟨[Spec.u32Val L, Spec.u32Val M, .bool F, .bool C], cm⟩
      (fun o => o = nlOut L M F C cm) cb cc (.ret retTy val obs .entry) :=
  SymTreeHoldsV2.ret_entry hObs hCM hEv rfl rfl hPost

set_option maxRecDepth 100000

abbrev nlTree : SymTreeV2 :=
(SymTreeV2.splitBool
    (SymValV2.binOp BinOp.gt (SymValV2.arg 1)
      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12)))))
    [SymObligationV2.checkVal (SymValV2.arg 1) (MirTy.int IntWidth.i32 false),
      SymObligationV2.checkVal
        (SymValV2.binOp BinOp.gt (SymValV2.arg 1)
          (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12)))))
        MirTy.bool]
    (SymTreeV2.splitBool (SymValV2.binOp BinOp.gt (SymValV2.arg 0) (SymValV2.arg 1))
      [SymObligationV2.checkVal (SymValV2.arg 1) (MirTy.int IntWidth.i32 false),
        SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
        SymObligationV2.checkVal (SymValV2.arg 1) (MirTy.int IntWidth.i32 false),
        SymObligationV2.checkVal (SymValV2.binOp BinOp.gt (SymValV2.arg 0) (SymValV2.arg 1)) MirTy.bool]
      (SymTreeV2.splitBool (SymValV2.arg 2)
        [SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
          SymObligationV2.checkVal (SymValV2.arg 2) MirTy.bool]
        (SymTreeV2.splitBool (SymValV2.arg 3) [SymObligationV2.checkVal (SymValV2.arg 3) MirTy.bool]
          (SymTreeV2.ret
            (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
              [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
            (SymValV2.structVal
              (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
              [SymValV2.arg 0,
                SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.arg 0)])
            [SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.arg 0))
                (MirTy.int IntWidth.isize false),
              SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.arg 0))
                (MirTy.int IntWidth.isize false),
              SymObligationV2.checkVal
                (SymValV2.structVal
                  (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                    [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                  [SymValV2.arg 0,
                    SymValV2.binOp BinOp.shl
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                      (SymValV2.arg 0)])
                (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                  [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])])
          (SymTreeV2.splitBool
            (SymValV2.binOp BinOp.gt (SymValV2.arg 0)
              (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 0)))))
            [SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.gt (SymValV2.arg 0)
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 0)))))
                MirTy.bool]
            (SymTreeV2.ret
              (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
              (SymValV2.structVal
                (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                  [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                [SymValV2.arg 0,
                  SymValV2.binOp BinOp.shl
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                    (SymValV2.arg 0)])
              [SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.shl
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                    (SymValV2.arg 0))
                  (MirTy.int IntWidth.isize false),
                SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.shl
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                    (SymValV2.arg 0))
                  (MirTy.int IntWidth.isize false),
                SymObligationV2.checkVal
                  (SymValV2.structVal
                    (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                      [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                    [SymValV2.arg 0,
                      SymValV2.binOp BinOp.shl
                        (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                        (SymValV2.arg 0)])
                  (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                    [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])])
            (SymTreeV2.ret
              (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
              (SymValV2.structVal
                (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                  [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                [SymValV2.binOp BinOp.sub (SymValV2.arg 0)
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))),
                  SymValV2.binOp BinOp.shl
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                    (SymValV2.binOp BinOp.sub (SymValV2.arg 0)
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))])
              [SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.sub (SymValV2.arg 0)
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                  (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.sub (SymValV2.arg 0)
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                  (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.sub (SymValV2.arg 0)
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                  (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.shl
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                    (SymValV2.binOp BinOp.sub (SymValV2.arg 0)
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1))))))
                  (MirTy.int IntWidth.isize false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.sub (SymValV2.arg 0)
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                  (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.shl
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                    (SymValV2.binOp BinOp.sub (SymValV2.arg 0)
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1))))))
                  (MirTy.int IntWidth.isize false),
                SymObligationV2.checkVal
                  (SymValV2.structVal
                    (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                      [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                    [SymValV2.binOp BinOp.sub (SymValV2.arg 0)
                        (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))),
                      SymValV2.binOp BinOp.shl
                        (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                        (SymValV2.binOp BinOp.sub (SymValV2.arg 0)
                          (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))])
                  (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                    [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])])))
        (SymTreeV2.splitBool (SymValV2.binOp BinOp.lt (SymValV2.arg 0) (SymValV2.arg 1))
          [SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
            SymObligationV2.checkVal (SymValV2.arg 1) (MirTy.int IntWidth.i32 false),
            SymObligationV2.checkVal (SymValV2.binOp BinOp.lt (SymValV2.arg 0) (SymValV2.arg 1)) MirTy.bool]
          (SymTreeV2.ret
            (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
              [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
            (SymValV2.structVal
              (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
              [SymValV2.arg 0,
                SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.arg 0)])
            [SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.arg 0))
                (MirTy.int IntWidth.isize false),
              SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.arg 0))
                (MirTy.int IntWidth.isize false),
              SymObligationV2.checkVal
                (SymValV2.structVal
                  (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                    [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                  [SymValV2.arg 0,
                    SymValV2.binOp BinOp.shl
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                      (SymValV2.arg 0)])
                (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                  [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])])
          (SymTreeV2.ret
            (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
              [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
            (SymValV2.structVal
              (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
              [SymValV2.binOp BinOp.add (SymValV2.arg 0)
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))),
                SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.binOp BinOp.add (SymValV2.arg 0)
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))])
            [SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.add (SymValV2.arg 0)
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.add (SymValV2.arg 0)
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.add (SymValV2.arg 0)
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.binOp BinOp.add (SymValV2.arg 0)
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1))))))
                (MirTy.int IntWidth.isize false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.add (SymValV2.arg 0)
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.binOp BinOp.add (SymValV2.arg 0)
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1))))))
                (MirTy.int IntWidth.isize false),
              SymObligationV2.checkVal
                (SymValV2.structVal
                  (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                    [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                  [SymValV2.binOp BinOp.add (SymValV2.arg 0)
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))),
                    SymValV2.binOp BinOp.shl
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                      (SymValV2.binOp BinOp.add (SymValV2.arg 0)
                        (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))])
                (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                  [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])])))
      (SymTreeV2.splitBool (SymValV2.arg 2)
        [SymObligationV2.checkVal (SymValV2.arg 1) (MirTy.int IntWidth.i32 false),
          SymObligationV2.checkVal (SymValV2.arg 2) MirTy.bool]
        (SymTreeV2.splitBool (SymValV2.arg 3) [SymObligationV2.checkVal (SymValV2.arg 3) MirTy.bool]
          (SymTreeV2.ret
            (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
              [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
            (SymValV2.structVal
              (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
              [SymValV2.arg 1,
                SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.arg 1)])
            [SymObligationV2.checkVal (SymValV2.arg 1) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal (SymValV2.arg 1) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal (SymValV2.arg 1) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.arg 1))
                (MirTy.int IntWidth.isize false),
              SymObligationV2.checkVal (SymValV2.arg 1) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.arg 1))
                (MirTy.int IntWidth.isize false),
              SymObligationV2.checkVal
                (SymValV2.structVal
                  (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                    [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                  [SymValV2.arg 1,
                    SymValV2.binOp BinOp.shl
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                      (SymValV2.arg 1)])
                (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                  [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])])
          (SymTreeV2.splitBool
            (SymValV2.binOp BinOp.gt (SymValV2.arg 1)
              (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 0)))))
            [SymObligationV2.checkVal (SymValV2.arg 1) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.gt (SymValV2.arg 1)
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 0)))))
                MirTy.bool]
            (SymTreeV2.ret
              (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
              (SymValV2.structVal
                (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                  [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                [SymValV2.arg 1,
                  SymValV2.binOp BinOp.shl
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                    (SymValV2.arg 1)])
              [SymObligationV2.checkVal (SymValV2.arg 1) (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal (SymValV2.arg 1) (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal (SymValV2.arg 1) (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.shl
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                    (SymValV2.arg 1))
                  (MirTy.int IntWidth.isize false),
                SymObligationV2.checkVal (SymValV2.arg 1) (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.shl
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                    (SymValV2.arg 1))
                  (MirTy.int IntWidth.isize false),
                SymObligationV2.checkVal
                  (SymValV2.structVal
                    (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                      [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                    [SymValV2.arg 1,
                      SymValV2.binOp BinOp.shl
                        (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                        (SymValV2.arg 1)])
                  (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                    [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])])
            (SymTreeV2.ret
              (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
              (SymValV2.structVal
                (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                  [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                [SymValV2.binOp BinOp.sub (SymValV2.arg 1)
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))),
                  SymValV2.binOp BinOp.shl
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                    (SymValV2.binOp BinOp.sub (SymValV2.arg 1)
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))])
              [SymObligationV2.checkVal (SymValV2.arg 1) (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.sub (SymValV2.arg 1)
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                  (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.sub (SymValV2.arg 1)
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                  (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.sub (SymValV2.arg 1)
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                  (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.shl
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                    (SymValV2.binOp BinOp.sub (SymValV2.arg 1)
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1))))))
                  (MirTy.int IntWidth.isize false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.sub (SymValV2.arg 1)
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                  (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.shl
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                    (SymValV2.binOp BinOp.sub (SymValV2.arg 1)
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1))))))
                  (MirTy.int IntWidth.isize false),
                SymObligationV2.checkVal
                  (SymValV2.structVal
                    (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                      [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                    [SymValV2.binOp BinOp.sub (SymValV2.arg 1)
                        (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))),
                      SymValV2.binOp BinOp.shl
                        (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                        (SymValV2.binOp BinOp.sub (SymValV2.arg 1)
                          (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))])
                  (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                    [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])])))
        (SymTreeV2.splitBool (SymValV2.binOp BinOp.lt (SymValV2.arg 1) (SymValV2.arg 1))
          [SymObligationV2.checkVal (SymValV2.arg 1) (MirTy.int IntWidth.i32 false),
            SymObligationV2.checkVal (SymValV2.arg 1) (MirTy.int IntWidth.i32 false),
            SymObligationV2.checkVal (SymValV2.binOp BinOp.lt (SymValV2.arg 1) (SymValV2.arg 1)) MirTy.bool]
          (SymTreeV2.ret
            (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
              [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
            (SymValV2.structVal
              (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
              [SymValV2.arg 1,
                SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.arg 1)])
            [SymObligationV2.checkVal (SymValV2.arg 1) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal (SymValV2.arg 1) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal (SymValV2.arg 1) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.arg 1))
                (MirTy.int IntWidth.isize false),
              SymObligationV2.checkVal (SymValV2.arg 1) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.arg 1))
                (MirTy.int IntWidth.isize false),
              SymObligationV2.checkVal
                (SymValV2.structVal
                  (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                    [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                  [SymValV2.arg 1,
                    SymValV2.binOp BinOp.shl
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                      (SymValV2.arg 1)])
                (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                  [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])])
          (SymTreeV2.ret
            (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
              [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
            (SymValV2.structVal
              (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
              [SymValV2.binOp BinOp.add (SymValV2.arg 1)
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))),
                SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.binOp BinOp.add (SymValV2.arg 1)
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))])
            [SymObligationV2.checkVal (SymValV2.arg 1) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.add (SymValV2.arg 1)
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.add (SymValV2.arg 1)
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.add (SymValV2.arg 1)
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.binOp BinOp.add (SymValV2.arg 1)
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1))))))
                (MirTy.int IntWidth.isize false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.add (SymValV2.arg 1)
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.binOp BinOp.add (SymValV2.arg 1)
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1))))))
                (MirTy.int IntWidth.isize false),
              SymObligationV2.checkVal
                (SymValV2.structVal
                  (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                    [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                  [SymValV2.binOp BinOp.add (SymValV2.arg 1)
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))),
                    SymValV2.binOp BinOp.shl
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                      (SymValV2.binOp BinOp.add (SymValV2.arg 1)
                        (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))])
                (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                  [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])]))))
    (SymTreeV2.splitBool
      (SymValV2.binOp BinOp.gt (SymValV2.arg 0)
        (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12)))))
      [SymObligationV2.checkVal
          (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
          (MirTy.int IntWidth.i32 false),
        SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
        SymObligationV2.checkVal
          (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
          (MirTy.int IntWidth.i32 false),
        SymObligationV2.checkVal
          (SymValV2.binOp BinOp.gt (SymValV2.arg 0)
            (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12)))))
          MirTy.bool]
      (SymTreeV2.splitBool (SymValV2.arg 2)
        [SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
          SymObligationV2.checkVal (SymValV2.arg 2) MirTy.bool]
        (SymTreeV2.splitBool (SymValV2.arg 3) [SymObligationV2.checkVal (SymValV2.arg 3) MirTy.bool]
          (SymTreeV2.ret
            (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
              [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
            (SymValV2.structVal
              (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
              [SymValV2.arg 0,
                SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.arg 0)])
            [SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.arg 0))
                (MirTy.int IntWidth.isize false),
              SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.arg 0))
                (MirTy.int IntWidth.isize false),
              SymObligationV2.checkVal
                (SymValV2.structVal
                  (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                    [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                  [SymValV2.arg 0,
                    SymValV2.binOp BinOp.shl
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                      (SymValV2.arg 0)])
                (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                  [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])])
          (SymTreeV2.splitBool
            (SymValV2.binOp BinOp.gt (SymValV2.arg 0)
              (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 0)))))
            [SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.gt (SymValV2.arg 0)
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 0)))))
                MirTy.bool]
            (SymTreeV2.ret
              (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
              (SymValV2.structVal
                (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                  [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                [SymValV2.arg 0,
                  SymValV2.binOp BinOp.shl
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                    (SymValV2.arg 0)])
              [SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.shl
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                    (SymValV2.arg 0))
                  (MirTy.int IntWidth.isize false),
                SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.shl
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                    (SymValV2.arg 0))
                  (MirTy.int IntWidth.isize false),
                SymObligationV2.checkVal
                  (SymValV2.structVal
                    (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                      [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                    [SymValV2.arg 0,
                      SymValV2.binOp BinOp.shl
                        (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                        (SymValV2.arg 0)])
                  (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                    [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])])
            (SymTreeV2.ret
              (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
              (SymValV2.structVal
                (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                  [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                [SymValV2.binOp BinOp.sub (SymValV2.arg 0)
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))),
                  SymValV2.binOp BinOp.shl
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                    (SymValV2.binOp BinOp.sub (SymValV2.arg 0)
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))])
              [SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.sub (SymValV2.arg 0)
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                  (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.sub (SymValV2.arg 0)
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                  (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.sub (SymValV2.arg 0)
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                  (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.shl
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                    (SymValV2.binOp BinOp.sub (SymValV2.arg 0)
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1))))))
                  (MirTy.int IntWidth.isize false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.sub (SymValV2.arg 0)
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                  (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.shl
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                    (SymValV2.binOp BinOp.sub (SymValV2.arg 0)
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1))))))
                  (MirTy.int IntWidth.isize false),
                SymObligationV2.checkVal
                  (SymValV2.structVal
                    (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                      [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                    [SymValV2.binOp BinOp.sub (SymValV2.arg 0)
                        (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))),
                      SymValV2.binOp BinOp.shl
                        (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                        (SymValV2.binOp BinOp.sub (SymValV2.arg 0)
                          (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))])
                  (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                    [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])])))
        (SymTreeV2.splitBool
          (SymValV2.binOp BinOp.lt (SymValV2.arg 0)
            (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12)))))
          [SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
            SymObligationV2.checkVal
              (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
              (MirTy.int IntWidth.i32 false),
            SymObligationV2.checkVal
              (SymValV2.binOp BinOp.lt (SymValV2.arg 0)
                (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12)))))
              MirTy.bool]
          (SymTreeV2.ret
            (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
              [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
            (SymValV2.structVal
              (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
              [SymValV2.arg 0,
                SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.arg 0)])
            [SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.arg 0))
                (MirTy.int IntWidth.isize false),
              SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.arg 0))
                (MirTy.int IntWidth.isize false),
              SymObligationV2.checkVal
                (SymValV2.structVal
                  (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                    [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                  [SymValV2.arg 0,
                    SymValV2.binOp BinOp.shl
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                      (SymValV2.arg 0)])
                (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                  [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])])
          (SymTreeV2.ret
            (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
              [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
            (SymValV2.structVal
              (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
              [SymValV2.binOp BinOp.add (SymValV2.arg 0)
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))),
                SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.binOp BinOp.add (SymValV2.arg 0)
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))])
            [SymObligationV2.checkVal (SymValV2.arg 0) (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.add (SymValV2.arg 0)
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.add (SymValV2.arg 0)
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.add (SymValV2.arg 0)
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.binOp BinOp.add (SymValV2.arg 0)
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1))))))
                (MirTy.int IntWidth.isize false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.add (SymValV2.arg 0)
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.binOp BinOp.add (SymValV2.arg 0)
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1))))))
                (MirTy.int IntWidth.isize false),
              SymObligationV2.checkVal
                (SymValV2.structVal
                  (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                    [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                  [SymValV2.binOp BinOp.add (SymValV2.arg 0)
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))),
                    SymValV2.binOp BinOp.shl
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                      (SymValV2.binOp BinOp.add (SymValV2.arg 0)
                        (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))])
                (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                  [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])])))
      (SymTreeV2.splitBool (SymValV2.arg 2)
        [SymObligationV2.checkVal
            (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
            (MirTy.int IntWidth.i32 false),
          SymObligationV2.checkVal (SymValV2.arg 2) MirTy.bool]
        (SymTreeV2.splitBool (SymValV2.arg 3) [SymObligationV2.checkVal (SymValV2.arg 3) MirTy.bool]
          (SymTreeV2.ret
            (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
              [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
            (SymValV2.structVal
              (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
              [SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))),
                SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))])
            [SymObligationV2.checkVal
                (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12)))))
                (MirTy.int IntWidth.isize false),
              SymObligationV2.checkVal
                (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12)))))
                (MirTy.int IntWidth.isize false),
              SymObligationV2.checkVal
                (SymValV2.structVal
                  (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                    [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                  [SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))),
                    SymValV2.binOp BinOp.shl
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))])
                (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                  [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])])
          (SymTreeV2.splitBool
            (SymValV2.binOp BinOp.gt
              (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
              (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 0)))))
            [SymObligationV2.checkVal
                (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.gt
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 0)))))
                MirTy.bool]
            (SymTreeV2.ret
              (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
              (SymValV2.structVal
                (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                  [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                [SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))),
                  SymValV2.binOp BinOp.shl
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))])
              [SymObligationV2.checkVal
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                  (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                  (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                  (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.shl
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12)))))
                  (MirTy.int IntWidth.isize false),
                SymObligationV2.checkVal
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                  (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.shl
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12)))))
                  (MirTy.int IntWidth.isize false),
                SymObligationV2.checkVal
                  (SymValV2.structVal
                    (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                      [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                    [SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))),
                      SymValV2.binOp BinOp.shl
                        (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                        (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))])
                  (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                    [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])])
            (SymTreeV2.ret
              (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
              (SymValV2.structVal
                (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                  [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                [SymValV2.binOp BinOp.sub
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))),
                  SymValV2.binOp BinOp.shl
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                    (SymValV2.binOp BinOp.sub
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))])
              [SymObligationV2.checkVal
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                  (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.sub
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                  (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.sub
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                  (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.sub
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                  (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.shl
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                    (SymValV2.binOp BinOp.sub
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1))))))
                  (MirTy.int IntWidth.isize false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.sub
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                  (MirTy.int IntWidth.i32 false),
                SymObligationV2.checkVal
                  (SymValV2.binOp BinOp.shl
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                    (SymValV2.binOp BinOp.sub
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1))))))
                  (MirTy.int IntWidth.isize false),
                SymObligationV2.checkVal
                  (SymValV2.structVal
                    (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                      [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                    [SymValV2.binOp BinOp.sub
                        (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                        (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))),
                      SymValV2.binOp BinOp.shl
                        (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                        (SymValV2.binOp BinOp.sub
                          (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                          (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))])
                  (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                    [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])])))
        (SymTreeV2.splitBool
          (SymValV2.binOp BinOp.lt
            (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
            (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12)))))
          [SymObligationV2.checkVal
              (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
              (MirTy.int IntWidth.i32 false),
            SymObligationV2.checkVal
              (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
              (MirTy.int IntWidth.i32 false),
            SymObligationV2.checkVal
              (SymValV2.binOp BinOp.lt
                (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12)))))
              MirTy.bool]
          (SymTreeV2.ret
            (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
              [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
            (SymValV2.structVal
              (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
              [SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))),
                SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))])
            [SymObligationV2.checkVal
                (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12)))))
                (MirTy.int IntWidth.isize false),
              SymObligationV2.checkVal
                (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12)))))
                (MirTy.int IntWidth.isize false),
              SymObligationV2.checkVal
                (SymValV2.structVal
                  (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                    [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                  [SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))),
                    SymValV2.binOp BinOp.shl
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))])
                (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                  [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])])
          (SymTreeV2.ret
            (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
              [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
            (SymValV2.structVal
              (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
              [SymValV2.binOp BinOp.add
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))),
                SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.binOp BinOp.add
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))])
            [SymObligationV2.checkVal
                (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.add
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.add
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.add
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.binOp BinOp.add
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1))))))
                (MirTy.int IntWidth.isize false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.add
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))
                (MirTy.int IntWidth.i32 false),
              SymObligationV2.checkVal
                (SymValV2.binOp BinOp.shl
                  (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                  (SymValV2.binOp BinOp.add
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                    (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1))))))
                (MirTy.int IntWidth.isize false),
              SymObligationV2.checkVal
                (SymValV2.structVal
                  (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                    [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])
                  [SymValV2.binOp BinOp.add
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))),
                    SymValV2.binOp BinOp.shl
                      (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.isize false (BitVec.ofNat 128 1))))
                      (SymValV2.binOp BinOp.add
                        (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 12))))
                        (SymValV2.conc (Val.scalar (ScalarVal.mk IntWidth.i32 false (BitVec.ofNat 128 1)))))])
                (MirTy.struct_ (StructLayout.mk 3085280262 16 3 [0, 8])
                  [MirTy.int IntWidth.i32 false, MirTy.int IntWidth.isize false])])))))

theorem hExec : symExecTreeV2 Captured.body_0 SymCutConfigV2.empty 200
    (initSymFrameV2 0 Captured.body_0) [] = .ok nlTree := rfl

theorem holds (L M : Nat) (F C : Bool) (hL : L < 4294967296) (hM : M < 4294967296)
    (cm : CallerMemory) (hCM : validCallerMemory cm = true) :
    SymTreeHoldsV2 (entryProgForBody Captured.program 0)
      ⟨[Spec.u32Val L, Spec.u32Val M, .bool F, .bool C], cm⟩ (fun o => o = nlOut L M F C cm)
      (fun _ _ _ => False) (fun _ _ _ _ _ _ => False) nlTree :=
(hsplit (c := (decide (M > 12))) ⟨⟨_, rfl, ck32 (by omega : M < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val M)) (rv := (Spec.u32Val 12)) rfl rfl).trans (gt32 (by omega : M < 4294967296) (by omega : 12 < 4294967296))), ckB _⟩,
    trivial⟩
 ((evB (lv := (Spec.u32Val M)) (rv := (Spec.u32Val 12)) rfl rfl).trans (gt32 (by omega : M < 4294967296) (by omega : 12 < 4294967296)))
 (fun h1 => have h1 := of_decide_eq_false h1
(hsplit (c := (decide (L > M))) ⟨⟨_, rfl, ck32 (by omega : M < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : M < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val M)) rfl rfl).trans (gt32 (by omega : L < 4294967296) (by omega : M < 4294967296))), ckB _⟩,
    trivial⟩
 ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val M)) rfl rfl).trans (gt32 (by omega : L < 4294967296) (by omega : M < 4294967296)))
 (fun h2 => have h2 := of_decide_eq_false h2
(hsplit (c := F) ⟨⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, rfl, ckB _⟩,
    trivial⟩
 rfl
 (fun h3 => by subst h3; exact
(hsplit (c := C) ⟨⟨_, rfl, ckB _⟩,
    trivial⟩
 rfl
 (fun h4 => by subst h4; exact
(hret hCM ⟨⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val L)) rfl rfl).trans (shl1 (by omega : L < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (L % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val L)) rfl rfl).trans (shl1 (by omega : L < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (L % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, (evStruct (va := (Spec.u32Val L)) (vb := (usizeVal (Nat.shiftLeft 1 (L % 64) % 18446744073709551616))) rfl ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val L)) rfl rfl).trans (shl1 (by omega : L < 4294967296)))), ckStruct (by omega : L < 4294967296) (by omega : (Nat.shiftLeft 1 (L % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    trivial⟩
 (evStruct (va := (Spec.u32Val L)) (vb := (usizeVal (Nat.shiftLeft 1 (L % 64) % 18446744073709551616))) rfl ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val L)) rfl rfl).trans (shl1 (by omega : L < 4294967296))))
 (post_of (v := L) (by simp only [nlR, lvlOf, capOf]; (repeat' split) <;> omega) (by omega))))
 (fun h4 => by subst h4; exact
(hsplit (c := (decide (L > 0))) ⟨⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 0)) rfl rfl).trans (gt32 (by omega : L < 4294967296) (by omega : 0 < 4294967296))), ckB _⟩,
    trivial⟩
 ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 0)) rfl rfl).trans (gt32 (by omega : L < 4294967296) (by omega : 0 < 4294967296)))
 (fun h5 => have h5 := of_decide_eq_false h5
(hret hCM ⟨⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val L)) rfl rfl).trans (shl1 (by omega : L < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (L % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val L)) rfl rfl).trans (shl1 (by omega : L < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (L % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, (evStruct (va := (Spec.u32Val L)) (vb := (usizeVal (Nat.shiftLeft 1 (L % 64) % 18446744073709551616))) rfl ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val L)) rfl rfl).trans (shl1 (by omega : L < 4294967296)))), ckStruct (by omega : L < 4294967296) (by omega : (Nat.shiftLeft 1 (L % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    trivial⟩
 (evStruct (va := (Spec.u32Val L)) (vb := (usizeVal (Nat.shiftLeft 1 (L % 64) % 18446744073709551616))) rfl ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val L)) rfl rfl).trans (shl1 (by omega : L < 4294967296))))
 (post_of (v := L) (by simp only [nlR, lvlOf, capOf]; (repeat' split) <;> omega) (by omega))))
 (fun h5 => have h5 := of_decide_eq_true h5
(hret hCM ⟨⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : L < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((L + (4294967296 - 1)) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : L < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((L + (4294967296 - 1)) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : L < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((L + (4294967296 - 1)) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((L + (4294967296 - 1)) % 4294967296))) rfl ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : L < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((L + (4294967296 - 1)) % 4294967296) < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (((L + (4294967296 - 1)) % 4294967296) % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : L < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((L + (4294967296 - 1)) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((L + (4294967296 - 1)) % 4294967296))) rfl ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : L < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((L + (4294967296 - 1)) % 4294967296) < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (((L + (4294967296 - 1)) % 4294967296) % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, (evStruct (va := (Spec.u32Val ((L + (4294967296 - 1)) % 4294967296))) (vb := (usizeVal (Nat.shiftLeft 1 (((L + (4294967296 - 1)) % 4294967296) % 64) % 18446744073709551616))) ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : L < 4294967296) (by omega : 1 < 4294967296))) ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((L + (4294967296 - 1)) % 4294967296))) rfl ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : L < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((L + (4294967296 - 1)) % 4294967296) < 4294967296)))), ckStruct (by omega : ((L + (4294967296 - 1)) % 4294967296) < 4294967296) (by omega : (Nat.shiftLeft 1 (((L + (4294967296 - 1)) % 4294967296) % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    trivial⟩
 (evStruct (va := (Spec.u32Val ((L + (4294967296 - 1)) % 4294967296))) (vb := (usizeVal (Nat.shiftLeft 1 (((L + (4294967296 - 1)) % 4294967296) % 64) % 18446744073709551616))) ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : L < 4294967296) (by omega : 1 < 4294967296))) ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((L + (4294967296 - 1)) % 4294967296))) rfl ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : L < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((L + (4294967296 - 1)) % 4294967296) < 4294967296))))
 (post_of (v := ((L + (4294967296 - 1)) % 4294967296)) (by simp only [nlR, lvlOf, capOf]; (repeat' split) <;> omega) (by omega))))))))
 (fun h3 => by subst h3; exact
(hsplit (c := (decide (L < M))) ⟨⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : M < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val M)) rfl rfl).trans (lt32 (by omega : L < 4294967296) (by omega : M < 4294967296))), ckB _⟩,
    trivial⟩
 ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val M)) rfl rfl).trans (lt32 (by omega : L < 4294967296) (by omega : M < 4294967296)))
 (fun h6 => have h6 := of_decide_eq_false h6
(hret hCM ⟨⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val L)) rfl rfl).trans (shl1 (by omega : L < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (L % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val L)) rfl rfl).trans (shl1 (by omega : L < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (L % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, (evStruct (va := (Spec.u32Val L)) (vb := (usizeVal (Nat.shiftLeft 1 (L % 64) % 18446744073709551616))) rfl ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val L)) rfl rfl).trans (shl1 (by omega : L < 4294967296)))), ckStruct (by omega : L < 4294967296) (by omega : (Nat.shiftLeft 1 (L % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    trivial⟩
 (evStruct (va := (Spec.u32Val L)) (vb := (usizeVal (Nat.shiftLeft 1 (L % 64) % 18446744073709551616))) rfl ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val L)) rfl rfl).trans (shl1 (by omega : L < 4294967296))))
 (post_of (v := L) (by simp only [nlR, lvlOf, capOf]; (repeat' split) <;> omega) (by omega))))
 (fun h6 => have h6 := of_decide_eq_true h6
(hret hCM ⟨⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : L < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((L + 1) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : L < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((L + 1) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : L < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((L + 1) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((L + 1) % 4294967296))) rfl ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : L < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((L + 1) % 4294967296) < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (((L + 1) % 4294967296) % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : L < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((L + 1) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((L + 1) % 4294967296))) rfl ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : L < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((L + 1) % 4294967296) < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (((L + 1) % 4294967296) % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, (evStruct (va := (Spec.u32Val ((L + 1) % 4294967296))) (vb := (usizeVal (Nat.shiftLeft 1 (((L + 1) % 4294967296) % 64) % 18446744073709551616))) ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : L < 4294967296) (by omega : 1 < 4294967296))) ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((L + 1) % 4294967296))) rfl ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : L < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((L + 1) % 4294967296) < 4294967296)))), ckStruct (by omega : ((L + 1) % 4294967296) < 4294967296) (by omega : (Nat.shiftLeft 1 (((L + 1) % 4294967296) % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    trivial⟩
 (evStruct (va := (Spec.u32Val ((L + 1) % 4294967296))) (vb := (usizeVal (Nat.shiftLeft 1 (((L + 1) % 4294967296) % 64) % 18446744073709551616))) ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : L < 4294967296) (by omega : 1 < 4294967296))) ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((L + 1) % 4294967296))) rfl ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : L < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((L + 1) % 4294967296) < 4294967296))))
 (post_of (v := ((L + 1) % 4294967296)) (by simp only [nlR, lvlOf, capOf]; (repeat' split) <;> omega) (by omega))))))))
 (fun h2 => have h2 := of_decide_eq_true h2
(hsplit (c := F) ⟨⟨_, rfl, ck32 (by omega : M < 4294967296)⟩,
    ⟨_, rfl, ckB _⟩,
    trivial⟩
 rfl
 (fun h7 => by subst h7; exact
(hsplit (c := C) ⟨⟨_, rfl, ckB _⟩,
    trivial⟩
 rfl
 (fun h8 => by subst h8; exact
(hret hCM ⟨⟨_, rfl, ck32 (by omega : M < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : M < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : M < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val M)) rfl rfl).trans (shl1 (by omega : M < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (M % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, rfl, ck32 (by omega : M < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val M)) rfl rfl).trans (shl1 (by omega : M < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (M % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, (evStruct (va := (Spec.u32Val M)) (vb := (usizeVal (Nat.shiftLeft 1 (M % 64) % 18446744073709551616))) rfl ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val M)) rfl rfl).trans (shl1 (by omega : M < 4294967296)))), ckStruct (by omega : M < 4294967296) (by omega : (Nat.shiftLeft 1 (M % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    trivial⟩
 (evStruct (va := (Spec.u32Val M)) (vb := (usizeVal (Nat.shiftLeft 1 (M % 64) % 18446744073709551616))) rfl ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val M)) rfl rfl).trans (shl1 (by omega : M < 4294967296))))
 (post_of (v := M) (by simp only [nlR, lvlOf, capOf]; (repeat' split) <;> omega) (by omega))))
 (fun h8 => by subst h8; exact
(hsplit (c := (decide (M > 0))) ⟨⟨_, rfl, ck32 (by omega : M < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val M)) (rv := (Spec.u32Val 0)) rfl rfl).trans (gt32 (by omega : M < 4294967296) (by omega : 0 < 4294967296))), ckB _⟩,
    trivial⟩
 ((evB (lv := (Spec.u32Val M)) (rv := (Spec.u32Val 0)) rfl rfl).trans (gt32 (by omega : M < 4294967296) (by omega : 0 < 4294967296)))
 (fun h9 => have h9 := of_decide_eq_false h9
(hret hCM ⟨⟨_, rfl, ck32 (by omega : M < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : M < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : M < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val M)) rfl rfl).trans (shl1 (by omega : M < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (M % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, rfl, ck32 (by omega : M < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val M)) rfl rfl).trans (shl1 (by omega : M < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (M % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, (evStruct (va := (Spec.u32Val M)) (vb := (usizeVal (Nat.shiftLeft 1 (M % 64) % 18446744073709551616))) rfl ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val M)) rfl rfl).trans (shl1 (by omega : M < 4294967296)))), ckStruct (by omega : M < 4294967296) (by omega : (Nat.shiftLeft 1 (M % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    trivial⟩
 (evStruct (va := (Spec.u32Val M)) (vb := (usizeVal (Nat.shiftLeft 1 (M % 64) % 18446744073709551616))) rfl ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val M)) rfl rfl).trans (shl1 (by omega : M < 4294967296))))
 (post_of (v := M) (by simp only [nlR, lvlOf, capOf]; (repeat' split) <;> omega) (by omega))))
 (fun h9 => have h9 := of_decide_eq_true h9
(hret hCM ⟨⟨_, rfl, ck32 (by omega : M < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val M)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : M < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((M + (4294967296 - 1)) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val M)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : M < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((M + (4294967296 - 1)) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val M)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : M < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((M + (4294967296 - 1)) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((M + (4294967296 - 1)) % 4294967296))) rfl ((evB (lv := (Spec.u32Val M)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : M < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((M + (4294967296 - 1)) % 4294967296) < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (((M + (4294967296 - 1)) % 4294967296) % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val M)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : M < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((M + (4294967296 - 1)) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((M + (4294967296 - 1)) % 4294967296))) rfl ((evB (lv := (Spec.u32Val M)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : M < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((M + (4294967296 - 1)) % 4294967296) < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (((M + (4294967296 - 1)) % 4294967296) % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, (evStruct (va := (Spec.u32Val ((M + (4294967296 - 1)) % 4294967296))) (vb := (usizeVal (Nat.shiftLeft 1 (((M + (4294967296 - 1)) % 4294967296) % 64) % 18446744073709551616))) ((evB (lv := (Spec.u32Val M)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : M < 4294967296) (by omega : 1 < 4294967296))) ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((M + (4294967296 - 1)) % 4294967296))) rfl ((evB (lv := (Spec.u32Val M)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : M < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((M + (4294967296 - 1)) % 4294967296) < 4294967296)))), ckStruct (by omega : ((M + (4294967296 - 1)) % 4294967296) < 4294967296) (by omega : (Nat.shiftLeft 1 (((M + (4294967296 - 1)) % 4294967296) % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    trivial⟩
 (evStruct (va := (Spec.u32Val ((M + (4294967296 - 1)) % 4294967296))) (vb := (usizeVal (Nat.shiftLeft 1 (((M + (4294967296 - 1)) % 4294967296) % 64) % 18446744073709551616))) ((evB (lv := (Spec.u32Val M)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : M < 4294967296) (by omega : 1 < 4294967296))) ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((M + (4294967296 - 1)) % 4294967296))) rfl ((evB (lv := (Spec.u32Val M)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : M < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((M + (4294967296 - 1)) % 4294967296) < 4294967296))))
 (post_of (v := ((M + (4294967296 - 1)) % 4294967296)) (by simp only [nlR, lvlOf, capOf]; (repeat' split) <;> omega) (by omega))))))))
 (fun h7 => by subst h7; exact
(hsplit (c := (decide (M < M))) ⟨⟨_, rfl, ck32 (by omega : M < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : M < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val M)) (rv := (Spec.u32Val M)) rfl rfl).trans (lt32 (by omega : M < 4294967296) (by omega : M < 4294967296))), ckB _⟩,
    trivial⟩
 ((evB (lv := (Spec.u32Val M)) (rv := (Spec.u32Val M)) rfl rfl).trans (lt32 (by omega : M < 4294967296) (by omega : M < 4294967296)))
 (fun h10 => have h10 := of_decide_eq_false h10
(hret hCM ⟨⟨_, rfl, ck32 (by omega : M < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : M < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : M < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val M)) rfl rfl).trans (shl1 (by omega : M < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (M % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, rfl, ck32 (by omega : M < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val M)) rfl rfl).trans (shl1 (by omega : M < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (M % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, (evStruct (va := (Spec.u32Val M)) (vb := (usizeVal (Nat.shiftLeft 1 (M % 64) % 18446744073709551616))) rfl ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val M)) rfl rfl).trans (shl1 (by omega : M < 4294967296)))), ckStruct (by omega : M < 4294967296) (by omega : (Nat.shiftLeft 1 (M % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    trivial⟩
 (evStruct (va := (Spec.u32Val M)) (vb := (usizeVal (Nat.shiftLeft 1 (M % 64) % 18446744073709551616))) rfl ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val M)) rfl rfl).trans (shl1 (by omega : M < 4294967296))))
 (post_of (v := M) (by simp only [nlR, lvlOf, capOf]; (repeat' split) <;> omega) (by omega))))
 (fun h10 => have h10 := of_decide_eq_true h10
(hret hCM ⟨⟨_, rfl, ck32 (by omega : M < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val M)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : M < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((M + 1) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val M)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : M < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((M + 1) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val M)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : M < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((M + 1) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((M + 1) % 4294967296))) rfl ((evB (lv := (Spec.u32Val M)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : M < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((M + 1) % 4294967296) < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (((M + 1) % 4294967296) % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val M)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : M < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((M + 1) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((M + 1) % 4294967296))) rfl ((evB (lv := (Spec.u32Val M)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : M < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((M + 1) % 4294967296) < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (((M + 1) % 4294967296) % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, (evStruct (va := (Spec.u32Val ((M + 1) % 4294967296))) (vb := (usizeVal (Nat.shiftLeft 1 (((M + 1) % 4294967296) % 64) % 18446744073709551616))) ((evB (lv := (Spec.u32Val M)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : M < 4294967296) (by omega : 1 < 4294967296))) ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((M + 1) % 4294967296))) rfl ((evB (lv := (Spec.u32Val M)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : M < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((M + 1) % 4294967296) < 4294967296)))), ckStruct (by omega : ((M + 1) % 4294967296) < 4294967296) (by omega : (Nat.shiftLeft 1 (((M + 1) % 4294967296) % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    trivial⟩
 (evStruct (va := (Spec.u32Val ((M + 1) % 4294967296))) (vb := (usizeVal (Nat.shiftLeft 1 (((M + 1) % 4294967296) % 64) % 18446744073709551616))) ((evB (lv := (Spec.u32Val M)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : M < 4294967296) (by omega : 1 < 4294967296))) ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((M + 1) % 4294967296))) rfl ((evB (lv := (Spec.u32Val M)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : M < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((M + 1) % 4294967296) < 4294967296))))
 (post_of (v := ((M + 1) % 4294967296)) (by simp only [nlR, lvlOf, capOf]; (repeat' split) <;> omega) (by omega))))))))))
 (fun h1 => have h1 := of_decide_eq_true h1
(hsplit (c := (decide (L > 12))) ⟨⟨_, rfl, ck32 (by omega : 12 < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : 12 < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 12)) rfl rfl).trans (gt32 (by omega : L < 4294967296) (by omega : 12 < 4294967296))), ckB _⟩,
    trivial⟩
 ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 12)) rfl rfl).trans (gt32 (by omega : L < 4294967296) (by omega : 12 < 4294967296)))
 (fun h11 => have h11 := of_decide_eq_false h11
(hsplit (c := F) ⟨⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, rfl, ckB _⟩,
    trivial⟩
 rfl
 (fun h12 => by subst h12; exact
(hsplit (c := C) ⟨⟨_, rfl, ckB _⟩,
    trivial⟩
 rfl
 (fun h13 => by subst h13; exact
(hret hCM ⟨⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val L)) rfl rfl).trans (shl1 (by omega : L < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (L % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val L)) rfl rfl).trans (shl1 (by omega : L < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (L % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, (evStruct (va := (Spec.u32Val L)) (vb := (usizeVal (Nat.shiftLeft 1 (L % 64) % 18446744073709551616))) rfl ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val L)) rfl rfl).trans (shl1 (by omega : L < 4294967296)))), ckStruct (by omega : L < 4294967296) (by omega : (Nat.shiftLeft 1 (L % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    trivial⟩
 (evStruct (va := (Spec.u32Val L)) (vb := (usizeVal (Nat.shiftLeft 1 (L % 64) % 18446744073709551616))) rfl ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val L)) rfl rfl).trans (shl1 (by omega : L < 4294967296))))
 (post_of (v := L) (by simp only [nlR, lvlOf, capOf]; (repeat' split) <;> omega) (by omega))))
 (fun h13 => by subst h13; exact
(hsplit (c := (decide (L > 0))) ⟨⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 0)) rfl rfl).trans (gt32 (by omega : L < 4294967296) (by omega : 0 < 4294967296))), ckB _⟩,
    trivial⟩
 ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 0)) rfl rfl).trans (gt32 (by omega : L < 4294967296) (by omega : 0 < 4294967296)))
 (fun h14 => have h14 := of_decide_eq_false h14
(hret hCM ⟨⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val L)) rfl rfl).trans (shl1 (by omega : L < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (L % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val L)) rfl rfl).trans (shl1 (by omega : L < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (L % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, (evStruct (va := (Spec.u32Val L)) (vb := (usizeVal (Nat.shiftLeft 1 (L % 64) % 18446744073709551616))) rfl ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val L)) rfl rfl).trans (shl1 (by omega : L < 4294967296)))), ckStruct (by omega : L < 4294967296) (by omega : (Nat.shiftLeft 1 (L % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    trivial⟩
 (evStruct (va := (Spec.u32Val L)) (vb := (usizeVal (Nat.shiftLeft 1 (L % 64) % 18446744073709551616))) rfl ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val L)) rfl rfl).trans (shl1 (by omega : L < 4294967296))))
 (post_of (v := L) (by simp only [nlR, lvlOf, capOf]; (repeat' split) <;> omega) (by omega))))
 (fun h14 => have h14 := of_decide_eq_true h14
(hret hCM ⟨⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : L < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((L + (4294967296 - 1)) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : L < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((L + (4294967296 - 1)) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : L < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((L + (4294967296 - 1)) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((L + (4294967296 - 1)) % 4294967296))) rfl ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : L < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((L + (4294967296 - 1)) % 4294967296) < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (((L + (4294967296 - 1)) % 4294967296) % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : L < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((L + (4294967296 - 1)) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((L + (4294967296 - 1)) % 4294967296))) rfl ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : L < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((L + (4294967296 - 1)) % 4294967296) < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (((L + (4294967296 - 1)) % 4294967296) % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, (evStruct (va := (Spec.u32Val ((L + (4294967296 - 1)) % 4294967296))) (vb := (usizeVal (Nat.shiftLeft 1 (((L + (4294967296 - 1)) % 4294967296) % 64) % 18446744073709551616))) ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : L < 4294967296) (by omega : 1 < 4294967296))) ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((L + (4294967296 - 1)) % 4294967296))) rfl ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : L < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((L + (4294967296 - 1)) % 4294967296) < 4294967296)))), ckStruct (by omega : ((L + (4294967296 - 1)) % 4294967296) < 4294967296) (by omega : (Nat.shiftLeft 1 (((L + (4294967296 - 1)) % 4294967296) % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    trivial⟩
 (evStruct (va := (Spec.u32Val ((L + (4294967296 - 1)) % 4294967296))) (vb := (usizeVal (Nat.shiftLeft 1 (((L + (4294967296 - 1)) % 4294967296) % 64) % 18446744073709551616))) ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : L < 4294967296) (by omega : 1 < 4294967296))) ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((L + (4294967296 - 1)) % 4294967296))) rfl ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : L < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((L + (4294967296 - 1)) % 4294967296) < 4294967296))))
 (post_of (v := ((L + (4294967296 - 1)) % 4294967296)) (by simp only [nlR, lvlOf, capOf]; (repeat' split) <;> omega) (by omega))))))))
 (fun h12 => by subst h12; exact
(hsplit (c := (decide (L < 12))) ⟨⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : 12 < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 12)) rfl rfl).trans (lt32 (by omega : L < 4294967296) (by omega : 12 < 4294967296))), ckB _⟩,
    trivial⟩
 ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 12)) rfl rfl).trans (lt32 (by omega : L < 4294967296) (by omega : 12 < 4294967296)))
 (fun h15 => have h15 := of_decide_eq_false h15
(hret hCM ⟨⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val L)) rfl rfl).trans (shl1 (by omega : L < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (L % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val L)) rfl rfl).trans (shl1 (by omega : L < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (L % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, (evStruct (va := (Spec.u32Val L)) (vb := (usizeVal (Nat.shiftLeft 1 (L % 64) % 18446744073709551616))) rfl ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val L)) rfl rfl).trans (shl1 (by omega : L < 4294967296)))), ckStruct (by omega : L < 4294967296) (by omega : (Nat.shiftLeft 1 (L % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    trivial⟩
 (evStruct (va := (Spec.u32Val L)) (vb := (usizeVal (Nat.shiftLeft 1 (L % 64) % 18446744073709551616))) rfl ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val L)) rfl rfl).trans (shl1 (by omega : L < 4294967296))))
 (post_of (v := L) (by simp only [nlR, lvlOf, capOf]; (repeat' split) <;> omega) (by omega))))
 (fun h15 => have h15 := of_decide_eq_true h15
(hret hCM ⟨⟨_, rfl, ck32 (by omega : L < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : L < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((L + 1) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : L < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((L + 1) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : L < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((L + 1) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((L + 1) % 4294967296))) rfl ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : L < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((L + 1) % 4294967296) < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (((L + 1) % 4294967296) % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : L < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((L + 1) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((L + 1) % 4294967296))) rfl ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : L < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((L + 1) % 4294967296) < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (((L + 1) % 4294967296) % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, (evStruct (va := (Spec.u32Val ((L + 1) % 4294967296))) (vb := (usizeVal (Nat.shiftLeft 1 (((L + 1) % 4294967296) % 64) % 18446744073709551616))) ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : L < 4294967296) (by omega : 1 < 4294967296))) ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((L + 1) % 4294967296))) rfl ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : L < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((L + 1) % 4294967296) < 4294967296)))), ckStruct (by omega : ((L + 1) % 4294967296) < 4294967296) (by omega : (Nat.shiftLeft 1 (((L + 1) % 4294967296) % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    trivial⟩
 (evStruct (va := (Spec.u32Val ((L + 1) % 4294967296))) (vb := (usizeVal (Nat.shiftLeft 1 (((L + 1) % 4294967296) % 64) % 18446744073709551616))) ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : L < 4294967296) (by omega : 1 < 4294967296))) ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((L + 1) % 4294967296))) rfl ((evB (lv := (Spec.u32Val L)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : L < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((L + 1) % 4294967296) < 4294967296))))
 (post_of (v := ((L + 1) % 4294967296)) (by simp only [nlR, lvlOf, capOf]; (repeat' split) <;> omega) (by omega))))))))
 (fun h11 => have h11 := of_decide_eq_true h11
(hsplit (c := F) ⟨⟨_, rfl, ck32 (by omega : 12 < 4294967296)⟩,
    ⟨_, rfl, ckB _⟩,
    trivial⟩
 rfl
 (fun h16 => by subst h16; exact
(hsplit (c := C) ⟨⟨_, rfl, ckB _⟩,
    trivial⟩
 rfl
 (fun h17 => by subst h17; exact
(hret hCM ⟨⟨_, rfl, ck32 (by omega : 12 < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : 12 < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : 12 < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val 12)) rfl rfl).trans (shl1 (by omega : 12 < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (12 % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, rfl, ck32 (by omega : 12 < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val 12)) rfl rfl).trans (shl1 (by omega : 12 < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (12 % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, (evStruct (va := (Spec.u32Val 12)) (vb := (usizeVal (Nat.shiftLeft 1 (12 % 64) % 18446744073709551616))) rfl ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val 12)) rfl rfl).trans (shl1 (by omega : 12 < 4294967296)))), ckStruct (by omega : 12 < 4294967296) (by omega : (Nat.shiftLeft 1 (12 % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    trivial⟩
 (evStruct (va := (Spec.u32Val 12)) (vb := (usizeVal (Nat.shiftLeft 1 (12 % 64) % 18446744073709551616))) rfl ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val 12)) rfl rfl).trans (shl1 (by omega : 12 < 4294967296))))
 (post_of (v := 12) (by simp only [nlR, lvlOf, capOf]; (repeat' split) <;> omega) (by omega))))
 (fun h17 => by subst h17; exact
(hsplit (c := (decide (12 > 0))) ⟨⟨_, rfl, ck32 (by omega : 12 < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val 12)) (rv := (Spec.u32Val 0)) rfl rfl).trans (gt32 (by omega : 12 < 4294967296) (by omega : 0 < 4294967296))), ckB _⟩,
    trivial⟩
 ((evB (lv := (Spec.u32Val 12)) (rv := (Spec.u32Val 0)) rfl rfl).trans (gt32 (by omega : 12 < 4294967296) (by omega : 0 < 4294967296)))
 (fun h18 => have h18 := of_decide_eq_false h18
(hret hCM ⟨⟨_, rfl, ck32 (by omega : 12 < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : 12 < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : 12 < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val 12)) rfl rfl).trans (shl1 (by omega : 12 < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (12 % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, rfl, ck32 (by omega : 12 < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val 12)) rfl rfl).trans (shl1 (by omega : 12 < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (12 % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, (evStruct (va := (Spec.u32Val 12)) (vb := (usizeVal (Nat.shiftLeft 1 (12 % 64) % 18446744073709551616))) rfl ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val 12)) rfl rfl).trans (shl1 (by omega : 12 < 4294967296)))), ckStruct (by omega : 12 < 4294967296) (by omega : (Nat.shiftLeft 1 (12 % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    trivial⟩
 (evStruct (va := (Spec.u32Val 12)) (vb := (usizeVal (Nat.shiftLeft 1 (12 % 64) % 18446744073709551616))) rfl ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val 12)) rfl rfl).trans (shl1 (by omega : 12 < 4294967296))))
 (post_of (v := 12) (by simp only [nlR, lvlOf, capOf]; (repeat' split) <;> omega) (by omega))))
 (fun h18 => have h18 := of_decide_eq_true h18
(hret hCM ⟨⟨_, rfl, ck32 (by omega : 12 < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val 12)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : 12 < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((12 + (4294967296 - 1)) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val 12)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : 12 < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((12 + (4294967296 - 1)) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val 12)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : 12 < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((12 + (4294967296 - 1)) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((12 + (4294967296 - 1)) % 4294967296))) rfl ((evB (lv := (Spec.u32Val 12)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : 12 < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((12 + (4294967296 - 1)) % 4294967296) < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (((12 + (4294967296 - 1)) % 4294967296) % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val 12)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : 12 < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((12 + (4294967296 - 1)) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((12 + (4294967296 - 1)) % 4294967296))) rfl ((evB (lv := (Spec.u32Val 12)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : 12 < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((12 + (4294967296 - 1)) % 4294967296) < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (((12 + (4294967296 - 1)) % 4294967296) % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, (evStruct (va := (Spec.u32Val ((12 + (4294967296 - 1)) % 4294967296))) (vb := (usizeVal (Nat.shiftLeft 1 (((12 + (4294967296 - 1)) % 4294967296) % 64) % 18446744073709551616))) ((evB (lv := (Spec.u32Val 12)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : 12 < 4294967296) (by omega : 1 < 4294967296))) ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((12 + (4294967296 - 1)) % 4294967296))) rfl ((evB (lv := (Spec.u32Val 12)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : 12 < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((12 + (4294967296 - 1)) % 4294967296) < 4294967296)))), ckStruct (by omega : ((12 + (4294967296 - 1)) % 4294967296) < 4294967296) (by omega : (Nat.shiftLeft 1 (((12 + (4294967296 - 1)) % 4294967296) % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    trivial⟩
 (evStruct (va := (Spec.u32Val ((12 + (4294967296 - 1)) % 4294967296))) (vb := (usizeVal (Nat.shiftLeft 1 (((12 + (4294967296 - 1)) % 4294967296) % 64) % 18446744073709551616))) ((evB (lv := (Spec.u32Val 12)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : 12 < 4294967296) (by omega : 1 < 4294967296))) ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((12 + (4294967296 - 1)) % 4294967296))) rfl ((evB (lv := (Spec.u32Val 12)) (rv := (Spec.u32Val 1)) rfl rfl).trans (sub32 (by omega : 12 < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((12 + (4294967296 - 1)) % 4294967296) < 4294967296))))
 (post_of (v := ((12 + (4294967296 - 1)) % 4294967296)) (by simp only [nlR, lvlOf, capOf]; (repeat' split) <;> omega) (by omega))))))))
 (fun h16 => by subst h16; exact
(hsplit (c := (decide (12 < 12))) ⟨⟨_, rfl, ck32 (by omega : 12 < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : 12 < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val 12)) (rv := (Spec.u32Val 12)) rfl rfl).trans (lt32 (by omega : 12 < 4294967296) (by omega : 12 < 4294967296))), ckB _⟩,
    trivial⟩
 ((evB (lv := (Spec.u32Val 12)) (rv := (Spec.u32Val 12)) rfl rfl).trans (lt32 (by omega : 12 < 4294967296) (by omega : 12 < 4294967296)))
 (fun h19 => have h19 := of_decide_eq_false h19
(hret hCM ⟨⟨_, rfl, ck32 (by omega : 12 < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : 12 < 4294967296)⟩,
    ⟨_, rfl, ck32 (by omega : 12 < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val 12)) rfl rfl).trans (shl1 (by omega : 12 < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (12 % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, rfl, ck32 (by omega : 12 < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val 12)) rfl rfl).trans (shl1 (by omega : 12 < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (12 % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, (evStruct (va := (Spec.u32Val 12)) (vb := (usizeVal (Nat.shiftLeft 1 (12 % 64) % 18446744073709551616))) rfl ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val 12)) rfl rfl).trans (shl1 (by omega : 12 < 4294967296)))), ckStruct (by omega : 12 < 4294967296) (by omega : (Nat.shiftLeft 1 (12 % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    trivial⟩
 (evStruct (va := (Spec.u32Val 12)) (vb := (usizeVal (Nat.shiftLeft 1 (12 % 64) % 18446744073709551616))) rfl ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val 12)) rfl rfl).trans (shl1 (by omega : 12 < 4294967296))))
 (post_of (v := 12) (by simp only [nlR, lvlOf, capOf]; (repeat' split) <;> omega) (by omega))))
 (fun h19 => have h19 := of_decide_eq_true h19
(hret hCM ⟨⟨_, rfl, ck32 (by omega : 12 < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val 12)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : 12 < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((12 + 1) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val 12)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : 12 < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((12 + 1) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val 12)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : 12 < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((12 + 1) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((12 + 1) % 4294967296))) rfl ((evB (lv := (Spec.u32Val 12)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : 12 < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((12 + 1) % 4294967296) < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (((12 + 1) % 4294967296) % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, ((evB (lv := (Spec.u32Val 12)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : 12 < 4294967296) (by omega : 1 < 4294967296))), ck32 (by omega : ((12 + 1) % 4294967296) < 4294967296)⟩,
    ⟨_, ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((12 + 1) % 4294967296))) rfl ((evB (lv := (Spec.u32Val 12)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : 12 < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((12 + 1) % 4294967296) < 4294967296))), ckU (by omega : (Nat.shiftLeft 1 (((12 + 1) % 4294967296) % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    ⟨_, (evStruct (va := (Spec.u32Val ((12 + 1) % 4294967296))) (vb := (usizeVal (Nat.shiftLeft 1 (((12 + 1) % 4294967296) % 64) % 18446744073709551616))) ((evB (lv := (Spec.u32Val 12)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : 12 < 4294967296) (by omega : 1 < 4294967296))) ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((12 + 1) % 4294967296))) rfl ((evB (lv := (Spec.u32Val 12)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : 12 < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((12 + 1) % 4294967296) < 4294967296)))), ckStruct (by omega : ((12 + 1) % 4294967296) < 4294967296) (by omega : (Nat.shiftLeft 1 (((12 + 1) % 4294967296) % 64) % 18446744073709551616) < 18446744073709551616)⟩,
    trivial⟩
 (evStruct (va := (Spec.u32Val ((12 + 1) % 4294967296))) (vb := (usizeVal (Nat.shiftLeft 1 (((12 + 1) % 4294967296) % 64) % 18446744073709551616))) ((evB (lv := (Spec.u32Val 12)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : 12 < 4294967296) (by omega : 1 < 4294967296))) ((evB (lv := (usizeVal 1)) (rv := (Spec.u32Val ((12 + 1) % 4294967296))) rfl ((evB (lv := (Spec.u32Val 12)) (rv := (Spec.u32Val 1)) rfl rfl).trans (add32 (by omega : 12 < 4294967296) (by omega : 1 < 4294967296)))).trans (shl1 (by omega : ((12 + 1) % 4294967296) < 4294967296))))
 (post_of (v := ((12 + 1) % 4294967296)) (by simp only [nlR, lvlOf, capOf]; (repeat' split) <;> omega) (by omega)))))))))))

/-! ## Adequacy with termination -/

theorem exact_of_tree_total {p : Program} {defId : DefId} {body : Body}
    {q : Query} {cuts : SymCutConfigV2} {fuel : Nat} {tree : SymTreeV2}
    {out : TerminalOut}
    (hBody : Trusted.MirSemantics.getElem? p.bodies defId = some body)
    (hAdm : BodyStaticAdmittedV2 p body = true)
    (hValid : ValidEntryArgsV2 body q)
    (hNoRaw : tyListHasRawPtrV2
      ((body.locals.drop 1).take body.argumentCount) = false)
    (hArgLen : ∀ k, k < body.argumentCount →
      ∃ v, Trusted.MirSemantics.getElem? q.args k = some v)
    (hExec : symExecTreeV2 body cuts fuel (initSymFrameV2 defId body) [] =
      .ok tree)
    (hHolds : SymTreeHoldsV2 (entryProgForBody p defId) q (fun o => o = out)
      (fun _ _ _ => False) (fun _ _ _ _ _ _ => False) tree) :
    WellFormedV2 (entryProgForBody p defId) q ∧
      BehaviorV2 (entryProgForBody p defId) q out ∧
      ¬ DivergesV2 (entryProgForBody p defId) q ∧
      ∀ post : TerminalOut → Prop, post out →
        SatisfiesPostV2 (entryProgForBody p defId) q post := by
  let ctx : BodyCtx := ⟨p, defId, body⟩
  have hInit := ctx.initStateV2_ok_frameV2 hBody hAdm hValid hNoRaw
  have hConc := initSymFrameV2_concretize (defId := defId) (cm := q.callerMem) hArgLen
  have hWf := initSymFrameV2_locals_wf defId body
  have hBody' : Trusted.MirSemantics.getElem? (entryProgForBody p defId).bodies defId =
      some body := hBody
  have hRuns := symExecTreeV2_sound hValid.1 (fun _ _ _ h => False.elim h)
    (fun _ _ _ _ _ _ h => False.elim h) hBody' rfl hWf hConc hExec hHolds
  let ⟨_, hExecProg⟩ := execProgV2_of_runsV2 hInit hRuns
  exact spec_and_behaviorV2_of_exec_eq hExecProg

theorem hValid (L M : Nat) (F C : Bool) (hL : L < 4294967296) (hM : M < 4294967296)
    (cm : CallerMemory) (hCM : validCallerMemory cm = true) :
    ValidEntryArgsV2 Captured.body_0 ⟨[Spec.u32Val L, Spec.u32Val M, .bool F, .bool C], cm⟩ := by
  refine ⟨hCM, ?_, ?_, ?_, ?_⟩
  · change (checkValV2 (Spec.u32Val L) (.int .i32 false) && (checkValV2 (Spec.u32Val M) (.int .i32 false)
      && (checkValV2 (.bool F) .bool && (checkValV2 (.bool C) .bool && true)))) = true
    rw [ck32 hL, ck32 hM]; rfl
  · rfl
  · rfl
  · rfl

theorem nl_core (L M : Nat) (F C : Bool) (hL : L < 4294967296) (hM : M < 4294967296)
    (cm : CallerMemory) (hCM : validCallerMemory cm = true) :
    WellFormedV2 (entryProgForBody Captured.program 0)
        ⟨[Spec.u32Val L, Spec.u32Val M, .bool F, .bool C], cm⟩ ∧
      BehaviorV2 (entryProgForBody Captured.program 0)
        ⟨[Spec.u32Val L, Spec.u32Val M, .bool F, .bool C], cm⟩ (nlOut L M F C cm) ∧
      ¬ DivergesV2 (entryProgForBody Captured.program 0)
        ⟨[Spec.u32Val L, Spec.u32Val M, .bool F, .bool C], cm⟩ ∧
      ∀ post : TerminalOut → Prop, post (nlOut L M F C cm) →
        SatisfiesPostV2 (entryProgForBody Captured.program 0)
          ⟨[Spec.u32Val L, Spec.u32Val M, .bool F, .bool C], cm⟩ post := by
  have hArgLen : ∀ j, j < Captured.body_0.argumentCount →
      ∃ v, Trusted.MirSemantics.getElem? [Spec.u32Val L, Spec.u32Val M, Val.bool F, Val.bool C] j
        = some v := by
    intro j hj
    match j, hj with
    | 0, _ => exact ⟨_, rfl⟩
    | 1, _ => exact ⟨_, rfl⟩
    | 2, _ => exact ⟨_, rfl⟩
    | 3, _ => exact ⟨_, rfl⟩
    | n + 4, h => exact absurd h (by change ¬ (n + 4 < 4); omega)
  exact exact_of_tree_total (p := Captured.program) (defId := 0) (body := Captured.body_0)
    rfl rfl (hValid L M F C hL hM cm hCM) rfl hArgLen hExec (holds L M F C hL hM cm hCM)

/-! ## The contract, from the reference function -/

theorem math (L M : Nat) (F C : Bool) :
    nlR L M F C ≤ capOf M ∧ nlR L M F C ≤ 12 ∧
      (nlR L M F C = lvlOf L M ∨ nlR L M F C = lvlOf L M + 1 ∨
        nlR L M F C + 1 = lvlOf L M) ∧
      (nlR L M F C = lvlOf L M + 1 → F = true) ∧
      (nlR L M F C + 1 = lvlOf L M → C = true ∧ F = false) ∧
      (F = false → C = false → nlR L M F C = lvlOf L M) := by
  have hc : capOf M ≤ 12 := by unfold capOf; split <;> omega
  have hl : lvlOf L M ≤ capOf M := by unfold lvlOf; split <;> omega
  cases F <;> cases C <;> simp only [nlR] <;>
    (generalize capOf M = c at *; generalize lvlOf L M = l at *) <;>
    (repeat' split) <;> simp <;> omega

/-! ## Argument inversion -/

theorem u32_inv {v : Val} (h : checkValV2 v (.int .i32 false) = true) :
    ∃ n, n < 4294967296 ∧ v = Spec.u32Val n := by
  cases v with
  | scalar sv =>
    cases sv with
    | mk width signed bits =>
      have hwf : ScalarVal.wf ⟨width, signed, bits⟩ = true := by
        cases hW : ScalarVal.wf ⟨width, signed, bits⟩ with
        | true => rfl
        | false =>
          unfold checkValV2 checkVal Val.ty? at h
          dsimp only at h
          rw [hW] at h
          cases h
      have hty : MirTy.beq (.int width signed) (.int .i32 false) = true := by
        unfold checkValV2 checkVal Val.ty? at h
        dsimp only at h
        rw [hwf] at h
        exact h
      cases width <;> cases signed <;> first | cases hty | skip
      have hlt : bits.toNat < 4294967296 := by
        have h2 := hwf
        unfold ScalarVal.wf at h2
        dsimp only at h2
        have h3 : truncateBits .i32 bits = bits := eq_of_beq h2
        have h4 := toNat_truncateBits .i32 bits
        rw [h3, mod32] at h4
        rw [h4]; exact Nat.mod_lt _ (by decide)
      refine ⟨bits.toNat, hlt, ?_⟩
      unfold Spec.u32Val
      apply congrArg
      apply congrArg
      apply bitVec_eq_of_toNat_eq
      rw [toNat128 (by omega)]
  | boxPtr _ len => cases len <;> cases h
  | optionVal o => cases o <;> cases h
  | _ => cases h

theorem bool_inv {v : Val} (h : checkValV2 v .bool = true) : ∃ b, v = .bool b := by
  cases v with
  | bool b => exact ⟨b, rfl⟩
  | scalar sv =>
    unfold checkValV2 at h
    first | cases h | (simp [checkVal, Val.ty?] at h)
  | boxPtr _ len => cases len <;> cases h
  | optionVal o => cases o <;> cases h
  | _ => cases h

theorem args_inv {q : Query} (h : ValidEntryArgsV2 Captured.body_0 q) :
    ∃ L M F C, L < 4294967296 ∧ M < 4294967296 ∧
      q = ⟨[Spec.u32Val L, Spec.u32Val M, .bool F, .bool C], q.callerMem⟩ := by
  have hm := h.2.1
  cases q with
  | mk args cm =>
    change checkArgsMatchV2 args [.int .i32 false, .int .i32 false, .bool, .bool] = true at hm
    match args, hm with
    | [a, b, c, d], hm =>
      change (checkValV2 a (.int .i32 false) && (checkValV2 b (.int .i32 false) &&
        (checkValV2 c .bool && (checkValV2 d .bool && true)))) = true at hm
      simp only [Bool.and_eq_true, and_true] at hm
      obtain ⟨ha, hb, hc, hd⟩ := hm
      obtain ⟨L, hL, rfl⟩ := u32_inv ha
      obtain ⟨M, hM, rfl⟩ := u32_inv hb
      obtain ⟨F, rfl⟩ := bool_inv hc
      obtain ⟨C, rfl⟩ := bool_inv hd
      exact ⟨L, M, F, C, hL, hM, rfl⟩
    | [], hm => cases hm
    | [_], hm =>
      change (_ && false) = true at hm
      rw [Bool.and_false] at hm; cases hm
    | [_, _], hm =>
      change (_ && (_ && false)) = true at hm
      rw [Bool.and_false, Bool.and_false] at hm; cases hm
    | [_, _, _], hm =>
      change (_ && (_ && (_ && false))) = true at hm
      rw [Bool.and_false, Bool.and_false, Bool.and_false] at hm; cases hm
    | _ :: _ :: _ :: _ :: _ :: _, hm =>
      change (_ && (_ && (_ && (_ && false)))) = true at hm
      rw [Bool.and_false, Bool.and_false, Bool.and_false, Bool.and_false] at hm; cases hm

public theorem verify : Expected.claim := by
  refine ⟨rfl, rfl, rfl, rfl, rfl, rfl, ?_, ?_⟩
  · intro defId body hFound
    cases defId with
    | zero =>
      have hEq : Captured.body_0 = body := Option.some.inj hFound
      subst hEq
      refine ⟨hFound, rfl, fun q hV _ => ?_⟩
      obtain ⟨L, M, F, C, hL, hM, hq⟩ := args_inv hV
      rw [hq]
      exact (nl_core L M F C hL hM q.callerMem hV.1).1
    | succ _ => cases hFound
  · refine ⟨rfl, fun L M F C cm hL hM hCM => ?_⟩
    have hL' : L < 4294967296 := hL
    have hM' : M < 4294967296 := hM
    obtain ⟨_, hBeh, hDiv, hSat⟩ := nl_core L M F C hL' hM' cm hCM
    refine ⟨hDiv, ⟨_, hBeh⟩, hSat _ ?_⟩
    obtain ⟨h1, h2, h3, h4, h5, h6⟩ := math L M F C
    exact ⟨rfl, nlR L M F C, 2 ^ nlR L M F C, rfl, h1, h2, rfl, h3, h4, h5, h6⟩

end Proof
