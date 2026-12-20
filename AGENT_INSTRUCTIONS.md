> **Status (v3).** This is the original handover plan, kept as received. It has been carried out, and the
> engine has since moved to v3; see `README.md`. Differences from the plan:
> - The Anneal request is per unit: `anneal/{hb64,ring16,quartic}/request.json`, not `anneal/request.json`.
> - The Bluebox wiring is `src/bin/render_shootout/bluebox_adapter.rs`, using bluebox's `process_tzfm` voice. There is no `BlueboxRunner` trait.
> - The function names in Phase 2 are the handover's planned names. The verified ones are the three in `src/verify_targets.rs`.
> - `check_receipt.py` accepts exactly the two items that Anneal 0.2.0-alpha.19 defers in every receipt.

# Coding Agent Execution Plan: Formal Verification (Anneal), `bluebox` Integration & 256x WAV Shootout

## Phase 1: Workspace & `zerosize-audio/bluebox` Wiring
1. Unpack all files in this handover package into a standalone Cargo project `cb-spmp-handover/`.
2. Clone or link `https://github.com/zerosize-audio/bluebox` beside this crate (or via Cargo git dependency):
   ```bash
   git clone https://github.com/zerosize-audio/bluebox ../bluebox
   ```
3. In `src/bin/render_shootout.rs`, locate the `mod bluebox_adapter` trait implementation (`BlueboxRunner`). Inspect `../bluebox/src/lib.rs` (or its oscillator module) and wire its native Saw, Sine, Triangle, Pulse, TZFM, and Hard-Sync entrypoints into `BlueboxRunner::render_case`, then enable `--features bluebox-compare`.

## Phase 2: Formal Verification in Google Anneal (`cargo-anneal` + Lean 4)
Anneal (`github.com/google/anneal`, `cargo-anneal >= 0.2.0-alpha.16`) captures `rustc` PostCleanup MIR and checks verification obligations in the Lean 4 kernel (`Trusted.UnitTheorem` / `Trusted.CrateTheorem`).
- **Important Anneal Alpha Profile Constraint:** Anneal's default Profile v1 supports pointer-free scalar integer/boolean/struct control-flow units, while experimental Profile v2 extends to slices and raw pointers; IEEE-754 floating-point transcendental semantics in MIR are still restricted in alpha.
- **How `src/verify_targets.rs` is architected so Anneal verifies real soundness & math invariants cleanly:**
  1. **Unsafe SIMD Pointer & Ring-Index Bounds (`verify_targets::ring16_offset_safe`, `hb_circular_pair_safe`, `sub_arc_partition_count`):** Exact integer/index preconditions and postconditions verified directly on `rustc` MIR via `cargo anneal verify --request anneal/request.json --receipt-out anneal/receipt.json` using `Anneal.AiPcc` / `Anneal.BitVecArith` with zero `sorry` and empty `taint_reasons: []`.
  2. **Fixed-Point Scaled Integer Orthogonality & Exactness Kernel (`verify_targets::exact_quartic_legendre_moments_q30`):** Implements the exact rational Legendre projection denominators ($3, 5, 15, 35, 315$ scaled by `LCM = 315`) in 128-bit integer arithmetic (`i128`) and proves via Anneal MIR verification that odd moments vanish on even waveforms, DC input produces `(1, 0, 0, 0, 0, 0, 0, 0)`, and zero overflow occurs across full Q30 dynamic range.
  3. **Standalone Lean 4 / Mathlib Real-Analysis Proof (`anneal/MathProofs.lean`):** Machine-checks the continuous real-valued theorems (`bonnet_antideriv_exact`, `quartic_orthogonality_vanishing`, `citardauq_algebraic_equivalence`, and `lorentz_self_tzfm_nyquist_bound`) in Lean 4 with zero `sorry` and standard axioms (`propext`, `Quot.sound`, `Classical.choice`).

### Commands for the Agent to Run & Gate On:
```bash
# 1. Install/check Anneal toolchain if not already installed
cargo anneal --version || (cargo install --locked cargo-anneal && cargo anneal setup)

# 2. Inspect bundled Anneal skills BEFORE editing any Spec.lean / Proof.lean
cargo anneal skill list
cargo anneal skill cargo-anneal
cargo anneal skill spec-authoring
cargo anneal skill proof-scaling

# 3. Pre-flight MIR capture & verification receipt generation
cargo anneal verify \
  --request anneal/request.json \
  --artifacts anneal/artifacts \
  --receipt-out anneal/receipt.json \
  --lean-memory-mb 8192

# 4. Audit receipt: status MUST be "selected_unit_verified" or "crate_verified", taint_reasons MUST be []
python3 anneal/check_receipt.py anneal/receipt.json

# 5. Run standalone Lean 4 continuous real-math verification
lake env lean anneal/MathProofs.lean
```

## Phase 3: Render 3-Way Comparison WAVs & Quantitative Shootout Report
Run the release binary to generate all 32-bit IEEE float WAV files (`48 kHz`, normalized to `-1.0 dBFS` with exact group-delay alignment so sample-by-sample null/diff WAVs work directly in REAPER / Logic / DaVinci Resolve) and `output_wavs/SHOOTOUT_REPORT.md`:

```bash
RUSTFLAGS="-C opt-level=3" cargo run --release --bin render_shootout
# Or with bluebox linked:
RUSTFLAGS="-C opt-level=3" cargo run --release --features bluebox-compare --bin render_shootout
```

### Mandatory WAV Test Matrix Emitted into `output_wavs/`:
1. `01_saw_extreme_tzfm_{cb_spmp,ref_256x,bluebox}.wav` — Irrational audio-rate TZFM ($f_c = 911.3\text{ Hz}, f_m = 2741.9\text{ Hz}$, excursion $\pm 18\text{ kHz}$ reversing down to $-17.1\text{ kHz}$) + sweep.
2. `02_sine_ultrasonic_tzfm_{cb_spmp,ref_256x,bluebox}.wav` — Deep Sine TZFM ($f_c = 613.7\text{ Hz}, f_m = 3411.3\text{ Hz}$, excursion $\pm 42\text{ kHz}$).
3. `03_self_tzfm_inertial_sweep_{cb_spmp,ref_256x,bluebox}.wav` — Single-operator Lorentz-bounded inertial self-TZFM sweeping feedback index $\beta_{\text{self}}$ from $0 \to 12.0$ (demonstrating true zero-crossing self-reversal without Nyquist blowup).
4. `04_cross_2op_symplectic_tzfm_{cb_spmp,ref_256x,bluebox}.wav` — Bidirectional 2-operator Störmer–Verlet cross-TZFM ($A \leftrightarrow B$, irrational $523.25\text{ Hz} \leftrightarrow 783.99\text{ Hz}$, modulation depth sweeping $0 \to 15\text{ kHz}$).
5. `05_cross_tzfm_plus_bidirectional_hardsync_{cb_spmp,ref_256x,bluebox}.wav` — Leader TZFM ($483.1\text{ Hz} \pm 2.4\text{ kHz}$) hard-syncing a Follower Sawtooth ($2197.4\text{ Hz}$ sweeping to $9.5\text{ kHz}$) in Bidirectional & Rising-Edge modes.
6. `06_triangle_var_sym_tzfm_{cb_spmp,ref_256x,bluebox}.wav` — Variable-symmetry Triangle ($\sigma$ morphing $0.5 \to 0.08$) under audio-rate TZFM.
7. `07_pwm_pam_audio_rate_tzfm_{cb_spmp,ref_256x,bluebox}.wav` — Dynamic audio-rate PWM ($d$ modulated at $610\text{ Hz}$) + PAM amplitude ramp under TZFM + Hard Sync.
8. `08_buchla259_wavefolder_tzfm_{cb_spmp,ref_256x,bluebox}.wav` — 5-cell Buchla 259 wavefolder (`drive` sweeping $1.0 \to 9.5$, `bias = 0.18`) driven by a TZFM carrier.
