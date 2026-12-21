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
    ValidEntryArgsV2 Captured.body_0 ⟨[u32Val L, u32Val M, .bool F, .bool C], cm⟩ := by
  refine ⟨hCM, ?_, ?_, ?_, ?_⟩
  · change (checkValV2 (u32Val L) (.int .i32 false) && (checkValV2 (u32Val M) (.int .i32 false)
      && (checkValV2 (.bool F) .bool && (checkValV2 (.bool C) .bool && true)))) = true
    rw [ck32 hL, ck32 hM]; rfl
  · rfl
  · rfl
  · rfl

theorem nl_core (L M : Nat) (F C : Bool) (hL : L < 4294967296) (hM : M < 4294967296)
    (cm : CallerMemory) (hCM : validCallerMemory cm = true) :
    WellFormedV2 (entryProgForBody Captured.program 0)
        ⟨[u32Val L, u32Val M, .bool F, .bool C], cm⟩ ∧
      BehaviorV2 (entryProgForBody Captured.program 0)
        ⟨[u32Val L, u32Val M, .bool F, .bool C], cm⟩ (nlOut L M F C cm) ∧
      ¬ DivergesV2 (entryProgForBody Captured.program 0)
        ⟨[u32Val L, u32Val M, .bool F, .bool C], cm⟩ ∧
      ∀ post : TerminalOut → Prop, post (nlOut L M F C cm) →
        SatisfiesPostV2 (entryProgForBody Captured.program 0)
          ⟨[u32Val L, u32Val M, .bool F, .bool C], cm⟩ post := by
  have hArgLen : ∀ j, j < Captured.body_0.argumentCount →
      ∃ v, Trusted.MirSemantics.getElem? [u32Val L, u32Val M, Val.bool F, Val.bool C] j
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
    ∃ n, n < 4294967296 ∧ v = u32Val n := by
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
      unfold u32Val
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
      q = ⟨[u32Val L, u32Val M, .bool F, .bool C], q.callerMem⟩ := by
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
