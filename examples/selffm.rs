use cb_spmp_handover::exact::{spans, OdeOsc};
use std::f64::consts::TAU;
fn main() {
    let fs2 = 96_000.0;
    let tau_d = 2.5 / fs2;
    let lor = |p: f64| p / (1.0 + (p / (0.44 * fs2)).powi(2)).sqrt();
    let rhs = |t: f64, y: &[f64; 2]| {
        let beta = 14.0 * (t / 2.0).clamp(0.0, 1.0) * 480.0;
        [480.0 + lor(y[1]), (beta * (TAU * y[0]).sin() - y[1]) / tau_d]
    };
    let f = |t: f64, y: &[f64; 2]| { let r = rhs(t / fs2, y); [r[0] / fs2, r[1] / fs2] };
    let mut o = OdeOsc::new([0.0, 0.0], [false, false]);
    let ns: usize = std::env::var("NSUB").ok().and_then(|v| v.parse().ok()).unwrap_or(4);
    let sp = spans(ns, &[]);
    let ticks: usize = std::env::var("T").ok().and_then(|v| v.parse().ok()).unwrap_or(20_000);
    let t0 = std::time::Instant::now();
    for j in 0..ticks { o.tick(j as f64, &sp, &f); }
    eprintln!("colloc time {:?} for {ticks} ticks", t0.elapsed());
    // fine RK4 in seconds
    let rs: usize = std::env::var("RS").ok().and_then(|v| v.parse().ok()).unwrap_or(64);
    let (mut y, h) = ([0.0f64, 0.0], 1.0 / (fs2 * rs as f64));
    for i in 0..ticks * rs {
        let t = i as f64 * h;
        let k1 = rhs(t, &y);
        let k2 = rhs(t + 0.5 * h, &[y[0] + 0.5 * h * k1[0], y[1] + 0.5 * h * k1[1]]);
        let k3 = rhs(t + 0.5 * h, &[y[0] + 0.5 * h * k2[0], y[1] + 0.5 * h * k2[1]]);
        let k4 = rhs(t + h, &[y[0] + h * k3[0], y[1] + h * k3[1]]);
        for v in 0..2 { y[v] += h / 6.0 * (k1[v] + 2.0 * k2[v] + 2.0 * k3[v] + k4[v]); }
    }
    println!("colloc {:?}\nrk4    {:?}", o.y, y);
}
