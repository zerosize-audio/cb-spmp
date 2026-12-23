# Anneal verification of `src/verify_targets.rs`

These are real Google Anneal checks: cargo-anneal 0.2.0-alpha.19, Lean 4, Receipt schema v3, Profile v2 (experimental). Each function in
`src/verify_targets.rs` is its own selected unit. Anneal compiles each one as a standalone crate
`verify_targets` from that same file (edition 2024). It does not compile them as part of `lib.rs`.

| unit | root | receipt status | taint_reasons | axioms | sorry |
|---|---|---|---|---|---|
| `hb64/`    | `hb64_circular_pair_indices`               | `selected_unit_verified` | `[]` | propext, Quot.sound, Classical.choice | 0 |
| `ring16/`  | `ring16_simd_lane_offset` (unsafe fn)      | `selected_unit_verified` | `[]` | propext, Quot.sound | 0 |
| `quartic/` | `exact_quartic_legendre_moments_scaled315` | `selected_unit_verified` | `[]` | propext, Quot.sound | 0 |
| `v3_ring_tap/`   | `v3_ring_tap`   (used by the v3 engine) | `selected_unit_verified` | `[]` | standard (≤ propext, Quot.sound, Classical.choice) | 0 |
| `v3_hb_pair/`    | `v3_hb_pair`    (used by the v3 engine) | `selected_unit_verified` | `[]` | standard (≤ propext, Quot.sound, Classical.choice) | 0 |
| `v3_next_level/` | `v3_next_level` (used by the v3 engine) | `selected_unit_verified` | `[]` | propext, Quot.sound, Classical.choice | 0 |

All six receipts share these values: containment `linux_bwrap` (ExecSeal Tier 1), `spec_warnings: []`, and
the capture configuration target `x86_64-unknown-linux-gnu`, `overflow_checks: false`,
`debug_assertions: false`, `opt_level: 0`, `panic: unwind`, 64-bit pointers, little endian.
No `--allow-*` flag was used. Each receipt selects one root. Together the six
units cover all six function bodies of the file.

The first three units are the v2.2 handover kernels. The `v3_*` units are the helpers the shipped v3
engine actually calls: `src/simd.rs` (scalar, AVX2 and NEON ring kernels), `src/exact.rs`
(`V3Stream`, `OdeOsc`) and the four-voice engine `src/bank/` (`Stream`, `Coupled`) take their indices and
their per-tick piece count from them.

## What is proven (statements in `*/Spec.lean`)

* **hb64_circular_pair_indices(write_idx, pair_k)**: holds for every pair of `usize` inputs and every valid caller
  memory. The call terminates and returns normally, with no panic and no UB. Caller memory is unchanged. It returns
  `(i_front, i_back)` with `i_front < 64`, `i_back < 64`, `i_front != i_back`, and
  `(i_front + i_back) mod 64 = (2*write_idx + 1) mod 64`.
* **ring16_simd_lane_offset(d, vec_pair_idx)** (`unsafe`): the safety precondition is
  `d < 8 && vec_pair_idx < 8`. The proof also shows it is satisfiable (d=v=7) and that it rejects d=8. Under the
  precondition the call returns normally with no UB. In particular `unchecked_mul`/`unchecked_add` do not
  overflow. The result is `ret = d*16 + vec_pair_idx*2` and `ret + 2 <= 128`.
* **exact_quartic_legendre_moments_scaled315(b0..b4)**: holds for ALL five `i64` inputs (not only Q30). The call
  returns normally and leaves caller memory unchanged. The five returned `i128`s decode exactly, with no i128
  wrap-around, to
  `m0 = 315 b0 + 105 b2 + 63 b4`, `m1 = 105 b1 + 63 b3`, `m2 = 42 b2 + 36 b4`, `m3 = 18 b3`, `m4 = 8 b4`.
  The DC clause (b1..b4 = 0 gives (315 b0, 0, 0, 0, 0)) and both parity clauses (even input has no odd
  moments, odd input has no even moments) are also proven.

* **v3_ring_tap(pos, m)**: for every pair of `usize` inputs, the call returns `(row, slot)` with
  `row < 32`, `slot < 32`, `row = m mod 32`, and `(slot + row) mod 32 = pos mod 32`. These are the
  kernel row and ring slot for lag `m`. The AVX2/NEON kernels index with `get_unchecked`, and these
  bounds are what keep those loads in bounds. `ring_dot` asserts the slice lengths (32) at run time.
* **v3_hb_pair(ypos, k)**: for every pair of `usize` inputs, the call returns the symmetric halfband
  taps `(lo, hi)` with `lo < 512`, `hi < 512`, `(lo + (127 − k mod 128) + 1) mod 256 = ypos mod 256`
  and `(hi + (127 + k mod 128) + 1) mod 256 = ypos mod 256`. Both taps are in the 512-entry
  mirrored buffer, at lags `127 ∓ k` behind the newest sample.
* **v3_next_level(level, max_level, finer, coarser)**: for every pair of `u32` and every pair of
  `bool` inputs, let `cap = min(max_level, 12)` and `lvl = min(level, cap)`. The call returns
  `(r, n)` with:
  * `r ≤ cap`, `r ≤ 12` and `n = 2^r` (the `1usize << r` shift cannot overflow);
  * `r ∈ {lvl − 1, lvl, lvl + 1}`;
  * `r = lvl + 1` only if `finer`, and `r + 1 = lvl` only if `coarser ∧ ¬finer`;
  * `r = lvl` when neither flag is set.

  The proof walks all 20 paths of the captured MIR. `v3_next_level/gen/gen.py` writes the
  per-path proof term into `Proof.lean` (`python3 gen/gen.py > Proof.lean`). The Lean kernel
  checks that term like any other proof, so the generator is not trusted.

## Not proven / caveats

* The `v3_*` units cover integer index and control code only. The f64 comparisons that produce
  `finer`/`coarser` in `OdeOsc` and `bank::Coupled` (`excess > 1.0`, `excess < 2^-9`) are outside the proof:
  Anneal 0.2.0-alpha.19's symbolic executor rejects float comparisons (`unsupportedStmt`).
  For that reason `v3_next_level` takes booleans. The moments, collocation and filters are not
  covered by Anneal.

* Proofs use Anneal's default capture configuration, which has overflow checks OFF (release-style arithmetic). For
  `hb64` the spec states the exact index contract. "No arithmetic wrap" is shown only inside the proof
  (intermediate lemmas), not in the spec. Panic-freedom of a debug (`overflow_checks: true`) build was not checked.
  For `ring16` the `debug_assert!` is dead code in this configuration. The precondition alone excludes UB.
* Profile v2 is experimental (see the CAVEAT that `cargo anneal verify` prints). The 3 baseline Stage-0
  TCB assumptions apply (`--verbose` lists them). Correspondence from source to the deployed binary is not established.
* Every receipt carries the two baseline alpha `deferred` items:
  `complete review-surface reporting` and `source-to-deployed-binary correspondence`. As a result
  `check_receipt.py` accepts exactly those two strings and nothing else (see Gate).
* `MathProofs.lean` / `MATHPROOFS_README.md` are a separate Mathlib proof and are not part of this check.

## Reproduce

Prerequisites: the Anneal toolchain is already installed in `~/.cache/anneal/toolchain`, offline via
`--local-archive`. On this machine plain `cargo anneal setup` fails on the TLS proxy. You also need
`bubblewrap` (`apt-get install -y bubblewrap`), because without it the elaboration sandbox fails as root.
Each run takes about 2.5 min and needs about 12 GB of RAM.

```sh
cd anneal
cargo anneal verify --request hb64/request.json    --artifacts artifacts/hb64    --overwrite-artifacts --receipt-out receipt_hb64.json    --lean-memory-mb 12000
cargo anneal verify --request ring16/request.json  --artifacts artifacts/ring16  --overwrite-artifacts --receipt-out receipt_ring16.json  --lean-memory-mb 12000
cargo anneal verify --request quartic/request.json --artifacts artifacts/quartic --overwrite-artifacts --receipt-out receipt_quartic.json --lean-memory-mb 12000
for u in v3_ring_tap v3_hb_pair v3_next_level; do
  cargo anneal verify --request $u/request.json --artifacts artifacts/$u --overwrite-artifacts --receipt-out receipt_$u.json --lean-memory-mb 12000
done
for r in receipt_*.json; do python3 check_receipt.py $r; done
```

## Gate

`python3 check_receipt.py receipt_<unit>.json` passes for all six receipts. It accepts exactly the two
`deferred` items that Anneal 0.2.0-alpha.19 reports in every receipt: "complete review-surface reporting"
and "source-to-deployed-binary correspondence". It prints them as caveats. Any other deferred item fails
the gate.

## Engine proofs (Lean/Mathlib, no Anneal)

`EngineProofs.lean` holds 21 theorems on the formulas the v3 engine evaluates: phase midpoint and event
quadratic (with the handover's versions proved false), Hermite end conditions, Taylor shifts, event-split
additivity, closed-form piece integrals, and ring orientation. It checks with 0 sorry and the standard
axioms. Run it the same way as `MathProofs.lean` (see `MATHPROOFS_README.md`).

`BankProofs.lean` holds 19 theorems on the formulas of the four-voice engine (`src/bank/`): the moments of
steps and changes at events, waveforms as one polynomial with changes at the integers a phase passes, how
close a crossing is found, what the 18-point Gauss rule leaves out of a sine and of a quotient of
polynomials, into how many parts a fast piece has to be cut, the matrix from a piece to its tick, the symmetries of the filter and of the collocation
matrix, and what is left when the solver stops. It checks the same way, with 0 sorry and the standard
axioms; the last lines of each run print them.

What it assumes or leaves out:

* **The Gauss rule.** `RuleError` lists what the proofs take from the 18-point rule: it is linear, its
  weights are positive and it is exact to degree 35. The unit test `the_rule_is_as_the_proof_assumes` checks
  the last two on the table in the code.
* **The kernel's symmetry.** `kernel_folds` starts from a kernel that is even in time. The unit test
  `the_kernel_folds` checks that of the shipped table.
* **Rounding.** The theorems are about real numbers. `tests/truth.rs` compares the f64 results with
  40-digit arithmetic (`scripts/reference_moments.py`).
* **`sin_cycles` in `src/lanes.rs`.** Its polynomial is within 5.4e-17 of the sine by a computation with
  mpmath, not by a proof.
* **Contraction.** `rounds_left` takes the rate at which the iteration converges as given. The code measures
  it in every round.
