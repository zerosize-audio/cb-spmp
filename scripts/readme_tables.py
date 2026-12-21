#!/usr/bin/env python3
"""Print the README's accuracy and measurements tables from the shootout's results.csv.

Usage: python3 scripts/readme_tables.py [docs/results.csv]
"""
import csv
import sys

LABELS = {
    1: "saw TZFM, deviation to 18 kHz",
    2: "sine TZFM, deviation to 42 kHz",
    3: "inertial self-FM saw (ODE)",
    4: "cross-FM saw pair (ODE)",
    5: "bidirectional hard sync under TZFM",
    6: "triangle, symmetry 0.5→0.08, TZFM",
    7: "DC-balanced PWM + PAM pulse, TZFM",
    8: "Buchla-259-style folder, TZFM",
    9: "static saw",
    10: "static sine",
    11: "4-op FM stack, 8-step sequence, per-step ADSR on 3 indices (ODE)",
    12: "3-op cross-mod ring, sequenced × enveloped depth (ODE)",
    13: "self-feedback FM, 6-step sequence, ADSR-swept feedback (ODE)",
    14: "saw: gliding 8-step sequence, FM-of-FM modulator, per-step depth envelope × LFO",
    15: "triangle: vibrato, three incommensurate modulators, swept depth under tremolo",
    16: "pulse: gliding 12-step bass, sequenced PWM + LFO, AM'd modulator, enveloped depth",
    17: "hard sync: FM'd TZ leader, sequenced follower with vibrato and FM",
}
# footnote marks on FunDSP cells (explained under the table in the README)
FD_MARK = {4: "ᶠ", 5: "ᵖ", 6: "ᵖ"}
FA_MARK = {}
DUR = 2.0


def num(row, key):
    v = row[key].strip()
    return float(v) if v else None


def cell(v, mark=""):
    return "—" if v is None else f"{v:.1f}{mark}"


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else "docs/results.csv"
    rows = sorted(csv.DictReader(open(path)), key=lambda r: int(r["case"]))

    print("| Case | **CB-SPMP v3 2x** | Ideal 256x | Naive 256x | sinc-BLEP 2x | polyBLEP 2x | ADAA 2x | FunDSP 2x | Faust 2x | v3 lead |")
    print("|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|")
    for r in rows:
        c = int(r["case"])
        v3 = num(r, "v3")
        others = {k: num(r, k) for k in ("ideal256", "naive256", "sincblep2", "polyblep2", "adaa2", "fundsp_best", "faust_best")}
        best = max(v for v in others.values() if v is not None)
        print(
            f"| {c} {LABELS[c]} | **{v3:.1f}** | {cell(others['ideal256'])} | {cell(others['naive256'])} | "
            f"{cell(others['sincblep2'])} | {cell(others['polyblep2'])} | {cell(others['adaa2'])} | "
            f"{cell(others['fundsp_best'], FD_MARK.get(c, ''))} | {cell(others['faust_best'], FA_MARK.get(c, ''))} | **+{v3 - best:.1f}** |"
        )

    print()
    names = [
        ("ideal256", "Ideal 256x oversampling"),
        ("naive256", "Naive 256x oversampling"),
        ("sincblep2", "sinc-BLEP (minBLEP class)"),
        ("polyblep2", "polyBLEP"),
        ("adaa2", "ADAA (1st order)"),
        ("fundsp_best", "FunDSP (wavetable, polyBLEP, patches)"),
        ("faust_best", "Faust `oscillators.lib` (PTR, DPW, table, naive)"),
    ]
    print("| Technique | Cases it runs on | v3 lead: smallest | median | largest |")
    print("|---|---:|---:|---:|---:|")
    for key, label in names:
        leads = sorted(num(r, "v3") - num(r, key) for r in rows if num(r, key) is not None)
        if not leads:
            continue
        med = leads[len(leads) // 2] if len(leads) % 2 else 0.5 * (leads[len(leads) // 2 - 1] + leads[len(leads) // 2])
        print(f"| {label} | {len(leads)} / {len(rows)} | **+{leads[0]:.1f}** | +{med:.1f} | +{leads[-1]:.1f} |")

    print()
    print("| Case | v3 2x CPU (s) | v3 real-time factor | ADAA 2x | polyBLEP 2x | sinc-BLEP 2x | Naive 256x | Ideal 256x | v3 vs naive 256x |")
    print("|---|---:|---:|---:|---:|---:|---:|---:|---:|")
    for r in rows:
        c = int(r["case"])
        cv3, cn = num(r, "cpu_v3"), num(r, "cpu_naive256")
        t = lambda k: "—" if num(r, k) is None else f"{num(r, k):.2f}"
        print(
            f"| {c} | {cv3:.2f} | {DUR / cv3:.1f}x | {t('cpu_adaa2')} | {t('cpu_polyblep2')} | {t('cpu_sincblep2')} | "
            f"{cn:.2f} | {t('cpu_ideal256')} | {cn / cv3:.1f}x faster |"
        )


if __name__ == "__main__":
    main()
