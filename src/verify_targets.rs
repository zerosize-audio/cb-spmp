//! Pointer-free & boundary-isolated verification units for Google Anneal (`cargo anneal verify`).
//! Anneal captures PostCleanup MIR on these functions and proves UB-freedom + functional contracts
//! in Lean 4 (`anneal/Spec.lean` & `anneal/Proof.lean`).

/// Verifies that circular 32-pair (64-element power-of-two buffer) polyphase halfband indexing
/// in `decimate_2x_to_1x` strictly stays in `0..64` and pairs symmetric taps without overlap.
#[inline(never)]
pub fn hb64_circular_pair_indices(write_idx: usize, pair_k: usize) -> (usize, usize) {
    let idx = write_idx & 63;
    let k = pair_k & 31;
    let i_front = (idx + 64 - k) & 63;
    let i_back = (idx + 1 + k) & 63;
    (i_front, i_back)
}

/// Unsafe SIMD pointer offset helper used by `accumulate_and_shift_ring` for 16-tap x 8-moment matrix.
///
/// # Safety
/// Caller must ensure `d < 8` and `vec_pair_idx < 8` (each NEON `float64x2_t` loads 2 f64s = `2 * vec_pair_idx` in `0..15`).
#[inline(never)]
pub unsafe fn ring16_simd_lane_offset(d: usize, vec_pair_idx: usize) -> usize {
    debug_assert!(d < 8 && vec_pair_idx < 8);
    // Flattened index into [8][16] contiguous f64 table: max = 7 * 16 + 14 = 126, end = 128 <= 128.
    unsafe { d.unchecked_mul(16).unchecked_add(vec_pair_idx.unchecked_mul(2)) }
}

/// Exact integer-scaled (LCM = 315) Legendre polynomial projection of a quartic waveform
/// `f(xi) = b0 + b1*xi + b2*xi^2 + b3*xi^3 + b4*xi^4` on `xi in [-1, 1]`.
/// Proves in Anneal MIR:
/// 1) Zero arithmetic overflow for all Q30 inputs `|b_i| <= (1 << 30)`.
/// 2) Exact DC conservation: if `b1 = b2 = b3 = b4 = 0`, returns `(315 * b0, 0, 0, 0, 0)`.
/// 3) Exact parity separation: if `b1 = b3 = 0` (even symmetry at TZ apex), odd moments `(mu1, mu3) == (0, 0)`.
#[inline(never)]
pub fn exact_quartic_legendre_moments_scaled315(
    b0: i64,
    b1: i64,
    b2: i64,
    b3: i64,
    b4: i64,
) -> (i128, i128, i128, i128, i128) {
    let b0_w = b0 as i128;
    let b1_w = b1 as i128;
    let b2_w = b2 as i128;
    let b3_w = b3 as i128;
    let b4_w = b4 as i128;

    // 315 * mu_0 = 315*b0 + 105*b2 + 63*b4
    let m0 = 315 * b0_w + 105 * b2_w + 63 * b4_w;
    // 315 * mu_1 = 105*b1 + 63*b3
    let m1 = 105 * b1_w + 63 * b3_w;
    // 315 * mu_2 = 42*b2 + 36*b4  (since 315 * 2/15 = 42, 315 * 4/35 = 36)
    let m2 = 42 * b2_w + 36 * b4_w;
    // 315 * mu_3 = 18*b3          (since 315 * 2/35 = 18)
    let m3 = 18 * b3_w;
    // 315 * mu_4 = 8*b4           (since 315 * 8/315 = 8)
    let m4 = 8 * b4_w;

    (m0, m1, m2, m3, m4)
}
