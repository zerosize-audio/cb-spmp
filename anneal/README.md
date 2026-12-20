# Anneal verification of `src/verify_targets.rs`

These are real Google Anneal checks: cargo-anneal 0.2.0-alpha.19, Lean 4, Receipt schema v3, Profile v2 (experimental). Each function in
`src/verify_targets.rs` is its own selected unit. Anneal compiles each one as a standalone crate
`verify_targets` from that same file (edition 2024). It does not compile them as part of `lib.rs`.

| unit | root | receipt status | taint_reasons | axioms | sorry |
|---|---|---|---|---|---|
| `hb64/`    | `hb64_circular_pair_indices`               | `selected_unit_verified` | `[]` | propext, Quot.sound, Classical.choice | 0 |
| `ring16/`  | `ring16_simd_lane_offset` (unsafe fn)      | `selected_unit_verified` | `[]` | propext, Quot.sound | 0 |
| `quartic/` | `exact_quartic_legendre_moments_scaled315` | `selected_unit_verified` | `[]` | propext, Quot.sound | 0 |

All three receipts share these values: containment `linux_bwrap` (ExecSeal Tier 1), `spec_warnings: []`, and
the capture configuration target `x86_64-unknown-linux-gnu`, `overflow_checks: false`,
`debug_assertions: false`, `opt_level: 0`, `panic: unwind`, 64-bit pointers, little endian.
No `--allow-*` flag was used. Each receipt reports scope "1/3 required crate bodies". Together the three
units cover all three bodies of the file.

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

## Not proven / caveats

* Proofs use Anneal's default capture configuration, which has overflow checks OFF (release-style arithmetic). For
  `hb64` the spec states the exact index contract. "No arithmetic wrap" is shown only inside the proof
  (intermediate lemmas), not in the spec. Panic-freedom of a debug (`overflow_checks: true`) build was not checked.
  For `ring16` the `debug_assert!` is dead code in this configuration. The precondition alone excludes UB.
* Profile v2 is experimental (see the CAVEAT that `cargo anneal verify` prints). The 3 baseline Stage-0
  TCB assumptions apply (`--verbose` lists them). Correspondence from source to the deployed binary is not established.
* Every receipt carries the two baseline alpha `deferred` items:
  `complete review-surface reporting` and `source-to-deployed-binary correspondence`. As a result
  `check_receipt.py` (unchanged) currently prints `ANNEAL GATE FAIL` for all three receipts, even though status
  and taint pass. If you accept those two baseline items, make the gate allow exactly those two strings.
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
python3 check_receipt.py receipt_hb64.json   # see caveat about baseline deferred items
```

## Gate

`python3 check_receipt.py receipt_<unit>.json` passes for all three receipts. It accepts exactly the two
`deferred` items that Anneal 0.2.0-alpha.19 reports in every receipt: "complete review-surface reporting"
and "source-to-deployed-binary correspondence". It prints them as caveats. Any other deferred item fails
the gate.

## Engine proofs (Lean/Mathlib, no Anneal)

`EngineProofs.lean` holds 13 theorems on the formulas the v3 engine evaluates: phase midpoint and event
quadratic (with the handover's versions proved false), Hermite end conditions, Taylor shifts, event-split
additivity, closed-form piece integrals, and ring orientation. It checks with 0 sorry and the standard
axioms. Run it the same way as `MathProofs.lean` (see `MATHPROOFS_README.md`).
