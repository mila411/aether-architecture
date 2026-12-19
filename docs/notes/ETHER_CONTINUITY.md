# Who saw the light after we removed the grains?

[Overlay two pasts](../continuity/index.html#birth) · [Light from before division](../continuity/index.html#self) · [Reproduce all 20 tables](../continuity/README.md) · [Motion in Rust](../../research/aether-sea/src/continuity.rs) · [Previous contact experiment](ETHER_RESONANCE.md)

**Prepare one world with a single observer and another with two from the beginning. At time 16, one aperture in either world reads `1.85931, 3.68325, 2.59796`.** The other receives the values with the ends exchanged. At time 8 the two histories could still be distinguished. Neither world has a field for the identity of a predecessor.

We asked four questions.

| Question | Result in this model |
|---|---|
| Can a concentration grow without persistent grains? | One bright peak became two even after removing stored strain. A perfectly uniform field stayed uniform. |
| Can the two recognize the light they emitted before division? | Without external illumination, both sometimes succeeded and sometimes disagreed. They also reported a direction for initially unbiased light. |
| How do they read an earlier illumination? | Applying the old rule to each aperture gave opposite orders. Reading both simultaneously recovered the sequence for a short time. |
| How much of the earlier observer is each one? | Two reconstructions preserve the same total flux and light yet give different origins. Identity requires an extra convention. |

An observer here is a concentration of motion that emits and gives an output sensitive to the surrounding light. Perception means the ability to distinguish histories by this output. We make no claim about awareness, introspection or a first-person perspective.

## 1. What remains

The [earlier `Grain`](../../research/aether-sea/src/origin/resonance.rs) could retain spin and vibrations between contacts without recognizing its partner. The laboratory still chose who arrived at the next encounter.

[The new `Motion`](../../research/aether-sea/src/continuity.rs) carries Fourier coefficients of the intensity of motion over internal rotation phase $\phi$ and the selected constitutive law. Write this intensity as $\rho$. The default `Response::Instant` also dispenses with independent stored strain. No list or count of grains, name, partner, position, division time, ancestry or light log enters. The laboratory finds peaks afresh in each distribution and cannot feed them back into the update. `bare` extracts the coefficients every 0.05, rebuilds the field and continues.

Important assumptions remain. Phase is periodic. Every point shares an ordering, orientation and notion of proximity. Global harmonics act immediately at each phase. Integration has a common time. Readout has a width and sensitivity. We dispense with a physical spatial mesh while retaining an ordered phase circle. Compatibility with [random encounters](ETHER_ORIGIN.md) or [asynchronous updates](ETHER_FRAMES.md) remains untested.

### What the sources support

- [Huygens, Treatise on Light, chapter I, English translation pp. 3–4 and 16](https://www.gutenberg.org/files/14725/14725-h/14725-h.htm) distinguishes the advance of light from the transport of its material particles. This suggests asking what can be passed on as motion. Huygens retained particles. Removing their persistence is our departure.
- [W. Thomson, On Vortex Atoms](https://www.cambridge.org/core/journals/proceedings-of-the-royal-society-of-edinburgh/article/abs/4-on-vortex-atoms/12A04500F99264C9BFB6B029DF7F798E) offers a precedent for thinking about matter as vortical motion in a perfect fluid. We assume no topological conservation of vortex filaments for these peaks. Our law includes diffusion.
- [Vlasov, Komarov and Pikovsky, equation 7 and appendix A](https://arxiv.org/pdf/1411.3204) motivate coupling by the first two harmonics and phase diffusion. We omit integration over different natural frequencies and take density as primitive. The signs of the coefficients, response, emission and detector belong to this experiment.
- Following [Keim and colleagues on memory in matter](https://arxiv.org/abs/1810.08587), we separate writing, reading and partial erasure. [Personal Identity, section 5 on fission](https://plato.stanford.edu/entries/identity-personal/) motivates the distinction between continuity and a unique identity after division.

The model uses dimensionless parameters. It contains no observation of a real luminiferous aether, imposed physical light speed or relativistic correction.

## 2. Advancing only the motion

Set $\int\rho\,d\phi/(2\pi)=1$. The complex moment $Z_m$ measures the orientation and degree of phase alignment at harmonic order $m$.

$$
Z_m=\int_0^{2\pi} e^{im\phi}\rho(\phi)\frac{d\phi}{2\pi},
\qquad
Z_{-m}=\overline{Z_m},\quad Z_0=1.
$$

$$
\partial_t\rho=-\partial_\phi J,\qquad J=\rho v-D\partial_\phi\rho,
\qquad
v=\Omega+\operatorname{Im}\left(U_1e^{-i\phi}+U_2e^{-2i\phi}\right).
$$

$$
U_1=(K_1+f+i b) Z_1,\qquad U_2=K_2 Z_2.
$$

Use $D=0.1,\ \Omega=1,\ K_1=2$. External illumination acts through $f$ on concentration and $b$ on rotation. Both normally vanish. We compare three choices of $K_2$.

| Response | $K_2$ | State carried forward |
|---|---|---|
| `Instant` | $-16\lvert Z_1\rvert^4$ | Harmonics alone |
| `Delayed` | $-16q^2$ with $\dot q=(\lvert Z_1\rvert^2-q)/8$ | Harmonics and one global strain $q$ |
| `Constant` | Main control $-6$ | Harmonics alone |

The instantaneous law tests the limit in which strain follows the first harmonic immediately. The first harmonic aligns phases. Starting at $\rho=1+0.02\cos\phi$, small $Z_1$ grows at linear rate $K_1/2-D=0.9$ in the rotating frame. Alignment strengthens the opposing second harmonic. Centre a symmetric distribution at $\phi=0$. The slope of relative velocity there is $-K_1 Z_1-2K_2 Z_2$. A positive slope drives nearby motion out to both sides. Diffusion also acts, so the slope alone cannot count peaks.

Integrate the following system. Set moments beyond the cutoff to zero and apply mean rotation outside the stages by multiplying by $e^{im\Omega\Delta t}$.

$$
\dot Z_m=(im\Omega-Dm^2)Z_m+
\frac{m}{2}\sum_{h=1,2}
\left(U_h Z_{m-h}-\overline{U_h}Z_{m+h}\right).
$$

The default uses 48 positive modes, $\Delta t=0.005$ and fourth-order Runge-Kutta. The conserved total is normalized activity. A mechanical ledger including past sources, fuel and heat would be different. The law includes dissipation and nonlinear coupling. Light is a weak readout of motion. We omit emission recoil, travel time, absorption heat and storage of old photons. The earlier three-colour propagation experiments remain separate.

## 3. One peak, two peaks and a period of invisibility

[Division](../continuity/bare.csv) · [64 varied initial profiles](../continuity/mist.csv) · [Replay the shapes](../continuity/index.html#birth)

A bright domain is a connected interval with $\rho>h$. Only an interval with exactly one maximum yields a single reading. Two maxima above a still-bright valley leave the count unresolved. Tails extend into the dim region. Join intervals across phase zero.

**With identical unlit, strain-free motion, changing the detector changes the apparent lifetime.** Sample spacing is 0.05.

| Gate $h$ | One peak | During division | Two bright regions |
|---|---|---|---|
| 2.5 | First at 4.50 | One interval with two peaks from 5.30 | From 5.45 |
| 2.7 | First at 4.65 | No bright interval from 5.25 through 5.55 | From 5.60 |
| 2.9 | No single-peak sample | Sensitivity reached only after division | From 5.80 |

At 5.35 even the maximum is below 2.7. Equating observational death with destruction of the field would assign different lifetimes to the same motion.

To reduce the influence of starting with a single concentration, vary the amplitudes and phases of the first six harmonics in 16 sets. Run each again with the first harmonic removed exactly. Use a gate of 2.5 through time 16.

| Coupling and preparation | One then two | Two without a single reading | Never bright |
|---|---:|---:|---:|
| Instant, six components | 16 | 0 | 0 |
| Instant, first component zero | 0 | 0 | 16 |
| Constant, six components | 0 | 16 | 0 |
| Constant, first component zero | 0 | 16 | 0 |

In the instantaneous law both couplings vanish at $Z_1=0$. Even at $Z_1=0$ in the constant law, $-\overline{U_2}Z_3/2$ can generate a first harmonic. The result depends on the initial disturbances and allowed couplings. It provides no evidence for breaking exact symmetry. With the second coupling absent in another [delayed control](../continuity/conditions.csv), one peak lasted through 32.

### Does division survive removal of the gate?

[Threshold-free observations](../continuity/shape.csv) · [Central curvature and flux](../../research/aether-sea/src/lab/continuity/shape.rs)

Since the apparent number depends on sensitivity, evolve a symmetric unlit field without calling `islands`. Use the first harmonic direction as origin. Write the relative phase as $x$ and the aligned real coefficients as $r_m$. At each recording the imaginary parts had magnitude below $10^{-10}$.

The central velocity gradient is $-A-2B$ and the second derivative of the distribution is $-2\sum m^2 r_m$, with $A=K_1 r_1$ and $B=K_2 r_2$.

| First positive central value | Velocity gradient | Density curvature |
|---|---:|---:|
| Instant, 48 modes, step 0.005 | 5.020 | 5.290 |
| Instant, 64 modes, step 0.0025, altered phase and spin | 5.0175 | 5.2875 |
| Delayed, 48 modes, step 0.005 | 8.075 | 9.035 |

The centre remained highest for a while after outward velocity began to grow. **In the instantaneous law the centre became a valley at 5.29. At gate 2.5 the two bright regions first separated at 5.45.** Without second harmonic coupling the central curvature remained negative through 96.

The flux in the rotating frame is $J_{\rm rel}=-\rho(A\sin x+B\sin 2x)-D\partial_x\rho$. In a symmetric stationary profile continuity makes the flux constant, and symmetry makes it zero. Integrating gives this candidate, with the denominator averaged over the circle.

$$
\rho_*(x)=\frac{\exp[(A\cos x+\frac{B}{2}\cos 2x)/D]}
{\left\langle\exp[(A\cos x+\frac{B}{2}\cos 2x)/D]\right\rangle}.
$$

For $A>0,\ B<-A/2$ the maxima lie at $x=\pm\arccos[-A/(2B)]$. At time 24 the measured coefficients of the instantaneous law predict $\pm0.76990$ radians. A scan of 2,048 points gives $\pm0.77006$. The maximum discrepancy between distribution and candidate is about $4.8\times10^{-14}$. The advective term alone reaches magnitude 0.891, yet including diffusion leaves maximum relative flux about $2.0\times10^{-14}$. At 5.30 the corresponding profile discrepancy is 0.964. The calculation did not impose the stationary shape. It tests self-consistency of measured coefficients without proving uniqueness or stability.

At 12 replace the distribution once by $\rho\leftarrow1+\eta(\rho-1)$. This intervention shrinks all departures from uniformity while preserving total activity. With $\eta=0.01$ the maximum drops to 1.027. The shallow central valley becomes a peak at 12.995 and a valley again at 17.610. By 96 the twin peaks recover their former height. With $\eta=0$ the field stays uniform. **Formation of the same two peaks again cannot establish that the same two individuals survived.**

## 4. Can light tell us whether one became two?

[Two histories](../continuity/lineage.csv) · [Initial states](../../research/aether-sea/src/lab/continuity/bare.rs)

Call the trajectory that splits `fork`. The `pair` control starts with peaks at $+0.76$ and $-0.76$ radians. Normalize $(1+\cos\phi)^{24}$ to mean one, shift it to each phase and average the two profiles for this control only. Evolve both under identical instantaneous dynamics without illumination. In `pair`, all 481 samples from 0 to 24 contain two intervals and two maxima.

Define $L=(\rho(\phi_*-\delta),\rho(\phi_*),\rho(\phi_*+\delta))$. Here $\phi_*$ is the current peak and $\delta=0.32$. The phase-sensitive apertures have identical orientation and width. The laboratory locates the centre. A and B are reassigned each time in negative and positive order relative to the first harmonic. Each eye receives only the three nonnegative entries of $L$.

| Time | Maximum difference across A’s three bands | At five decimals |
|---:|---:|---|
| 8 | $7.742\times10^{-3}$ | Different |
| 12 | $8.299\times10^{-7}$ | Equal |
| 16 | $8.787\times10^{-11}$ | Equal |

Sampling every 0.05, the last difference in any band on either side occurred at 9.00, 11.15 and 13.00 for three, five and seven decimals respectively. A five-decimal reader holding only the records from 11.20 to 24 gets identical sequences, even if the two exchange readings. Other instruments, active probes and arbitrary precision remain open.

## 5. Which side of my own light was brighter?

[Try 32 pasts](../continuity/index.html#self) · [Light and scores](../continuity/inherit.csv) · [Emission and reading](../../research/aether-sea/src/lab/continuity/inherit.rs)

The target is **the asymmetry in the old peak's own light before division**. Use instantaneous response, no illumination and no stored strain. Perturb the first six harmonics weakly and independently, and vary the spin rate.

The asymmetry between the emitted bands equals that of the two shoulders of $\rho$. Use the aperture of section 4. Early and late designate phase order around the circle.

$$
C = \frac{L_+-L_-}{L_++L_-}.
$$

At the first rise of the original peak through 2.7, classify $C$ above $10^{-5}$ as late and below $-10^{-5}$ as early. Abstain between them. The laboratory keeps the answer for scoring.

Each new eye measures when its own brightness first reaches 3.2, then independently at 3.6. The laboratory searches only intervals with one readable eye or a resolved pair, bisecting between samples under the same law. The apparatus supplies crossing detection and pairing. The separate `recall` process receives no earlier light, run number, partner reading, side or time. Set the central band to the exact trigger level to avoid passing the bisection residual.

### One reading rule for both eyes

Even a symmetric start gives each later peak a large shoulder difference. Its raw sign would produce opposite answers. In a symmetric calibration with initial state $1+0.02\cos\phi$, measure $\lvert C\rvert$ at each brightness. The mean reference $R$ across the two is 0.1442908627502 at 3.2 and 0.1675340436192 at 3.6.

$$
S_i=\operatorname{sgn}(C_i)R-C_i.
$$

Apply the same sign test to $S_i$ as to the earlier $C$. We chose the correction direction after pilot trials 1–24. The rule is external. Each `inherit` run checks both constants against symmetric motion. Evaluate on independent initial conditions 101–132. When the two $C_i$ have opposite signs the references cancel in the average of $S_i$. The laboratory scores that paired quantity separately.

| Trial | Before division | A | B | Joint |
|---|---|---|---|---|
| 101 | Late | Late | Abstain | Late |
| 102 | Late | Early | Late | Abstain |
| 103 | Early | Early | Early | Early |
| 105 | Abstain | Early | Late | Abstain |

These are readings at 3.2. In trial 102 the old asymmetry was $+9.1242\times10^{-5}$. A reached the level at 5.91083 and B at 5.91079. Their signals were $-2.1038\times10^{-5}$ and $+3.8503\times10^{-5}$. The joint value $+8.7323\times10^{-6}$ gives an abstention. Only the laboratory with the answer key knows which one got it right.

**31 of 32 trials had a measurable old direction.** Both were correct in 11, one correct and one undecided in 12, one correct and one reversed in 7, one wrong and one undecided in 1. Trial 105 is the remaining case.

| Reading at 3.2 | Correct | Wrong | Abstain |
|---|---:|---:|---:|
| A alone | 20 | 4 | 7 |
| B alone | 21 | 4 | 6 |
| Compare both level crossings afterwards | 24 | 0 | 7 |

Both readings come from the same field. They are correlated. **At 3.6 all abstained**, even with two brighter peaks still present. A different threshold changes the useful window.

### Can they remember a bias that never existed?

- Repeat with the initial distribution reflected symmetrically about the first harmonic. All pre-division readings abstain. At 3.2 **44 of 64 individual readings** assign a nonexistent direction. Joint readings all abstain. A single symmetric shape used to fix $R$ cannot cancel every other symmetric profile’s shoulder bias.
- Vary diffusion between 0.099 and 0.101 using the same $R$. The symmetric controls yield 62 / 64 false directions. Across the 31 naturally perturbed trials, individual scores total 31 correct, 30 wrong and 1 abstention. Joint reading still gives 24 correct and 7 abstentions. The conditions are narrow.
- Reflecting the initial profile and reversing spin exchanged A and B and reversed the signs. Halving both integration and crossing-search intervals and increasing 48 modes to 64 left every classification unchanged.

We have detected correlation with an earlier optical feature. The same preparation could cause both the old and new asymmetries. Success alone cannot locate a personal memory in one eye rather than in the surrounding motion. We next control the order of illumination. Section 7 changes where the disturbance is allowed to remain.

## 6. Reading light from before the division

[Vary the two readings](../continuity/index.html#light) · [Three intensities](../continuity/sight.csv) · [A light-only process](../../research/aether-sea/src/lab/continuity/optics.rs)

The delayed law lengthens the observation window. It has one shared delay with no owner. Unlit, with gate 2.7, the first single bright domain appears at 4.50, two maxima at 9.05, and separate domains at 10.45. Holding the first harmonic direction fixed gives the same times. These [records use a 0.05 interval](../continuity/conditions.csv). The [life table](../continuity/life.csv) samples every 0.125 and detects the changes a little later.

While one peak remains, drive $7.25\le t<7.50$ with $b=+2$ and $8.50\le t<8.75$ with $b=-2$. Compare this forward history with both signs reversed and with no drive. The driven pair have identical absolute amplitudes and durations. Illumination is a torque on spin without an address. Propagation of individual waves is omitted.

### One reading at a time

For the shoulders $L_-,L_+$ use $C=(L_+-L_-)/(L_++L_-)$. Calibrate immediately after the last illumination before division. Positive means forward, negative reverse, and $\lvert C\rvert\le10^{-5}$ undecided.

| Forward preparation and controls | $C$ | Same rule as before division |
|---|---:|---|
| Single eye at 8.75 | +0.08819954 | Forward |
| A at 12 | +0.15954230 | Forward |
| B at 12 | −0.15961571 | Reverse |
| Unlit A at 12 | +0.15959846 | False forward |
| Unlit B at 12 | −0.15959846 | False reverse |

Only one answer agrees, yet the same directions appear without illumination. Different slopes on the inside and outside of each peak give almost opposite asymmetries. This provides no reason to select A as the rightful successor.

### Reading both together

For opposite signs of $C$ take the equal-weight combination $S=-(C_A+C_B)/2$. Calibration on paired records supplies the reversal of sign. The laboratory chooses the correct pair and instant. `listen` receives neither time nor side labels. Swapping records leaves the result unchanged. Matching signs give an abstention.

Under forward illumination $S$ is $+3.910\times10^{-4}$ at 11, $+3.671\times10^{-5}$ at 12 and $+3.280\times10^{-6}$ at 13. At 13 the individual readings still strongly disagree but the residual falls below threshold.

See [all 960 rows under varied conditions](../continuity/blind.csv) and [scores by rule](../continuity/scores.csv). Vary initial amplitude, phase, spin, diffusion, illumination strength and observation time in 40 sets. Reserve 8 for individual comparison. For each of the other 32 run forward, reverse and unlit cases. Several time windows sample each trajectory, so 960 rows do not constitute 960 independent trials.

| Time window | Individual correct | Simultaneous correct | Joint errors | Joint abstentions | False unlit readings |
|---|---:|---:|---:|---:|---:|
| 11.25–11.75 | 64 / 128 | 64 / 64 | 0 | 0 | 0 / 32 |
| 12.25–12.75 | 64 / 128 | 34 / 64 | 0 | 30 | 0 / 32 |
| 13.25–13.75 | 64 / 128 | 0 / 64 | 0 | 64 | 0 / 32 |
| 14.25–14.75 | 64 / 128 | 0 / 64 | 0 | 64 | 0 / 32 |

This table uses no later drive and a floor of $10^{-5}$. Lowering the floor to $10^{-7}$ gives 64 correct even in the third window. The reading rule sets part of the lifetime. Here we threshold the combined residual. Section 4 quantized the individual bands first.

- **A different partner.** Even in the first window, substituting someone from another trial with the same order yields 32 correct and 32 wrong. All 32 unlit pairs give false positives.
- **A different instant.** In the [timing experiment](../continuity/timing.csv) move A alone from 12 to 12.025 under forward illumination. The result $S=-1.043\times10^{-5}$ reads as reverse. The same offset gives reverse without illumination.
- **Later light.** Add a weak torque during $10.75\le t<11$. The first window still yields 64 / 64 correct on illuminated cases but 10 of 32 previously unlit pairs report an order.
- **An individual three-band match.** With no side or time, take the nearest example across all times and both sides of the 8 calibration sets. In the first window this yields 58 correct, 48 wrong, 22 abstentions and 52 / 64 unlit errors. This tests one individual rule.

### Without laboratory pairing

[Direct integration of emission](../continuity/radiation.csv) dispenses with counting and equally weighting the peaks. Set $P=(\rho-h)_+$ at every phase and split it into $P_\pm=P L_\pm/(L_-+L_+)$ by the shoulder ratio. Integrate each band over phase and divide the received difference by the sum. This assumes simultaneous mixing from all phases. It requires no pairing and works even during partial separation.

For the forward history this broad receiver gives $+0.04400$ at 8.75, $+7.499\times10^{-5}$ at 11 and **$-6.685\times10^{-6}$** at 12. The last value is unresolved at $10^{-5}$ and reverse at $10^{-6}$. Keeping the original sign convention, greater precision can produce a wrong answer. Agreement on a common signal and correct recall of the past require different tests.

## 7. Was the history in the eye or around it?

[Choose where the bias remains](../continuity/index.html#past) · [Spectral intervention](../continuity/location.csv) · [Independent finite volumes](../continuity/local_grid.csv)

Return to instantaneous response without stored strain. During the brief single-eye interval illuminate in forward or reverse order at 4.90–4.95 and 5.00–5.05. Use gate 2.5. At 5.05 retain selected parts of the asymmetry about the current first harmonic.

$$
E(x)=\frac{\rho(x)+\rho(-x)}2,\qquad
O(x)=\frac{\rho(x)-\rho(-x)}2,\qquad
\rho_{\rm after}(x)=E(x)+w(x)O(x).
$$

The weight $w$ treats both sides equally. Paired bright points count as inside, paired dim points outside. Smooth the weight over an intensity width of 0.16. The remainder is the boundary. The mask has no access to the correct order. All cuts preserve the even component and total activity. Erasure removes the asymmetry alone.

| Asymmetry kept after forward exposure | Paired signal at 6.5, 48 modes | 512 cells | Reading at $10^{-5}$ |
|---|---:|---:|---|
| All | $+1.729\times10^{-5}$ | $+1.748\times10^{-5}$ | Forward |
| Inside the peak | $+2.398\times10^{-5}$ | $+2.402\times10^{-5}$ | Forward |
| Dark outside | $-3.022\times10^{-5}$ | $-3.009\times10^{-5}$ | Reverse |
| Boundary | $+2.352\times10^{-5}$ | $+2.355\times10^{-5}$ | Forward |
| Erase only the inside | $-6.695\times10^{-6}$ | $-6.539\times10^{-6}$ | Abstain |
| Erase all | Magnitude below $10^{-14}$ | Magnitude below $10^{-14}$ | Abstain |

Keeping only the inside and only the outside produces opposite readings of the same exposure. Reversing illumination exchanges the signs. Motion carrying the history crosses the boundary and the surroundings can hold evidence in the opposite direction. Signals follow nonlinear evolution after each cut. No additive decomposition is assumed.

Finite spectral projection leaks into erased regions. At 48 modes the peak leakage after keeping only the inside is $3.67\times10^{-4}$. In an independent test align the first harmonic, erase the asymmetry directly in paired cells and evolve the flux without projection. The targeted cells show zero asymmetry immediately after erasure. Opposite signs persist with 128, 256 and 512 cells and 32, 48 and 64 harmonics. At 64 modes they survive widths of 0.08 and 0.24.

At 128 cells even retaining everything yields $+5.25\times10^{-6}$ and an abstention after centring. Without centring at the same resolution it gives $+1.58\times10^{-5}$. At 256 and 512 cells both cases read forward. Locating the aperture itself needs validation when reading such small signals.

### A difference after the old peak is gone

[Exchange the delayed strain and distribution separately](../continuity/cuts.csv) at 8.75. With the forward distribution and unlit strain the signal at 12 is $+3.669\times10^{-5}$. With forward strain and unlit distribution the magnitude falls below $10^{-14}$. The unoriented scalar $q$ cannot distinguish the mirror-related forward and reverse histories.

With $b=0$ and exchanged focusing and spreading drives $f=+1,-1$, the strain does retain a difference. Reset the distribution to its small initial ripple. Even after all bright intervals disappear, peak heights at 20 are 3.532703 and 3.532175. Reset strain too and both give 3.464776. A new observer showing a historical difference does not establish uninterrupted existence of the same bright domain.

## 8. Where did each portion of motion go?

[Two accounts of origin](../continuity/index.html#past) · [Mark before division](../continuity/flow.csv) · [Mark one side after division](../continuity/exchange.csv)

Declaring a laboratory marker to be the true identity would reintroduce a discarded assumption. Compare **two accounts preserving total activity and flux** on one field trajectory. Neither enters the reader or dynamics. [Boffi and Vanden-Eijnden on probability flow](https://arxiv.org/abs/2206.04642) describe how deterministic flow can represent a diffusing density. On a one-dimensional phase circle we can compare by direct integration.

**Diffusive mixing.** In the initial bright domain $A$ project $p=\rho\,\mathbf{1}_A$ onto harmonics and solve $\partial_t p=-\partial_\phi(vp-D\partial_\phi p)$ with velocity already determined by the full dynamics. The complement $\rho-p$ satisfies the same equation. Their sum recovers density and flux. A sharp cut rings at finite order. Measure initial activity directly by interval integration and compare later integrals.

**Preserved order.** Where $\rho>0$, the velocity $J/\rho$ represents the same total current including diffusion by motion without overtaking. No particles need to be enumerated. After the last drive the phase average of $J$ is $\Omega$. Treat one unit of the following integral as one turn.

$$
F(\phi,t)=\frac{1}{2\pi}
\left[\phi-2\sum_{m=1}^{M}\frac{\operatorname{Im}(Z_m e^{-im\phi})}{m}
-\Omega t\right]\pmod 1.
$$

Since $\partial_\phi F=\rho/(2\pi)$, continuity gives $\partial_tF=-J/(2\pi)$. Use flux through the retained order in finite calculations. Along $J/\rho$, the value of $F$ stays fixed. Map initial and observed domains into intervals of $F$ and measure their overlap. This avoids dividing by almost zero density.

In the delayed forward run, one bright domain holds 78.99% of all activity at 8.75. Ask how much of each current region at 12 came from it.

| Denominator | Mixing | Preserved order |
|---|---:|---:|
| Fraction of current A from the original bright domain | 83.46% | 100.00% |
| Fraction of current B from the original bright domain | 74.14% | 81.40% |

Normalize instead by the original domain. With mixing, 30.54% goes to A, 27.12% to B and 42.33% outside both. The original total is conserved. The 74.14% share in B is below the 78.99% expected under complete mixing. A majority from the original domain need not indicate a selective link stronger than background.

Mark A afresh at 12 after the unlit delayed division. At 160 the mixing account attributes 27.50% of that mark to A, 27.50% to B and 45.01% to neither domain. Preserved order transfers 0% to B. Both have identical peak shapes, light and total current.

Light alone cannot choose an account. An independent physical quantity that marked motion by phase and had a measurable diffusivity could pose a new question. Its persistence would itself need justification.

## 9. Testing numerical artefacts

[Comparison](../continuity/index.html#checks) · [Harmonics and time step](../continuity/limits.csv) · [Conservative finite volumes](../continuity/volume.csv)

At 16 modes the minimum became $-7.98\times10^{-4}$. We recorded it without clipping. In the forward run through 12, scanning 512 phases every 0.05 detected no negative values at 40 or more modes. This is a sampled test. We varied step, root-search resolution, starting angle and overall spin. The standard 48 modes and a 64-mode run with step 0.0025 and 1,024 phase points differed by less than $10^{-11}$ in the joint signal.

[Independent Rust implementation](../../research/aether-sea/src/lab/continuity/volume.rs) uses co-rotating phase cells. At each face multiply the neighbouring mean intensity by velocity, add the diffusive flux and apply opposite signs to the two cells. Check positivity of transported amounts and use two-stage Heun integration. Locate crest and shoulders by quartic interpolation over five neighbours. This shares neither spectral evolution nor peak search.

| Delayed forward history at 12 | Joint signal $S$ |
|---|---:|
| 48 harmonics | $3.6705\times10^{-5}$ |
| 128 cells | $5.5820\times10^{-5}$ |
| 256 cells | $3.5943\times10^{-5}$ |
| 512 cells | $3.6864\times10^{-5}$ |

In the instantaneous comparison of the divided and initially paired worlds the peak height difference at 512 cells also shrinks from about 0.00775 at 8 to about $8.9\times10^{-11}$ at 16. These are differences between preparations within one solver. Absolute readings across solvers do not agree to those digits.

## 10. What counts as the same?

The two peaks outlasted the ability to read their earlier emission bias or illumination order. Even when the shapes were almost stationary, the origins assigned to their motion still depended on the transport assumption.

Let P be the original eye and A and B the two successors. Motion from P can continue into both A and B. Replacing both continuities with identity would equate A and B, whose present light is distinguishable. **This aether supports motion that continues by branching and observations that recover only part of that motion.** We found no property selecting one unique original.

For a distributed system, two emitters compatible with the same preceding record would give no optical basis to grant just one the right to continue. The experiment adds no election or retransmission rule.

[Regenerate](../continuity/README.md) · [Field tests](../../research/aether-sea/tests/continuity.rs) · [Light-only tests](../../research/aether-sea/tests/continuity_cli.rs) · [Recount the archive](../../research/aether-sea/tests/records/continuity.rs)
