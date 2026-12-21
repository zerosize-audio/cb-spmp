/* ------------------------------------------------------------
name: "tri2"
Code generated with Faust 2.70.3 (https://faust.grame.fr)
Compilation options: -a arch.cpp -lang cpp -ct 1 -cn faust_tri2 -es 1 -mcd 16 -mdd 1024 -mdy 33 -double -ftz 0
------------------------------------------------------------ */

#ifndef  __faust_tri2_H__
#define  __faust_tri2_H__

// Minimal Faust architecture for the shootout: no UI, f64 samples, one C entry point per
// engine (`<engine>_render`). `faust_tri2` is replaced by the engine's class name.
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
#define FAUSTCLASS faust_tri2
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

static double faust_tri2_faustpower2_f(double value) {
	return value * value;
}

class faust_tri2 : public dsp {
	
 private:
	
	int iVec0[2];
	int fSampleRate;
	double fConst1;
	double fRec1[2];
	double fVec1[2];
	int IOTA0;
	double fVec2[4096];
	double fConst2;
	double fConst3;
	double fRec0[2];
	double fConst4;
	
 public:
	faust_tri2() {}

	void metadata(Meta* m) { 
		m->declare("compile_options", "-a arch.cpp -lang cpp -ct 1 -cn faust_tri2 -es 1 -mcd 16 -mdd 1024 -mdy 33 -double -ftz 0");
		m->declare("filename", "tri2.dsp");
		m->declare("filters.lib/lowpass0_highpass1", "Copyright (C) 2003-2019 by Julius O. Smith III <jos@ccrma.stanford.edu>");
		m->declare("filters.lib/name", "Faust Filters Library");
		m->declare("filters.lib/pole:author", "Julius O. Smith III");
		m->declare("filters.lib/pole:copyright", "Copyright (C) 2003-2019 by Julius O. Smith III <jos@ccrma.stanford.edu>");
		m->declare("filters.lib/pole:license", "MIT-style STK-4.3 license");
		m->declare("filters.lib/version", "1.3.0");
		m->declare("maths.lib/author", "GRAME");
		m->declare("maths.lib/copyright", "GRAME");
		m->declare("maths.lib/license", "LGPL with exception");
		m->declare("maths.lib/name", "Faust Math Library");
		m->declare("maths.lib/version", "2.7.0");
		m->declare("name", "tri2");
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
		return 1;
	}
	virtual int getNumOutputs() {
		return 1;
	}
	
	static void classInit(int sample_rate) {
	}
	
	virtual void instanceConstants(int sample_rate) {
		fSampleRate = sample_rate;
		double fConst0 = std::min<double>(1.92e+05, std::max<double>(1.0, double(fSampleRate)));
		fConst1 = 1.0 / fConst0;
		fConst2 = 0.5 * fConst0;
		fConst3 = 0.25 * fConst0;
		fConst4 = 4.0 / fConst0;
	}
	
	virtual void instanceResetUserInterface() {
	}
	
	virtual void instanceClear() {
		for (int l0 = 0; l0 < 2; l0 = l0 + 1) {
			iVec0[l0] = 0;
		}
		for (int l1 = 0; l1 < 2; l1 = l1 + 1) {
			fRec1[l1] = 0.0;
		}
		for (int l2 = 0; l2 < 2; l2 = l2 + 1) {
			fVec1[l2] = 0.0;
		}
		IOTA0 = 0;
		for (int l3 = 0; l3 < 4096; l3 = l3 + 1) {
			fVec2[l3] = 0.0;
		}
		for (int l4 = 0; l4 < 2; l4 = l4 + 1) {
			fRec0[l4] = 0.0;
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
	
	virtual faust_tri2* clone() {
		return new faust_tri2();
	}
	
	virtual int getSampleRate() {
		return fSampleRate;
	}
	
	virtual void buildUserInterface(UI* ui_interface) {
		ui_interface->openVerticalBox("tri2");
		ui_interface->closeBox();
	}
	
	virtual void compute(int count, FAUSTFLOAT** RESTRICT inputs, FAUSTFLOAT** RESTRICT outputs) {
		FAUSTFLOAT* input0 = inputs[0];
		FAUSTFLOAT* output0 = outputs[0];
		for (int i0 = 0; i0 < count; i0 = i0 + 1) {
			double fTemp0 = double(input0[i0]);
			double fTemp1 = std::max<double>(fTemp0, 23.44894968246214);
			double fTemp2 = std::max<double>(2e+01, std::fabs(fTemp1));
			iVec0[0] = 1;
			double fTemp3 = ((1 - iVec0[1]) ? 0.0 : fRec1[1] + fConst1 * fTemp2);
			fRec1[0] = fTemp3 - std::floor(fTemp3);
			double fTemp4 = faust_tri2_faustpower2_f(2.0 * fRec1[0] + -1.0);
			fVec1[0] = fTemp4;
			double fTemp5 = double(iVec0[1]) * (fTemp4 - fVec1[1]) / fTemp2;
			fVec2[IOTA0 & 4095] = fTemp5;
			double fTemp6 = std::max<double>(0.0, std::min<double>(2047.0, fConst2 / fTemp1));
			int iTemp7 = int(fTemp6);
			double fTemp8 = std::floor(fTemp6);
			fRec0[0] = 0.999 * fRec0[1] + fConst3 * (fTemp5 - fVec2[(IOTA0 - iTemp7) & 4095] * (fTemp8 + (1.0 - fTemp6)) - (fTemp6 - fTemp8) * fVec2[(IOTA0 - (iTemp7 + 1)) & 4095]);
			output0[i0] = FAUSTFLOAT(fConst4 * fTemp0 * fRec0[0]);
			iVec0[1] = iVec0[0];
			fRec1[1] = fRec1[0];
			fVec1[1] = fVec1[0];
			IOTA0 = IOTA0 + 1;
			fRec0[1] = fRec0[0];
		}
	}

};

extern "C" void faust_tri2_render(int sr, const double* ins, int n_in, int n, double* out) {
    faust_tri2 d;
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
