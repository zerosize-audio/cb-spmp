# MathProofs.lean: how to reproduce the check

`anneal/MathProofs.lean` compiles with Lean 4 and Mathlib. It has no `sorry`, no errors and no warnings.

## Versions
- Lean: `leanprover/lean4:v4.37.1` (commit 6be762c4573d467cf3159beda61a8e74cc269a36)
- Mathlib: tag `v4.37.1`, commit `58f6e1abecd1dd1ec62c854c5c1d0aa266502bcf`

## Commands
```sh
curl -sSfL https://raw.githubusercontent.com/leanprover/elan/master/elan-init.sh -o elan-init.sh
sh elan-init.sh -y --default-toolchain none
export PATH=$HOME/.elan/bin:$PATH
elan toolchain install leanprover/lean4:stable && elan default leanprover/lean4:stable   # resolved to v4.37.1
lake new mathproofs math          # creates the project and runs `lake exe cache get` (prebuilt Mathlib oleans)
cd mathproofs
cp /path/to/cb-spmp/anneal/MathProofs.lean .
lake env lean MathProofs.lean
```
To pin exact versions, set `lean-toolchain` to `leanprover/lean4:v4.37.1` and `rev = "v4.37.1"` for mathlib in `lakefile.toml`.

## `#print axioms` output
```
'CbSpmpProofs.quartic_legendre_fastpath_exact' depends on axioms: [propext, Classical.choice, Quot.sound]
'CbSpmpProofs.quartic_orthogonality_vanishing' depends on axioms: [propext, Classical.choice, Quot.sound]
'CbSpmpProofs.citardauq_root_equivalence' depends on axioms: [propext, Classical.choice, Quot.sound]
'CbSpmpProofs.lorentz_self_tzfm_nyquist_bound' depends on axioms: [propext, Classical.choice, Quot.sound]
```
These are only Lean's standard axioms: no `sorryAx` and no custom axioms.

## What changed from the unchecked version
- The theorem statements are unchanged.
- Imports: `Mathlib.Analysis.SpecialFunctions.Integrals` became `...Integrals.Basic`, because the module was split. `Mathlib.Data.Real.Basic` became `Mathlib.Basic.Real.Basic`, because the old module is deprecated.
- The docstring said "Shifted Legendre". It now says "Standard (non-shifted) Legendre polynomials P0..P7 on [-1, 1]".
- Theorems 1 and 2: the old `norm_num` proofs failed. They are replaced by 8 helper lemmas, `integral_Pd_mul_quartic` for d = 0..7. Each lemma:
  - expands `P_d x * q x` into monomials `c_k * x^k` and proves the expansion with `ring`;
  - splits the integral with `integral_add`, `integral_const_mul` and `integral_pow`, proving integrability through `Continuous.intervalIntegrable` and `fun_prop`;
  - closes the result with `norm_num` and `ring`.
- Theorems 3 (Citardauq) and 4 (Lorentz bound): the original proofs compiled unchanged.
