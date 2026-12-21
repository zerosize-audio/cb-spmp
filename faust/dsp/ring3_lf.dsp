import("stdfaust.lib");
// case 12: 3-op phase-difference ring; input: depth d (Hz). The frequencies of each sample (naive lf_saw output, for through-zero)
// come from the previous sample's phases; out 1/2 saw A + 1/2 sine C. (naive lf_saw output, for through-zero)
process(d) = core ~ (_, _, _) : !, !, !, _ with {
  core(da, db, dc) = na, nb, nc, 0.5 * os.lf_saw(fa) + 0.5 * sc with {
    fa = 220 + da; fb = 331.7 + db; fc = 497.3 + dc;
    pa = os.lf_sawpos(fa); pb = os.lf_sawpos(fb); pc = os.lf_sawpos(fc);
    sa = sin(2 * ma.PI * pa); ca = cos(2 * ma.PI * pa);
    sb = sin(2 * ma.PI * pb); cb = cos(2 * ma.PI * pb);
    sc = sin(2 * ma.PI * pc); cc = cos(2 * ma.PI * pc);
    na = d * (sc * ca - cc * sa);
    nb = 0.8 * d * (sa * cb - ca * sb);
    nc = 0.65 * d * (sb * cc - cb * sc);
  };
};
