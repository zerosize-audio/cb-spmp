/* ------------------------------------------------------------
name: "pulse4"
Code generated with Faust 2.70.3 (https://faust.grame.fr)
Compilation options: -a arch.cpp -lang cpp -ct 1 -cn faust_pulse4 -es 1 -mcd 16 -mdd 1024 -mdy 33 -double -ftz 0
------------------------------------------------------------ */

#ifndef  __faust_pulse4_H__
#define  __faust_pulse4_H__

// Minimal Faust architecture for the shootout: no UI, f64 samples, one C entry point per
// engine (`<engine>_render`). `faust_pulse4` is replaced by the engine's class name.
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
#define FAUSTCLASS faust_pulse4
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

static double faust_pulse4_faustpower2_f(double value) {
	return value * value;
}
static double faust_pulse4_faustpower3_f(double value) {
	return value * value * value;
}

class faust_pulse4 : public dsp {
	
 private:
	
	int iVec0[4];
	int fSampleRate;
	double fConst0;
	double fConst1;
	double fRec0[2];
	double fVec1[2];
	double fVec2[2];
	double fVec3[2];
	int IOTA0;
	double fVec4[4096];
	double fConst2;
	
 public:
	faust_pulse4() {}

	void metadata(Meta* m) { 
		m->declare("compile_options", "-a arch.cpp -lang cpp -ct 1 -cn faust_pulse4 -es 1 -mcd 16 -mdd 1024 -mdy 33 -double -ftz 0");
		m->declare("filename", "pulse4.dsp");
		m->declare("maths.lib/author", "GRAME");
		m->declare("maths.lib/copyright", "GRAME");
		m->declare("maths.lib/license", "LGPL with exception");
		m->declare("maths.lib/name", "Faust Math Library");
		m->declare("maths.lib/version", "2.7.0");
		m->declare("name", "pulse4");
		m->declare("oscillators.lib/lf_sawpos:author", "Bart Brouns, revised by Stéphane Letz");
		m->declare("oscillators.lib/lf_sawpos:licence", "STK-4.3");
		m->declare("oscillators.lib/name", "Faust Oscillator Library");
		m->declare("oscillators.lib/sawN:author", "Julius O. Smith III");
		m->declare("oscillators.lib/sawN:license", "STK-4.3");
		m->declare("oscillators.lib/version", "1.5.0");
		m->declare("platform.lib/name", "Generic Platform Library");
		m->declare("platform.lib/version", "1.3.0");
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
		fConst1 = 1.0 / fConst0;
		fConst2 = 0.005208333333333333 * faust_pulse4_faustpower3_f(fConst0);
	}
	
	virtual void instanceResetUserInterface() {
	}
	
	virtual void instanceClear() {
		for (int l0 = 0; l0 < 4; l0 = l0 + 1) {
			iVec0[l0] = 0;
		}
		for (int l1 = 0; l1 < 2; l1 = l1 + 1) {
			fRec0[l1] = 0.0;
		}
		for (int l2 = 0; l2 < 2; l2 = l2 + 1) {
			fVec1[l2] = 0.0;
		}
		for (int l3 = 0; l3 < 2; l3 = l3 + 1) {
			fVec2[l3] = 0.0;
		}
		for (int l4 = 0; l4 < 2; l4 = l4 + 1) {
			fVec3[l4] = 0.0;
		}
		IOTA0 = 0;
		for (int l5 = 0; l5 < 4096; l5 = l5 + 1) {
			fVec4[l5] = 0.0;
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
	
	virtual faust_pulse4* clone() {
		return new faust_pulse4();
	}
	
	virtual int getSampleRate() {
		return fSampleRate;
	}
	
	virtual void buildUserInterface(UI* ui_interface) {
		ui_interface->openVerticalBox("pulse4");
		ui_interface->closeBox();
	}
	
	virtual void compute(int count, FAUSTFLOAT** RESTRICT inputs, FAUSTFLOAT** RESTRICT outputs) {
		FAUSTFLOAT* input0 = inputs[0];
		FAUSTFLOAT* input1 = inputs[1];
		FAUSTFLOAT* output0 = outputs[0];
		for (int i0 = 0; i0 < count; i0 = i0 + 1) {
			double fTemp0 = std::max<double>(double(input0[i0]), 23.44894968246214);
			double fTemp1 = std::max<double>(2e+01, std::fabs(fTemp0));
			iVec0[0] = 1;
			double fTemp2 = ((1 - iVec0[1]) ? 0.0 : fRec0[1] + fConst1 * fTemp1);
			fRec0[0] = fTemp2 - std::floor(fTemp2);
			double fTemp3 = faust_pulse4_faustpower2_f(2.0 * fRec0[0] + -1.0);
			double fTemp4 = fTemp3 * (fTemp3 + -2.0);
			fVec1[0] = fTemp4;
			double fTemp5 = (fTemp4 - fVec1[1]) / fTemp1;
			fVec2[0] = fTemp5;
			double fTemp6 = (fTemp5 - fVec2[1]) / fTemp1;
			fVec3[0] = fTemp6;
			double fTemp7 = double(iVec0[3]) * (fTemp6 - fVec3[1]) / fTemp1;
			fVec4[IOTA0 & 4095] = fTemp7;
			double fTemp8 = std::max<double>(0.0, std::min<double>(2047.0, fConst0 * (double(input1[i0]) / fTemp0)));
			int iTemp9 = int(fTemp8);
			double fTemp10 = std::floor(fTemp8);
			output0[i0] = FAUSTFLOAT(fConst2 * (fTemp7 - (fVec4[(IOTA0 - iTemp9) & 4095] * (fTemp10 + (1.0 - fTemp8)) + (fTemp8 - fTemp10) * fVec4[(IOTA0 - (iTemp9 + 1)) & 4095])));
			for (int j0 = 3; j0 > 0; j0 = j0 - 1) {
				iVec0[j0] = iVec0[j0 - 1];
			}
			fRec0[1] = fRec0[0];
			fVec1[1] = fVec1[0];
			fVec2[1] = fVec2[0];
			fVec3[1] = fVec3[0];
			IOTA0 = IOTA0 + 1;
		}
	}

};

extern "C" void faust_pulse4_render(int sr, const double* ins, int n_in, int n, double* out) {
    faust_pulse4 d;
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
