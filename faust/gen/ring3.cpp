/* ------------------------------------------------------------
name: "ring3"
Code generated with Faust 2.70.3 (https://faust.grame.fr)
Compilation options: -a arch.cpp -lang cpp -ct 1 -cn faust_ring3 -es 1 -mcd 16 -mdd 1024 -mdy 33 -double -ftz 0
------------------------------------------------------------ */

#ifndef  __faust_ring3_H__
#define  __faust_ring3_H__

// Minimal Faust architecture for the shootout: no UI, f64 samples, one C entry point per
// engine (`<engine>_render`). `faust_ring3` is replaced by the engine's class name.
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
#define FAUSTCLASS faust_ring3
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


class faust_ring3 : public dsp {
	
 private:
	
	int iVec0[2];
	int fSampleRate;
	double fConst0;
	double fConst1;
	double fRec4[2];
	double fRec5[2];
	double fRec0[2];
	double fRec6[2];
	double fRec1[2];
	double fRec2[2];
	double fRec7[2];
	
 public:
	faust_ring3() {}

	void metadata(Meta* m) { 
		m->declare("compile_options", "-a arch.cpp -lang cpp -ct 1 -cn faust_ring3 -es 1 -mcd 16 -mdd 1024 -mdy 33 -double -ftz 0");
		m->declare("filename", "ring3.dsp");
		m->declare("maths.lib/author", "GRAME");
		m->declare("maths.lib/copyright", "GRAME");
		m->declare("maths.lib/license", "LGPL with exception");
		m->declare("maths.lib/name", "Faust Math Library");
		m->declare("maths.lib/version", "2.7.0");
		m->declare("name", "ring3");
		m->declare("oscillators.lib/lf_sawpos:author", "Bart Brouns, revised by Stéphane Letz");
		m->declare("oscillators.lib/lf_sawpos:licence", "STK-4.3");
		m->declare("oscillators.lib/name", "Faust Oscillator Library");
		m->declare("oscillators.lib/saw2ptr:author", "Julius O. Smith III");
		m->declare("oscillators.lib/saw2ptr:license", "STK-4.3");
		m->declare("oscillators.lib/version", "1.5.0");
		m->declare("platform.lib/name", "Generic Platform Library");
		m->declare("platform.lib/version", "1.3.0");
	}

	virtual int getNumInputs() {
		return 1;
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
	}
	
	virtual void instanceResetUserInterface() {
	}
	
	virtual void instanceClear() {
		for (int l0 = 0; l0 < 2; l0 = l0 + 1) {
			iVec0[l0] = 0;
		}
		for (int l1 = 0; l1 < 2; l1 = l1 + 1) {
			fRec4[l1] = 0.0;
		}
		for (int l2 = 0; l2 < 2; l2 = l2 + 1) {
			fRec5[l2] = 0.0;
		}
		for (int l3 = 0; l3 < 2; l3 = l3 + 1) {
			fRec0[l3] = 0.0;
		}
		for (int l4 = 0; l4 < 2; l4 = l4 + 1) {
			fRec6[l4] = 0.0;
		}
		for (int l5 = 0; l5 < 2; l5 = l5 + 1) {
			fRec1[l5] = 0.0;
		}
		for (int l6 = 0; l6 < 2; l6 = l6 + 1) {
			fRec2[l6] = 0.0;
		}
		for (int l7 = 0; l7 < 2; l7 = l7 + 1) {
			fRec7[l7] = 0.0;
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
	
	virtual faust_ring3* clone() {
		return new faust_ring3();
	}
	
	virtual int getSampleRate() {
		return fSampleRate;
	}
	
	virtual void buildUserInterface(UI* ui_interface) {
		ui_interface->openVerticalBox("ring3");
		ui_interface->closeBox();
	}
	
	virtual void compute(int count, FAUSTFLOAT** RESTRICT inputs, FAUSTFLOAT** RESTRICT outputs) {
		FAUSTFLOAT* input0 = inputs[0];
		FAUSTFLOAT* output0 = outputs[0];
		for (int i0 = 0; i0 < count; i0 = i0 + 1) {
			iVec0[0] = 1;
			int iTemp0 = 1 - iVec0[1];
			double fTemp1 = fRec0[1] + 2.2e+02;
			double fTemp2 = ((iTemp0) ? 0.0 : fRec4[1] + fConst1 * fTemp1);
			fRec4[0] = fTemp2 - std::floor(fTemp2);
			double fTemp3 = 6.283185307179586 * fRec4[0];
			double fTemp4 = std::sin(fTemp3);
			double fTemp5 = ((iTemp0) ? 0.0 : fRec5[1] + fConst1 * (fRec2[1] + 497.3));
			fRec5[0] = fTemp5 - std::floor(fTemp5);
			double fTemp6 = 6.283185307179586 * fRec5[0];
			double fTemp7 = std::cos(fTemp6);
			double fTemp8 = std::cos(fTemp3);
			double fTemp9 = std::sin(fTemp6);
			double fTemp10 = double(input0[i0]);
			fRec0[0] = fTemp10 * (fTemp9 * fTemp8 - fTemp7 * fTemp4);
			double fTemp11 = ((iTemp0) ? 0.0 : fRec6[1] + fConst1 * (fRec1[1] + 331.7));
			fRec6[0] = fTemp11 - std::floor(fTemp11);
			double fTemp12 = 6.283185307179586 * fRec6[0];
			double fTemp13 = std::sin(fTemp12);
			double fTemp14 = std::cos(fTemp12);
			fRec1[0] = 0.8 * fTemp10 * (fTemp4 * fTemp14 - fTemp8 * fTemp13);
			fRec2[0] = 0.65 * fTemp10 * (fTemp7 * fTemp13 - fTemp9 * fTemp14);
			double fTemp15 = std::max<double>(2.220446049250313e-16, std::fabs(fTemp1));
			double fTemp16 = fRec7[1] + fConst1 * fTemp15;
			double fTemp17 = fTemp16 + -1.0;
			int iTemp18 = fTemp17 < 0.0;
			fRec7[0] = ((iTemp18) ? fTemp16 : fTemp17);
			double fRec8 = ((iTemp18) ? fTemp16 : fTemp16 + fTemp17 * (1.0 - fConst0 / fTemp15));
			double fRec3 = 0.5 * (fTemp9 + 2.0 * fRec8 + -1.0);
			output0[i0] = FAUSTFLOAT(fRec3);
			iVec0[1] = iVec0[0];
			fRec4[1] = fRec4[0];
			fRec5[1] = fRec5[0];
			fRec0[1] = fRec0[0];
			fRec6[1] = fRec6[0];
			fRec1[1] = fRec1[0];
			fRec2[1] = fRec2[0];
			fRec7[1] = fRec7[0];
		}
	}

};

extern "C" void faust_ring3_render(int sr, const double* ins, int n_in, int n, double* out) {
    faust_ring3 d;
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
