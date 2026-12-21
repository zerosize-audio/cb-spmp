import("stdfaust.lib");
process(f, r) = 2 * os.lf_sawpos_reset(f, r) - 1;
