import("stdfaust.lib");
// case 4: cross-TZFM pair; input: depth d (Hz). Each sine drives the other's frequency.
process(d) = core ~ (_, _) : !, !, _ with {
  core(yap, ybp) = ya, yb, 0.5 * (os.saw2ptr(fa) + os.saw2ptr(fb)) with {
    fa = 523.25 + d * ybp;
    fb = 783.99 + 0.85 * d * yap;
    ya = os.m_oscsin(fa);
    yb = os.m_oscsin(fb);
  };
};
