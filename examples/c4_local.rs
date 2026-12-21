// One collocation piece on the case-4 cross-FM field at full depth: prints y0, l and the
// increment for comparison with a high-precision integration (MATH_SPEC.md §2.4 used mpmath).
use cb_spmp_handover::exact::collocate;
use cb_spmp_handover::simd::sin_cycles as s;
fn main() {
    let fs = 96_000.0;
    let d = 16_000.0;
    let f = |_t: f64, y: &[f64; 2]| [(523.25 + d * s(y[1])) / fs, (783.99 + 0.85 * d * s(y[0])) / fs];
    for &y0 in &[[0.1, 0.7], [0.33, 0.21]] {
        for &l in &[1.0, 0.5, 0.25, 0.125, 0.0625] {
            let p = collocate(&f, y0, 0.0, l);
            let inc = [0, 1].map(|v| p[v].c[1..].iter().rev().sum::<f64>());
            println!("{:.17e} {:.17e} {l} {:.17e} {:.17e}", y0[0], y0[1], inc[0], inc[1]);
        }
    }
}
