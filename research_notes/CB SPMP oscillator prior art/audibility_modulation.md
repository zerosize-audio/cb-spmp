# Audibility of aliasing and inaccuracy under deep, audio-rate and complex modulation; digital vs analog TZFM

Scope note: research done 2026-12-21 with a budget of about 20 web calls. Peer-reviewed sources are marked **[PR]**. Forum and blog material is marked **[anecdote]**, vendor claims **[vendor]**. Two PDFs (Schimmel 2012; Välimäki, Pekonen and Nam, JASA 2012) were read in full text. For the Lehtonen et al. 2012 JASA study only the abstract and catalogue record were available.

## 1. Perceptual studies of aliasing audibility (Välimäki, Pekonen, Nam, Schimmel, masking thresholds; any study that varies modulation depth)

### Takeaway
The peer-reviewed audibility literature only covers **static, unmodulated classical waveforms**, almost entirely the sawtooth at a fixed pitch. It finds that harmonics mask aliasing strongly, more strongly above the fundamental than below it, and that this masking is what lets "perceptually alias-free" claims hold. I found no peer-reviewed listening test or masking analysis that varies FM depth, or that covers TZFM, hard sync, feedback FM or cross-modulation networks. The "too quiet to hear" argument therefore rests on evidence from a regime (fixed pitch, harmonic spectrum) that deep modulation leaves.

### Cited Findings
- **[PR] Lehtonen, Pekonen and Välimäki, "Audibility of aliasing distortion in sawtooth signals and its implications for oscillator algorithm design," JASA 132(4):2721–2733, 2012.** Listening tests measured how far aliased components above and below the fundamental must be attenuated to become inaudible. Frequency masking governs perception, and "the masking effect is more prominent above the fundamental than below it". The A-weighted noise-to-mask ratio (NMR) is proposed as a quality measure, and design rules for antialiased sawtooth oscillators are derived. The stimuli were sawtooth signals; the abstract mentions no modulated stimuli. The exact dB thresholds were not available to me (abstract only). — [catalogue record / abstract](https://bvbvf1.bib-bvb.de/vufind/PrimoRecord/cdi_proquest_miscellaneous_1222232923); [PubMed 23039464](https://pubmed.ncbi.nlm.nih.gov/23039464/)
- **[PR] Välimäki, Pekonen and Nam, "Perceptually informed synthesis of bandlimited classical waveforms using integrated polynomial interpolation," JASA 2012, DOI 10.1121/1.3651227.** Uses a computational masking model (hearing threshold plus masking by the desired harmonics, with a 10 dB masker downshift and playback assumed at 96 dB SPL). It is not a listening test. Conclusion: the integrated third-order B-spline polyBLEP gives "perceptually aliasing-free sawtooth emulation up to the fundamental frequency of 7.8 kHz at the sample rate of 44.1 kHz". In the NMR analysis, the 2nd-order Lagrange and B-spline polyBLEPs stay below the -10 dB NMR threshold up to about 4 kHz and 5 kHz respectively, the 4th-order Lagrange crosses at about 7.5 kHz, and the 4th-order B-spline stays below at every fundamental evaluated. The paper's motivation: digital subtractive synthesis "requires oscillators that are aliasing-free in a perceptual sense". All stimuli are fixed-frequency sawtooths. — [PDF (KAIST mirror)](https://mac.kaist.ac.kr/pubs/ValimakiPeknenNam-jasa2012.pdf)
- **[PR] Schimmel, "Audible Aliasing Distortion in Digital Audio Synthesis," Radioengineering 21(1):56–62, April 2012.** Applies a simultaneous-masking model (MPEG psychoacoustic model 1 plus a two-slope spreading model) to trivially generated (naive) sawtooth, square and triangle waves with N-fold oversampling. Claim: aliasing "can be masked with harmonic components and thus made inaudible if sufficient oversampling ratio is used". Findings:
  - With both models, no unmasked aliases lie above the fundamental. The audible aliases are those below f0.
  - At 64x oversampling all aliasing components are masked for the tested tone range.
  - The triangle wave's signal-to-aliasing-mask ratio (SAMR) is more than 20 dB better than the sawtooth's.
  - Fundamentals near integer fractions of fs show fewer unmasked aliases.

  Schimmel notes that formal listening tests "need a lot of time and many listeners", which is why he used a model. Again, only static periodic waveforms were studied. — [PDF](https://www.radioeng.cz/fulltexts/2012/12_01_0056_0062.pdf)
- **[PR] Nam, Välimäki, Abel and Smith, IEEE TASLP 18(4), 2010 ("Efficient antialiasing oscillator algorithms using low-order fractional delay filters").** Compared oscillators' aliasing levels with the threshold of hearing and the masking curve. BLIT with a 3rd-order B-spline is "perceptually free of aliasing within practically used fundamental frequencies". The paper also treats PWM, hard sync and super-saw algorithmically, but its perceptual criterion is the static masking curve. — [PDF](https://mac.kaist.ac.kr/pubs/jnam-taslp2010.pdf)
- **[PR] Nam et al., DAFx-09.** Aliasing-suppression methods "still produce audible aliasing noise at high fundamental frequencies". — [PDF](https://mac.kaist.ac.kr/pubs/jnam-dafx09.pdf)

### Inferences
- Every masking-based "inaudible" verdict above depends on two facts: (a) aliases fall near strong harmonic maskers, and (b) the alias pattern is stationary. With deep FM or TZFM the instantaneous frequency sweeps quickly and the spectrum is inharmonic sidebands, so neither fact is guaranteed. The masking results cannot be extrapolated to deep modulation without new evidence.
- The finding that aliases **below f0** are the hardest to mask (Lehtonen et al.; Schimmel) matters directly for TZFM: when the carrier passes through zero, the instantaneous f0 is very low or zero, so almost all fold-back lands in exposed spectral regions with no harmonic masker.
- Strong prior evidence supports the claim that well-designed polyBLEP or BLIT oscillators are perceptually alias-free **for static tones**. A fair statement of the user's motivation is therefore "unproven or untested under modulation", not "disproven".

### Gaps
- I found no listening test, NMR study or masking analysis that varies FM index, sync ratio, feedback amount or cross-modulation depth. This is a genuine gap in the published literature (searches across DAFx, JASA and TASLP turned up none), not just missing access.
- The dB thresholds from Lehtonen et al. 2012 were not retrieved (paywalled). Pekonen's 2014 Aalto dissertation, *Filter-Based Oscillator Algorithms for Virtual Analog Synthesis*, reportedly summarizes them.

## 2. Mechanisms by which modulation makes aliasing or inaccuracy more audible (inharmonic aliases, phase-integration drift, DC and tuning errors, feedback and chaos amplification)

### Takeaway
The mechanisms are well grounded in signal theory and in statements from developers, but the peer-reviewed perceptual evidence for them is thin. The clearest expert statement is from Urs Heckmann (u-he): analog-style FM of non-sine waveforms is "much much more prone to aliasing" than DX-style sine PM, and "oversampling alone doesn't cut it" unless the oscillators are bandlimited before modulation. Research on hard sync and feedback AM confirms that modulation creates new non-bandlimited content that static antialiasing does not cover. For DC, drift and phase accuracy, the evidence is mostly about the analog side (DC offset ruins analog TZFM). For the digital side, mystran notes that limiting instantaneous frequency to fight aliasing introduces phase drift.

### Cited Findings
- **[expert, forum] Urs Heckmann (u-he), KVR "The long DIVA thread", 22 Nov 2011:**
  - When asked why Diva lacks strong analog-style cross-mod, he answered "Aliasing." Minimoog-style oscillator FM is "rather subtle", but Jupiter-strength cross-mod is "No go for plugin land yet without considerable artifacts".
  - He explained that digital FM is usually sine-wave phase modulation, whereas "Analogue FM is actual frequency modulation and carried out with whatever waveform you have", making it "much much more prone to aliasing".
  - In reply to "not even 8x oversampling?": "oversampling alone doesn't cut it". The oscillators must be bandlimited before modulation, or oversampling gives less than an octave of headroom.

  — [KVR thread p.117](https://www.kvraudio.com/forum/viewtopic.php?p=4733006)
- **[expert, forum] mystran (KVR DSP developer), Oct 2021:** soft-clipping the differentiated control signal to cap the maximum instantaneous frequency "can help combat aliasing, but it'll introduce some phase drift". This directly links an antialiasing fix to a phase-integration error. — [KVR](https://www.kvraudio.com/forum/viewtopic.php?p=8240721)
- **[PR] La Pastina and D'Angelo, "A General Antialiasing Method for Sine Hard Sync," DAFx20in22 (2022).** Sync makes even a bandlimited (sine) slave non-bandlimited. Dedicated antialiasing is needed, and their method beats the earlier frequency-shifting method. This is evidence that modulation types create aliasing beyond what static oscillator antialiasing addresses. — [PDF](https://dafx2020.mdw.ac.at/Proceedings/papers/DAFx20in22_paper_3.pdf)
- **[PR] Kleimola, Lazzarini, Välimäki and Timoney, "Feedback Amplitude Modulation Synthesis," EURASIP JASP 2011.** Treats feedback AM as a periodically time-varying filter and analyses its stability, aliasing and scaling. Related work notes that care is needed with Q and frequency deviation "to keep the filter stable and reduce aliasing". This shows that feedback loops couple stability and aliasing. — [MURAL](https://mural.maynoothuniversity.ie/4193)
- **[PR] Lazzarini and Timoney, "Higher-Order Frequency Modulation Synthesis" (arXiv 2305.07909, 2023; JNMR 2024).** Shows feedback FM is practical within a higher-order FM framework. Not retrieved in detail. — [arXiv](https://arxiv.org/abs/2305.07909)
- **[anecdote] VCV Rack forum, Dec 2021 (DaveVenom):** a digital TZFM module (Neoni) that reverses the waveform at "-0.2 volts instead of 0 volts" had "a ton of extra noise, especially at the upper end" compared with a cleaner implementation. He also reported "some phase issue between the modulator and carrier that can lead to different sounds for the same settings". This is anecdotal evidence that a small zero-crossing or offset error in a digital TZFM implementation is audible. — [VCV Community](https://community.vcvrack.com/t/investigating-neoni-fm-traditional-mode-is-through-zero/15771?page=2)
- **[technical] DC offset at an FM integrator input causes a centre-frequency shift** (stated for a PLL/VCO in a patent). This is the same mechanism by which a DC error in a linear-FM path detunes the carrier. — [US5150082 PDF](https://patentimages.storage.googleapis.com/ec/2e/03/3bbd92feb1d3f0/US5150082.pdf)
- **[practitioner] Nav's Modular Lab, "How to get the best results from your analogue thru-zero linear FM oscillator" (example module: Doepfer A-110-4):** "the real enemy of dynamic linear FM is asymmetry caused by DC offsets". Some FM inputs are AC-coupled to remove offsets, but this is "not a magic bullet". The post also says digital FM is easy because "it's clean. There are no DC offsets or pitch instabilities to ruin the result". — [blog (as quoted in search results; the post page itself was not retrievable)](https://navsmodularlab.blogspot.com/)

### Inferences
- Spectral argument (from Carson's rule, standard theory): linear FM with peak deviation Δf spreads harmonic k of a non-sine carrier by about ±kΔf (in TZFM the instantaneous frequency of harmonic k is k·(fc + Δf·m(t))). The required bandwidth therefore grows with harmonic number times index. A bandlimited carrier that is safe at its static pitch can alias heavily at its momentary peak frequency. This is Heckmann's "less than an octave of headroom" point.
- FM sidebands at fc ± n·fm are generally inharmonic with respect to each other once folded. Aliased sidebands land at frequencies with no relation to the musical spectrum, so masking by "nearby harmonics" (the basis of Section 1) cannot be assumed.
- In feedback FM, cross-FM rings and chaotic patches, an alias or rounding error is fed back into the instantaneous frequency of the next stage. In a chaotic regime (positive Lyapunov exponent) small errors grow exponentially, so trajectories diverge from the ideal continuous-time system. The result is then a different sound, not just added noise. No source specific to audio oscillators quantifies this; it is a general dynamical-systems result and should be presented as such.
- A digital TZFM phase accumulator integrates exactly the signal it is given, so any DC in the modulator (including DC created by asymmetric aliasing or by an imperfect modulator) becomes a pitch shift. Analog and digital share this sensitivity. Digital only removes the hardware offsets.

### Gaps
- I found no peer-reviewed measurement of phase drift or tuning error accumulation in digital TZFM, and no study of error amplification in digital feedback or cross-FM networks with audibility data.
- I found no paper quantifying how much "audible" aliasing increases with FM index, for example NMR against index curves.

## 3. Analog TZFM: what makes it distinctive; measurements or blind comparisons of analog vs digital TZFM; designer or reviewer statements on digital FM harshness

### Takeaway
Analog TZFM is valued for linear FM that keeps the carrier pitch stable at any index ("linear FM that just works"), but practitioners report that analog implementations are imperfect: they suffer DC-offset asymmetry and component tolerances, and the Doepfer A-110-4 in particular is called "really badly less than perfect". The common practitioner view is that TZFM is **easier and cleaner digitally**, apart from aliasing. I found **no published measurement or blind listening comparison of analog vs digital TZFM**. The claim that analog TZFM is better under deep modulation is supported by developer statements about aliasing (Heckmann) rather than by controlled tests.

### Cited Findings
- **[anecdote] KVR, foosnark, 2 Dec 2021:** TZFM is "available on a few analog VCOs" using extra phase-inverting circuitry, "but in my experience is less than perfect (Really badly less than perfect in the case of Doepfer A-110-4)". Also: "both TZFM and PM are super easy on a digital oscillator". **mystran (same thread):** most analog TZFM VCOs use a triangle core, which is more complex and more demanding on component tolerances than a saw core; "the better ones" use triangle cores. — [KVR](https://www.kvraudio.com/forum/viewtopic.php?p=8240721)
- **[practitioner] North Coast Synthesis (Matthew Skala), "Modular synthesis intro part 11: digital oscillators":** through-zero is "hard to accomplish with analog oscillators", while digitally it is "more or less for free" (a negative phase increment). — [North Coast Synthesis](https://northcoastsynthesis.com/news/modular-synthesis-intro-part-11-digital-oscillators)
- **[practitioner] Learning Modular:** TZFM is "trickier for an analog oscillator – but it's becoming more common". — [learningmodular.com](https://learningmodular.com/?p=1062)
- **[practitioner] Chris Meyer, quoted on VCV forum:** TZFM is "linear FM that just works". — [VCV Community](https://community.vcvrack.com/t/investigating-neoni-fm-traditional-mode-is-through-zero/15771?page=2)
- **[practitioner] Perfect Circuit, "A Bestiary of Frequency Modulation":**
  - Without through-zero, even when the modulator is a sine centred on zero the carrier "spends more time being pulled upward than downward". This produces an upward shift in average pitch, which TZFM avoids.
  - TZFM lets modulation take the instantaneous frequency "below zero".

  — [Perfect Circuit Pt. 2](https://www.perfectcircuit.com/signal/fm-synthesis-pt2) (page returned 403 to the fetcher; quotes are from search snippets)
- **[review] Bonedo test of the Buchla/Tiptop 258t and 281t (German):** the 258t lacks through-zero FM and so gradually loses pitch stability at high FM indices. This shows why TZ cores are valued. — [Bonedo](https://www.bonedo.de/artikel/buchla-tiptop-audio-258t-und-281t-test/2/)
- **[vendor] Intellijel Rubicon 2:** an analog triangle-core thru-zero FM VCO (co-designed with David G. Dixon) whose lock switch toggles "symmetrical Thru-Zero Linear FM with stable pitch tracking". — [Intellijel](https://intellijel.com/shop/eurorack/rubicon-2/)
- **[vendor] Make Noise DPO:** an analog dual complex oscillator modelled after the Buchla 259, with dynamic FM and the 259-style FM/Mod bus routing. I found no confirmation in these sources that its FM is through-zero. — [Perfect Circuit listing](https://perfectcircuit.com/make-noise-dpo-dual-primary-oscillator-28hp.html)
- **[expert] Urs Heckmann (2011):** the reason u-he plugins did not offer strong analog-style cross-mod was aliasing (see Section 2). This is the closest thing to a developer statement that digital analog-style FM degrades at high index. — [KVR](https://www.kvraudio.com/forum/viewtopic.php?p=4733006)
- **[vendor, unverified] Tone2's Markus Krause** claimed its neoFM is "completely aliasfree" with no drift. This is a marketing claim with no data. — [KVR](https://www.kvraudio.com/forum/viewtopic.php?p=8240721)
- **[anecdote] Softube's Intellijel Rubicon emulation** was praised for its through-zero FM, reversing soft sync and hard sync. This shows the analog TZFM character is a target for commercial digital modelling. — [Bedroom Producers Blog](https://bedroomproducersblog.com/2016/11/16/softube-modular-review/)

### Inferences
- The analog advantage under deep modulation is **not accuracy**: analog has DC offsets, drift and tolerance errors. It is **the absence of aliasing**, since continuous time means no fold-back, so errors appear as smooth detuning or asymmetry rather than inharmonic noise. A digital oscillator that is truly bandlimited under modulation and numerically exact would in principle beat both. That is a defensible framing for CB-SPMP.
- Because no blind analog-vs-digital TZFM comparison exists, the user cannot cite one for the motivation. Running such a test (or an NMR-vs-index measurement) would be a novel contribution.

### Gaps
- I found no measurements (spectra, SNR or NMR) comparing analog TZFM modules (Buchla 259, DPO, Rubicon, A-110-4, Verbos, Serge, Bastl) against digital implementations.
- I found no Sound On Sound review in this search that addresses digital FM "harshness" or aliasing at high index.
- I found no statements from Matt Tytel (Vital), Émilie Gillet (Mutable) or Andy Simper (Cytomic) specifically on FM or TZFM aliasing. The only related evidence: Plaits uses band-limited synthesis "almost everywhere" and is "aliasing-free at its 48 kHz base rate" (reported by Synthtopia), while Braids used 96 kHz naive oversampling — [Synthtopia](https://synthtopia.com/?p=94020).

## 4. Counter-evidence: oversampling or polyBLEP is good enough; listening tests showing no difference

### Takeaway
There is solid evidence that aliasing is often inaudible: masking models for static oscillators, and a community blind test on mixes. None of it covers deep or audio-rate modulation, but it supports the mainstream position for ordinary use. Practitioners agree that synths and distortion are the exceptions where aliasing becomes audible.

### Cited Findings
- **[PR] Static oscillator results:**
  - Third-order B-spline polyBLEP is perceptually alias-free up to 7.8 kHz at 44.1 kHz — [Välimäki et al. JASA 2012](https://mac.kaist.ac.kr/pubs/ValimakiPeknenNam-jasa2012.pdf).
  - Naive waveforms at 64x oversampling have every alias masked in the modelled range — [Schimmel 2012](https://www.radioeng.cz/fulltexts/2012/12_01_0056_0062.pdf).
  - BLIT-B-spline is "perceptually free of aliasing within practically used fundamental frequencies" — [Nam et al. TASLP 2010](https://mac.kaist.ac.kr/pubs/jnam-taslp2010.pdf).
- **[anecdote, informal blind test] Reddit r/audioengineering, Oct 2024, "Blind test: does oversampling matter":** comparing mixes with 4x oversampling on every plugin against none, only 16 of 68 picked the correct version. A commenter added that differences are only audible "in instances when aliasing can become audible (synths, saturation, distortion, clipping, limiting…)". — [thread mirror](https://red.127.pp.ua/r/audioengineering/comments/1fxmpe4/blind_test_does_oversampling_matter)
- **[magazine] Sound On Sound, "When should you use oversampling":** test with a sine sweep and listen for a folded-back sweep; "if you do not hear this noise in your full mix, oversampling likely won't help". — [SOS](https://www.soundonsound.com/techniques/when-should-you-use-oversampling)
- **[anecdote] KVR forum:**
  - One user can hear aliasing at about -90 dB relative to a test sine but considers about -72 dB acceptable in a mix.
  - Another argues aliasing "gets compounded in a chain", even if it is inaudible in a single A/B test.

  — [KVR](https://www.kvraudio.com/forum/viewtopic.php?p=8435426)
- **[expert] Urs Heckmann** (reported second-hand in a KVR thread, unverified) said he "couldn't notice much aliasing in Diva" and would add oversampling if users complained. — [KVR search result](https://www.kvraudio.com/forum/viewtopic.php?p=4784530)

### Inferences
- The counter-evidence is strong for static tones and for mixes, and silent on deep TZFM, sync and feedback networks. The user's motivation is best framed as: "the inaudibility evidence does not cover the modulation regime, where the mechanisms of Section 2 predict worse masking". The user should avoid claiming that the mainstream view has been empirically refuted.
- The "compounding in a chain" argument parallels the feedback and cross-FM case, but it is anecdotal.

### Gaps
- I found no Dan Worrall video, Plugin Doctor analysis or Bram de Jong measurement specific to FM or TZFM aliasing in this search. Dan Worrall is cited by forum users as a resource on oversampling in general, without specifics.
- I found no listening test that shows no audible difference under deep FM. The absence cuts both ways.
