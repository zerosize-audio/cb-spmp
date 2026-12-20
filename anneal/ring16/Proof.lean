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



theorem binMulU {a b : Nat} (ha : a < 18446744073709551616) (hb : b < 18446744073709551616)
    (h : a * b < 18446744073709551616) :
    valBinOp? .mulUnchecked (usizeVal a) (usizeVal b) = some (usizeVal (a * b)) := by
  unfold valBinOp? usizeVal
  rw [evalBinOp_mulUnchecked_unsigned_of_lt .isize
    (by rw [modIsize, usize_toNat ha]; exact ha) (by rw [modIsize, usize_toNat hb]; exact hb)
    (by rw [modIsize, usize_toNat ha, usize_toNat hb]; exact h)]
  rw [usize_toNat ha, usize_toNat hb]

theorem binAddU {a b : Nat} (ha : a < 18446744073709551616) (hb : b < 18446744073709551616)
    (h : a + b < 18446744073709551616) :
    valBinOp? .addUnchecked (usizeVal a) (usizeVal b) = some (usizeVal (a + b)) := by
  unfold valBinOp? usizeVal
  rw [evalBinOp_addUnchecked_unsigned_of_lt .isize
    (by rw [modIsize, usize_toNat ha]; exact ha) (by rw [modIsize, usize_toNat hb]; exact hb)
    (by rw [modIsize, usize_toNat ha, usize_toNat hb]; exact h)]
  rw [usize_toNat ha, usize_toNat hb]

theorem evB {args : List Val} {base : MemoryState} {op : BinOp} {l r : SymValV2} {lv rv : Val}
    (hl : l.evalFrom args base = some lv) (hr : r.evalFrom args base = some rv) :
    (SymValV2.binOp op l r).evalFrom args base = valBinOp? op lv rv := by
  rw [SymValV2.evalFrom_binOp, hl, hr]

abbrev uTy : MirTy := .int .isize false
abbrev cU (n : Nat) : SymValV2 := .conc (Spec.usizeVal n)
abbrev eD16 : SymValV2 := .binOp .mulUnchecked (.arg 0) (cU 16)
abbrev eV2 : SymValV2 := .binOp .mulUnchecked (.arg 1) (cU 2)
abbrev eRet : SymValV2 := .binOp .addUnchecked eD16 eV2
abbrev retObs : List SymObligationV2 :=
  [.checkVal (.conc .unit) .unit, .checkVal (.arg 0) uTy, .checkVal eD16 uTy,
   .checkVal (.arg 1) uTy, .checkVal eV2 uTy, .checkVal eRet uTy]
abbrev retLeaf : SymTreeV2 := .ret uTy eRet retObs .entry
abbrev ringCuts : SymCutConfigV2 := ⟨[6], [], []⟩

/-- The full symbolic tree, computed by the kernel-reducible executor. -/
noncomputable def fullTree : SymTreeV2 :=
  match symExecTreeV2 Captured.body_0 ringCuts 200 (initSymFrameV2 0 Captured.body_0) [] with
  | .ok t => t
  | .error _ => .ret .unit (.conc .unit) []

/-- The `debug_assertions`-only branch (dead: `cfg!(debug_assertions)` is the
constant `false` in this capture). -/
noncomputable def deadBranch : SymTreeV2 :=
  match fullTree with
  | .splitBool _ _ _ t => t
  | t => t

set_option maxRecDepth 100000 in
theorem hExec : symExecTreeV2 Captured.body_0 ringCuts 200
    (initSymFrameV2 0 Captured.body_0) [] =
    .ok (.splitBool (.conc (.bool false)) [.checkVal (.conc (.bool false)) .bool]
      retLeaf deadBranch) := rfl

theorem hValid (d v : Nat) (hd : d < 18446744073709551616) (hv : v < 18446744073709551616)
    (cm : CallerMemory) (hCM : validCallerMemory cm = true) :
    ValidEntryArgsV2 Captured.body_0 ⟨[usizeVal d, usizeVal v], cm⟩ := by
  refine ⟨hCM, ?_, ?_, ?_, ?_⟩
  · change (checkValV2 (usizeVal d) uTy && (checkValV2 (usizeVal v) uTy && true)) = true
    rw [checkVal_usize hd, checkVal_usize hv]; rfl
  · rfl
  · rfl
  · rfl

abbrev ringOut (d v : Nat) (cm : CallerMemory) : TerminalOut :=
  .returned ⟨usizeVal (d * 16 + v * 2), cm⟩

theorem ring_core (d v : Nat) (hd : d < 8) (hv : v < 8)
    (cm : CallerMemory) (hCM : validCallerMemory cm = true) :
    WellFormedV2 (entryProgForBody Captured.program 0) ⟨[usizeVal d, usizeVal v], cm⟩ ∧
      BehaviorV2 (entryProgForBody Captured.program 0) ⟨[usizeVal d, usizeVal v], cm⟩
        (ringOut d v cm) ∧
      ¬ DivergesV2 (entryProgForBody Captured.program 0) ⟨[usizeVal d, usizeVal v], cm⟩ ∧
      ∀ post : TerminalOut → Prop, post (ringOut d v cm) →
        SatisfiesPostV2 (entryProgForBody Captured.program 0)
          ⟨[usizeVal d, usizeVal v], cm⟩ post := by
  let base := entryMemoryWithCaller cm
  have hd' : d < 18446744073709551616 := by omega
  have hv' : v < 18446744073709551616 := by omega
  have h16 : eD16.evalFrom [usizeVal d, usizeVal v] base = some (usizeVal (d * 16)) := by
    rw [evB rfl rfl, binMulU hd' (by decide) (by omega)]
  have h2 : eV2.evalFrom [usizeVal d, usizeVal v] base = some (usizeVal (v * 2)) := by
    rw [evB rfl rfl, binMulU hv' (by decide) (by omega)]
  have hR : eRet.evalFrom [usizeVal d, usizeVal v] base = some (usizeVal (d * 16 + v * 2)) := by
    rw [evB h16 h2, binAddU (by omega) (by omega) (by omega)]
  have c := fun {n : Nat} (h : n < 18446744073709551616) => checkVal_usize h
  have hObs : symObligationsHoldV2 [usizeVal d, usizeVal v] cm retObs :=
    ⟨⟨_, rfl, rfl⟩, ⟨_, rfl, c hd'⟩, ⟨_, h16, c (by omega)⟩, ⟨_, rfl, c hv'⟩,
     ⟨_, h2, c (by omega)⟩, ⟨_, hR, c (by omega)⟩, trivial⟩
  have hLeaf : SymTreeHoldsV2 (entryProgForBody Captured.program 0)
      ⟨[usizeVal d, usizeVal v], cm⟩ (fun o => o = ringOut d v cm)
      (fun _ _ _ => False) (fun _ _ _ _ _ _ => False) retLeaf :=
    SymTreeHoldsV2.ret_entry hObs hCM hR rfl rfl rfl
  have hHolds : SymTreeHoldsV2 (entryProgForBody Captured.program 0)
      ⟨[usizeVal d, usizeVal v], cm⟩ (fun o => o = ringOut d v cm)
      (fun _ _ _ => False) (fun _ _ _ _ _ _ => False)
      (.splitBool (.conc (.bool false)) [.checkVal (.conc (.bool false)) .bool]
        retLeaf deadBranch) :=
    ⟨⟨⟨_, rfl, rfl⟩, trivial⟩, false, rfl, fun _ => hLeaf, fun h => nomatch h⟩
  have hArgLen : ∀ j, j < Captured.body_0.argumentCount →
      ∃ w, Trusted.MirSemantics.getElem? [usizeVal d, usizeVal v] j = some w := by
    intro j hj
    match j, hj with
    | 0, _ => exact ⟨_, rfl⟩
    | 1, _ => exact ⟨_, rfl⟩
    | n + 2, h => exact absurd h (by change ¬ (n + 2 < 2); omega)
  exact exact_of_tree_total (p := Captured.program) (defId := 0) (body := Captured.body_0)
    rfl rfl (hValid d v hd' hv' cm hCM) rfl hArgLen hExec hHolds

theorem body_identity : Captured.body_0.identity = Spec.ringIdentity := rfl

/-- Non-vacuity witness for the safety precondition (checked by the kernel,
not part of `Expected.claim`): the extreme in-contract pair `(7, 7)` is
admitted. -/
theorem ringSafety_nonvacuous : Spec.ringSafety ⟨[usizeVal 7, usizeVal 7], ⟨[]⟩⟩ :=
  ⟨7, 7, by decide, by decide, rfl⟩

/-- Positive-polarity sanity: an out-of-contract `d = 8` is rejected by the
precondition. -/
theorem ringSafety_rejects_d8 : ¬ Spec.ringSafety ⟨[usizeVal 8, usizeVal 0], ⟨[]⟩⟩ := by
  intro ⟨d, v, hd, _, hq⟩
  have h1 : usizeVal 8 = usizeVal d := by
    injection hq
  have h2 : (BitVec.ofNat 128 8).toNat = (BitVec.ofNat 128 d).toNat := by
    unfold usizeVal at h1; injection h1 with h1; injection h1 with _ _ h1; rw [h1]
  rw [usize_toNat (by decide), usize_toNat (by omega)] at h2
  omega

public theorem verify : Expected.claim := by
  refine ⟨rfl, rfl, rfl, rfl, rfl, rfl, ?_, ?_⟩
  · intro defId body hFound
    cases defId with
    | zero =>
      have hEq : Captured.body_0 = body := Option.some.inj hFound
      subst hEq
      refine ⟨hFound, rfl, fun q hV hSafe => ?_⟩
      have hS : Spec.ringSafety q := by
        have h : Spec.safetyPre Captured.body_0.identity q := hSafe rfl
        unfold Spec.safetyPre at h
        rw [ite_prop_true body_identity] at h
        exact h
      obtain ⟨d, v, hd, hv, hq⟩ := hS
      have hq' : q = ⟨[usizeVal d, usizeVal v], q.callerMem⟩ := by
        cases q with
        | mk args cm => dsimp only at hq; rw [hq]
      rw [hq']
      exact (ring_core d v hd hv q.callerMem hV.1).1
    | succ _ => cases hFound
  · refine ⟨rfl, rfl, fun d v cm hd hv hCM => ?_⟩
    obtain ⟨_, hBeh, hDiv, hSat⟩ := ring_core d v hd hv cm hCM
    refine ⟨hDiv, ⟨_, hBeh⟩, hSat _ ?_⟩
    exact ⟨rfl, d * 16 + v * 2, rfl, rfl, by omega⟩

end Proof
