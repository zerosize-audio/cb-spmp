//! Times the pieces of the coupled-mode voice's v3 tick (scene c1, 1 s), single thread.
use cb_spmp_handover::exact::{self, OdeOsc, PhaseClock, PhasePoly, MOMENTS};
use std::time::Instant;
fn main() {
    let fs2 = 96_000.0;
    let ctl = |t: f64| {
        let (r0, r1, dur) = (0.75_f64, 40.0_f64, 2.0);
        let k = (r1 / r0).ln() / dur;
        let psi = r0 * ((k * t).exp() - 1.0) / k;
        (330.0, 600.0 * (std::f64::consts::TAU * psi).cos(), 0.0, 25.0)
    };
    let sp = [(0.0, 1.0)];
    let mut osc = OdeOsc::<4>::new([1.0, 0.0, 0.0, 0.0], [false; 4]);
    let (mut c1, mut c2) = (PhaseClock::default(), PhaseClock::default());
    let (mut g1, mut g2) = (Vec::new(), Vec::new());
    let mut pieces: Vec<[PhasePoly; 4]> = Vec::new();
    let (mut t_clk, mut t_ode, mut t_proj) = (0.0, 0.0, 0.0);
    let mut lv = [0usize; 13];
    let n = 96_000;
    for j in 0..n {
        let t0 = j as f64;
        let s = Instant::now();
        c1.pieces_into(t0, &sp, &|t| { let (f, d, _, _) = ctl(t / fs2); (f + 0.5 * d) / fs2 }, &mut g1);
        c2.pieces_into(t0, &sp, &|t| { let (f, d, _, _) = ctl(t / fs2); (f - 0.5 * d) / fs2 }, &mut g2);
        t_clk += s.elapsed().as_secs_f64();
        let s = Instant::now();
        let span_of = |_: f64| 0;
        let f = |t: f64, c: &[f64; 4]| {
            let u = t - t0;
            let i = span_of(u);
            let th = std::f64::consts::TAU * (g2[i].eval(u) - g1[i].eval(u));
            let (sn, cs) = th.sin_cos();
            let (_, _, g, k) = ctl(t / fs2);
            let (p, q) = (cs * c[2] - sn * c[3], sn * c[2] + cs * c[3]);
            let (r, s2) = (cs * c[0] + sn * c[1], -sn * c[0] + cs * c[1]);
            let tau = std::f64::consts::TAU / fs2;
            [tau * (-k * q + g * c[0]), tau * (k * p + g * c[1]), tau * (-k * s2 - g * c[2]), tau * (k * r - g * c[3])]
        };
        osc.tick_into(t0, &sp, &f, &mut pieces);
        lv[osc.level() as usize] += 1;
        t_ode += s.elapsed().as_secs_f64();
        let s = Instant::now();
        let mut mu = [0.0; MOMENTS];
        for p in &pieces {
            let (a, b) = p[0].domain();
            let w = |u: f64| { let (x1, y1, x2, y2) = (p[0].eval(u), p[1].eval(u), p[2].eval(u), p[3].eval(u)); let a = x1 * x1 + y1 * y1; a / (a + x2 * x2 + y2 * y2) };
            let w1 = PhasePoly::interp(&w, a, b);
            let w2 = PhasePoly::interp(&|u| 1.0 - w(u), a, b);
            exact::project_saw_weighted_poly(&g1[0], a, b, &w1, &mut mu);
            exact::project_saw_weighted_poly(&g2[0], a, b, &w2, &mut mu);
        }
        std::hint::black_box(mu);
        t_proj += s.elapsed().as_secs_f64();
    }
    println!("1 s of audio: clocks {t_clk:.3} s, ODE {t_ode:.3} s, projection {t_proj:.3} s; levels {lv:?}");
}
