# Elliptic / theta functions with a complex, time-varying argument or modulus/nome in audio synthesis (prior-art check, Dec 2026)

Candidate idea: (a) drive a Jacobi elliptic function (dn, sn) or Jacobi theta function with an argument u(t) that moves along a path in the complex plane, so that passing from the real-period regime (4K) to the imaginary-period regime (K') takes the place of "instantaneous frequency passing through zero"; (b) modulate the theta nome q (or tau) at audio rate.

## Q1. Cafagna & Vicinanza, "Synthesis by Mathematical Models" (DAFx-04): time-varying modulus? complex arguments?

### Takeaway
The full PDF could not be retrieved: dafx.de returned 503 or reset the connection on every attempt, and the ResearchGate and ECU mirrors returned 403. Secondary sources say the elliptic-function part was wave-terrain synthesis. Jacobi sn/cn and Weierstrass ℘ were evaluated over the 2-D (complex) plane along orbits, including an "open helical orbit (x = t, y = 3t)" for ℘. So prior art for "elliptic function evaluated along a path in the complex plane" very likely exists from 2002/2004. I could not confirm whether they varied the modulus over time.

### Cited Findings
- Paper: V. Cafagna, D. Vicinanza, "Synthesis by mathematical models: elliptic functions and lacunary series", Proc. DAFx-04, Naples, pp. 339-344. It reviews FM and nonlinear distortion, then proposes (1) synthesis by elliptic functions, where "very rich" spectra come from "the fine structure of the spectrum produced by the existence of singularities", and (2) synthesis by nowhere-differentiable functions and lacunary series. Waveforms were made with Csound driven by Python. — [DAFx archive entry](https://dafx.de/paper-archive/details/tjtDCxsZwd6IT2rtmlpKuw); [PDF (unreachable from this session)](https://dafx.de/paper-archive/2004/P_339.PDF); [Semantic Scholar](https://www.semanticscholar.org/paper/SYNTHESIS-BY-MATHEMATICAL-MODELS:-ELLIPTIC-AND-Cafagna-Vicinanza/cbfe7b6390b1a78b32dea2984acb820454ddda1d)
- Earlier version: "Audio Synthesis by Means of Elliptic Functions", 2nd Int. Conf. Creating and Understanding Music, Univ. of Salerno, 2002. This appears in reference lists, including ACMC proceedings. Content not verified. — search-result summary pointing to [ECU thesis](https://ro.ecu.edu.au/cgi/viewcontent.cgi?article=1107&context=theses) (fetch gave 403, so UNVERIFIED first-hand)
- An Edith Cowan University thesis (wave terrain synthesis, S. James) says Cafagna & Vicinanza "looked at Wave Terrain Synthesis using Jacobi's sn u, cn u, and Weierstrass's ℘(z) elliptic functions". Per the search snippet, a figure caption shows a ℘ waveform "computed on an open helical orbit (x = t, y = 3t)". — [ECU thesis](https://ro.ecu.edu.au/cgi/viewcontent.cgi?article=1107&context=theses) (seen only via search snippet; UNVERIFIED verbatim)
- An Aalborg University wave-terrain thesis also classifies the work as wave terrain: "Cafagna explores the use of Elliptic functions for sound synthesis [52]" (ref [52] = the DAFx-04 paper). I verified this from the PDF text. — [AAU thesis](https://projekter.aau.dk/projekter/files/286179553/thesisReport.pdf)
- No ICMC or journal follow-up by Cafagna or Vicinanza on elliptic synthesis was found. Vicinanza's related audio paper is "Synthesis by arcs on the unit circle" (a wavetable built from circular arcs). — [ResearchGate listing](https://www.researchgate.net/publication/242097603_Synthesis_by_arcs_on_the_unit_circle)

### Inferences
- Reading ℘(z) on the orbit z(t) = t + 3i·t: the argument moves along a straight line in C, wrapped on the period torus. This is exactly "elliptic function with a complex-valued argument path" in its simplest (linear) form. The "singularities" (poles) they credit for the rich spectrum are the poles the orbit passes near. A candidate that moves u along a complex path is therefore, at minimum, a generalization of Cafagna-Vicinanza's elliptic wave terrain (a curved or time-varying orbit instead of a linear one). Under the user's strict bar it is not new in kind: it is wave-terrain synthesis with an elliptic-function terrain.
- Because elliptic functions are doubly periodic, any complex path is a wave-terrain orbit on a torus. Wave-terrain literature already treats arbitrary and time-varying orbits.

### Gaps
- Full text of P_339 not read. Unconfirmed: whether k (or the lattice/periods) varied in time, the exact orbits used, and whether they took real part, modulus, or something else of the complex output. Recommend fetching manually from dafx.de when it is up, or the DAFx-04 proceedings, before any novelty claim.
- 2002 Salerno paper not located.

## Q2. sn-vcv / snyth (transcriptaze): what do they actually compute and modulate?

### Takeaway
Despite the "Jacobi elliptic sn" branding, the shipped code computes no elliptic function. It traces a point uniformly around a circle, applies an affine map (scale by eccentricity, rotate, shift), and outputs y'/r, the sine of the polar angle of the point on the shifted, rotated ellipse. There is no modulus k, no complex argument, and no theta function. The modulated parameters are eccentricity ε, rotation θ, shift δx/δy, phase Φ, and multiplier m.

### Cited Findings
- README: sn-vcv modules are "a stackable VCO which generates an audio signal with a smoothly adjustable waveshape". "Mathematically a sine function is a special case of the Jacobi elliptic sn function." Parameters: ε eccentricity ±1, s sensitivity, θ rotation ±90°, a amplitude, δx/δy shift, Φ phase, m multiplier. ε, δx, δy have CV inputs. — [sn-vcv](https://github.com/transcriptaze/sn-vcv)
- snyth README: "uses the Jacobi ellipse as the generator function", controlled by "eccentricity, rotation and horizontal shift". For the sawtooth case "it's not at all clear what the maths is doing". It cites Wikipedia "Jacobi elliptic functions (definition as trigonometry: the Jacobi ellipse)", Putnam's "Harmonic Pattern Function", and Di Scipio. — [snyth](https://github.com/transcriptaze/snyth)
- Source `src/sn.cpp` (cloned Dec 2026), `SN::υ(α)`: `x=cos(mα−φ); y=sin(mα−φ); x'=p'x−q'y+r'; y'=s'x+t'y+u'; return y'/hypot(x',y')`. The coefficients come from a = sqrt(1−ε²) or 1, b likewise, rotation θ, and shifts δx, δy. The ε CV is added at sample or k-rate (`e += clamp(CV/5, −1, 1)` in sn-vco.cpp). — [sn-vcv source](https://github.com/transcriptaze/sn-vcv/blob/main/src/sn.cpp)

### Inferences
- This is geometric polar-angle waveshaping (closely related to "Jacobi ellipse" trigonometry, but the parameter is not the elliptic modulus and the curve is traversed at uniform eccentric-anomaly rate, not uniform "u"). It is not prior art for complex-argument or nome modulation. It is prior art for "audio-rate morph of an ellipse-derived waveform toward sine/square/saw".

### Gaps
- None material.

## Q3. Patent US 7,580,473 (Huber / Deutsche Telekom): what does it claim?

### Takeaway
It claims "signal-shape modulation": the elliptic modulus k(t) of a carrier s(t) = a0·sx(4K·f0·t, k(t)) is varied by the message. The real period is normalized by the complete elliptic integral K(k), so amplitude, frequency and zero crossings stay constant while the shape moves from sine (k=0) toward a tanh-like square pulse (k→1). It covers sn for 0≤k≤1 and a shifted cn (equivalently √(1−k²)·sd) for −1≤k≤0. It is time-varying modulus with real argument only. No complex argument, no theta nome.

### Cited Findings
- Abstract: "The module k of elliptic functions is used as a modulation parameter instead of the amplitude or the frequency... constant amplitude and a fixed frequency while the signal form is chronologically modified at the rhythm of the message." Priority DE 103 19 636, May 2, 2003. Granted Aug 25, 2009. Inventor Klaus Huber. — [US 7580473 PDF](https://patentimages.storage.googleapis.com/pdfs/US7580473.pdf)
- Claim 1: a method varying the carrier's signal shape by the message while amplitude and frequency stay constant, the carrier being "defined by an elliptic function... generated using an analog circuit configuration". Claims 2-5: demodulation by sampling at odd multiples of T/8, by integration, or by squaring then integrating. Claim 4: sx = sn(·,k) for 0≤k≤1, and cn(2πf0(t−T/4),|k|) for −1≤k≤0. Claims 6-10: analog modulator with integrators, multipliers and a divider producing sn, cn, dn with time-varying k. Also AGM circuits for K (Figs. 5-7). — [same](https://patentimages.storage.googleapis.com/pdfs/US7580473.pdf)
- Description: "for k=0 the elliptic function reproduces the sine function, and for k=1 it reproduces the hyperbolic tangent. While the period of hyperbolic tangent is infinite, it leads to a pulse nevertheless by the scaling with [K]." It also mentions orthogonal carrier pairs (sn, sd) and (cd, cn), and a "binary shape jump" method (Fig. 8). — [same](https://patentimages.storage.googleapis.com/pdfs/US7580473.pdf)
- A companion patent covers the analog generator: US 7,584,238, "Analog circuit system for generating elliptic functions". — [US 7584238](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/7584238) (not read in detail)

### Inferences
- Huber already uses the "oscillating → non-oscillating" degeneration. The k→1 limit, where K→∞ and sn→tanh, is the real-variable version of the regime crossing the candidate wants, and he renormalizes time by K(k) so the pitch stays fixed. Any audio claim built on "modulus sweep toward the non-oscillating limit" is anticipated (as a communications modulation) by this 2003 patent.

### Gaps
- Not checked: whether Huber also published k>1 or complex-k variants (reciprocal-modulus transformation) in papers. Not searched.

## Q4. Other audio uses: theta functions, nome modulation, modular forms, Weierstrass ℘, "elliptic FM", lemniscatic oscillators

### Takeaway
Apart from Cafagna-Vicinanza (℘, sn, cn as wave terrains), sn-vcv (branding only) and Huber (communications), I found no audio or music publication, plugin or patent using Jacobi theta functions, nome or tau modulation, modular forms, or lemniscatic oscillators. Absence of evidence is limited: about 10 searches, and KVR and Google Scholar were not reachable directly.

### Cited Findings
- Searches for theta functions, nome, modular forms or Weierstrass with synthesis, oscillator or music returned only pure-math sources. — e.g. [Wikipedia Theta function](https://en.wikipedia.com/wiki/Theta_function), [Weierstrass elliptic function](https://en.wikipedia.org/wiki/Weierstrass_elliptic_function)
- Wave-terrain context: elliptic functions are cited in wave-terrain surveys next to Di Scipio's iterated maps. — [AAU thesis](https://projekter.aau.dk/projekter/files/286179553/thesisReport.pdf)

### Inferences (math facts checked numerically with mpmath in this session; DLMF references for the identities)
- **The premise "non-oscillating along the imaginary period" is mathematically wrong.** Jacobi functions are doubly periodic. Along the imaginary axis, the imaginary transformation gives sn(iy,k) = i·sc(y,k′) and dn(iy,k) = dc(y,k′) — [DLMF §22.6(iv)](https://dlmf.nist.gov/22.6). These oscillate in y with period 4K′ and have real poles at y = K′, 3K′. Numerically, for m=0.7: dn(iy) = 1, 1.355, 5.87, 58.4, −1.355, −1, ~1e15 (pole), 1 at y = 0, .5K′, .9K′, .99K′, 1.5K′, 2K′, 3K′, 4K′. So moving u from the real to the imaginary direction swaps one oscillation (smooth, period 4K, modulus k) for another (pole-ridden, period 4K′, complementary modulus k′). It is not a crossing through zero frequency. The only genuinely non-oscillating limit is the degenerate k→1 (K→∞) or k→0 (K′→∞) limit — [DLMF §22.5(ii)](https://dlmf.nist.gov/22.5) — and that is Huber's patent territory (Q3).
- A path at an angle through the period lattice is exactly a wave-terrain orbit on the period torus (Cafagna-Vicinanza, Q1). A real-valued output near poles needs clipping or saturation, which reduces to known nonlinear waveshaping.

### Gaps
- Not searched: Google Patents full-text for "theta function" in G10H; ICMC/CMJ full-text for "Jacobi". DAFx archive search was unavailable (503).

## Q5. Is "a theta function with modulated nome" just Moorer's DSF with a quadratic exponent, or a known Gaussian-spectrum oscillator?

### Takeaway
Yes in substance. θ3(z|q) = Σ q^{n²} e^{2inz} is a harmonic series with Gaussian amplitude weights. Modulating q is audio-rate modulation of the spectral width of a Gaussian-weighted harmonic series. By Jacobi's imaginary transformation (Poisson summation), it equals a periodized Gaussian pulse train whose pulse width ∝ √(−ln q). So it is pulse-width / "brightness" modulation of a Gaussian pulse train, very close to ModFM (exp(k cos θ), von Mises / Bessel I_n weights, Lazzarini & Timoney). It differs from Moorer DSF (geometric weights a^n) only in the weight law. I found no audio paper naming θ3 or a "quadratic-exponent DSF", but the user's bar ("not a renaming or combination of known primitives") rejects it.

### Cited Findings
- θ functions have a Fourier series at fixed τ ("at fixed τ, this is a Fourier series for a 1-periodic entire function of z"), with nome q = e^{iπτ}. — [Wikipedia Theta function](https://en.wikipedia.com/wiki/Theta_function)
- The imaginary (modular) transformation turns θ3 into a sum of Gaussians: it is the periodized Gaussian (heat kernel on the circle). — [DLMF §20.7(viii)](https://dlmf.nist.gov/20.7) (cited from knowledge; section number not re-fetched, UNVERIFIED)
- ModFM / exponential distortion synthesis exp(k(cos θ − 1)) gives modified-Bessel I_n(k) harmonic weights. — [Lazzarini & Timoney, "New perspectives on distortion synthesis for virtual analog oscillators", CMJ 2010](https://mural.maynoothuniversity.ie/4104/1/VL_New_perspectives.pdf) (surfaced in search; not re-read in this task); [Lazzarini, "A Distortion Synthesis Tutorial", LAC 2009](https://lac.linuxaudio.org/2009/cdm/Saturday/20_Lazzarini/20.pdf)
- DSF literature for closed-form harmonic series (Moorer 1976 and successors). — [musicdsp synthesis index](https://github.com/bdejong/musicdsp/blob/master/source/Synthesis/index.rst); [Nam et al. TASLP 2010](https://mac.kaist.ac.kr/pubs/jnam-taslp2010.pdf)
- In directional statistics, the wrapped normal (θ3-shaped) and von Mises (ModFM-shaped) distributions are standard close approximations of each other. — [Wikipedia: Wrapped normal distribution](https://en.wikipedia.org/wiki/Wrapped_normal_distribution) (from knowledge, not fetched this session; UNVERIFIED)
- Numerical check (mpmath, this session): with the first harmonic matched (ratio 0.5), θ3 weights q^{n²} with q=0.5 are 1, .5, .0625, .00195, 1.5e−5. ModFM I_n(κ)/I_0(κ) with κ≈1.159 gives 1, .5, .137, .0258, .0037. Both decay super-exponentially. θ3 rolls off faster (Gaussian vs ~κ^n/n!), so they are distinct but in the same family.

### Inferences
- "Nome modulation" is spectral-width (index) modulation of a Gaussian-weighted harmonic oscillator, equivalent to a Gaussian pulse train with time-varying pulse width. That reads as a member of the ModFM / pulse-train / PWM family, not a new primitive. Its only distinctive property is the exact modular self-duality (q ↔ q′ swaps the "pulse" and "spectrum" descriptions). That is a property of the Gaussian, not a new sound-generation mechanism.
- Complex nome |q|<1 with arg(q) ≠ 0 adds a quadratic phase n²·arg(q) across harmonics. In time this is chirp / dispersion (Talbot-effect-like fractional revivals at rational τ). That is an interesting angle, but it is equivalent to all-pass quadratic-phase dispersion of a Gaussian pulse train, which is known (dispersive all-pass "chirp" filters). Not searched specifically. Gap.

### Gaps
- No search done for "Talbot effect" audio or quadratic-phase harmonic dispersion synthesis.
- Pulsar synthesis (Roads, Microsound, 2001) and FOF (Rodet) as Gaussian- or exponential-pulse-train prior art are cited from knowledge only. Not fetched.

## Overall verdict (adversarial)
- Complex-path argument for elliptic functions: anticipated in kind by Cafagna-Vicinanza elliptic wave terrain (2002/2004). The "imaginary period = non-oscillating" premise is false (DLMF 22.6: the imaginary direction is another oscillation with poles).
- Time-varying modulus with pitch-preserving K-normalization, including the sine→tanh degenerate limit: Huber, US 7,580,473 (2003 priority), communications.
- Audio-rate nome modulation of θ3: a Gaussian-weighted harmonic series or Gaussian pulse-train width modulation, close cousin of ModFM. It fails the "not a renaming" bar.
- Verdict: none of the elliptic/theta variants examined passes the user's "alien math, not a combination or renaming" bar. The closest unexplored corner is complex nome (quadratic harmonic phase / Talbot revivals), but it maps onto known dispersion filtering.
