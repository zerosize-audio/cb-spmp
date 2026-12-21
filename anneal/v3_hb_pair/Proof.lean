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

theorem modIsize : intWidthModulus .isize = 18446744073709551616 := rfl

theorem usize_toNat {n : Nat} (h : n < 18446744073709551616) :
    (BitVec.ofNat 128 n).toNat = n := by
  change n % (2 ^ 128) = n
  apply Nat.mod_eq_of_lt; omega

theorem trunc_usize {n : Nat} (h : n < 18446744073709551616) :
    truncateBits .isize (BitVec.ofNat 128 n) = BitVec.ofNat 128 n :=
  truncateBits_of_toNat_lt (by rw [modIsize, usize_toNat h]; exact h)

theorem wf_usize {n : Nat} (h : n < 18446744073709551616) :
    ScalarVal.wf ⟨.isize, false, BitVec.ofNat 128 n⟩ = true := by
  unfold ScalarVal.wf; dsimp only; rw [trunc_usize h]; exact beq_self_eq_true _

theorem checkVal_usize {n : Nat} (h : n < 18446744073709551616) :
    checkValV2 (usizeVal n) (.int .isize false) = true := by
  unfold usizeVal checkValV2 checkVal Val.ty?
  dsimp only
  rw [wf_usize h]
  rfl

theorem binAnd {a b : Nat} (ha : a < 18446744073709551616) (hb : b < 18446744073709551616) :
    valBinOp? .bitAnd (usizeVal a) (usizeVal b) = some (usizeVal (Nat.land a b)) := by
  unfold valBinOp? usizeVal
  rw [evalBinOp_bitAnd_eq .isize false _ _ (by rw [modIsize, usize_toNat ha]; exact ha) (by rw [modIsize, usize_toNat hb]; exact hb)]
  rw [usize_toNat ha, usize_toNat hb]
  have hl : Nat.land a b < 18446744073709551616 :=
    Nat.lt_of_le_of_lt (Nat.and_le_left) ha
  rw [trunc_usize hl]

theorem binAdd {a b : Nat} (ha : a < 18446744073709551616) (hb : b < 18446744073709551616) :
    valBinOp? .add (usizeVal a) (usizeVal b) = some (usizeVal ((a + b) % 18446744073709551616)) := by
  unfold valBinOp? usizeVal
  rw [evalBinOp_add_unsigned_eq .isize (by rw [modIsize, usize_toNat ha]; exact ha) (by rw [modIsize, usize_toNat hb]; exact hb)]
  rw [usize_toNat ha, usize_toNat hb, modIsize]
  rfl

theorem binSub {a b : Nat} (ha : a < 18446744073709551616) (hb : b < 18446744073709551616) :
    valBinOp? .sub (usizeVal a) (usizeVal b) =
      some (usizeVal ((a + (18446744073709551616 - b)) % 18446744073709551616)) := by
  unfold valBinOp? usizeVal
  rw [evalBinOp_sub_unsigned_eq .isize (by rw [modIsize, usize_toNat ha]; exact ha) (by rw [modIsize, usize_toNat hb]; exact hb)]
  rw [usize_toNat ha, usize_toNat hb, modIsize]
  rfl

theorem land_mask (x : Nat) (k : Nat) : Nat.land x (2 ^ k - 1) = x % 2 ^ k :=
  Nat.and_two_pow_sub_one_eq_mod x k

theorem land63 (x : Nat) : Nat.land x 63 = x % 64 := land_mask x 6
theorem land31 (x : Nat) : Nat.land x 31 = x % 32 := land_mask x 5
theorem land127 (x : Nat) : Nat.land x 127 = x % 128 := land_mask x 7
theorem land255 (x : Nat) : Nat.land x 255 = x % 256 := land_mask x 8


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

abbrev uTy : MirTy := .int .isize false
abbrev cU (n : Nat) : SymValV2 := .conc (Spec.usizeVal n)
abbrev bAnd (a b : SymValV2) : SymValV2 := .binOp .bitAnd a b
abbrev bAdd (a b : SymValV2) : SymValV2 := .binOp .add a b
abbrev bSub (a b : SymValV2) : SymValV2 := .binOp .sub a b
abbrev retTy : MirTy := .struct_ ⟨1987414035, 16, 3, [0, 8]⟩ [uTy, uTy]

abbrev eY : SymValV2 := bAnd (.arg 0) (cU 255)
abbrev eB : SymValV2 := bAdd eY (cU 128)
abbrev eK : SymValV2 := bAnd (.arg 1) (cU 127)
abbrev eLo : SymValV2 := bAdd eB eK
abbrev eHi : SymValV2 := bSub eB eK
abbrev pairObs : List SymObligationV2 :=
  [.checkVal (.arg 0) uTy, .checkVal eY uTy, .checkVal eB uTy, .checkVal (.arg 1) uTy,
   .checkVal eK uTy, .checkVal eB uTy, .checkVal eK uTy, .checkVal eLo uTy, .checkVal eB uTy,
   .checkVal eK uTy, .checkVal eHi uTy, .checkVal eLo uTy, .checkVal eHi uTy,
   .checkVal (.structVal retTy [eLo, eHi]) retTy]
abbrev pairTree : SymTreeV2 := .ret retTy (.structVal retTy [eLo, eHi]) pairObs .entry

set_option maxRecDepth 100000 in
theorem hExec : symExecTreeV2 Captured.body_0 SymCutConfigV2.empty 200
    (initSymFrameV2 0 Captured.body_0) [] = .ok pairTree := rfl

theorem evB {args : List Val} {base : MemoryState} {op : BinOp} {l r : SymValV2} {lv rv : Val}
    (hl : l.evalFrom args base = some lv) (hr : r.evalFrom args base = some rv) :
    (SymValV2.binOp op l r).evalFrom args base = valBinOp? op lv rv := by
  rw [SymValV2.evalFrom_binOp, hl, hr]

theorem hValid (w k : Nat) (hw : w < 18446744073709551616) (hk : k < 18446744073709551616)
    (cm : CallerMemory) (hCM : validCallerMemory cm = true) :
    ValidEntryArgsV2 Captured.body_0 ⟨[usizeVal w, usizeVal k], cm⟩ := by
  refine ⟨hCM, ?_, ?_, ?_, ?_⟩
  · change (checkValV2 (usizeVal w) uTy && (checkValV2 (usizeVal k) uTy && true)) = true
    rw [checkVal_usize hw, checkVal_usize hk]; rfl
  · rfl
  · rfl
  · rfl

section
variable (w k : Nat) (hw : w < 18446744073709551616) (hk : k < 18446744073709551616)
  (base : MemoryState)

abbrev M : Nat := 18446744073709551616
abbrev vY := w % 256
abbrev vB := (vY w + 128) % M
abbrev vK := k % 128
abbrev vLo := (vB w + vK k) % M
abbrev vHi := (vB w + (M - vK k)) % M

include hw in
theorem evY : eY.evalFrom [usizeVal w, usizeVal k] base = some (usizeVal (vY w)) := by
  rw [evB rfl rfl, binAnd hw (by decide), land255]

include hw in
theorem evBB : eB.evalFrom [usizeVal w, usizeVal k] base = some (usizeVal (vB w)) := by
  rw [evB (evY w k hw base) rfl, binAdd (by dsimp only [vY]; omega) (by decide)]

include hk in
theorem evK : eK.evalFrom [usizeVal w, usizeVal k] base = some (usizeVal (vK k)) := by
  rw [evB rfl rfl, binAnd hk (by decide), land127]

include hw hk in
theorem evLo : eLo.evalFrom [usizeVal w, usizeVal k] base = some (usizeVal (vLo w k)) := by
  rw [evB (evBB w k hw base) (evK w k hk base), binAdd (by dsimp only [vB, M]; omega) (by dsimp only [vK]; omega)]

include hw hk in
theorem evHi : eHi.evalFrom [usizeVal w, usizeVal k] base = some (usizeVal (vHi w k)) := by
  rw [evB (evBB w k hw base) (evK w k hk base), binSub (by dsimp only [vB, M]; omega) (by dsimp only [vK]; omega)]

theorem vB_eq : vB w = w % 256 + 128 := by
  dsimp only [vB, vY, M]; apply Nat.mod_eq_of_lt; omega

theorem vLo_eq : vLo w k = w % 256 + 128 + k % 128 := by
  dsimp only [vLo, vK, M]; rw [vB_eq]; apply Nat.mod_eq_of_lt; omega

theorem vHi_eq : vHi w k = w % 256 + 128 - k % 128 := by
  dsimp only [vHi, vK, M]; rw [vB_eq]
  have h : w % 256 + 128 + (18446744073709551616 - k % 128) =
      (w % 256 + 128 - k % 128) + 18446744073709551616 := by omega
  rw [h, Nat.add_mod_right]; apply Nat.mod_eq_of_lt; omega

theorem math :
    vLo w k < 512 ∧ vHi w k < 512 ∧
      (vLo w k + (127 - k % 128) + 1) % 256 = w % 256 ∧
      (vHi w k + (127 + k % 128) + 1) % 256 = w % 256 := by
  rw [vLo_eq, vHi_eq]
  refine ⟨?_, ?_, ?_, ?_⟩ <;> omega

end

abbrev pairOut (w k : Nat) (cm : CallerMemory) : TerminalOut :=
  .returned ⟨.tuple [usizeVal (vLo w k), usizeVal (vHi w k)], cm⟩

set_option maxRecDepth 100000 in
theorem pair_core (w k : Nat) (hw : w < 18446744073709551616) (hk : k < 18446744073709551616)
    (cm : CallerMemory) (hCM : validCallerMemory cm = true) :
    WellFormedV2 (entryProgForBody Captured.program 0) ⟨[usizeVal w, usizeVal k], cm⟩ ∧
      BehaviorV2 (entryProgForBody Captured.program 0) ⟨[usizeVal w, usizeVal k], cm⟩
        (pairOut w k cm) ∧
      ¬ DivergesV2 (entryProgForBody Captured.program 0) ⟨[usizeVal w, usizeVal k], cm⟩ ∧
      ∀ post : TerminalOut → Prop, post (pairOut w k cm) →
        SatisfiesPostV2 (entryProgForBody Captured.program 0)
          ⟨[usizeVal w, usizeVal k], cm⟩ post := by
  let base := entryMemoryWithCaller cm
  have hY := evY w k hw base
  have hB := evBB w k hw base
  have hK := evK w k hk base
  have hLo := evLo w k hw hk base
  have hHi := evHi w k hw hk base
  have hLolt : vLo w k < 18446744073709551616 := by rw [vLo_eq]; omega
  have hHilt : vHi w k < 18446744073709551616 := by rw [vHi_eq]; omega
  have hBlt : vB w < 18446744073709551616 := by rw [vB_eq]; omega
  have hKlt : vK k < 18446744073709551616 := by dsimp only [vK]; omega
  have hEv : (SymValV2.structVal retTy [eLo, eHi]).evalInMem
      [usizeVal w, usizeVal k] cm = some (.tuple [usizeVal (vLo w k), usizeVal (vHi w k)]) := by
    rw [SymValV2.evalInMem_structVal]
    change (match evalSymValsV2From [usizeVal w, usizeVal k] base [eLo, eHi] with
      | some vs => some (Val.tuple vs)
      | none => none) = _
    unfold evalSymValsV2From
    dsimp only [List.foldr]
    rw [hLo, hHi]
  have hStruct : checkValV2 (.tuple [usizeVal (vLo w k), usizeVal (vHi w k)]) retTy = true := by
    change (checkValV2 (usizeVal (vLo w k)) (.int .isize false) &&
      (checkValV2 (usizeVal (vHi w k)) (.int .isize false) && true)) = true
    rw [checkVal_usize hLolt, checkVal_usize hHilt]; rfl
  have c := fun {n : Nat} (h : n < 18446744073709551616) => checkVal_usize h
  have hObs : symObligationsHoldV2 [usizeVal w, usizeVal k] cm pairObs :=
    ⟨⟨_, rfl, c hw⟩, ⟨_, hY, c (by dsimp only [vY]; omega)⟩, ⟨_, hB, c hBlt⟩, ⟨_, rfl, c hk⟩,
     ⟨_, hK, c hKlt⟩, ⟨_, hB, c hBlt⟩, ⟨_, hK, c hKlt⟩, ⟨_, hLo, c hLolt⟩, ⟨_, hB, c hBlt⟩,
     ⟨_, hK, c hKlt⟩, ⟨_, hHi, c hHilt⟩, ⟨_, hLo, c hLolt⟩, ⟨_, hHi, c hHilt⟩,
     ⟨_, hEv, hStruct⟩, trivial⟩
  have hHolds : SymTreeHoldsV2 (entryProgForBody Captured.program 0)
      ⟨[usizeVal w, usizeVal k], cm⟩ (fun o => o = pairOut w k cm)
      (fun _ _ _ => False) (fun _ _ _ _ _ _ => False) pairTree :=
    SymTreeHoldsV2.ret_entry hObs hCM hEv rfl rfl rfl
  have hArgLen : ∀ j, j < Captured.body_0.argumentCount →
      ∃ v, Trusted.MirSemantics.getElem? [usizeVal w, usizeVal k] j = some v := by
    intro j hj
    match j, hj with
    | 0, _ => exact ⟨_, rfl⟩
    | 1, _ => exact ⟨_, rfl⟩
    | n + 2, h => exact absurd h (by change ¬ (n + 2 < 2); omega)
  exact exact_of_tree_total (p := Captured.program) (defId := 0) (body := Captured.body_0)
    rfl rfl (hValid w k hw hk cm hCM) rfl hArgLen hExec hHolds

theorem usize_inv {v : Val} (h : checkValV2 v (.int .isize false) = true) :
    ∃ n, n < 18446744073709551616 ∧ v = usizeVal n := by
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
      have hty : MirTy.beq (.int width signed) (.int .isize false) = true := by
        unfold checkValV2 checkVal Val.ty? at h
        dsimp only at h
        rw [hwf] at h
        exact h
      cases width <;> cases signed <;> first | cases hty | skip
      have hlt : bits.toNat < 18446744073709551616 := by
        have h2 := hwf
        unfold ScalarVal.wf at h2
        dsimp only at h2
        have h3 : truncateBits .isize bits = bits := eq_of_beq h2
        have h4 := toNat_truncateBits .isize bits
        rw [h3, modIsize] at h4
        rw [h4]; exact Nat.mod_lt _ (by decide)
      refine ⟨bits.toNat, hlt, ?_⟩
      unfold usizeVal
      apply congrArg
      apply congrArg
      apply bitVec_eq_of_toNat_eq
      rw [usize_toNat hlt]
  | boxPtr _ len => cases len <;> cases h
  | optionVal o => cases o <;> cases h
  | _ => cases h


theorem args_inv {q : Query} (h : ValidEntryArgsV2 Captured.body_0 q) :
    ∃ w k, w < 18446744073709551616 ∧ k < 18446744073709551616 ∧
      q = ⟨[usizeVal w, usizeVal k], q.callerMem⟩ := by
  have hm := h.2.1
  cases q with
  | mk args cm =>
    change checkArgsMatchV2 args [.int .isize false, .int .isize false] = true at hm
    match args, hm with
    | [a, b], hm =>
      change (checkValV2 a (.int .isize false) &&
        (checkValV2 b (.int .isize false) && true)) = true at hm
      have ha : checkValV2 a (.int .isize false) = true := by
        cases hA : checkValV2 a (.int .isize false) with
        | true => rfl
        | false => rw [hA] at hm; cases hm
      have hb : checkValV2 b (.int .isize false) = true := by
        cases hB : checkValV2 b (.int .isize false) with
        | true => rfl
        | false => rw [ha, hB] at hm; cases hm
      obtain ⟨w, hw, rfl⟩ := usize_inv ha
      obtain ⟨k, hk, rfl⟩ := usize_inv hb
      exact ⟨w, k, hw, hk, rfl⟩
    | [], hm => cases hm
    | [_], hm =>
      change (_ && false) = true at hm
      rw [Bool.and_false] at hm; cases hm
    | _ :: _ :: _ :: _, hm =>
      change (_ && (_ && false)) = true at hm
      rw [Bool.and_false, Bool.and_false] at hm; cases hm

public theorem verify : Expected.claim := by
  refine ⟨rfl, rfl, rfl, rfl, rfl, rfl, ?_, ?_⟩
  · intro defId body hFound
    cases defId with
    | zero =>
      have hEq : Captured.body_0 = body := Option.some.inj hFound
      subst hEq
      refine ⟨hFound, rfl, fun q hV _ => ?_⟩
      obtain ⟨w, k, hw, hk, hq⟩ := args_inv hV
      rw [hq]
      exact (pair_core w k hw hk q.callerMem hV.1).1
    | succ _ => cases hFound
  · refine ⟨rfl, fun w k cm hw hk hCM => ?_⟩
    have hw' : w < 18446744073709551616 := hw
    have hk' : k < 18446744073709551616 := hk
    obtain ⟨_, hBeh, hDiv, hSat⟩ := pair_core w k hw' hk' cm hCM
    refine ⟨hDiv, ⟨_, hBeh⟩, hSat _ ?_⟩
    obtain ⟨h1, h2, h3, h4⟩ := math w k
    exact ⟨rfl, vLo w k, vHi w k, rfl, h1, h2, h3, h4⟩

end Proof
