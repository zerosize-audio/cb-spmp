#!/usr/bin/env python3
"""Print the README's modulation-depth sweep table from docs/sweep/depth<d>.csv.

Each CSV is a render_shootout results.csv run with SHOOTOUT_DEPTH=<d> against the 4096x
reference. For every case: v3's SNR at each depth, and the best of the popular methods
(sinc-BLEP, polyBLEP, ADAA) at each depth. FunDSP and Faust are left out: their adapters
do not follow SHOOTOUT_DEPTH. Usage: python3 scripts/sweep_tables.py [docs/sweep]
"""
import csv, glob, os, re, sys

POPULAR = ("sincblep2", "polyblep2", "adaa2")


def num(r, k):
    v = r[k].strip()
    return float(v) if v else None


def main():
    d = sys.argv[1] if len(sys.argv) > 1 else "docs/sweep"
    runs = {}
    for p in glob.glob(os.path.join(d, "depth*.csv")):
        m = re.fullmatch(r"depth([\d.]+)\.csv", os.path.basename(p))
        if m:
            runs[float(m.group(1))] = {int(r["case"]): r for r in csv.DictReader(open(p))}
    depths = sorted(runs)
    hd = " | ".join(f"{x:g}x" for x in depths)
    print(f"| Case | v3: {hd} | best popular: {hd} | v3 lead: {hd} |")
    print("|---|" + "---:|" * (3 * len(depths)))
    for c in sorted(runs[depths[0]]):
        v3 = [num(runs[x][c], "v3") for x in depths]
        best = []
        for x in depths:
            vals = [(num(runs[x][c], k), k) for k in POPULAR if num(runs[x][c], k) is not None]
            best.append(max(vals)[0])
        cells = [f"**{v:.1f}**" for v in v3] + [f"{b:.1f}" for b in best] + [f"+{v - b:.1f}" for v, b in zip(v3, best)]
        print(f"| {c} | " + " | ".join(cells) + " |")


if __name__ == "__main__":
    main()
