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

theorem mod128 : intWidthModulus .i128 = 340282366920938463463374607431768211456 := rfl
theorem half128 : intWidthHalfModulus .i128 = 170141183460469231731687303715884105728 := rfl
theorem mod64 : intWidthModulus .i64 = 18446744073709551616 := rfl
theorem half64 : intWidthHalfModulus .i64 = 9223372036854775808 := rfl

theorem negSucc_eq' (n : Nat) : Int.negSucc n = -((n : Int) + 1) := rfl

/-- `i128` value carrying the (wrapped) integer `x`. -/
noncomputable abbrev IV (x : Int) : ScalarVal := ⟨.i128, true, truncateBits .i128 (bvOfInt 128 x)⟩

abbrev InR (x : Int) : Prop :=
  -170141183460469231731687303715884105728 ≤ x ∧ x < 170141183460469231731687303715884105728

theorem dec_IV {x : Int} (h : InR x) : decodeScalar (IV x) = x := by
  cases x with
  | ofNat a =>
    have ha : a < 170141183460469231731687303715884105728 := by
      have h2 := h.2
      have e : Int.ofNat a = (a : Int) := rfl
      rw [e] at h2; omega
    have hT : (truncateBits .i128 (bvOfInt 128 (Int.ofNat a))).toNat = a := by
      rw [truncateBits_bvOfInt_ofNat_toNat, mod128]; apply Nat.mod_eq_of_lt; omega
    rw [decodeScalar_signed_of_lt_half (by rw [hT, half128]; exact ha), hT]
  | negSucc m =>
    have hm : m < 170141183460469231731687303715884105728 := by
      have := h.1; rw [negSucc_eq'] at this; omega
    have hT : (truncateBits .i128 (bvOfInt 128 (Int.negSucc m))).toNat =
        340282366920938463463374607431768211456 - (m + 1) := by
      have hmod : Nat.mod m 340282366920938463463374607431768211456 = m :=
        Nat.mod_eq_of_lt (by omega)
      rw [truncateBits_bvOfInt_negSucc_toNat, mod128, hmod]
    rw [decodeScalar_signed_of_ge_half (by rw [hT, half128]; omega) (by rw [hT, mod128]; omega),
      hT, mod128]
    have e : 340282366920938463463374607431768211456 -
        (340282366920938463463374607431768211456 - (m + 1)) - 1 = m := by omega
    rw [e]

theorem i64_bits {s : ScalarVal} (h : isI64 s) :
    s = ⟨.i64, true, s.bits⟩ ∧ s.bits.toNat < 18446744073709551616 := by
  obtain ⟨hw, hs, hwf⟩ := h
  cases s with
  | mk width signed bits =>
    dsimp only at hw hs
    subst hw; subst hs
    refine ⟨rfl, ?_⟩
    unfold ScalarVal.wf at hwf
    dsimp only at hwf
    have h3 : truncateBits .i64 bits = bits := eq_of_beq hwf
    have h4 := toNat_truncateBits .i64 bits
    rw [h3, mod64] at h4
    rw [h4]; exact Nat.mod_lt _ (by decide)

theorem i64_range {s : ScalarVal} (h : isI64 s) :
    -9223372036854775808 ≤ decodeScalar s ∧ decodeScalar s < 9223372036854775808 := by
  obtain ⟨hs, hlt⟩ := i64_bits h
  rw [hs]
  cases Nat.lt_or_ge s.bits.toNat 9223372036854775808 with
  | inl hl =>
    rw [decodeScalar_signed_of_lt_half (by rw [half64]; exact hl)]
    have e : Int.ofNat s.bits.toNat = (s.bits.toNat : Int) := rfl
    rw [e]
    constructor <;> omega
  | inr hg =>
    rw [decodeScalar_signed_of_ge_half (by rw [half64]; exact hg) (by rw [mod64]; exact hlt),
      mod64, negSucc_eq']
    constructor <;> omega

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


theorem bv128_ofNat_toNat (b : BitVec 128) : BitVec.ofNat 128 b.toNat = b := by
  apply bitVec_eq_of_toNat_eq
  change b.toNat % (2 ^ 128) = b.toNat
  exact Nat.mod_eq_of_lt b.isLt

theorem castL {s : ScalarVal} (h : isI64 s) :
    valIntCast? (.int .i128 true) (.scalar s) = some (.scalar (IV (decodeScalar s))) := by
  obtain ⟨hs, _⟩ := i64_bits h
  rw [hs]
  unfold valIntCast? evalIntToIntCast intLikeBits
  dsimp only
  rw [ite_bool_true rfl]
  dsimp only
  rw [bv128_ofNat_toNat]

theorem mulL (x y : BitVec 128) :
    valBinOp? .mul (.scalar ⟨.i128, true, x⟩) (.scalar ⟨.i128, true, y⟩) =
      some (.scalar (IV (decodeScalar ⟨.i128, true, x⟩ * decodeScalar ⟨.i128, true, y⟩))) := by
  unfold valBinOp?; rw [evalBinOp_mul_eq]

theorem addL (x y : BitVec 128) :
    valBinOp? .add (.scalar ⟨.i128, true, x⟩) (.scalar ⟨.i128, true, y⟩) =
      some (.scalar (IV (decodeScalar ⟨.i128, true, x⟩ + decodeScalar ⟨.i128, true, y⟩))) := by
  unfold valBinOp?; rw [evalBinOp_add_eq]

theorem constDec {c : Nat} (h : c < 170141183460469231731687303715884105728) :
    decodeScalar ⟨.i128, true, BitVec.ofNat 128 c⟩ = (c : Int) := by
  have hT : (BitVec.ofNat 128 c).toNat = c := by
    change c % (2 ^ 128) = c; apply Nat.mod_eq_of_lt; omega
  rw [decodeScalar_signed_of_lt_half (by rw [hT, half128]; exact h), hT]
  rfl

theorem cvIV (x : Int) : checkValV2 (.scalar (IV x)) (.int .i128 true) = true := by
  unfold checkValV2 checkVal Val.ty?
  dsimp only
  rw [scalarWf_truncateBits]
  rfl

theorem cvI64 {s : ScalarVal} (h : isI64 s) : checkValV2 (.scalar s) (.int .i64 true) = true := by
  obtain ⟨hs, _⟩ := i64_bits h
  have hwf := h.2.2
  rw [hs] at hwf ⊢
  unfold checkValV2 checkVal Val.ty?
  dsimp only
  rw [hwf]
  rfl

theorem evB {args : List Val} {base : MemoryState} {op : BinOp} {l r : SymValV2} {lv rv : Val}
    (hl : l.evalFrom args base = some lv) (hr : r.evalFrom args base = some rv) :
    (SymValV2.binOp op l r).evalFrom args base = valBinOp? op lv rv := by
  rw [SymValV2.evalFrom_binOp, hl, hr]

abbrev I128 : MirTy := .int .i128 true
abbrev I64 : MirTy := .int .i64 true
abbrev cI (c : Nat) : SymValV2 := .conc (.scalar ⟨.i128, true, BitVec.ofNat 128 c⟩)
abbrev cst (i : Nat) : SymValV2 := .intCast I128 (.arg i)
abbrev mulC (c i : Nat) : SymValV2 := .binOp .mul (cI c) (cst i)
abbrev addE (a b : SymValV2) : SymValV2 := .binOp .add a b
abbrev e0 : SymValV2 := addE (addE (mulC 315 0) (mulC 105 2)) (mulC 63 4)
abbrev e1 : SymValV2 := addE (mulC 105 1) (mulC 63 3)
abbrev e2 : SymValV2 := addE (mulC 42 2) (mulC 36 4)
abbrev e3 : SymValV2 := mulC 18 3
abbrev e4 : SymValV2 := mulC 8 4
abbrev retTy : MirTy := .struct_ ⟨1452645562, 80, 4, [0, 16, 32, 48, 64]⟩ [I128, I128, I128, I128, I128]
abbrev eRet : SymValV2 := .structVal retTy [e0, e1, e2, e3, e4]
abbrev CV (sv : SymValV2) : SymObligationV2 := .checkVal sv I128
abbrev qObs : List SymObligationV2 :=
  [.checkVal (.arg 0) I64, CV (cst 0), .checkVal (.arg 1) I64, CV (cst 1),
   .checkVal (.arg 2) I64, CV (cst 2), .checkVal (.arg 3) I64, CV (cst 3),
   .checkVal (.arg 4) I64, CV (cst 4),
   CV (cst 0), CV (mulC 315 0), CV (cst 2), CV (mulC 105 2), CV (addE (mulC 315 0) (mulC 105 2)),
   CV (cst 4), CV (mulC 63 4), CV e0,
   CV (cst 1), CV (mulC 105 1), CV (cst 3), CV (mulC 63 3), CV e1,
   CV (cst 2), CV (mulC 42 2), CV (cst 4), CV (mulC 36 4), CV e2,
   CV (cst 3), CV e3, CV (cst 4), CV e4,
   CV e0, CV e1, CV e2, CV e3, CV e4,
   CV e0, CV e1, CV e2, CV e3, CV e4,
   .checkVal eRet retTy]
abbrev qTree : SymTreeV2 := .ret retTy eRet qObs .entry

set_option maxRecDepth 100000 in
theorem hExec : symExecTreeV2 Captured.body_0 SymCutConfigV2.empty 200
    (initSymFrameV2 0 Captured.body_0) [] = .ok qTree := rfl


section
variable {s0 s1 s2 s3 s4 : ScalarVal} {base : MemoryState}

abbrev qArgs (s0 s1 s2 s3 s4 : ScalarVal) : List Val :=
  [.scalar s0, .scalar s1, .scalar s2, .scalar s3, .scalar s4]

theorem evCast {i : Nat} {s : ScalarVal} (hget : Trusted.MirSemantics.getElem? (qArgs s0 s1 s2 s3 s4) i = some (.scalar s))
    (h : isI64 s) :
    (cst i).evalFrom (qArgs s0 s1 s2 s3 s4) base = some (.scalar (IV (decodeScalar s))) := by
  rw [SymValV2.evalFrom_intCast, SymValV2.evalFrom_arg, hget]
  exact castL h

theorem evMul {i c : Nat} {s : ScalarVal} (hget : Trusted.MirSemantics.getElem? (qArgs s0 s1 s2 s3 s4) i = some (.scalar s))
    (h : isI64 s) (hc : c < 170141183460469231731687303715884105728) :
    (mulC c i).evalFrom (qArgs s0 s1 s2 s3 s4) base =
      some (.scalar (IV ((c : Int) * decodeScalar s))) := by
  rw [evB rfl (evCast hget h), mulL, constDec hc, dec_IV]
  have := i64_range h
  constructor <;> omega

theorem evAdd {l r : SymValV2} {x y : Int}
    (hl : l.evalFrom (qArgs s0 s1 s2 s3 s4) base = some (.scalar (IV x)))
    (hr : r.evalFrom (qArgs s0 s1 s2 s3 s4) base = some (.scalar (IV y)))
    (hx : InR x) (hy : InR y) :
    (addE l r).evalFrom (qArgs s0 s1 s2 s3 s4) base = some (.scalar (IV (x + y))) := by
  rw [evB hl hr, addL]
  change some (Val.scalar (IV (decodeScalar (IV x) + decodeScalar (IV y)))) = _
  rw [dec_IV hx, dec_IV hy]

end


noncomputable abbrev qOut (s0 s1 s2 s3 s4 : ScalarVal) (cm : CallerMemory) : TerminalOut :=
  let b0 := decodeScalar s0
  let b1 := decodeScalar s1
  let b2 := decodeScalar s2
  let b3 := decodeScalar s3
  let b4 := decodeScalar s4
  .returned ⟨.tuple [.scalar (IV (315 * b0 + 105 * b2 + 63 * b4)), .scalar (IV (105 * b1 + 63 * b3)),
    .scalar (IV (42 * b2 + 36 * b4)), .scalar (IV (18 * b3)), .scalar (IV (8 * b4))], cm⟩

theorem hValidQ {s0 s1 s2 s3 s4 : ScalarVal} (h0 : isI64 s0) (h1 : isI64 s1) (h2 : isI64 s2)
    (h3 : isI64 s3) (h4 : isI64 s4) (cm : CallerMemory) (hCM : validCallerMemory cm = true) :
    ValidEntryArgsV2 Captured.body_0 ⟨qArgs s0 s1 s2 s3 s4, cm⟩ := by
  refine ⟨hCM, ?_, ?_, ?_, ?_⟩
  · change (checkValV2 (.scalar s0) I64 && (checkValV2 (.scalar s1) I64 &&
      (checkValV2 (.scalar s2) I64 && (checkValV2 (.scalar s3) I64 &&
      (checkValV2 (.scalar s4) I64 && true))))) = true
    rw [cvI64 h0, cvI64 h1, cvI64 h2, cvI64 h3, cvI64 h4]; rfl
  · rfl
  · rfl
  · rfl

theorem q_core {s0 s1 s2 s3 s4 : ScalarVal} (h0 : isI64 s0) (h1 : isI64 s1) (h2 : isI64 s2)
    (h3 : isI64 s3) (h4 : isI64 s4) (cm : CallerMemory) (hCM : validCallerMemory cm = true) :
    WellFormedV2 (entryProgForBody Captured.program 0) ⟨qArgs s0 s1 s2 s3 s4, cm⟩ ∧
      BehaviorV2 (entryProgForBody Captured.program 0) ⟨qArgs s0 s1 s2 s3 s4, cm⟩
        (qOut s0 s1 s2 s3 s4 cm) ∧
      ¬ DivergesV2 (entryProgForBody Captured.program 0) ⟨qArgs s0 s1 s2 s3 s4, cm⟩ ∧
      ∀ post : TerminalOut → Prop, post (qOut s0 s1 s2 s3 s4 cm) →
        SatisfiesPostV2 (entryProgForBody Captured.program 0)
          ⟨qArgs s0 s1 s2 s3 s4, cm⟩ post := by
  let base := entryMemoryWithCaller cm
  have r0 := i64_range h0
  have r1 := i64_range h1
  have r2 := i64_range h2
  have r3 := i64_range h3
  have r4 := i64_range h4
  have hC0 : (cst 0).evalFrom (qArgs s0 s1 s2 s3 s4) base = some (.scalar (IV (decodeScalar s0))) := evCast rfl h0
  have hC1 : (cst 1).evalFrom (qArgs s0 s1 s2 s3 s4) base = some (.scalar (IV (decodeScalar s1))) := evCast rfl h1
  have hC2 : (cst 2).evalFrom (qArgs s0 s1 s2 s3 s4) base = some (.scalar (IV (decodeScalar s2))) := evCast rfl h2
  have hC3 : (cst 3).evalFrom (qArgs s0 s1 s2 s3 s4) base = some (.scalar (IV (decodeScalar s3))) := evCast rfl h3
  have hC4 : (cst 4).evalFrom (qArgs s0 s1 s2 s3 s4) base = some (.scalar (IV (decodeScalar s4))) := evCast rfl h4
  have hA : (mulC 315 0).evalFrom (qArgs s0 s1 s2 s3 s4) base = _ := evMul (c := 315) rfl h0 (by decide)
  have hB : (mulC 105 2).evalFrom (qArgs s0 s1 s2 s3 s4) base = _ := evMul (c := 105) rfl h2 (by decide)
  have hC : (mulC 63 4).evalFrom (qArgs s0 s1 s2 s3 s4) base = _ := evMul (c := 63) rfl h4 (by decide)
  have hD : (mulC 105 1).evalFrom (qArgs s0 s1 s2 s3 s4) base = _ := evMul (c := 105) rfl h1 (by decide)
  have hE : (mulC 63 3).evalFrom (qArgs s0 s1 s2 s3 s4) base = _ := evMul (c := 63) rfl h3 (by decide)
  have hF : (mulC 42 2).evalFrom (qArgs s0 s1 s2 s3 s4) base = _ := evMul (c := 42) rfl h2 (by decide)
  have hG : (mulC 36 4).evalFrom (qArgs s0 s1 s2 s3 s4) base = _ := evMul (c := 36) rfl h4 (by decide)
  have hH : (mulC 18 3).evalFrom (qArgs s0 s1 s2 s3 s4) base = _ := evMul (c := 18) rfl h3 (by decide)
  have hI : (mulC 8 4).evalFrom (qArgs s0 s1 s2 s3 s4) base = _ := evMul (c := 8) rfl h4 (by decide)
  have hAB := evAdd hA hB (by constructor <;> omega) (by constructor <;> omega)
  have hE0 : e0.evalFrom (qArgs s0 s1 s2 s3 s4) base = _ :=
    evAdd hAB hC (by constructor <;> omega) (by constructor <;> omega)
  have hE1 : e1.evalFrom (qArgs s0 s1 s2 s3 s4) base = _ :=
    evAdd hD hE (by constructor <;> omega) (by constructor <;> omega)
  have hE2 : e2.evalFrom (qArgs s0 s1 s2 s3 s4) base = _ :=
    evAdd hF hG (by constructor <;> omega) (by constructor <;> omega)
  have hEv : eRet.evalInMem (qArgs s0 s1 s2 s3 s4) cm =
      some (.tuple [.scalar (IV (315 * decodeScalar s0 + 105 * decodeScalar s2 + 63 * decodeScalar s4)),
        .scalar (IV (105 * decodeScalar s1 + 63 * decodeScalar s3)),
        .scalar (IV (42 * decodeScalar s2 + 36 * decodeScalar s4)),
        .scalar (IV (18 * decodeScalar s3)), .scalar (IV (8 * decodeScalar s4))]) := by
    rw [SymValV2.evalInMem_structVal]
    change (match evalSymValsV2From (qArgs s0 s1 s2 s3 s4) base [e0, e1, e2, e3, e4] with
      | some vs => some (Val.tuple vs)
      | none => none) = _
    unfold evalSymValsV2From
    dsimp only [List.foldr]
    rw [hE0, hE1, hE2, hH, hI]
    rfl
  have hStruct : checkValV2 (.tuple [.scalar (IV (315 * decodeScalar s0 + 105 * decodeScalar s2 + 63 * decodeScalar s4)),
        .scalar (IV (105 * decodeScalar s1 + 63 * decodeScalar s3)),
        .scalar (IV (42 * decodeScalar s2 + 36 * decodeScalar s4)),
        .scalar (IV (18 * decodeScalar s3)), .scalar (IV (8 * decodeScalar s4))]) retTy = true := by
    change (checkValV2 (.scalar (IV _)) I128 && (checkValV2 (.scalar (IV _)) I128 &&
      (checkValV2 (.scalar (IV _)) I128 && (checkValV2 (.scalar (IV _)) I128 &&
      (checkValV2 (.scalar (IV _)) I128 && true))))) = true
    rw [cvIV, cvIV, cvIV, cvIV, cvIV]; rfl
  have hObs : symObligationsHoldV2 (qArgs s0 s1 s2 s3 s4) cm qObs :=
    ⟨⟨_, rfl, cvI64 h0⟩, ⟨_, hC0, cvIV _⟩, ⟨_, rfl, cvI64 h1⟩, ⟨_, hC1, cvIV _⟩,
     ⟨_, rfl, cvI64 h2⟩, ⟨_, hC2, cvIV _⟩, ⟨_, rfl, cvI64 h3⟩, ⟨_, hC3, cvIV _⟩,
     ⟨_, rfl, cvI64 h4⟩, ⟨_, hC4, cvIV _⟩,
     ⟨_, hC0, cvIV _⟩, ⟨_, hA, cvIV _⟩, ⟨_, hC2, cvIV _⟩, ⟨_, hB, cvIV _⟩, ⟨_, hAB, cvIV _⟩,
     ⟨_, hC4, cvIV _⟩, ⟨_, hC, cvIV _⟩, ⟨_, hE0, cvIV _⟩,
     ⟨_, hC1, cvIV _⟩, ⟨_, hD, cvIV _⟩, ⟨_, hC3, cvIV _⟩, ⟨_, hE, cvIV _⟩, ⟨_, hE1, cvIV _⟩,
     ⟨_, hC2, cvIV _⟩, ⟨_, hF, cvIV _⟩, ⟨_, hC4, cvIV _⟩, ⟨_, hG, cvIV _⟩, ⟨_, hE2, cvIV _⟩,
     ⟨_, hC3, cvIV _⟩, ⟨_, hH, cvIV _⟩, ⟨_, hC4, cvIV _⟩, ⟨_, hI, cvIV _⟩,
     ⟨_, hE0, cvIV _⟩, ⟨_, hE1, cvIV _⟩, ⟨_, hE2, cvIV _⟩, ⟨_, hH, cvIV _⟩, ⟨_, hI, cvIV _⟩,
     ⟨_, hE0, cvIV _⟩, ⟨_, hE1, cvIV _⟩, ⟨_, hE2, cvIV _⟩, ⟨_, hH, cvIV _⟩, ⟨_, hI, cvIV _⟩,
     ⟨_, hEv, hStruct⟩, trivial⟩
  have hHolds : SymTreeHoldsV2 (entryProgForBody Captured.program 0)
      ⟨qArgs s0 s1 s2 s3 s4, cm⟩ (fun o => o = qOut s0 s1 s2 s3 s4 cm)
      (fun _ _ _ => False) (fun _ _ _ _ _ _ => False) qTree :=
    SymTreeHoldsV2.ret_entry hObs hCM hEv rfl rfl rfl
  have hArgLen : ∀ j, j < Captured.body_0.argumentCount →
      ∃ v, Trusted.MirSemantics.getElem? (qArgs s0 s1 s2 s3 s4) j = some v := by
    intro j hj
    match j, hj with
    | 0, _ => exact ⟨_, rfl⟩
    | 1, _ => exact ⟨_, rfl⟩
    | 2, _ => exact ⟨_, rfl⟩
    | 3, _ => exact ⟨_, rfl⟩
    | 4, _ => exact ⟨_, rfl⟩
    | n + 5, h => exact absurd h (by change ¬ (n + 5 < 5); omega)
  exact exact_of_tree_total (p := Captured.program) (defId := 0) (body := Captured.body_0)
    rfl rfl (hValidQ h0 h1 h2 h3 h4 cm hCM) rfl hArgLen hExec hHolds

theorem i64_inv {v : Val} (h : checkValV2 v (.int .i64 true) = true) :
    ∃ s, v = .scalar s ∧ isI64 s := by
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
      have hty : MirTy.beq (.int width signed) (.int .i64 true) = true := by
        unfold checkValV2 checkVal Val.ty? at h
        dsimp only at h
        rw [hwf] at h
        exact h
      cases width <;> cases signed <;> first | cases hty | skip
      exact ⟨_, rfl, rfl, rfl, hwf⟩
  | boxPtr _ len => cases len <;> cases h
  | optionVal o => cases o <;> cases h
  | _ => cases h

theorem band_true {a b : Bool} (h : (a && b) = true) : a = true ∧ b = true := by
  cases a <;> cases b <;> first | exact ⟨rfl, rfl⟩ | cases h

theorem args_inv {q : Query} (h : ValidEntryArgsV2 Captured.body_0 q) :
    ∃ s0 s1 s2 s3 s4, isI64 s0 ∧ isI64 s1 ∧ isI64 s2 ∧ isI64 s3 ∧ isI64 s4 ∧
      q = ⟨qArgs s0 s1 s2 s3 s4, q.callerMem⟩ := by
  have hm := h.2.1
  cases q with
  | mk args cm =>
    change checkArgsMatchV2 args [I64, I64, I64, I64, I64] = true at hm
    match args, hm with
    | [a, b, c, d, e], hm =>
      change (checkValV2 a I64 && (checkValV2 b I64 && (checkValV2 c I64 &&
        (checkValV2 d I64 && (checkValV2 e I64 && true))))) = true at hm
      obtain ⟨ha, hm⟩ := band_true hm
      obtain ⟨hb, hm⟩ := band_true hm
      obtain ⟨hc, hm⟩ := band_true hm
      obtain ⟨hd, hm⟩ := band_true hm
      obtain ⟨he, _⟩ := band_true hm
      obtain ⟨s0, rfl, h0⟩ := i64_inv ha
      obtain ⟨s1, rfl, h1⟩ := i64_inv hb
      obtain ⟨s2, rfl, h2⟩ := i64_inv hc
      obtain ⟨s3, rfl, h3⟩ := i64_inv hd
      obtain ⟨s4, rfl, h4⟩ := i64_inv he
      exact ⟨s0, s1, s2, s3, s4, h0, h1, h2, h3, h4, rfl⟩
    | [], hm => cases hm
    | [_], hm =>
      change (_ && false) = true at hm
      rw [Bool.and_false] at hm; cases hm
    | [_, _], hm =>
      change (_ && (_ && false)) = true at hm
      rw [Bool.and_false, Bool.and_false] at hm; cases hm
    | [_, _, _], hm =>
      change (_ && (_ && (_ && false))) = true at hm
      simp only [Bool.and_false] at hm; cases hm
    | [_, _, _, _], hm =>
      change (_ && (_ && (_ && (_ && false)))) = true at hm
      simp only [Bool.and_false] at hm; cases hm
    | _ :: _ :: _ :: _ :: _ :: _ :: _, hm =>
      change (_ && (_ && (_ && (_ && (_ && false))))) = true at hm
      simp only [Bool.and_false] at hm; cases hm

public theorem verify : Expected.claim := by
  refine ⟨rfl, rfl, rfl, rfl, rfl, rfl, ?_, ?_⟩
  · intro defId body hFound
    cases defId with
    | zero =>
      have hEq : Captured.body_0 = body := Option.some.inj hFound
      subst hEq
      refine ⟨hFound, rfl, fun q hV _ => ?_⟩
      obtain ⟨s0, s1, s2, s3, s4, h0, h1, h2, h3, h4, hq⟩ := args_inv hV
      rw [hq]
      exact (q_core h0 h1 h2 h3 h4 q.callerMem hV.1).1
    | succ _ => cases hFound
  · refine ⟨rfl, fun s0 s1 s2 s3 s4 cm h0 h1 h2 h3 h4 hCM => ?_⟩
    obtain ⟨_, hBeh, hDiv, hSat⟩ := q_core h0 h1 h2 h3 h4 cm hCM
    refine ⟨hDiv, ⟨_, hBeh⟩, hSat _ ?_⟩
    have r0 := i64_range h0
    have r1 := i64_range h1
    have r2 := i64_range h2
    have r3 := i64_range h3
    have r4 := i64_range h4
    refine ⟨rfl, _, _, _, _, _, _, _, _, _, _, rfl,
      ⟨rfl, rfl, dec_IV (by constructor <;> omega)⟩,
      ⟨rfl, rfl, dec_IV (by constructor <;> omega)⟩,
      ⟨rfl, rfl, dec_IV (by constructor <;> omega)⟩,
      ⟨rfl, rfl, dec_IV (by constructor <;> omega)⟩,
      ⟨rfl, rfl, dec_IV (by constructor <;> omega)⟩,
      rfl, rfl, rfl, rfl, rfl, ?_, ?_, ?_⟩
    · rintro ⟨e1, e2, e3, e4⟩
      refine ⟨?_, ?_, ?_, ?_, ?_⟩ <;> omega
    · rintro ⟨e1, e3⟩
      refine ⟨?_, ?_⟩ <;> omega
    · rintro ⟨e0, e2, e4⟩
      refine ⟨?_, ?_, ?_⟩ <;> omega

end Proof
