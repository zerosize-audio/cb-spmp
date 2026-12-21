# Exceptional points (non-Hermitian / PT-symmetric) as a TZFM primitive: prior art

Scope: the candidate is "thru-exceptional-point" FM. A 2x2 (or larger) non-Hermitian system, such as a PT-symmetric gain/loss dimer, has a parameter modulated at audio rate. Its two real eigenfrequencies coalesce at an exceptional point (EP), become a complex-conjugate pair (one mode growing, one decaying), and then split back. Splitting goes as sqrt(parameter), and encircling the EP swaps the modes chirally. The search was adversarial: it tried to show the idea already exists or reduces to known primitives. Date of search: 2026-12-21. Fifteen web searches and fetches; findings are limited by that depth.

## Q1. Is there any audio, music or synthesis use of EPs, PT symmetry, gain/loss coupled resonators, or EP encircling?

### Takeaway
I found no paper, product, plugin, forum thread or patent that uses exceptional points, PT symmetry, or EP encircling as a sound-synthesis or FM primitive. Every "exceptional point + acoustics" result is about physical acoustics (absorption, sensing, mode switching), not about making musical signals. This absence is weak evidence of novelty *as a named concept* only. Q3 shows that the underlying math is a known synthesis primitive.

### Cited Findings
- Searches combining "exceptional point" with music, synthesizer, sound synthesis or DAFx returned only unrelated DAFx/FM papers (DDX7, GPU modular synthesis, etc.) and physics papers. None used EPs for synthesis — e.g. [DDX7 arXiv 2208.06169](https://arxiv.org/pdf/2208.06169), [DAFx-18 Endless Sounds](https://research.spa.aalto.fi/publications/papers/dafx18-endless/).
- Searching "PT-symmetric oscillator music synthesizer non-Hermitian" returned only physics work. Examples: a single LC oscillator with synthetic, dynamically tunable elements showing static and Floquet PT-breaking ([arXiv 2109.03846](https://arxiv.org/pdf/2109.03846.pdf)), and a nonlinear PT-symmetric optical oscillator with frequency locking ([arXiv 1604.07072](https://arxiv.org/pdf/1604.07072)).
- Searching for sonification of EPs or audible EP demonstrations found none. The closest "audio-band" hit is a classical EP demonstration with two damped coupled electronic oscillators operated "in the kHz-range": Stehmann, Heiss & Scholtz, J. Phys. A 37 (2004) 7813, DOI 10.1088/0305-4470/37/31/012 — [arXiv quant-ph/0312182](https://arxiv.org/abs/quant-ph/0312182). The paper does not mention listening to or sonifying the signal.
- Schindler et al., "Experimental Study of Active LRC Circuits with PT-Symmetries", PRA 84, 040101(R) (2011): a coupled gain/loss LRC pair showing spontaneous PT breaking, with real eigenfrequencies turning complex at an EP. Inductors are about 2.32 mH. The exact operating frequency was not checked (unverified whether it is in the audio band) — [arXiv 1109.2913](https://arxiv.org/abs/1109.2913).
- The closest synthesis-side work is Smyth & Hsu (SMC 2019), "Representations of Self-Coupled Modal Oscillators with Time-Varying Frequency". It starts from a 2-DOF coupled mass-spring system and recasts it as "loopback FM", in which the carrier feeds back to modulate its own frequency, with a time-varying coefficient. The time-varying coupled-oscillator idea is shown, but no gain/loss or EP framing was found. The full text could not be read because the SMC server was down, so the absence of EP discussion is unverified — [SMC2019 PDF](https://www.smc2019.uma.es/articles/P3/P3_07_SMC2019_paper.pdf), [Zenodo record](https://zenodo.org/record/3249423), [Hsu & Smyth percussion loopback FM](https://trsmyth.ucsd.edu/other/percussionSynthesisLoopbackFM.html).
- Modal synthesis with a full inter-modal coupling matrix ("simplified, controllable model of mode coupling" for perceptual quality) is published in EURASIP J. Audio Speech Music Proc. (2024) — [s13636-024-00358-2](https://link.springer.com/article/10.1186/s13636-024-00358-2). A non-symmetric coupling matrix, or one with negative damping, is the non-Hermitian case. Whether that paper allows it is unverified.

### Inferences
- The *vocabulary* (EP, PT symmetry, encircling) appears to be absent from music DSP. The *object* (time-varying coupled 2-mode linear resonators, with modal coupling matrices) is present: Smyth & Hsu 2019, the EURASIP 2024 coupled-modal synthesis work, and the whole SVF/time-varying-filter literature in Q3.

### Gaps
- I did not search GitHub, KVR or the music-dsp archive specifically for "PT-symmetric", "non-Hermitian" or "exceptional point" plugins or code. Only general web search was used, so a hobby implementation could exist undetected.
- ICMC, CMJ and JAES full-text archives were not searched directly.

## Q2. Physics and acoustics: PT-symmetric acoustics, acoustic EPs, dynamic encircling. Has anyone made audible signals from encircling an EP?

### Takeaway
EPs, PT symmetry and dynamic encircling are well established in acoustics, microwaves, optics, optomechanics and kHz electronics. Audio-rate periodic (Floquet) driving near or around EPs is also an active physics topic. None of the work I found treats the resulting waveform as music or sonifies it. The physics is thoroughly prior art; only the musical application is unclaimed.

### Cited Findings
- Doppler et al., "Dynamically encircling an exceptional point for asymmetric mode switching", Nature 537, 76–79 (2016), DOI 10.1038/nature18605. A two-mode microwave waveguide with designed boundaries and losses implements a full dynamical EP encircling, and the device acts as a robust, asymmetric (chiral) mode switch caused by the breakdown of adiabaticity — [Nature](https://www.nature.com/articles/nature18605), [arXiv 1603.02325](https://www.arxiv.org/pdf/1603.02325).
- A Nature Physics News & Views piece (Harris group) paired Doppler et al. with Xu et al.'s optomechanical EP-encircling study (Nature 2016) as confirming non-adiabatic, asymmetric EP encircling — [nphys3864 PDF](https://harrislab.yale.edu/files/news/nphys3864.pdf).
- Acoustic chiral mode switching by dynamic EP encircling in coupled acoustic waveguides, Applied Physics Letters 2023. Propagation along the waveguide is built to be equivalent to the time evolution of a dynamically encircled EP, so the encircling is spatial, not temporal — [BIT record](https://pure.bit.edu.cn/en/publications/acoustic-chiral-mode-switching-by-dynamic-encircling-of-exception/).
- Acoustic EP experiments with two coupled acoustic cavities measured by microphones, with eigenvalues recovered from pressure spectra along an encircling path — [arXiv 2010.10118](https://arxiv.org/pdf/2010.10118v1). Also an EP in a 2D ultrasonic cavity — [PMC5153842](https://pmc.ncbi.nlm.nih.gov/articles/PMC5153842).
- Non-Hermitian acoustic metamaterials, with perfect absorption at EPs in Helmholtz-resonator systems — [arXiv 1611.03258](https://arxiv.org/pdf/1611.03258). Switchable bidirectional sound absorption by "exceptional point modulation" — [PMC12667512](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC12667512/). Coherent perfect acoustic absorption at an EP — [arXiv 2506.04231](https://arxiv.org/pdf/2506.04231).
- Fleury, Sounas & Alù 2015, "An invisible acoustic sensor based on parity-time symmetry" (Nat. Commun.), was named in the brief. I did not re-fetch it in this pass, so it is unverified here, but it is a well-known PT-acoustics paper.
- EPs in classical mechanics: coupled pendulums — [arXiv 2308.01089](https://arxiv.org/pdf/2308.01089). EP-enhanced sensing in silicon micromechanical resonators — [PMC10796675](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC10796675/). Chiral switching of elastic spin by dynamic EP encirclement — [arXiv 2607.09083](https://arxiv.org/pdf/2607.09083).
- Periodic (Floquet) driving of non-Hermitian systems at and around EPs is an established topic:
  - Floquet π exceptional points, where eigenvectors pick up a geometric phase over one drive period — [arXiv 2407.13789](https://arxiv.org/html/2407.13789v1).
  - Non-Hermitian Floquet topological phases with EPs — [arXiv 1909.10234](https://arxiv.org/pdf/1909.10234).
  - A Floquet "pseudo-exceptional point" in a driven magnon-polariton system, linked to frequency combs (Peng, Wang & Shen, PR Applied 2025) — [doi 10.1103/h2wj-1r5b](https://journals.aps.org/prapplied/abstract/10.1103/h2wj-1r5b).
  - EP lasers acting as Floquet systems that emit frequency combs, with period doubling — [arXiv 2501.14223](https://arxiv.org/html/2501.14223v1).
- EP-based self-oscillators: two LC resonators coupled by a gyrator give a stable saturated self-oscillation at an EP, proposed for sensing and "tunable oscillators and modulators" — [arXiv 2107.00639](https://arxiv.org/pdf/2107.00639). There is also an array oscillator saturating at an EP — [arXiv 2501.14978](https://arxiv.org/pdf/2501.14978).
- Electronic gain/loss produced by temporally modulating inductors in coupled RLC circuits, i.e. time-varying parameters in an electronic oscillator pair — [arXiv 2302.06699](https://arxiv.org/pdf/2302.06699).

### Inferences
- "Parameter modulated periodically through or around an EP, producing sidebands or a comb" is Floquet non-Hermitian physics, and it is published. At audio rates it would be the same equations with a different time scale. So the candidate's dynamics are not new mathematics. At most the candidate is a new *application domain* for known physics.
- Dynamic EP encircling has been done in space (waveguides), in kHz–MHz electronics and in mechanics. Making it audible would be a demonstration, not a new primitive.

### Gaps
- I found no source that sonified dynamic EP encircling. I cannot rule out lab or classroom audio demos that were never indexed.
- The operating frequencies of Schindler 2011 and Xu et al. 2016 were not checked.

## Q3. Is it reducible to known synthesis primitives (coupled-mode/modal synthesis, damping modulated through critical damping, self-oscillating filters, negative damping, LPG, ping)?

### Takeaway
Yes. On the user's strict bar ("not a combination or renaming of known primitives"), the EP candidate fails, for four reasons:
1. A 2x2 non-Hermitian system with time-varying coefficients is a time-varying two-pole resonator, or a pair of coupled resonators with gain and loss. That is known time-varying-filter and modal/coupled-mode synthesis.
2. For a single real second-order oscillator, the EP *is* critical damping (a double real pole with a Jordan block). Modulating resonance or Q through self-oscillation is standard synth practice.
3. Through-zero modulation of a resonator's frequency is already patented (Rossum 2018/2021).
4. As an FM law, "thru-EP" is a square-root waveshaped modulator whose imaginary part gives exponential AM. That is the complex-phase/complex-frequency FM idea that the project already rejected.

### Cited Findings
- **Time-varying two-pole filters with independent, modulatable frequency and damping are textbook.**
  - Julius O. Smith covers time-varying two-pole filters whose frequency and damping can change without output discontinuities — [JOS, Time-Varying Two-Pole Filters](https://ccrma.stanford.edu/~jos/fp/Time_Varying_Two_Pole_Filters.html).
  - Wishnick (DAFx-14) proposes the SVF for time-varying musical use, with a stability proof — [DAFx archive](https://dafx.de/paper-archive/details/yfd4LbdXr2Cywsqxfby8ug).
  - A DAFx-2020 Moog-ladder generalization adds SVF damping as a free parameter — [DAFx2020 paper 70](https://dafx2020.mdw.ac.at/Proceedings/papers/DAFx2020_paper_70.pdf).
  - DAFx-26 proves BIBO stability of time-varying virtual-analog filters — [DAFx26 paper 28](https://www.dafx.de/paper-archive/2026/papers/DAFx26_paper_28.pdf).
- **Damping or resonance as a performance control through the self-oscillation boundary is standard practice.**
  - Filter pinging sets resonance just below self-oscillation and excites it; above that point it self-oscillates — [Perfect Circuit, filter pinging](https://www.perfectcircuit.com/signal/modular-synthesizer-filter-pinging), [SDIY wiki, Ping a filter](https://sdiy.info/wiki/Ping_a_filter).
  - A note gate patched to the resonance CV input gives soft attacks, i.e. damping modulated over time — [Nord Modular book, filters](https://www.cim.mcgill.ca/~clark/nordmodularbook/nm_filters.html).
  - I found no source that names *audio-rate* Q modulation as a technique. Resonance CV inputs exist on many modules, but documented use at audio rate through ζ = 1 was not found (gap).
- **Through-zero modulation of a resonator is patented prior art.** Rossum, US 11,202,147 B2, "Audio filter with through-zero linearly variable resonant frequency" (priority 2018-12-26, granted 2021-12-14, Rossum Electro-Music). Its SVF resonant frequency is "linearly modulated through zero into negative frequency", and stability comes from "inverting a sign of a bandpass feedback based on the sign of the resonant frequency". It describes "phase slow-down and reversal of the resonance" at the zero crossing. The patent does not use the words eigenvalue, critical damping or EP — [Google Patents US11202147](https://patents.google.com/patent/US11202147).
- **Coupled modal oscillators with time-varying coupling recast as FM are published** (Smyth & Hsu, SMC 2019, loopback FM; see Q1) — [Hsu & Smyth](https://trsmyth.ucsd.edu/other/percussionSynthesisLoopbackFM.html).
- **Gain/loss coupled-mode math.** In coupled-mode theory, gain and loss compete with coupling, and the EP is where a degenerate real eigenfrequency appears — [arXiv 2410.20338 "Gain-Loss Coupled Systems"](https://arxiv.org/pdf/2410.20338), [arXiv 1408.5038](https://arxiv.org/pdf/1408.5038). In audio terms, one mode with negative damping (a self-oscillating resonator) coupled to one with positive damping is a feedback-coupled resonator pair.
- **Patents:** the only EP-oscillator patent found is "Systems and methods for a high-sensitive oscillator", based on an exceptional point of degeneracy in coupled transmission lines, aimed at sensing rather than audio — [USPTO 12658848](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/12658848). EP 0174710 "Audio signal generator" is an RC oscillator and unrelated to EPs; "EP" there is the European Patent Office prefix — [EPO](https://data.epo.org/publication-server/rest/v1.2/patents/EP0174710NWA1/document.pdf).

### Inferences
These are my own derivations; standard linear algebra, but not taken from a cited audio source.
- **Critical damping is the EP of the companion matrix.** For x'' + 2ζω x' + ω² x = 0 the poles are s = ω(−ζ ± sqrt(ζ² − 1)). At ζ = 1 they coalesce and the state matrix becomes a non-diagonalizable Jordan block, which is the definition of an EP. Underdamped corresponds to the "PT-unbroken" side (oscillating pair) and overdamped to the "broken" side (two real exponentials, one decaying fast and one slow). "Thru-EP FM" on a single resonator is therefore "audio-rate damping modulation through critical damping".
- **The PT dimer is a coupled resonator pair seen through its beat frequency.** The dimer H = [[ω0 + iγ, κ], [κ, ω0 − iγ]] has eigenfrequencies ω0 ± sqrt(κ² − γ²). The quantity that goes "through the EP" is the *beat/difference* frequency 2·sqrt(κ² − γ²); the carrier ω0 never goes through zero. So the audible result is two coupled resonators whose beat rate collapses to zero and then turns into growth/decay. That is a coupled-resonator primitive, modulated.
- **As an FM law it is a known combination.** Instantaneous frequency is ∝ sqrt(p(t)) for p > 0, and becomes exponential AM with rate ∝ sqrt(−p(t)) for p < 0. That is (modulator → square-root waveshaper) feeding (FM on one side, exponential AM on the other), i.e. complex-frequency FM. Memory note `feedback_novelty_bar.md` (from the project's memory, not from this search) records that "complex-phase FM" was already rejected on 2026-12-21.
- **EP vs. Rossum's zero crossing.** In an SVF, ω → 0 drives the state matrix to zero, a trivial double pole at the origin with no Jordan block, so it is not an EP. An EP needs damping and frequency to meet at ζ = 1. So "thru-EP" is technically distinct from Rossum's "thru-zero resonance", but only in *where* the 2-pole parameter path crosses the pole-coalescence locus. Both are paths in the same 2-pole parameter plane.
- **Encircling-induced chiral mode swap is the most defensible "new effect".** The output depends on the direction a 2-parameter loop is traversed, because of non-adiabatic transitions in a lossy system. I found nothing in audio describing it. But it is a property of a time-varying 2x2 linear system (a known primitive) driven along a closed parameter loop. It is the non-Hermitian sibling of the geometric/Berry phase, which memory says was already rejected as a candidate. On the user's bar it is an effect of a known primitive, not a new primitive.
- **Higher-order EPs (N ≥ 3) give N-th-root splitting (∝ p^(1/N)).** This is published physics ([arXiv 1804.03041](https://arxiv.org/pdf/1804.03041), [arXiv 2305.00900](https://arxiv.org/pdf/2305.00900)). In synthesis terms it is still an N-pole time-varying resonator network.
- **Verdict:** likely fails the novelty bar. At best it is a new *interpretation and parameterization* (EP-centred coordinates, chiral loop trajectories) of time-varying coupled two-pole resonators. Under the user's rule, that is a renaming or recombination of known primitives.

### Gaps
- No primary source found that documents *audio-rate* modulation of resonance/damping through ζ = 1 as a named synthesis technique. The practice is plausible in modular synthesis via resonance CV but is unverified.
- The Smyth & Hsu 2019 full text was not read (server down), so whether they discuss eigenvalue coalescence is unknown.
- I did not search patents exhaustively (Google Patents / Espacenet full-text query for "exceptional point" AND audio/tone/musical). Only web-search hits were reviewed.
