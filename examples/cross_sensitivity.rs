//! Perturbation growth of the case-4 cross-FM pair (RK4, 16x, f64): a 1e-7-cycle change of
//! the initial phase grows about 1e5-fold over 2 s. An engine whose interface rounds phase or
//! frequency to f32 (about 1e-7 per sample) cannot track this signal at any sample rate.
fn main() {
    let s = |x: f64| (std::f64::consts::TAU * x).sin();
    let dur = 2.0;
    let h = 1.0 / (96_000.0 * 16.0);
    let run = |eps: f64| {
        let mut y = [eps, 0.0];
        let n = (dur / h) as usize;
        let mut out = Vec::new();
        for i in 0..n {
            let t = i as f64 * h;
            let f = |t: f64, y: [f64; 2]| {
                let d = 16_000.0 * (t / dur).clamp(0.0, 1.0);
                [523.25 + d * s(y[1]), 783.99 + 0.85 * d * s(y[0])]
            };
            let k1 = f(t, y);
            let k2 = f(t + h / 2.0, [y[0] + h / 2.0 * k1[0], y[1] + h / 2.0 * k1[1]]);
            let k3 = f(t + h / 2.0, [y[0] + h / 2.0 * k2[0], y[1] + h / 2.0 * k2[1]]);
            let k4 = f(t + h, [y[0] + h * k3[0], y[1] + h * k3[1]]);
            for j in 0..2 { y[j] += h / 6.0 * (k1[j] + 2.0 * k2[j] + 2.0 * k3[j] + k4[j]); }
            if i % (n / 8) == 0 { out.push(y); }
        }
        out
    };
    let (a, b) = (run(0.0), run(1e-7));
    for (k, (p, q)) in a.iter().zip(&b).enumerate() {
        println!("t={:.2}s  |dphi_A|={:.3e}", k as f64 * dur / 8.0, (p[0] - q[0]).abs());
    }
}
