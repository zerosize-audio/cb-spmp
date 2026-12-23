// Sensitivity of candidate cross-mod networks: growth of a 1e-12 initial perturbation over 2 s.
use std::f64::consts::TAU;
/// `dy/dt` in Hz for a coupling depth and the three phases.
type Field = Box<dyn Fn(f64, &[f64; 3]) -> [f64; 3]>;

fn main() {
    let lv = [0.35, 1.0, 0.6, 0.85];
    let s = |p: f64| (TAU * p).sin();
    let designs: Vec<(&str, Field)> = vec![
        ("ring-diff", Box::new(move |d, y| [220.0 + d * s(y[2] - y[0]), 331.7 + 0.8 * d * s(y[0] - y[1]), 497.3 + 0.65 * d * s(y[1] - y[2])])),
        ("pair-diff+C", Box::new(move |d, y| [220.0 + d * s(y[1] - y[0]) + 0.5 * d * s(y[2]), 331.7 + 0.8 * d * s(y[0] - y[1]), 497.3])),
    ];
    for (name, f) in &designs {
        for &dep in &[400.0, 1200.0, 2400.0] {
            let rhs = |t: f64, y: &[f64; 3]| {
                let k = ((t / 0.5) as usize).min(3);
                let tt = t - k as f64 * 0.5;
                f(dep * lv[k] * (0.4 + 0.6 * (-tt / 0.15f64).exp()), y)
            };
            let run = |y0: [f64; 3]| {
                let h = 1.0 / (48_000.0 * 16.0);
                let mut y = y0;
                for i in 0..(2.0 / h) as usize {
                    let t = i as f64 * h;
                    let a = |y: &[f64; 3], k: &[f64; 3], c: f64| std::array::from_fn::<f64, 3, _>(|v| y[v] + c * k[v]);
                    let k1 = rhs(t, &y);
                    let k2 = rhs(t + h / 2.0, &a(&y, &k1, h / 2.0));
                    let k3 = rhs(t + h / 2.0, &a(&y, &k2, h / 2.0));
                    let k4 = rhs(t + h, &a(&y, &k3, h));
                    for v in 0..3 { y[v] = (y[v] + h / 6.0 * (k1[v] + 2.0 * k2[v] + 2.0 * k3[v] + k4[v])).rem_euclid(1.0); }
                }
                y
            };
            let (a, b) = (run([0.0; 3]), run([1e-12, 0.0, 0.0]));
            let g = (0..3).map(|v| { let d = (a[v] - b[v]).rem_euclid(1.0); d.min(1.0 - d) }).fold(0.0, f64::max);
            println!("{name:12} depth {dep:6}: growth {:.1e}", g / 1e-12);
        }
    }
}
