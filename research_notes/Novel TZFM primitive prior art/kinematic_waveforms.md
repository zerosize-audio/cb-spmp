# Kinematic waveforms W(φ, φ̇): prior-art search

Candidate: an oscillator whose waveform shape is a continuous function of the signed instantaneous frequency φ̇(t), evaluated in continuous time and exactly band-limited. Example 1 is a finite-reset-time core, where the reset segment occupies a phase fraction τ·|φ̇| and mirrors under reversal. Example 2 is a morph: saw forward, triangle at zero, reversed pulse backward.

Search done December 2026, adversarially (trying to show the idea is NOT new). In short: the idea is not new in substance. The finite-reset-time example has been published and shipped, and the sign-dependent part exists in hardware. Most of the novelty left is in the implementation, not the primitive.

## Analog circuit modelling: finite reset/retrace and digital models where shape depends on instantaneous frequency

### Takeaway
Example 1 is the textbook behaviour of a real sawtooth core, and it has been published as a digital model. Pekonen et al. (2011) model the Moog sawtooth's reset portion as a phase fraction that grows linearly with f0. They compute it per sample from a time-varying f0, explicitly for modulation. Mutable Instruments Plaits enforces a minimum ramp/reset segment of 2·f (a fixed-duration reset) on its antialiased variable-slope oscillators. Analog thru-zero VCO chips also flip the sawtooth's direction with the sign of the frequency.

### Cited Findings
- **Pekonen, Lazzarini, Timoney, Kleimola, Välimäki, "Discrete-Time Modelling of the Moog Sawtooth Oscillator Waveform," EURASIP J. Adv. Signal Process. 2011, Art. 785103, doi:10.1155/2011/785103** ([Springer](https://link.springer.com/article/10.1155/2011/785103), [open PDF](https://mural.maynoothuniversity.ie/4185/1/VL_Discrete-time.pdf)). I read the full text. It says:
  - The paper proposes "alternative f0-dependent approaches" to the Moog sawtooth.
  - The model is a phase-distortion sawtooth whose linear reset portion has phase trajectory φ_reset(t) parameterised by P.
  - P was estimated from 47 recordings between 86 Hz and 8.3 kHz. "The data shows a clear dependency on f0, being close to one at low frequencies and the estimated P decreases as the fundamental frequency increases."
  - Fitted law: P(f0) = 0.9924 − 0.00002151·f0. That makes the reset fraction 1−P ≈ 0.0076 + 2.15e-5·f0, which is close to the candidate's τ·|φ̇| (constant plus a term linear in frequency).
  - The polynomial was chosen specifically because "the fundamental frequency is modulated with a low frequency oscillator or an envelope," so P is meant to be computed from the time-varying f0.
  - "The farther P is from .5, the faster the waveform reset is and the more aliasing the PD sawtooth will contain."
  - The paper also fits BLEP post-EQ filter coefficients as polynomials in f0.
- **Mutable Instruments Plaits source code** (`plaits/dsp/oscillator/variable_shape_oscillator.h` lines 107–110, `variable_saw_oscillator.h` lines 70–73). Verified by fetching the source ([GitHub raw](https://raw.githubusercontent.com/pichenettes/eurorack/master/plaits/dsp/oscillator/variable_shape_oscillator.h); [mirror](https://cadlab.io/project/1344/master/files/plaits/dsp/oscillator/variable_shape_oscillator.h)):
  - The code is `if (frequency >= 0.25f) { pw = 0.5f; } else { CONSTRAIN(pw, frequency * 2.0f, 1.0f - 2.0f * frequency); }`.
  - So the shortest segment of the saw/triangle/pulse family always spans at least 2·f of phase, which is a fixed 2-sample reset time.
  - The waveform therefore softens toward triangle/square as frequency rises. This is W(φ, f) with a finite reset time, antialiased with BLEP/BLAMP, and interpolated per sample by `ParameterInterpolator`.
  - It is unsigned: there is no thru-zero handling.
- **Analog physics: reset time is a fixed duration, so the reset fraction grows with pitch.** A US patent on a sawtooth generator ([USPTO 7391242](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/7391242)), as summarised by the search tool (not read in full), says the finite discharge gives the reset edge a slope. That slope is "insignificant for a low frequency" but "a significant portion of the overall period for a higher frequency sawtooth."
- An LM331-based core with 2.5 µs retrace spends 2.5% of the period in retrace at 10 kHz ([synth-diy 2016, "SAW core VCO flyback time"](https://synth-diy.org/pipermail/synth-diy/2016-September/153429.html), via search summary). An analogue-list post says reset time is roughly fixed and VCOs carry a "high-frequency adjustment" to compensate ([analogue list](https://analogue.bytenoise.co.uk/message/522b59567bc5d349c1eba6a87da097c13c7e50d9), via search summary).
- **SSI2130 VCO chip datasheet (Sound Semiconductor)** ([PDF](https://soundsemiconductor.com/downloads/ssi2130datasheet.pdf)). Verified by text extraction. It says the TIME REVERSE pin "Controls direction of the triangle oscillator core and the slope of the sawtooth generator. When tied to V+ the sawtooth is a rising saw with rapid falling edge, and when tied to ground the sawtooth is a falling saw with rapid rising edge. In both cases the shape of the triangle waveform is exactly the same. If the TIME REVERSE pin is changed at audio frequencies it generates the effect of reversing the direction of oscillation to produce through-zero FM tones."
  - The chip's waveform outputs are therefore an explicit function of sign(φ̇) as well as phase. The saw mirrors under reversal, and the triangle is invariant.
- **Triangle-core thru-zero design.** The ramp direction is a separate binary state from the capacitor voltage, which is why triangle cores suit TZFM ([J. D. Tillman, QuadTrap VCO discussion](https://till.com/articles/QuadTrapVCO/discussion.html)). The Intellijel Rubicon has reversing (soft) sync and a symmetry control, and its LEDs show core polarity ([Intellijel Rubicon 2](https://intellijel.com/shop/eurorack/rubicon-2/); [ModularGrid](https://modulargrid.net/e/intellijel-rubicon)). In the Doepfer A-110-6 trapezoid thru-zero VCO, all waveforms are derived from the quadrature core signals ([gear4music listing](https://www.gear4music.com/Keyboards-and-Pianos/Doepfer-A-110-6-Trapezoid-Thru-Zero-VCO/4Q4O)).
- A data-driven DAFx25 paper conditions neural VCO waveshape models on frequency, i.e. a learned W(φ, f) ([DAFx25 paper 33](https://dafx25.dii.univpm.it/wp-content/uploads/2025/09/DAFx25_paper_33.pdf); via search summary, not read in full).
- A ZHdK lecture describes the generic digital oscillator: a phase accumulator, then "a frequency dependent memoryless function maps it to the desired shape" ([ZHdK digital sound generation](https://www.zhdk.ch/file/live/4b/4b16aa12327f2f77ca9ce4f1a6e070a2199223c9/digital_sound_generation_1.pdf); via search summary). That is W(φ, f) stated as standard architecture.

### Inferences
- Example 1 (reset fraction = τ·|f|) is equivalent to the Pekonen et al. 2011 model up to a constant offset. It is also equivalent to Plaits' 2f floor, and to the plain physics of every capacitor-reset saw VCO. It is a known, published, shipped primitive, not new.
- The sign-mirroring part of Example 1 is how TZ VCO chips behave (SSI2130 TIME REVERSE, triangle-core flip-flops). Making the reset-fraction law even in φ̇ and mirroring under sign is what an analog saw core with a direction bit would do physically. So "signed + finite reset" is a straightforward combination of two documented things.
- No source found models finite reset time inside a *thru-zero* core in continuous time with exact band-limiting, i.e. a reset fraction that shrinks continuously to zero as φ̇ → 0 and reappears mirrored. This specific combination may be unpublished. But it is a combination, so it fails the user's bar.

### Gaps
- Not verified: u-he Diva/Repro, Cytomic, or Arturia internals. No public documentation was found on whether their oscillator models make shape depend on instantaneous frequency. Diva's manual only says shape is continuous and has "analog 1/2" variants ([Attack Magazine](https://www.attackmagazine.com/technique/tutorials/understanding-divas-different-oscillators-filters-and-envelopes/); [u-he](https://u-he.com/products/diva/)). Proprietary, so likely unknowable.
- Not verified: the Buchla 259 and Make Noise DPO core internals. Searches returned no technical documentation.
- Not located: Plaits' `Tame()` function. The frequency-dependent pw/shape clamping described above is the verified equivalent.

## Frequency-dependent waveforms in synthesis (mipmaps, keytracking, hysteresis, velocity-dependent excitation)

### Takeaway
W(φ, |f|) is everywhere in digital synthesis: band-limited mipmap/table selection by instantaneous frequency (including per sample under FM), Plaits' frequency-dependent shape and amplitude limits, and keytracked shape parameters. Direction-dependent (sign-of-derivative) nonlinearity is standard in hysteresis modelling. Bowed-string friction is velocity-dependent, but it is a different primitive: a force law inside a feedback loop, not a waveform lookup.

### Cited Findings
- **Mipmap selection by frequency.** Urs Heckmann (u-he) on KVR: with one table per octave, compute `tableIndex = log2(increment)` from the phase increment ([KVR thread](https://www.kvraudio.com/forum/viewtopic.php?p=7138990), via search summary). Another poster proposes offsetting the mipmap index by the FM value every sample. Crossfading between mipmaps is the usual fix for switching crackle ([KVR](https://www.kvraudio.com/forum/viewtopic.php?p=3784146); [KVR](https://www.kvraudio.com/forum/viewtopic.php?p=1649657); via search summaries).
- **Plaits wavetable oscillator** scales amplitude by (1 − 2f) as frequency rises, another frequency-dependent shape adjustment (search summary of `wavetable_oscillator.h`, [cadlab mirror](https://cadlab.io/project/1344/master/files/plaits/dsp/oscillator/wavetable_oscillator.h)).
- **Antialiasing of corners and edges with time-varying slopes** is established: BLAMP for triangle and variable-slope corners (Esqueda, Välimäki, Bilbao, "Rounding Corners with BLAMP," DAFx-16; [DAFx archive](https://dafx.de/paper-archive/details/xRM0GiuF-JmeN0_aaP9VNg)). Plaits applies BLEP/BLAMP to per-sample-varying pw/slope (source above).
- **Direction-dependent nonlinearity.** Chowdhury's hysteresis work: the nonlinearity "acts differently depending on whether the input is increasing or decreasing," and the implementation estimates the derivative from past samples ([CCRMA notebook](https://ccrma.stanford.edu/~jatin/ComplexNonlinearities/Hysteresis.html); [Complex NLs paper](https://ccrma.stanford.edu/%7Ejatin/papers/Complex_NLs.pdf)). Massi & Ilic Mezza model rate-dependent hysteresis with RNNs in wave digital filters ([EURASIP JASMP 2023](https://doaj.org/article/ce82677e70f84a40923c88ce9fb28a64)).
- **Bowed string.** The friction coefficient is a function of relative sliding velocity, high near zero and falling as speed grows. The resulting Helmholtz motion is triangular in displacement ([UNSW Bows and strings](https://www.phys.unsw.edu.au/jw/Bows.html); [Penn State bowed-string demo](https://www.acs.psu.edu/drussell/Demos/Bowed-String/Bowed-String.html); [McGill course notes](https://caml.music.mcgill.ca/~gary/618/week11/node3.html)).
- **Phase-distortion shaping.** Memoryless wave/phase shaping is a well-known oscillator framework (Timoney & Lazzarini, DAFx-10, [PDF](https://mural.maynoothuniversity.ie/id/eprint/4116/1/dafx-distortion-final.pdf)). The Pekonen 2011 Moog model is a phase-distortion function with an f0-dependent parameter, i.e. W(φ, f0) = sin/saw(PD_P(f0)(φ)).
- **TZFM reversal.** Audible TZFM character comes from waveform reversals, i.e. a flip about the y-axis as opposed to inversion ([Cherry Audio Zeroscillator](https://store.cherryaudio.com/modules/zeroscillator); [Perfect Circuit FM bestiary pt. 2](https://www.perfectcircuit.com/signal/fm-synthesis-pt2); [learningmodular TZFM](https://learningmodular.com/glossary/tzfm/)). A digital VCO can go negative just by using a negative increment ([synth-diy 1999](https://synth-diy.org/pipermail/synth-diy/1999-February/016848.html), via search summary).

### Inferences
- Per-sample, crossfaded mipmap selection driven by |φ̇| is already W(φ, |φ̇|): it is a continuous family of waveforms indexed by instantaneous speed. The candidate generalises the indexing function from "lowpass by speed" to "morph by speed". That is a change of the shape map g, not a new primitive.
- Example 2 (saw → triangle at 0 → reversed pulse) equals a standard morphing oscillator (Plaits/Diva/Braids continuous saw–tri–square shape) with its morph input driven by a function of the FM signal. In a modular, patching the same modulator (or a multiple of it) into both the linear-FM input and the shape/PW input is everyday practice, since φ̇ = f0 + k·m(t). The candidate makes the dependency internal and exact, but in the user's terms it is a combination of known primitives (morphing oscillator + modulation routing). *(No written source found that documents this patch specifically. This is an inference from module design.)*
- The only stateful element would be the direction bit under reversal, and that is the SSI2130 TIME REVERSE / triangle-core flip-flop.
- Bowed-string friction and Preisach/Jiles-Atherton hysteresis are *dynamical* velocity/direction dependence: memory and feedback. The candidate is a *memoryless* map on (φ, φ̇). So they are not the same primitive, but they show velocity/direction-dependent nonlinearity is long known in audio.

### Gaps
- No source found that implements a waveform as an explicit two-argument function W(φ, φ̇) evaluated per sample *through* φ̇ = 0 with a mirrored continuation. Absence in searches is not proof of absence. Commercial TZ digital oscillators (e.g. Make Noise, Instruo, Cherry Audio Zeroscillator) were not inspected internally.
- No primary source found for Serum/Vital "pitch → wavetable position" routing (common keytracking practice, but unverified here).

## Mathematics/physics: functions of phase and phase velocity; hysteresis; velocity-dependent potentials; tangent bundle of the circle

### Takeaway
A function on the tangent bundle TS¹ (position on the circle + velocity) is the most basic object in Lagrangian mechanics: a Lagrangian L(q, q̇) for a rotor/pendulum. Velocity-dependent potentials and rate-dependent hysteresis are classical. No DSP source names "waveforms on TS¹". That framing would be a new *name*, and naming alone does not meet the user's bar.

### Cited Findings
- The tangent bundle is the velocity phase space of a configuration manifold in Lagrangian mechanics ([arXiv physics/0409030](https://arxiv.org/pdf/physics/0409030); [arXiv 1612.07484, tangent bundle geometry from dynamics](https://arxiv.org/pdf/1612.07484)).
- Oscillator phase/amplitude analysis uses tangent-bundle decompositions in coupled-oscillator noise theory ([arXiv 1905.04999](https://arxiv.org/pdf/1905.04999); search summary). Osculating-circle instantaneous-phase definitions exist ([arXiv 2407.00235](https://arxiv.org/html/2407.00235v1)).
- Rate-dependent hysteresis is an established modelling problem ([Massi & Ilic Mezza 2023](https://doaj.org/article/ce82677e70f84a40923c88ce9fb28a64)).

### Inferences
- Mathematically, W: TS¹ → ℝ (or W: S¹ × ℝ → ℝ) is just a parameterised family of periodic functions W_v(φ) with v = φ̇ substituted in. Any oscillator with a shape parameter p, driven by p = g(φ̇), realises it. This is the strongest argument that the idea is a relabelling.
- The band-limiting step is a property of the implementation, not of the primitive. Band-limiting a time-varying-shape oscillator under FM is nontrivial, and "exact" band-limiting is CB-SPMP's existing engine capability. Even so, BLEP/BLAMP for per-sample-varying slopes and edges already exists (Plaits, Esqueda et al.).
- A geometric reading that might be less trivial (unverified as novel): requiring W to be *continuous across φ̇ = 0* together with an orientation-reversal symmetry, W(φ, −v) = W(−φ, v), i.e. the waveform as a section that is equivariant under the time-reversal involution of TS¹. The SSI2130 satisfies this discretely (the saw mirrors, the triangle is invariant). A continuous version is a design constraint on g, not a new primitive.

### Gaps
- No literature found using jet spaces or contact geometry for oscillator waveform design. A deeper search of math.DS / eess.AS arXiv was not done within the tool budget.

## Patents mentioning waveform shape controlled by instantaneous frequency or modulation direction

### Takeaway
No patent was found that claims waveform shape as a function of signed instantaneous frequency. Patents do describe the physical frequency dependence of reset time. The SSI2130 datasheet (a product disclosure, not a patent) documents direction-controlled saw slope for TZFM. Patent coverage is thin and unverified.

### Cited Findings
- USPTO 7391242, "Sawtooth waveform generator": discusses reset time becoming a significant fraction of the period at high frequency ([USPTO PDF](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/7391242); via search summary, not read in full).
- US 6806413 B1, "Oscillator providing waveform having dynamically continuously variable waveshape" ([Google Patents](https://patents.google.com/patent/US6806413)): appeared in results. Its claims were not read, so its relevance is unverified.
- US 8531251, "Through-zero pulse-width modulation process with period-average-zero" ([USPTO PDF](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/8531251)): through-zero PWM. Not read in full, relevance unverified.
- US 10229664, "Voltage controlled oscillator with variable core for electronic musical instrument" ([USPTO PDF](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/10229664)): not read, relevance unverified.
- US 7589272, "Bandlimited digital synthesis of analog waveforms" ([USPTO PDF](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/7589272)): not read, relevance unverified.
- The general patent search for "waveform shape varies with instantaneous frequency / modulation direction" returned only unrelated RF and up-conversion patents ([US 4600899](https://patentimages.storage.googleapis.com/c6/b0/84/f95f299611d75a/US4600899.pdf) concerns frequency-shift direction, not shape).

### Inferences
- Overall verdict across all questions: **not new as a primitive.**
  - Example 1 is published (Pekonen et al. 2011, f0-dependent reset fraction, per-sample for modulation) and shipped (Plaits' 2f reset floor). It is also the physics of analog saw cores.
  - The signed/mirroring behaviour is documented in the SSI2130 TIME REVERSE pin and in triangle-core TZ VCOs.
  - Example 2 is a morphing oscillator with its shape modulated by a function of the FM signal.
  - W(φ, |φ̇|) already exists implicitly in per-sample mipmap selection.
- The defensible residue is narrow and implementation-level. It is exact continuous-time band-limiting of a shape that varies continuously with *signed* φ̇ through zero, under a reversal-equivariance constraint. That is an engineering contribution, not "alien math," under the user's strict bar.

### Gaps
- No full-text Google Patents claim search was done (no claim-level query capability within budget). The patents listed above were not read.
