//! A low-latency output chain, and the economy tier for networks.
//!
//! The standard chain (`exact::V3Filter`) is linear-phase with −202 dB stopbands: a 32-tick
//! projection kernel and a 255-tap halfband, 143 ticks (1.49 ms) of delay. That is the
//! right filter for scoring against a reference. It is not right for a feedback patch
//! through other modules: the oscillator's output, through a filter or a mixer, back into
//! its own FM input. Every tick of filter delay is loop delay, and the loop's sound
//! depends on it (an analog loop has none).
//!
//! [`OutFilter`] is the same two-stage chain with its lengths as parameters. The
//! projection kernel is still applied exactly, in the Legendre basis, to the continuous
//! waveform's moments. [`OutFilter::low_latency`] keeps the standard chain's stopband
//! depth (−197 dB of fold-in against −202 dB) and gives up only its linear phase: a
//! 24-tick kernel and a **minimum-phase** halfband with the amplitude response of a
//! 131-tap Kaiser design. No pre-ringing; the delay is 18.1 ticks (0.19 ms) at 1 kHz and
//! 26.1 at 19 kHz ([`OutFilter::group_delay`] gives it at any frequency).
//!
//! [`Tier`] is a separate saving: coarser defect control for networks, on the standard
//! output chain.

use crate::exact::{gauss_legendre, legendre16, Moments, OdeOsc, MOMENTS};
use std::f64::consts::{PI, TAU};

/// In-place radix-2 FFT (`inverse` includes the `1/n`).
pub fn fft(re: &mut [f64], im: &mut [f64], inverse: bool) {
    let n = re.len();
    assert!(n.is_power_of_two() && im.len() == n);
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = if inverse { TAU } else { -TAU } / len as f64;
        for start in (0..n).step_by(len) {
            for k in 0..len / 2 {
                let (s, c) = (ang * k as f64).sin_cos();
                let (a, b) = (start + k, start + k + len / 2);
                let (tr, ti) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c);
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
            }
        }
        len <<= 1;
    }
    if inverse {
        let k = 1.0 / n as f64;
        re.iter_mut().for_each(|x| *x *= k);
        im.iter_mut().for_each(|x| *x *= k);
    }
}

/// The minimum-phase FIR with the zeros of `h(n)·rⁿ` reflected into the unit circle, the
/// weight then removed: for `r < 1` the stopband's zeros on the unit circle move inside it
/// and come back exactly, so `ln|H|` has no singularity and the cepstrum is accurate. A
/// zero at radius `ρ > 1` lands at `1/(ρr²)` instead of `1/ρ`: an error of order `1 − r`.
fn minimum_phase_at(h: &[f64], r: f64) -> Vec<f64> {
    let n = 1 << 20;
    let (mut re, mut im) = (vec![0.0; n], vec![0.0; n]);
    let mut w = 1.0;
    for (x, hx) in re.iter_mut().zip(h) {
        *x = hx * w;
        w *= r;
    }
    fft(&mut re, &mut im, false);
    for i in 0..n {
        re[i] = 0.5 * (re[i] * re[i] + im[i] * im[i]).ln();
        im[i] = 0.0;
    }
    fft(&mut re, &mut im, true);
    for i in 1..n / 2 {
        re[i] *= 2.0;
    }
    for i in n / 2 + 1..n {
        re[i] = 0.0;
    }
    im.iter_mut().for_each(|x| *x = 0.0);
    fft(&mut re, &mut im, false);
    for i in 0..n {
        let m = re[i].exp();
        let (s, c) = im[i].sin_cos();
        re[i] = m * c;
        im[i] = m * s;
    }
    fft(&mut re, &mut im, true);
    let mut out = re[..h.len()].to_vec();
    let mut w = 1.0;
    for x in out.iter_mut() {
        *x /= w;
        w *= r;
    }
    out
}

/// The minimum-phase FIR with the magnitude response of `h`, of the same length: the
/// cepstral construction on `h(n)·rⁿ` at `1 − r = ε, ε/2, …, ε/32`, extrapolated to
/// `r = 1` (the result is analytic in `r`, and each term has the stopband zeros of `h`
/// exactly, so the extrapolation keeps the stopband).
pub fn minimum_phase(h: &[f64]) -> Vec<f64> {
    const EPS: f64 = 2.0e-3;
    let mut t: Vec<Vec<f64>> = (0..6).map(|k| minimum_phase_at(h, 1.0 - EPS / (1 << k) as f64)).collect();
    // Neville in ε, to ε = 0
    for j in 1..6 {
        for k in (j..6).rev() {
            let q = (1u64 << j) as f64;
            let (lo, hi) = t.split_at_mut(k);
            for (x, y) in hi[0].iter_mut().zip(&lo[k - 1]) {
                *x += (*x - y) / (q - 1.0);
            }
        }
    }
    let mut out = t.pop().unwrap();
    let (s_in, s_out): (f64, f64) = (h.iter().sum(), out.iter().sum());
    out.iter_mut().for_each(|x| *x *= s_in / s_out);
    out
}

/// A Kaiser-windowed half-band low-pass of `taps` taps (odd), unit DC gain.
pub fn kaiser_halfband(taps: usize, beta: f64) -> Vec<f64> {
    let c = (taps - 1) / 2;
    let i0b = crate::bessel_i0(beta);
    let mut h: Vec<f64> = (0..taps)
        .map(|i| {
            let ki = i as i64 - c as i64;
            let r = ki as f64 / (c as f64 + 1.0);
            let win = crate::bessel_i0(beta * (1.0 - r * r).max(0.0).sqrt()) / i0b;
            let z = 0.5 * ki as f64;
            let sinc = if ki == 0 { 1.0 } else if ki % 2 == 0 { 0.0 } else { (PI * z).sin() / (PI * z) };
            0.5 * sinc * win
        })
        .collect();
    let s: f64 = h.iter().sum();
    h.iter_mut().for_each(|x| *x /= s);
    h
}

/// A projection kernel and a decimating FIR of any lengths; see the module documentation.
#[derive(Clone, Debug)]
pub struct OutFilter {
    /// `b[m][d]`: the Legendre coefficients of the kernel's piece over tick `m`.
    pub b: Vec<Moments>,
    /// The 2x → 1x FIR, newest sample first.
    pub hb: Vec<f64>,
}

impl OutFilter {
    /// The low-latency chain's kernel: 24 ticks, Kaiser β = 21 (−197 dB beyond 0.8 cycles
    /// per tick, where the 2x sampling would fold into the audio band; the standard
    /// chain's 32 ticks give −202 dB).
    pub const LL_RING: usize = 24;
    pub const LL_RING_BETA: f64 = 21.0;
    /// The low-latency chain's halfband: 131 taps, β = 21 (−198 dB from 29 kHz at 96 kHz).
    pub const LL_HB_TAPS: usize = 131;
    pub const LL_HB_BETA: f64 = 21.0;

    /// A `ring_ticks`-tick Kaiser-sinc projection kernel (cut-off 0.5 cycles per tick) and
    /// the FIR `hb`.
    pub fn new(ring_ticks: usize, ring_beta: f64, hb: Vec<f64>) -> Self {
        let half = ring_ticks as f64 / 2.0;
        let i0b = crate::bessel_i0(ring_beta);
        let kernel = |tau: f64| {
            let x = tau - half;
            let r = (x / half).clamp(-1.0, 1.0);
            let win = crate::bessel_i0(ring_beta * (1.0 - r * r).max(0.0).sqrt()) / i0b;
            let sinc = if x.abs() < 1e-12 { 1.0 } else { (PI * x).sin() / (PI * x) };
            sinc * win
        };
        let (xs, ws) = gauss_legendre(48);
        let mut b = vec![[0.0; MOMENTS]; ring_ticks];
        for (m, bm) in b.iter_mut().enumerate() {
            for (x, w) in xs.iter().zip(&ws) {
                let u = 0.5 * (x + 1.0);
                let h = kernel(m as f64 + 1.0 - u);
                let p = legendre16(*x);
                for d in 0..MOMENTS {
                    bm[d] += (2 * d + 1) as f64 * 0.5 * w * h * p[d];
                }
            }
        }
        let dc: f64 = b.iter().map(|bm| bm[0]).sum();
        b.iter_mut().for_each(|bm| bm.iter_mut().for_each(|x| *x /= dc));
        Self { b, hb }
    }

    /// The low-latency chain: the stopband depth of the standard chain at about an eighth
    /// of its delay. A 24-tick kernel and the minimum-phase form of a 131-tap halfband.
    pub fn low_latency() -> Self {
        Self::new(Self::LL_RING, Self::LL_RING_BETA, minimum_phase(&kaiser_halfband(Self::LL_HB_TAPS, Self::LL_HB_BETA)))
    }

    /// [`OutFilter::low_latency`] with its halfband left linear-phase: the same amplitude
    /// response at every frequency, a constant delay of 77 ticks. It exists to measure
    /// the low-latency chain against the standard one sample by sample.
    pub fn low_latency_linear_twin() -> Self {
        Self::new(Self::LL_RING, Self::LL_RING_BETA, kaiser_halfband(Self::LL_HB_TAPS, Self::LL_HB_BETA))
    }

    /// Complex response of the projection kernel to `e^{2πiθt}` (θ in cycles per tick).
    pub fn ring_response(&self, theta: f64) -> (f64, f64) {
        let (xs, ws) = gauss_legendre(64);
        let mut md = [(0.0, 0.0); MOMENTS];
        for (x, w) in xs.iter().zip(&ws) {
            let u = 0.5 * (x + 1.0);
            let p = legendre16(*x);
            let (s, c) = (TAU * theta * u).sin_cos();
            for d in 0..MOMENTS {
                md[d].0 += 0.5 * w * p[d] * c;
                md[d].1 += 0.5 * w * p[d] * s;
            }
        }
        let (mut rr, mut ri) = (0.0, 0.0);
        for (m, bm) in self.b.iter().enumerate() {
            let (mut sr, mut si) = (0.0, 0.0);
            for d in 0..MOMENTS {
                sr += bm[d] * md[d].0;
                si += bm[d] * md[d].1;
            }
            let (s, c) = (-TAU * theta * (m as f64 + 1.0)).sin_cos();
            rr += sr * c - si * s;
            ri += sr * s + si * c;
        }
        (rr, ri)
    }

    /// Complex response of the FIR at θ cycles per tick.
    pub fn hb_response(&self, theta: f64) -> (f64, f64) {
        let (mut hr, mut hi) = (0.0, 0.0);
        for (i, h) in self.hb.iter().enumerate() {
            let (s, c) = (-TAU * theta * i as f64).sin_cos();
            hr += h * c;
            hi += h * s;
        }
        (hr, hi)
    }

    /// Complex response of the whole chain at θ cycles per tick.
    pub fn response(&self, theta: f64) -> (f64, f64) {
        let ((rr, ri), (hr, hi)) = (self.ring_response(theta), self.hb_response(theta));
        (rr * hr - ri * hi, rr * hi + ri * hr)
    }

    /// Amplitude response of the whole chain at θ cycles per tick.
    pub fn gain(&self, theta: f64) -> f64 {
        let (r, i) = self.response(theta);
        r.hypot(i)
    }

    /// Group delay of the whole chain at θ cycles per tick, in ticks, measured from the end
    /// of the tick whose moments were pushed last (`−dφ/dω`, by a centred difference).
    pub fn group_delay(&self, theta: f64) -> f64 {
        let d = 1e-5;
        let (r0, i0) = self.response(theta - d);
        let (r1, i1) = self.response(theta + d);
        // arg(H1·conj(H0)) is the phase advance over 2d
        let (cr, ci) = (r1 * r0 + i1 * i0, i1 * r0 - r1 * i0);
        -ci.atan2(cr) / (TAU * 2.0 * d)
    }
}

/// Streaming state of an [`OutFilter`] for one voice.
#[derive(Clone, Debug)]
pub struct OutStream {
    /// `pend[(pos + m) mod n]`: the part already known of the kernel output `m` ticks ahead.
    pend: Vec<f64>,
    pos: usize,
    /// The 2x history, written twice (at `i` and `i + len`) so that a FIR reads one
    /// contiguous slice.
    y: Vec<f64>,
    ypos: usize,
    odd: bool,
    /// The FIR reversed (oldest sample first), zeros kept.
    taps: Vec<f64>,
}

#[inline]
fn dot16(a: &Moments, b: &Moments) -> f64 {
    let mut acc = [0.0_f64; 4];
    for d in 0..MOMENTS {
        acc[d % 4] += a[d] * b[d];
    }
    (acc[0] + acc[1]) + (acc[2] + acc[3])
}

impl OutStream {
    pub fn new(f: &OutFilter) -> Self {
        let len = f.hb.len();
        Self { pend: vec![0.0; f.b.len()], pos: 0, y: vec![0.0; 2 * len], ypos: 0, odd: false, taps: f.hb.iter().rev().copied().collect() }
    }

    /// Pushes one tick's moments; every second tick returns a 1x output sample.
    pub fn push(&mut self, f: &OutFilter, mu: &Moments) -> Option<f64> {
        // kernel row m multiplies the moments pushed m ticks ago: this tick's moments add
        // `b[m]·μ` to the output m ticks ahead
        let n = self.pend.len();
        for (m, bm) in f.b.iter().enumerate() {
            let i = self.pos + m;
            self.pend[if i >= n { i - n } else { i }] += dot16(bm, mu);
        }
        let r = self.pend[self.pos];
        self.pend[self.pos] = 0.0;
        self.pos = if self.pos + 1 == n { 0 } else { self.pos + 1 };
        let len = self.taps.len();
        self.y[self.ypos] = r;
        self.y[self.ypos + len] = r;
        self.ypos = if self.ypos + 1 == len { 0 } else { self.ypos + 1 };
        self.odd = !self.odd;
        if self.odd {
            return None;
        }
        // y[ypos .. ypos + len] is the last `len` samples, oldest first
        let hist = &self.y[self.ypos..self.ypos + len];
        let mut acc = [0.0_f64; 4];
        for (i, (h, x)) in self.taps.iter().zip(hist).enumerate() {
            acc[i % 4] += h * x;
        }
        Some((acc[0] + acc[1]) + (acc[2] + acc[3]))
    }
}

/// Accuracy tier of a voice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    /// The engine as scored in the shootout.
    Standard,
    /// The economy tier, for networks: one collocation piece per tick with the defect
    /// bound relaxed to [`Tier::ECO_DEFECT`]. The output chain is the standard one.
    Eco,
}

impl Tier {
    /// The economy tier's defect bound, in the units of `OdeOsc::DEFECT_BOUND`.
    pub const ECO_DEFECT: f64 = 1.0e7;
    /// The economy tier's cap on the split level.
    pub const ECO_MAX_LEVEL: u32 = 2;

    /// Sub-steps per tick to hand to `exact::spans` for a network.
    pub fn network_substeps(self) -> usize {
        match self {
            Tier::Standard => 2,
            Tier::Eco => 1,
        }
    }

    /// Sets a network's defect control for this tier.
    pub fn apply<const N: usize>(self, osc: &mut OdeOsc<N>) {
        match self {
            Tier::Standard => {
                osc.defect_bound = OdeOsc::<N>::DEFECT_BOUND;
                osc.max_level = OdeOsc::<N>::DEFAULT_MAX_LEVEL;
            }
            Tier::Eco => {
                osc.defect_bound = Self::ECO_DEFECT;
                osc.max_level = Self::ECO_MAX_LEVEL;
            }
        }
    }
}
