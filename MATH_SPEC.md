# CB-SPMP v2.2 Mathematical Specification
**Chebyshev–Bessel / Shifted-Legendre Spectral Pullback & Moment Projection**

## 1. Continuous-Time Shifted-Legendre Brickwall Projection
Let base output sample rate be $f_s$ (e.g., $48\text{ kHz}$) and internal $2\times$ rate be $f_{s,2} = 2 f_s$ ($96\text{ kHz}$, period $T_2 = 1/f_{s,2}$). Given a continuous-time oscillator signal $y(t) = f(\phi(t))$, exact continuous-time antialiasing prior to $2 f_s$ sampling is the convolution:
$$y_{2\times}[n] = \int_{-L/2}^{L/2} h(\tau)\, f\!\big(\phi((n - \tau)T_2)\big)\,d\tau$$
where $L = 16$ ($t \in [-8, +8]$) and $h(t)$ is the Kaiser-windowed sinc kernel ($f_c = 0.415$, $\beta = 12.2$):
$$h(t) = 2 f_c \, \operatorname{sinc}(2 f_c t) \, \frac{I_0\!\left(\beta \sqrt{1 - (t / 8)^2}\right)}{I_0(\beta)}, \qquad \operatorname{sinc}(x) = \frac{\sin(\pi x)}{\pi x}$$

Projecting $h(m - 8 + u)$ ($m \in \{0,\dots,15\}$, $u \in [0, 1]$) onto the $L^2([0,1])$-orthogonal **Shifted Legendre Basis** $P_d^*(u) = P_d(2u - 1)$ ($d \in \{0,\dots,7\}$, $\int_0^1 P_j^*(u) P_k^*(u)\,du = \frac{\delta_{jk}}{2k+1}$):
$$A_{m, d} = \frac{\tilde{A}_{m, d}}{\sum_{r=0}^{15} \tilde{A}_{r, 0}}, \qquad \tilde{A}_{m, d} = (2d + 1) \int_0^1 h(m - 8 + u)\, P_d(2u - 1)\,du$$

Each $2\times$ sample interval $[n-1, n]$ reduces **any** continuous-time waveform and modulation trajectory to a single 8-element moment vector:
$$\mu_d^{(n)} = \int_0^1 P_d(2u - 1)\, f\big(\phi_n(u)\big)\,du, \qquad d \in \{0, \dots, 7\}$$
followed by the transposed register-ring update ($y_{2\times}[n - 8] = \sum_{m=0}^{15} \sum_{d=0}^{7} A_{m, d}\, \mu_d^{(n - 15 + m)}$) and a 127-tap (32 odd-pair, $\beta = 12.7$) linear-phase halfband polyphase decimator to $1\times$ rate.

## 2. $C^2$ Catmull–Rom Quartic Intra-Sample Phase Trajectory
Given the 4-point signed instantaneous frequency stencil $(\omega_{n-2}, \omega_{n-1}, \omega_n, \omega_{n+1})$ in cycles per $2\times$ tick ($\omega < 0$ represents reverse Thru-Zero rotation), centered on $v = u - \frac{1}{2} \in [-\frac{1}{2}, +\frac{1}{2}]$:
$$\omega(v) = \omega_{\text{mid}} + \alpha_1 v + \frac{1}{2}\alpha_2 v^2 + \frac{1}{6}\alpha_3 v^3$$
$$\omega_{\text{mid}} = \frac{9(\omega_{n-1} + \omega_n) - (\omega_{n-2} + \omega_{n+1})}{16}, \qquad \alpha_1 = \frac{27(\omega_n - \omega_{n-1}) - (\omega_{n+1} - \omega_{n-2})}{24}$$
$$\alpha_2 = \frac{(\omega_{n+1} + \omega_{n-2}) - (\omega_n + \omega_{n-1})}{2}, \qquad \alpha_3 = (\omega_{n+1} - \omega_{n-2}) - 3(\omega_n - \omega_{n-1})$$

Exact analytical integration over $v \in [-\frac{1}{2}, +\frac{1}{2}]$ preserves total phase area without drift:
$$\Delta\phi_n = \int_{-1/2}^{1/2} \omega(v)\,dv = \omega_{\text{mid}} + \frac{\alpha_2}{24}, \qquad \phi_{\text{mid}} = \phi_{n-1} + \frac{\Delta\phi_n}{2} - \frac{\alpha_1}{24} - \frac{\alpha_3}{1920}$$
$$\phi(v) = \phi_{\text{mid}} + \omega_{\text{mid}} v + \frac{1}{2}\alpha_1 v^2 + \frac{1}{6}\alpha_2 v^3 + \frac{1}{24}\alpha_3 v^4$$

For root-finding on piecewise-analytic waveforms, the 3-point endpoint-and-midpoint-exact quadratic matching $\phi_q(0) = \phi_{\text{start}}$, $\phi_q(1/2) = \phi_{\text{mid}}$, $\phi_q(1) = \phi_{\text{end}}$ is:
$$\phi_q(u) = \phi_{\text{start}} + q_{\omega 0} u + \frac{1}{2} q_\alpha u^2, \qquad q_{\omega 0} = -3\phi_{\text{start}} + 4\phi_{\text{mid}} - \phi_{\text{end}}, \quad q_\alpha = 2\phi_{\text{start}} - 4\phi_{\text{mid}} + 2\phi_{\text{end}}$$

## 3. Orthogonality Fast-Path & Exact Bonnet Antiderivatives
### Theorem 3.1 (Degree-4 Vanishing on Wrap-Free Ticks)
Whenever $\phi(v)$ remains within a single smooth polynomial branch of degree $\le 1$ in $\phi$ (sawtooth ramp, single triangle slope, or constant/linear PAM pulse plateau) across $u \in [0, 1]$, $f(\phi(v))$ is a polynomial of degree $\le 4$ in $\xi = 2v \in [-1, 1]$:
$$f(\phi(\xi/2)) = b_0 + b_1 \xi + b_2 \xi^2 + b_3 \xi^3 + b_4 \xi^4$$
By Legendre orthogonality, $\mu_5 = \mu_6 = \mu_7 = 0$ identically, and:
$$\mu_0 = b_0 + \frac{1}{3}b_2 + \frac{1}{5}b_4, \quad \mu_1 = \frac{1}{3}b_1 + \frac{1}{5}b_3, \quad \mu_2 = \frac{2}{15}b_2 + \frac{4}{35}b_4, \quad \mu_3 = \frac{2}{35}b_3, \quad \mu_4 = \frac{8}{315}b_4$$

### Theorem 3.2 (Apex-Split Monotonic Decomposition & Bonnet Polynomials)
When discontinuities or slope corners occur inside $(0, 1)$, we partition $[0, 1]$ at the analytical zero-velocity turning point $u^* = -q_{\omega 0}/q_\alpha$ (whenever $u^* \in (0, 1)$) so $\phi_q(u)$ is strictly monotonic on each sub-arc. Crossing timestamps $\phi_q(u_k) = c_{\text{target}}$ are solved without subtractive cancellation via the Citardauq switch:
$$\Delta = c_{\text{target}} - \phi_0, \qquad D = \sqrt{\max(0,\, q_{\omega 0}^2 + 2 q_\alpha \Delta)}, \qquad \sigma = \operatorname{sgn}(\phi_b - \phi_a)$$
$$u_k = \begin{cases} \dfrac{2\Delta}{q_{\omega 0} + \sigma D} & \text{if } \sigma q_{\omega 0} \ge 0 \\[8pt] \dfrac{-q_{\omega 0} + \sigma D}{q_\alpha} & \text{if } \sigma q_{\omega 0} < 0 \end{cases}$$
On each smooth sub-segment $[u_j, u_{j+1}]$ where $f(\phi_q(u)) = c_0 + c_1 u + c_2 u^2$, the exact moment contribution is:
$$\Delta \mu_d = \sum_{r=0}^{2} c_r \Big(I_d^{(r)}(u_{j+1}) - I_d^{(r)}(u_j)\Big), \qquad I_d^{(r)}(u) \triangleq \int_0^u t^r P_d(2t - 1)\,dt$$
where $I_d^{(r)}(u)$ is an exact polynomial of degree $d + r + 1 \le 10$ in $x = 2u - 1 \in [-1, 1]$ with rational coefficients.

## 4. Complex Thru-Zero Self-Modulation & Symplectic 2-Op Cross-Modulation
### 4.1 Lorentz-Bounded Strang-Split Inertial Self-TZFM
First-order zero-delay feedback $\dot{\phi} = \omega_c + \beta f(\phi)$ cannot cross $\dot{\phi} = 0$ (it locks onto the equilibrium $\sin\phi = -\omega_c/\beta$), while explicit $z^{-1}$ feedback $\omega_n = \omega_c + \beta y_{n-1}$ bifurcates into Nyquist chaos at high $\beta$. Introducing reactive angular momentum $p \in \mathbb{R}$ with damping time $\tau_d$ (in $2\times$ ticks) and relativistic Nyquist velocity ceiling $\Omega_{\max} < 0.5$ cycles/tick:
1. $p_{n+1/2} = \gamma_d p_n + (1 - \gamma_d)\, \beta_{\text{self}}\, f_{\text{raw}}(\phi_n)$, where $\gamma_d = e^{-1/(2\tau_d)}$
2. $\omega_{n+1/2} = \omega_c(t_{n+1/2}) + \dfrac{p_{n+1/2}}{\sqrt{1 + (p_{n+1/2} / \Omega_{\max})^2}}$
3. $\phi_{\text{probe}} = \phi_n + \omega_{n+1/2}$
4. $p_{n+1} = \gamma_d p_{n+1/2} + (1 - \gamma_d)\, \beta_{\text{self}}\, f_{\text{raw}}(\phi_{\text{probe}})$
5. Feed $\omega_{n+1} = \omega_c(t_{n+1}) + \dfrac{p_{n+1}}{\sqrt{1 + (p_{n+1}/\Omega_{\max})^2}}$ directly into `C2PhaseState::step`!

Because $|\omega - \omega_c| < \Omega_{\max}$ strictly for all $p \in (-\infty, +\infty)$, Nyquist runaway is mathematically impossible at any $\beta_{\text{self}} \in [0, 1000]$, while kinetic inertia $p$ carries the single operator cleanly backwards through $\omega = 0$ into negative frequencies!

### 4.2 Symplectic Störmer–Verlet 2-Operator Cross-TZFM (+ Optional Mutual Hard Sync)
For two cross-coupled Thru-Zero FM operators ($A \leftrightarrow B$) with base frequencies $\omega_{A,0}, \omega_{B,0}$ and signed thru-zero modulation depths $\beta_{B\to A}, \beta_{A\to B}$:
1. Half-step Op A phase: $\phi_A^{n+1/2} = \phi_A^n + \frac{1}{2}\big(\omega_{A,0} + \beta_{B\to A}\, g_B(\phi_B^n)\big)$
2. Full-step Op B instantaneous frequency at midpoint: $\omega_B^{n+1} = \omega_{B,0} + \beta_{A\to B}\, g_A(\phi_A^{n+1/2})$ $\to$ render Op B tick (and extract Op B sync triggers if syncing $B \to A$).
3. Full-step Op A instantaneous frequency: $\omega_A^{n+1} = \omega_{A,0} + \beta_{B\to A}\, g_B(\phi_B^{n+1})$ $\to$ render Op A tick.
The Störmer–Verlet map has unit Jacobian determinant ($\det \frac{\partial(\phi_A^{n+1}, \phi_B^{n+1})}{\partial(\phi_A^n, \phi_B^n)} = 1$), conserving phase-space area without implicit Newton–Raphson root bifurcation.
