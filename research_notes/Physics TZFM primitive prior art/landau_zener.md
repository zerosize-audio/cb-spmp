# Landau–Zener / two-level-system dynamics as a TZFM oscillator primitive: prior art

Scope: whether Landau–Zener (LZ) avoided crossings, Rabi oscillation, Bloch-sphere dynamics, or Landau–Zener–Stückelberg (LZS) interferometry has been used as an audio oscillator/FM primitive, and whether the proposed "two coupled modes whose detuning Δ(t) is swept through zero at audio rate" is new under the strict bar: not a combination or renaming of known primitives. Searched 2026-12-21 (about 15 tool calls: web search, arXiv, ar5iv, the Yale chapter PDF). The DAFx/ICMC archives and Google Patents were only searched through general web search, not crawled.

## Q1. Has any audio, music or synthesis work used LZ, avoided crossings, Rabi oscillation, LZS or Bloch-sphere dynamics as a signal generator? What do these works actually compute?

### Takeaway
Quantum-music work exists (Q1Synth, Quantum Sound at Yale, Yamada et al. Rabi sonification, QSynth/QSynthi Schrödinger synths). All of it is parameter mapping or sonification of states and measurements. None of it is an audio-rate two-level oscillator, and none mentions Landau–Zener, avoided crossings or Stückelberg interference. I found no audio use of LZ or LZS. That absence is a gap in what I found, not proof that none exists.

### Cited Findings
- Q1Synth (Miranda, Thomas, Itaboraí, *Applied Sciences* 13(4):2386, Feb 2023) makes sound from the state vector of one qubit shown as a Bloch sphere. The performer rotates the sphere, and the sound is made with standard FM, subtractive and granular synthesis. Measurements are sent to a cloud quantum computer and also turned into sound. The Bloch state is a control source for ordinary FM, not an oscillator. — [MDPI](https://www.mdpi.com/2076-3417/13/4/2386); [Plymouth research portal](https://researchportal.plymouth.ac.uk/en/publications/q1synth-a-quantum-computer-musical-instrument/)
- "Superconducting Qubits as Musical Synthesizers for Live Performance" (Topel, Serniak, Burkhart, Carle; Yale Quantum Institute, 2019 performance; chapter in Miranda (ed.), *Quantum Computer Music*): measured data from the experiments was "down-sampled to audio rate, and then utilized to control oscillator parameters selected by the user". The "2-State" and "4-State" synths pick one of several standard oscillators (sine, saw, square, noise) according to the assigned qubit state. That is a state-selected oscillator bank, not two-level dynamics. The text has no LZ, avoided-crossing or Stückelberg content; I grepped the extracted PDF text. — [arXiv:2203.07879](https://arxiv.org/pdf/2203.07879)
- Yamada, Piñol, Grandi, Zakrzewski, Lewenstein, "Towards the Intuitive Understanding of Quantum World: Sonification of Rabi Oscillations, Wigner functions, and Quantum Simulators" (arXiv 2311.13313, v2 March 2024). This is parameter mapping. Random spontaneous-emission times of a driven two-level atom trigger changes of harmonic groups; the Rabi fundamental stays fixed. It does not mention Landau–Zener, avoided crossings or adiabatic passage. — [arXiv html](https://arxiv.org/html/2311.13313v2)
- Freye & Müller, "Creating a Synthesizer from Schrödinger's Equation" (arXiv 2402.01773, 2024): a plugin that simulates a time-evolving quantum state "as a sound wave", with tunnelling among the effects. A 2D follow-up (QSynth2) was accepted at ICAD 2025. Neither abstract nor README says anything about two-level, LZ or crossing dynamics. — [arXiv](https://arxiv.org/abs/2402.01773v1); [GitHub qsynthi2](https://github.com/arth3mis/qsynthi2)
- A web search for "Landau-Zener" together with audio, music, synthesizer or sonification returned only physics papers. The one acoustic hit, "Landau-Zener Transition in Topological Acoustic Pumping", uses the LZ model to predict a pumped acoustic system's final boundary state, not to make sound. — [arXiv 2008.00833](https://arxiv.org/pdf/2008.00833)

### Inferences
- In quantum-music work, Bloch and two-level physics enters as a controller or state selector, mapped by hand onto conventional synthesis. Using the coupled-mode amplitude itself as the audio signal does not appear in these works.
- Because none of these works evolves a two-level system at audio rate, a priority or novelty claim about the domain transfer ("LZ in audio") is probably defensible. Q2 and Q3 show that the bar fails on mathematical substance, not on usage.

### Gaps
- I could not read the full QSynthi/QSynth papers (ICAD 2023/2025) to check how the wavefunction is turned into audio. Unverified, but it looks like spatial-wavefunction or wavetable synthesis, not a two-level system.
- I did not crawl the IBM/Qiskit sound demos, the Miranda-edited *Quantum Computer Music* book (Springer 2022) chapter by chapter, or the ICMC proceedings. Some chapter could treat adiabatic sweeps; unverified.

## Q2. Classical analogues: is LZ in coupled classical oscillators established, and are coupled-oscillator synthesis models (coupled strings, modal coupling) already effectively LZ?

### Takeaway
The classical LZ and Stückelberg physics is thoroughly established. There are classical coupled-oscillator models of Rabi, Ramsey and Hahn echo, and nanomechanical experiments show LZ transition probabilities and Stückelberg fringes identical to the quantum ones. Audio already has linear coupled modal resonators (coupled piano strings, coupled resonant filters, mode-coupling models). The proposal amounts to that known structure with one modal frequency swept fast through the other.

### Cited Findings
- Novotny, "Strong coupling, energy splitting, and level crossings: A classical perspective", *Am. J. Phys.* 78(11):1199–1202 (2010), doi:10.1119/1.3471177. Two coupled mechanical oscillators reproduce level splitting and anticrossing. Abstract and text not read, so content is from secondary descriptions. — [Wikipedia: Level repulsion (reference list)](https://en.wikipedia.org/wiki/Level_repulsion)
- Frimmer & Novotny, "The Classical Bloch Equations" (arXiv 1410.0710; *Am. J. Phys.* 2014): Rabi oscillations, Ramsey fringes and Hahn echoes "can be derived classically by use of a simple coupled harmonic oscillator model." The Bloch-sphere picture is therefore just a description of two coupled classical oscillators. — [arXiv](https://arxiv.org/abs/1410.0710)
- Faust et al., *Phys. Rev. Lett.* 109, 037205 (2012), "Non-adiabatic dynamics of two strongly coupled nanomechanical resonator modes". Two flexural modes of one SiN beam are swept through their anticrossing, mapping diabatic-to-adiabatic transfer against sweep rate. "The transition probabilities are identical in the quantum and classical case." — [arXiv 1201.4083](https://arxiv.org/pdf/1201.4083); [LMU PDF](https://www.nano.physik.uni-muenchen.de/kotthaus/_assets/pdf/2012/12-04_Faust_PRL.pdf)
- Seitner et al. (2016), "Classical Stückelberg interferometry of a nanomechanical two-mode system": a double passage through the avoided crossing gives Stückelberg fringes that depend on transit time and splitting, and the classical return probability formally coincides with the quantum case. — [arXiv 1602.01034](https://arxiv.org/abs/1602.01034v1); [ar5iv](https://ar5iv.arxiv.org/html/1602.01034)
- Older classical precedent: a 1977 Caltech thesis on two weakly coupled resonators describes switching energy from resonator a to b "through the process of 'adiabatic tuning'". A later nanostring network study says fast sweeps are diabatic, with no transfer. — [Caltech thesis (Yen 1977)](https://thesis.caltech.edu/8571/01/Yen%201977.pdf); [arXiv 1612.07511](https://arxiv.org/pdf/1612.07511)
- Avoided crossings with modes "exchanging natures" are textbook material in coupled-oscillator models, for example acoustic bubbles (Ida) and stellar mixed modes. — [arXiv physics/0506080](https://arxiv.org/pdf/physics/0506080); [arXiv 1109.1191](https://arxiv.org/pdf/1109.1191)
- Audio coupled-mode synthesis already exists:
  - Weinreich (1977) coupled piano strings. Slightly mistuned unison strings coupled through the bridge give beating and two-stage decay, and plain summing of detuned strings does not. — [JOS, Coupled Strings](https://ccrma.stanford.edu/%7Ejos/pasp05/Coupled_Strings_I.html); [JOS, Coupled Piano Strings](https://ccrma.stanford.edu/~jos/CoupledStrings/Coupled_Piano_Strings.html)
  - A multi-string waveguide patent with a coupling filter and tuning filters. — [US 5,777,255](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/5777255)
  - Bank et al., resonator-bank modelling of beating and two-stage decay. — [typeset.io](https://typeset.io/pdf/accurate-and-efficient-modeling-of-beating-and-two-stage-1xcli5evy4.pdf)
  - Coupled resonant filters with an explicit coupling matrix (DAFx 2023). — [DAFx23 paper 42](https://www.dafx.de/paper-archive/2023/DAFx23_paper_42.pdf)
  - A controllable mode-coupling model for modal synthesis (EURASIP JASMP 2024). — [Springer](https://link.springer.com/article/10.1186/s13636-024-00358-2)
  - Smyth & Hsu (SMC 2019): a self-coupled mass-spring with time-varying frequency and coupling, explicitly related to loopback FM. This comes from a search snippet; the PDF host was down. — [SMC2019 P3_07](https://www.smc2019.uma.es/articles/P3/P3_07_SMC2019_paper.pdf)
- Eurorack: the search found no module marketed as resonantly coupled oscillators with mode exchange. The hits were FM chains (ADDAC 105), detuned stacks (Radikal Swarm) and TZFM dual oscillators (Cyclebox). — [Thomann ADDAC 105](https://www.thomannmusic.com/addac_105_4_voice_cluster.htm); [SOS Swarm](https://www.soundonsound.com/reviews/swarm-oscillator-rt-311?amp)

### Inferences
- Coupled-string models are LZ systems at a fixed working point. They sit inside the anticrossing with constant small detuning, and their "beating" is Rabi oscillation at frequency sqrt(Δ² + 4g²). Sweeping Δ(t) through zero turns this into an LZ passage. Sweeping periodically gives LZS. As synthesis primitives, this is coupled modal resonators plus time-varying modal frequency, both known. Pitch-bending one string of a coupled pair would already produce LZ physics, though nobody calls it that.
- This is my derivation, not a cited source. In the slowly-varying-envelope or rotating-wave frame, two coupled modes obey i·ċ1 = g·e^{-iφ(t)}·c2 and i·ċ2 = g·e^{+iφ(t)}·c1, where φ(t) = ∫Δ dt. The coupling is therefore a fixed gain g times a unit phasor whose phase is the integral of the detuning, which is exactly an FM phasor. The "LZ oscillator" is two complex one-pole resonators cross-coupled through an FM phasor. That makes it a combination of FM and coupled resonators, which fails the user's bar.

### Gaps
- I did not find any DAFx or ICMC paper that names "mode veering" or "avoided crossing" in modal synthesis with time-varying parameters. A narrower search of the DAFx archive for "veering" may still turn one up.
- The Novotny 2010 full text was not read.

## Q3. Is "FM where the carrier is one mode of a coupled pair whose detuning passes through zero" published anywhere (DAFx, ICMC, JAES, CMJ, patents)? And is LZS under periodic drive mathematically distinct from FM?

### Takeaway
I found no publication or patent that names this construction. Under a periodic sweep, though, the physics literature already writes LZS dynamics in FM's own terms. The multiphoton resonances sit at ε0 = kω, and the effective coupling is Δ·J_k(A/ω), using the same Bessel coefficients as FM sidebands. The candidate is a renaming of FM plus coupled resonators, not alien math.

### Cited Findings
- Shevchenko, Ashhab & Nori, "Landau–Zener–Stückelberg interferometry", *Phys. Rep.* 492, 1 (2010). For a driving signal of amplitude A and frequency ω:
  - Eq. (52): effective coupling Δ_k = Δ·J_k(A/ω), "where J_k is the Bessel function".
  - Eq. (48): resonance condition ε0 = kω.
  - Eq. (55): the time-averaged upper-level probability is a sum of Lorentzians, ½ Σ_k Δ_k² / [(kω − ε0)² + Δ_k²].
  - Eq. (56): the large-argument Bessel asymptote gives the Stückelberg oscillation cos(A/ω − π(2k+1)/4).
  — [arXiv 0911.1917](https://arxiv.org/abs/0911.1917); [ar5iv full text](https://ar5iv.labs.arxiv.org/html/0911.1917)
- Patent search (web search only, with the terms synthesizer, coupled resonators, detuning swept through zero, energy transfer) returned no audio patent. The hits were RF comb synthesizers and physics papers. — [USPTO OG US 12,218,483](https://patentsgazette.uspto.gov/week05/OG/html/1531-1/US12218483-20250204.html); [Justia class 331/96](https://patents.justia.com/patents-by-us-classification/331/96)
- The single-passage LZ probability P = exp(−2πg²/|dΔ/dt|) and its sweep-rate dependence are confirmed classically by Faust et al. 2012. — [arXiv 1201.4083](https://arxiv.org/pdf/1201.4083)

### Inferences (adversarial verdict)
- **The FM link is exact, not just an analogy.** A sinusoidal sweep Δ(t) = ε0 + A·cos ωt makes the coupling phasor e^{-iφ(t)} = e^{-i(ε0 t + (A/ω) sin ωt)}. Its Jacobi–Anger expansion Σ_k J_k(A/ω)·e^{-i(ε0 − kω)t} is the classic FM spectrum. LZS interferometry is a slow two-mode resonance filter selecting which FM sideband of the detuning phasor lands near zero frequency. The "speed-dependent timbre at the crossing" is the Bessel sideband amplitude J_k(A/ω), the same quantity Chowning FM already exposes through its index. Thru-zero Δ is TZFM of that coupling phasor.
- **Bloch and SU(2) add no new primitive.** The 2×2 evolution is a time-ordered SU(2) rotation, equivalent to coupled linear resonators (Frimmer & Novotny). In DSP it is a linear time-varying 2×2 complex resonator. It is close to the coupled-form or Gordon–Smith oscillator with time-varying coefficients and to modal synthesis with a time-varying coupling matrix.
- **What is genuinely non-trivial musically:**
  - (a) The output is not the FM signal itself but the response of a resonant two-mode system to it. This gives a sharp, sweep-rate-dependent switch between two pitches when one mode is pitch-bent across the other: adiabatic means the energy follows the pitch, diabatic means it stays.
  - (b) The exponential LZ nonlinearity in sweep rate is a fairly distinctive control law.

  These count as a new instrument behaviour or effect, not as new mathematics. Under the user's bar ("not a combination or renaming"), the candidate **fails**: it equals FM phasor plus coupled resonators plus time-varying modal frequency, and its periodic-drive theory is written in FM's Bessel functions.
- Usage novelty is probably defensible: I found no audio work that uses LZ or LZS as an audio-rate oscillator.

### Gaps
- No exhaustive Google Patents or Google Scholar crawl. Mark as unverified the claim that no patent or paper names "Landau–Zener" or "avoided crossing" in a synthesis context.
- The Jacobi–Anger/interaction-picture reduction above is my own derivation. Shevchenko et al. give the Bessel result but I did not locate the explicit phase-factor expression in the portion of their text I read (Appendices C–E not fully read).
