# Which frame was at rest? Separating aether from computer

**Light returned a wind reading once. Then there was no next move anywhere in the world.**

Make a ring of 32 grains of aether. Each chooses one of its two neighbours to meet next. Only mutual choices can move. In one trial the observer read a directional asymmetry $D=+0.19022$ from two opposite beams. After 1.55811 turns of the hand in the forward run, **all 32 grains waited for the neighbour on their right**. Both runs halted at 25,366 contacts. The internal clock cannot measure how long this halt lasts.

[![Ten pairs can move at first. Four remain at 25,088 contacts. At 25,366 all wait to the right and none can move.](../frames/waiting.svg)](../frames/index.html#clocks)

[See the last move](../frames/index.html#clocks) · [Choices by grain](../frames/waits.csv) · [Conversions and stalls](../frames/clocks.csv) · [Reproduction](../frames/README.md)

Write $U$ for the velocity of the medium, $V$ for the observation window and $G$ for the computational grid. All quantities are dimensionless. Positive points along the light. **Whether a reading warrants an inference of wind depends on material, measurement and grid.**

| What we changed, one factor at a time | What happened |
|---|---|
| [Grid orientation, spacing and step](#square) | A crosswind looked like a tailwind on an oblique grid. Refining time alone gave a more precise false signal. |
| [Grid motion](#slide) | At fixed $U=0.4,\ V=0$ moving the grid alone reversed the sign on 16². All three readings were positive on 64². |
| [Two rotating bodies](#body) | With fixed templates, shifting the apparatus by 0.375 of a cell misclassified +0.25 as −0.25. |
| [Fixed sites](#strand) | Grains with variable positions and spacings retained a long-wave difference near +0.20 on an elastic ring. |
| [World clock and execution order](#order) | Eight threads without a central clock or queue matched sequential raw records in all 12 cases. They reproduced the still-air error too. |
| [Common clock scale](#clocks) | Rearrange the same counts of fast and slow endpoints. When clock conversions disagree around the loop, contacts can stall even after a reading. |
| [Spatial mesh and time integration](#continuum) | Evaluate a uniform infinitesimal wave using hand phase alone. In a medium carrying memory the next light interval stretched to 5.32 times the first. |

## Historical questions and modelling choices

- Huygens imagined motion passing successively among hard elastic particles, allowing arrangements beyond a straight line. See [Treatise on Light, chapter I (1690, English translation)](https://www.gutenberg.org/cache/epub/14725/pg14725-images.html). The one-dimensional ring, five-component internal motion and two-body contact rule are experimental assumptions here.
- Translation relative to a medium and local time in [Lorentz’s 1904 paper](https://paulba.no/paper/Lorentz04.pdf) motivate separating motion known to the experimenter from quantities accessible to internal instruments. We prescribe no length contraction, time dilation or expected null. The clock conversions varied below are our own hypothesis.
- For numerical dispersion see [Langtangen’s analysis of two-dimensional differences](https://hplgit.github.io/INF5620/doc/pub/H14/wave/html/._main_wave004.html). The combination of advection, springs and receiver position below follows from this code.
- [Lew et al. (2003)](https://authors.library.caltech.edu/records/87fjr-qhc90) integrate elastic elements at independent steps. [Lamport (1978)](https://lamport.azurewebsites.net/pubs/time-clocks.pdf) discusses event order in distributed processes. We borrow independent steps and partial order. We check conservation and arrest separately for our contact law.

[Four earlier dilemmas](ETHER_PARADOX.md) asked which material properties hide effects in a common sea. Here we question the computation supporting the instruments. Three worlds are distinguished.

| World | Retained | Out of scope |
|---|---|---|
| [Two-dimensional `World`](../../research/aether-sea/src/continuum.rs) | Rotation, light, strain and planar momentum. Gravity, pressure, heat and relaxation vary by experiment. | Instant global incompressibility projection through independent local exchanges alone |
| [Moving one-dimensional `Strand`](../../research/aether-sea/src/strand.rs) | Same rotation and light, elasticity, relaxation, longitudinal motion, recoil and heat loss | Two-dimensional vortices, pressure projection, gravity, full motion of both cavities, overtaking or changing neighbours |
| [One mode in a uniform continuum](../../research/aether-sea/src/lab/paradox/frames/smooth.rs) | Infinitesimal light, rotating hand and transported stress memory | Scatterers, recoil from intense light, spatially varying speed and clock formation |

<a id="read"></a>
## 1. What can a hand tell us?

`World` and `Strand` implement [`Turn`](../../research/aether-sea/src/lib.rs). In the unit vector $n=(x,y,z,w,u)$, rotation of $(x,y)$ supplies a clock hand, $z$ tilt and $w$ light. Prepare two runs with opposite directions of light. The reader gets only `ear,hand_x,hand_y,tilt,light`. A and B label two experiments at the same window. Only the separate `body` experiment tracks two actual objects.

In each run take the first two positive-to-negative crossings of $w$ and measure their separation $P_+, P_-$ in turns of the hand. The [reader](../../research/aether-sea/src/instruments.rs) checks for amplitudes reaching $\pm10^{-10}$ on opposite sides and interpolates linearly between two samples. Leave an unreadable result blank.

$$
 D = \frac{P_- - P_+}{P_- + P_+}.
$$

Assume a uniform elastic medium, equal wave numbers, direction $\hat k$, a constant hand speed and light speed $c=2$. The angular frequencies are $c|k|\pm (U-V)\cdot k$, giving $D=(U-V)\cdot\hat k/c$. This is an external benchmark. **Two measurable intervals alone establish neither a stable period nor a unique wind speed.**

Uniform trials start at the [earlier circuit experiment’s](ETHER_PARADOX.md#ring) rotation radius $r=0.12$ with $\Omega=\sqrt{1-2\,\mathrm{depth}\,r^2}$. Excite light by setting the angle in the $(w,u)$ plane to $A\cos(k\cdot x)$ with angular velocity $\pm A b\sin(k\cdot x)$. Normally $A=10^{-6}$. At small amplitudes the light scale is $A\sqrt{1-r^2}$. The experimenter matches phase, wavelength and strength in both directions and places the observation window where the hand and light are read. This setup omits spontaneous formation of an emitter from matter.

```sh
cargo build --offline --release -p aether-sea -j 1
s=target/release/sea
"$s" frames trace 0.4 | "$s" paradox periods
"$s" paradox periods < docs/frames/trace.csv
```

Both give $P_+=0.52484423508,\ P_-=0.78738170432,\ D=0.20007032429$. Reread without times, positions, velocities, grid spacing or execution order. [Raw hand](../frames/trace.csv) · [Reading](../frames/periods.csv)

<a id="square"></a>
## 2. Finer time steps sharpen a grid artefact

[Implementation](../../research/aether-sea/src/lab/paradox/frames/square.rs) · [Grid and angle](../frames/grid.csv) · [Observatory](../frames/index.html#angle)

Use integer wave numbers $(5,0)$ and $(4,3)$ in a periodic square of side 8. Both give $|k|=2\pi\cdot 5/8$ and wavelength 1.6. Turning the beam and wind together by 36.87° relative to the grid is equivalent to rotating the grid. Also test a reflection $(4,-3)$ and quarter turn $(0,5)$. Observe for two laboratory units at wind 0.4 and step 1/64. Read the field advanced by `World::step` through the hand.

| Grid | Spacing $h$ | Parallel, axial | Parallel, oblique | Normal, axial | Normal, oblique |
|---|---:|---:|---:|---:|---:|
| 16² | 0.500 | 0.111002 | 0.150520 | < 3×10⁻¹⁶ | 0.015434 |
| 32² | 0.250 | 0.176333 | 0.187134 | < 3×10⁻¹⁶ | 0.004189 |
| 64² | 0.125 | 0.193977 | 0.196744 | < 3×10⁻¹⁶ | 0.001069 |
| Elastic continuum | Limit of 0 | 0.2 | 0.2 | 0 | 0 |

Why does the crosswind appear? Apply the grid springs to a plane wave. The sum of squared neighbour differences gives the wave number $K_h$. Centred advection sees another wave number $s_h$.

$$
 K_h=\frac{2}{h}\sqrt{\sum_j \sin^2(k_jh/2)},\qquad
 (s_h)_j=\frac{\sin(k_jh)}{h},\qquad
 D_h=\frac{(U-G)\cdot s_h-(V-G)\cdot k}{cK_h}.
$$

For an oblique beam $s_h$ and $k$ generally differ in direction. Even when $U\cdot k=0$, $U\cdot s_h$ can survive. The expansion $s_{h,j}=k_j-k_j^3h^2/6+\cdots$ gives leading leakage proportional to $h^2$. At 32², reversing just the wind or reflecting the orientation reversed the sign. **A false signal can pass a reversal control.**

With the same 32² crosswind and steps 1/32, 1/64 and 1/128, $D$ reads 0.00415039, 0.00418932 and 0.00420115. The spatial operator predicts 0.00420385. Temporal error shrinks while spatial error remains.

Normally use $b=cK_h$ to favour a single travelling grid wave. This changes launch velocity amplitude with resolution. Matching initial conditions in `same_launch` with $b=c|k|$ gives oblique parallel-wind readings of 0.151333, 0.186315 and 0.196473. The prediction $D_h$ assumes a semidiscrete small wave and ideal reception. It excludes finite time steps and interpolation at a moving window.

<a id="slide"></a>
## 3. Slide the grid while tracking the window

[Grid velocities](../frames/slide.csv) · [Space-time strips of displacement](../frames/strips.csv) · [Observatory](../frames/index.html#grid)

Advance the medium at $U-G$ and move the window by $(V-G)t$. Wrap positions periodically and use cubic interpolation with four nearby points per axis. Interpolate the field before reading the hand, without using the known wave number to repair reception. This coordinate transformation applies to uniform elastic small waves. A moving mesh for the full `World` with heat and bodies remains outside the test.

| Grid | $G=-0.4$ | $G=0$ | $G=+0.4$ | Still medium with $G=+0.4$ |
|---|---:|---:|---:|---:|
| 16² | **−0.031214** | +0.111002 | +0.247892 | +0.139792 |
| 32² | +0.144029 | +0.176333 | +0.208266 | +0.032526 |
| 64² | +0.185982 | +0.193977 | +0.202001 | +0.007963 |
| Continuum | +0.2 | +0.2 | +0.2 | 0 |

The first three columns have $U=+0.4,\ V=0$. At 16² each wavelength has only 3.2 points. For $G=-0.4$ the operator already predicts $D_h=-0.0139195$. Time integration, receiver interpolation and crossing errors add to this. Advection over the grid and motion of the window do not cancel exactly on a finite mesh.

- $(U,V,G)=(0.4,0,0.4)$ and $(0,-0.4,0)$ give identical pairs of input velocities and the same result. This control changes only coordinate labels.
- At $(0.4,0.4,0)$ the window rides the medium. Yet at 16² we read $D=-0.139792$, the same as at $U=V=0,\ G=-0.4$. The grid itself supplies a detectable reference for motion.
- As $h\to0$, $s_h\to k$ and $K_h\to|k|$. The term that disappears is $G$. Under the known elastic law what survives is a projection of $U-V$. External $U$ and $V$ cannot be determined individually.

<a id="body"></a>
## 4. Changing the grid looks like reversing the wind at two bodies

[Preparation and classification](../../research/aether-sea/src/lab/paradox/harbour/body.rs) · [All cases](../frames/body.csv) · [Observatory](../frames/index.html#observer)

Separately from uniform hands prepare two [previously studied rotating regions](ETHER_PARADOX.md#world) in a square of side 32, with centre separation vector $(6,16)$ and reference flash coefficient 0.002. Enable relaxation, gravity, induction and resistance. Both regions can deform or disappear. The laboratory tracks them and extracts local values. Give the reader 44 samples per hand of light and tilt at increments of 1/32 turn, with quantum $10^{-8}$.

Fix three templates at 32² and step 1/16 for winds $-0.25,0,+0.25$. Sum squared differences between integer readings and each template. Report the wind of the unique closest template, if any. Accuracy on the original apparatus comes from using the same data as templates.

| Change | Correct / 3 | Answer for +0.25 | Points changed under wind reversal among 88, source / receiver |
|---|---:|---:|---:|
| Original, 90° rotation, one-cell shift | 3 each | +0.25 | 41 / 0 |
| Step 1/32 | 3 | +0.25 | 42 / 0 |
| Two local step seeds, two-process exchange | 3 each | +0.25 | 42 / 0 |
| Shift by 0.375 cell | 2 | **−0.25** | 44 / 0 |
| Shift by 0.375 cell at fixed initial light energy | 2 | **−0.25** | 44 / 0 |
| Rotation by 36.87° | 2 | **−0.25** | 44 / 0 |
| 64², step 1/32 | 2 | **−0.25** | 42 / 0 |
| Carry stress memory | 2 | **−0.25** | 42 / 0 |
| Alignment normal to the wind | 2 | +0.25 | 0 / 0 |
| No emission | 1 | −0.25 | 0 / 0 |
| Remove strain-dependent relaxation | Missing | Missing | Missing |

Shifting by 0.375 cell changes the +0.25 record by up to **7,713 divisions** relative to the original +0.25. Reversing the wind after the shift changes it by at most **1,986 divisions**. Wind has a detectable effect within an apparatus. The reading fails to transfer across apparatuses. Always answering −0.25 even in darkness also exposes a weakness of nearest-template selection.

A whole-cell shift preserves all 88 readings at every wind. A shift of 0.375 cell samples the flash profile at different radii with identical coefficients. Initial light displacement is zero, so injected light energy is $\rho h^2\sum_i p_{w,i}^2/2$. It rises about 0.96% from $8.8720703\times10^{-7}$. Lowering the coefficient to 0.00199043 to match energy leaves a deviation of up to 7,690 divisions and the same error in classification. Matching energy under rotation and refinement also preserves the direction of misclassification. Total light alone cannot explain it.

Zero at the receiver refers to this window and resolution. Oblique rotation changes the relation to periodic images and centre positions within cells. Translation changes sampling of the initial profile and contours of the detection region. Several effects could explain source-side misclassification. In the two-dimensional process pair [the parent retains global updates](ETHER_PARADOX.md#process).

<a id="strand"></a>
## 5. Remove fixed sites and give the medium its own distances

[`Strand`](../../research/aether-sea/src/strand.rs) · [Light through grains](../frames/free.csv) · [Eight resamplings](../frames/ensemble.csv) · [Watch the grains move](../frames/index.html#grains)

Evolve positions $X_i$, velocities $v_i$ and internal directions with tangent velocities $(n_i,p_i)$ on a ring of circumference 8. Keep neighbour order fixed, with $l_i=X_{i+1}-X_i$ away from the seam. Rest lengths $l_i^0$ are uniform weights from $[0.77,1.23)$ normalised to sum to 8. The reference seed is 73. Also test uniform spacing. Discrete adjacency now travels with matter. There are no fixed cells in space.

Grain mass is $m_i=\rho(l_{i-1}^0+l_i^0)/2$. Let $c_L=3$ be the longitudinal speed parameter, $b_d$ the permanent internal springs, $\mu$ the relaxing shear modulus, $a_i$ its stress-free difference and $S$ the projection onto the relevant components. With $\Delta n_i=n_{i+1}-n_i,\ r_i=S\Delta n_i-a_i$ define edge energy by

$$
 E_i=\frac{\rho c_L^2}{2l_i^0}(l_i-l_i^0)^2+
 \frac{\rho\sum_d b_d(\Delta n_{i,d})^2+\mu |r_i|^2}{2l_i}
$$

Our hypothesis couples internal springs and longitudinal motion through a common length. Axial force on the left is $\partial E_i/\partial l_i$, with its opposite on the right. Stretching an internal spring exerts axial force too. Project internal impulses onto each grain’s tangent plane. For relaxation use [the existing midpoint edge stress](../../research/aether-sea/src/shear.rs), evaluate force at the corresponding $r_i$ and add the two-dimensional loss divided by $l_i$ to heat.

Between contacts the centre of mass drifts at constant velocity. Advance [internal free motion](../../research/aether-sea/src/flight.rs) by fourth-order Runge–Kutta and reproject onto the unit sphere. Reject contacts with length outside 0.5–1.5 times its initial value, excessive relative speed or unresolved time steps. This experiment concerns small deformations.

Start the window 0.37 of the way along the first edge, with wave phase origin there too. When a contacting edge spans the window, interpolate its endpoint fields linearly. As grains pass the window, the hand comes from different pairs. A stationary window needs no elapsed time. For the moving-window control the laboratory computes position from grain elapsed time. Normally stop after two turns.

| Grains | Long-wave $D$ at wind +0.4 | Long-wave $D$ at zero wind | $D$ at wavelength 1.6 and wind +0.4 |
|---:|---:|---:|---:|
| 16 | 0.198455 | −0.0004900 | 0.234245 |
| 32 | 0.200160 | −0.0001298 | 0.224239 |
| 64 | 0.200054 | −0.0000293 | 0.199417 |
| 128 | 0.199932 | −0.0000038 | 0.200691 |

Fix the maximum step at 1/256. The long wave has wavelength 8 as in the previous circuit experiment. The short one matches the square-grid comparison. Both launch at $b=c|k|$. More grains do not improve every condition monotonically. Moving only the window at −0.4 in place of the medium at +0.4 reproduces the long-wave readings to ten decimals. Riding the medium restores the zero-wind reading.

- **Does repartitioning matter?** For each $N=16,32,64$ use eight pairs of seeds for rest lengths and contact intervals, with maximum step $1/(2N)$. Compare ±0.4 and 0 on each realisation. At 64 grains the odd part $[D(+0.4)-D(-0.4)]/2$ ranges from 0.19988633 to 0.19995668 and the largest absolute zero-wind result is 0.00003938. This range describes eight cases and carries no population confidence level.
- **Does light push grains?** At 64 grains maximum strain reaches $1.04\times10^{-12}$ with weak light and $6.12\times10^{-4}$ at amplitude 0.05. Adding sinusoidal compression of amplitude 0.08 to initial velocity gives about 0.0268. Without emission no interval can be measured.
- **How much of the sea survives?** The elastic control uses $\rho=1$ and permanent light spring $b_w=4$. Linear relaxation uses $\rho=0.25,\ \mu=1,\ b_w=0,\ \tau=2$. Both have high-frequency light speed 2. `joint` adds nonlinear relaxation and internal coupling on each edge. Gravity and pressure in two dimensions remain outside this ring model.

<a id="order"></a>
## 6. Select the next encounter without advancing everyone at once

[Selection order](../frames/order.csv) · [Separate owners](../frames/relays.csv) · [Contact law](../../research/aether-sea/src/strand.rs) · [Thread exchange](../../research/aether-sea/src/strand/relays.rs)

Each edge has an interval $\delta_i$. By default a separate random stream per edge draws $[0.6,1)$ times the maximum step. Each grain keeps two remaining waits until its next contacts to left and right, initially half the respective intervals.

1. Choose the earlier neighbour. A tie favours the lower edge number, an asymmetry introduced by the computer.
2. Only mutually selected edges may act. Each endpoint moves freely for its chosen duration and subtracts that duration from its other wait.
3. Return impulses to both endpoints and update edge memory within the same contact. The wait to revisit that edge is $(\delta_i+\delta_i^{\rm next})/2$. Distant grain times stay untouched.

Enabled edges share no grains. Separate random streams make these two updates commute. Contacts sharing a grain retain their required order. `Run` is a sequential executor with a candidate list and no earliest-time selection. `Strand::listen` gives each grain a thread that lends it to a neighbour and waits for its return. Only contacts spanning a fixed window pass to a separate reader. Initial conditions are shared. During execution there is no time broadcast or central candidate list. Wall-clock timeouts serve only to detect failure.

Use 32 grains, maximum step 1/64 and two turns at the window. Compare 112 samples at increments of 1/64 turn per run, 224 in total, at quantum $10^{-10}$.

| Selection | Total forward contacts | Both raw records match | Changed divisions | $D$ |
|---|---:|---|---:|---:|
| Queue front | 32,618 | Reference | 0 | 0.20007032 |
| Back | 32,682 | Yes | 0 | 0.20007032 |
| Random | 32,617 | Yes | 0 | 0.20007032 |
| Contact seed 211 → 37 | 32,543 | No | 191 | 0.20001812 |
| Uniform intervals on every edge | 26,029 | No | 223 | 0.20016519 |

Totals vary with the progress of distant grains at the cutoff. With eight independently owned grains the raw hands matched their respective baselines in all 12 cases spanning elasticity and linear relaxation, three winds and two thread startup orders. This included the error $D=0.0039795$ in the still elastic case with eight grains. Accuracy and invariance to execution order need separate checks.

<a id="audit"></a>
### The return of “now” in a balance sheet

[External audit](../../research/aether-sea/src/strand/audit.rs) · [Balance including heat](../frames/balance.csv)

A separate audit with intense light and compression externally accumulates free-motion durations per grain. Once each grain passes audit time 4, take the last saved copies of grains and edges before that time and drift through the remaining duration to 4. This leaves the live steps unchanged. Each contact gives opposite impulses for momentum. Edge energy needs both positions at one instant.

| Linear relaxation, irregular intervals | $E_{\rm end}-E_0+Q$ with mixed latest values | Same quantity at aligned times |
|---|---:|---:|
| 1/64, front | $5.4743\times10^{-4}$ | $5.1836\times10^{-6}$ |
| 1/64, back | $9.4904\times10^{-4}$ | $5.1836\times10^{-6}$ |
| 1/512, front | $4.2845\times10^{-6}$ | $9.8717\times10^{-8}$ |
| 1/512, back | $1.5455\times10^{-5}$ | $9.8717\times10^{-8}$ |

Integration error survives alignment. **Given a common initial surface and unit of time the laboratory can reconstruct simultaneity without distributing a clock to every grain.** The successful runs so far retain that structure.

<a id="clocks"></a>
## 7. What if time units disagree around a loop?

[Contact conversions](../../research/aether-sea/src/strand.rs) · [Experiment](../../research/aether-sea/src/lab/paradox/frames/mobile/clocks.rs) · [All clock cases](../frames/clocks.csv) · [Replay waiting directions](../frames/index.html#clocks)

To question shared units further, let one unit on edge $i$ count as $L_i$ at the left grain $i$ and $R_i$ at the right grain $i+1$. Multiply the waits by these factors. Free motion uses grain units, while impulses and stress relaxation use edge units. This affects internal motion including light. **We put a clock conversion directly into the dynamics** as a new hypothesis. The time differences are imposed here. A change in printed units alone would leave motion unchanged.

Suppose each grain advances at a constant rate $s_i>0$ relative to a common time. Matching the two times on an edge requires $s_{i+1}/s_i=R_i/L_i$. Returning to the same grain around the ring requires

$$
 H=\prod_i\frac{R_i}{L_i}=1.
$$

Conversely when $H=1$, choosing units for one grain determines all others around the ring. This is **the condition for consistent contact scales at constant clock rates**. Event order alone and rates that can vary over time are separate questions. The code records $\log H$. Its value never triggers a stop.

### Why is there an upper bound on the time to arrest?

Write $A_i$ for a grain’s accumulated free motion. For any edge, the interval between consecutive contacts in its own units has width at most $\Delta$. Use zero as the left endpoint before the first contact. Neither endpoint can skip its next appointment, so $A_i/L_i$ and $A_{i+1}/R_i$ lie **in the same interval**. Thus

$$
 \left|A_{i+1}-q_i A_i\right|\le R_i\Delta,\qquad q_i=R_i/L_i.
$$

Go once around the ring, naming any grain 0, to obtain

$$
 |1-H| A_0\le \Delta \sum_{i=0}^{N-1} R_i\prod_{j=i+1}^{N-1} q_j.
$$

Put $L=1-\epsilon,\ R=1+\epsilon$ on every edge. For $\epsilon\ne0$ the geometric series simplifies.

$$
 \boxed{\displaystyle A_i \le \frac{(1-\epsilon^2)\Delta}{2|\epsilon|}}
$$

Each edge also has a positive minimum interval. A finite population with bounded ages cannot continue to meet infinitely often. **Under mutual choice, unless a mechanical rejection or an external cutoff intervenes first, the candidates run out.** At unit conversion around the ring this inequality gives no such conclusion. The argument uses exact arithmetic. In finite precision we compare the maximum age in each run with the bound.

### How long could the system move?

Use 32 grains, maximum interval 1/64, seed 211 and wind +0.4. Normally observe for two turns. Each edge has one fast and one slow end. Alternating reversals and a reversal halfway around both give a loop factor of 1. Contact and hand counts below refer to the forward run. Report $D$ only if both runs yield an interval.

| Pattern | Bias $\epsilon$ | Contacts | Hand turns | Enabled pairs | $D$ |
|---|---:|---:|---:|---:|---:|
| Alternate | 0.0002 | 32,618 | 2.00130 | 10 | +0.200067 |
| Reverse at halfway | 0.0002 | 32,515 | 2.00011 | 10 | +0.201245 |
| Same direction throughout | 0.002 | 3,319 | 0.20357 | 0 | Missing |
| Same direction throughout | 0.0002 | **25,366** | **1.55811** | **0** | **+0.190219** |
| Opposite direction | −0.0002 | 31,970 | 1.96320 | 0 | +0.210078 |
| Same direction, usual window | 0.00002 | 32,603 | 2.00129 | 12 | +0.199088 |
| Same, extended to 64 turns | 0.00002 | **272,086** | **16.72550** | **0** | **+0.199088** |
| Also make all intervals equal | 0.0002 | 0 | 0 | 0 | Missing |

In the last trial everyone chose the right neighbour from the start. With irregular intervals and $\epsilon=0.0002$, front, back and random execution all halted at 25,366 contacts. When the queue emptied, querying all grains again yielded no mutual choices. Seed 37 gave 28,879 contacts. Halving the step with seed 211 preserved the count of 25,366, yet the hand stopped at 0.77881 turns and the reverse interval became unreadable. The bound concerns **grain age**. Contact counts and hand rotations are separate quantities.

At zero wind, again with 32 grains and seed 211, $\epsilon=0$ gave $D=-0.000126$, $+0.0002$ gave $-0.009732$ and $-0.0002$ gave $+0.009445$. The direction of clock conversion entered the optical reading. At the final mark an observer with only that clock cannot distinguish a halted world from delayed light.

<a id="continuum"></a>
## 8. Reread the light without a grid or time integration

[Continuum solution](../../research/aether-sea/src/lab/paradox/frames/smooth.rs) · [Resolution and reading](../frames/continuous.csv) · [All crossings](../frames/recurrence.csv) · [Waveforms](../frames/signals.csv) · [Observatory](../frames/index.html#memory)

Solve independently of contacts for a uniform infinitesimal wave. In material coordinates let $w$ denote light displacement, $p$ its velocity and $a$ stress-free displacement. Write $b=c|k|,\ 2\gamma=1/\tau$. Set $\gamma=0$ for elasticity and $\tau=2$ for linear relaxation. Primes denote derivatives following one material element.

$$
 w'=p,\qquad p'=-b^2(w-a),\qquad a'=2\gamma(w-a).
$$

The quantity $a+2\gamma p/b^2$ is constant. Calling it $w_\infty$, the difference $w-w_\infty$ oscillates with damping. For hand angle $\theta$, compute $t=\theta/\Omega$. The element now at the window had initial phase $\phi=k(V-U)t$. Remove the common amplitude factor and set $q=\cos\phi,\ p_0=\pm b\sin\phi,\ \nu=\sqrt{b^2-\gamma^2}$. Then

$$
\begin{aligned}
 w_\infty &= a_0+2\gamma p_0/b^2,\\
 w(t) &= w_\infty + e^{-\gamma t}
 \left[(q-w_\infty)\cos(\nu t)+
 \frac{p_0+\gamma(q-w_\infty)}{\nu}\sin(\nu t)\right].
\end{aligned}
$$

Evaluate $q,p_0,w_\infty$ for each element being observed. A constant $w_\infty$ along a grain varies at a window through which successive grains flow. There is no spatial grid or numerical step advancing the world. Assumptions include conversion between observer phase and uniform time, periodic boundaries and an initial wave. Sampling rate still affects crossing precision.

Observe four turns at wavelength 8 and wind +0.4 with a stationary window. Sample the continuum solution 2,048 times per turn and read the grain ring at contacts.

| Material and preparation | $P_+$ | $P_-$ | First $D$ | Next forward interval |
|---|---:|---:|---:|---:|
| Elastic continuum | 0.524524 | 0.786786 | 0.200000 | 0.524524 |
| Linear relaxation, continuum | 0.477584 | 1.416312 | 0.495660 | **2.540553** |
| Linear relaxation, 64 grains | 0.477603 | 1.415790 | 0.495506 | **2.542012** |
| Cancel residual displacement, continuum | 0.518076 | 0.786228 | 0.205590 | 0.536828 |

The usual preparation has $a_0=0$. Only in the last row does the experimenter seed $a_0=-2\gamma p_0/b^2$. This cancels residual displacement. Travelling light still decays and initial phase still matters. **The earlier long interval survives in a uniform linear model without a fixed grid.** This memory law alone suffices to produce the effect. The calculation leaves other aspects of the nonlinear sea unexplained.

<a id="paradoxes"></a>
## 9. Where did four contradictions appear in the system?

The [observatory](../frames/index.html) places internal hands and external fields beside controlled comparisons. We keep the four costs separate. Each screen shows its own trials. Changing conditions in one leaves other recorded histories intact.

| Question | Try in the observatory | Implementation consequence |
|---|---|---|
| [Mechanics and pressure](../frames/index.html#pressure) | At 1/8 turn of the source hand, subtract two worlds receiving opposite zero-sum impulse patterns. Return the time slider to zero. | In the same update 12/1,024 sites light up with finite longitudinal waves and 960/1,024 under incompressibility. The latter reflects the cost of nonlocal pressure projection. |
| [Drag and memory](../frames/index.html#memory) | Switch between the continuum and 64 grains. Follow the white crossings with transported memory. | The sea carries both light and earlier deformation. A crossing interval ceases to be a direct circuit time. |
| [Heat and recoil](../frames/index.html#heat) | Increase the number of motions exchanging heat. In a separate test change the recipient of recoil. | More partners in equipartition reduce the calorimeter’s share. Excluding a fixed support leaves a net contact impulse. |
| [Detection limits](../frames/index.html#observer) | Shift the calibration apparatus. Switch an ideal measurement from a round trip to a circuit. | Detector accuracy and identifiability are separate. Different material scales can yield identical hands. |

The pressure display uses [the `pulse` impulse](../../research/aether-sea/src/lab/paradox/harbour/shadow.rs). Colour quantises the logarithm of $|\Delta v_x|$. Black may include small nonzero values. One site off the receiver centre the initial difference is zero with finite longitudinal waves and $-9.5844\times10^{-6}$ with incompressibility. Separately, [earlier records](../paradox/pulse.csv) give maximum light and tilt differences of 0 and $3.2695\times10^{-11}$ by 3/16 turn of the receiver. These measure different quantities. Incompressibility assumes simultaneous access to the full domain. It supplies no evidence of superluminal light.

### Scope

- **What survives.** Light travels in moving one-dimensional matter. Local rotation reveals a trace of motion relative to the medium without global update instructions. The long interval due to memory persists without discrete space.
- **What the computer still supplies.** An initial surface, circumference, order of grains, mutual choice, emission, window and upper step bound. A common time can sometimes be recovered implicitly from grain motion. Hiding external timestamps and grid data from the reader leaves that structure intact.
- **Where it breaks.** Instant global pressure costs locality. Passive bilateral encounters can stall when conversions cease to agree. Both effects follow from the chosen laws. Whether we can retain all two-dimensional material properties and the birth of bodies while removing grid, adjacency and time scale together remains open.

[18 tables and reproduction commands](../frames/README.md) · [Four earlier dilemmas](ETHER_PARADOX.md) · [Research purpose](../../ARCHITECTURE.md#research)

Next we [remove the ring’s neighbours and length](ETHER_ORIGIN.md). Starting with grains remembering contacts, we ask whether light alone reveals world size.
