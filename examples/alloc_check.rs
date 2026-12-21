//! Counts heap allocations on the audio path of v3 voices after a warm-up, with a counting
//! global allocator. Exits non-zero if any voice allocates per tick.
//!
//! `cargo run --release --example alloc_check`
use cb_spmp_handover::exact::{self, OdeOsc, PhaseClock, PhasePoly, Shape, V3Filter, V3Stream};
use cb_spmp_handover::TzSyncMode;
use std::alloc::{GlobalAlloc, Layout, System};
use std::f64::consts::TAU;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Counting;
static ALLOCS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(p, l, n) }
    }
}

#[global_allocator]
static A: Counting = Counting;

/// Runs `tick` for a warm-up, then counts allocations over `n` more ticks.
fn count(name: &str, n: usize, mut tick: impl FnMut(usize)) -> usize {
    for j in 0..2_000 {
        tick(j);
    }
    let before = ALLOCS.load(Ordering::Relaxed);
    for j in 2_000..2_000 + n {
        tick(j);
    }
    let a = ALLOCS.load(Ordering::Relaxed) - before;
    println!("| {name} | {n} | {a} |");
    a
}

fn main() {
    let filt = V3Filter::new();
    let n = 96_000;
    let law = |t: f64| (911.3 + 9000.0 * (TAU * 2741.9 * t / 96_000.0).sin()) / 96_000.0;
    println!("| voice | ticks after warm-up | heap allocations |\n|---|---:|---:|");
    let mut total = 0;

    for (name, shape) in [("saw, TZFM", Shape::Saw), ("sine, TZFM", Shape::Sine)] {
        let (mut clock, mut st, mut g) = (PhaseClock::default(), V3Stream::default(), Vec::with_capacity(4));
        total += count(name, n, |j| {
            clock.pieces_into(j as f64, &[(0.0, 1.0)], &law, &mut g);
            let (mu, _) = exact::project_tick(&g, &shape, &[]);
            std::hint::black_box(st.push(&filt, &mu));
        });
    }

    // hard sync to a TZFM leader
    {
        let lead_law = |t: f64| (1500.0 + 4000.0 * (TAU * 3.1 * t / 96_000.0).sin()) / 96_000.0;
        let (mut lead, mut clock, mut st) = (PhaseClock::default(), PhaseClock::default(), V3Stream::default());
        let (mut gl, mut g, mut sync) = (Vec::with_capacity(4), Vec::with_capacity(4), Vec::with_capacity(8));
        total += count("saw, hard sync", n, |j| {
            lead.pieces_into(j as f64, &[(0.0, 1.0)], &lead_law, &mut gl);
            sync.clear();
            exact::sync_events(&gl, 0.0, TzSyncMode::Bidirectional, &mut sync);
            clock.pieces_into(j as f64, &[(0.0, 1.0)], &law, &mut g);
            let (mu, end) = exact::project_tick(&g, &Shape::Saw, &sync);
            clock.phi = end.rem_euclid(1.0);
            std::hint::black_box(st.push(&filt, &mu));
        });
    }

    // ODE voice: inertial self-FM, 2 spans per tick, defect control on
    {
        let fs2 = 96_000.0;
        let lor = |p: f64| p / (1.0 + (p / (0.44 * fs2)).powi(2)).sqrt();
        let f = |t: f64, y: &[f64; 2]| {
            let beta = 6.0 * 220.0 * (0.5 + 0.5 * (TAU * 0.7 * t / fs2).sin());
            [(220.0 + lor(y[1])) / fs2, (beta * cb_spmp_handover::simd::sin_cycles(y[0]) - y[1]) / 2.5]
        };
        let mut o = OdeOsc::new([0.0, 0.0], [true, false]);
        let sp = exact::spans(2, &[]);
        let mut st = V3Stream::default();
        let mut p: Vec<[PhasePoly; 2]> = Vec::with_capacity(4);
        let mut g: Vec<PhasePoly> = Vec::with_capacity(4);
        total += count("self-FM saw (ODE)", n, |j| {
            o.tick_into(j as f64, &sp, &f, &mut p);
            g.clear();
            g.extend(p.iter().map(|q| q[0]));
            let (mu, _) = exact::project_tick(&g, &Shape::Saw, &[]);
            std::hint::black_box(st.push(&filt, &mu));
        });
    }

    if total > 0 {
        eprintln!("{total} allocations on the audio path");
        std::process::exit(1);
    }
}
