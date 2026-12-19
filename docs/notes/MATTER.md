# Can a clock start in an empty ether?

**We placed zero objects at the start. We set the whole field vibrating almost uniformly. At time 40 there were 12 concentrations of internal rotation.**

We used each rotation as a clock and placed marks in four directions. On the coarse grid 5 regions kept their marks for 6 turns and received all four returns. On the fine grid 6 did. We kept [the full record including failures](../records/matter_cohort.csv).

Another finding was that **even at rest, the ruler remembers the direction from which it was made**. We excited two separated sites and counted light round trips in the concentration formed between them. One stationary concentration and one moving at about half light speed left the same two pairs of counter readings. Fractions of a turn distinguished them.

[Assumptions](#sources) · [Vortex check](#column) · [Equations](#law) · [Formation](#birth) · [Stability](#bound) · [Inertia](#mass) · [Absorption and emission](#light) · [Making an observer](#instrument) · [Clock readings](#receiver) · [Traces of motion](#paths) · [Lattice waves and earlier notebooks](#waves) · [Tracking 12 regions](#cohort) · [Reproduction](#replay)

In the [two-body sequel](PAIRS.md) we place two such oscillations in a shared field. We test whether phase and rotation direction can produce approach or repulsion and whether a bond can supply both ends of a ruler.

[The 3D extension](THREADS.md#medium) adds one spatial direction with the same springs. We measure spin current, the rings traced by zeros of the phase-bearing field and the history sensed by light.

In [the cancellation plane experiment](EYE.md#birth) a three-dimensional concentration of rotation carries the receiver and marks of Section 7. Its contour spreads as marks tracked with the flow contract. We test how sensitive later light read against a local clock is to earlier light.

<a id="sources"></a>
## 1. What the sources specify and what we chose

Models of the luminiferous ether differ. First we independently check a numerical prediction by Thomson himself. Then we propose a medium housing light and local motion together. **Success on the cylindrical vortex would leave the second hypothesis untested.**

| Source | What we take from it | Scope |
|---|---|---|
| [W. Thomson, On Vortex Atoms, 1867](https://zapatopi.net/kelvin/papers/on_vortex_atoms.html) and [On Vortex Motion, Sections 1, 59 and 60](https://empslocal.ex.ac.uk/people/staff/gv219/classics.d/Kelvin1869.pdf) | Motion of an ideal fluid bears the properties of matter. Circulation is conserved along a closed material curve. | Under ideal conditions a resting irrotational fluid cannot spontaneously form a vortex. Section 2 supplies initial vorticity. We leave stability of 3D knots and rings untested. |
| [J. MacCullagh, lecture of 1839, published 1848, Section 1](https://upload.wikimedia.org/wikipedia/commons/6/68/The_collected_works_of_James_MacCullagh_%28IA_collectedworksof00maccrich%29.pdf#page=163) and [O. Darrigol’s formulation, p. 3](https://seminaire-poincare.pages.math.cnrs.fr/darrigolpoin.pdf#page=3) | Uniform inertial density, transverse vibration and elasticity against curl of displacement. For out-of-plane displacement $(0,0,w(X,Y))$ the squared curl is $\lVert\nabla w\rVert^2$. | Free isotropic light with one polarization. Mixing with internal vibration is an added hypothesis. |
| [W. Thomson, On a Mechanism for the Constitution of Ether](https://doi.org/10.1017/S0370164600006787) and [molecular models in the Baltimore Lectures](https://upload.wikimedia.org/wikipedia/commons/6/67/Baltimore_lectures_on_molecular_dynamics_and_the_wave_theory_of_light_%28IA_baltimorelecture00kelviala%29.pdf#page=174) | Rotation can generate an elastic response. Internal oscillations can transmit waves to the surroundings. | This motivates internal degrees of freedom at every site. We omit the historical gyros and shell-and-core structures. |
| [Battye & Sutcliffe, Q-ball Dynamics, Section 2, Eq. 2.7](https://arxiv.org/pdf/hep-th/0003252#page=5) and [Kasuya & Kawasaki on fragmentation of a condensate](https://arxiv.org/abs/hep-ph/9909509) | Modern comparisons for phase rotation, conservation, a local spring that softens then stiffens and concentration from a nearly uniform field. | Separate from the nineteenth-century sources. Coefficients, optical coupling, mark transport and excitation are choices in this repository. |

In [the previous experiment](OBSERVER.md#sheet) we placed three bodies of specified mass and aperture on `ElasticSheet`. Here [`matter::Lattice`](../../research/aether-optics/src/matter.rs) is a separate microscopic candidate. We retain the macroscopic sheet, heat, plasticity and communication models. They still run separately and keep their own bodies.

<a id="column"></a>
## 2. A vortex whose period Thomson specified

[`kelvin_patch.rs`](../../research/aether-optics/examples/kelvin_patch.rs) takes a cross section through an infinite cylinder of uniform vorticity $\zeta$ with zero exterior vorticity. Set the radius to $1+\epsilon\cos(m\theta)$ and release. The velocity of the counterclockwise contour $\mathbf r$ follows from [the contour integral for inviscid incompressible flow, Section 7.1](https://math.stanford.edu/~ryzhik/SCHOOL-13/hou_notes.pdf#page=56).

$$
\dot{\mathbf r}=-\frac{\zeta}{2\pi}\oint \log|\mathbf r-\mathbf r'|\,d\mathbf r'
$$

We integrated the logarithm along each segment, treating the self singularity as an integrable limit. Time integration uses fourth-order Runge–Kutta. Counting revolutions of a labeled fluid point would confuse particle motion with shape oscillation. We unwrap the argument of the complex section moment $\int_D (X+iY)^m\,dA$ and measure its change up to time $2\pi$.

Thomson predicted that for a small deformation each crest has angular velocity $(m-1)/m$ times the internal rate $\zeta/2$. With $m$ crests the measured argument should have angular frequency $(m-1)\zeta/2$. We use this formula only when checking output.

| Crests | Vorticity | Small-amplitude prediction | 48 vertices | 96 vertices |
|---:|---:|---:|---:|---:|
| 1 | 2 | 0 | 0.0000001 | 0.0000000 |
| 2 | 2 | 1 | 1.0000061 | 0.9999148 |
| 3 | 2 | 2 | 2.0030782 | 2.0004873 |
| 4 | 2 | 3 | 3.0093915 | 3.0017447 |
| 3 | −2 | −2 | −2.0030782 | −2.0004873 |
| 2 | 0 | 0 | 0 | 0 |

[The contour and area record](../records/kelvin_patch.csv) uses $\epsilon=0.01$ and 128 steps. At 96 vertices the largest relative area change was at most $3.76\times10^{-6}$. Raising the two-crest amplitude to 0.1 gave angular frequency 0.9901430, a departure from the small-amplitude prediction.

<a id="law"></a>
## 3. How we implemented an empty place

All sites have identical inertia and springs. Each has internal displacement $\mathbf q=(x,y,z)$ and velocity $\mathbf p$, transverse displacement $w$ and velocity $\dot w$. Uppercase $X,Y$ are spatial coordinates. Lowercase $x,y,z$ are directions within one site. At rest everything starts at zero. There is no body array and no site-dependent medium constant.

With grid spacing $h$, $s=|\mathbf q|^2$ and $u=w-gz(x^2+y^2)$ we choose the following energy. Integrals are sums times $h^2$. Gradients are differences to neighbors in the positive direction divided by $h$. Count each spring once.

$$
\begin{aligned}
V(s)&=\tfrac12 s[1+\beta s(s-2)] \\
E_{\rm int}&=\int \left[\tfrac12|\mathbf p|^2+V(s)
+\tfrac12 b^2\left(|\nabla\mathbf q|^2+\chi|\nabla s|^2\right)\right] dA \\
E_{\rm light}&=\tfrac12\int\left[\dot w^2+c^2|\nabla u|^2\right]dA
\end{aligned}
$$

- $b$ expresses the strength of springs between adjacent internal displacements as a speed. $c$ is the long-wave light speed in empty medium. Both default to 1.
- We set $\beta=0.5$. The restoring force weakens at moderate amplitude and strengthens at large amplitude. At $\beta=0$ the local spring is linear.
- Take $\chi=0$ as baseline and compare $\chi>0$, which also resists spatial differences in oscillation magnitude.
- $g$ controls mixing between light and internal displacement. The default is 0.2. We hypothesize that tilting the plane of internal rotation exerts a force on light. We attribute all mixed spring energy to light. This partition is conventional, so we also measure the kinetic energy of exterior transverse motion.

Write $F=c^2\Delta_h u$ and $D=1+\beta s(3s-4)-2\chi b^2\Delta_h s$. All forces come from the negative gradient of the energy above.

$$
\ddot w=F,\qquad
\ddot{\mathbf q}=b^2\Delta_h\mathbf q-D\mathbf q
-g F(2xz,2yz,x^2+y^2)
$$

$\Delta_h$ denotes the four-neighbor Laplacian. Advance positions half a step, update all velocities simultaneously with midpoint forces and advance positions another half step. Boundaries are periodic, with no friction or cooling. When only light moves in the empty lattice, $\mathbf q=0$ remains an exact solution. The experimenter supplies the initial work exciting internal motion.

**How far did we avoid supplying a relativistic answer?** We enter no initial body speed, contraction factor, clock slowdown or mass–energy conversion. Yet the continuum limit of uncoupled in-plane motion at $\chi=0$ has principal part $\partial_t^2-b^2\nabla^2$, the form of a nonlinear Klein–Gordon equation with local potential. Our spring choice already admits a form with Lorentz symmetry at speed $b$. We demand no such symmetry from the finite grid, spatial gradients in $\chi$ or mixing with light. Section 8 varies these conditions.

<a id="birth"></a>
## 4. What we placed and what gathered later

### Never strike the center

In [the formation experiment](../../research/aether-optics/examples/matter/formation.rs) we add velocity $0.54\max(0,1-r^2/36)^2$ within radius 6 of $X=\pm6$ in a resting field. Here $r$ is distance from each center. Strike internal $x$ at dimensionless time $-1.5$ and $y$ at time 0. The driven regions are disjoint, with exactly zero increment on the centerline. We prescribe no inward motion. Time 0 is just after the second strike. Motion from the first is already reaching the center.

In phase, the energy fraction within radius 3 went **3.41% → 48.57% → 26.65%** at times 0, 60 and 100 respectively. Central $s$ rose from 0.00153 to 0.57230 then fell to 0.20691. This interval cannot establish permanent fusion.

| Preparation | Within radius 3 at time 100 | Within radius 6 at time 100 |
|---|---:|---:|
| One side alone | 5.69% | 20.75% |
| Both sides, in phase | 26.65% | 49.21% |
| Reverse both right strikes | 0.017% | 0.315% |
| In phase, right 5% weaker | 23.89% | 49.52% |
| In phase, linear spring | 0.866% | 3.29% |

In [the full history and numerical errors](../records/matter_formation.csv) external work matches across phase reversal. Opposite phase makes the centerline a node by antisymmetry, so reading just the center exaggerates differences. The table integrates disk energy, assigning boundary springs half to each endpoint. Compared with standard $h=1/2,\ \Delta t=1/8$, the in-phase fraction within radius 6 at time 100 was 49.22% with half steps, 49.50% with $h=1/3,\ \Delta t=1/12$ and 49.21% with span increased from 128 to 160.

### Spin at a point and phase winding around a circuit

Call the two strikes with radial profile $A=0.85\exp[-r^2/(2\sigma^2)]$ and $\sigma=2.6$ the `turning` case. For comparison give first velocity $(A X/\sigma,A Y/\sigma,0)$ and then a perpendicular strike in `winding`, or a single strike of $\sqrt{2} A$ in `single_axis`. We match integrated squared increments on an infinite plane. In `single_axis` we strike only at time $-1.5$ and observe from the same time 0.

| Sample | Initial internal angular momentum $Q$ at time 0 | Within radius 6 at time 100 | Effective area at time 100 |
|---|---:|---:|---:|
| Rotation at each site | 16.0701 | 97.62% | 41.25 |
| One spatial winding | 14.2726 | 0.081% | 6859.74 |
| Single-axis oscillation | 0 | 89.70% | 55.41 |

In `winding` a square with sides 3 from the center still showed winding number 1 at time 100. If the in-plane amplitude falls below 0.001 on the contour or the phase difference between neighbors reaches a right angle, the decision remains open and the CSV field blank. This winding, internal spin and fluid vorticity are three distinct quantities. Oscillations can persist with zero internal angular momentum. A surviving unit winding alone need not retain energy at the center.

<a id="bound"></a>
### Use conservation to test whether the motion can dilute across the entire domain

Write internal angular momentum at one site as $\ell=xp_y-yp_x$. All angles in the rotation plane are equivalent, so $Q=\int\ell\,dA$ is conserved after external strikes. This spin is classical internal motion.

Define effective area $A_{\rm eff}=I^2/B$ with $I=\int s\,dA$ and $B=\int s^2\,dA$. Uniform amplitude restricted to area $A$ gives $A_{\rm eff}=A$. Write $m=B/I$. Cauchy–Schwarz gives $\int|\mathbf p|^2dA\ge Q^2/I$ and $\int s^3dA\ge B^2/I$. Dropping nonnegative spring and light terms still gives

$$
2E\ \ge\ Q^2/I+I[1-\beta+\beta(m-1)^2].
$$

For $0<\beta<1$ and $E<|Q|$, write $r_E=E/|Q|$ to obtain

$$
m\ge1-\sqrt{1-(1-r_E^2)/\beta},\qquad
I\le |Q|\frac{r_E+\sqrt{r_E^2-1+\beta}}{1-\beta}.
$$

The two expressions bound $A_{\rm eff}=I/m$ above. [`participation_limit`](../../research/aether-optics/src/matter.rs) returns that value. For `turning` with initial $E=15.32261$ and $Q=16.07011$ it gives **536.62**. The periodic box has area 16512.25. A continuous-time lattice with exact conservation cannot spread this motion uniformly across the box.

This bound leaves open the count, positions, survival of contours and clock lifetime. The concentration could split. Discrete time slightly changes energy. Measured every 5 time units in `turning` the largest relative change was $5.34\times10^{-4}$. Effective area was 42.45 at time 0 and 41.25 at 100. Cases without a bound have a blank field.

<a id="mass"></a>
## 5. What moves when we push this concentration?

In [the inertia test](../../research/aether-optics/examples/matter/inertia.rs) let the rotating sample evolve freely for 12 after the second strike, then apply $\Delta\mathbf p=J X\exp[-r^2/(2\sigma^2)]\mathbf q$ once. This local impulse parallels internal displacement and leaves $\ell$ unchanged at every site. No external force follows.

The experimenter records translational field momentum $P_X=-\int(\mathbf p\cdot\partial_X\mathbf q+\dot w\,\partial_X w)\,dA$ with centered differences. Record the center weighted by $s^2$ at integer times 0–40 starting immediately after the push. Let $\Delta v$ be the slope of a straight-line fit minus the undriven slope, which vanishes by reflection symmetry. The measurement is $M_{\rm resp}=\Delta P_X/\Delta v$.

| Width $\sigma$ | $J$ | $\Delta P_X$ | $\Delta v$ | Effective mass from response |
|---:|---:|---:|---:|---:|
| 2.6 | +0.04 | +0.17877 | +0.01174 | 15.222 |
| 2.6 | −0.04 | −0.17877 | −0.01174 | 15.222 |
| 2.6 | +0.08 | +0.35755 | +0.02345 | 15.249 |
| 2.6 | +0.25 | +1.11733 | +0.07177 | 15.567 |
| 3.3 | +0.04 | +0.35109 | +0.01584 | 22.171 |

At $J=0.25$ the center moved 2.838 by time 40, about 5.68 grid intervals. Within radius 6 of the new position, 96.58% of total energy remained. In [the table varying push time and observation window](../records/matter_inertia.csv), at width 2.6 and $J=0.04$ effective mass ranged from 15.02 to 15.79 with push time, reached 15.28 with half steps and 15.18 with finer spatial spacing as well.

**What “mass” means here.** Each site has inertia from the start. The new observation is a finite translational response of a local structure. The lattice lacks continuous translation symmetry and $P_X$ is only approximately conserved. For the standard weak push the largest drift measured every 4 time units was about 0.52% of the impulse. In that run the center of internal angular momentum gave speed 0.01248 while the center of $s^2$ over times 20–40 gave 0.01093. This effective response includes internal motion, radiation and a choice of center. We infer no species-specific mass or gravity.

<a id="light"></a>
## 6. What emits and what receives light?

### Two oscillations that are dark alone

In [the optical coupling test](../../research/aether-optics/examples/matter/radiation.rs) strike two separated disks once at the positions and radius of Section 4 with strength 1.1. The left strike points along internal $x$ and the right along $z$. Transverse displacement and velocity start at zero. With either excitation alone $z(x^2+y^2)=0$. When the motions overlap the term acting as the spring’s natural length varies in space and a transverse wave emerges.

| Sample at equal total work | Optical fraction at time 48 | Light outside radius 12 | Exterior $\dot w^2/2$ only |
|---|---:|---:|---:|
| Both $x$ or both $z$ | 0 | 0 | 0 |
| $x,z$, no coupling | 0 | 0 | 0 |
| $x,z$, $\beta=0,\ g=0.45$ | 0.030% | 0.030% | 0.015% |
| $x,z$, $\beta=0.5,\ g=0.45$ | 0.914% | 0.451% | 0.225% |

[The record of two oscillations](../records/matter_overlap.csv) uses $h=1/2,\ \Delta t=1/16$ as baseline. Half steps gave an optical fraction of 0.914% and total energy drift of −0.020%. At $h=1/3,\ \Delta t=1/24$ the fraction was 0.912%. Transverse velocity in the far field is also measurable independently of mixed spring accounting. We assumed the $g$ term allowing emission. Time, place and amount of light emerge from evolution.

### Make the concentration shine and illuminate it in turn

Evolve the rotating sample of width 2.6 freely for 12, then branch from the same history. Both experiments use externally supplied work as denominator.

- **Emission.** Tilt internal motion by $\Delta p_z=0.15x$. At $g=0.45$ and time 28, 87.86% was in the optical sector and 78.32% was light outside radius 6. At $g=0$ the transverse wave vanished. Even arbitrarily strong rotation confined to the plane stays dark.
- **Reception.** Apply $\Delta\dot w=0.1\exp[-((X+9)^2+Y^2)/8]\cos[k(X+9)]$ once. The resulting field travels in both directions. Relative to the concentration in darkness, internal energy at $g=0.45,\ k=1$ and time 16 rose by 14.42% of the input. The increase inside radius 6 was 12.54%. At time 28 the difference there fell to 1.92%. Some internal vibration also traveled outward.
- **Illumination in empty medium.** The same light alone leaves internal displacement zero. These equations give no path to the first rotation by light alone.

[Energy balances](../records/matter_radiation.csv) cover illuminated and dark samples and the medium without a concentration. At time 16 the transfer fractions for $k=0.5,1,1.5$ were 2.99%, 14.42% and 25.77% respectively. At $k=1$ reducing $g$ to 0.2 gave 4.34% and removing it gave 0%. At $g=0.45,\ k=1$ after subtracting integration error in empty medium the balance discrepancy was 0.0056% of the input. “Absorption” here means reversible energy transfer. Thermalization and permanent storage remain untested.

<a id="instrument"></a>
## 7. Build a clock, ruler and receiver from a concentration

### Follow a place without supplying its position

Compute the internal angular momentum flux between adjacent sites $i,j$.

$$
J_{i\to j}=-\frac{b^2}{h}(x_i y_j-y_i x_j),\qquad
\dot\ell_i=-\frac{1}{h}\sum_{j\sim i}J_{i\to j}
$$

The local spring, $\chi$ and $g$ contributions act radially within the rotation plane and drop out. The [flow implementation](../../research/aether-optics/src/matter/current.rs) averages each component from opposite edges, interpolates $\mathbf J$ and $\ell$ bilinearly and separately, then forms $\mathbf J/\ell$. We choose this ratio as mark velocity and track with a second-order method that also uses the velocity at the predicted position.

**Conservation determines only the current.** We assume an observer can ride its streamlines. Labeling the flow exerts no backreaction on the underlying field. At $\ell\le0.01$ we lose a mark following positive rotation. The ratio can grow large where opposite motions overlap. This gives no evidence for motion of matter faster than light.

We [assemble the apparatus](../../research/aether-optics/examples/matter/instrument.rs) as follows.

1. `Packet` rotates the directions of two width 2.6 strikes locally by $-\kappa X$. Calibrate only the magnitude of the second strike to set total $Q$ to 16. Here $\kappa$ is a phase slope. Speed is measured later. `PairX` and `PairY` arrange the two sites of Section 4 horizontally and vertically and wait 60 before building the apparatus. Their second strike is uncalibrated.
2. Once at the start the experimenter places a clock at the centroid of internal angular momentum. In each of four directions take the first point with $\ell$ half its central value as a mark. Compare clock placement at the origin and marks at 30% and 70%. Then let the center and four ends follow the same flow freely, with no recentering or radius adjustment.
3. [`Clock`](../../research/aether-optics/src/matter/clock.rs) receives only $(x,y)$ at the tracked location. Cross and dot products of successive directions give the angle turned. One revolution gives one tick. End measurement at zero amplitude, a stop, reversal or an unreadable step of at least a right angle. Whole extra turns between samples can escape detection.
4. The observer reads turns between emission and return from each direction. The [reader](../../research/aether-optics/examples/matter_read.rs) receives none of the experimenter’s times, coordinates, grid spacing, light speed, centroids or velocities.

The field carrying internal oscillation and marks arose in the calculation. The researcher supplied the assembly procedure, reply rule and recording counters. Autonomous assembly and recording remain open.

<a id="receiver"></a>
### Can the clock itself receive light?

In [the passive reception experiment](../../research/aether-optics/examples/matter/receiver.rs) we removed the reply device and optical detection threshold. Advance a rotating sample of width 2.6 for 12 and start reading the central clock. Once at that instant, in the annulus from radius 6 to 12, apply

$$
\Delta\dot w=A\max(0,1-(r-9)^2/9)^2
$$

Light travels inward and outward. We never strike internal motion directly. There is no further external force. We watch only the center, stationary by reflection symmetry.

At every revolution read $z/|\mathbf q|$ from the local displacement, giving the direction and degree of tilt from the original plane. Only the count of turns and this tilt are available to the clock. The experimenter alone has a dark reference clock with identical initial conditions and reads the difference $4-N_{\rm dark}$ when the illuminated clock finishes 4 turns. Interpolate whole-turn instants linearly between adjacent samples.

| Optical coupling $g$ | Initial transverse speed $A$ | Tilt on turn 4 | Difference from dark clock in turns |
|---:|---:|---:|---:|
| 0.45 | 0 | 0 | 0 |
| 0 | ＋0.1 | 0 | 0 |
| 0.45 | ＋0.025 | −0.01641 | −0.000113 |
| 0.45 | ＋0.05 | −0.03283 | −0.000452 |
| 0.45 | ＋0.1 | −0.06560 | −0.001795 |
| 0.45 | −0.1 | ＋0.06560 | −0.001795 |

**Tilt retained the sign of the optical oscillation. Clock lag lost it.** Propagation direction stays fixed. Simultaneous sign reversal of $(w,z)$ leaves $(x,y)$ unchanged in the equations. This checks the sign result. Symmetry alone leaves the size of the tilt and clock shift open. In this weak range halving amplitude roughly halved tilt and quartered lag.

[All 40 readings](../records/matter_receiver.csv). At the standard $g=0.45,\ A=0.1$ optical energy within radius 6 passed through 39.45%, 12.79%, 1.24% and 1.43% of initial work. Light was still present on turn 4. We have yet to establish memory after light leaves completely or decoding by a clock unaware of arrival time. Changing spacing from 1/2 to 1/3 and step from 1/8 to 1/12 gave fourth-turn tilt −0.06641 and difference −0.001780 turns. Enlarging span 96 to 128 preserved the standard reading to printed precision.

<a id="paths"></a>
## 8. How far did the trace of motion fade?

First remove response delay and finite wavelength with [ideal rays](../../research/aether-optics/examples/matter/paths.rs). When a circle of radius $c(t-t_0)$ spreading from the source reaches a measured mark trajectory, launch a new circle there. Interpolate each trajectory segment linearly. Intersect only subluminal segments. No step derives equilibrium shape from speed.

Starting at 2 turns of the central clock, emit simultaneously in four directions 32 times at intervals of 1/8 turn. Each emission is an independent zero-strength measurement. Denote elapsed turns on return to the center by $T_{+X},T_{-X},T_{+Y},T_{-Y}$ and the two opposite-direction means by $T_X,T_Y$. The directional difference per emission is

$$
D=\frac{2(T_X-T_Y)}{T_X+T_Y}.
$$

Positive means X takes longer. For the same central trajectory and clock compare the `fixed` control, which keeps the mean of the four initial radii in all directions, with moving marks `carried`. One [notebook](../records/matter_returns.csv) row records one emission. Speed and period in [the experimenter’s table](../records/matter_paths.csv) are averages from turn 2 to turn 6.

| Run | Measured speed | External time per turn | Mean $D$ fixed | Mean $D$ carried | RMS carried | Equal at 1/16 tick |
|---|---:|---:|---:|---:|---:|---:|
| 1–2 | 0 | 7.740 | 0% | 0% | 0% | 32/32 |
| 3–4 | 0.1428 | 7.823 | 1.020% | 0.736% | 0.922% | 32/32 |
| 9–10 | 0.3195 | 8.183 | 5.338% | 1.836% | 2.989% | 31/32 |
| 7–8 | 0.4679 | 8.791 | 12.296% | 0.811% | 5.902% | 18/32 |
| 39–40 | 0.4998 | 8.978 | 14.308% | −0.438% | 7.098% | 7/32 |
| 41–42, fine grid | 0.5081 | 9.021 | 14.868% | 0.793% | 5.996% | 19/32 |

The last column counts matches between the sums for opposite X directions and opposite Y directions after separately multiplying each elapsed turn count by 16 and rounding down. We retain unrounded fractions too. Even with a small mean in run 40, individual $D$ values ranged from **−9.88% to +11.07%**. Even the sign of the mean changes with resolution. The evidence cannot establish zero.

### Separate the reasons for apparent disappearance

- **Ruler deformation.** In run 10 mean radii were 1.956 along X and 2.032 along Y. In run 40 they were 1.739 and 2.022. Light chasing a moving mark competes with narrowing of the fore–aft gap.
- **Clock position.** In run 10 the mean fore–aft difference $(T_{+X}-T_{-X})/T_X$ was −2.28%. Placing the clock at the initial origin of the same excitation gave +19.04%. Its sign alone cannot identify the direction of motion.
- **Wave speed and coupling.** With the mechanical history of run 10, varying ray speed alone across 0.8, 1 and 1.25 gave mean $D$ of 5.178%, 1.836% and −0.134%. Adding resistance to spatial amplitude differences with $\chi=0.125,0.25$ gave 1.842% and 1.800%. Reduction can occur even with different characteristic speeds.
- **Memory of formation.** The centers in runs 32 and 34 were stationary. Formation from left and right gave −4.746% and from above and below +4.746%. A finer horizontal sample still gave −3.769%. Shape oscillations continue with the center at rest. Adding phase slope to a horizontal preparation in run 36 gave mean speed 0.1186, +0.693% fixed and +19.588% carried. The centroid included dispersing spin and departed from the local peak. Fore–aft difference reached 103.62%.

In round samples of the same preparation, clock period increased and mean X radius shrank with speed. Run 36 refutes the hypothesis that letting marks move freely always reduces directional difference.

### Reaching nearly the same speed by different routes

In `After12(J)` we match total $Q=16$, width 2.6 and a delay of 12 between the second strike and instrument placement. One run starts with $\kappa=0.15$. The other starts with $\kappa=0$ and receives one push as in Section 5 after the wait. We chose $J=0.55$ in pilot runs to bring speeds into a similar range. This impulse preserves angular momentum in the rotation plane. Total energy after the push, internal stress and instantaneous speeds remain unmatched.

| Run | Preparation | Mean speed | Mean $D$ fixed | Mean $D$ carried |
|---|---|---:|---:|---:|
| 43–44 | At rest | 0 | 0% | 0% |
| 45–46 | Initial phase slope | 0.14523 | ＋1.07% | −0.20% |
| 47–48 | Push later | 0.14424 | ＋0.91% | −6.56% |
| 49–50 | Push in reverse | −0.14424 | ＋0.91% | −6.56% |
| 53–54 | Initial phase slope, fine grid | 0.14662 | ＋1.09% | −0.73% |
| 55–56 | Push later, fine grid | 0.14304 | ＋0.89% | −6.61% |

Run 4 placed marks immediately after the second strike. Run 46 waited before placing them on the same excitation and reversed the sign of the mean. Comparing only runs 4 and 48 could falsely attribute that sign change to how motion started, overlooking the age of the ruler. Differences in magnitude remained after matching the timing.

<a id="waves"></a>
## 9. Repeat the earlier observation with lattice light

In [the transverse wave measurement](../../research/aether-optics/examples/matter/waves.rs) we dispense with ray intersections. At distance $r$ from the center apply $\Delta p_z=\varepsilon s\max(0,1-r^2/R^2)^2$ once. Leave $w$ untouched. Light emerges from the interaction of Section 3. When each end first detects $|\dot w|\ge\varepsilon\tau$, it replies with the same tilt there. The center uses the same detection rule. Interpolate receipt time between 2 successive samples.

Two explicit instrument assumptions enter here.

1. External work supplies the tilt. Field equations govern emission and the detection rule decides whether to reply. This is an active response.
2. To separate the outgoing wave from each reply, branch an independent small signal from the same dark history for each emission. The common center and marks follow dark trajectories. Around initial $z=w=0$ the transverse wave and $z$ respond at first order and the rotation plane changes from second order. The calculation omits simultaneous forcing of one concentration by all signals. In controls reducing $\varepsilon$ from 0.01 to 0.005 and 0.001, the first standard reading agreed to 8 decimal places.

### How far do the notebooks agree?

As in [the earlier three-body experiment](OBSERVER.md#sheet), positive X and positive Y each launch a second pulse immediately on their first return. Each arm gets two round trips. Count both on a tie. “X at Y” reports how many X returns had arrived by the first and second Y returns. “Y at X” reverses the roles. First readings are elapsed turns of the central clock.

| Preparation and marks | Measured speed | First +X | First +Y | X at Y | Y at X |
|---|---:|---:|---:|---|---|
| Round, stationary | 0 | 0.17103 | 0.17103 | 1, 2 | 1, 2 |
| Same strikes with a direction gradient, fixed marks | 0.50655 | 0.19262 | 0.16435 | 0, 1 | 1, 2 |
| Same history, marks on the flow | 0.50655 | 0.08885 | 0.16653 | **1, 2** | **0, 1** |
| Formed vertically, stationary | 0 | 0.17372 | 0.21442 | **1, 2** | **0, 1** |
| Formed horizontally, stationary, coarse grid | 0 | 0.22859 | 0.18454 | 0, 1 | 1, 2 |

[All lattice wave records](../records/matter_waves.csv). Use $g=0.45,\ R=1.25,\ \tau=0.005$ and emit after 2 central turns. The first 4 rows use $h=1/3,\ \Delta t=1/12$ and the last $h=1/2,\ \Delta t=1/8$. Speed is the measured mean over 2 turns after emission. Even the fixed control emits from the internal motion actually present at the measuring position.

**One counter matched the resting case. Reading the other direction distinguished it from the round body at rest. But both pairs of counts matched a stationary body formed vertically.** Vanishing time difference, finite-resolution agreement and identical observations from different histories are distinct phenomena.

### Dependence on reception conditions

- For phase slope $\kappa=0.35$ at the standard emission time the ray estimate of $D$ was +1.86% (first emission of run 24). A detected wave at the same spacing gave −17.29%. Waiting until 2.75 turns to emit gave +2.43%. Even at fixed angle the expansion and contraction of the concentration and the required signal strength matter.
- Reducing $R$ from 1.25 to 0.75 under these conditions changed −17.29% to −8.04%. At $R=1.25$ varying $h$ over 1/2, 1/3, 1/4 and 1/5 gave −21.66%, −17.29%, −16.01% and −14.95%. At $h=1/3$ halving only the time step gave −17.66%. These results cannot fix a continuum value.
- Following the flow at $\kappa=0.6$, X at Y gave `2, 2` at $h=1/2$ and `1, 2` at $1/3,1/4$. At $h=1/3$ halving the threshold changed it to `2, 2`. The $g=0$ control is blank because it emits no light.
- The emission region is wide relative to arm length and the lattice is dispersive. $z$ also travels independently between neighbors and exchanges motion with $w$ en route. Detection time cannot stand for center-to-center light travel alone. We match the earlier two-trip counting rule. We assume no common dimensions or response function between the earlier apparatus with arms of length 7 and this concentration.

<a id="cohort"></a>
## 10. Without choosing the center first

Finally in [an experiment rotating the whole field almost uniformly](../../research/aether-optics/examples/matter/pattern.rs) we let the field choose where to place an observer. Strike the entire periodic square of side 48 in orthogonal directions 1.5 apart. Use amplitude $0.38(1+\delta f)$ with $a=2\pi/48$.

$$
f=\frac{\sin[a(2X+Y)]+\cos[a(X-3Y)]+\sin[a(4X-Y)]+\sin(3aY)}{4}.
$$

We supplied wave numbers and phases. We left particle count, positions and widths open. This leaves symmetry breaking from perfect uniformity untested. With $N$ sites measure concentration of spin by $P=(\sum_i\ell_i)^2/(N\sum_i\ell_i^2)$. It is 1 for identical values at all sites. Local $\ell$ can be negative, so this is only an indicator of area.

| Spring and variation | $P$ at time 40 | $P$ at time 120 | Regions at time 40 |
|---|---:|---:|---:|
| Nonlinear, uniform | 1.00000 | 1.00000 | 0 |
| Linear, 1% | 0.99997 | 0.99997 | 0 |
| Nonlinear, 0.1% | 0.92492 | 0.28010 | 0 |
| Nonlinear, 1% | 0.29092 | 0.28256 | 12 |
| Nonlinear, 1%, fine grid | 0.29184 | 0.27973 | 12 |

[Records every 5 units](../records/matter_pattern.csv). Join sites where $\ell$ exceeds 3 times the global mean through four cardinal neighbors across periodic boundaries. With 1% variation, thresholds of 2, 3 and 4 times the mean at time 40 give 10, 12 and 12 regions on both grids. With 0.1% variation the threefold threshold yields 12 regions only at time 50. At time 120 even the 1% runs differ, giving 5 and 4 at threefold threshold. The count 12 is contingent on conditions.

### Could each region support one observer?

Include all regions meeting the threefold criterion at time 40. At the site of maximum $\ell$ in each region place a clock and put four marks where the value falls to half. Track each separately from the same field at time 40. Only if the clock and marks survive 6 turns do we test ideal rays launched at turn 2. We also track the clock alone to distinguish loss of marks.

| Grid | Candidates | Clock completed 6 turns | All four marks tracked | Four round trips completed |
|---|---:|---:|---:|---:|
| $96^2$ | 12 | 6 | 6 | 5 |
| $144^2$ | 12 | 8 | 6 | 6 |

In [the individual results](../records/matter_cohort.csv) one coarse region violated the speed condition for ray tracing through mark motion. In two fine regions the clock kept running after positive rotation supporting a mark fell below threshold. Positive rotation itself sometimes became unreadable. A concentration, a sustained clock, a sustained spatial scale and optical round trips are progressively stricter requirements. These figures describe one initial field over finite time. They cannot estimate survival from 12 independent trials.

<a id="replay"></a>
## 11. Check locally

### Read just the observer’s notebook first

```sh
out=$(mktemp -d)
rustc --edition=2021 -Funsafe_code -Dwarnings \
  research/aether-optics/examples/matter_read.rs -o "$out/matter_read"
"$out/matter_read" < docs/records/matter_returns.csv
```

From 58 conditions and 1,856 emissions [the reader](../../research/aether-optics/examples/matter_read.rs) reports mean and RMS directional differences, fore–aft difference, matches at 1/16 tick and total emissions. Run number and emission phase organize the data without entering the formulas. The results correspond to the last 5 columns of [the reference table](../records/matter_paths.csv). The reader rejects notebooks with added position or velocity columns.

### Recompute from motion

Run selected tests individually from the repository root. `aether-optics` uses only the standard library. These commands leave tracked records untouched.

```sh
out=$(mktemp -d)
rustc --edition=2021 -Funsafe_code -Dwarnings -Copt-level=3 -Ccodegen-units=1 \
  research/aether-optics/examples/kelvin_patch.rs -o "$out/kelvin_patch"
rustc --edition=2021 -Funsafe_code -Dwarnings -Copt-level=3 -Ccodegen-units=1 \
  --crate-name aether_optics --crate-type lib research/aether-optics/src/lib.rs \
  -o "$out/libaether_optics.rlib"
rustc --edition=2021 -Funsafe_code -Dwarnings -Copt-level=3 -Ccodegen-units=1 \
  --extern aether_optics="$out/libaether_optics.rlib" \
  research/aether-optics/examples/matter_lab.rs -o "$out/matter_lab"
"$out/kelvin_patch"
"$out/matter_lab" pattern
```

Choose a final argument for [the experiment driver](../../research/aether-optics/examples/matter_lab.rs).

| Argument | Observation and comparison record |
|---|---|
| `pattern` | [Concentration and region counts from near-uniform oscillation](../records/matter_pattern.csv) |
| `cohort` | [Clocks, marks and optical returns of every candidate](../records/matter_cohort.csv) |
| `formation` | [Formation from two sites, spatial winding and effective area](../records/matter_formation.csv) |
| `inertia` | [Impulse direction, strength, timing and two centers](../records/matter_inertia.csv) |
| `overlap` | [Overlap of individually dark oscillations](../records/matter_overlap.csv) |
| `radiation` | [Absorption, emission and energy traveling out](../records/matter_radiation.csv) |
| `receiver` | [Clock tilt and lag after illumination](../records/matter_receiver.csv) |
| `returns` | [Ideal-ray notebook](../records/matter_returns.csv) |
| `paths` | [Settings, speeds, dimensions and aggregate readings of the same trials](../records/matter_paths.csv) |
| `waves` | [Two-trip notebook driven by transverse waves](../records/matter_waves.csv) |

`cells_per_unit` is $1/h$ and `steps_per_unit` is $1/\Delta t$. Usually `span` gives the distance between the outer samples and the period adds $h$. Both `pattern` and `cohort` use an exact period of 48 without a duplicate endpoint. For localized samples other than `formation`, spans are 72 for inertia and absorption and 80 for overlap. Clock reception, rays and lattice waves use `span` in the tables. Results cover finite times and include grid phase, the periodic box and post-strike transients.

```sh
cargo test --locked --offline -j 1 -p aether-optics \
  --test matter --example kelvin_patch --example matter_lab --example matter_read \
  -- --test-threads 1
```

[Conservation and material tests](../../research/aether-optics/tests/matter.rs) cover empty-lattice normal modes, time reversal, balance at half steps, sitewise spin exchange, periodic boundaries and conditions for matter to emit and receive light. Platforms can affect final floating-point digits and detection order near thresholds. Compare failed rows, signs, conserved quantities and step dependence as well.

## What this experiment establishes

This world supports local structures in which motion concentrates, moves under a push, emits light and receives work from light. Under some conditions we can measure time by their rotation and carry marks on the spin current. The structure may survive its usefulness as a clock or ruler.

The observer’s directional difference carries traces of motion and of its own formation. **To identify motion relative to this ether uniquely, the observer still needs to know how it was made.** This conclusion applies to the records tested here. Other observation methods remain open.
