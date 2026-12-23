//! Counts heap allocations on the audio path of v3 voices after a warm-up, with a counting
//! global allocator. Exits non-zero if any voice allocates per tick.
//!
//! `cargo run --release --example alloc_check`
use cb_spmp_handover::TzSyncMode;
use cb_spmp_handover::bank;
use cb_spmp_handover::exact::{self, OdeOsc, PhaseClock, PhasePoly, Shape, V3Filter, V3Stream};
use cb_spmp_handover::lanes::{Four, Simd};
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

/// Four voices of inertial self-FM; the time constants reach from slow to too stiff to iterate.
struct SelfFm {
    depth: Four,
    inertia: Four,
}

impl bank::Network<2> for SelfFm {
    type Controls<S: Simd> = ();

    #[inline(always)]
    fn controls<S: Simd>(&self, _: S) {}

    #[inline(always)]
    fn slopes<S: Simd>(&self, (): &(), y: &[S; 2]) -> [S; 2] {
        let push = (S::new(self.depth) * y[0].sin_cycles() - y[1]) * S::new(self.inertia);
        [(S::splat(220.0) + y[1]) * S::splat(1.0 / 96_000.0), push]
    }
}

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
        let (mut lead, mut clock, mut st) =
            (PhaseClock::default(), PhaseClock::default(), V3Stream::default());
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

    // four voices as a group: every waveform, with one voice's breakpoints in the middle of its ticks
    {
        let law = bank::Each(|v: usize, t: f64| law(t) * (1.0 + 0.1 * v as f64));
        let slow = bank::Each(|v: usize, t: f64| 0.5 + 0.4 * (TAU * (3.0 + v as f64) * t / 96_000.0).sin());
        for (wave, name) in ["saw", "triangle", "pulse", "sine", "folder"].into_iter().enumerate() {
            let (mut clock, mut stream) = (bank::Clock::default(), bank::Stream::default());
            let (mut spans, mut pieces) = (Vec::with_capacity(4), Vec::with_capacity(4));
            total += count(&format!("group of four: {name}, TZFM"), n, |j| {
                let start = j as f64;
                bank::spans(1, [&[], &[0.3], &[], &[]], &mut spans);
                clock.tick(start, &spans, &law, &mut pieces);
                let shape = match wave {
                    0 => bank::Shape::Saw,
                    1 => bank::Shape::Triangle { symmetry: bank::Control::follow(start, &slow) },
                    2 => bank::Shape::Pulse {
                        duty: bank::Control::follow(start, &slow),
                        level: bank::Control::constant([1.0; 4]),
                        balanced: true,
                    },
                    3 => bank::Shape::Sine,
                    _ => bank::Shape::Folder { drive: [[5.0; 4]; 2], bias: [0.18; 4] },
                };
                std::hint::black_box(stream.push(&filt, &bank::project(&pieces, &shape)));
            });
        }
    }

    // hard sync of a group
    {
        let own = bank::Each(|v: usize, t: f64| law(t) * (1.0 + 0.1 * v as f64));
        let lead_law = bank::Each(|v: usize, t: f64| {
            (1500.0 + 4000.0 * (TAU * (3.1 + v as f64) * t / 96_000.0).sin()) / 96_000.0
        });
        let (mut lead, mut clock) = (bank::Clock::default(), bank::Clock::default());
        let mut stream = bank::Stream::default();
        let (mut leaders, mut pieces) = (Vec::with_capacity(4), Vec::with_capacity(4));
        let (mut resets, mut cut) = (Vec::with_capacity(8), Vec::with_capacity(16));
        total += count("group of four: saw, hard sync", n, |j| {
            lead.tick(j as f64, &[bank::Span::TICK], &lead_law, &mut leaders);
            bank::resets(&leaders, [0.0; 4], TzSyncMode::Bidirectional, &mut resets);
            clock.tick(j as f64, &[bank::Span::TICK], &own, &mut pieces);
            clock.reset(&pieces, &resets, &mut cut);
            std::hint::black_box(stream.push(&filt, &bank::project(&cut, &bank::Shape::Saw)));
        });
    }

    // a feedback network of a group; the last voice needs the Newton solver
    {
        let network = SelfFm { depth: [900.0, 1500.0, 2500.0, 4000.0], inertia: [0.1, 0.4, 1.0, 40.0] };
        let mut group = bank::Coupled::<2>::new([[0.0; 4]; 2], [true, false]);
        let mut stream = bank::Stream::default();
        let (mut spans, mut pieces) = (Vec::with_capacity(4), Vec::with_capacity(16));
        bank::spans(2, [&[]; 4], &mut spans);
        total += count("group of four: self-FM saw (ODE)", n, |j| {
            group.tick(j as f64, &spans, &network, &mut pieces);
            let moments = bank::project(pieces.iter().map(|p| &p[0]), &bank::Shape::Saw);
            std::hint::black_box(stream.push(&filt, &moments));
        });
        assert_eq!(group.recoveries, [0; 4]);
    }

    if total > 0 {
        eprintln!("{total} allocations on the audio path");
        std::process::exit(1);
    }
}
