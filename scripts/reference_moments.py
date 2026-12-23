#!/usr/bin/env python3
"""Moments of every waveform from 40-digit arithmetic, for tests/truth.rs.

    python3 scripts/reference_moments.py > tests/truth/reference_moments.rs

Needs mpmath. The waveforms are written down here from their definitions and share no code or method
with the engines: roots by bisection, integrals by adaptive quadrature between them.
"""
from mpmath import mp, mpf, floor, legendre, quad, sin, pi

mp.dps = 40
N = 16

# phase polynomials in s, 0 to 1 over the piece, and the piece's place in the tick
PHASES = [
    [0.3, 0.02, 0.001, -0.0005, 0, 0, 0, 0],  # slow, nothing happens
    [0.93, 0.17, 0.02, -0.01, 0.003, 0, 0, 0],  # wraps once
    [0.02, -0.11, 0.13, 0.01, 0, 0, 0.001, 0],  # turns just below 0
    [0.1, 1.9, -0.4, 0.2, 0.05, -0.03, 0.01, 0.002],  # wraps twice
    [0.5, -1.3, 0.6, -0.2, 0.01, 0, 0, 0],  # runs backwards
    [0.25, 0, 0, 0, 0, 0, 0, 0],  # stands still
    [0.999, 0.01, -0.02, 0.004, 0, 0, 0, 0],  # up through 1, and back
    [0.7, 0.45, 0.2, -0.3, 0.1, 0.02, -0.01, 0.003],  # deep FM
]
PLACES = [(0, 1)] * 4 + [(0, 1), (0.25, 0.5), (0.5, 0.5), (0.125, 0.75)]
# controls at the tick's start and end
DUTY = [(0.5, 0.52), (0.1, 0.9), (0.07, 0.3), (0.8, 0.2), (0.4, 0.45), (0.3, 0.2), (0.02, 0.6), (0.92, 0.75)]
LEVEL = [(1, 1), (0.5, 0.9), (1, -1), (0.2, 0.3), (1, 0.8), (0.9, 1), (0.1, 1), (1, 0.4)]
STEADY = [0.5, 0.08, 0.3, 0.77, 0.25, 0.6, 0.92, 0.41]
DRIVE = [(1.5, 1.6), (4, 5), (9, 9.5), (3, 2), (6, 6.1), (7, 8), (9.4, 9), (2.5, 9.5)]
BIAS = [0.18, -0.4, 0, 1.1, 0.18, -0.2, 0.05, 0.3]

CELLS = [(1.0, 2.6, -1.85), (2.15, 2.4, 1.75), (3.45, 2.3, -1.70), (4.85, 2.2, 1.65), (6.35, 2.1, -1.60)]


def exact(x):
    return mpf(float(x))


def clip(u):
    u = max(mpf(-3), min(mpf(3), u))
    return u * (27 + u * u) / (27 + 9 * u * u)


def fold(x):
    y = exact(0.45) * x
    for t, s, w in CELLS:
        t, s, w = exact(t), exact(s), exact(w)
        y += w * (clip(max(x - t, mpf(0)) * s) + clip(min(x + t, mpf(0)) * s))
    return clip(exact(0.55) * y)


KINKS = sorted(
    side * (exact(t) + d) for t, s, _ in CELLS for d in (mpf(0), 3 / exact(s)) for side in (1, -1)
)


def roots(f, levels):
    """Times in (0, 1) at which f passes one of the levels."""
    n = 2000
    grid = [mpf(i) / n for i in range(n + 1)]
    values = [f(s) for s in grid]
    found = []
    for a, b, fa, fb in zip(grid, grid[1:], values, values[1:]):
        for level in levels(min(fa, fb), max(fa, fb)):
            lo, hi, up = a, b, fa < fb
            for _ in range(120):
                m = (lo + hi) / 2
                if (f(m) < level) == up:
                    lo = m
                else:
                    hi = m
            found.append((lo + hi) / 2)
    return found


def integers(lo, hi):
    n = int(floor(lo)) + 1
    while n <= hi:
        yield mpf(n)
        n += 1


def moments(wave, cuts, place):
    a, length = map(exact, place)
    cuts = sorted([mpf(0), mpf(1)] + cuts)
    out = []
    for d in range(N):
        total = mpf(0)
        for lo, hi in zip(cuts, cuts[1:]):
            if hi - lo > mpf(10) ** -35:
                mid = (lo + hi) / 2
                total += quad(lambda s: wave(s, mid) * legendre(d, 2 * (a + length * s) - 1), [lo, hi])
        out.append(float(length * total))
    return out


def ramp(ends, place):
    a, length = map(exact, place)
    from_, to = map(exact, ends)
    return lambda s: from_ + (to - from_) * (a + length * s)


def voice(v):
    c = [exact(x) for x in PHASES[v]]
    place = PLACES[v]
    phase = lambda s: sum(ck * s**k for k, ck in enumerate(c))
    duty, level, drive = (ramp(x[v], place) for x in (DUTY, LEVEL, DRIVE))
    steady, bias = exact(STEADY[v]), exact(BIAS[v])
    wraps = roots(phase, integers)
    edges = roots(lambda s: phase(s) - duty(s), integers)
    corners = roots(lambda s: phase(s) - steady, integers)

    def saw(s, mid):
        return 2 * (phase(s) - floor(phase(mid))) - 1

    def high(mid, width):
        return phase(mid) - floor(phase(mid)) < width(mid)

    def pulse(s, mid):
        return level(s) * (2 * (1 if high(mid, duty) else 0) - 2 * duty(s))

    def square(s, mid):
        return mpf(1 if high(mid, lambda _: steady) else -1)

    def triangle(width):
        def wave(s, mid):
            x, w = phase(s) - floor(phase(mid)), width(s)
            return -1 + 2 * x / w if high(mid, width) else 1 - 2 * (x - w) / (1 - w)

        return wave

    x = lambda s: drive(s) * sin(2 * pi * phase(s)) + bias
    kinks = roots(x, lambda lo, hi: [k for k in KINKS if lo < k <= hi])
    return [
        moments(saw, wraps, place),
        moments(lambda s, _: sin(2 * pi * phase(s)), [], place),
        moments(pulse, wraps + edges, place),
        moments(square, wraps + corners, place),
        moments(triangle(duty), wraps + edges, place),
        moments(triangle(lambda _: steady), wraps + corners, place),
        moments(lambda s, _: fold(x(s)), kinks, place),
    ]


def rust(x):
    return "[" + ", ".join(map(rust, x)) + "]" if isinstance(x, (list, tuple)) else repr(float(x))


print("// Made by scripts/reference_moments.py. Do not edit.")
for name, x, kind in [
    ("PHASES", PHASES, "[[f64; 8]; 8]"),
    ("PLACES", PLACES, "[[f64; 2]; 8]"),
    ("DUTY", DUTY, "[[f64; 2]; 8]"),
    ("LEVEL", LEVEL, "[[f64; 2]; 8]"),
    ("STEADY", STEADY, "[f64; 8]"),
    ("DRIVE", DRIVE, "[[f64; 2]; 8]"),
    ("BIAS", BIAS, "[f64; 8]"),
]:
    print(f"pub const {name}: {kind} = {rust(x)};")
print("/// `MOMENTS[voice][shape][degree]`")
print("pub const MOMENTS: [[[f64; 16]; 7]; 8] = [")
for v in range(8):
    print("    [")
    for m in voice(v):
        print(f"        {rust(m)},")
    print("    ],")
print("];")
