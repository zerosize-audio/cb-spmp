-- anneal/Spec.lean
-- Out-of-line Anneal specification contracts for `src/verify_targets.rs`.
-- Note: Run `cargo anneal init` first if your pinned cargo-anneal alpha release expects
-- version-specific `Trusted.*` header imports, then merge these non-vacuous contracts.

namespace Specs

/-- Caller precondition for `unsafe fn ring16_simd_lane_offset(d, vec_pair_idx)`:
    Non-vacuous (admits 64 valid `(d, vec_pair_idx)` pairs) and guarantees two-lane f64 load stays <= 128. -/
def ring16_simd_lane_offset_safety (d : BitVec 64) (vec_pair_idx : BitVec 64) : Prop :=
  d.toNat < 8 ∧ vec_pair_idx.toNat < 8

def ring16_simd_lane_offset_post (d : BitVec 64) (vec_pair_idx : BitVec 64) (ret : BitVec 64) : Prop :=
  ret.toNat = d.toNat * 16 + vec_pair_idx.toNat * 2 ∧ ret.toNat + 2 ≤ 128

/-- Contract for `hb64_circular_pair_indices`: both circular buffer reads strictly < 64 and never collide. -/
def hb64_circular_pair_post (_write_idx : BitVec 64) (_pair_k : BitVec 64) (i_front i_back : BitVec 64) : Prop :=
  i_front.toNat < 64 ∧ i_back.toNat < 64 ∧ i_front ≠ i_back

/-- Contract for `exact_quartic_legendre_moments_scaled315`:
    1) DC exactness (`b1=b2=b3=b4=0 -> m0 = 315*b0 ∧ m1=0 ∧ m2=0 ∧ m3=0 ∧ m4=0`)
    2) Even-function TZ-apex symmetry (`b1=0 ∧ b3=0 -> m1=0 ∧ m3=0`) -/
def quartic_moments_bounds (b0 b1 b2 b3 b4 : Int) : Prop :=
  |b0| ≤ (2^30 : Int) ∧ |b1| ≤ (2^30 : Int) ∧ |b2| ≤ (2^30 : Int) ∧ |b3| ≤ (2^30 : Int) ∧ |b4| ≤ (2^30 : Int)

def quartic_moments_post (b0 b1 b2 b3 b4 : Int) (m0 m1 m2 m3 m4 : Int) : Prop :=
  m0 = 315 * b0 + 105 * b2 + 63 * b4 ∧
  m1 = 105 * b1 + 63 * b3 ∧
  m2 = 42 * b2 + 36 * b4 ∧
  m3 = 18 * b3 ∧
  m4 = 8 * b4 ∧
  ((b1 = 0 ∧ b2 = 0 ∧ b3 = 0 ∧ b4 = 0) → (m0 = 315 * b0 ∧ m1 = 0 ∧ m2 = 0 ∧ m3 = 0 ∧ m4 = 0)) ∧
  ((b1 = 0 ∧ b3 = 0) → (m1 = 0 ∧ m3 = 0))

end Specs
