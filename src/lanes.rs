//! Four voices in one vector, or eight.
//!
//! Every number of the voice bank ([`crate::bank`]) is a [`Simd`]: `V` lanes of `f64`, one per voice,
//! with `V` 4 or 8. A frequency law or a feedback network is written once, for any `Simd`, and compiled
//! for AVX-512, AVX2, NEON and plain Rust; the engine picks the best one that the machine has.
//!
//! A group of four is one AVX2 vector or two NEON vectors. A group of eight is one AVX-512 vector, and
//! where there is no AVX-512, two AVX2 vectors or four NEON vectors.

use std::ops::{Add, Div, Mul, Sub};

/// One number for each voice of a group of four.
pub type Four = [f64; 4];
/// One number for each voice of a group of eight.
pub type Eight = [f64; 8];

/// A mask's bits when every one of `V` lanes says yes.
#[must_use]
pub const fn full<const V: usize>() -> u32 {
    (1 << V) - 1
}

/// The arithmetic of a vector of voices, whatever its width.
///
/// `+`, `-`, `*` and `/` work lane by lane, so nothing that one voice does reaches another. The
/// trait is sealed: only this crate implements it.
///
/// Write the arithmetic out, or put it in functions marked `#[inline(always)]`: a closure or function
/// that the compiler does not inline is compiled without the vector instructions, and is slow.
pub trait Lane:
    sealed::Sealed + Copy + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self>
{
    /// A yes or no for each lane.
    type Mask: Copy;

    /// `x` in every lane.
    fn splat(x: f64) -> Self;
    /// `self · b + c`
    fn mul_add(self, b: Self, c: Self) -> Self;
    /// `c − self · b`
    fn neg_mul_add(self, b: Self, c: Self) -> Self;
    /// The smaller of each lane.
    fn min(self, b: Self) -> Self;
    /// The larger of each lane.
    fn max(self, b: Self) -> Self;
    /// Magnitudes.
    fn abs(self) -> Self;
    /// The largest integer that is not above.
    fn floor(self) -> Self;
    /// `self < b`; no for a NaN.
    fn below(self, b: Self) -> Self::Mask;
    /// `self <= b`; no for a NaN.
    fn at_most(self, b: Self) -> Self::Mask;
    /// Lanes of `a` where the mask says yes, others of `b`.
    fn pick(mask: Self::Mask, a: Self, b: Self) -> Self;
    /// Both masks say yes.
    fn both(a: Self::Mask, b: Self::Mask) -> Self::Mask;
    /// One of the masks says yes.
    fn either(a: Self::Mask, b: Self::Mask) -> Self::Mask;
    /// A bit for each lane, lane 0 the lowest.
    fn bits(mask: Self::Mask) -> u32;

    /// `sin 2πx`, to about one unit in the last place.
    ///
    /// The argument is reduced in cycles, which is exact, to `y` within a quarter turn of 0. There `sin 2πy`
    /// is `y P(y²)`, with the polynomial of least error among those of its degree: 5.4e-17, nearly all of it
    /// from rounding the first coefficient, 2π.
    #[cfg_attr(optimised, inline(always))]
    fn sin_cycles(self) -> Self {
        const ROUND: f64 = 6_755_399_441_055_744.0; // 1.5·2^52: adding it rounds to an integer
        const P: [f64; 9] = [
            0.100_714_943_778_441_28,
            -0.717_685_441_210_413_4,
            3.819_922_805_319_534_7,
            -15.094_641_369_137_236,
            42.058_693_915_280_73,
            -76.705_859_752_634_61,
            81.605_249_276_071_72,
            -41.341_702_240_399_75,
            std::f64::consts::TAU,
        ];
        let half = Self::splat(0.5);
        let y = self - ((self + Self::splat(ROUND)) - Self::splat(ROUND));
        // past a quarter turn the sine comes back: y → ±½ − y
        let y = y.min(half - y);
        let y = y.max(Self::splat(-0.5) - y);
        let y2 = y * y;
        let mut p = Self::splat(P[0]);
        for c in &P[1..] {
            p = p.mul_add(y2, Self::splat(*c));
        }
        p * y
    }
}

/// `V` lanes of `f64`, one per voice: a [`Lane`] that is made from and read as an array.
///
/// `S: Simd` is a vector of four voices and `S: Simd<8>` one of eight. It is there to be used in
/// [`Law`](crate::bank::Law) and [`Network`](crate::bank::Network).
pub trait Simd<const V: usize = 4>: Lane {
    /// The lanes of `x`.
    fn new(x: [f64; V]) -> Self;
    /// The lanes, for arithmetic that this trait does not have.
    fn to_array(self) -> [f64; V];

    /// The lanes of several vectors.
    #[doc(hidden)]
    #[cfg_attr(optimised, inline(always))]
    fn to_arrays<const N: usize>(all: &[Self; N]) -> [[f64; V]; N] {
        let mut out = [[0.0; V]; N];
        for i in 0..N {
            out[i] = all[i].to_array();
        }
        out
    }
}

mod sealed {
    pub trait Sealed {}
}

/// Work for the best vectors this machine has.
///
/// `run`, and everything it calls that computes, has to be inlined: only then does it become part of
/// the function that has the vector instructions.
#[doc(hidden)]
pub trait Job<const V: usize> {
    type Output;
    fn run<S: Simd<V>>(self) -> Self::Output;
}

/// The widths a group can have: `Group: Width<4>` and `Group: Width<8>`.
///
/// The bank's functions ask for `Group: Width<V>`, which holds for `V` 4 and 8 and is how they reach
/// the vectors of that width. Sealed.
pub trait Width<const V: usize>: sealed::Sealed {
    /// Does a job on the best vectors of this width that the machine has.
    #[doc(hidden)]
    fn run<J: Job<V>>(job: J) -> J::Output;
}

/// The marker that has a [`Width`] for each supported number of voices.
#[derive(Clone, Copy, Debug)]
pub struct Group;

impl sealed::Sealed for Group {}

/// Does a [`Job`]. [`Width::run`] is the only place that chooses between the backends.
#[inline]
pub(crate) fn run<const V: usize, J: Job<V>>(job: J) -> J::Output
where
    Group: Width<V>,
{
    Group::run(job)
}

impl Width<4> for Group {
    #[inline]
    fn run<J: Job<4>>(job: J) -> J::Output {
        if crate::simd::scalar_forced() {
            return on_any(job);
        }
        #[cfg(target_arch = "x86_64")]
        if std::arch::is_x86_feature_detected!("avx2") && std::arch::is_x86_feature_detected!("fma") {
            #[target_feature(enable = "avx2,fma")]
            fn on_avx2<J: Job<4>>(job: J) -> J::Output {
                job.run::<avx::Avx>()
            }
            /// The same instructions, but 32 registers for them instead of 16.
            #[target_feature(enable = "avx2,fma,avx512f,avx512vl")]
            fn on_avx512<J: Job<4>>(job: J) -> J::Output {
                job.run::<avx::Avx>()
            }
            if std::arch::is_x86_feature_detected!("avx512f") && std::arch::is_x86_feature_detected!("avx512vl") {
                // SAFETY: the CPU has all four features.
                return unsafe { on_avx512(job) };
            }
            // SAFETY: the CPU has both features.
            return unsafe { on_avx2(job) };
        }
        #[cfg(target_arch = "aarch64")]
        return job.run::<neon::Neon>();
        #[cfg(not(target_arch = "aarch64"))]
        on_any(job)
    }
}

/// Whether groups of eight skip AVX-512 and use two AVX2 vectors: for tests and measurements.
static NO_AVX512: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Makes groups of eight use two AVX2 vectors even where the CPU has AVX-512 (`true`), or the best
/// vectors again (`false`). For tests and measurements.
pub fn set_avoid_avx512(on: bool) {
    NO_AVX512.store(on, std::sync::atomic::Ordering::Relaxed);
}

impl Width<8> for Group {
    #[inline]
    fn run<J: Job<8>>(job: J) -> J::Output {
        if crate::simd::scalar_forced() {
            return on_any(job);
        }
        #[cfg(target_arch = "x86_64")]
        {
            if !NO_AVX512.load(std::sync::atomic::Ordering::Relaxed)
                && std::arch::is_x86_feature_detected!("avx512f")
                && std::arch::is_x86_feature_detected!("avx512dq")
                && std::arch::is_x86_feature_detected!("avx512vl")
            {
                #[target_feature(enable = "avx2,fma,avx512f,avx512dq,avx512vl")]
                fn on_avx512<J: Job<8>>(job: J) -> J::Output {
                    job.run::<avx512::Avx512>()
                }
                // SAFETY: the CPU has these features.
                return unsafe { on_avx512(job) };
            }
            if std::arch::is_x86_feature_detected!("avx2") && std::arch::is_x86_feature_detected!("fma") {
                #[target_feature(enable = "avx2,fma")]
                fn on_avx2<J: Job<8>>(job: J) -> J::Output {
                    job.run::<pair::Pair<avx::Avx>>()
                }
                // SAFETY: the CPU has both features.
                return unsafe { on_avx2(job) };
            }
        }
        #[cfg(target_arch = "aarch64")]
        return job.run::<pair::Pair<neon::Neon>>();
        #[cfg(not(target_arch = "aarch64"))]
        on_any(job)
    }
}

#[inline(never)]
fn on_any<const V: usize, J: Job<V>>(job: J) -> J::Output {
    job.run::<portable::Portable<V>>()
}

/// Two vectors of four as one of eight.
mod pair {
    use super::{Add, Div, Lane, Mul, Simd, Sub, sealed::Sealed};

    #[derive(Clone, Copy)]
    pub(super) struct Pair<S>(S, S);

    impl<S> Sealed for Pair<S> {}

    macro_rules! ops {
        ($($trait:ident $method:ident),+) => {$(
            impl<S: Lane> $trait for Pair<S> {
                type Output = Self;
                #[inline(always)]
                fn $method(self, rhs: Self) -> Self {
                    Self(self.0.$method(rhs.0), self.1.$method(rhs.1))
                }
            }
        )+};
    }
    ops!(Add add, Sub sub, Mul mul, Div div);

    impl<S: Lane> Lane for Pair<S> {
        type Mask = (S::Mask, S::Mask);

        #[inline(always)]
        fn splat(x: f64) -> Self {
            Self(S::splat(x), S::splat(x))
        }
        #[inline(always)]
        fn mul_add(self, b: Self, c: Self) -> Self {
            Self(self.0.mul_add(b.0, c.0), self.1.mul_add(b.1, c.1))
        }
        #[inline(always)]
        fn neg_mul_add(self, b: Self, c: Self) -> Self {
            Self(self.0.neg_mul_add(b.0, c.0), self.1.neg_mul_add(b.1, c.1))
        }
        #[inline(always)]
        fn min(self, b: Self) -> Self {
            Self(self.0.min(b.0), self.1.min(b.1))
        }
        #[inline(always)]
        fn max(self, b: Self) -> Self {
            Self(self.0.max(b.0), self.1.max(b.1))
        }
        #[inline(always)]
        fn abs(self) -> Self {
            Self(self.0.abs(), self.1.abs())
        }
        #[inline(always)]
        fn floor(self) -> Self {
            Self(self.0.floor(), self.1.floor())
        }
        #[inline(always)]
        fn below(self, b: Self) -> Self::Mask {
            (self.0.below(b.0), self.1.below(b.1))
        }
        #[inline(always)]
        fn at_most(self, b: Self) -> Self::Mask {
            (self.0.at_most(b.0), self.1.at_most(b.1))
        }
        #[inline(always)]
        fn pick(mask: Self::Mask, a: Self, b: Self) -> Self {
            Self(S::pick(mask.0, a.0, b.0), S::pick(mask.1, a.1, b.1))
        }
        #[inline(always)]
        fn both(a: Self::Mask, b: Self::Mask) -> Self::Mask {
            (S::both(a.0, b.0), S::both(a.1, b.1))
        }
        #[inline(always)]
        fn either(a: Self::Mask, b: Self::Mask) -> Self::Mask {
            (S::either(a.0, b.0), S::either(a.1, b.1))
        }
        #[inline(always)]
        fn bits(mask: Self::Mask) -> u32 {
            S::bits(mask.0) | S::bits(mask.1) << 4
        }
    }

    impl<S: Simd<4>> Simd<8> for Pair<S> {
        #[inline(always)]
        fn new(x: [f64; 8]) -> Self {
            Self(S::new([x[0], x[1], x[2], x[3]]), S::new([x[4], x[5], x[6], x[7]]))
        }
        #[inline(always)]
        fn to_array(self) -> [f64; 8] {
            let (a, b) = (self.0.to_array(), self.1.to_array());
            [a[0], a[1], a[2], a[3], b[0], b[1], b[2], b[3]]
        }
    }
}

/// Portable backend. Multiply-adds are not fused: without hardware support that is a library call.
mod portable {
    use super::{Add, Div, Lane, Mul, Simd, Sub, sealed::Sealed};

    #[derive(Clone, Copy)]
    pub(super) struct Portable<const V: usize>([f64; V]);

    impl<const V: usize> Sealed for Portable<V> {}

    macro_rules! ops {
        ($($trait:ident $method:ident $op:tt),+) => {$(
            impl<const V: usize> $trait for Portable<V> {
                type Output = Self;
                #[inline(always)]
                #[allow(clippy::assign_op_pattern)] // its fix would write one operator into all four
                fn $method(mut self, rhs: Self) -> Self {
                    for i in 0..V {
                        self.0[i] = self.0[i] $op rhs.0[i];
                    }
                    self
                }
            }
        )+};
    }
    ops!(Add add +, Sub sub -, Mul mul *, Div div /);

    impl<const V: usize> Lane for Portable<V> {
        type Mask = [bool; V];

        #[inline(always)]
        fn splat(x: f64) -> Self {
            Self([x; V])
        }
        #[inline(always)]
        fn mul_add(self, b: Self, c: Self) -> Self {
            self * b + c
        }
        #[inline(always)]
        fn neg_mul_add(self, b: Self, c: Self) -> Self {
            c - self * b
        }
        #[inline(always)]
        fn min(self, b: Self) -> Self {
            Self(std::array::from_fn(|i| if self.0[i] < b.0[i] { self.0[i] } else { b.0[i] }))
        }
        #[inline(always)]
        fn max(self, b: Self) -> Self {
            Self(std::array::from_fn(|i| if self.0[i] > b.0[i] { self.0[i] } else { b.0[i] }))
        }
        #[inline(always)]
        fn abs(self) -> Self {
            Self(self.0.map(f64::abs))
        }
        #[inline(always)]
        fn floor(self) -> Self {
            Self(self.0.map(f64::floor))
        }
        #[inline(always)]
        fn below(self, b: Self) -> Self::Mask {
            std::array::from_fn(|i| self.0[i] < b.0[i])
        }
        #[inline(always)]
        fn at_most(self, b: Self) -> Self::Mask {
            std::array::from_fn(|i| self.0[i] <= b.0[i])
        }
        #[inline(always)]
        fn pick(mask: Self::Mask, a: Self, b: Self) -> Self {
            Self(std::array::from_fn(|i| if mask[i] { a.0[i] } else { b.0[i] }))
        }
        #[inline(always)]
        fn both(a: Self::Mask, b: Self::Mask) -> Self::Mask {
            std::array::from_fn(|i| a[i] & b[i])
        }
        #[inline(always)]
        fn either(a: Self::Mask, b: Self::Mask) -> Self::Mask {
            std::array::from_fn(|i| a[i] | b[i])
        }
        #[inline(always)]
        fn bits(mask: Self::Mask) -> u32 {
            (0..V).fold(0, |bits, i| bits | u32::from(mask[i]) << i)
        }
    }

    impl<const V: usize> Simd<V> for Portable<V> {
        #[inline(always)]
        fn new(x: [f64; V]) -> Self {
            Self(x)
        }
        #[inline(always)]
        fn to_array(self) -> [f64; V] {
            self.0
        }
    }
}

/// Implements the operators with intrinsics.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
macro_rules! intrinsic_ops {
    ($type:ident, $($trait:ident $method:ident ($a:ident, $b:ident) $body:expr),+) => {$(
        impl $trait for $type {
            type Output = Self;
            #[inline(always)]
            fn $method(self, rhs: Self) -> Self {
                let ($a, $b) = (self, rhs);
                // SAFETY: values of this type exist only where its instructions do (module docs).
                unsafe { $body }
            }
        }
    )+};
}

/// AVX2 and FMA.
///
/// Its values are created only inside [`run`]'s inner functions, which are called after the CPU has
/// been checked. That is what every `unsafe` block here relies on.
#[cfg(target_arch = "x86_64")]
mod avx {
    #[allow(clippy::wildcard_imports)]
    use std::arch::x86_64::*;

    use super::{Add, Div, Lane, Mul, Simd, Sub, sealed::Sealed};

    #[derive(Clone, Copy)]
    pub(super) struct Avx(__m256d);

    impl Sealed for Avx {}

    intrinsic_ops!(Avx,
        Add add (a, b) Self(_mm256_add_pd(a.0, b.0)),
        Sub sub (a, b) Self(_mm256_sub_pd(a.0, b.0)),
        Mul mul (a, b) Self(_mm256_mul_pd(a.0, b.0)),
        Div div (a, b) Self(_mm256_div_pd(a.0, b.0)));

    // SAFETY of every block below: see the module docs. No intrinsic here takes a pointer except the
    // unaligned load and store of a four-element array.
    impl Lane for Avx {
        type Mask = __m256d;

        #[inline(always)]
        fn splat(x: f64) -> Self {
            Self(unsafe { _mm256_set1_pd(x) })
        }
        #[inline(always)]
        fn mul_add(self, b: Self, c: Self) -> Self {
            Self(unsafe { _mm256_fmadd_pd(self.0, b.0, c.0) })
        }
        #[inline(always)]
        fn neg_mul_add(self, b: Self, c: Self) -> Self {
            Self(unsafe { _mm256_fnmadd_pd(self.0, b.0, c.0) })
        }
        #[inline(always)]
        fn min(self, b: Self) -> Self {
            Self(unsafe { _mm256_min_pd(self.0, b.0) })
        }
        #[inline(always)]
        fn max(self, b: Self) -> Self {
            Self(unsafe { _mm256_max_pd(self.0, b.0) })
        }
        #[inline(always)]
        fn abs(self) -> Self {
            Self(unsafe { _mm256_andnot_pd(_mm256_set1_pd(-0.0), self.0) })
        }
        #[inline(always)]
        fn floor(self) -> Self {
            Self(unsafe { _mm256_floor_pd(self.0) })
        }
        #[inline(always)]
        fn below(self, b: Self) -> Self::Mask {
            unsafe { _mm256_cmp_pd::<_CMP_LT_OQ>(self.0, b.0) }
        }
        #[inline(always)]
        fn at_most(self, b: Self) -> Self::Mask {
            unsafe { _mm256_cmp_pd::<_CMP_LE_OQ>(self.0, b.0) }
        }
        #[inline(always)]
        fn pick(mask: Self::Mask, a: Self, b: Self) -> Self {
            Self(unsafe { _mm256_blendv_pd(b.0, a.0, mask) })
        }
        #[inline(always)]
        fn both(a: Self::Mask, b: Self::Mask) -> Self::Mask {
            unsafe { _mm256_and_pd(a, b) }
        }
        #[inline(always)]
        fn either(a: Self::Mask, b: Self::Mask) -> Self::Mask {
            unsafe { _mm256_or_pd(a, b) }
        }
        #[inline(always)]
        fn bits(mask: Self::Mask) -> u32 {
            unsafe { _mm256_movemask_pd(mask) }.cast_unsigned()
        }
    }

    impl Simd<4> for Avx {
        #[inline(always)]
        fn new(x: [f64; 4]) -> Self {
            Self(unsafe { _mm256_loadu_pd(x.as_ptr()) })
        }
        #[inline(always)]
        fn to_array(self) -> [f64; 4] {
            let mut out = [0.0; 4];
            unsafe { _mm256_storeu_pd(out.as_mut_ptr(), self.0) };
            out
        }
    }
}

/// NEON, which every aarch64 CPU has: two vectors of two.
#[cfg(target_arch = "aarch64")]
mod neon {
    #[allow(clippy::wildcard_imports)]
    use std::arch::aarch64::*;

    use super::{Add, Div, Lane, Mul, Simd, Sub, sealed::Sealed};

    #[derive(Clone, Copy)]
    pub(super) struct Neon(float64x2_t, float64x2_t);

    impl Sealed for Neon {}

    intrinsic_ops!(Neon,
        Add add (a, b) Self(vaddq_f64(a.0, b.0), vaddq_f64(a.1, b.1)),
        Sub sub (a, b) Self(vsubq_f64(a.0, b.0), vsubq_f64(a.1, b.1)),
        Mul mul (a, b) Self(vmulq_f64(a.0, b.0), vmulq_f64(a.1, b.1)),
        Div div (a, b) Self(vdivq_f64(a.0, b.0), vdivq_f64(a.1, b.1)));

    // SAFETY of every block below: NEON is part of the aarch64 baseline. No intrinsic here takes a
    // pointer except the loads and stores of a four-element array.
    impl Lane for Neon {
        type Mask = (uint64x2_t, uint64x2_t);

        #[inline(always)]
        fn splat(x: f64) -> Self {
            unsafe { Self(vdupq_n_f64(x), vdupq_n_f64(x)) }
        }
        #[inline(always)]
        fn mul_add(self, b: Self, c: Self) -> Self {
            unsafe { Self(vfmaq_f64(c.0, self.0, b.0), vfmaq_f64(c.1, self.1, b.1)) }
        }
        #[inline(always)]
        fn neg_mul_add(self, b: Self, c: Self) -> Self {
            unsafe { Self(vfmsq_f64(c.0, self.0, b.0), vfmsq_f64(c.1, self.1, b.1)) }
        }
        #[inline(always)]
        fn min(self, b: Self) -> Self {
            Self::pick(self.below(b), self, b)
        }
        #[inline(always)]
        fn max(self, b: Self) -> Self {
            Self::pick(b.below(self), self, b)
        }
        #[inline(always)]
        fn abs(self) -> Self {
            unsafe { Self(vabsq_f64(self.0), vabsq_f64(self.1)) }
        }
        #[inline(always)]
        fn floor(self) -> Self {
            unsafe { Self(vrndmq_f64(self.0), vrndmq_f64(self.1)) }
        }
        #[inline(always)]
        fn below(self, b: Self) -> Self::Mask {
            unsafe { (vcltq_f64(self.0, b.0), vcltq_f64(self.1, b.1)) }
        }
        #[inline(always)]
        fn at_most(self, b: Self) -> Self::Mask {
            unsafe { (vcleq_f64(self.0, b.0), vcleq_f64(self.1, b.1)) }
        }
        #[inline(always)]
        fn pick(mask: Self::Mask, a: Self, b: Self) -> Self {
            unsafe { Self(vbslq_f64(mask.0, a.0, b.0), vbslq_f64(mask.1, a.1, b.1)) }
        }
        #[inline(always)]
        fn both(a: Self::Mask, b: Self::Mask) -> Self::Mask {
            unsafe { (vandq_u64(a.0, b.0), vandq_u64(a.1, b.1)) }
        }
        #[inline(always)]
        fn either(a: Self::Mask, b: Self::Mask) -> Self::Mask {
            unsafe { (vorrq_u64(a.0, b.0), vorrq_u64(a.1, b.1)) }
        }
        #[inline(always)]
        fn bits(mask: Self::Mask) -> u32 {
            unsafe {
                // one bit of each lane, moved to its place, then added up
                let low = vandq_u64(mask.0, vcombine_u64(vcreate_u64(1), vcreate_u64(2)));
                let high = vandq_u64(mask.1, vcombine_u64(vcreate_u64(4), vcreate_u64(8)));
                #[allow(clippy::cast_possible_truncation)] // at most 15
                {
                    vaddvq_u64(vaddq_u64(low, high)) as u32
                }
            }
        }
    }

    impl Simd<4> for Neon {
        #[inline(always)]
        fn new(x: [f64; 4]) -> Self {
            unsafe { Self(vld1q_f64(x.as_ptr()), vld1q_f64(x.as_ptr().add(2))) }
        }
        #[inline(always)]
        fn to_array(self) -> [f64; 4] {
            let mut out = [0.0; 4];
            unsafe {
                vst1q_f64(out.as_mut_ptr(), self.0);
                vst1q_f64(out.as_mut_ptr().add(2), self.1);
            }
            out
        }
    }
}

/// AVX-512: eight lanes in one vector.
///
/// Its values are created only inside [`run`]'s inner function, which is called after the CPU has been
/// checked. That is what every `unsafe` block here relies on.
#[cfg(target_arch = "x86_64")]
mod avx512 {
    #[allow(clippy::wildcard_imports)]
    use std::arch::x86_64::*;

    use super::{Add, Div, Lane, Mul, Simd, Sub, sealed::Sealed};

    #[derive(Clone, Copy)]
    pub(super) struct Avx512(__m512d);

    impl Sealed for Avx512 {}

    intrinsic_ops!(Avx512,
        Add add (a, b) Self(_mm512_add_pd(a.0, b.0)),
        Sub sub (a, b) Self(_mm512_sub_pd(a.0, b.0)),
        Mul mul (a, b) Self(_mm512_mul_pd(a.0, b.0)),
        Div div (a, b) Self(_mm512_div_pd(a.0, b.0)));

    // SAFETY of every block below: see the module docs. No intrinsic here takes a pointer except the
    // unaligned load and store of an eight-element array.
    impl Lane for Avx512 {
        type Mask = __mmask8;

        #[inline(always)]
        fn splat(x: f64) -> Self {
            Self(unsafe { _mm512_set1_pd(x) })
        }
        #[inline(always)]
        fn mul_add(self, b: Self, c: Self) -> Self {
            Self(unsafe { _mm512_fmadd_pd(self.0, b.0, c.0) })
        }
        #[inline(always)]
        fn neg_mul_add(self, b: Self, c: Self) -> Self {
            Self(unsafe { _mm512_fnmadd_pd(self.0, b.0, c.0) })
        }
        #[inline(always)]
        fn min(self, b: Self) -> Self {
            Self(unsafe { _mm512_min_pd(self.0, b.0) })
        }
        #[inline(always)]
        fn max(self, b: Self) -> Self {
            Self(unsafe { _mm512_max_pd(self.0, b.0) })
        }
        #[inline(always)]
        fn abs(self) -> Self {
            Self(unsafe { _mm512_abs_pd(self.0) })
        }
        #[inline(always)]
        fn floor(self) -> Self {
            Self(unsafe { _mm512_roundscale_pd::<{ _MM_FROUND_TO_NEG_INF | _MM_FROUND_NO_EXC }>(self.0) })
        }
        #[inline(always)]
        fn below(self, b: Self) -> Self::Mask {
            unsafe { _mm512_cmp_pd_mask::<_CMP_LT_OQ>(self.0, b.0) }
        }
        #[inline(always)]
        fn at_most(self, b: Self) -> Self::Mask {
            unsafe { _mm512_cmp_pd_mask::<_CMP_LE_OQ>(self.0, b.0) }
        }
        #[inline(always)]
        fn pick(mask: Self::Mask, a: Self, b: Self) -> Self {
            Self(unsafe { _mm512_mask_blend_pd(mask, b.0, a.0) })
        }
        #[inline(always)]
        fn both(a: Self::Mask, b: Self::Mask) -> Self::Mask {
            a & b
        }
        #[inline(always)]
        fn either(a: Self::Mask, b: Self::Mask) -> Self::Mask {
            a | b
        }
        #[inline(always)]
        fn bits(mask: Self::Mask) -> u32 {
            u32::from(mask)
        }
    }

    impl Simd<8> for Avx512 {
        #[inline(always)]
        fn new(x: [f64; 8]) -> Self {
            Self(unsafe { _mm512_loadu_pd(x.as_ptr()) })
        }
        #[inline(always)]
        fn to_array(self) -> [f64; 8] {
            let mut out = [0.0; 8];
            unsafe { _mm512_storeu_pd(out.as_mut_ptr(), self.0) };
            out
        }
    }
}
