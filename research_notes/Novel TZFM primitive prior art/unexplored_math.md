# Mathematical frameworks not yet used (or barely used) for oscillator / TZFM synthesis

Scope: for each candidate, (a) has it already been used for audio synthesis or FM, and (b) if not, does it give a way to modulate THROUGH zero frequency that is different from integrating instantaneous frequency into a phase. Searched in Dec 2026 with a web search engine that indexes arXiv, DAFx, patents and GitHub. The engine indexes arXiv and the ICMC/JAES/CMJ archives poorly, so a "not found" verdict means "not found by this search", not "proven absent". Some fetches failed: the DAFx 2004 elliptic-function paper returned HTTP 503, and the text of Essl's DAFx 2022 PDF could not be extracted.

Verdict legend: **USED** = published audio synthesis use exists; **ADJACENT** = related audio use exists but not the specific mechanism; **NOT FOUND** = no audio synthesis use found.

## Summary table

| Candidate | Verdict | Closest prior art |
|---|---|---|
| Jacobi elliptic sn/cn/dn as oscillator | USED | Cafagna & Vicinanza, DAFx 2004; transcriptaze sn-vcv / snyth (VCV Rack) |
| Elliptic *modulus modulation* as the FM-like control (audio-rate k) | ADJACENT | Patent on modulus-keyed carriers (communications, not audio); sn-vcv has a static shape control |
| Jacobi theta functions with modulated nome q | NOT FOUND | none (θ series are close relatives of DSF, which is known) |
| Quaternion / SU(2) phase oscillators | USED | Puckette, "A Quaternion-Phase Oscillator", DAFx20in22; dual-quaternion audio paper (arXiv 2303.12692) |
| Geometric (Berry) phase / holonomy as a modulation source | NOT FOUND (in synthesis) | Acoustic Berry phase exists only in physics; Essl DAFx 2022 "closed paths" oscillator is adjacent |
| Split-complex / hyperbolic oscillators | NOT FOUND | informal "nested hyperbolic/trig functions" synth post on Synthtopia |
| Dual numbers (phase + ε·phase-rate) | ADJACENT | dual-number "dual signals" for differentiable DSP in Faust (faust-ddsp); not as an oscillator |
| Tropical / max-plus | USED | Bocci & Sancristoforo, "Tropical Additive Synthesis" |
| Ultradiscretised oscillators (max-plus limit cycles) | NOT FOUND (in audio) | math literature only (max-plus Sel'kov limit cycles) |
| p-adic / non-Archimedean | NOT FOUND (as signal generator) | p-adic sequence tools for Sonic Pi (note-level); a 1999 speculative 2-adic tuning post |
| Fractional Fourier transform / LCT | USED | Gutiérrez et al., "Fractional Fourier Sound Synthesis", ICMC 2025 (arXiv 2506.09189) |
| Metaplectic / Weyl-Heisenberg operators as modulation | ADJACENT | FrFT paper treats FrFT as a special LCT; chirp-domain analysis patents |
| Mellin / scale-domain | ADJACENT | Mellin "Fast Scale Transform" effects (DAFx 2004); time-warp synthesis models (arXiv 2207.05408) |
| Hamiltonian action-angle / canonical transforms as modulation | NOT FOUND | none in audio |
| Free probability / operator-valued phase | NOT FOUND | none searched up; low relevance |
| Degree-n circle maps beyond the standard map | not specifically searched (budget); circle maps are on the excluded list | — |

## 1. Elliptic functions (Jacobi sn/cn/dn, Weierstrass) and modulus modulation

### Takeaway
Elliptic functions as audio waveforms are already published (DAFx 2004) and shipped (sn-vcv for VCV Rack), so "elliptic oscillator" is not new. No source found uses the modulus k (or nome q) as an audio-rate modulation input in an FM-like role, so modulus modulation is a narrower, still-open niche, not "alien math".

### Cited Findings
- Cafagna & Vicinanza, "Synthesis by Mathematical Models" (DAFx 2004), propose two synthesis methods: one based on elliptic functions, one on nowhere-differentiable lacunary series. Waveforms were rendered in Csound driven by Python. The paper calls elliptic functions doubly periodic meromorphic functions and attributes the rich spectra to singularities — [DAFx archive entry](https://dafx.de/paper-archive/details/tjtDCxsZwd6IT2rtmlpKuw); [PDF](https://dafx.de/paper-archive/2004/P_339.PDF) (the full text could not be fetched: HTTP 503. The details are from search snippets, so whether k was time-varied is **unverified**).
- transcriptaze sn-vcv: VCO and LFO modules for VCV Rack that use Jacobi sn as the base generator "rather than the more usual sine function" — [sn-vcv releases](https://github.com/transcriptaze/sn-vcv/releases).
- transcriptaze snyth: an additive synth whose generator is the "Jacobi ellipse". Its controls are eccentricity (0 = sine, near ±1 ≈ square or triangle), rotation and horizontal shift. The README does not mention FM, modulus modulation at audio rate, or aliasing — [snyth GitHub](https://github.com/transcriptaze/snyth).
- A US patent describes a communications carrier that follows a Jacobi function, with the data carried by the modulus. It links k to the period through the complete elliptic integral K(k) and uses a "form-jump" scheme — [USPTO 7580473](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/7580473).

### Inferences
- Shape-morphing by k is effectively known (sn-vcv/snyth do it statically or at CV rate). The untested territory is **audio-rate k modulation with period normalisation** (u = 4K(k)·φ, so pitch does not drift as k changes) and **complex-argument modulation**.
- Candidate mechanism, untested: Jacobi's imaginary transformation sn(iu, k) = i·sc(u, k′) maps oscillation on the real period to the real-valued, pole-bearing function sc on the imaginary axis. Rotating the argument u → e^{iα}u through the period lattice would be a modulation that passes "through" the non-oscillatory regime by moving across the period parallelogram, not by sending dφ/dt through zero. This is genuinely different from phase integration, but the poles make it unbounded unless the path avoids them, so it would need a bounded variant (for example dn or cd on a restricted path).
- Band-limiting: sn, cn and dn have closed-form Fourier series in the nome q = exp(−πK′/K), with coefficients decaying like q^{n+1/2}/(1−q^{2n+1}). For fixed k < 1 the series is geometrically convergent, so exact truncation and Legendre projection per segment is plausible. As k → 1 (q → 1) the bandwidth goes to infinity (square limit), the same problem as any hard-sync or square edge.

### Gaps
- The full DAFx 2004 text could not be read, so it is unconfirmed whether Cafagna & Vicinanza varied k in time or applied FM to elliptic carriers.
- No ICMC/JAES search was possible with the tool. A targeted Google Scholar query ("Jacobi elliptic" AND synthesis) should be run before claiming novelty.

## 2. Jacobi theta functions with a modulated nome

### Takeaway
No audio synthesis use of theta functions was found. This is mostly because θ₃(x, q) = 1 + 2Σ q^{n²} cos(2nx) is a Gaussian-weighted cosine series: a near relative of DSF (geometric weights a^n, Moorer) and of Gaussian pulse trains. A reviewer would likely call it "DSF with quadratic exponent", not alien math.

### Cited Findings
- θ functions are sine and cosine series with coefficients q^{n(n+1)} and q^{n²}, convergent for |q| < 1. The nome is q = e^{iπτ} — [Wikipedia: Theta function](https://en.wikipedia.com/wiki/Theta_function); [Wikipedia: Nome](https://www.wikipedia.com/wiki/Nome_(mathematics)); [MathWorld](https://mathworld.wolfram.com:443/JacobiThetaFunctions.html).
- A search for theta-function waveform synthesizers returned only mathematical sources — [Wolfram Demonstrations](https://demonstrations.wolfram.com/JacobiThetaFunctions/).

### Inferences
- θ₃ solves the heat equation: varying q is equivalent to diffusing a Dirac comb for a variable time. A "nome modulation" is therefore a diffusion-time modulation, morphing from sine (q → 0) to pulse train (q → 1). This is an exactly band-limitable family (Gaussian coefficient decay, so truncation error is computable) and a good fit for an exact Legendre engine. But it is a spectral-envelope morph, not a new way to cross zero frequency.
- The modular transformation τ → −1/τ (theta inversion) swaps the "sine-like" and "pulse-like" regimes. Driving τ along a path in the upper half-plane, including complex τ so that |q| < 1 with a rotating argument, gives a modulation whose control space is the modular curve, not a frequency line. No source for this was found. It is the most "alien" theta idea, but untested.

### Gaps
- No audio source found at all. Whether DSF literature (Moorer 1976) or Gaussian-window pulse trains already cover θ₃ in all but name was not checked in primary sources.

## 3. Lie-group / quaternion phase, Hopf fibration, Berry (geometric) phase

### Takeaway
Quaternion-phase oscillators are published (Puckette, DAFx 2022), so SU(2)/SO(3) phase is not new. No source found uses **geometric (Berry/Pancharatnam) phase or holonomy** as an audio modulation source. This is the strongest candidate here for "phase that changes without integrating a frequency".

### Cited Findings
- Puckette, "A Quaternion-Phase Oscillator" (DAFx20in22): designs dynamical systems on a 3D state space as quaternion-valued ODEs, realised as finite-difference equations. He claims the flows "can neither diverge nor approach a stable limit point" — [DAFx archive](https://dafx.de/paper-archive/details/1WGimbEWcuThhshH1bqE4w); [PDF](https://dafx2020.mdw.ac.at/proceedings/papers/DAFx20in22_paper_40.pdf).
- "Dual-Quaternions: Theory and Applications in Sound" (arXiv 2303.12692) covers representing audio and multicomponent signals with dual quaternions — [arXiv](https://arxiv.org/pdf/2303.12692).
- Essl, "Deforming the Oscillator: Iterative Phases Over Parametrizable Closed Paths" (DAFx20in22), generalises oscillators from circles to arbitrary closed paths. The body text could not be extracted, so whether it discusses holonomy or negative frequency is unverified — [PDF](http://dafx2020.mdw.ac.at/proceedings/papers/DAFx20in22_paper_23.pdf).
- Berry/Pancharatnam phase in acoustics appears only as a wave-physics phenomenon (sound vortices, surface waves), not as synthesis — [arXiv 1608.03976](https://arxiv.org/pdf/1608.03976); [arXiv 2408.03513](https://arxiv.org/abs/2408.03513); [CityU news](https://cityu.edu.hk/zh-cn/research/stories/2018/06/22/spin-redirection-phase-sound-wave-demonstrated-first-time).

### Inferences
- Mechanism (untested): carry the oscillator state on S³ (unit quaternions) and output a projection. Let the modulator steer the rotation axis around a loop on S² (the Hopf base). The output phase then gains a geometric term equal to half the solid angle the axis encloses, plus the usual dynamic term ∫ω dt. The geometric term depends only on the path's shape, not its speed. So a modulator can add or subtract phase, including net negative phase advance and true reversal, with ω held fixed. A slow LFO tracing a loop produces a pitch offset proportional to the enclosed area per cycle. That is a genuinely different control law from integrating frequency, and it has no known audio precedent in these searches. It is also distinct from Puckette's work (Puckette's flows are autonomous ODEs, not slow axis transport with holonomy readout). His paper should be read in full before claiming this.
- Band-limiting: if the axis path is polynomial or trigonometric in time, the geometric phase is a solid-angle integral of a rational/trigonometric integrand. It is computable in closed form for polynomial segments, so an exact-phase engine could accept it as an extra phase term. The output is still cos(total phase), so the existing Legendre projection applies unchanged.

### Gaps
- Puckette's full text was not read; it may already discuss holonomy.

## 4. Split-complex (hyperbolic) and dual numbers; the Cayley-Klein family

### Takeaway
No audio synthesis use of split-complex arithmetic was found. Dual numbers appear in audio only as an automatic-differentiation tool for differentiable DSP. The family that unifies elliptic (i² = −1), parabolic/dual (ε² = 0) and hyperbolic (j² = +1) rotation does give a structurally different "through zero": the **square** of the frequency changes sign, not the frequency itself. But this overlaps with the physics of parametric (Hill/Mathieu) oscillators and with audio-rate modulated resonant filters.

### Cited Findings
- exp(jθ) with j² = +1 is a hyperbolic rotation: it stays on the unit hyperbola and does not oscillate — [Wikipedia: Split-complex number](https://en.wikipedia.org/wiki/Split-complex_number).
- The only audio hit was an informal Synthtopia post on "Nested Hyperbolic and Trigonometric (NHT) functions synthesis". Commenters relate hyperbolic functions to FM and wavefolding. It is not a split-complex oscillator — [Synthtopia](https://synthtopia.com/?p=87443).
- Dual numbers x + x′ε implement forward-mode automatic differentiation — [Wikipedia: Dual number](https://en.wikipedia.org/wiki/Dual_number); [arXiv 1411.0583](https://arxiv.org/pdf/1411.0583). faust-ddsp passes "dual signals" (value + derivative) to differentiate a sine oscillator with respect to its parameters. This is a learning tool, not a sound primitive — [faust-ddsp](https://github.com/hatchjaw/faust-ddsp).
- Recent oscillator-design work found in passing (not in this family): "Alias-Free Oscillator Synchronization via Additive Synthesis" (arXiv 2608.27648) and "Arbitrary Polygon Oscillator" (arXiv 2608.24726) — [arXiv 2608.27648](https://arxiv.org/pdf/2608.27648); [arXiv 2608.24726](https://arxiv.org/pdf/2608.24726).

### Inferences
- "Generalised complex" rotation exp(θ·u) with u² = −σ, σ ∈ [−1, 1], gives cos/sin for σ > 0, the polynomial 1 + θu at σ = 0 (dual), and cosh/sinh for σ < 0. Modulating σ makes the carrier pass from oscillation through a linear "parabolic" instant into growth or decay. That is a crossing of the boundary between oscillation and growth, not of zero frequency. It is bounded only if the hyperbolic excursions are brief or renormalised. This is the same mathematics as x″ + σ(t)ω²x = 0, a Hill/Mathieu parametric oscillator. Modulated-coefficient resonators and state-variable filters are well known in audio, so novelty is weak unless it is framed as an exact, closed-form, phase-free primitive.
- A dual-number phase φ + εφ̇ is useful for computing exact derivatives (for example for ADAA or BLEP magnitudes) but does not by itself create a new sound.

### Gaps
- Searched only for split-complex. Not searched: "hyperbolic oscillator" audio, or Mathieu/Hill-equation synthesis in audio journals.

## 5. Tropical / max-plus and ultradiscretisation; p-adic

### Takeaway
Tropical additive synthesis is published, so tropical algebra is taken. Ultradiscretised (max-plus) limit-cycle oscillators exist only in mathematics. p-adic signal generation was not found in audio (only note-level sequence tools). Neither gives a natural through-zero FM mechanism.

### Cited Findings
- Bocci & Sancristoforo, "Tropical Additive Synthesis", introduce a Trop(x[n]) oscillator that builds rich waveforms from a few sines. They note that tropicalised ring modulation reduces to a sum — [paper PDF](https://www.giorgiosancristoforo.net/Tropical/paper.pdf).
- Max-plus (ultradiscrete) Sel'kov and Oregonator models have discrete limit cycles, for example seven discrete states — [arXiv 2107.02435](https://arxiv.org/pdf/2107.02435); [arXiv 2312.13292](https://arxiv.org/pdf/2312.13292); [arXiv 1901.02581](https://arxiv.org/pdf/1901.02581).
- p-adic in music: a figurate_numbers Sonic Pi library maps sequences to p-adic valuations and norms (note-level) — [blog](https://edelveart.github.io/blog/perfectoid-rings-breakdance-in-sonic-pi). There is also a speculative 1999 2-adic tuning post — [kitada.com](https://kitada.com/List/time/199907/0088.html).

### Inferences
- Max-plus outputs are piecewise linear with kinks, so they are band-limitable with BLAMP/polynomial methods, which an exact Legendre engine handles. But piecewise-linear oscillators are hardly alien, and the sound is close to triangle/saw families.
- p-adic topology is ultrametric and does not map naturally to a continuous time axis, so no audio-rate FM mechanism is apparent. This is low priority.

### Gaps
- No ICMC search for "ultradiscrete" or "max-plus" audio beyond the Bocci paper.

## 6. Fractional Fourier / linear canonical / metaplectic transforms; Mellin / scale domain

### Takeaway
FrFT synthesis is published (ICMC 2025), including time-varying α that produces chirp streams. Mellin/scale-domain processing exists as an effect, not as an oscillator. "Chirp rotation" as modulation is therefore taken. A metaplectic oscillator, where an oscillator state evolves under an audio-rate symplectic matrix acting on time-frequency, is adjacent, not new.

### Cited Findings
- Gutiérrez, Cádiz, Sing Long, Font & Serra, "Fractional Fourier Sound Synthesis" (ICMC 2025, arXiv 2506.09189), propose α-synthesis and α-filtering with overlap-add. Varying α creates parallel chirp streams. They present FrFT as a special case of the symmetric LCT — [arXiv](https://arxiv.org/html/2506.09189v1); [project page](https://cordutie.github.io/frft_sound_synthesis).
- The LCT's multidimensional form is the metaplectic transform — [Wikipedia: LCT](https://www.Wikipedia.org/wiki/Linear_canonical_transform); [arXiv 2503.10274](https://export.arxiv.org/pdf/2503.10274).
- Chirp-domain analysis and resynthesis patents exist (fractional chirp rate rows) — [USPTO 8548803](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/8548803).
- Mellin "Fast Scale Transform" for sound transformations (DAFx 2004) — [PDF](https://dafx.de/paper-archive/2004/P_065.PDF). Discrete scale transform for audio — [EURASIP 2007](https://asp-eurasipjournals.springeropen.com/counter/pdf/10.1155/2007/89170.pdf). Time-warp-based synthesis model for non-stationary signals — [arXiv 2207.05408](https://arxiv.org/pdf/2207.05408).

### Inferences
- A block-based transform (FrFT) is not a sample-exact oscillator primitive. For TZFM it adds little beyond chirps, which polynomial phase already gives exactly.

### Gaps
- None critical.

## 7. Hamiltonian / symplectic / action-angle modulation; free probability; operator-valued phase

### Takeaway
No audio synthesis use was found of canonical transformations as a modulation operator (modulating the generating function instead of the frequency). The physics is textbook. The novelty, if any, is in the framing.

### Cited Findings
- In action-angle coordinates H = H(I). The angle advances at ω(I) = ∂H/∂I, and canonical transforms come from generating functions — [UCSD lecture notes](https://courses.physics.ucsd.edu/2016/Winter/physics200b/LECTURES/CH01_HAMILTON.pdf); [SICM ch. 6](https://mitp-content-server.mit.edu/books/content/sectbyfn/books_pres_0/9579/sicm_edition_2.zip/chapter006.html); [arXiv 1905.08062](https://arxiv.org/pdf/1905.08062).
- A search for action-angle sound synthesis returned only physics sources (no audio hits).

### Inferences
- For a nonlinear (anharmonic) Hamiltonian, ω depends on the action I. Modulating amplitude (I) modulates pitch. A Hamiltonian whose ω(I) changes sign at some I* (for example H = aI − bI², which has a rotation-direction reversal) would give through-zero FM driven by **amplitude/energy** instead of by a frequency input. This is "isochronicity breaking" as a TZFM route. It is untested, and closest in spirit to physical-model pitch glide (tension modulation), which IS known in audio. Moderate novelty.
- Free probability and operator-valued phase: no plausible sample-rate mechanism found. Skip.

### Gaps
- Not searched: "tension modulation" / "amplitude-dependent pitch" synthesis literature, needed to judge how much the H(I) idea overlaps with known physical-model pitch glides.

## Overall ranking for "changes how modulation THROUGH zero works" (author's inference)

1. **Geometric-phase (holonomy) modulation on S³/S²**: phase from path *area*, not ∫ω. No audio precedent found. Bandlimitable as an extra exact phase term. Must check against Puckette 2022 and Essl 2022 full texts.
2. **Complex-argument / lattice-path modulation of elliptic or theta functions** (moving u or τ in the complex plane, crossing between real and imaginary periods): no precedent found for the modulation itself, but elliptic oscillators exist. Unbounded poles need care. θ and dn variants are bounded on suitable paths, with exact nome-series coefficients.
3. **Energy-dependent frequency with sign change (Hamiltonian H(I) with ω(I*) = 0)**: TZFM driven by amplitude. Overlaps with known nonlinear physical models.
4. **Elliptic/parabolic/hyperbolic (σ through 0) rotation**: crosses the oscillation/growth boundary instead of zero frequency. Overlaps with Mathieu/parametric resonators; weak novelty.
5. Tropical, p-adic, FrFT/LCT, Mellin: already used or no TZFM mechanism.

All rankings are untested inferences. None of these candidates has been prototyped or listened to.
