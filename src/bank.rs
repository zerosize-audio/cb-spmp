//! `V3Bank<V>`: the v3 filter chain (Kaiser ring + halfband) for `V` voices at once.
//!
//! Every voice's phase, events and collocation stay per voice; what is identical across
//! voices is the filter, which is linear and fixed-size. The bank stores the moment history
//! voice-minor (`[tick][moment][voice]`), so each of the ring's 32×16 coefficients is
//! broadcast once and multiplied into `V` voices with full-width vectors, and the halfband
//! runs across voices the same way. Per voice it does the same arithmetic as [`V3Stream`]
//! (summed in a different order, so outputs agree to rounding).
//!
//! On x86-64 the kernels are compiled a second time with AVX2 + FMA and selected at run time,
//! like the rest of [`crate::simd`].

use crate::exact::{Moments, V3Filter, HB_TAPS, MOMENTS, RING_TICKS};

/// History length of the halfband input (a power of two ≥ `HB_TAPS`).
const HB_RING: usize = 256;

/// The filter chain of `V` voices (`V` a multiple of 4 is best on AVX2).
#[derive(Clone)]
pub struct V3Bank<const V: usize> {
    /// `[tick][moment][voice]`, a ring of `RING_TICKS` ticks.
    mom: Box<[[[f64; V]; MOMENTS]; RING_TICKS]>,
    pos: usize,
    /// Ring outputs at the 2x rate, `[tick][voice]`, stored twice (`HB_RING` apart) so that
    /// the halfband reads a contiguous window without wrapping.
    y: Box<[[f64; V]; 2 * HB_RING]>,
    ypos: usize,
    odd: bool,
}

impl<const V: usize> Default for V3Bank<V> {
    fn default() -> Self {
        Self {
            mom: Box::new([[[0.0; V]; MOMENTS]; RING_TICKS]),
            pos: 0,
            y: Box::new([[0.0; V]; 2 * HB_RING]),
            ypos: 0,
            odd: false,
        }
    }
}

impl<const V: usize> V3Bank<V> {
    /// Pushes one tick's moments of every voice; every second tick returns one 1x output
    /// sample per voice.
    pub fn push(&mut self, f: &V3Filter, mu: &[Moments; V]) -> Option<[f64; V]> {
        #[cfg(target_arch = "x86_64")]
        {
            if crate::simd::avx2_active() {
                // SAFETY: AVX2 and FMA were detected at run time.
                return unsafe { self.push_avx2(f, mu) };
            }
        }
        self.push_generic::<false>(f, mu)
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    unsafe fn push_avx2(&mut self, f: &V3Filter, mu: &[Moments; V]) -> Option<[f64; V]> {
        self.push_generic::<true>(f, mu)
    }

    #[inline(always)]
    fn push_generic<const FMA: bool>(&mut self, f: &V3Filter, mu: &[Moments; V]) -> Option<[f64; V]> {
        #[inline(always)]
        fn fma<const FMA: bool>(a: f64, b: f64, c: f64) -> f64 {
            if FMA { a.mul_add(b, c) } else { a * b + c }
        }
        // transpose the new tick into the ring
        let slot = &mut self.mom[self.pos];
        for d in 0..MOMENTS {
            for v in 0..V {
                slot[d][v] = mu[v][d];
            }
        }
        // ring: eight accumulator sets (by moment index mod 8) hide the FMA latency even
        // when V is a single vector
        let mut acc = [[0.0_f64; V]; 8];
        for m in 0..RING_TICKS {
            let x = &self.mom[crate::verify_targets::v3_ring_tap(self.pos, m).1];
            let b = &f.b[m];
            for d in 0..MOMENTS {
                let (bd, xd, a) = (b[d], &x[d], &mut acc[d % 8]);
                for v in 0..V {
                    a[v] = fma::<FMA>(bd, xd[v], a[v]);
                }
            }
        }
        let mut r = [0.0_f64; V];
        for v in 0..V {
            r[v] = ((acc[0][v] + acc[1][v]) + (acc[2][v] + acc[3][v])) + ((acc[4][v] + acc[5][v]) + (acc[6][v] + acc[7][v]));
        }
        self.pos = (self.pos + 1) % RING_TICKS;
        self.y[self.ypos] = r;
        self.y[self.ypos + HB_RING] = r;
        self.ypos = (self.ypos + 1) % HB_RING;
        self.odd = !self.odd;
        if self.odd {
            return None;
        }
        // halfband over the last HB_TAPS outputs: w[i] is i ticks back from the newest
        let c = (HB_TAPS - 1) / 2;
        // the symmetric taps c − k, c + k (anneal/v3_hb_pair: both in bounds, at the right lags)
        let tap = |k: usize| {
            let (lo, hi) = crate::verify_targets::v3_hb_pair(self.ypos, k);
            (&self.y[lo], &self.y[hi])
        };
        let mut h = [[0.0_f64; V]; 2];
        let centre = tap(0).0;
        for v in 0..V {
            h[0][v] = f.hb[c] * centre[v];
        }
        for (j, k) in (1..=c).step_by(2).enumerate() {
            let ((lo, hi), t, a) = (tap(k), f.hb[c - k], &mut h[j % 2]);
            for v in 0..V {
                a[v] = fma::<FMA>(t, lo[v] + hi[v], a[v]);
            }
        }
        let mut out = [0.0_f64; V];
        for v in 0..V {
            out[v] = h[0][v] + h[1][v];
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exact::V3Stream;

    /// The bank's output equals `V` independent streams to rounding.
    #[test]
    fn bank_matches_streams() {
        let f = V3Filter::new();
        const V: usize = 6;
        let mut bank = V3Bank::<V>::default();
        let mut streams: Vec<V3Stream> = (0..V).map(|_| V3Stream::default()).collect();
        let mut seed = 0x9e37_79b9_u64;
        let mut rnd = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as f64 / (1u64 << 53) as f64 - 0.5
        };
        let mut worst = 0.0_f64;
        for _ in 0..2000 {
            let mu: [Moments; V] = std::array::from_fn(|_| std::array::from_fn(|_| rnd()));
            let b = bank.push(&f, &mu);
            let s: Vec<Option<f64>> = streams.iter_mut().zip(&mu).map(|(st, m)| st.push(&f, m)).collect();
            match b {
                Some(y) => {
                    for v in 0..V {
                        worst = worst.max((y[v] - s[v].unwrap()).abs());
                    }
                }
                None => assert!(s.iter().all(Option::is_none)),
            }
        }
        assert!(worst < 1e-13, "bank vs streams: {worst:e}");
    }
}
