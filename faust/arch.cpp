// Minimal Faust architecture for the shootout: no UI, f64 samples, one C entry point per
// engine (`<engine>_render`). `mydsp` is replaced by the engine's class name.
#include <algorithm>
#include <cmath>
#include <cstdint>
#include <cstring>
#ifndef FAUSTFLOAT
#define FAUSTFLOAT double
#endif
#ifndef FAUST_SHOOTOUT_STUBS
#define FAUST_SHOOTOUT_STUBS
struct Soundfile;
struct Meta { virtual ~Meta() {} virtual void declare(const char*, const char*) {} };
struct UI {
    virtual ~UI() {}
    virtual void openTabBox(const char*) {}
    virtual void openHorizontalBox(const char*) {}
    virtual void openVerticalBox(const char*) {}
    virtual void closeBox() {}
    virtual void declare(FAUSTFLOAT*, const char*, const char*) {}
};
struct dsp { virtual ~dsp() {} };
#endif

<<includeIntrinsic>>

<<includeclass>>

extern "C" void mydsp_render(int sr, const double* ins, int n_in, int n, double* out) {
    mydsp d;
    d.init(sr);
    const int block = 256;
    for (int s = 0; s < n; s += block) {
        int m = std::min(block, n - s);
        FAUSTFLOAT* ip[8];
        for (int c = 0; c < n_in && c < 8; c++) ip[c] = const_cast<double*>(ins + (size_t)c * n + s);
        FAUSTFLOAT* op[1] = { out + s };
        d.compute(m, ip, op);
    }
}
