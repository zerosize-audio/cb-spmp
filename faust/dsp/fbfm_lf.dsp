import("stdfaust.lib");
// case 13: inertial self-feedback FM; inputs: note f and feedback amount beta (Hz) (naive lf_saw output, for through-zero)
lor(p) = p / sqrt(1 + (p / (0.44 * ma.SR)) ^ 2);
process(f, beta) = core ~ _ : !, _ with {
  core(p) = pn, 0.5 * y + 0.5 * w with {
    freq = f + lor(p);
    y = os.m_oscsin(freq);
    pn = beta * y : si.smooth(exp(-0.4));
    w = os.lf_saw(freq);
  };
};
