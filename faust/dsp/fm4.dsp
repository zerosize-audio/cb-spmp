import("stdfaust.lib");
// case 11: 4-op TZFM stack D -> C -> B -> A; inputs: note f and the three index envelopes
process(f, e0, e1, e2) = a with {
  yd = os.m_oscsin(5.015 * f);
  yc = os.m_oscsin(3.51 * f + 6 * f * e2 * yd);
  yb = os.m_oscsin(2 * f + 10 * f * e1 * yc);
  a = os.m_oscsin(f + 18 * f * e0 * yb);
};
