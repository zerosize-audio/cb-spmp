/* ------------------------------------------------------------
name: "fbfm"
Code generated with Faust 2.70.3 (https://faust.grame.fr)
Compilation options: -a arch.cpp -lang cpp -ct 1 -cn faust_fbfm -es 1 -mcd 16 -mdd 1024 -mdy 33 -double -ftz 0
------------------------------------------------------------ */

#ifndef  __faust_fbfm_H__
#define  __faust_fbfm_H__

// Minimal Faust architecture for the shootout: no UI, f64 samples, one C entry point per
// engine (`<engine>_render`). `faust_fbfm` is replaced by the engine's class name.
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


#ifndef FAUSTFLOAT
#define FAUSTFLOAT float
#endif 

#include <algorithm>
#include <cmath>
#include <cstdint>
#include <math.h>

#ifndef FAUSTCLASS 
#define FAUSTCLASS faust_fbfm
#endif

#ifdef __APPLE__ 
#define exp10f __exp10f
#define exp10 __exp10
#endif

#if defined(_WIN32)
#define RESTRICT __restrict
#else
#define RESTRICT __restrict__
#endif

static double faust_fbfm_faustpower2_f(double value) {
	return value * value;
}

class faust_fbfm : public dsp {
	
 private:
	
	int iVec0[2];
	int fSampleRate;
	double fConst0;
	double fConst1;
	double fConst2;
	double fRec3[2];
	double fRec2[2];
	double fRec0[2];
	double fRec4[2];
	
 public:
	faust_fbfm() {}

	void metadata(Meta* m) { 
		m->declare("compile_options", "-a arch.cpp -lang cpp -ct 1 -cn faust_fbfm -es 1 -mcd 16 -mdd 1024 -mdy 33 -double -ftz 0");
		m->declare("filename", "fbfm.dsp");
		m->declare("maths.lib/author", "GRAME");
		m->declare("maths.lib/copyright", "GRAME");
		m->declare("maths.lib/license", "LGPL with exception");
		m->declare("maths.lib/name", "Faust Math Library");
		m->declare("maths.lib/version", "2.7.0");
		m->declare("name", "fbfm");
		m->declare("oscillators.lib/lf_sawpos:author", "Bart Brouns, revised by Stéphane Letz");
		m->declare("oscillators.lib/lf_sawpos:licence", "STK-4.3");
		m->declare("oscillators.lib/name", "Faust Oscillator Library");
		m->declare("oscillators.lib/saw2ptr:author", "Julius O. Smith III");
		m->declare("oscillators.lib/saw2ptr:license", "STK-4.3");
		m->declare("oscillators.lib/version", "1.5.0");
		m->declare("platform.lib/name", "Generic Platform Library");
		m->declare("platform.lib/version", "1.3.0");
		m->declare("signals.lib/name", "Faust Signal Routing Library");
		m->declare("signals.lib/version", "1.5.0");
	}

	virtual int getNumInputs() {
		return 2;
	}
	virtual int getNumOutputs() {
		return 1;
	}
	
	static void classInit(int sample_rate) {
	}
	
	virtual void instanceConstants(int sample_rate) {
		fSampleRate = sample_rate;
		fConst0 = std::min<double>(1.92e+05, std::max<double>(1.0, double(fSampleRate)));
		fConst1 = 2.272727272727273 / fConst0;
		fConst2 = 1.0 / fConst0;
	}
	
	virtual void instanceResetUserInterface() {
	}
	
	virtual void instanceClear() {
		for (int l0 = 0; l0 < 2; l0 = l0 + 1) {
			iVec0[l0] = 0;
		}
		for (int l1 = 0; l1 < 2; l1 = l1 + 1) {
			fRec3[l1] = 0.0;
		}
		for (int l2 = 0; l2 < 2; l2 = l2 + 1) {
			fRec2[l2] = 0.0;
		}
		for (int l3 = 0; l3 < 2; l3 = l3 + 1) {
			fRec0[l3] = 0.0;
		}
		for (int l4 = 0; l4 < 2; l4 = l4 + 1) {
			fRec4[l4] = 0.0;
		}
	}
	
	virtual void init(int sample_rate) {
		classInit(sample_rate);
		instanceInit(sample_rate);
	}
	
	virtual void instanceInit(int sample_rate) {
		instanceConstants(sample_rate);
		instanceResetUserInterface();
		instanceClear();
	}
	
	virtual faust_fbfm* clone() {
		return new faust_fbfm();
	}
	
	virtual int getSampleRate() {
		return fSampleRate;
	}
	
	virtual void buildUserInterface(UI* ui_interface) {
		ui_interface->openVerticalBox("fbfm");
		ui_interface->closeBox();
	}
	
	virtual void compute(int count, FAUSTFLOAT** RESTRICT inputs, FAUSTFLOAT** RESTRICT outputs) {
		FAUSTFLOAT* input0 = inputs[0];
		FAUSTFLOAT* input1 = inputs[1];
		FAUSTFLOAT* output0 = outputs[0];
		for (int i0 = 0; i0 < count; i0 = i0 + 1) {
			iVec0[0] = 1;
			double fTemp0 = double(input0[i0]) + fRec0[1] / std::sqrt(faust_fbfm_faustpower2_f(fConst1 * fRec0[1]) + 1.0);
			double fTemp1 = ((1 - iVec0[1]) ? 0.0 : fRec3[1] + fConst2 * fTemp0);
			fRec3[0] = fTemp1 - std::floor(fTemp1);
			double fTemp2 = std::sin(6.283185307179586 * fRec3[0]);
			fRec2[0] = 0.3296799539643607 * double(input1[i0]) * fTemp2 + 0.6703200460356393 * fRec2[1];
			fRec0[0] = fRec2[0];
			double fTemp3 = std::max<double>(2.220446049250313e-16, std::fabs(fTemp0));
			double fTemp4 = fRec4[1] + fConst2 * fTemp3;
			double fTemp5 = fTemp4 + -1.0;
			int iTemp6 = fTemp5 < 0.0;
			fRec4[0] = ((iTemp6) ? fTemp4 : fTemp5);
			double fRec5 = ((iTemp6) ? fTemp4 : fTemp4 + fTemp5 * (1.0 - fConst0 / fTemp3));
			double fRec1 = 0.5 * (fTemp2 + 2.0 * fRec5 + -1.0);
			output0[i0] = FAUSTFLOAT(fRec1);
			iVec0[1] = iVec0[0];
			fRec3[1] = fRec3[0];
			fRec2[1] = fRec2[0];
			fRec0[1] = fRec0[0];
			fRec4[1] = fRec4[0];
		}
	}

};

extern "C" void faust_fbfm_render(int sr, const double* ins, int n_in, int n, double* out) {
    faust_fbfm d;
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

#endif
