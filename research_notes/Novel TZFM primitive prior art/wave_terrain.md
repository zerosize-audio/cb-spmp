# Prior art: exactly band-limited wave terrain on the torus T² driven by two thru-zero phases

Candidate under test: two independently TZFM'd phases (φ₁(t), φ₂(t)) trace a path on T². The output is W(φ₁, φ₂). Events are where the path crosses grid lines or kink curves of W, found as polynomial roots. The output is band-limited exactly by continuous-time projection (the CB-SPMP machinery in this repo: `README.md`, `MATH_SPEC.md`).

Search scope and limits: about 15 web searches and fetches, run 2026-12-21. Two PDFs were read in full (Esqueda et al. 2016; Zabetian 2018), as was the Plaits source file. Several classic sources were not opened (Roads' CMT, Bischoff/Gold/Horton 1978, Borgonovo & Haus 1986, James 2005 body text). They are marked as unverified where cited.

## Q1. Wave terrain synthesis lineage: is a 2D surface sampled along a two-phase (toroidal) path already known?

### Takeaway
Yes, and it has been for over 40 years. Wave terrain synthesis is exactly "a surface W(x,y) read along an orbit defined by two time-varying variables." Mitsuhashi (1982) already used tables that wrap at the edges, which makes the domain a torus. Later implementations wrap orbit coordinates explicitly. The "path on T² read through a surface" part of the candidate is not new.

### Cited Findings
- Mitsuhashi, "Audio Signal Synthesis by Functions of Two Variables," AES 1982. The abstract describes a two-variable function sampled along an orbit fixed by the time-dependent relation of the two variables. — [AES e-library 3815](https://aes2.org/publications/elibrary-page/?id=3815)
- Mitsuhashi's tables wrap from beginning to end, so he imposed restrictions on the functions. In effect this is a periodic, toroidal terrain. Borgonovo & Haus followed his recommended path on a Fairlight and tried three new functions. Mills & de Souza (SBCM 1999) extended the approach with less limited terrains, complex orbits, windowing corrections and stereo orbit pairs. — [Mills & de Souza, SBCM 1999](https://compmus.ime.usp.br/sbcm/1999/papers/Anderson_Mills.html)
- The same source says the term "Wave Terrain Synthesis" was coined by Rich Gold in 1978. This is the Bischoff/Gold/Horton lineage, which I did not verify in the primary source. — [Mills & de Souza](https://compmus.ime.usp.br/sbcm/1999/papers/Anderson_Mills.html)
- Stuart James: a 2005 WAAPA thesis on a polyphonic wave terrain instrument, which has a section titled "Aliasing through the Large Scale Transformation of Trajectory Signals" (only the table of contents was seen). His 2015 ECU PhD covers wave terrain for timbre spatialisation. — [academia.edu (2005)](https://www.academia.edu/19578822/Developing_a_Flexible_and_Expressive_Realtime_Polyphonic_Wave_Terrain_Synthesis_Instrument_based_on_a_Visual_and_Multidimensional_Methodology_2005_); [ECU 2015 thesis](https://ro.ecu.edu.au/theses_ebooks/4)
- Zabetian, "Extensions to Dynamic Wave Terrain Synthesis for Multidimensional Polyphonic Expression," Aalborg MSc 2018. Its orbit code is `xp = wrap(orbitSize1*r*sin(...)) ...`, `yp = wrap(...)`, with a wrap-or-fold option for orbit behaviour, which is explicit toroidal wrapping. It lists FM, AM and waveshaping as effects reachable through the orbit. I found no anti-aliasing method in the text. Its only aliasing-related reference is Stilson & Smith. — [AAU thesis PDF](https://projekter.aau.dk/projekter/files/286179553/thesisReport.pdf)
- Mutable Instruments Plaits (firmware from December 2022) added a wave terrain engine with continuous interpolation between 2D terrains. HARMO selects the terrain and TIMBRE sets the path radius. — [Noizefield, Dec 2022](https://www.noizefield.com/?p=69387)
- Plaits source (`plaits/dsp/engine2/wave_terrain_engine.cc`): the path is a circle from a quadrature "magic sine" oscillator. Terrains 0–4 are analytic sine compositions, terrains 5–7 read wavetable banks as a 2D height map, and terrain 8 is a 64×64 bilinear user table. — [GitHub raw source](https://raw.githubusercontent.com/pichenettes/eurorack/master/plaits/dsp/engine2/wave_terrain_engine.cc)
- Scanned synthesis (Verplank, Mathews, Shaw, Interval Research, about 1998–2000) scans a slowly evolving surface, including 2D surfaces that obey the wave equation, along a 2D sequence of scan points (patent US6647359). — [Wikipedia](https://en.wikipedia.org/wiki/Scanned_synthesis); [US6647359B1](https://patents.google.com/patent/US6647359B1)
- Infinite Devices' blog says its terrain texture coordinates "wrap periodically," so orbits that leave the unit square loop back across the edges. This is toroidal topology in a current product. — [infinitedevices.org](https://infinitedevices.org/blog/wave-terrain-synthesis-in-real-time.html)

### Inferences
- "Two phases on T² → W(φ₁,φ₂)" is wave terrain synthesis on a periodic terrain. It is a renaming of a 1978/1982 primitive.
- Driving the two orbit coordinates by FM is mentioned in the literature in general terms (Zabetian; Mills & de Souza's "complex orbits"). Independent thru-zero FM on both axes is a parameterisation choice, not a new primitive.

### Gaps
- I did not obtain the primary texts of Bischoff/Gold/Horton (1978), Borgonovo & Haus (1986, Fairlight) or Roads' *Computer Music Tutorial* wave terrain chapter.
- Serum 2, Vital and Prophet VS 2D/vector morphing were not verified in this pass. From background knowledge (not verified): the Prophet VS is a joystick crossfade of four waves, and Vital and Serum morph a 1D wavetable along a frame axis. These are "2D" only in the sense of a parameter axis, not a terrain read at audio rate along both axes.

## Q2. How is anti-aliasing done for wave terrain and 2D wavetables today?

### Takeaway
Every implementation I found uses brute-force or approximate methods: oversampling, FFT filtering, mip pyramids of pre-sampled orbits, or shrinking the path radius at high pitch. I found no exact, event-based or continuous-time band-limiting method for wave terrain. Multivariate ADAA exists in virtual-analog work, but it is a different primitive and is described as costly.

### Cited Findings
- Plaits: `kOversampling = 2`, and each output sample averages two terrain evaluations. There is no explicit low-pass filter. The radius is attenuated by `max(1 − 8·f0, 0)` at high f0, which is in effect a pitch-dependent limit on bandwidth. — [Plaits source](https://raw.githubusercontent.com/pichenettes/eurorack/master/plaits/dsp/engine2/wave_terrain_engine.cc)
- Aaron Anderson's open-source *Terrain* uses oversampling. The author notes that alias frequencies are hard to predict and that high oversampling factors are costly. — [GitHub aaronaanderson/Terrain](https://github.com/aaronaanderson/Terrain)
- Conductive Labs' Terrain Synth hardware uses an FFT-based filter that the user can adjust (vendor claim). A 2025 ADC talk by Steven Barile (Conductive Labs) covers "the math concepts behind generating clean, anti-aliased single-cycle waveforms." The method is not named in the abstract. — [Kickstarter](https://www.kickstarter.com/projects/terrainsynth/terrainsynth); [ADC 2025 session](https://conference.audio.dev/session/2025/implementing-wave-terrain-synthesis/)
- Infinite Devices pre-samples the orbit into 1024-sample buffers across 8 morph frames and builds a 10-level FFT mip pyramid with Hermite blending between levels. It claims more than 80 dB of suppression (vendor claim, unverified). The band-limiting is applied to the sampled orbit tables, not exactly along a continuous, modulated orbit. FM or through-zero orbits are not described. — [infinitedevices.org](https://infinitedevices.org/blog/wave-terrain-synthesis-in-real-time.html)
- The Max/MSP wave-terrain abstractions use poly~ upsampling. — [tmhglnd/wave-terrain-synthesis](https://github.com/tmhglnd/wave-terrain-synthesis)
- Standard ADAA is limited to scalar input. A virtual-analog thesis extends ADAA to two-input (bivariate) nonlinearities, notes "interesting difficulties," and finds that cost grows with order. A DAFx 2023 paper notes that ADAA for stateful systems leads to multivariate integrals that are solvable only numerically. A DAFx 2025 paper builds ADAA antiderivatives for (1D) wavetables numerically. — [Holters, ADAA for stateful systems, DAFx 2019](https://www.hsu-hh.de/ant/wp-content/uploads/sites/699/2020/10/DAFx2019_paper_4.pdf); [Aliasing Reduction in VA Modelling (ResearchGate)](https://www.researchgate.net/publication/344362244_Aliasing_Reduction_in_Virtual_Analogue_Modelling); [DAFx23 paper 53](https://www.dafx.de/paper-archive/2023/DAFx23_paper_53.pdf); [DAFx25 paper 30](https://dafx25.dii.univpm.it/wp-content/uploads/2025/08/DAFx25_paper_30.pdf)

### Inferences
- An exact, continuous-time band-limited wave terrain under arbitrary (incl. TZ) FM appears not to be published. I found no counter-example. This gap is real, but it is an application gap, not a missing primitive.
- Bivariate ADAA would be the "known primitive" competitor. It treats W(x[n], y[n]) as a memoryless two-input nonlinearity driven by sampled inputs, whereas the candidate integrates along the continuous path.

### Gaps
- I did not see the content of Barile's 2025 ADC slides. They could describe an analytic method and should be checked.
- I did not check Surge XT or Vital source for any 2D or terrain oscillator anti-aliasing.

## Q3. Are the candidate's mechanisms (exact events as polynomial roots, exact continuous-time projection) already known?

### Takeaway
Yes, each mechanism is established on its own. Locating waveform events (kinks or discontinuities) between samples by fitting a polynomial and solving for its root is standard in the BLEP/BLAMP literature. Exact sampling and projection of piecewise-polynomial signals is classical sampling theory (FRI). Exact moment projection with root-found events under TZFM is this repo's own CB-SPMP. Moving to 2D only changes where events come from: the 1D phase-wrap and corner events become the crossings of a curve with grid lines or kink curves.

### Cited Findings
- Esqueda, Bilbao & Välimäki, "Aliasing reduction in clipped signals," IEEE TSP 64(20), 2016. The method fits a cubic f(D)=aD³+bD²+cD+e through four samples (Lagrange), then solves aD³+bD²+cD+e+sgn·L=0 for the fractional clipping instant by Newton–Raphson. The slope at the event comes out as a byproduct, and a polyBLAMP correction is applied there. In other words, kink events are found as polynomial roots. — [Edinburgh Research Explorer PDF](https://www.pure.ed.ac.uk/ws/files/26997332/07499828.pdf) (text read; Eqs. 22–24)
- "Rounding Corners with BLAMP" (DAFx 2016) applies BLAMP to the corners of triangles, clipping and rectification. The wavefolder models (Esqueda, Pöntynen, Parker, Bilbao, Applied Sciences 2017, DOI 10.3390/app7121328; Buchla 259, DAFx 2017) extend BLAMP to fold kinks. — [DAFx archive](https://dafx.de/paper-archive/details/xRM0GiuF-JmeN0_aaP9VNg); [Aalto record](https://research.aalto.fi/en/publications/virtual-analog-models-of-the-lockhart-and-serge-wavefolders/); [DAFx 2017 Buchla 259](https://dafx.de/paper-archive/details/zmNQ8s5sZVhM_ObMB_D8tg)
- Through-zero FM with polyBLEP: practical implementations run the phase backward for negative frequency and schedule edge corrections at interpolated crossing instants. These are implementations, not proofs of exactness. — [@synthlet/polyblep-oscillator (npm)](https://www.npmjs.com/package/@synthlet/polyblep-oscillator); [KVR thread](https://www.kvraudio.com/forum/viewtopic.php?t=399705&start=15)
- Vetterli, Marziliano & Blu, "Sampling Signals with Finite Rate of Innovation," IEEE TSP 50(6), 2002. This is exact sampling and reconstruction of non-bandlimited signals, including piecewise polynomials, with sinc, Gaussian or spline kernels. It is the classical theory that piecewise polynomial signals with finitely many events per unit time are handled exactly via event locations. — [EPFL BIG](https://bigwww.epfl.ch/publications/vetterli0201.html)
- Stilson & Smith (ICMC 1996) note that periodic wavetables can be alias-free with band-limited interpolation, and introduce BLIT. — [ICMC 1996](https://quod.lib.umich.edu/i/icmc/bbp2372.1996.101/--alias-free-digital-synthesis-of-classic-analog-waveforms?rgn=main%3Bview%3Dfulltext)
- This repo's CB-SPMP v3 treats events (wraps, corners, edges, sync resets, fold kinks) as roots of degree-7 phase polynomials and computes exact Legendre moments between events under TZFM, self-FM and cross-FM. — `/home/user/cb-spmp/README.md` (local)

### Inferences
- With a piecewise-polynomial terrain (bilinear/bicubic on a grid, or polynomial patches), W(φ₁(t), φ₂(t)) with polynomial phases is a piecewise polynomial in t. Its breakpoints are where φ₁ or φ₂ crosses grid values (univariate roots), and the moments between breakpoints have closed forms. This is a direct composition of CB-SPMP with wave terrain, applied to two phases instead of one.
- For curved kink sets of W (implicit curves g(x,y)=0), events are roots of g(φ₁(t), φ₂(t)), which is again a univariate polynomial if g and the φᵢ are polynomial. This is standard curve–curve intersection algebra (substitution, resultants, Bézout bounds). It is known mathematics.
- A smooth, non-polynomial terrain (e.g. the Plaits sine compositions) needs quadrature between events. CB-SPMP already does this for the sine and the folder using Gauss–Legendre.

### Gaps
- I found no published "exact BLEP/BLAMP for 2D surfaces along a curve" in audio. Graphics has analytic prefiltering of textures and polygon edges along motion paths, which is the obvious cross-domain analogue. I did not search it in this pass, and it could be close prior art for "exact band-limiting of a 2D function composed with a path."

## Q4. Torus flows, Lissajous synthesis, Kronecker flows on T² in audio

### Takeaway
I found no audio paper that frames oscillators as Kronecker or linear flows on T². That vocabulary seems absent from the audio literature. The underlying object, two incommensurate phases read through a periodic function of two variables, is ordinary quasi-periodic signal theory and is exactly what an elliptical or Lissajous wave terrain orbit is.

### Cited Findings
- A search for "torus oscillator" synthesis found nothing in audio. The closest results were phaseshaping oscillators (Kleimola, Lazzarini, Timoney, Välimäki 2010), a 1D lookup on a shaped phase, and a physics use of "2-torus" for two incommensurate frequencies. — [Aalto P-1 (phaseshaping)](https://aaltodoc.aalto.fi/server/api/core/bitstreams/4b3dc542-62cc-4547-abaa-f5b29db55f6e/content); [arXiv 2609.11383](https://arxiv.org/pdf/2609.11383)
- Wave terrain orbits in practice are circles, ellipses and Lissajous figures, for example Plaits' quadrature circle and Zabetian's sin/cos orbits with wrapping. — [Plaits source](https://raw.githubusercontent.com/pichenettes/eurorack/master/plaits/dsp/engine2/wave_terrain_engine.cc); [AAU thesis](https://projekter.aau.dk/projekter/files/286179553/thesisReport.pdf)

### Inferences
- A path on T² given by (φ₁, φ₂), each a free running phase, is the general orbit of a periodic wave terrain. With constant frequencies it is a linear (Kronecker) flow. Renaming it a "torus flow" does not add a primitive.
- Some well-known reductions, which are background maths and not separately cited here: separable W(x,y)=f(x)g(y) gives ring modulation; W(x,y)=f(x+y) or f(x−y) gives sum or difference phase, i.e. phase modulation; W(x,y)=f(x+β·sin 2πy) gives classic PM/FM. So 2-phase torus terrain already contains FM, RM and PM as special cases. This is why it is a known generalisation, not an alien primitive.

### Gaps
- No hits for "Kronecker flow" or "toroidal oscillator" in DAFx, ICMC or CMJ via web search. A full-text search of the proceedings archives was not possible.

## Overall novelty verdict (adversarial)

- **Not new as a primitive.** Each component is prior art. The surface on a torus read along a two-variable orbit is wave terrain (Gold 1978; Mitsuhashi 1982, with wrapping tables). Thru-zero FM of a phase is standard. Events as polynomial roots between samples is the BLEP/BLAMP lineage (Esqueda et al. 2016, cubic fit and Newton–Raphson). Exact projection of piecewise-polynomial signals is FRI theory (2002) and the repo's own CB-SPMP. The candidate is CB-SPMP applied to wave terrain with two phases.
- **Possibly unpublished as an application.** I found no implementation or paper that band-limits wave terrain exactly (event-exact, continuous-time) under audio-rate or thru-zero modulation of both axes. All known implementations use oversampling, FFT filters or mip tables (Plaits, Terrain, Conductive Labs, Infinite Devices). This could be a solid engineering contribution, but by the user's stated bar ("not a combination of known primitives") it fails.
- **Biggest residual risks to "unpublished":** Barile's ADC 2025 slides (content unseen); graphics literature on analytic texture prefiltering along motion paths; Surge, Vital and Serum 2 source and manuals (unchecked).
