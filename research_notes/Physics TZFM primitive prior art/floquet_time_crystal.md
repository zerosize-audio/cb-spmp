# Floquet quasi-energy / discrete-time-crystal oscillator as a TZFM primitive: prior art

Candidate under test: a periodically driven (Floquet) system whose sounding frequency is a quasi-energy ε, defined only modulo the drive frequency Ω (a "Brillouin zone" in frequency). Sweeping a parameter so ε crosses the zone edge or zero gives "frequency folding" in place of thru-zero. Period-doubled (time-crystal) responses lock at Ω/2 and stay rigid under perturbation.

Overall verdict (adversarial): **fails the novelty bar.** I found no audio product or paper that names a "Floquet quasi-energy oscillator", but the math collapses to known primitives: a Floquet solution is a carrier at ε that is AM/PM-modulated by a waveform with the drive's period (the FM/PM sideband lattice ε + kΩ). "Zone folding" is the same modular ambiguity as sampling aliasing and FM carrier reflection. The period-doubled lock is the first Mathieu instability tongue, that is parametric subharmonic generation plus injection locking. All of these have audio precedents. Floquet analysis has already been used in a synthesis-model paper to predict the audible modulation frequency, as the imaginary part of the Floquet exponent.

## Q1. Audio/music/synthesis use of Floquet theory, quasi-energy, time crystals, parametric resonance, Mathieu/Hill, period doubling, and subharmonic generators

### Takeaway
I found no product or paper that uses a "Floquet quasi-energy oscillator" or a "time-crystal oscillator" as a synthesis primitive. But there is direct prior art for every ingredient:
- Floquet exponents used to predict the modulation frequency of synthesized flute sounds (SMC 2013).
- Feedback AM analysed as a periodically linear time-varying (PLTV) filter, the discrete-time Floquet setting.
- String tension modulation treated as Rayleigh parametric oscillation.
- Period doubling documented in instruments and voice.
- Integer-ratio subharmonic dividers: Mixtur-Trautonium, Subharchord, Doepfer A-113, Moog Subharmonicon.

### Cited Findings
- **Floquet analysis in a synthesis model.** Terrien, Vergez, de la Cuadra and Fabre (SMC 2013, arXiv 1402.3143) ran time-domain synthesis of the jet-drive flute model and used Floquet multipliers to find bifurcations. Quasiperiodic "sonido rajado" beating appears when two complex-conjugate multipliers leave the unit circle. They state that "the imaginary part of the Floquet exponent corresponds to the modulation pulsation ω_mod". The prediction was 26.4 Hz against 26.3 Hz in the simulated sound — [arXiv:1402.3143](https://arxiv.org/pdf/1402.3143). This is the quasi-energy (Floquet exponent mod 2π/T) used as an audible modulation frequency.
- **Feedback AM (FBAM) as a PLTV filter.** Kleimola, Lazzarini, Välimäki and Timoney, "Feedback Amplitude Modulation Synthesis" (EURASIP J. Adv. Signal Process., 2011), treat FBAM as a periodically linear time-varying digital filter and analyse its stability, aliasing and scaling — [Maynooth MURAL](https://mural.maynoothuniversity.ie/4193), [PDF](https://mural.maynoothuniversity.ie/4193/1/VL_feedback.pdf). A PLTV recursion is exactly the discrete-time Floquet/Hill setting (a periodic-coefficient linear recurrence).
- **Second-order FBAM.** The second-order form adds pole-angle modulation and FM variants (ICMC 2011) — [MURAL 4118](https://mural.maynoothuniversity.ie/4118/1/aspects-of-second-order-feedback-am-synthesis.pdf). A periodically modulated pole angle is a discrete Hill/Mathieu-type oscillator.
- **Earlier feedback-AM work.** "Five Variations on a Feedback Theme" (DAFx 2009) covers feedback AM with extra delays, waveshaping and heterodyning — [DAFx archive](https://dafx.de/paper-archive/details/JjMp0XSoL1n5zKEXVQwfbQ).
- **Tension modulation as parametric oscillation.** Politzer analyses banjo break-angle tension modulation as Rayleigh's parametric oscillation, producing sum and difference frequencies of modes. He notes it behaves like true FM only when the modulation rate is much lower than the fundamental — [arXiv 2001.05598](https://ar5iv.arxiv.org/html/2001.05598).
- **Tension modulation in string synthesis.** Tension-modulated (time-varying-parameter) string synthesis exists in digital waveguides (the kantele model) and in finite-difference schemes (Avanzini and Rocchesso, JASA) — [core.ac.uk](https://core.ac.uk/download/80700836.pdf), [UNIMI](https://air.unimi.it/retrieve/dfa8b99e-b482-748b-e053-3a05fe0a3a96/avanzini_jasa12.pdf).
- **Period doubling in instruments.** Gibiat and Castellengo (Acta Acustica, 2000) report period doubling in wind instruments and voice — [LAM PDF](https://www.lam.jussieu.fr/Membres/Castellengo/publications/2000a-Period-doubling_ActaAcustica.pdf). Gibiat's earlier IOA paper also covers period doubling and tripling in musical sounds — [IOA PDF](https://www.ioa.org.uk/system/files/publications/V%20GIBIAT%20CHAOS%20IN%20MUSICAL%20SOUNDS.pdf).
- **Period doubling in birdsong.** It is described as "an abrupt change to half its previous value" of the uttered frequency — [PMC3487382](https://pmc.ncbi.nlm.nih.gov/articles/PMC3487382).
- **Limit-cycle oscillators for synthesis (DAFx 2025).** One paper proposes antialiased, amplitude-normalized limit-cycle oscillators for synthesis and notes that parameters jointly change the period, amplitude and harmonics — [DAFx25 paper 68](https://dafx25.dii.univpm.it/wp-content/uploads/2025/09/DAFx25_paper_68.pdf). Unverified beyond the search snippet.
- **Subharmonic dividers in instruments.** The Mixtur-Trautonium generated subharmonics with four frequency dividers, each with a 16-step ratio switch — [Doepfer Trautonium page](https://doepfer.de/traut/traut_e.htm). The Doepfer A-113 divides by integers 1 to 24 — [Doepfer A-113](https://doepfer.de/a113.htm). The Subharchord is another example — [Wikipedia](https://wikipedia.com/wiki/Subharchord). The Moog Subharmonicon has 2 VCOs and 4 subharmonic generators tuned by integer ratios — [CDM](https://cdm.link/moog-subharmonicon-first-look-plus-interview/). (I did not open the manual pages; [ManualMachine](https://manualmachine.com/moog/subharmonicon/2501966-user-manual).)
- **GitHub.** I found no Mathieu/Floquet synth plugin. Nearest are math or physics oscillators: CHAOS_OSC (double pendulum at audio rate), QSynth2 (Schrödinger sonification), and a limit-cycle oscillator write-up — [CHAOS_OSC](https://github.com/Flux-Audio/chaos_osc), [qsynthi2](https://github.com/arth3mis/qsynthi2), [Stable limit cycles](https://wolframw.github.io/stable-limit-cycles).
- **Physics background.** A parametric oscillator driven near twice its natural frequency phase-locks and grows exponentially until nonlinear detuning limits it — [Wikipedia: Parametric oscillator](https://wikipedia.com/wiki/Parametric_resonance).

### Inferences
- The closest prior art to the "quasi-energy is the sounding/modulation frequency" claim is Terrien et al. (2013). There, Im(Floquet exponent), which is the quasi-energy, is literally the audible modulation frequency of a synthesized tone. So "use the quasi-energy as a frequency" is already in the synthesis literature as an analysis tool, though not as a designed oscillator.
- FBAM, and especially second-order FBAM with pole-angle modulation, is already a discrete-time Hill-equation oscillator deployed for synthesis. A "Floquet oscillator" built as a periodically modulated resonator would be a variant of it.

### Gaps
- I did not search KVR forums, Google Patents (for "Floquet"/"Mathieu" with "synthesizer"), or the full ICMC/CMJ/JAES indices exhaustively. Absence of a named "Floquet oscillator" is not proof that none exists.
- I did not confirm whether the 2011 FBAM papers explicitly mention Floquet or Mathieu by name.
- I did not open the Subharmonicon manual divider pages.

## Q2. Does "quasi-energy folding" collapse to aliasing, heterodyning, or phase modulation by the drive?

### Takeaway
Yes, it collapses to all three, depending on the reading. By Floquet's theorem the response is x(t) = e^{iεt}·P(t) with P being Ω-periodic. Its spectrum is the lattice {ε + kΩ} with weights set by P. That is a carrier at ε AM/PM-modulated by a drive-periodic waveform, which is the FM/PM sideband structure. Shifting ε by Ω only relabels which sideband is called the carrier, so "folding" at the zone edge changes nothing audible by itself. The mod-Ω ambiguity is the same Brillouin/Nyquist-zone ambiguity as aliasing.

### Cited Findings
- **Quasi-energy definition.** Quasi-energy is the eigenvalue of the Floquet operator. Floquet states are a phase factor times a periodic mode, and quasi-energies are defined only up to integer multiples of the drive frequency, which gives equally spaced sidebands. Source: search-result summary of Floquet literature, e.g. [Floquet–Bloch analysis with time-periodic coefficients, arXiv 2410.10297](https://arxiv.org/html/2410.10297v2). Unverified in full text, but this is standard textbook content.
- **Floquet multiplier and exponent.** The multiplier μ = e^{γT}, so γ = (1/T) ln μ. The imaginary part is defined only mod 2π/T because of the complex log branch — [Terrien et al., eq. 12](https://arxiv.org/pdf/1402.3143).
- **Tension modulation and FM.** Tension modulation produces sum and difference (heterodyne) frequencies, and it is FM-like only when slow — [Politzer](https://ar5iv.arxiv.org/html/2001.05598).
- **FBAM aliasing.** FBAM (a PLTV system) has its own aliasing analysis because of its sideband lattice — [Kleimola et al. 2011](https://mural.maynoothuniversity.ie/4193).

### Inferences
- **Equivalence to PM/FM.** x(t) = e^{iεt}P(t) with periodic P = A(t)e^{iφ(t)} is exactly an AM+PM carrier at ε with modulator frequency Ω. The spectrum is the Chowning c:m lattice with c = ε and m = Ω. Classic FM already has "reflected" or "folded" sidebands: negative frequencies reflect through zero, and when c/m is changed the lattice {c + km} is invariant under c → c + m. So "quasi-energy crosses the zone edge" is in substance the known FM fact that c and c + m give the same sideband set with redistributed Bessel weights. (Chowning 1973, JAES; I did not re-fetch it in this session.)
- **Equivalence to aliasing.** Sampling is a Floquet problem with a delta-comb "drive" at f_s. Quasi-frequency mod Ω is identical in structure to frequency mod f_s, and the zone edge Ω/2 plays the role of Nyquist. "Folding instead of thru-zero" is therefore known spectral folding/aliasing, deliberately used in "aliasing"/"bitcrush"/"foldover" effects.
- **Heterodyning.** Each Floquet harmonic is a heterodyne of ε with kΩ, which is ring modulation by the drive's harmonic series.
- **The one non-trivial feature is the band gap.** At ε = 0 or Ω/2 (the zone centre or edge), a linear Hill/Mathieu system opens a gap: ε becomes complex inside the instability tongue (Ince–Strutt diagram). The pitch does not "fold" smoothly. It locks to 0 or Ω/2 while the amplitude grows or decays exponentially. With a saturating nonlinearity this becomes frequency locking inside an Arnold tongue, which is injection locking or soft-sync behaviour long known in analog oscillators. So the only genuinely "Floquet" behaviour at the zone edge reduces to parametric resonance plus injection locking.

### Gaps
- I found no audio paper that explicitly states "Floquet quasi-energy ≡ FM carrier mod modulator". The equivalence above is my derivation from Floquet's theorem, not a cited audio source.
- Chowning (1973) was not fetched in this session; its reflected-sideband discussion is cited from general knowledge.

## Q3. Physics: classical time crystals / period doubling in parametric oscillators. Any sonification?

### Takeaway
Classical discrete time crystals are parametrically driven, coupled, damped oscillators that respond at a multiple of the drive period (Yao, Nayak, Balents and Zaletel, Nature Physics 2020; Heugel et al., PRL 2019). The ETH realization used coupled strings. Their "rigidity" is the many-body robustness of a period-doubled (Ω/2) parametric response. For a single synth voice, that is a subharmonic parametric oscillator plus locking. I found no sonification of time crystals and no musical use. The nearest items are an acoustically levitated time crystal (40 kHz standing wave) and crystal-structure sonification.

### Cited Findings
- **Yao, Nayak, Balents, Zaletel.** "Classical discrete time crystals", Nature Physics 16, 438–447 (2020), DOI 10.1038/s41567-019-0782-3 — [Nature](https://www.nature.com/articles/s41567-019-0782-3), [arXiv 1801.02628](https://arxiv.org/pdf/1801.02628).
  - The model is coupled pendula, parametrically driven at ω_D, with ferromagnetic coupling.
  - It shows an "activated" classical DTC whose time-translation breaking survives exponentially long at finite temperature.
  - Infinitely long-lived classical DTCs are conjectured, not proven — [Microsoft Research summary](https://www.microsoft.com/en-us/research/?p=721537), [Physics World](https://physicsworld.com/?p=85927).
  - Physics World quotes Zaletel that 1980s experiments showed "what looks to the eye like period doubling".
- **Heugel, Oscity, Eichler, Zilberberg, Chitra.** "Classical Many-Body Time Crystals", PRL 123, 124301 (2019).
  - The paper treats networks of coupled classical parametric resonators with bifurcation theory and gives conditions for many-body time-translation symmetry breaking.
  - The experiment used two coupled mechanical string resonators — [arXiv 1903.02311](https://ar5iv.labs.arxiv.org/html/1903.02311), [EurekAlert](https://www.eurekalert.org/news-releases/733175).
  - Follow-up on noise: Heugel et al., SciPost Phys. Core 6, 053 (2023) — [SciPost](https://scipost.org/SciPostPhysCore.6.3.053/pdf).
- **Acoustically levitated time crystal (NYU).** Polystyrene beads levitated in a 40 kHz acoustic standing wave form a classical time crystal via nonreciprocal wave-mediated interactions. This is a physical sound-driven system, not a synthesis method — [Yahoo/ScienceAlert coverage](https://www.yahoo.com/news/articles/time-crystal-made-lab-using-120020420.html), [EurekAlert image](https://www.eurekalert.org/multimedia/1114280). Unverified primary paper ID.
- **Crystal-structure sonification.** "SingingMaterials" (arXiv 2026) sonifies crystal structure and phonon data, not time crystals — [arXiv 2603.29037](https://arxiv.org/pdf/2603.29037). Snippet only.
- **Electrical Floquet subharmonics.** Subharmonic oscillations in Floquet circuits are studied in electronics — [arXiv 2406.18769](https://arxiv.org/pdf/2406.18769). Snippet only, not audio.

### Inferences
- The DTC's defining observable, a robust Ω/2 response, is the same signal a divide-by-2 subharmonic generator (Trautonium, A-113, Subharmonicon, octave dividers) or a parametrically pumped string (Melde's experiment) produces.
- The "rigidity" is phase locking. It is protected by Z2 symmetry (the two period-doubled phases 0 and π). In a single synth voice, that robustness has no audible advantage over a flip-flop divider, which is perfectly rigid by construction.
- The many-body aspects (coupled chains, activated lifetimes, noise-induced phase slips between the two Z2 states) could give audible random phase flips of the subharmonic. But that is a noisy bistable divider. It is a combination of known parts (divider + noise-driven bistability/telegraph process), not new math.

### Gaps
- No sonification of the Yao et al. or Heugel et al. systems was found. A targeted search of NIME and ICAD proceedings was not done.
- The primary NYU paper citation (journal and DOI) was not verified.

## Overall adversarial assessment (for the report writer)
- **"Response frequency = quasi-energy"**: this is a carrier with drive-periodic AM/PM, i.e. FM/PM sideband lattice ε + kΩ. Already used analytically in synthesis by Terrien et al. 2013.
- **"Folding at the zone edge instead of thru-zero"**: modular ambiguity identical to aliasing (sampling = delta-drive Floquet) and to FM carrier/sideband reflection. Audibly, folding happens only via a band gap. That is parametric-resonance locking, which has known synth analogues: soft sync, injection locking, FBAM pole modulation.
- **"Period-doubled, rigid time-crystal lock at Ω/2"**: a subharmonic divider or parametric oscillator (Melde 1859/Rayleigh; Trautonium 1930s–50s; Subharmonicon 2020).
- **Conclusion: it is a renaming or combination of known primitives and fails the user's bar.** A conceivable residue is a multi-mode coupled Floquet network with Z2 phase slips. That is still a combination: coupled parametric oscillators + dividers + noise.
