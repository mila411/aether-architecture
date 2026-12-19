# Can a body pass through the stiffness that carries light?

**In one medium weak light travelled fast and a body made of rotation could move. Put two such bodies together and each struggled to move the other’s clock hand with light.** Even a moving clock produced heat simply by turning. Given enough time the concentration of rotation faded beyond recognition as a clock.

These records concern a dimensionless two-dimensional model. A body is a “cavity” formed by concentrated rotation in the same field. Neither observed celestial motion nor the physical speed of light supplies input.

The subsequent [four dilemmas](ETHER_PARADOX.md) put the cost of forbidding longitudinal waves, flow dragged by matter, destinations of recoil and heat, and wind after clock calibration under the same relaxing springs. This page preserves the original settings and results.

[Earlier assumptions](#question) · [Force and heat](#bonds) · [Bounds from range](#limit) · [Waves](#waves) · [Bodies and lifetime](#bodies) · [Varying speed](#scaling) · [Two clocks](#pair) · [Partitioning and storage](#system) · [Reproduction](#run)

```sh
cargo build --offline --release -p aether-sea -j 1
s=target/release/sea
"$s" dilemma
"$s" dilemma limit 0.25 4 8 10 0.5 0.69
"$s" dilemma trial 0.25 4 2 0.000002
```

`limit` infers the required stress relaxation time from a target distance. `trial` advances a grid with specified properties. Use [`launch` and `sail`](#system) for two observers in one sea.

<a id="question"></a>
## 1. Which assumptions changed?

[Phase I materials](MATERIALS.md) gave transverse speed from density and modulus. [Viscosity](DISSIPATION.md) and [plasticity](PLASTICITY.md) included stress relaxation and a setting letting even the primary transverse spring flow. In the [Phase III sea](ETHER_PHASE3.md#medium) light speed coefficient 1, other speed coefficient 0.65, local resistance 0.0008, tilt loss 0.36 and light loss 0.01 were independent. These values left the resistance to clock motion from light-bearing stiffness undetermined.

Remove the permanent optical spring and set all three local resistances to zero. Internal clock rotation, deformation at its rim and light load the same relaxing springs. No light speed, body velocity, friction force or clock lifetime enters as a prescribed outcome. The sea evolves even without a call to clock observation.

| Starting point | Assumption here |
|---|---|
| Stokes’s 1846 discussion of a luminiferous aether in our [historical notes](DISSIPATION.md) | Test elastic response to small vibrations and fluid response to sustained deformation or large motion separately. We omit a full three-dimensional incompressible fluid. |
| Maxwell’s 1867 gas theory in those notes and the [earlier relaxation experiment](PLASTICITY.md) | Start with stress release on a single time scale. |
| [Phase III cavities and clocks](ETHER_PHASE3.md#sources) | Load the field making the observer with that stress. Keep cavity centres out of the forces. |
| New hypothesis | Large elastic strain accelerates relaxation. Compare two laws for whether strain in one component can relax stress in another. |

Historical context follows sources already discussed in the repository. The five-component motion, quadratic relaxation rate, parameters and protocols below are our choices. We make no attribution of these equations to historical proposals.

<a id="bonds"></a>
## 2. What happens on one edge?

Write [direction and tangent velocity](../../research/aether-sea/src/lib.rs) as $n=(x,y,z,w,u),\ |n|=1,\ p=\dot n,\ n\cdot p=0$. $x,y$ span the clock plane, $z$ measures tilt, $w$ is read as light and $u$ is the base direction in an empty sea. Spacing $h$, inertial surface density $\rho$ and additional shear modulus $G$ are spatially uniform.

Each positive edge $i\to j$ carries a stress-free orientation difference $a$. Projection $P$ selects stress-bearing components. Start with $a=D$ so the initial cavity contour stores no energy in the new springs.

$$
 D=P(n_j-n_i),\qquad r=D-a,\qquad e=r/h,
 \qquad E=\rho E_{\rm III}(c_w=0)+\frac G2\sum_{\rm edges}|r|^2 .
$$

$E_{\rm III}$ sums [the earlier kinetic, potential and coupling terms](ETHER_PHASE3.md#medium). Non-optical components retain permanent coupling with coefficient $b=0.65$. A force still binds cavities after relaxation. The whole material need not lose static rigidity. Light also affects other components through the direction constraint and local potential.

Add $+Gr/(\rho h^2)$ and its opposite to endpoint accelerations, projecting onto the respective tangent planes. In the linear case the natural difference follows $\dot a=r/\tau$. Our extension uses

$$
 \dot a=\frac{r}{\tau}\left(1+\frac{|e|^2}{e_0^2}\right),
 \qquad \dot Q=G\sum_{\rm edges} r\cdot\dot a \ \geq 0 .
$$

$e_0$ is the strain doubling relaxation rate. A blank `thinning` omits the quadratic term. The square is the lowest-order continuous sign-independent correction retaining nonnegative dissipation. No branch classifies yield or light strength. `Sea::step` returns heat lost to a bath. As in Phase III temperature has no feedback here.

| `Axes` | Relaxing components | Experimental meaning |
|---|---|---|
| `Light` | $w$ | Dark cavities avoid the added spring. Easy movement in this control would leave the dilemma open. |
| `Surface` | $w,u$ | Load light and base deformation. The rotation plane bears no direct load. |
| `All` | All five | All components on one edge share one $\lVert e\rVert^2$. |
| `Split` | All five | $w$ and the remaining four set relaxation rates separately. Potential and sphere constraint remain shared. Initial dark motion and the linear law agree with `All`. |

See [edge stress](../../research/aether-sea/src/shear.rs), [forces and motion](../../research/aether-sea/src/motion.rs) and [observation and balances](../../research/aether-sea/src/measure.rs). Calling `Law::default().conservative().with_shear(s)` in that order stops local losses before adding the new edges. `with_shear` alone leaves existing local losses active.

<a id="limit"></a>
## 3. What must survive if light travels far?

Linearise around an empty sea for a weak optical velocity $v=p_w$. Direction constraint and local potential give no first-order optical force here. Substitute the linear stress equation into the time derivative of the motion equation. In the continuum limit

$$
 \partial_t^2v+\tau^{-1}\partial_t v=c_\infty^2\nabla^2 v,\qquad
 c_\infty=\sqrt{G/\rho}.
$$

Stress decays as $\exp(-t/\tau)$ under a small fixed strain. A small strain of angular frequency $\omega$ sees complex modulus $G^*$.

$$
 G^*(\omega)=G\frac{i\omega\tau}{1+i\omega\tau},\qquad
 \eta=G\tau,\quad \nu=\eta/\rho=c_\infty^2\tau,\quad Z_\infty=\sqrt{\rho G}.
$$

Fast vibrations see stiffness approaching $G$. Slow deformation gives stress approaching $\eta$ times strain rate. $\nu$ is kinematic viscosity and $Z_\infty$ high-frequency wave impedance. These quantities refer to the relaxing part alone.

**Speed alone fixes only the ratio $G/\rho$.** Quadrupling $\rho$ and $G$ at fixed initial data leaves cavity travel at 2.775111 and changes heat from 0.186483 to 0.745932 ([`flow` and `scaled_mass`](../dilemma/bodies.csv)). The degrees forming a cavity have inertia proportional to $\rho$ too. The motion equations retain this scaling even with nonlinearity. Drag on an independently massive planet in a light medium needs a separate calculation.

### Specify the optical requirement first

In a uniform still infinite sea write a weak plane wave of real angular frequency $\omega$ as $\exp(i\omega t-iqX-\alpha X)$. Real wave number $q$ and amplitude attenuation $\alpha$ satisfy

$$
 q^2-\alpha^2=(\omega/c_\infty)^2,\qquad
 2q\alpha=\frac{\omega}{c_\infty^2\tau}.
$$

Retaining an amplitude fraction of at least $f$ over distance $L$, for $0<f<1$, requires $\alpha\le A=-\ln(f)/L$. Eliminating $q$ gives

$$
 \boxed{\tau\ \ge\ \tau_{\min}
 =\frac{1}{2c_\infty A\sqrt{1+(c_\infty A/\omega)^2}}}.
$$

Thus $\eta\ge G\tau_{\min}$. At high frequency the viscosity floor tends to $Z_\infty L/(2|\ln f|)$. At sufficiently low frequency phase speed $\omega/q$ also falls. `limit` reports amplitude and phase speed. Here $f$ is an amplitude ratio. We exclude geometric spreading in two dimensions, reflection and isolated packet energy.

Apply a second small deformation of angular frequency $\omega_s$ to the same spring. The force amplitude relative to full elasticity grows with $\tau$. Hence

$$
 R=\frac{|G^*(\omega_s)|}{G}
 \ \ge\ \frac{\omega_s\tau_{\min}}{\sqrt{1+(\omega_s\tau_{\min})^2}} .
$$

From [12 inverse calculations](../dilemma/limit.csv) take $\rho=0.25,\ G=4,\ \omega=8,\ f=0.5$. $\omega_s=0.0002$ estimates the deformation rate for speed $0.0004$ across a structure of length 2. $0.69$ is the angular speed used to prepare a cavity. Treat each as a single test frequency here.

| Range $L$ | Minimum $\tau$ | Minimum $\eta$ | Floor on $R$, slow deformation | Floor on $R$, internal rotation |
|---:|---:|---:|---:|---:|
| 10 | 1.80229 | 7.20915 | 0.00036046 | 0.779296 |
| 100 | 18.0336 | 72.1343 | 0.00360669 | 0.996786 |
| 10,000 | 1,803.37 | 7,213.48 | 0.339280 | 0.99999968 |

A slow body can move rapidly **inside**. Larger $R$ means more stress for the same strain. Some of that force is reversible. $R=0.779$ does not imply 77.9% kinetic energy loss. The loss modulus even decreases beyond $\omega_s\tau=1$. Linearisation in the still empty sea cannot predict travel or disappearance of a finite cavity. We measure both on a grid below.

[Inverse code and tests](../../research/aether-sea/src/shear/linear.rs) verify failure to meet the amplitude requirement just below the bound. They also cycle a real edge and compare in-phase and quadrature stresses with the real and imaginary parts of $G^*$.

<a id="waves"></a>
## 4. Evolve the grid and measure waves

### Wavelengths with and without oscillation

Start $p_w=10^{-9}\cos(kX)$ on a strip of periodic width 32, uniform across three rows. Now fix $k=2\pi m/32$ and project velocity at each time onto the initial profile. Zero initial stress gives zero initial derivative for the projection normalised to start at 1. With spatial differences retained in continuous time the predicted squared angular frequency is

$$
 k_h=2\sin(kh/2)/h,\qquad
 \Delta=c_\infty^2 k_h^2-(2\tau)^{-2}.
$$

For $\Delta>0$ divide $\pi$ by the time between the first two zeros to read angular frequency. For $\Delta\le0$ this initial condition gives no oscillation. In [20 measurements](../dilemma/modes.csv), at $c_\infty=4,\tau=0.25$ and 128 points, $m=1,2$ give no crossing through time 12. The first oscillatory mode is $m=3$. The prediction is 1.241623 against 1.241557 at step 1/64 and 1.241604 at 1/128. With $\tau=2$ even $m=1$ oscillates. No wave-speed formula sets arrival times.

### Weak and intense light

In [packet measurements](../../research/aether-sea/src/lab/dilemma/waves.rs) put $U=X/0.5$ and for $|U|<6$ set $p_w=B(1-U^2)\exp(-U^2/2)$, zero elsewhere. Two packets depart in opposite directions. For observation window $T$ the value `travel` is $c_\infty T$. Set total width $2(c_\infty T+8)$ to delay periodic returns when extending the window.

- `crest_speed` fits a three-point parabola around the largest positive crest at each of $X=2,10$ and divides distance 8 by the time difference. Leave speed blank for endpoint peaks, crests at or below $B\times10^{-10}$ or ambiguous arrival order.
- `flux_fraction` is net work entering both regions $|X|\ge10$ divided by initial energy. Split elastic energy and loss of each edge equally between its endpoints. Integrate instantaneous power from $i$ to $j$, given by $-(p_i+p_j)\cdot[\rho C^2(n_j-n_i)+Gr]/2$, with the trapezoid rule. $C^2$ is the diagonal permanent coupling. Heat can arise after passage, so this fraction and whole-domain heat need not sum to one.

From [30 packet trials](../dilemma/pulses.csv) take $\rho=0.25,\ G=4,\ \tau=2,\ e_0=2\times10^{-6}$ and $h=0.1$, 640 steps through time 4.

| Initial velocity amplitude $B$ | Positive crest speed | Fraction reaching outer region | Distant positive crest time |
|---:|---:|---:|---:|
| $10^{-9}$ | 3.96908 | 28.4611% | 2.51958 |
| $10^{-5}$ | 3.97375 | 24.3168% | 2.51656 |
| $10^{-4}$ | 4.07771 | 2.55234% | 2.50690 |
| $10^{-3}$ | 3.77687 | 0.127663% | 3.59102 |
| $10^{-2}$ | Unresolved | 0.005663% | No crest in window |

At $h=0.05$ and 1,280 steps the weakest crest measured 3.99156. Intense light reshaped the waveform and sometimes gave a crest speed above 4. That is a poor measure of signal front speed. Input energy scales as $B^2$, so a smaller fraction can still deliver a larger amount.

Even in the last row the distant negative excursion reached $-1.856\times10^{-5}$. Widening the strip and waiting to time 16 at the same step revealed a positive crest at 11.99159. Ending observation and losing light are distinct.

<a id="bodies"></a>
## 5. Passing a body through a dark sea

[Prepare the sample](../../research/aether-sea/src/prepare.rs) with the initial profile for angular speed 0.69 from the conservative Phase III system. Taper smoothly between radii 5.5 and 7.25 to avoid a phase step at the periodic seam. Add $-kX$ to rotational phase to inject momentum once. This initial state may relax even at $k=0$ because it comes from a different law. Centres, contours and rotation rates remain free during tracking.

Count each four-neighbour connected region satisfying $s=x^2+y^2+z^2>1/(2\times0.78)\simeq0.641026$ as one cavity. Weight its centroid by the squared excess above threshold. Leave position blank when the single cavity is lost. `spin_fraction` divides signed rotation $\rho h^2\sum(xp_y-yp_x)$ over the full domain by its initial value. It is independent of the cavity count.

Width 18, 40×40, step 1/40, $k=0.25$, time 24. Each row of the [comparison](../dilemma/overview.csv) measures three separate samples of one material, a moving cavity and two packets of different intensities. All share $\rho=0.25,\ G=4,\ \tau=2$. The weakest wave speed was 3.96908 throughout.

| Load on added springs | $e_0$ | Cavity position | Retained rotation fraction | Heat released | Outer fraction of intense wave $B=10^{-4}$ |
|---|---:|---:|---:|---:|---:|
| Light only | Linear | 2.915993 | 1 | 0 | 28.4611% |
| Light and base | Linear | 0.052651 | 1 | 0.035946 | 28.4611% |
| All components | Linear | No cavity | −0.020790 | 1.647522 | 28.4611% |
| All components | $2\times10^{-6}$ | 2.775111 | 0.921114 | 0.186483 | 2.55234% |
| All components | $2\times10^{-7}$ | 2.886800 | 0.982282 | 0.043410 | 0.127663% |

[Motion and controls](../dilemma/bodies.csv) show that linear loading on every component leaves no cavity by time 24 even without translation. Internal relative motion strains springs. Uniform motion at all sites gives neither edge deformation nor heat. In the fourth, nonlinear row, reversing the phase gradient reverses position to −2.775111. Halving the time step alone gives forward position 2.775057. At 60×60 and step 1/60 it is 2.812379.

Another control starts without a prepared cavity. `birth=true` begins with a smooth rotating cloud at angular speed 0.85. With fourth-row properties the maximum $s$ rises from 0.514600 at time 0 to 0.662919 at time 1 and a connected region appears. Its position at time 24 is 2.471720. No position is continually imposed, though localised rotation is prepared initially.

### Translation near one ten-thousandth of wave speed

In [slow trials](../dilemma/slow.csv) reduce $k$ from 0.25 to 0.0008. Use opposite preparations to obtain $d=(X_+-X_-)/2$ and compare with $d_0$ for `Light` on the same mesh. At the smallest gradient $d_0/(24 c_\infty)$ is $1.053\times10^{-4}$ on 40×40 and $1.033\times10^{-4}$ on 60×60. This speed is a finite-time average for the control. The body moves freely.

| Stress | $d/d_0$ at 40×40 | $d/d_0$ at 60×60 | Retained $X$ momentum indicator fraction at 60×60 |
|---|---:|---:|---:|
| `Surface` linear | 0.01705 | 0.01721 | 0.11163 |
| `Surface` nonlinear | 0.71977 | 0.60348 | 0.33426 |
| `All` nonlinear | 0.88297 | 0.90636 | 0.79261 |

Nonlinear `Surface` shows strong grid dependence. The momentum indicator uses the same centred differences as Phase III. It carries no exact particle momentum conservation law on the mesh. Distance and momentum were also nonproportional.

For nonlinear `All` on 40×40 a sample with no translation alone releases 0.149215 heat. Subtract this from the mean of the two directions to obtain $5.4153\times10^{-7}$. Adding the phase gradient raises initial energy by $5.8687\times10^{-7}$. The same subtraction gives a balance residual $4.71\times10^{-11}$, falling to $1.17\times10^{-11}$ with half the step. These increments include changes of rotation and shape. We leave them separate from any single drag coefficient.

### Wait longer

Compare [through time 320](../dilemma/lifetime.csv) and [a 60×60 repeat](../dilemma/lifetime_fine.csv). At $e_0=2\times10^{-6}$ with `All` on 40×40 both the stationary and slowly moving samples have one cavity at time 264 and zero at 268. The moving 60×60 sample has one at 260 and zero at 264. Apart from the start observations are four units apart. The exact threshold crossing lies unresolved between samples.

The centroid itself becomes suspect near disappearance. At time 260 on 60×60 the above-threshold centre sits almost at zero. Weighting all sites by $s^2$ yields a periodic mean `envelope_x` of 0.05526. At 320 it is still 0.06469, maximum $s$ is 0.34796 and 30.13% of initial rotation remains. **Motion continues after the cavity reading ends.** Faster relaxation at $e_0=2\times10^{-7}$ leaves one cavity at 320. This establishes no permanence.

<a id="scaling"></a>
## 6. Scaling towards a stiffer, rarer medium

For large deformation $|e|\gg e_0$, with the natural difference nearly following the moving contour $\dot a\simeq\dot D$, we obtain

$$
 |e|\simeq\bigl(\tau e_0^2|\dot D|/h\bigr)^{1/3},
 \qquad \frac{G|r|}{\rho h^2}\simeq
 \frac{c_\infty^2}{h}\bigl(\tau e_0^2|\dot D|/h\bigr)^{1/3}.
$$

To preserve edge acceleration with the same strain rate distribution, spacing and $\tau$, try **$e_0\propto c_\infty^{-3}$**. Doubling speed divides the strain that doubles relaxation rate by eight. This exponent depends on our quadratic law. The sea has no mechanism for choosing optimal properties.

In [15 cases](../dilemma/scale.csv) put $\rho=1/c_\infty,\ G=c_\infty$ to keep $Z_\infty=1$. Use $\tau=2$, 40×40 and time 24. The fixed column uses $e_0=2\times10^{-6}$. The similarity column multiplies this by $(4/c_\infty)^3$. Packet windows $T=16/c_\infty$ vary across rows.

| $c_\infty$ | Position at fixed threshold | Position under scaling | Weak-wave fraction under scaling | Intense-wave fraction |
|---:|---:|---:|---:|---:|
| 1 | 2.90769 | 2.77589 | 0.7021% | 0.6390% |
| 2 | 2.88199 | 2.77529 | 8.1832% | 3.7481% |
| 4 | 2.77511 | 2.77511 | 28.4611% | 2.5523% |
| 8 | 2.34171 | 2.77502 | 53.2589% | 0.8415% |
| 16 | No cavity | 2.77498 | 72.9070% | 0.2601% |

In the linear control at $c_\infty=16$ one cavity remains, yet its position is −0.00103 and just 0.44% of initial rotation survives. Contour persistence and clock operation need separate tests.

In the [60×60 control](../dilemma/bodies.csv) scaled positions are 2.812379 for $c_\infty=4$ and 2.812279 for $16$. The latter uses step 1/192. A fixed threshold again loses the cavity. Grid changes affect absolute position more than scaling at fixed grid. The approximation holds for this initial shape and finite time.

<a id="pair"></a>
## 7. Can a body impede its own light?

### Prediction from one edge

If neighbouring rotation phases differ, the difference of their directions itself rotates. Model the rotation-plane components of $D/h$ by $B_r(\cos\Omega t,\sin\Omega t)$. In steady circular motion elastic strain magnitude is constant and so is relaxation rate $\lambda$.

$$
 |e|=\frac{B_r\Omega}{\sqrt{\lambda^2+\Omega^2}},\qquad
 (\tau\lambda-1)(\lambda^2+\Omega^2)
 = (B_r\Omega/e_0)^2 .
$$

For $\lambda\ge1/\tau$ the left side grows monotonically. A weak optical perturbation along the orthogonal $w$ direction leaves squared strain unchanged to first order. Thus in `All` the same $\lambda$ acts on light. In `Split` the optical rate stays at $1/\tau$. For weak light of angular frequency $\omega$ the local amplitude response ratio is $\omega/\sqrt{\omega^2+\lambda^2}$.

With $B_r=0.1,\ \Omega=0.69,\ \omega=8,\ \tau=2,\ e_0=2\times10^{-6}$, sharing gives $\lambda$ about 841.31 and relaxation time about 0.001189. In [an independent bisection of the cubic and driven-edge stress test](../../research/aether-sea/src/shear/linear.rs) optical strain amplitude is $10^{-10}$. This tests a local constitutive law. The freely moving sea below has no imposed circular drive.

| Strain treatment | Steady prediction | Step 0.03569992 | Step 0.00892498 | Step 0.00223124 | Step 0.00055781 |
|---|---:|---:|---:|---:|---:|
| `All` | 0.009508565 | 0.009573400 | 0.009512586 | 0.009508816 | 0.009508581 |
| `Split` | 0.998052578 | 0.998078922 | 0.998054228 | 0.998052682 | 0.998052585 |

Reduced force for turning the edge persists even at steps shorter than relaxation time. This formula gives neither full-path transmission nor a direct clock tilt ratio.

### Put the same light in the same place and remove the body

The [two-clock trial](../../research/aether-sea/src/lab/dilemma/exchange.rs) uses width 36, 72×72 and two cavity centres initially at $(0,-8)$ and $(0,8)$. Both move along $X$ with phase gradient 0.25. With $r_A$ the distance from the first centre, set $p_w=10^{-5}\max(0,1-r_A^2/4)^3$ once at preparation. Even without A use exactly the same initial light. No subsequent command emits or reflects light. This experiment assumes the first light.

Across [26 synchronous controls](../dilemma/windows.csv) compare peak absolute $w$ at the fixed point $(0,8)$ through time 16 with `All`. `far` is a laboratory point. `light_b` is weighted inside a moving cavity. These locations differ.

| Initial bodies | None | B only | A only | A and B |
|---|---:|---:|---:|---:|
| Maximum $\lvert w\rvert$ at fixed point | $3.628\times10^{-7}$ | $4.14\times10^{-16}$ | $5.29\times10^{-16}$ | $5.75\times10^{-19}$ |

A single body at either entrance or exit reduced distant amplitude. Even `no_ramp` without translation gave low amplitude with two bodies. Further controls follow.

- Reversing light also reversed both tilts on the same mesh. With no initial light both tilts and light stayed zero.
- In `Split`, disabling only tilt–light conversion everywhere left B’s peak absolute light at $7.82\times10^{-8}$ and tilt at zero. Direct initial forcing of $z$ as in `tilted_no_conversion` can transmit mechanical motion even with zero light.
- Through time 16 B’s tilt in `All` was about $2.15\times10^{-17}$ and about $3.28\times10^{-17}$ at 108×108. In `Split` the corresponding values were $-3.84\times10^{-8}$ and $-3.81\times10^{-8}$. Signs refer to the samples of greatest magnitude.
- Extending `All` through time 64 brought B’s tilt to $-5.26\times10^{-12}$. This window includes delayed responses, motion in other components and waves circling the periodic plane.

Values of order $10^{-17}$ warrant neither precise digits nor interpretation as physical zero. The two cavities carry about 5.205 total energy. Added light carries $2.24\times10^{-11}$. A total energy residual alone cannot resolve it. Preserve component readings, sign reversal, darkness, disabled conversion and changes in grid and step together.

<a id="system"></a>
## 8. Connecting two independently advancing regions

Run from the repository root on macOS or Linux. Use fresh output paths each time. Only the saved sea supplies state on resumption.

```sh
s=target/release/sea
d=$(mktemp -d)
"$s" dilemma launch "$d/start"
"$s" dilemma sail "$d/start" "$d/joint" 16 joint > "$d/joint.csv"
"$s" dilemma sail "$d/start" "$d/split" 16 split > "$d/split.csv"
"$s" dilemma inspect "$d/joint" joint
"$s" dilemma inspect "$d/joint" split
"$s" dilemma sail "$d/joint" "$d/after" 1 joint 812 > "$d/next.csv"
```

`joint` selects `All` and `split` selects `Split`. Other coefficients match the last section. `launch` accepts an optional final initial light velocity amplitude. The last argument to `sail` seeds step sequences, default 211. `sail` writes only `ear,hand_x,hand_y,tilt` to standard output. Heat, remaining shear energy, residuals and per-region calculation counts go to standard error. Clock records omit laboratory time and grid position.

[Regional evolution](../../research/aether-sea/src/tide.rs) uses [neighbouring processes](../../research/aether-sea/src/tide/peers.rs). The starting side owns positive $Y$ edges. Only during boundary updates do the two ends exchange directions. The owner also sends the current natural difference. Both ends obtain opposite impulses from the same stress. Only the owner updates the natural difference and adds dissipation to heat. The parent never forwards signals to a destination. Communication uses unnamed Unix sockets on one host.

In [independent execution](../dilemma/peers.csv) the two processes evaluated internal forces 545 and 948 times. Both runs retained two cavities. One $X$ coordinate reached 1.87196 and B’s hand made about 1.72733 turns from the first sample.

| Material | Signed peak tilt at B | At half maximum step | All hand records |
|---|---:|---:|---|
| `joint` | $+2.1325\times10^{-17}$ | $+2.1262\times10^{-17}$ | [1,493 samples](../dilemma/joint.csv) |
| `split` | $-3.8436\times10^{-8}$ | $-3.8438\times10^{-8}$ | [1,493 samples](../dilemma/split.csv) |

Delaying one boundary message by 700 microseconds every 17 exchanges preserved every record and the final state bytes at fixed material. The implementation excludes transport delay from physical time. With maximum step 1/28 heat was about 0.248471 and relative balance error $6.85\times10^{-6}$. At 1/56 the residual fell to $1.06\times10^{-6}$.

### Where did stress relax in the saved sea?

[Read the same file under both laws](../dilemma/inspect.csv). `Sea::optical_relaxation` measures the current coefficient $\tau_w$ in $\dot a_w=(D_w-a_w)/\tau_w$. Classify both outgoing positive edges by $s$ at the starting site. Initially all 10,368 edges had $\tau_w=2$. The `joint` state at time 16 gave the following.

| Saved state | Reading law | Median on 180 interior edges | Median on 10,188 exterior edges |
|---|---|---:|---:|
| `joint` | `joint` | 0.00084368 | 0.0625744 |
| `joint` | `split` | About 2 | About 2 |
| `split` | `joint` | 0.00084368 | 0.0625744 |
| `split` | `split` | About 2 | About 2 |

`inspect` leaves time fixed. It evaluates instantaneous stress relaxation time at the same deformation, including under changed properties. Times were short inside clocks but the shortest edge lay outside. The instantaneous median gives neither time of flight nor a wave lifetime.

### What looked like a reply

The unchanged [Phase III reader](../../research/aether-sea/src/chronometer.rs) returned `incomplete optical exchange` for both records above. It starts looking for echoes two turns after the first marker. About 1.73 turns of data cannot support that round-trip judgement.

Add [independent process controls to time 32](../dilemma/echo.csv) with about 3.48 turns. At initial velocity amplitude $10^{-5}$ even the transmission marker was missing. At 0.05 a first marker and a later peak appeared at A.

| Material | First marker at A | Later peak at A | Later peak at A without B |
|---|---:|---:|---:|
| `joint` | 0.275982 turns | 2.395571 turns | 2.395576 turns |
| `split` | 0.275179 turns | 2.465912 turns | 2.465930 turns |

Neither material yielded a reception marker at B. A’s later peak occurred at nearly the same place without B. **This peak cannot establish the presence of a peer.** The failure concerns these initial conditions and reader. Other pairs and protocols remain open.

<a id="run"></a>
## 9. Calculation and reproduction

### Numerical integration

Under rapid relaxation, applying a force before relaxing its stress could give a full step of force that should already have decayed. Solve the change of natural difference and impulse together at the direction midpoint. Let $D_m$ denote the midpoint direction difference, $a_0$ the preceding natural difference and $v=D_m-a_0$. A scalar equation gives midpoint elastic deformation $r_m=m v$.

$$
 \xi=\frac{\Delta t}{2\tau},\qquad
 U=(1+\xi)m,\qquad U+\frac{\xi |v|^2}{(he_0)^2(1+\xi)^3}U^3=1,\qquad 0<U\le1 .
$$

Omit the cubic for linear relaxation. Put $\Delta a=2(1-m)v$ and use the same $r_m$ as the impulse to compute heat $G r_m\cdot\Delta a$. With direction fixed at the midpoint, elastic energy change under relaxation balances heat exactly. Evolving the whole sea at finite step leaves error. CSV `error` or `energy_error` means $(E_{\rm end}+Q-E_{\rm start})/E_{\rm start}$. In `sail`, `balance` reports the unnormalised difference. In `overview` and `scale`, `error` concerns the moving sample.

Midpoint integration has limits. Relaxation much faster than the step leaves intermediate motion unresolved and can reverse instantaneous elastic deformation every step. We checked steady response convergence on one edge and compared balances, steps and spatial resolution on the whole grid. Some transient stresses may remain unresolved.

### What crosses the boundary?

[Storage](../../research/aether-sea/src/state.rs) uses row-major little-endian binary64. Earlier Phase III experiments with `shear: None` retain 80 bytes per site for direction and tangent velocity. With relaxation append the natural differences in stress-bearing components on outgoing positive edges in $X,Y$ order. `Light` uses 96, `Surface` 112 and `All` and `Split` 160 bytes per site. `BYTES` measures `Turn` alone. For full state use `Law::sample_bytes()`. Existing code enumerating all `Law` fields must specify `shear: None`.

The sea from `launch` takes $72^2\times160=829,440$ bytes. Omit time, grid specifications, coefficients, destinations, object lists, previous observations and accumulated heat. `joint` and `split` have equal file sizes. The resuming process selects the law. Step sequence phase is also omitted, so a restart with new steps generally differs from an uninterrupted run. `Sea::release_shear` is a destructive control resetting natural differences on all edges at unchanged directions and velocities and returning the energy removed. Calling it on ordinary resumption changes the sea.

### Commands and records

The [entry point](../../research/aether-sea/src/lab/dilemma.rs) is `target/release/sea dilemma`. Append arguments below to regenerate each table independently. Blanks indicate unavailable measurements or inapplicable settings. Zero is distinct. Last digits and exact bytes may vary across environments.

| Arguments | File | Contents |
|---|---|---|
| None | [overview.csv](../dilemma/overview.csv) | Five materials, three samples each |
| `limit` | [limit.csv](../dilemma/limit.csv) | Continuum linear response bounds |
| `modes` | [modes.csv](../dilemma/modes.csv) | Grid dispersion and zero crossings |
| `pulses` | [pulses.csv](../dilemma/pulses.csv) | Arriving crests and transmitted work |
| `bodies` | [bodies.csv](../dilemma/bodies.csv) | Rest, motion, formation and grid changes |
| `slow` | [slow.csv](../dilemma/slow.csv) | Opposite directions and differences from rest |
| `lifetime` | [lifetime.csv](../dilemma/lifetime.csv) | Localisation and rotation over a long wait |
| `lifetime fine` | [lifetime_fine.csv](../dilemma/lifetime_fine.csv) | Spatial and temporal refinement |
| `scale` | [scale.csv](../dilemma/scale.csv) | Vary stiffness and density at fixed impedance |
| `windows` | [windows.csv](../dilemma/windows.csv) | Two bodies, one, empty sea, darkness and no coupling |
| `peers` | [peers.csv](../dilemma/peers.csv) | Process boundaries, delays and steps |
| `echo` | [echo.csv](../dilemma/echo.csv) | Check peer presence with the previous dial |
| `sail` | [joint.csv](../dilemma/joint.csv) and [split.csv](../dilemma/split.csv) | Standard output of [the two-region example](#system) |
| `inspect` | [inspect.csv](../dilemma/inspect.csv) | Read three states in two ways with the steps below |

```sh
for f in start joint split; do
  for mode in joint split; do
    "$s" dilemma inspect "$d/$f" "$mode" |
      awk -v who="$f" -v trial="$mode" '
        NR == 1 {if (who == "start" && trial == "joint") print "snapshot," $0; next}
        {print who "," $0}'
  done
done > "$d/inspect.csv"
```

`limit RHO G OMEGA L F PROBE` takes surface density, stiffness, optical angular frequency, distance, target retained amplitude ratio and a second test angular frequency. `trial RHO G TAU [STRAIN]` shares all components. Omitting the last value gives a linear law, supplying it sets $e_0$. The short-trial grid supports $0.75\le c_\infty\le16$ and $0.25\le\tau\le10^6$. These bounds belong to the apparatus.

```sh
cargo test --offline -j 1 -p aether-sea -- --test-threads=1
cargo test --offline -j 1 -p aether-sea --lib rotating_bond -- --nocapture
```

[Small seas](../../research/aether-sea/tests/shear.rs), [partition boundaries](../../research/aether-sea/tests/peers.rs) and [storage and resumption](../../research/aether-sea/tests/readout.rs) run live calculations. [Record tests](../../research/aether-sea/tests/records.rs) reread relationships among tables and hand maxima without repeating lengthy experiments. `aether-sea` has no crate dependencies and forbids `unsafe`.

The dilemma retains two layers. In a linear sea, the time required to carry light far also loads rapid internal rotation. Faster relaxation at larger deformation can prolong motion while shortening optical stress retention where clocks turn. We still lack sufficient conditions for long-lived bodies, drag-free translation and reliable round trips between observers in one medium.
