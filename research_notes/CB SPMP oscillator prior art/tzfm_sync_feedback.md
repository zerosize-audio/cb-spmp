# Prior art: anti-aliased TZFM, sync (hard/soft/reversing), feedback FM, cross-modulating oscillator networks, and ODE/event-location methods for audio oscillators

Scope note: about 18 tool calls (searches, fetches, local PDF text extraction). Two primary papers were read as full text: the DAFx26 sync paper and Nielsen's DAFx20 FM paper. Most other items are verified only at the level of title, venue and abstract, or through a citation in a paper I did read. Items taken from background knowledge and not confirmed in this session appear only under **Gaps** and are marked UNVERIFIED.

## Q1. Academic work on anti-aliased hard sync, soft/reversing sync, and sub-sample sync timing under FM

### Takeaway
Hard-sync anti-aliasing is well studied. The lines of work are: BLEP/minBLEP (Brandt 2001); fractional-delay and polynomial BLEP/PTR variants (Nam/Välimäki/Abel/Smith; Kleimola and Välimäki); Fourier-series closed forms (Timoney et al. 2012); FIR filtering of sine sync (La Pastina and D'Angelo 2022); and, newest, spectral-resampling additive synthesis for hard, mirrored (reversing) and "pulsar" sync (Roth et al., DAFx26, Sep 2026). Every one of these either places a step (and sometimes a slope) correction at a sub-sample event time computed by linear extrapolation from per-sample phase increments, or assumes stationary periods. I found none that locates sync events as roots of a high-order phase polynomial under audio-rate or thru-zero FM. None reports aliasing figures under deep modulation of the master or slave.

### Cited Findings
- **Brandt, E. "Hard Sync Without Aliasing", Proc. ICMC 2001.** This paper introduced the band-limited step (BLEP) and the minimum-phase minBLEP for hard sync. It builds sync by integrating a band-limited impulse pattern and also discusses soft sync (a conditional reset). — [CMU PDF](http://www.cs.cmu.edu/~eli/papers/icmc01-hardsync.pdf); [ResearchGate](https://www.researchgate.net/publication/2406328_Hard_Sync_Without_Aliasing)
- The VCV Rack Fundamental VCO credits its minBLEP sync code to Brandt 2001. It inserts a minBLEP equal to the synced-minus-unsynced difference at the sync event. One forum user believes the code interpolates between input samples to place the event (unconfirmed). — [VCV forum, "Is Rack minBLEP implementation correct?"](https://community.vcvrack.com/t/is-rack-minblep-implementation-correct/13629); [Fundamental VCO.cpp source](https://git.kx.studio/VCVRack/Fundamental/src/commit/6e908fd93b716f1249d2de4fee7d51677bdbe14b/src/VCO.cpp)
- A VCV developer reports that Fundamental VCO-1 computes pitch only every 4 samples, so it "isn't going to behave well with audio-rate FM". — [VCV forum thread "Wonderful Oscillators"](https://community.vcvrack.com/t/wonderful-oscilators/12252/32)
- **Mutable Instruments Plaits `VariableShapeOscillator` (Émilie Gillet, 2016, MIT).** Read directly from the source:
  - The sub-sample sync time is computed by linear extrapolation within one sample: `reset_time = master_phase_ / master_frequency;`
  - The slave phase at reset is `slave_phase_ + (1 - reset_time) * slave_frequency`.
  - The reset discontinuity is corrected with a 2-sample polyBLEP step (`ThisBlepSample` / `NextBlepSample`). Slope corners get an integrated BLEP (BLAMP-type) correction, but the sync reset itself gets a step correction only.
  - Frequencies are clamped only from above. The phase logic assumes positive increments, so thru-zero (negative) frequency is not supported in this oscillator.
  - [plaits/dsp/oscillator/variable_shape_oscillator.h](https://raw.githubusercontent.com/pichenettes/eurorack/master/plaits/dsp/oscillator/variable_shape_oscillator.h)
- **Roth, J., Keller, D., Castañeda, O., Studer, C. "Alias-Free Oscillator Synchronization via Additive Synthesis", Proc. DAFx26 (Cambridge MA, 1–4 Sep 2026), pp. ~396ff; arXiv:2608.27648 [eess.AS].**
  - Method: Fourier coefficients of the free-running follower are mapped by an O(N²) linear "spectral-resampling transform" to the coefficients of the synced waveform. Only harmonics below Nyquist are then summed.
  - Sync modes: hard, **mirrored sync** (the paper equates this with "reversing sync") and **pulsar sync**.
  - Hardware: the HASY ASIC (65 nm, 6 mm², 96 kHz / 24-bit, up to 512 harmonics).
  - Key limitations, quoted: "Our approach computes the periodic waveform resulting from oscillator synchronization and does not implement a phase-synchronous reset in the time domain." (Remark 2) and "If T_lead is modulated rapidly over time, then our approach may still induce aliasing artifacts each time the transform is recomputed." (Remark 3).
  - Update rate: the transform rate is 172–370 Hz in software (NumPy, N=512, 2.7–5.8 ms). The authors say that "high modulation rates or depths may introduce audible artifacts".
  - The evaluation covers static hard sync only.
  - Sources: [arXiv abstract](https://arxiv.org/abs/2608.27648); [DAFx26 PDF](https://dafx26.mit.edu/assets/papers/DAFx26_paper_49.pdf) (full text extracted and read)
- The related-work list of Roth et al. 2026 (read from the PDF) is a good map of the sync literature:
  - Stilson and Smith, BLIT, ICMC 1996.
  - Välimäki and Huovilainen, "Antialiasing oscillators in subtractive synthesis", IEEE Signal Process. Mag. 24(2):116–125, 2007.
  - Nam, Välimäki, Abel, Smith, "Efficient antialiasing oscillator algorithms using low-order fractional delay filters", IEEE TASLP 18(4):773–785. Roth et al. say it adds perceptual analysis and applies BLIT refinement to sync.
  - La Pastina and D'Angelo, "A general antialiasing method for sine hard sync", DAFx22, pp. 109–114.
  - Timoney, Lazzarini, Hodgkinson, Kleimola, Pekonen, Välimäki, "Virtual analog oscillator hard synchronisation: Fourier series and an efficient implementation", DAFx-12.
  - Kleimola and Välimäki, "Reducing aliasing from synthetic audio signals using polynomial transition regions", IEEE SPL 19(2):67–70.
  - Deslauriers and Leider, "A bandlimited oscillator by frequency-domain synthesis for virtual analog applications", AES Conv. 127, 2009.
  - Source: [DAFx26 PDF](https://dafx26.mit.edu/assets/papers/DAFx26_paper_49.pdf)
- **La Pastina, P. P., D'Angelo, S. "A General Antialiasing Method for Sine Hard Sync", DAFx20in22.** It FIR-lowpass-filters the hard-synced sine instead of using windowed-sinc BLEPs, with lower cost and better aliasing reduction. It notes that sine sync is under-studied because it introduces discontinuities "of infinite order", meaning every derivative jumps. — [DAFx PDF](https://dafx.de/paper-archive/2022/papers/DAFx20in22_paper_3.pdf); [author page](https://dangelo.audio/dafx22-sine-sync)
  - Relevance: CB-SPMP sidesteps this problem by taking exact Legendre moments of the piecewise waveform rather than a finite number of derivative corrections.
- Wikipedia defines reversing/soft sync as inverting the follower's direction instead of resetting it. Its claim about naive digital implementations is tagged "citation needed". — [Wikipedia: Oscillator sync](https://en.wikipedia.org/wiki/Oscillator_sync)
- Surge XT Modern oscillator: hard sync is implemented by driving the frequency of an internal master oscillator, and FM modulates that master rather than the synced oscillator (forum statement, not official docs). — [VCV forum, "How to emulate Surge hard sync with native WTVCO"](https://community.vcvrack.com/t/how-to-emulate-surge-hard-sync-with-native-wtvco/20566)
- The Befaco EvenVCO overhaul added the missing sync and reused DPW (differentiated polynomial waveform) code from the Pony VCO port. The developer notes that DPW in float precision breaks down at low frequencies. — [Befaco modules development blog, VCV forum p.9](https://community.vcvrack.com/t/befaco-modules-development-blog/13969?page=9)

### Inferences
- In the state of the art, sync anti-aliasing finds event times by linear extrapolation of the master phase over one sample: `reset_time = phase/freq` in Plaits, and similarly in Brandt's and VCV's code. The corrections are then step-only or step+slope. Under strong audio-rate FM of the master, this timing error and the missing higher-order corrections (curvature jumps, and the jump in instantaneous frequency at reset) leave residual aliasing. No source I found quantifies that residual.
- CB-SPMP's approach differs from all of these in two ways. It locates the root of a 7-stage Gauss–Legendre collocation polynomial for each wrap/reset/corner. It then computes exact per-tick Legendre moments filtered by a continuous-time sinc. The closest conceptual relative in spirit (exact band-limiting of a piecewise signal) is Roth et al. 2026, but that work is frequency-domain and explicitly stationary-period.
- Reversing/mirrored sync now has one alias-free treatment (Roth 2026), but only for stationary periods. I found no time-domain anti-aliased reversing-sync method that holds under FM.

### Gaps
- I could not confirm the full text of Välimäki, Pekonen and Nam's work on sync and soft sync (e.g., Pekonen et al. on soft sync with polyBLEP that inverts the phase increment). One search result claims an Aalto polyBLEP paper covers "single-oscillator soft sync that inverts the slave's phase increment". The candidate source is [Aalto doc "Publication P-1"](https://aaltodoc.aalto.fi/server/api/core/bitstreams/4b3dc542-62cc-4547-abaa-f5b29db55f6e/content) (not opened).
- UNVERIFIED (background knowledge): Välimäki, Pekonen, Nam, "Perceptually informed synthesis of bandlimited classical waveforms using integrated polynomial interpolation", JASA 131(1), 2012, which includes hard-sync examples.
- A CCRMA-hosted Pekonen 2010 paper surfaced ([PDF](https://ccrma.stanford.edu/~juhan/pubs/Pekonen2010ICGCS.pdf)). Its title and content were not checked.
- UNVERIFIED: Esqueda, Välimäki, Bilbao, "Rounding corners with BLAMP", DAFx-16, relevant to slope corrections at triangle sync.
- I found no paper that measures sync aliasing while the master is under audio-rate or thru-zero FM.

## Q2. Thru-zero FM (TZFM) in digital: papers, theses, blog posts, products

### Takeaway
Digital TZFM is documented mainly at the level of definitions: negative frequency means the phase runs backwards, and PM is implicitly through-zero. Practical anti-aliasing for TZFM is limited to three approaches: capping the modulation index (Carson's rule), oversampling with polyphase decimation, and forum-level BLEP/BLIT experiments. I found no peer-reviewed method that anti-aliases a non-sinusoidal carrier under thru-zero FM. In particular, I found none that handles wraps in both directions with sub-sample timing and reports measured aliasing.

### Cited Findings
- **Nielsen, K. (KarmaFX). "Practical Linear and Exponential Frequency Modulation for Digital Music Synthesis", Proc. DAFx2020 (Vienna), p. ~132–138.** Full text read. It covers Linear FM, "Linear-Through-Zero FM", PM and Exponential FM.
  - Negative frequencies "generate sound but in reverse phase", and since phase can "run backwards, PM actually has built-in Linear-Through-Zero behaviour".
  - Anti-aliasing section: "for both Linear FM, PM & Exponential FM, aliasing remains a concern, especially for non-sinusoidal carriers".
  - Remedies: (1) modulation-index limiting via Carson's rule, I' = clamp(I, 0, I_max), where "for non-sinusoidal carrier signals, fc should be replaced by their highest overtone frequency"; (2) oversampling (e.g., 16x with cascaded polyphase IIR half-band decimators).
  - No BLEP, polyBLEP or BLIT is used for FM'd carriers.
  - Feedback FM: "tends to be unstable… One solution is to lowpass filter the feedback."
  - It cites Timoney et al. for a "useful formula for low-aliasing digital implementations of Exponential FM".
  - Source: [DAFx2020 PDF](https://dafx2020.mdw.ac.at/proceedings/papers/DAFx2020_paper_61.pdf)
- KVR "FM Synth anti aliasing" thread: one developer reports anti-aliasing phase modulation with a thru-zero band-limited oscillator. The method replaces the continuous waveform with a sample and then replaces the sample with band-limited impulses. The developer reports "zero aliasing" but says the result gets "weird" in the high end. This is informal and unreviewed. — [KVR thread p.2](https://www.kvraudio.com/forum/viewtopic.php?t=399705&start=15); [p.1](https://www.kvraudio.com/forum/viewtopic.php?f=33&p=5605744&t=399705)
- In VCV Rack, the stock VCO does not support thru-zero FM. Bogaudio's FM oscillator lists linear thru-zero FM as a feature. — [VCV forum "Investigating Neoni FM: traditional mode is through-zero"](https://community.vcvrack.com/t/investigating-neoni-fm-traditional-mode-is-through-zero/15771)
- Bogaudio VCO uses "a CPU-efficient combination of band limiting and oversampling", with FM anti-aliasing toggled from the context menu. — [BogaudioModules GitHub README](https://github.com/bogaudio/BogaudioModules)
- Befaco Pony VCO is an analog thru-zero design whose waveform inverts phase under negative modulation. The Befaco/VCV thread puts the thru-zero point at about −1 V on the modulator, independent of carrier frequency, and recommends oversampling plus minBLEP or table oscillators to reduce FM aliasing. The same thread says Surge runs its pre-FX pipeline at 2x. — [Befaco dev blog p.8](https://community.vcvrack.com/t/befaco-modules-development-blog/13969?page=8); [CDM on Pony VCO](https://cdm.link/2022/09/befaco-pony-vco-lfo/)
- Perfect Circuit's explainer defines TZFM as allowing "negative frequencies", that is, a reversal in the direction of phase accumulation. — [Perfect Circuit, "A Bestiary of Frequency Modulation, Pt. 2"](https://www.perfectcircuit.com/signal/fm-synthesis-pt2)
- Plaits' public feature list includes "2-operator FM with continuously variable feedback path" and a phase-distortion mode with sync'ed carrier. No TZFM anti-aliasing is documented. As noted in Q1, its VA oscillator does not accept negative frequency. — [Mutable Instruments Plaits page](https://mutable-instruments.net/modules/plaits/)
- Yofiel's Max/MSP anti-aliased oscillators use polynomial transition region (PTR) techniques and are said to be "particularly well suited to FM applications". This is a vendor claim with no measurement. — [Cycling '74 tool page](https://cycling74.com/tools/antialiased-oscillators)
- An Elektronauts thread argues that PM-style digital FM synths do not need TZFM. This is user opinion and reflects the "not needed / inaudible" stance common in mainstream products. — [Elektronauts](https://www.elektronauts.com/t/though-zero-fm-possible/230010)

### Inferences
- The documented mainstream strategies for TZFM are: (a) index limiting, which explicitly gives up deep modulation; (b) moderate oversampling (2x–16x) with a naive or BLEP-corrected carrier; and (c) PM with a sine carrier, where aliasing is only bounded via Carson's rule. This supports the premise that mainstream software accepts some aliasing under deep modulation.
- I found no prior work that treats backward-running phase wraps as roots of a continuous phase trajectory and applies exact band-limiting through those wraps. CB-SPMP's "phase polynomial as the anti-aliasing phase" appears to be unpublished as of this search. That conclusion rests on absence of evidence from a limited search, not on a proof of novelty.

### Gaps
- Make Noise DPO / Intellijel / Verbos and other analog TZFM designs are analog, so they are not digital prior art. I did not search their docs.
- Timoney and Lazzarini's TZFM-specific work could not be pinned down in the available tool budget. Nielsen cites Timoney et al. only for Exponential FM aliasing.
- Urs Heckmann/u-he: searches turned up only the ZDF filter blog reference on the Diva page. I found no u-he publication on oscillator ODEs, TZFM or sync anti-aliasing. — [u-he Diva page](https://u-he.com/products/diva/)
- Vital (Matt Tytel), Surge XT developer docs and ADC talks: nothing specific was found. An "AI-generated Surge XT encyclopedia" lists BLIT/convolution/oversampling but is unreliable and was not used.
- I did not check Mutable Instruments' polyBLEP notes or Braids/Plaits wavetable-sync notes beyond the one source file above.

## Q3. Feedback FM, cross-modulating networks and ODE solvers in VA; collocation and dense output for band-limited synthesis

### Takeaway
Feedback FM and feedback AM are analysed in the literature: Kleimola/Lazzarini/Timoney/Välimäki treat them as periodically time-varying filters, and the anti-aliasing there is "keep bandwidth low". ADAA has been extended to stateful and feedback systems (Holters 2019/2020; Parker/Zavalishin/Le Bivic 2016; WDF-ADAA 2020), but always for nonlinearities inside filters, not oscillator phase networks. I found no work that integrates oscillator phase ODEs (single or coupled) with high-order implicit RK or Gauss–Legendre collocation and then uses the dense-output polynomial for band-limited synthesis. The closest numerical-analysis relative is Beylkin and Sandberg's "band-limited collocation" IRK, which is aimed at astrodynamics, not audio.

### Cited Findings
- **Kleimola, J., Lazzarini, V., Välimäki, V., Timoney, J. "Feedback Amplitude Modulation Synthesis", EURASIP J. Adv. Signal Process. 2011:434378, doi:10.1155/2011/434378.** It treats feedback AM as a periodically linear time-varying filter and analyses stability, aliasing and scaling. — [SpringerOpen](https://asp-eurasipjournals.springeropen.com/articles/10.1155/2011/434378); [Maynooth PDF](https://mural.maynoothuniversity.ie/id/eprint/4193/1/VL_feedback.pdf)
- **Lazzarini, V., Timoney, J., Kleimola, J., Välimäki, V. "Five Variations on a Feedback Theme", DAFx-09.** A cascade-length parameter "provides dynamic bandwidth control to prevent upper range aliasing" (abstract-level). — [Semantic Scholar](https://www.semanticscholar.org/paper/Five-Variations-on-a-Feedback-Theme-Lazzarini-Timoney/3d72d5ba91e8ccfea840145fb3bdc79da0609e8f)
- **Nam, Välimäki, Abel, "Alias-free virtual analog oscillators using a feedback delay loop", DAFx-09** (title and venue only; details not checked). — [ResearchGate](https://www.researchgate.net/publication/242545365_Alias-free_virtual_analog_oscillators_using_a_feedback_delay_loop)
- Nielsen (DAFx2020): feedback FM spreads sidebands more evenly (Bessel terms scaled by order n), but it is unstable and turns noisy. The remedy is to lowpass the feedback. — [DAFx2020 PDF](https://dafx2020.mdw.ac.at/proceedings/papers/DAFx2020_paper_61.pdf)
- **Parker, J., Zavalishin, V., Le Bivic, E. "Reducing the Aliasing of Nonlinear Waveshaping Using Continuous-Time Convolution", DAFx-16.** This is the origin of ADAA. It is extended to feedback systems, but the method's delay is "a problem in systems with feedback". — [DAFx-16 PDF](https://dafx.de/paper-archive/2016/dafxpapers/20-DAFx-16_paper_41-PN.pdf)
- **Holters, M. "Antiderivative Antialiasing for Stateful Systems", DAFx-19; extended in Applied Sciences 10(1):20, 2020.** It applies ADAA to circuits with a one-port nonlinearity, avoiding a delay-free-loop treatment. — [DAFx-19 PDF](https://dafx.de/paper-archive/2019/DAFx2019_paper_4.pdf); [Appl. Sci. PDF](https://www.hsu-hh.de/ant/wp-content/uploads/sites/699/2020/10/applsci-10-00020-v2.pdf)
- **ADAA in nonlinear wave digital filters (DAFx2020).** First-order ADAA adds a half-sample delay, giving 1.5 samples in the feedback path, which must be compensated. — [DAFx2020 paper 35](https://dafx2020.mdw.ac.at/proceedings/papers/DAFx2020_paper_35.pdf)
- **"Arbitrary-Order IIR Antiderivative Antialiasing" (DAFx20in21).** It replaces the rectangular ADAA kernel with Butterworth/Chebyshev-type rational kernels. — [PDF](https://dafx2020.mdw.ac.at/proceedings/papers/DAFx20in21_paper_27.pdf)
  - Conceptual relative: CB-SPMP's continuous-time sinc applied to exact Legendre moments is a higher-order continuous-time kernel applied to a piecewise-polynomial signal.
- **DAFx25 paper 30.** It computes antiderivatives numerically from lookup tables, which helps when the nonlinearity sits inside a feedback loop. — [PDF](https://dafx25.dii.univpm.it/wp-content/uploads/2025/08/DAFx25_paper_30.pdf)
- **Beylkin, G., Sandberg, K. "ODE solvers using band-limited approximations", J. Comput. Phys. 2014; arXiv:1208.3285.** "BLC-IRK" replaces Gauss–Legendre nodes in IRK collocation with quadratures exact for e^{ibx}, |b| ≤ c. It is symplectic and numerically A-stable. The stated application is orbit computation, not audio. — [arXiv](https://arxiv.org/abs/1208.3285); [ScienceDirect](https://www.sciencedirect.com/science/article/abs/pii/S0021999114000953)
- **Köper, Holters, Esqueda, Parker, EDP Wasp VCF model, DAFx22.** This is VA filter work and contains no oscillator phase ODE. — [Holters team page](https://www.hsu-hh.de/ant/en/team/martin-holters)

### Inferences
- Feedback and cross-FM anti-aliasing in the literature rely on bandwidth control: index limits, feedback lowpass, cascade length, or oversampling. ADAA addresses nonlinear-filter feedback, not oscillator phase networks. Integrating a coupled phase-ODE network with defect-controlled Gauss–Legendre collocation and using its collocation polynomial as the band-limiting phase therefore appears absent from the audio literature I could reach.
- Beylkin–Sandberg shows that the idea "collocation + bandlimit" exists in numerical analysis, but it is aimed at accurate integration of oscillatory solutions, not at band-limiting a discontinuous waveform derived from the solution.

### Gaps
- UNVERIFIED (background knowledge, not confirmed in this session):
  - Tomisawa's Yamaha feedback-FM patent (US 4,249,447, 1981).
  - Zavalishin, *The Art of VA Filter Design* (Native Instruments, rev. 2.x). It covers ZDF/TPT for filters, and I do not recall oscillator phase ODEs or event location in it.
  - Bilbao, *Numerical Sound Synthesis* (Wiley 2009).
  - Werner's WDF work.
  - Hélie's Volterra/port-Hamiltonian VA work.
  - None of these was checked for oscillator-network content.
- I found no published SNR or aliasing figures for feedback FM or cross-FM networks.

## Q4. Event location and discontinuity handling in audio ODE simulation

### Takeaway
Sub-sample event handling in audio is almost always closed-form or first-order: phase/increment extrapolation for BLEP placement, and BLEP applied to time-varying clocks. I found no audio paper that uses an ODE solver's dense output with root-finding (Hairer-style event location) to place band-limited corrections. Switched-system event location exists in other engineering fields.

### Cited Findings
- Plaits computes sync event time by one-step linear extrapolation (`reset_time = master_phase_/master_frequency`). — [variable_shape_oscillator.h](https://raw.githubusercontent.com/pichenettes/eurorack/master/plaits/dsp/oscillator/variable_shape_oscillator.h)
- **DAFx25 paper 29.** It applies band-limited step (BLEP) correction to a bucket-brigade device with a time-varying clock, which is a modulated-event-timing problem in audio. Reported SNR at 10 kHz: trivial 16.9 dB vs BLEP 19.1 dB (at 10 kHz and 50 kHz sampling as summarised by search; PDF not opened by me). — [DAFx25 PDF](https://dafx.de/paper-archive/2025/DAFx25_paper_29.pdf)
- Outside audio, switched-system work converts switching detection into "discontinuity detection for derivatives of state", the same problem class as event location. — [arXiv 2101.09863](https://arxiv.org/pdf/2101.09863)

### Inferences
- Root-finding on a 7-stage collocation polynomial for wraps, resets and corners appears to go beyond published audio practice, which uses linear extrapolation. In numerical ODE practice (dense-output event location), the technique is standard. The novelty claim should therefore be about applying it to band-limited synthesis, not about event location itself.

### Gaps
- I could not locate an Esqueda diode-clipper or switching paper with sub-sample event detection, or a Holters/Zölzer switching-event paper, within budget. A search for "sub-sample event detection virtual analog" returned nothing specific. Treat these as not found rather than nonexistent.

## Q5. Products or papers claiming accuracy under deep/audio-rate modulation with measured aliasing

### Takeaway
I found no product or paper that publishes measured aliasing or SNR for an oscillator under deep or thru-zero FM or sync-with-FM. The papers that publish SNR do so for static tones or non-oscillator systems. Roth et al. (2026) explicitly concede artifacts under rapid modulation.

### Cited Findings
- Roth et al. 2026 evaluate static hard sync only and state that rapid modulation may cause aliasing and audible artifacts at a 172–370 Hz coefficient update rate. — [DAFx26 PDF](https://dafx26.mit.edu/assets/papers/DAFx26_paper_49.pdf)
- Roth et al. DAFx23, "An aliasing-free hybrid digital-analog polyphonic synthesizer" (the BFO additive ASIC): only partials below Nyquist are summed, and aliasing can still occur when parameters change too quickly. — [arXiv 2311.18774](https://arxiv.org/pdf/2311.18774); [DAFx23 PDF](https://www.dafx.de/paper-archive/2023/DAFx23_paper_36.pdf)
- **DAFx24 "Interpolation Filters for Antiderivative Antialiasing".** It measures SNR and noise-to-mask ratio on sine inputs from C4 upward, using an additive-synthesis reference subtracted from the output. This measurement methodology is reusable for CB-SPMP's shootout. — [DAFx24 PDF](https://dafx.de/paper-archive/2024/papers/DAFx24_paper_33.pdf)
- **DAFx17 "Efficient Anti-aliasing of a Complex Polygonal Oscillator".** It reports about 20 dB SNR gain relative to 2x oversampling, for a non-modulated case as summarised. — [DAFx17 PDF](http://www.dafx17.eca.ed.ac.uk/papers/DAFx17_paper_100.pdf)
- DAFx16 "Audibility of aliasing distortion in sawtooth signals and its implications for oscillator algorithm design" is the perceptual basis often used to argue that residual aliasing is inaudible (title seen only in a reference list). — [DAFx16 PDF (paper 33)](https://www.dafx.de/paper-archive/2016/dafxpapers/18-DAFx-16_paper_33-PN.pdf)
- A VCV user test reports that minBLEP helps at low partial counts but "above 4 partials it falls behind" (third-party module, informal). — [VCV forum "minBLEPGenerator woes"](https://community.vcvrack.com/t/minblepgenerator-woes/20878)
- Users report aliasing in Fundamental VCO saw (analog mode), cause unexplained. — [VCV forum](https://community.vcvrack.com/t/aliasing-in-fundamental-vco-saw-output/14862)

### Inferences
- Published SNR-under-modulation benchmarks for TZFM, sync or feedback networks appear to be a genuine gap. A CB-SPMP shootout with measured aliasing under deep modulation would itself be a contribution. The DAFx24 reference-subtraction method and an oversampled reference are the natural benchmarks.

### Gaps
- Vital, Serum, Phase Plant, u-he Zebra/Hive, Arturia and Bitwig oscillator docs were not checked for modulation-aliasing claims.
- ADC talk archives were not searched.
