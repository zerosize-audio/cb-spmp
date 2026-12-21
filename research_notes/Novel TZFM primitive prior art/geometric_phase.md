# Geometric (Berry/Pancharatnam) phase / holonomy as an audio modulation or synthesis mechanism: prior art check

Candidate idea: an oscillator state lives on S³ (unit quaternions, SU(2)). Its rotation axis is steered around closed loops on S². By holonomy the phase picks up a geometric term equal to half the enclosed solid angle, whatever the traversal speed. That gives phase advance, reversal and negative advance (a "thru-zero" effect) without integrating an instantaneous frequency.

Method: I downloaded and read the full text of Puckette (DAFx 2022), Essl (DAFx 2022), Essl's DAFx 2022 topology lecture notes (arXiv 2211.05821), Kenwright (arXiv 2303.12692) and Le Bihan/Flamant/Amblard (GRETSI 2023). I keyword-searched all of them for: holonom, berry, geometric phase, pancharatnam, solid angle, parallel transport, foucault, hopf, fibration, precess, gauge. I also ran web searches across the audio, signal-processing and optics literature.

## Q1. Puckette, "A Quaternion-Phase Oscillator" (DAFx20in22): does it discuss holonomy, geometric phase, or steering the axis?

### Takeaway
No. The paper never mentions holonomy, geometric or Berry phase, or solid angle. It does name the exact mechanism the candidate relies on, a time-varying direction of the quaternion frequency (which rotates the planes of rotation), as an unexplored "frequency modulation" avenue. So the "S³ oscillator with a steered axis" is already published as a structure, even though the geometric-phase reading of it is not. This is the closest audio prior art.

### Cited Findings
- State space is S³, identified with the unit quaternions. The oscillator is dq/dt = Ω(q)·q with pure-imaginary Ω = ω_i i + ω_j j + ω_k k, called a "three-dimensional frequency". — [Puckette, DAFx 2022 PDF](https://dafx2020.mdw.ac.at/proceedings/papers/DAFx20in22_paper_40.pdf)
- Discrete realization: q[n] = r(q[n−1])·q[n−1], with r ≈ cos(ωτ) + sin(ωτ)/ω·(0, ω_i, ω_j, ω_k), renormalized every sample. — same PDF, Sec. 6
- With a fixed quaternion frequency, the motion decomposes into "simultaneous sinusoidal oscillation in two oblique planes that are perpendicular to each other". — same PDF, Sec. 5
- Near-miss, quoted: "The intrepid reader will now see the possibility of frequency modulation–in which the three-component quaternion frequency varies in time—changing not only the resultant frequency ω but also the orientation of the planes of rotation. Phase modulation can be generalized to multiply the oscillator's quaternion-valued output on the left and/or right by time-varying unit quaternions... We will leave these avenues unexplored for now." — same PDF, Sec. 5
- The worked examples switch Ω between fixed values on hemispheres of S³ (state-dependent, piecewise constant). They aim at chaotic or non-periodic flows and limit cycles, not at phase or frequency control. — same PDF, Sec. 8–9
- On whether a quaternion frequency is observable, Puckette suggests dividing successive samples "to find an instantaneous quaternion frequency". — same PDF, Sec. 7
- No term from the keyword list appears in the full text (my grep of the extracted text). — same PDF
- Demo patch location named in the paper: msp.ucsd.edu/ideas/quaternion-osc/. Not opened (unverified). — same PDF
- I found no follow-up paper by Puckette from 2023 to 2026. — [DAFx archive entry](https://dafx.de/paper-archive/details/1WGimbEWcuThhshH1bqE4w) plus web search (absence, low confidence)
- Commercial or hobby relative: the "SLURP" VCV module describes "quaternion based oscillation" with three oscillating sources, one per rotational axis, projected to 2D. — [questionablemodules SLURP docs](https://rawcdn.githack.com/isivisi/questionablemodules/doc2.1.8/docs/slurp.html) (search-snippet level, not read in full)

### Inferences
- The candidate's dynamics fall inside Puckette's family: q' = Ω(t)·q with Ω(t) = ω(t)·n(t), where n(t) is a unit axis on S². That is exactly the "time-varying quaternion frequency" he flagged. The candidate's added content is the interpretation: separate the solid-angle (Berry) term and use it deliberately. It is not a new state space or a new update rule.
- Puckette's left/right multiplication by time-varying unit quaternions ("generalized phase modulation") is also a known operation in the paper. A holonomy-based phase offset can be written as one such multiplication.

### Gaps
- I did not open Puckette's demo patch or check whether his book or blog discusses SO(3) or quaternion FM further.

## Q2. Essl, DAFx 2022: title, content, and whether it discusses holonomy or geometric phase

### Takeaway
The paper is "Deforming the Oscillator: Iterative Phases Over Parametrizable Closed Paths" (Georg Essl, UW–Milwaukee). It generalizes circle maps (bare sine oscillator, feedback FM as the sine circle map) to phases running over spline loops, with deformation and projection. It does not discuss holonomy, geometric phase, connections or solid angle. The companion lecture notes discuss winding numbers and Kronecker/torus windings, which are topological rather than geometric-phase ideas.

### Cited Findings
- Title, author, venue: "Deforming the Oscillator: Iterative Phases Over Parametrizable Closed Paths", DAFx20in22. — [DAFx archive](https://dafx.de/paper-archive/details/myqEug4y9BfBndJkM9xY3g); [PDF](https://dafx2020.mdw.ac.at/Proceedings/papers/DAFx20in22_paper_23.pdf)
- Content: iterative phase formulations "allow for the generalization of many oscillatory sound synthesis methods from circles to general parametrizable loops, with or without explicit geometric contexts". The sections cover bare circle map, feedback FM / sine circle map, projections, tensioned Catmull-Rom spline loops, and projection of feedback/modulation. — same PDF
- None of holonomy, Berry, geometric phase, solid angle, parallel transport, quaternion or sphere appears in the extracted full text (my grep). — same PDF
- Lecture notes "Topology in Sound Synthesis and Digital Signal Processing – DAFx2022 Lecture Notes" cover winding numbers, torus windings and the "Kronecker fibration". They do not mention holonomy or geometric phase (grep). — [arXiv 2211.05821](https://arxiv.org/pdf/2211.05821)

### Inferences
- Essl's framework treats phase as a point moving along a loop (a circle map), so the phase is still an iterated or integrated position. Geometric phase is a different object: a holonomy of a connection on a fiber bundle (S³ → S² Hopf bundle). Essl's paper does not anticipate it.
- Essl's topology framing makes it likely that a reviewer at DAFx would recognise the Hopf-bundle reading straight away, so the novelty claim must be precise.

### Gaps
- I did not search Essl's later (2023–2026) work exhaustively for "connection" or "bundle" ideas.

## Q3. Dual-quaternion audio paper, arXiv 2303.12692

### Takeaway
Not relevant. Kenwright's "Dual-Quaternions: Theory and Applications in Sound" is a broad survey and position paper on representing and processing sound with dual quaternions. It contains no holonomy, geometric phase or solid-angle mechanism.

### Cited Findings
- The abstract proposes dual quaternions for multi-component sound data, mappings between signals and dual-quaternion forms, interactive editing and differentiable formulations. A full-text grep finds no holonomy, Berry, geometric phase, solid angle or parallel transport. — [arXiv 2303.12692](https://arxiv.org/pdf/2303.12692)

### Inferences
- It poses no threat to the candidate's novelty.

### Gaps
- None material.

## Q4. Any audio or music use of Berry phase, holonomy, Pancharatnam, Foucault, parallel transport, spin precession or the Hopf fibration?

### Takeaway
I found no published audio synthesis or modulation method that uses geometric phase or holonomy as the mechanism. Nearby work exists: the Hopf fibration as a pitch-space model, Bloch-sphere qubit synths (Q1Synth) that map sphere coordinates to FM, additive or granular parameters, and spin-system sonification. None of these uses the solid-angle phase as an oscillator phase. Absence of evidence carries moderate confidence: these are broad web searches, not a full DAFx/ICMC/JAES corpus search.

### Cited Findings
- Searches for "geometric phase"/"Berry phase" with sound synthesis or oscillator returned only physics papers (Berry phase of the quantum harmonic oscillator) and acoustic topological transport. — e.g. [arXiv 1112.2418](https://arxiv.org/pdf/1112.2418), [arXiv 1608.03976](https://arxiv.org/pdf/1608.03976)
- Acoustics (propagation, not synthesis): "Topological transport of sound mediated by spin-redirection geometric phase". — [arXiv 1608.03976](https://arxiv.org/pdf/1608.03976)
- Hopf fibration in music: Hu & Gerhard (CMMR 2019, published 2021) model a 4-D tonal pitch space with the Hopf fibration. This is pitch-space theory, not a synthesis phase (paywalled, not read). — [Springer chapter listing](https://www.springerprofessional.de/en/modelling-4-dimensional-tonal-pitch-spaces-with-hopf-fibration/18945024)
- Q1Synth (Miranda, Thomas, Itaboraí, 2023): a Bloch-sphere qubit instrument whose rotation continuously changes the sound. Sphere coordinates drive FM, additive or granular synthesis. The phase angle λ is treated as a parameter, not as a holonomy. — [Applied Sciences 13(4):2386](https://www.mdpi.com/2076-3417/13/4/2386)
- Related: "A Quantum Guitar" maps Bloch-sphere parameters to a synth. — [arXiv 2509.04526](https://arxiv.org/pdf/2509.04526)
- Spin-system sonification: XY-model sonification (Vogt et al., ICAD 2010) and "Spin-Wave Voices" (scanned synthesis of spin waves). — [arXiv 2405.03506](https://arxiv.org/pdf/2405.03506)
- The Foucault pendulum is the textbook oscillator holonomy (precession of the oscillation plane = enclosed solid angle). I found no audio use. — [Galileo Unbound, "Whole World Holonomy"](https://galileo-unbound.blog/2025/11/05/whole-world-holonomy/)

### Inferences
- In the audio literature, "geometric phase as a deliberate oscillator phase-control primitive" appears unclaimed, with moderate confidence. But see Q5 and Q6: the same mechanism exists in signal processing (signal model plus geometric phase) and in optics (geometric phase used to frequency-shift a carrier).

### Gaps
- No exhaustive search of ICMC, NIME, SMC, JAES or AES convention papers, or of patents (e.g. "Berry phase" in G10H classes). I could not check the Hu & Gerhard full text.

## Q5. Is "geometric phase used to frequency-shift or modulate a signal" a known signal technique (optics and signal processing)?

### Takeaway
Yes, strongly. The geometric (Pancharatnam-Berry) phase, made to evolve continuously in time, has been used as a frequency shifter in optics since at least 1979–1988. Simon, Kimble & Sudarshan (PRL 1988) explicitly call it "Evolving Geometric Phase and Its Dynamical Manifestation as a Frequency Shift". The rotating half-wave plate (rotational Doppler) gives a shift of 2× the rotation rate, with sign set by handedness: up or down, so through-zero relative to the carrier is possible. In signal processing, Le Bihan, Flamant & Amblard (GRETSI 2023; EUSIPCO 2024) built a quaternion-formulated bivariate signal model in which the polarization state rotates on the Poincaré sphere. The signal accumulates a cumulative geometric phase equal to half the enclosed spherical-cap area, added to the dynamic phase. That is very close to the candidate, in a non-audio context.

### Cited Findings
- Simon, Kimble, Sudarshan, "Evolving Geometric Phase and Its Dynamical Manifestation as a Frequency Shift: An Optical Experiment", PRL 61, 19 (1988). An evolving geometric phase produces a frequency change, used to offset a laser's frequency. — [DOI 10.1103/PhysRevLett.61.19](https://www.doi.org/10.1103/PHYSREVLETT.61.19); [Scilit abstract](https://scilit.com/publications/5e495eaf19795ce6d233f5f751c217c7) (abstract level; setup details from a secondary review, [arXiv 2602.00655](https://arxiv.org/pdf/2602.00655))
- Garetz & Arnold (late 1970s): circularly polarized light through a rotating half-wave plate is frequency-shifted, later described in terms of a dynamically evolving Berry phase. — [Taylor & Francis chapter](https://www.taylorfrancis.com/books/9781482269017/chapters/10.1201%2F9781482269017-9) (search snippet; not read in full)
- The shift is twice the plate rotation frequency, upward or downward depending on the relative sense of rotation. — [Moving interference patterns created using the angular Doppler effect](https://www.academia.edu/35022274/Moving_interference_patterns_created_using_the_angular_Doppler_effect) (snippet level)
- A 1978 interferometer frequency shifter uses a quarter-wave plate plus a rotating half-wave plate, with the shift limited to 2× the rotation rate. A patent cites 30,000 RPM giving 2 kHz. — [Wyant, "Frequency Shifter"](https://wp.optics.arizona.edu/jcwyant/wp-content/uploads/sites/13/2016/08/Frequency-Shifter.pdf); [US patent 4575247](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/4575247) (snippet level)
- Spinning Pancharatnam-Berry metasurface q-plates also produce rotational Doppler shifts. — [HKU repository item](https://repository.hku.hk/handle/10722/295072) (snippet level)
- Le Bihan, Flamant, Amblard, "Modèles physiques à deux états pour les signaux bivariés : modulation de polarisation et phase géométrique", GRETSI 2023. Bivariate signals come from a two-level Schrödinger-type equation in quaternion form. S(t) = e^{μΩt} S(0) e^{−μΩt} rotates the polarization state about axis μ on the Poincaré sphere. A Berry-Pancharatnam geometric phase is "cumulative" and is added to the dynamic phase (right-multiplication by exp(jΦ_geo)). After m Rabi cycles the accumulated phase is m·Φ_geo, where Φ_geo(T_Rabi) is "half the area enclosed on the Poincaré sphere". Φ_geo = Φ_rel − Φ_dyn, with Φ_dyn = ∫ω_x(u)du. — [HAL hal-04194522 PDF](https://hal.archives-ouvertes.fr/hal-04194522/file/2023_lebihan1217.pdf) (read in full text)
- Le Bihan, Flamant, Amblard, "The geometric phase of bivariate signals", EUSIPCO 2024. The geometric phase of narrowband bivariate signals is independent of frequency and magnitude and is computed via the Bargmann invariant. — [HAL hal-04691994](https://hal.univ-lorraine.fr/CRAN-BIOSIS/hal-04691994v1) (HAL page blocked by bot protection; details from the search summary only, unverified)
- Quaternion embedding and QFT framework for bivariate signals: Flamant, Le Bihan, Chainais, ACHA 2017. — [HAL hal-01362586](https://hal.archives-ouvertes.fr/hal-01362586)

### Inferences
- The candidate's core math has direct precedents: a quaternion or SU(2) state, an axis rotating on S², and an output phase picking up half the enclosed solid angle on top of the dynamic phase. Le Bihan et al. 2023 is essentially that signal model, used for analysis and detection. The optics literature already exploits a continuously evolving geometric phase as a frequency shifter with sign control.
- Steering the axis around a loop repeatedly at rate f_loop adds a frequency offset of ±(Ω_solid/2)·f_loop. This is the rotating-waveplate / rotational-Doppler effect moved to a quaternion oscillator. For a great-circle-hemisphere loop (Ω = 2π) the offset is ±f_loop, the same as the waveplate's "2× rotation rate" form up to the spin-½ factor convention.

## Q6. Adversarial: is the candidate merely a combination or renaming of known primitives?

### Takeaway
By the user's strict bar ("not a combination or renaming of known primitives"), the candidate most likely fails. The S³ oscillator with a time-varying axis is Puckette 2022. Geometric phase as a frequency-shift mechanism is optics 1979–1988. A quaternion signal model with a cumulative half-solid-angle phase is Le Bihan et al. 2023. The claim that it works "without integrating an instantaneous frequency" is also mathematically weak, because the geometric phase is itself a line integral of the Berry connection.

### Cited Findings
- Le Bihan et al. compute the geometric phase as relative phase minus Φ_dyn = ∫ω(u)du, so it is an additive phase term alongside the integrated dynamic phase. — [HAL hal-04194522 PDF](https://hal.archives-ouvertes.fr/hal-04194522/file/2023_lebihan1217.pdf)
- Puckette already identifies time-varying quaternion frequency (rate and orientation) as a frequency-modulation avenue. — [Puckette DAFx 2022](https://dafx2020.mdw.ac.at/proceedings/papers/DAFx20in22_paper_40.pdf)

### Inferences (my own analysis, no source)
- Standard result for spin-½ in a field of direction n(θ, φ): the Berry connection is A = ½(1 − cos θ) dφ (gauge-dependent). The geometric phase is γ = ∮A = ½·(solid angle). The gauge-invariant part is therefore exactly ∫ ½(1 − cos θ(t)) φ̇(t) dt, which is the integral of an instantaneous frequency term ω_geo(t) = ½(1 − cos θ) φ̇. A conventional phase accumulator fed with f + ω_geo/2π reproduces it sample for sample. Equivalence: candidate = FM/PM with a particular, geometrically derived modulator. That fits the user's definition of "combination of known primitives".
- "Independent of traversal speed" holds only adiabatically, when axis motion is slow relative to the carrier (|φ̇| ≪ ω). In audio-rate modulation, the regime that matters for TZFM, non-adiabatic (Aharonov-Anandan) corrections appear. The exact solution is a rotating-frame problem (effective axis ω·n − φ̇·z, as in a Rabi/rotating-wave-plate analysis), and the result depends on speed. So the "speed-independent" selling point breaks down where it is most needed.
- Reversal and negative advance: traversing the loop the other way flips the sign of γ. That is the same as a sign flip of the modulator in the equivalent FM picture, and the same as the up/down shift by rotation sense in the waveplate literature.
- The one thing that might be new is using the solid-angle area functional of a 2-D control gesture as the phase controller (an "area-to-phase" mapping: phase = half the area enclosed by an (θ, φ) control trajectory). That is a control-mapping or UI idea, not a new math primitive. It is also equivalent to a Stokes/Green's-theorem line integral, a known identity.
- Net judgement: novel in audio as a named use, as far as I found. Not novel as mathematics or as a signal-processing mechanism. It does not meet the "alien math" bar.

### Gaps
- I did not run a numerical check of the adiabatic vs. non-adiabatic speed dependence (the analysis above is standard textbook physics, not sourced here).
- I did not search patents for "Berry phase" or "geometric phase" in audio or synthesizer classes.
- I did not check whether any modular-synth hobby projects (e.g. "Foucault" or "Berry" named modules) implement solid-angle phase. Brief web searches found none.
