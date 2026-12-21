# Quantum walks, flux-threaded rings and other physics mechanisms as a TZFM / oscillator primitive: prior art and reducibility (scan of 2026-12-21)

Scope: an adversarial prior-art and reducibility check of (a) the candidate "observable of a continuous-time quantum walk / tight-binding ring threaded by time-varying flux Phi(t)" as an oscillator/FM primitive, and (b) other quantum or fundamental-physics mechanisms that might change how thru-zero FM works. Bar (from the user, stored in project memory): new only if it is NOT a combination or renaming of known primitives. Earlier failures recorded in memory: kinematic waveforms, complex-phase FM, torus wave terrain, geometric/Berry phase, elliptic/theta functions.

Method: about 14 web searches/fetches (arXiv, synthesis press, GitHub, DAFx), plus a numerical check of the key reducibility identities (numpy/scipy, script in the session scratchpad; results quoted below and labelled "numerical check").

## Q1. Has anyone used quantum walks, tight-binding rings, Aharonov–Bohm flux, Bloch oscillations, Thouless pumps, topological edge states or Schrodinger-equation simulation for audio synthesis?

### Takeaway
Schrodinger-equation synthesis is crowded prior art (QSynthi 2024, QHOSYN, Dillon Bastan's Entanglement 2026, Q1Synth 2023, several sonification papers). Quantum walks in music have been used only at the note/MIDI level (sequencers, melodies, rhythms). I found no audio-rate oscillator or FM primitive built from a flux-threaded tight-binding ring, Bloch oscillations, a Thouless pump or topological edge states. The absence of prior art does not make the idea new, though: see Q2, where it fails on reducibility.

### Cited Findings
- **Quantum walks in music (note/control level only):**
  - Bristol QET Labs swapped the coin and walker of a random walk for quantum versions and mapped the walk data into a Max/MSP patch that drove an analogue synth. The output was melodies, not waveforms — [Bristol Quantum music: random walks](https://www.bristol.ac.uk/qet-labs/outreach/quantum-music/random-walks/); [Bristol Quantum music](https://bristol.ac.uk/qet-labs/outreach/quantum-music)
  - Miranda, "Quantum Computer: Hello, Music!" (2020) describes a quantum-walk sequencer that sends measurement results out as MIDI notes — [arXiv 2006.13849](https://arxiv.org/pdf/2006.13849). See also "Quantum Computer Music: Foundations and Initial Experiments" [arXiv 2110.12408](https://arxiv.org/pdf/2110.12408) and "Making Music Using Two Quantum Algorithms" [arXiv 2201.01681](https://arxiv.org/pdf/2201.01681).
  - In 2025, 2D quantum random walks were mapped to a "rhythmspace" for rhythm generation — [arXiv 2510.03836](https://arxiv.org/abs/2510.03836)
- **Schrodinger-equation synthesizers (wavefunction used as the waveform):**
  - QSynthi: Freye and Muller, "Creating a Synthesizer from Schrodinger's Equation", cs.SD, 1 Feb 2024. A discretized 1D TDSE is evolved in real time, and one period of the simulated wavefunction is looped as the waveform, with pitch set by MIDI (wavetable-style). The abstract mentions tunnelling but no ring/periodic boundary, flux or Bloch dynamics — [arXiv 2402.01773](https://arxiv.org/abs/2402.01773v1). Also sold as a plugin — [Plugin Boutique QSynthi](https://www.pluginboutique.com/product/1-Instruments/4-Synth/15848-QSynthi)
  - QHOSYN (quantum harmonic oscillator synthesizer): it simulates "an observable in a superposition of eigenstates up to the n=15 energy level" with four modes (wavetable, probability-noise-band, IFFT of the wavefunction as a spectrum, panner). It was built for a PhD composition, *Psi*, and no FM feature is described — [GitHub rodneydup/qhosyn](https://github.com/rodneydup/qhosyn)
  - Entanglement (Dillon Bastan, Feb 2026, VST3/AU): two oscillators per voice, each a simulated 1D wavefunction read out as an evolving wavetable. It has potentials, edge modes, position/momentum "collapse", post-simulation "FM'd" warping, and beam-splitter or cross-Kerr coupling between the two oscillators — [Synthtopia, 2026-02-18](https://www.synthtopia.com/content/2026/02/18/new-synthesizer-entanglement-uses-quantum-mechanics-to-generate-sounds/); [rekkerd.org](https://rekkerd.org/dillon-bastan-releases-entanglement-quantum-wavefunction-synth-vst3-au/)
  - Q1Synth (Miranda, Thomas, Itaborai, Applied Sciences, Feb 2023): the performer rotates a single qubit on a Bloch sphere, and its parameters drive FM, subtractive and granular synthesis. Measurement triggers a separate sound — [MDPI app13042386](https://www.mdpi.com/2076-3417/13/4/2386); [Plymouth PEARL](https://pearl.plymouth.ac.uk/handle/10026.1/20514)
- **Sonification of quantum dynamics (not synthesis primitives, but they occupy the space):**
  - Rabi oscillations, Wigner functions and quantum simulators were sonified by Yamada et al. — [arXiv 2311.13313](https://arxiv.org/abs/2311.13313)
  - Density matrices under Lindblad decoherence were sonified by Christie and Trayford, "The Sound of Decoherence" — [arXiv 2412.17045](https://arxiv.org/html/2412.17045v1)
  - Blencowe and Casey, "Notes on Quantum Soundscapes and Music" — [arXiv 2504.04624](https://arxiv.org/abs/2504.04624)
  - Henkel, "Quantum Listenings" — [arXiv 2507.08813](https://arxiv.org/html/2507.08813v2)
  - Interactive sonification of the Schrodinger equation, including non-stationary transitions — [Georgia Tech repository (ICAD)](https://repository.gatech.edu/server/api/core/bitstreams/b8066b8d-fc5f-4815-89e9-19c0bf2b1da5/content)
  - An early hydrogen-atom Schrodinger sonification (Dzjaparidze, CWI) — [CWI PDF](https://ir.cwi.nl/pub/14627/14627D.pdf)
- **Aharonov–Bohm and music:** Nurowski, "Benedetti's Pump: The Aharonov–Bohm Effect in Renaissance Music" (math-ph, submitted 3 Dec 2026). It derives a synthetic U(1) flux with loop phase 2*pi*log2(81/80) from Benedetti's 1585 tuning example, i.e. the syntonic comma acts as a holonomy, and proposes a four-site quantum interferometer to measure it. The direction is music to physics. There is no synthesis, no oscillator and no FM — [arXiv 2612.05622](https://arxiv.org/abs/2612.05622); press coverage [Quantum Zeitgeist](https://quantumzeitgeist.com/guangdong-technion-aharonovbohm-effect-renaissance-music/). **Relevance:** this is very recent, conceptually adjacent prior art (an AB ring tied to musical pitch structure). Cite it in any novelty claim.
- **Thouless pumps and topological pumps in acoustics (physical acoustics, not synthesis):**
  - Cheng, Prodan and Prodan (2020) pumped sound topologically across an aperiodic acoustic metamaterial, and the arXiv listing includes audio files — [arXiv 2005.14066](https://arxiv.org/abs/2005.14066)
  - Acoustic cavity arrays were used for 1D/2D dynamic topological pumping — [arXiv 2012.11828](https://arxiv.org/pdf/2012.11828v1.pdf)
  - Topological sound pumping of zero-dimensional bound states — [arXiv 2004.11664](https://arxiv.org/pdf/2004.11664)
  - Returning Thouless pumping was observed in acoustic crystals in 2025 — [arXiv 2505.06808](https://arxiv.org/abs/2505.06808)
  - Search found no synthesizer or instrument use of any of these.
- **Bloch oscillations / Wannier–Stark:** no sonification or synthesis use found (search result summary). The physics reference is Hartmann, Keck, Korsch and Mossmann, "Dynamics of Bloch oscillations", NJP 6, 2 (2004) — [arXiv cond-mat/0410258](https://arxiv.org/abs/cond-mat/0410258). The full text I extracted contains no explicit Bessel formula, so the Bessel identity in Q2 rests on my own numerical check, not on that paper.

### Inferences
- The application space "quantum simulation turned into a synth" is well occupied: wavefunction-as-wavetable (QSynthi, Entanglement, QHOSYN), qubit-as-controller (Q1Synth) and sonification. A "quantum walk oscillator" would be judged by reviewers against these, and against Entanglement in particular, which already couples two quantum-simulated oscillators and offers FM.
- The specific mechanism (flux-threaded ring, Bloch, Thouless pump) appears unused in audio. Under the user's bar, that gap matters only if the mechanism is not reducible. It is reducible (Q2).

### Gaps
- I could not read the QSynthi full PDF or the Entanglement manual to rule out periodic boundary conditions or a vector-potential/flux parameter. Unverified: neither appears in the abstract or the press text.
- The DAFx/ICMC/CMJ/Leonardo archives were not searched page by page. Coverage relies on web search, which found nothing.
- Patents were not searched directly for "quantum walk oscillator", "tight-binding synthesizer" or "Aharonov-Bohm audio".

## Q2. Is a quantum walk on a flux-threaded ring (and Bloch oscillation / Thouless pumping) reducible to known primitives?

### Takeaway
Yes, almost completely. A ring of N sites with flux Phi has eigenfrequencies exactly -2J cos(2*pi*(k+Phi)/N), so any observable is a finite sum of sinusoids at those frequencies: additive or modal synthesis with a flux-controlled, cosine-shaped partial map. A Bloch oscillation (linear potential) gives site amplitudes exactly J_n((4J/F) sin(Ft/2)) on a Wannier–Stark ladder with spacing F: Bessel sidebands on a harmonic ladder, which is the Jacobi–Anger structure of sinusoidal PM/FM with a sinusoidally varying index. The Thouless pump's quantized winding is a property of slow adiabatic cycles, i.e. integer phase-slip counting, and that is already how a phase accumulator wraps. The verdict is FAIL against the "not a combination or renaming" bar.

### Cited Findings
- **Ring spectrum (numerical check).** I diagonalized an 8-site ring with hopping -J*exp(i*2*pi*Phi/N), J=1 and Phi=0.3. The eigenvalues matched -2J cos(2*pi*(k+Phi)/N) to 1.8e-15. This is the textbook result that flux equals a twisted boundary condition shifting the Bloch momenta k -> k+Phi. Its consequences:
  - Any observable <psi(t)|O|psi(t)> is a sum of cosines at the differences of these eigenvalues, with flux-dependent amplitudes, i.e. additive synthesis.
  - Phi -> Phi+1 is a spectral-flow relabelling k -> k+1, so at most the lowest state changes identity at Phi = 1/2.
- **Free-walk amplitudes are Bessel functions.** On the infinite line, the CTQW amplitude is i^(n) J_n(2t) (times a global phase). On a finite cycle it is a wrapped sum of such terms over n mod N — [Quantum Walks lecture notes, arXiv 1207.7283](https://arxiv.org/pdf/1207.7283); [Mulken and Blumen, quant-ph/0502004](https://www.arxiv.org/pdf/quant-ph/0502004); [quant-ph/0402062](https://arxiv.org/pdf/quant-ph/0402062); [Dukes, cycle amplitudes, arXiv 1506.03086](https://arxiv.org/abs/1506.03086). Bessel J_n is exactly the FM sideband function, and the walk realizes the Jacobi–Anger expansion of exp(i*2t*cos k).
- **Bloch oscillation equals FM sidebands (numerical check).** I evolved a 201-site tight-binding chain with linear potential F*n (J=1, F=0.37, t=5.3) from a single site. |psi_n(t)| matched |J_n((4J/F) sin(Ft/2))| to 1.3e-15, and the eigenvalue spacing was exactly F (the Wannier–Stark ladder). By Jacobi–Anger, the lattice Fourier transform of the state is exp(i z(t) sin k) with z(t) = (4J/F) sin(Ft/2). That is a phase-modulated signal whose modulation index is itself a sinusoid: nested PM.
- **Flux in a feedback ring is known audio DSP.** A frequency shifter (SSB/Hilbert) inside a delay feedback loop is the audio analogue of a twisted boundary condition. It produces resonances at (k+Phi)/N (an inharmonic, shifted comb) and barberpole motion:
  - DAFx-15 barberpole phasing/flanging via SSB — [DAFx-15 paper](https://www.ntnu.edu/documents/1001201110/1266017954/DAFx-15_submission_67.pdf/f548fe7c-61f9-432a-9aff-91296de2bc3c)
  - SonicCharge Echobode has the shifter inside the delay feedback loop — [Sound On Sound](https://www.soundonsound.com/node/4912586)
  - Patent US4399326 pairs a frequency shifter with an allpass for moving comb effects — [Google Patents US4399326](https://patents.google.com/patent/US4399326)
  - The tight-binding ring differs only in dispersion: a cosine band rather than the linear dispersion of a delay line.

### Inferences
- **Flux-threaded ring.** The output is additive/modal synthesis with partial frequencies f_k(Phi) = (2J/2*pi) |cos(2*pi*(k+Phi)/N)| (difference frequencies for intensity observables). Sweeping Phi makes every partial slide along a cosine band, and partials pass through zero frequency at k+Phi = N/4 (mod N/2). That is "per-partial thru-zero FM", but it is mechanically a bank of sinusoids, each with its own frequency trajectory: additive synthesis plus a parameter map. The Phi = 1/2 "ground-state swap" is a level crossing between two partials, i.e. a relabelling, not a new singularity in any partial's phase. It fails the bar.
- **Quantum walk observable.** Bessel-weighted sums of exponentials are the same algebra FM already uses, with time t taking the role of the modulation index. This is renamed FM (Bessel sidebands). Expect reviewers to call it "FM with a time-ramping index" or "Bessel-function oscillator", and expect it to fail the bar.
- **Bloch oscillation / Wannier–Stark.** This is exactly PM with a sinusoidally modulated index on a harmonic ladder, so it fails. The intuition "Bloch oscillation equals a frequency sweep with wrap, i.e. a sawtooth FM" in the brief is right in quasimomentum space (k(t) = k0 + Ft wraps through the Brillouin zone, which is a phase accumulator). In site or observable space it is the Bessel/PM structure above.
- **Thouless pump / winding number.** The quantized transported charge per cycle is the winding of a phase over a closed loop in parameter space. An audio phase accumulator already counts integer cycles, and earlier project work rejected geometric/Berry phase (per project memory, not re-verified here). No new mechanism. It fails.
- **What would not reduce.** The only non-reducible content would come from non-adiabatic interaction effects, e.g. many-body interacting rings (Bose–Hubbard, flux quantization with interactions) or nonlinear Schrodinger (Gross–Pitaevskii) rings with phase slips. Nonlinear PDE synthesis is itself an existing category (physical modeling, nonlinear waveguides), so even this is at best a new physical model, not a new math primitive. This is my judgment and was not searched.

### Gaps
- I found no published closed form for finite-cycle CTQW with time-varying flux in the audio literature, and no statement in the physics literature that frames it as FM. The equivalence above is my derivation, checked numerically. It is solid as math but has no citation.
- The physics behaviour of a time-dependent Phi(t) during fast (non-adiabatic) threading, i.e. Landau–Zener transitions between ring levels near Phi = 1/2, was not explored numerically. It adds amplitude transfer between partials at crossings. That is still a sum of sinusoids with time-varying amplitudes (additive with crossfades).

## Q3. Other physics mechanisms where a frequency-like quantity passes a singular point not reducible to omega = 0, and whether any has been used in audio

### Takeaway
Search found no audio-synthesis use of conical intersections / Dirac points, exceptional points, Landau–Zener crossings, Kibble–Zurek, the quantum Zeno effect or Feshbach resonance. The sonification literature touches only Rabi oscillations, decoherence and Schrodinger dynamics. On reducibility, the reasoning in the Inferences below suggests most of these collapse into known primitives: two-level beating, AM/FM, phase-accumulator wraps or envelopes. The one mathematically distinctive singularity type is the exceptional point (a non-Hermitian Jordan-block degeneracy), and it is the strongest physics lead.

### Cited Findings
- **Landau–Zener / avoided crossings:** no audio-synthesis use found (search summary). Background physics: LZSM tunnelling in driven two-level systems — [arXiv 2203.16348](https://arxiv.org/pdf/2203.16348v1)
- **Exceptional points (EPs):** EP_n is an n-dimensional Jordan block with n degenerate eigenvalues and one eigenvector, possible only in non-Hermitian systems.
  - EPs have been realized in acoustic resonators and metamaterials, with near-EP behaviour claimed to give "complete manipulation of sound" in amplitude-phase modulation space — [arXiv 1605.04765](https://arxiv.org/pdf/1605.04765); [arXiv 2305.02370](https://arxiv.org/pdf/2305.02370); [EPs with three resonators, arXiv 1804.03041](https://arxiv.org/pdf/1804.03041)
  - There are EP oscillator circuits (LC plus gyrator, PT symmetry in a lone oscillator) — [arXiv 2109.03846](https://arxiv.org/pdf/2109.03846.pdf); [arXiv 2108.04804](https://www.arxiv.org/abs/2108.04804)
  - Non-Hermitian acoustic crystals (2025–2026) — [arXiv 2508.19255](https://arxiv.org/pdf/2508.19255); [arXiv 2607.01472](https://arxiv.org/pdf/2607.01472)
  - Search found no synthesizer use.
- **Quantum Zeno, Kibble–Zurek, Dirac points / conical intersections:** no sonification or synthesis found by a targeted search. The nearest work is decoherence sonification ([arXiv 2412.17045](https://arxiv.org/html/2412.17045v1)) and Rabi sonification ([arXiv 2311.13313](https://arxiv.org/abs/2311.13313)).
- **Feshbach resonance:** not searched separately. No hits appeared in the general quantum-sonification results.

### Inferences
Each mechanism is judged against the bar below. This is my analysis, without sources beyond the physics definitions cited above.
- **Dirac point / conical intersection (Berry monopole).** Two eigenfrequencies omega_±(p) = ±|p| meet in a cone. Encircling it gives a pi Berry phase, which repeats the geometric-phase candidate already rejected in memory. Passing through it is a level crossing (two partials meeting), so it is additive with a sign-symmetric frequency pair and fails. Thru-zero FM itself is already the 1D Dirac cone: the instantaneous frequency omega passes through 0 and the phasor reverses direction.
- **Landau–Zener.** The output is two partials with an avoided gap. Sweep rate controls the amplitude transfer P = exp(-2*pi*delta^2/(hbar*v)), so the result is additive with a rate-dependent crossfade. The sweep-rate dependence is interesting as a control law, not as a primitive. It fails as "new math".
- **Exceptional point.** At an EP the two eigenfrequencies coalesce and the eigenvectors coalesce too. The eigenvalue splitting goes as sqrt(epsilon), a square-root branch point, and encircling the EP swaps the two eigenvalues: monodromy of order 2, so it takes two loops to return. At the EP itself the response is t*exp(i*omega*t) (secular growth), which is not a sum of sinusoids. Thru-zero FM drives omega through 0, which is a simple pole/sign event of a single phasor. An EP-based oscillator would instead drive a pair of oscillators through a square-root branch point, where they merge into a Jordan block and re-emerge with swapped identity. That is mathematically distinct from additive (Hermitian) structure.
  - Risks against the bar:
    - A two-mode EP output reduces to a sum of two damped/growing exponentials plus the polynomial-times-exponential term at the EP. Critically damped resonators (a filter pole pair at the critical-damping point) are a known DSP object, and the 2-pole resonator passing through critical damping is an EP of the 2x2 companion matrix. Any audio implementation would likely be recognized as a "resonant filter whose poles collide on the real axis".
    - On that view it is also reducible: a familiar filter-pole trajectory.
  - Its order-2 monodromy (swap after one loop) is the same structure as a sqrt(z) Riemann surface.
  - Net: physics-novel in audio, but probably fails the strict bar.
- **Kibble–Zurek.** A scaling law for defect density after a quench through a critical point. It describes statistics, not a waveform primitive, so it is not applicable.
- **Quantum Zeno.** Frequent measurement freezes evolution, which in signal terms means the evolution rate goes toward 0 as the measurement rate rises: a nonlinear rate control (time-warp). The effect is reducible to phase-rate modulation.
- **Feshbach resonance.** The scattering length diverges as 1/(B - B0) and changes sign. That is a pole in a control-to-parameter map (the effective coupling goes through infinity and flips sign). As a primitive, it is a tan/1/x waveshaper on the modulation input, so it is reducible.
- **Overall.** Every mechanism examined reduces to (i) sums of sinusoids, (ii) Bessel/PM structure, (iii) phase-accumulator winding, or (iv) known filter-pole trajectories. Under the user's bar, none clears it. The EP is the least reducible because of the Jordan-block term and the branch-point monodromy, but it maps onto the critically damped resonator, which is known.

### Gaps
- I did not search the audio-DSP literature for "pole collision", "critically damped oscillator modulation" or "Jordan block oscillator" to check whether an EP-driven audio oscillator has been published. Recommended as the next prior-art query if the EP lead is pursued.
- Feshbach, Kibble–Zurek and Zeno were checked only via a combined search, with no dedicated queries.
- None of the reducibility verdicts in Q3 has been tested numerically. Only the ring and Bloch identities in Q2 were verified.
