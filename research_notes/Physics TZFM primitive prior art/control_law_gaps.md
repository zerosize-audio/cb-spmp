# Control-law prior-art gaps: "EP loop direction" and "LZ sweep speed"

Date: 2026-12-21. Bar (lowered, per user): the **control law** must have no audio prior art; the underlying math may be known.

Planned voice: coupled two-mode oscillator (two resonators or two phase oscillators), detuning Δ(t) and gain/loss or damping-asymmetry γ(t) both drivable through zero at audio rate. Two controls:
1. **EP loop direction**: traverse a closed (Δ, γ) loop around the exceptional point; one direction swaps the modes, the other does not (Doppler et al., Nature 2016).
2. **LZ sweep speed**: Δ through zero transfers energy with P = exp(−2π g²/|dΔ/dt|).

Markings: **[V]** = verified by reading the primary text. **[S]** = from a search snippet or secondary summary only. **[N]** = searched for, nothing found (absence, not proof).

Companion notes: `exceptional_points.md`, `landau_zener.md` (same folder).

---

## A. Audio-DSP: Jordan-block oscillators, pole collision, critically damped / double-pole modulation, gain/loss coupled resonators

**Verdict: no audio prior art found for either control. The building blocks are documented: repeated poles, time-varying two-pole filters, pole-radius modulation, coupled modal filters.**

Found (building blocks only):
- **Repeated poles and Jordan form, static and textbook.** J. O. Smith, *Introduction to Digital Filters*: a repeated pole gives a Jordan block, and its superdiagonal gives polynomial-times-exponential envelopes. There is nothing about time-varying passage through the coalescence. [S] <https://ccrma.stanford.edu/~jos/filters/Repeated_Poles_I.html>, <https://ccrma.stanford.edu/~jos/filters05/Jordan_Canonical_Form.html>
- **Time-varying two-pole filters**, covering frequency and damping modulation without discontinuities. [S, previously V in exceptional_points.md] <https://ccrma.stanford.edu/~jos/fp/Time_Varying_Two_Pole_Filters.html>. Also Wishnick DAFx-14 (time-varying SVF) <https://dafx.de/paper-archive/details/yfd4LbdXr2Cywsqxfby8ug> and DAFx-26 paper 28 (stability of time-varying VA filters) <https://www.dafx.de/paper-archive/2026/papers/DAFx26_paper_28.pdf>. [S]
- **Lazzarini & Timoney, DAFx-12.** Pole-radius / cutoff modulation of a near-self-oscillating resonator gives FM-like resonant timbres. This is the closest work on "audio-rate pole modulation", but it uses a single resonator and has no coalescence or loop. [S] <https://mural.maynoothuniversity.ie/4123/1/dafx12_submission_58.pdf>
- **Parker & Bovermann, SMC 2013**, "Dynamic FM Synthesis Using a Network of Complex Resonator Filters" (SuperCollider ComplexRes; feed-forward and recursive networks). These are coupled complex resonators. I did not read the full text, so whether the coupling is asymmetric or has gain/loss is **unverified**; no EP or loop framing appears in any snippet. [S] <https://zenodo.org/record/850263>, <https://depts.washington.edu/dxscdoc/Help/Classes/ComplexRes.html>
- **Poirot, Bilbao & Kronland-Martinet, EURASIP JASMP 2024:38**, "A simplified and controllable model of mode coupling…". This is an *energy-redistribution* model: positive and negative transfer terms between modal filters, gated by thresholds. It is not a linear non-Hermitian coupling matrix and has no EP, avoided crossing or sweep-rate law. [V, PDF text grepped] <https://doi.org/10.1186/s13636-024-00358-2>
- **Resonarium** (G. Soule, Stanford, 2025): a waveguide synth with parallel, interlinked (bridge-filter) and cascade coupling modes between resonators. It has no gain/loss asymmetry, no EP and no loop-direction or sweep-rate control. [V, coupling chapter grepped] <https://web.stanford.edu/~gns/resonarium.pdf>
- **RipplerX**: two resonators, serial or parallel. [S] <https://github.com/tiagolr/ripplerx>
- Pinging and resonance CV through self-oscillation are standard practice (see exceptional_points.md Q3). [S]

Not found [N]:
- Any synth, plugin or paper that encircles a pole-collision point (EP / critical-damping point) in a 2-parameter plane.
- Any control that exposes **loop direction** (CW vs CCW) as a timbral parameter.
- Any audio work using non-symmetric (gain/loss, PT, non-Hermitian) linear coupling between two resonators.
- GitHub repository search (gh, 2026-12-21): "exceptional point", "non-hermitian" and "PT-symmetric", each combined with sound/music/synth/audio/sonification, returned **0 repos**. "pt symmetric oscillator vcv" and "coupled resonator vcv" returned 0. As a sanity check, "landau zener" alone returns 23 physics repos, so the search itself works.
- Web search for "exceptional point" / "PT-symmetric" with music, synthesizer, plugin or sonification (2025–2026) returned physics only.

Gaps: ICMC/CMJ/JAES full text not crawled; ModWiggler/KVR only reached through general web search; Parker & Bovermann 2013 full text not read.

## B. Smyth & Hsu, SMC 2019, "Representations of Self-Coupled Modal Oscillators with Time-Varying Frequency"

**Verdict: does NOT cover either control. [V, full text read]**

- Full text obtained from Zenodo (the SMC server is still down): <https://zenodo.org/records/3249423/files/smc_2019_077.pdf?download=1>
- The model starts from an undamped, symmetric 2-DOF mass–spring pair (two equal masses, springs k). The paper then generalises to ω = ω0 + d1·Re{z1} + d2·Im{z1} + d3·Re{z2} + d4·Im{z2} and studies only the special case d2 = d3 = d4 = 0, i.e. **ω = ω0 + d1·Re{z1}**. That is a *single* oscillator whose frequency is modulated by its own output ("loopback FM"), equivalent to z̈ + (ω0 + d1 z)² z = 0. Time variation is in d1(t), which produces pitch glides, plus a linear frequency sweep example (20–40 Hz).
- **Not present:** gain/loss or damping asymmetry (the system is lossless; loss is mentioned only in passing as a possible addition for filter tuning), any second mode with its own detuning, a detuning crossing, eigenvalue coalescence or critical damping, and any sweep-rate-dependent energy transfer between modes.
- Follow-ups: Hsu & Smyth percussion loopback FM (trsmyth.ucsd.edu, 503 at time of check) and Smyth DAFx-26 paper 36, "Loopback FM using a time-varying delay line" (503; snippet only [S]: <https://www.dafx.de/paper-archive/2026/papers/DAFx26_paper_36.pdf>). The snippets show no sign of EP or LZ content; **unverified**.

## C. Rossum Electro-Music, US 11,202,147 B2

"Audio filter with through-zero linearly variable resonant frequency". Inventor David Rossum; priority 2018-12-26; granted 2021-12-14; active; Google's estimated expiry is 2039-12-20; 4th-year fee paid. [V, Google Patents claims page] <https://patents.google.com/patent/US11202147B2/en>

Independent claims (paraphrase, with quoted key phrases):
- **Claim 1 (method):** "providing a resonant filter for electronic music for processing the input signal" … "to produce a resonant frequency that varies through zero and is at least linearly controlled", with output having "timbral modulation of the input signal".
- **Claim 15 (apparatus):** a state-variable filter with "its resonant frequency linearly modulated through zero into negative frequency", plus CV input circuitry.
- **Claim 21 (digital module):** "linearly modulating a resonant frequency of the at least one resonant filter through zero frequency", with resonant frequency set by an exponential × linear product.
- Dependent claims cover: bandpass-feedback sign inversion for stability (12, 16), F = F0·(1 + K·linCV)·2^expoCV (14), linear FM inputs, a tracking modulation oscillator, and analog or digital implementations.
- The patent does **not** mention coupled oscillators, two modes, detuning, gain/loss, damping asymmetry, EPs or loop direction.

Reading against the planned oscillator (engineering opinion, **not legal advice**):
- Every independent claim requires a **resonant filter whose resonant frequency itself** passes through zero. The planned voice sweeps the **difference** Δ between two mode frequencies through zero; each mode's absolute frequency stays positive. γ through zero is a damping or gain parameter, not a resonant frequency. On that reading the claims do not literally cover it.
- **Risk area:** if the two-mode voice is implemented in a rotating/baseband frame (modes at ±Δ/2 relative to a carrier, realised as resonant filters/SVFs processing an input), the baseband resonator's frequency *does* go linearly through zero. That would come close to claims 1 and 21. Claim 1 is also tied to filtering an input signal; a self-oscillating, input-free voice is further away. Recommendation: implement as two positive-frequency modes, or as phase oscillators, rather than as a linearly-swept SVF through zero. If the design needs a baseband SVF, get counsel.

## D. Sweep-rate-dependent crossfade / mode transfer, LZ-like controls in synths

**Verdict: none found. [N]**

- Rate-of-change tools exist only as CV utilities: Elby CGS762 Slope Detector (gates on rising/falling) <https://modulargrid.net/e/versions/view/50866>, Shakmat Sum/Dif differentiator <https://www.thomann.pt/shakmat_modular_sumdif.htm>, Cosmotronic Delta V <https://www.thomann.co.uk/cosmotronic_delta_v.htm>, and a VCV forum thread on slew-rate detection <https://community.vcvrack.com/t/slew-rate-detector/19324>. [S] Patched into a crossfader, these could give a *hand-built* "faster sweep → different mix". That is a generic derivative-to-VCA mapping with no avoided-crossing physics, so it is not the LZ law, but it is the nearest functional neighbour. The project also previously rejected kinematic W(φ, φ̇) as a primitive (memory note), which is related.
- GitHub (gh repo search): "landau zener audio", "landau-zener synth", "landau zener sonification", "rabi oscillation synth", "avoided crossing synth", "mode veering sound", "adiabatic passage audio" and "chiral mode switching" all returned **0 repos**.
- Web search for "Landau-Zener" with audio, synth, sound design, DAFx or KVR returned physics only (e.g. LZ in topological acoustic pumping, arXiv 2008.00833, which uses LZ to predict an acoustic system's state rather than to make sound). [S]
- Physics precedent for the law itself is solid: classical LZ in two coupled nanomechanical modes (Faust et al., PRL 109, 037205, 2012) and classical Stückelberg interferometry (Seitner et al. 2016). See landau_zener.md.

## Overall verdict

Within this search's depth, **neither control appears to have audio prior art.** No synth, plugin, repository, patent or paper exposes (1) the direction of a parameter loop around a pole-coalescence / exceptional point as a timbral control, or (2) sweep rate through a two-mode avoided crossing as an energy-transfer control. Both laws are established physics (Doppler 2016; Landau–Zener / Faust 2012), and the substrate is known audio DSP (coupled modal filters, time-varying two-pole filters, loopback FM). That is consistent with the lowered bar: new control law, known math.

Caveats:
- (a) The absence finding rests on about 20 web/GitHub queries plus four full texts. ICMC/CMJ/JAES and the ModWiggler/KVR archives were not crawled.
- (b) The LZ-speed control is functionally close to "derivative of a CV → crossfade", which a modular user can patch. The defensible novelty is that the dependence is the exponential LZ law, produced by the coupled-mode dynamics rather than by a mapping.
- (c) Rossum '147 is avoidable if the modes are not realised as a linearly-swept resonant filter through zero frequency. This is not legal advice.
