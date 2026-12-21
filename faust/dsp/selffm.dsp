import("stdfaust.lib");
// case 3: inertial self-TZFM saw; input: beta (Hz). The sine's output through a one-pole
// lowpass (tau = 2.5 samples at 2x) and the Lorentz limiter back into its frequency.
lor(p) = p / sqrt(1 + (p / (0.44 * ma.SR)) ^ 2);
process(beta) = core ~ _ : !, _ with {
  core(p) = pn, w with {
    freq = 480 + lor(p);
    pn = beta * os.m_oscsin(freq) : si.smooth(exp(-0.4));
    w = os.saw2ptr(freq);
  };
};
