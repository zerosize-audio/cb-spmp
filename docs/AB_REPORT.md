# A/B listening files

Rendered by `cargo run --release --bin render_ab` at 48 kHz, 32-bit float. Per case: `NN_slug_A_….wav`,
`NN_slug_B_….wav` and `NN_slug_AB.wav` (A, 0.4 s of silence, B). Both sides of a case share one gain,
so level differences between A and B are real.

The analog preset used by every analog side: reset time 15 µs with first-order HF trim, ramp curvature k = 0.5, threshold jitter 3e-4 cycles, thru-zero mismatch 0.8 % and offset 0.6 Hz, drift 3 cents RMS. The sine output is a pure sine of the core phase (the triangle shaper is an option, heard only in case 04's C side).

## Basic waves: ideal core (A) against analog core (B)

### 01 Saw, bass line

- `01_saw_bass_A_ideal.wav`: ideal core (the engine as it was)
- `01_saw_bass_B_analog.wav`: analog core

### 02 Saw, 60 Hz to 6 kHz sweep

- `02_saw_sweep_A_ideal.wav`: ideal core (the engine as it was)
- `02_saw_sweep_B_analog.wav`: analog core

- Pitch of the analog core against nominal, from the reset time after the first-order trim: -0.38 cents at 1 kHz, -3.4 at 3 kHz, -12.8 at 6 kHz. Untrimmed it would be 26 cents flat at 1 kHz.

### 03 Pulse with slow PWM

- `03_pulse_pwm_A_ideal.wav`: ideal core (the engine as it was)
- `03_pulse_pwm_B_analog.wav`: analog core

### 04 Sine: ideal (A), analog core (B), analog core through a triangle shaper (C)

- `04_sine_A_ideal.wav`: ideal core (the engine as it was)
- `04_sine_B_analog.wav`: analog core, sine output: a pure sine of the core phase, with the core's drift and offset
- `04_sine_C_shaper.wav`: the option: the core's triangle through a differential-pair shaper (drive 1.5), as a triangle-core VCO makes its sine

- B's sine has no harmonics of its own: it differs from A in pitch only (drift, offset, reset-time flattening).
- C, the shaped sine's harmonics relative to its fundamental: 3rd -37.4 dB, 5th -39.9 dB, 7th -46.5 dB (no even harmonics).

### 05 Seven-voice unison saw (stereo)

- `05_unison7_A_ideal.wav`: seven ideal saws at fixed detunes: the beating repeats exactly
- `05_unison7_B_analog.wav`: seven analog cores at the same detunes and start phases, each with its own drift and jitter

### 06 Saw with two sub-octaves and an octave up from one core

- `06_sub_stack_A_ideal.wav`: four ideal oscillators at ratios 1, 1/2, 1/4 and 2 on one frequency law
- `06_sub_stack_B_analog.wav`: one analog core: the sub-octaves are flip-flops clocked by its resets, the octave up is its ramp read at twice the phase

## Sync

### 07 Hard sync sweep

- `07_hard_sync_A_ideal.wav`: ideal core (the engine as it was)
- `07_hard_sync_B_analog.wav`: analog core

### 08 Hard sync (A) against soft sync (B), both analog

- `08_soft_sync_A_hard.wav`: analog core, hard sync: every leader pulse resets the follower
- `08_soft_sync_B_soft.wav`: analog core, soft sync: a pulse resets the follower only within the last 35 % of its ramp, so it locks to whole ratios and steps between them

### 09 Hard sync (A) against half-way reset (B), both analog

- `09_partial_sync_A_hard.wav`: analog core, hard sync
- `09_partial_sync_B_half.wav`: analog core, every pulse resets the ramp half-way to zero

## Frequency and phase modulation

### 10 Saw, thru-zero FM with rising index

- `10_saw_tzfm_A_ideal.wav`: ideal core (the engine as it was)
- `10_saw_tzfm_B_analog.wav`: analog core

### 11 Two-operator FM bells, ratio 3.5

- `11_fm_bell_A_ideal.wav`: ideal: sine coupling, ideal saws and sines
- `11_fm_bell_B_analog.wav`: analog: shaped-triangle sines as the coupling signal, thru-zero mismatch and offset, reset-time flattening inside the loop, per-VCO drift, saws with their reset edge

- CPU for 5 s of audio, one core of a shared cloud machine: ideal 2.9 s, analog 6.8 s.

### 12 Exponential FM: pitch centre drifting (A) against held (B)

- `12_expo_fm_centre_A_plain.wav`: exponential FM of a 220 Hz saw by a 55 Hz sine, index rising to 2.2 (±3.2 octaves): the mean frequency climbs with the index
- `12_expo_fm_centre_B_centred.wav`: the same with the frequency scaled by 1/I0(index): the mean frequency stays at 220 Hz

- At the end of A the mean frequency is I0(2.2) = 2.629 times 220 Hz, 16.7 semitones sharp; in B it is 220 Hz throughout.

### 13 One modulator into the FM input (A) and the PM input (B)

- `13_fm_vs_pm_A_fm.wav`: the modulator into the frequency input (deviation to 330 Hz): its slow 0.4 Hz component bends the pitch by up to 165 Hz
- `13_fm_vs_pm_B_pm.wav`: the same modulator into the phase input (index to 1.5 cycles): the slow component only shifts the phase, and the pitch holds

## Sampled modulation input

### 14 Modulator as a formula (A) against the same modulator as 48 kHz samples (B)

- `14_sampled_null_A_formula.wav`: a 220 Hz saw, FM (deviation rising to 2.5 kHz) by a 1 kHz + 7.3 kHz modulator given as a formula
- `14_sampled_null_B_samples.wav`: the same modulator given as 48 kHz samples through the band-limited input (K = 24)
- `14_sampled_null_diff.wav`: A minus B at the same gain

- Kernel half-width K = 16 samples (0.33 ms of input delay): the two outputs agree to 79.5 dB (20 Hz – 19 kHz).
- Kernel half-width K = 24 samples (0.50 ms of input delay): the two outputs agree to 125.5 dB (20 Hz – 19 kHz).
- Kernel half-width K = 32 samples (0.67 ms of input delay): the two outputs agree to 187.8 dB (20 Hz – 19 kHz).

### 15 A drum loop as FM source: sample-and-hold (A) against band-limited input (B)

- `15_external_audio_fm_A_hold.wav`: a 180 Hz sine, FM (deviation 1.4 kHz) by a drum loop given as 48 kHz samples, each sample held for its period
- `15_external_audio_fm_B_bandlimited.wav`: the same samples through the band-limited input (K = 24)
- `15_external_audio_fm_modulator.wav`: the drum loop itself

- Against the K = 64 reconstruction of the same samples: sample-and-hold 33.3 dB, band-limited input (K = 24) 106.2 dB. The hold's half-sample delay is part of its error.

## Output chains

### 16 Self-FM through an external loop: standard chain (A), low-latency chain (B), no delay (C)

- `16_feedback_loop_A_standard.wav`: a sine fed back into its own FM input through a 6 kHz low-pass, index rising to 3.2: standard output chain and input (K = 24)
- `16_feedback_loop_B_lowlatency.wav`: the same loop on the low-latency chain, input with K = 4 for the loop's 6 kHz band
- `16_feedback_loop_C_nodelay.wav`: the same loop with no delay at all (the low-pass solved inside the oscillator's ODE): what an analog patch does

- Loop delay in A: 71.5 samples of output chain + 24 of input reconstruction = 1.99 ms.
- Loop delay in B: 9.1 samples of output chain (at 1 kHz) + 4 of input reconstruction = 0.27 ms.
- Pitch shift the feedback causes over the last second (index times the mean of the output; the low-pass passes the mean unchanged): A +50 Hz, B -99 Hz, C (no delay) -99 Hz.
- Low-latency chain, measured: group delay 18.11 / 19.35 / 26.04 ticks at 1 / 10 / 19 kHz (standard chain: 143 at every frequency); passband flat to 1e-4 dB to 19 kHz; worst fold-in to the audio band -197 dB (standard: -202 dB).
- Its accuracy, measured on the chain's linear-phase twin (the same amplitude response to 2e-11, so the same aliasing; a constant delay, so it can be compared sample by sample) against the standard chain, 20 Hz – 19 kHz:
- A saw under thru-zero FM (911.3 Hz, deviation 9 kHz at 2741.9 Hz): 193.8 dB. The shootout's sinc-BLEP scores 78.4 dB on its thru-zero FM saw (case 1).
- A static saw at 1244.5 Hz: 194.6 dB. The shootout's sinc-BLEP scores 105.1 dB on its static saw (case 9).
- A triangle under thru-zero FM (523.3 Hz, deviation 6 kHz at 1871 Hz): 192.9 dB. The shootout's sinc-BLEP scores 78.2 dB on its thru-zero FM triangle (case 6).

### 17 Four-operator FM stack: standard (A) against economy tier (B)

- `17_eco_tier_A_standard.wav`: a four-operator FM stack (ratios 1 : 2 : 3.51 : 5.015) on an eight-note sequence, standard tier
- `17_eco_tier_B_eco.wav`: the same on the economy tier: one collocation piece per tick, defect bound 1e7; the same output chain

- This FM stack: economy tier within 228.9 dB of the standard tier (20 Hz – 19 kHz); CPU 2.68 s against 4.76 s for 4 s of audio (1.8x).
- A cross-modulating saw pair (index to 2): within 232.2 dB; CPU 1.27 s against 2.36 s (1.9x).
- These timings were taken single-threaded on a shared 4-core cloud machine.

## Coupled-mode voice

### 18 Exceptional-point loops driven too hard: unbounded (A) against bounded gain (B)

- `18_coupled_gain_A_unbounded.wav`: two coupled saws at 220 Hz driven round the exceptional point 4 times a second, gain/loss peaking at 6 times the coupling
- `18_coupled_gain_B_budget.wav`: the same gesture with the gain/loss through `control::GainBudget`

- Conditioning, measured as in the README: 1e-13 is added to the state at five points round a loop, and the change of the output is given relative to the signal (the worst of the five).
- The shootout's loop (gain/loss peaking at 1.1 times the coupling, 2π∫γ dt = 35 nepers per loop): -202 dB.
- A, gain/loss peaking at 6 times the coupling, no limit (188 nepers per loop): -208 dB.
- B, the same request through a gain budget (G_max = 20 nepers, leak 0.25 s; 32 nepers applied per loop): -204 dB.
- So this render is well conditioned with or without the budget: it keeps the amplitudes' norm at 1 inside the ODE (the output depends only on their ratio), and in that form the flow contracts onto the winning mode. The budget is not needed for accuracy here; what it changes is the sound, by limiting how hard the gesture can drive the pair.

## Multi-VCO cross-modulation: ideal (A) against analog (B)

### 19 Two VCOs cross-modulating (stereo)

- `19_cross_pair_A_ideal.wav`: ideal: sine coupling, ideal saws and sines
- `19_cross_pair_B_analog.wav`: analog: shaped-triangle sines as the coupling signal, thru-zero mismatch and offset, reset-time flattening inside the loop, per-VCO drift, saws with their reset edge

- CPU for 6 s of audio, one core of a shared cloud machine: ideal 4.5 s, analog 9.3 s.

### 20 Three-VCO ring, locking and unlocking (stereo)

- `20_ring3_A_ideal.wav`: ideal: sine coupling, ideal saws and sines
- `20_ring3_B_analog.wav`: analog: shaped-triangle sines as the coupling signal, thru-zero mismatch and offset, reset-time flattening inside the loop, per-VCO drift, saws with their reset edge

- CPU for 6 s of audio, one core of a shared cloud machine: ideal 8.3 s, analog 12.1 s.

### 21 Four VCOs, full modulation matrix (stereo)

- `21_matrix4_A_ideal.wav`: ideal: sine coupling, ideal saws and sines
- `21_matrix4_B_analog.wav`: analog: shaped-triangle sines as the coupling signal, thru-zero mismatch and offset, reset-time flattening inside the loop, per-VCO drift, saws with their reset edge

- CPU for 8 s of audio, one core of a shared cloud machine: ideal 11.4 s, analog 16.5 s.

### 22 Six VCOs: four-VCO matrix driving a synced, FM'd saw and a PWM bass with sub (stereo)

- `22_six_vco_A_ideal.wav`: ideal: the four-VCO matrix of case 21, plus a saw at 2.5x the root hard-synced to VCO 1 and thru-zero FM'd by VCO 3, plus a pulse an octave down with its width driven by VCO 4 and a sub-octave square
- `22_six_vco_B_analog.wav`: the same patch on analog cores: reset times, curved ramps, jitter, thru-zero mismatch, shaped sines, six independent drifts

