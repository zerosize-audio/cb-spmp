#!/usr/bin/env python3
"""Build one listening file per shootout case: every engine in turn, with spoken labels.

Each file plays the case's title, then for every engine its spoken name and score followed by
its 2 s render: truth -> CB-SPMP v3 -> ideal 256x -> naive 256x -> sinc-BLEP -> polyBLEP -> ADAA
-> FunDSP (its best engine) -> Faust (its best engine). Engines a case has no render for are
skipped. Every passage is RMS-matched to the truth, so the comparison is by ear, not by level;
the file is scaled so the truth peaks at -6 dBFS and anything louder is clipped at 0 dBFS (only
broken renders reach it). Also writes INDEX.md with the timestamps.

Needs the shootout's WAVs and results.csv in output_wavs/ (run render_shootout with
--features external-compare,faust-compare). The labels are spoken by Kokoro, a neural TTS
(`pip install kokoro-onnx`; set KOKORO_DIR to a folder holding kokoro-v1.0.onnx and
voices-v1.0.bin from https://github.com/thewh1teagle/kokoro-onnx/releases), or by espeak-ng
when Kokoro is not available.

Usage: python3 scripts/listen.py [output_wavs]
"""
import csv
import os
import struct
import subprocess
import sys
import tempfile

import numpy as np

SR = 48_000
GAP = 0.35


def read_wav(path):
    b = open(path, "rb").read()
    fmt = b.find(b"fmt ")
    tag, ch, sr = struct.unpack("<HHI", b[fmt + 8 : fmt + 16])
    bits = struct.unpack("<H", b[fmt + 22 : fmt + 24])[0]
    i = b.find(b"data")
    n = int.from_bytes(b[i + 4 : i + 8], "little")
    raw = b[i + 8 : i + 8 + n]
    if tag == 3:
        x = np.frombuffer(raw, dtype="<f4").astype(np.float64)
    else:
        x = np.frombuffer(raw, dtype="<i2").astype(np.float64) / 32768.0
    if ch > 1:
        x = x.reshape(-1, ch)[:, 0]
    if sr != SR:
        t = np.arange(int(len(x) * SR / sr)) / SR
        x = np.interp(t, np.arange(len(x)) / sr, x)
    return x


def write_wav(path, x):
    data = np.clip(x, -1, 1).astype("<f4").tobytes()
    hdr = b"RIFF" + struct.pack("<I", 36 + len(data)) + b"WAVEfmt "
    hdr += struct.pack("<IHHIIHH", 16, 3, 1, SR, SR * 4, 4, 32) + b"data" + struct.pack("<I", len(data))
    open(path, "wb").write(hdr + data)


_KOKORO = None


def _kokoro():
    global _KOKORO
    if _KOKORO is None:
        _KOKORO = False
        d = os.environ.get("KOKORO_DIR", "")
        try:
            from kokoro_onnx import Kokoro

            _KOKORO = Kokoro(os.path.join(d, "kokoro-v1.0.onnx"), os.path.join(d, "voices-v1.0.bin"))
        except Exception as e:  # no package or no model files: fall back to espeak-ng
            print(f"Kokoro unavailable ({e}); using espeak-ng", file=sys.stderr)
    return _KOKORO


def speak(text, level):
    k = _kokoro()
    if k:
        x, sr = k.create(text, voice="af_heart", speed=1.0, lang="en-us")
        x = np.asarray(x, dtype=np.float64)
        x = np.interp(np.arange(int(len(x) * SR / sr)) / SR, np.arange(len(x)) / sr, x)
    else:
        with tempfile.NamedTemporaryFile(suffix=".wav") as f:
            subprocess.run(["espeak-ng", "-s", "165", "-w", f.name, text], check=True)
            x = read_wav(f.name)
    return x / (np.abs(x).max() + 1e-12) * level


def spoken_title(c):
    """The README's case label, made speakable."""
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    from readme_tables import LABELS

    t = LABELS[c]
    for a, b in [(" (ODE)", ""), ("DC-", "D C "), ("TZFM", "through-zero F M"), ("FM", "F M"), ("PWM", "P W M"), ("PAM", "P A M"),
                 ("ADSR", "envelope"), ("LFO", "L F O"), ("TZ", "through-zero"),
                 ("→", " to "), ("×", " times "), ("+", " plus "), ("4-op", "four operator"),
                 ("3-op", "three operator"), ("8-step", "eight step"), ("12-step", "twelve step"),
                 ("6-step", "six step"), ("kHz", "kilohertz"), ("259", "two fifty nine"), ("AM'd", "amplitude modulated"),
                 ("FM'd", "F M'd"), ("(", ""), (")", "")]:
        t = t.replace(a, b)
    return t


def fname(name):
    return "".join(c if c.isalnum() else "_" for c in name)


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else "output_wavs"
    rows = sorted(csv.DictReader(open(os.path.join(out, "results.csv"))), key=lambda r: int(r["case"]))
    os.makedirs(os.path.join(out, "listen"), exist_ok=True)
    index = ["# Listening files: every engine, every case\n",
             "Each file: spoken title, then per engine its spoken name and score (dB SNR against "
             "the truth) and its 2 s render, RMS-matched to the truth.\n"]
    for r in rows:
        c, slug = int(r["case"]), r["slug"]
        p = lambda suffix: os.path.join(out, f"{slug}_{suffix}.wav")
        sc = lambda k: r[k].strip()
        fd = r["fundsp_engine"].replace(";", ",")
        fa = r["faust_engine"].replace(";", ",")
        engines = [
            ("Truth", "The truth.", p("truth_1024x"), None),
            ("CB-SPMP v3 2x", "C B S P M P, version three.", p("cb_spmp_v3"), sc("v3")),
            ("Ideal 256x", "Ideal, two hundred fifty six times oversampled.", p("ideal_256x"), sc("ideal256")),
            ("Naive 256x", "Naive, two hundred fifty six times oversampled.", p("ref_256x"), sc("naive256")),
            ("sinc-BLEP 2x", "Sinc blep.", p("sincblep_2x"), sc("sincblep2")),
            ("polyBLEP 2x", "Poly blep.", p("polyblep_2x"), sc("polyblep2")),
            ("ADAA 2x", "Antiderivative anti-aliasing.", p("adaa_2x"), sc("adaa2")),
            (f"FunDSP: {fd}", "Fun D S P.", p("fundsp_" + fd.replace(" ", "_")), sc("fundsp_best")),
            (f"Faust: {fa}", "Faust.", p("faust_" + fname(fa)), sc("faust_best")),
        ]
        truth = read_wav(engines[0][2])
        rms = np.sqrt(np.mean(truth**2))
        g = 0.5 / np.abs(truth).max()  # truth peaks at -6 dBFS
        gap = np.zeros(int(GAP * SR))
        parts = [speak(f"Case {c}. {spoken_title(c)}.", 0.3), gap]
        t = len(parts[0]) / SR + GAP
        index.append(f"\n## Case {c}: `{slug}_all_engines.wav`\n\n| Time | Engine | SNR (dB) |\n|---|---|---:|")
        for label, spoken, path, score in engines:
            if (score is not None and score == "") or not os.path.exists(path):
                continue
            x = read_wav(path)
            x = x * rms / (np.sqrt(np.mean(x**2)) + 1e-300) * g
            say = spoken if score is None else f"{spoken} {float(score):.0f} decibels."
            lab = speak(say, 0.3)
            index.append(f"| {int(t // 60)}:{t % 60:04.1f} | {label} | {score or '—'} |")
            parts += [lab, gap, x, gap, gap]
            t += (len(lab) + len(x)) / SR + 3 * GAP
        y = np.concatenate(parts)
        write_wav(os.path.join(out, "listen", f"{slug}_all_engines.wav"), y)
        print(f"case {c}: {len(y) / SR:.0f} s")
    open(os.path.join(out, "listen", "INDEX.md"), "w").write("\n".join(index) + "\n")


if __name__ == "__main__":
    main()
