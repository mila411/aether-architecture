# A clock made of aether on the plane where light disappears

In the [previous experiment](THREADS.md#readback) waves of opposite displacement met. The central point stayed dark. A later probe differed in waveform by about 0.00279% on the laboratory clock. Now let the receiving site, unit of time and length of the ruler move as well. The observer has a single record from its own world.

[Results](#finding) · [Sources and assumptions](#sources) · [Formation](#birth) · [Dark plane](#dark) · [Readout](#read) · [Two probes](#symmetry) · [Causal controls](#cause) · [Reflection](#twins) · [Which axis?](#axes) · [Delayed probes](#delay) · [Identification limits](#limits) · [Numerical checks](#checks) · [Reproduction](#replay)

In the [next experiment](EXCHANGE.md) the later sources also arise from two observers’ rotations. Can they distinguish early light from apparatus variation without matched emission strengths and times?

<a id="finding"></a>
## 1. What could one central observer learn?

**Even where light cancels, the oscillation of later light can distinguish some unseen pasts.** What can be read depends on how the probe illuminates the field.

In the strictest [four-direction test](#axes) prior light came along $X$ in one world and $Y$ in another. Oscillations at three sites, clocks, distances, locations and local spin currents all matched until the probe. Sending matched light from four directions tilted the observer’s internal oscillation in opposite senses. On a 145³ grid the readings $1/8$ turn after reception began were $+4.07\times10^{-8}$ and $-4.07\times10^{-8}$. The centre alone can read this.

- **Where was the difference?** In [two specimens with identical observer surroundings](#parts) differences of axis confined to the exterior medium produced a response even at an unmoving centre. Removing differences everywhere left the centre dark.
- **What was unreadable?** [Probing from two directions alone](#symmetry) leaves the centre dark whether or not the two earlier beams straddled it. Discarding optical sign alone can also make [two histories indistinguishable](#twins).
- **What assumptions mattered?** Later probes are symmetric and the observer records signed tilt. Just 0.01% amplitude mismatch between axes gave a comparable response. A single wave from an unknown emitter cannot uniquely establish prior illumination here.

Extending [the wait](#delay) from 8 to 20 in a 219³ specimen reduced optical energy inside the sphere to about 1/175 while increasing the probe response about 4.23 times.

[Four-direction notebooks](../records/eye_axes_light.csv) · [Ledger for later checking](../records/eye_axes_lab.csv) · [Receiver](../../research/aether-optics/examples/ether_eye/receiver.rs) · [Record-only reader](../../research/aether-optics/examples/eye_read.rs)

<a id="sources"></a>
## 2. What comes from historical sources?

[Thomson, On Vortex Motion, section 1](https://www.cambridge.org/core/journals/earth-and-environmental-science-transactions-of-royal-society-of-edinburgh/article/abs/vion-vortex-motion/199D3A4D9A2315DAD8D7B709EB9BEA25) sought origins of matter in motion of a space-filling perfect fluid. We ask whether the same medium can also make the measuring matter. See [an independent check](THREADS.md#fluid) for the source fluid.

[Michelson and Morley’s 1887 experiment](https://www.gutenberg.org/files/70888/70888-h/70888-h.htm) superposed light from two paths to look for fringe displacement with instrument orientation. Here borrow the use of darkness under symmetric conditions. Mirrors, beam splitter and Earth motion are absent.

Take [the previous three-dimensional field](THREADS.md#medium). Each site has internal displacement $\mathbf q=(x,y,z)$ and optical displacement $w$. **Keep spatial axes $X,Y,Z$ distinct from internal axes $x,y,z$.** Internal spring energy and optical spring displacement are

$$
s=x^2+y^2+z^2,\qquad V(s)=\tfrac12 s[1+\beta s(s-2)],\qquad
u=w-gz(x^2+y^2).
$$

Springs proportional in energy to squared neighbour differences of $\mathbf q$ and $u$ connect sites. Normally $b=c=1,\ \beta=0.5,\ g=0.2,\ \chi=0$. Scalar light, internal oscillation, nonlinearity, coupling, assembly and recording below are [our extensions](MATTER.md#sources). No equation sets ruler contraction or clock delay.

<a id="birth"></a>
## 3. Aether before assembly

[Initialise](../../research/aether-optics/examples/ether_eye/apparatus.rs) uniform displacement in a periodic cube of side 24, without light. The experimenter selects the centre. Initial velocity variation is at most 1%.

$$
\begin{aligned}
\mathbf q(\mathbf r,0)&=(a,0,0),\quad a=0.55,\\
\dot{\mathbf q}(\mathbf r,0)&=(0,a\omega[1+\eta\exp(-|\mathbf r|^2/2.5^2)],0),\\
\omega^2&=1+\beta a^2(3a^2-4),\quad \eta=0.01.
\end{aligned}
$$

$\omega$ is the circular angular velocity balancing local springs without variation. Thereafter evolve only by [the common rule](../../research/aether-optics/src/matter.rs). Internal spin density is $\ell=x\dot y-y\dot x$. Trace from the centre along $\pm Z$ and locate the first half-central value on each side.

Here is the 73³ example from [all formation records](../records/eye_growth.csv). Mean density is 0.22071. Blanks indicate no half-height position.

| Time since preparation began | Central $\ell$ | Width found from instantaneous half-height |
|---:|---:|---:|
| 0 | 0.22290 | |
| 20 | 0.24405 | |
| 24 | 0.27900 | |
| 28 | 0.37783 | |
| 32 | 0.60946 | 8.5611 |
| 40 | 0.92827 | 9.6762 |
| 52 | 0.90919 | 10.0846 |

By preparation time 32 the centre-to-mean ratio reaches 2.76 and on 49³ it reaches 2.77. Without variation, or with identical variation on linear springs $\beta=0$, neither grid gives two endpoints in checks every 4 through time 52. Our nonlinearity helps amplify the variation. Trigger and location are present in initial conditions.

Only once at preparation time 32 name the endpoints A and B and centre M. Subsequently all three follow their respective local flow. Spin current on each face and marker speed are

$$
J_{i\to j}=\frac{b^2}{h}(y_i x_j-x_i y_j),\qquad
\dot{\mathbf r}_{\rm mark}=\frac{\mathbf J}{\ell}.
$$

Local springs and optical coupling act radially in $x,y$, so changes in $\ell$ come from exchanges with neighbours. Combine opposite face currents at sites. [Interpolate current and density separately by trilinear interpolation](../../research/aether-optics/src/matter/volume.rs) before division. Position updates use the next velocity at the predicted position too. No restoring force towards the origin or constraint to the plane. Fail on $\ell\le0.01$, crossing the grid edge or losing the clock.

**Is it the same ruler?** In 73³ without illumination advance 8 beyond preparation time 32. Spacing of the original marks **contracts** from 8.5611 to 6.6566. Instantaneous half-height width **expands** to 9.6762. Relabelling the contour as the same body’s ends every time reverses the apparent change.

Equations supply flow. The experimenter adds massless markers following it, three apertures and recording. The oscillating body acts back on light through shared springs. Neither tracking nor recording adds a force. A living observer assembling its own memory remains outside this model.

<a id="dark"></a>
## 4. Verify that the earlier light went unseen

Define laboratory $t=0$ as the end of preparation. The [source](../../research/aether-optics/examples/ether_eye/illumination.rs) imparts $\dot w$ once and leaves. All other displacements and velocities remain untouched at injection.

$$
F(X,Y,Z)=\max(0,1-(X^2+Y^2+Z^2)/2.5^2)^3
$$

$$
\Delta\dot w=A[F(X+3.5,Y,Z-d)-F(X-3.5,Y,Z-d)].
$$

No earlier light uses $A=0$. Earlier beams straddling the centre use $A=1,d=0$. Shift both along $Z$ with $A=1,d=2$ for another specimen. In every case reflection across $X=0$ gives odd $w,z$ and even $x,y$. Normal spin current also vanishes. Even markers moving within the plane cannot read the first light.

Until the next exposure the [laboratory](../../research/aether-optics/examples/ether_eye/experiment.rs) checks maximum magnitudes of $w,\dot w,z,\dot z$ at **every step on the full plane and at all three moving markers**. Stop if any deviates from zero. The odd grid has sites directly on the plane.

Off the plane things change. On 97³ at $d=2$, site $(0.25,0,0)$ gave peak $|\dot w|$ about 0.0455. A gradient sensor or thick receiver could have felt the initial light. **The whole body need not have escaped it.** Only the receiving degrees of freedom at these three points were dark.

<a id="read"></a>
## 5. What may a notebook contain?

The [receiver](../../research/aether-optics/examples/ether_eye/receiver.rs) takes only local $(x,y,z)$. Its hand is $(x,y)$ and it reads light via tilt $s_{\rm eye}=z/|\mathbf q|$. There is no separate $w$ measurement or source notification. Internal $z$ appears as an optically coupled degree of freedom in the spring law. Preserving tilt sign in the record is an assumption.

1. From consecutive hand directions measure [local rotation increments](../../research/aether-optics/src/matter/clock.rs). Fail on reversal, stopping or unresolved rotation. Missing a whole turn or more between consecutive samples can go undetected.
2. Each point begins reading independently at its first crossing of $|s_{\rm eye}|=10^{-8}$. Interpolate the threshold linearly in rotation angle. Keep no count of dark steps or elapsed time since emission.
3. Then sample tilt every $1/32$ turn of that hand. Including the start, 25 readings span exactly $3/4$ turn. Neither start nor steps are shared among the three.
4. Normally stop externally 12 units after the probe, or 16 in section 8. Leave all 25 cells blank for an incomplete record. A blank supplies no measured duration of darkness. Laboratory `unfinished` distinguishes a cutoff after reception began.

Why could a clock change even in darkness? Let $\phi=\arg(x+iy)$. In a smooth region the moving hand satisfies

$$
\frac{d\phi(\mathbf r(t),t)}{dt}
=\frac{\ell}{x^2+y^2}+\dot{\mathbf r}\cdot\nabla\phi
$$

The first term is local rotation and the second motion through a phase distribution. $z=w=0$ fixes neither. This interpretation follows from differentiating displacement. The implementation follows the actual interpolated hand angle without a time correction.

A row in the [notebook](../records/eye_light.csv) holds only 25 samples at each of three sites. The [reader](../../research/aether-optics/examples/eye_read.rs) processes rows independently from standard input. It receives no laboratory time, coordinates, grid, source strength, sample name, truth or other waveform. Compare by row order with [the laboratory ledger](../records/eye_lab.csv) only after reading.

Express the magnitude of each record $s$ as RMS by the trapezoid rule.

$$
\|s\|=\sqrt{\frac{s_0^2/2+\sum_{i=1}^{23}s_i^2+s_{24}^2/2}{24}}.
$$

Central $M=\|s_M\|$ is local. Using the whole ruler, put $L=(\|s_A\|+\|s_B\|)/2$ and also compute

$$
R=M/L,\qquad C=(\|s_B\|-\|s_A\|)/L,\qquad
P=\min(\|s_A-s_B\|,\|s_A+s_B\|)/L
$$

$R$ is the central response ratio, $C$ signed left–right contrast and $P$ the mismatch on overlaying endpoint waveforms with equal or opposite signs. Matching columns need no shared laboratory time. An external procedure gathers endpoint records. The markers lack a communication device to the centre. **Separate central observables from quantities requiring all three records.**

<a id="symmetry"></a>
## 6. Illuminate the same plane again

At time 8 in standard tests the laboratory adds one of the following once. Usually $B=0.01$. Define $F_j=F(X,Y+4.5,Z-j)$. Each row is a separate specimen. No single specimen undergoes both probes successively.

| Later light | $\Delta\dot w$ | Readable at the centre alone |
|---|---|---|
| `one` | $B F_0$ | Tilt waveform under one pulse |
| `split` | $B(F_3-F_{-3})$ | Light arriving when a second cancellation fails |

### Earlier beams straddling the centre

With $d=0$ or no earlier light, including the two-source probe `split`, the simultaneous transformation

$$
(X,Y,Z)\longmapsto(-X,Y,-Z),\qquad
(w,z)\longmapsto(-w,-z),\qquad (x,y)\longmapsto(x,y)
$$

leaves the field unchanged. Velocities take the same signs as corresponding displacements. The initial wave is odd in $X$ and even in $Z$. The probe is even in $X$ and odd in $Z$. Springs and updates preserve this symmetry. The centre remains on $X=Z=0$. Along that line $w=z=0$ even after the probe. **This question leaves a possible trace invisible.**

With `one` on the same specimen the centre receives light. At 97³ earlier illumination changes $M$ by about 87 ppm and $R$ by about −70 ppm. Both compare two records externally under matched conditions. Earlier light alone already changes clock and ruler. [Single readings were tested separately](#holdout).

### Move the two earlier sources together

Even at $d=2$ initial light cancels on $X=0$. But the transformation including $Z$ reflection now produces **another past**, $d=-2$. The condition forcing central probe response to zero disappears. Evolution must tell us the actual amplitude.

| Grid | Steps per unit | `split` at centre, $10^9 M$ | Centre to mean endpoints, $100R$ | `one` left–right contrast $10^6 C$ | `one` waveform mismatch $10^6 P$ |
|---|---:|---:|---:|---:|---:|
| 49³ | 8 | 123.36 | 0.10089% | −57.6 | 574 |
| 73³ | 12 | 117.97 | 0.09518% | +47.3 | 288 |
| 73³ | 24 | 118.51 | 0.09549% | +31.2 | 154 |
| 97³ | 16 | 116.12 | 0.09288% | −237.3 | 976 |
| 145³ | 24 | 114.79 | 0.09054% | −109.2 | 841 |

**One central observer received a locally readable signal.** The probe missing at $d=0$ reaches the centre at $d=2$. Ratios require the two endpoint notebooks. The 0.09054% compares RMS internal tilts. The earlier 0.00279% measured distance between laboratory $\dot w$ waveforms. The two percentages lack a common scale.

Even one pulse broke endpoint waveform symmetry. Yet $C$ changes sign on refinement and $P$ remains unstable in magnitude. Shifting the first threshold crossing can shift the entire record. These data leave source side uncertain.

Changing only the sign of earlier strength $A$ is equivalent to reflecting $X$. Both later probes are even in $X$ and the three markers retain their names. These observations therefore cannot recover the original source signs. Comparing notebooks under 49³ `controls` with $A=1,-1$ gives maximum absolute differences below $1.1\times10^{-18}$ over 75 samples for both probes.

<a id="cause"></a>
## 7. What carried the memory?

With external coordinates on 97³ the $d=2$ history alone moves the centre to $Z=0.00042877$ by time 8. Compared with the unexposed case, the clock has made $3.44\times10^{-5}$ fewer turns and endpoint spacing is 0.000106 shorter. The observer receives none of this.

### Replace state at time 8

Set $d=2$ and probe with `split`. Make copies at time 8. Under `clear=1` erase $w,\dot w,z,\dot z$ at every site while keeping $x,y,\dot x,\dot y$. This leaves local $\ell$ and currents across faces unchanged at that instant. Under `clear=2` substitute a medium evolved to 8 from the same initial data without earlier light.

`fresh=0` uses the three transported markers. `fresh=1` rebuilds them from the origin and current half-width. These fresh receivers never sampled prior oscillations. Start new records even when replacing the whole medium. Tabulate centre-only $M$ multiplied by $10^9$.

| Field kept | Marker positions | `clear` | `fresh` | 73³ | 97³ |
|---|---|---:|---:|---:|---:|
| Entire | Transported from the start | 0 | 0 | 117.97 | 116.12 |
| Rotation plane alone | Original markers | 1 | 0 | 142.70 | 140.48 |
| Entire | Newly determined | 0 | 1 | 37.68 | 36.36 |
| Rotation plane alone | Newly determined | 1 | 1 | 61.60 | 59.47 |
| Unexposed field | Transfer only original positions | 2 | 0 | 82.65 | 82.26 |
| Unexposed field | Newly determined | 2 | 1 | No reception | No reception |

**Even after removing all residual earlier light, tilt and marker position history, rotation-plane motion changes later readings.** The affected medium includes the receiving mechanism. The centre can also move again from the origin. We cannot localise the effect to the optical path between source and receiver alone.

Conversely, transferring old marker positions alone into an unexposed field also gives a reading. The laboratory transferred passive marker locations. This provides no independent bodily memory. Replacements change energy too. Nonlinearity prevents adding or subtracting rows to apportion memory.

### What if the observer could not move?

Read identical evolution in different ways. Compare central responses on 97³ without state changes.

| Position | Clock | $10^9 M$ |
|---|---|---:|
| Follow flow | Internal rotation | 116.12 |
| Follow flow | One turn per 8 laboratory units | 112.57 |
| Fixed at origin | Local internal rotation | 7.61 |

Here the moving marker gives about 15.3 times the RMS at the fixed point. At the fixed point an instantaneous threshold crossing started recording. RMS over the window can still fall below threshold. The external-clock control substitutes only angular advance while keeping the same position and tilt.

Probing also moves the field. For prior $d=2$ compare 12 time units with and without a probe. Central turn differences due to the probe are $-9.94\times10^{-9}$ on 73³ and $-9.90\times10^{-9}$ on 97³. Corresponding endpoint spacing differences are $+6.23\times10^{-8},+6.20\times10^{-8}$. Times and lengths are dimensionless.

<a id="twins"></a>
## 8. Two histories identical on three clocks and a ruler until light arrives

So far earlier light alone has changed clock and ruler. With records kept in darkness an observer might notice without later light. Add [an experiment orienting marks differently in the same field](../../research/aether-optics/examples/ether_eye/twins.rs).

Move initial marks from $Z$ to $Y$, a quarter turn within the $X=0$ cancellation plane. Compare earlier sources at $d=+2$ with $d=-2$. Reflection in $Z$ exchanges these worlds while mapping A, M and B each to itself. The three marked sites remain free to move in the plane.

In [an external comparison](../records/eye_twins_lab.csv) examine both worlds from first exposure until just before probing. Neither observer receives the other notebook.

- `pre_local_gap` is maximum absolute difference across all displacements, velocities and $\ell$ at the three sites. `pre_optical` is maximum magnitude of earlier reception.
- `pre_clock_gap` compares turns of corresponding clocks and `pre_length_gap` compares all three distances. Both are maxima across all steps.
- `pre_current_gap` measures the difference in $J_Z$, which changes sign under reflection. A tilt-only instrument lacks this component. A gradient-sensitive observer might distinguish the histories.

Use probe $B(F_3+\alpha F_{-3})$ with the same $\alpha$ in both worlds. Emit once 8 after the first light and run another 16 for distant markers. Check that injection itself adds no $\dot w$ to any marker. At 37³ a site used for endpoint interpolation received direct stimulation and the check stopped the run. Use 49³ or larger below.

During initial propagation on 97³ both `pre_local_gap` and `pre_clock_gap` were below $2.23\times10^{-16}$, with zero distance differences. The largest $J_Z$ difference was about 0.00145. The [individual notebooks](../records/eye_twins_light.csv) give three answers about the same two histories.

| Later probe | Comparison at 97³ | What is readable? |
|---|---|---|
| $\alpha=+1$, equal signs | All 75 readings across three sites differ by less than $1.2\times10^{-18}$ | Reflection in $Z$ preserves the probe too. Entire notebooks match. |
| $\alpha=-1$, opposite signs | Central peak-magnitude sample at $d=+2$ is $+2.2523\times10^{-7}$ and at $d=-2$ its opposite | Tilt reverses at every site. Magnitudes alone cannot distinguish. |
| $\alpha=0$, one side | Central RMS 0.0001166182 and 0.0001166103 respectively | Magnitude also differs. About 68 ppm puts calibration in question. |

For opposite signs reversing $X,Z$ together and also flipping $w,z$ exchanges the histories while preserving the probe setup. We expect a sign reversal. Absolute **sums** of corresponding readings across all 75 samples were below $1.1\times10^{-21}$ on every grid. Which way along internal $z$ counts as positive is a convention. Without sharing it we cannot infer absolute direction.

With one-sided illumination the RMS ratio $M_{+}/M_{-}-1$ measures about 70, 88 and 68 ppm on 49³, 73³ and 97³. Lower digits remain uncertain.

<a id="axes"></a>
## 9. Do two beams straddling the centre leave their axis behind?

In section 6 `split` left the centre dark for a symmetric earlier pair. Probe that blind spot differently. Restore the ruler along $Z$. Use $d=0$ for both old sources. Place them along $X$ in one history and $Y$ in the other and [evolve separate fields](../../research/aether-optics/examples/ether_eye/axes.rs).

In both cases the $Z$ axis carrying clock and endpoints lies in the earlier cancellation plane. Interchanging spatial $X,Y$ preserves marker locations on that axis. Transverse spin currents also cancel by reflection. At each step compare marker positions, all internal displacements and velocities, spin density, three current components, clocks and three distances. This includes the current difference that remained in section 8.

Send later light simultaneously from four places. With $G(a,b,c)=F(a-4.5,b,c)+F(a+4.5,b,c)$ set

$$
\Delta\dot w=B[G(X,Y,Z)-(1+\delta)G(Y,X,Z)].
$$

Normally $B=0.01,\delta=0$. Give the pair along $X$ signs opposite to those along $Y$. With no earlier illumination and a field symmetric under $X,Y$ exchange, that exchange flips the later light. Flipping $w,z$ too restores the same solution. The three sites on $Z$ read nothing. Earlier illumination along just one axis removes that condition.

All five pre-probe differences `local_gap, clock_gap, length_gap, position_gap, current_gap` in the [ledger](../records/eye_axes_lab.csv) were zero for every paired $X,Y$ trial. Even knowledge of marker paths and spin currents as well as local displacements and velocities fails to separate the histories from these three sites alone.

**After identical later light, every tilt reversed at unchanged magnitude.** To exchange earlier illumination axes combine a spatial quarter turn with a sign reversal of $w,z$. The rotation compensates for reversing the two old beams and preserves the four-beam probe in combination. This fixes how the solutions correspond. Symmetry alone determines neither a nonzero response nor its magnitude.

In the [central notebook](../records/eye_axes_light.csv) compare `m4` at $1/8$ turn after threshold with RMS. Use standard amplitude, delay 8 and the undisturbed `live` case. All readings below are multiplied by $10^9$.

| Grid | Steps per unit | No earlier light | Earlier $X$, `m4` | Earlier $Y$, `m4` | $M$ for both |
|---|---:|---|---:|---:|---:|
| 49³ | 8 | No reception | +33.18 | −33.18 | 25.37 |
| 73³ | 12 | No reception | +38.01 | −38.01 | 24.12 |
| 73³ | 24 | No reception | +37.76 | −37.76 | 24.29 |
| 97³ | 16 | No reception | +39.92 | −39.92 | 23.92 |
| 145³ | 24 | No reception | +40.73 | −40.73 | 23.82 |

Across pairs the maximum absolute sum of corresponding samples among all 75 was below $2.2\times10^{-22}$. Even the central observer’s tilt carries an axis cue. RMS alone loses it. Directions refer to the sources defining axes and signs. The measurement provides no absolute spatial orientation.

`m4` is an illustrative waveform sample, unreliable as a universal classifier. On 49³ with $A=0.5,B=0.01$, `m4` became negative even for earlier $X$. If the first weak excursion misses threshold another one starts the record. Even the sign at the peak magnitude flips between 49³ and 73³. **Exchanging histories reverses the whole waveform** but leaves open when a sign should be read as $X$.

- At 73³ with $\eta$ set to 0.009 and 0.011 the unexposed specimens also stayed silent and the $X,Y$ cases gave opposite records.
- On 73³ without earlier light, $\delta=0.0001$ gave $M=2.75\times10^{-8}$ at the centre. Only 0.01% mismatch in probe amplitude across axes can produce a signal of historical scale.
- At 49³ with $B=0.01$ and $A=0.5,1,2$ the central instantaneous peak tilt magnitudes were $1.09,4.36,17.42$ times $10^{-8}$ respectively. In three of four `axes-scale` cases with $A=0.5$ the endpoint records stopped early, leaving six blanks. At $A=0.5,B=0.005$ even the centre missed threshold.
- With $g=0$ no site recorded tilt. The control with earlier $X$ light alone and no probe also remained dark.

<a id="parts"></a>
### Preserve the complete marker column and alter only its surroundings

Write $U=(x,y,\dot x,\dot y)$ and let $S$ exchange spatial $X,Y$. Copy the state at time 8. Erase earlier light and tilt $w,\dot w,z,\dot z$ everywhere. Reconstruct remaining internal motion as follows before sending the same four beams.

$$
U'=\frac{U+SU}{2}+f(r)\frac{U-SU}{2},
\qquad r=\sqrt{X^2+Y^2}.
$$

Everywhere on the $Z$ axis $SU=U$, so every $f$ preserves the whole column containing all three markers. Light and tilt were already zero there. Check the complete column and markers at launch. Stop if replacement changes the column or injection directly changes velocity at any marker.

- `planar` uses $f=1$ and keeps all rotation-plane motion.
- `mean` uses $f=0$, making the state invariant under axis exchange.
- `far` uses 0 for $r\le2$ and 1 for $r\ge3$, joining with $t^2(3-2t)$ at $t=r-2$. The whole cylinder of radius 2 around the markers matches `mean`.
- `near` uses one minus the `far` value of $f$. Keep the axis difference only near the centre.

| $10^9 M$ | 49³ | 73³ | 97³ | 145³ |
|---|---:|---:|---:|---:|
| `live` unaltered | 25.37 | 24.12 | 23.92 | 23.82 |
| `planar` full rotation plane | 38.83 | 36.39 | 35.03 | 34.17 |
| `mean` erase axis contrast | No reception | No reception | No reception | No reception |
| `near` near contrast only | 11.12 | 9.80 | 9.40 | Unrun |
| `far` exterior contrast only | 36.86 | 35.00 | 33.67 | Unrun |

Compare `mean` and `far` closely. At 97³ the cylinder of radius 2 was identical in both just before the probe. The centre stayed at the origin even under illumination. Yet `mean` gave zero central $\dot w$ and tilt, whereas `far` produced peak central $|\dot w|$ of $1.24\times10^{-7}$ and a response in the clock itself. **Different aether motion outside the marks alone can change both arriving light and its reading.**

All `column_change` and `launch` values were zero. `asymmetry` is the maximum magnitude of $U-SU$ across all sites and components just after replacement. `excursion` measures the greatest departure of the centre from the origin. At 145³ `live` gave $3.38\times10^{-6}$ while `planar` and `mean` gave zero. `peak_rate` is peak $|\dot w|$ at the origin and unavailable to the observer.

These alternative initial conditions can change total energy and rotation. In particular `near` and `far` introduce gradients at joins. Interpret the results as interventions without assigning fractions of the original event.

<a id="delay"></a>
### Wait without erasing earlier light

In [delay experiments](../../research/aether-optics/examples/ether_eye/delay.rs) send earlier light once along $X$. Copy a single evolution at several times, probe each copy once from four directions and record. No probe feeds back into the specimen still waiting.

A sphere of radius 7 about the centre contains all earlier and later source regions. Measure optical energy inside it just before launching the probe. Each site contributes

$$
e_i^{\rm light}=\frac{h^3}{2}\left[\dot w_i^2+
\frac{c^2}{2h^2}\sum_{j\sim i}(u_j-u_i)^2\right].
$$

Use six neighbouring faces and count half of springs crossing the sphere. This matches the optical allocation in `Volume::balance` and excludes internal spring and kinetic energy. Divide by energy in the sphere immediately after earlier injection. `live` evolves freely and `planar` retains only the rotation plane at that time. Measure remaining light **before replacement** in both.

[Ledger and remaining energy](../records/eye_delay_lab.csv) · [Clock notebooks](../records/eye_delay_light.csv). For period 72 tile only the dark specimen three times along each axis. Launch the earlier beams from the central pair alone. Include a change of period at fixed spacing.

| Grid and period | Wait | Optical energy in sphere / initial | $10^9M$, `live` | $10^9M$, `planar` |
|---|---:|---:|---:|---:|
| 147³, 72 | 4 | 71.67% | 41.89 | 69.49 |
| 147³, 72 | 8 | 15.58% | 25.40 | 38.83 |
| 147³, 72 | 12 | 1.730% | 19.68 | 17.14 |
| 147³, 72 | 16 | 0.0698% | 57.51 | 15.35 |
| 147³, 72 | 20 | 0.0901% | 111.37 | 28.56 |
| 219³, 72 | 8 | 14.66% | 24.16 | 36.39 |
| 219³, 72 | 20 | 0.0836% | 102.11 | 27.43 |
| 73³, 24 | 20 | 4.281% | 64.24 | 52.62 |

**On 219³ extending the wait from 8 to 20 reduced remaining optical energy inside the sphere to about 1/175 and increased the central response to the same probe about 4.23 times.** Peak $|\dot w|$ at the origin also rose about 1.57 times. Light leaving the sphere and sensitivity to the next light evolve at different rates.

On 219³ central `m4` was $+3.80\times10^{-8}$ after waiting 8 and $-4.17\times10^{-8}$ after 20. Earlier light used $X$ both times. **Without the wait time this one sign cannot distinguish an axis change from more time on the same axis.** Identification limits with all 25 samples remain open.

Two cautions apply to residual energy and response.

1. Even 0.0836% of initial energy is about 0.00373, some 4.18 times the weak probe input 0.000893. Internal tilt still peaks at 0.0145. Earlier light has yet to leave completely. Separate the persistent response in copies with light and tilt erased from the growing response during natural evolution.
2. Even at equal spacing, periods 24 and 72 differ after waiting 20. Long memory requires checking periodic returns. At this wait 147³ and 219³ also differ by about 8% in `live`. Four of 34 trials left both endpoint records incomplete, eight records total. All 34 central records completed.

<a id="limits"></a>
## 10. What could be confused?

### A bright centre without earlier light

Can an observer guarantee a perfectly symmetric probe? Perturb launch conditions in `limits` on 49³. A 0.1% amplitude mismatch multiplies one later beam’s initial velocity by 1.001. This ratio measures initial velocities only. Energy scales separately.

| Earlier light | Change to `split` probe | $10^9 M$ |
|---|---|---:|
| None | None | No reception |
| $d=2$ | None | 123.36 |
| None | 0.1% amplitude difference | 127.23 |
| None | Shift both by 0.001 along $Z$ | 209.28 |
| $d=2$ | Shift both by 0.001 along $Z$ | 88.73 |

Attributing the effect from **central magnitude alone** is difficult. Full waveform identity is unestablished. Adding the same displacement to a previously illuminated sample sometimes reduced the response.

### Strength, sensitivity and timing

- On 49³, earlier amplitudes $A$ of 0.25, 0.5, 1, 2 and 4 give $10^9M$ of 7.41, 31.03, 123.36, 495.38 and 2043.48. Roughly quadratic weak response is consistent with invariance under sign reversal of $A$ by reflection. Changing only $B$ from 0.01 to 0.001 at $A=1$ reduces 123.36 to 12.14.
- In the reference 97³ specimen central tilt peaks around $2.26\times10^{-7}$. A higher threshold would prevent recording. Separately, rounding the 25 already recorded samples at $10^{-7}$ yields $M=1.26\times10^{-7}$, while at $5\times10^{-7}$ all samples become zero. The fact that recording started survives even then. Rounding does not model noise before detection.
- On 49³ with waits 2, 4, 6, 8, 10, 12, 16 and 20, $10^9M$ gives 70.09, 82.88, 118.61, 123.36, 113.59, 101.97, 117.20 and 143.20. All no-probe controls stay dark. Early propagation can overlap. Late records can include periodic returns. We infer no memory lifetime from this conservative system.

<a id="holdout"></a>
### Observers formed slightly differently

Set decision rules on an earlier 73³ specimen at 12 steps per unit and standard $\eta=0.01$. Rebuild at $0.00999,0.01001,0.009,0.011$. For each compare absent, centred and jointly shifted earlier sources with two probes. Across all 24 `holdout` cases the [test](../../research/aether-optics/examples/ether_eye/archive.rs) compares notebook decisions with the ledger afterwards without retuning.

| Question | Probe and rule | Initial variation ±0.1% | Initial variation ±10% |
|---|---|---:|---:|
| Absent or centred past? | `one`, centre alone $M>0.00012474571374845$ | 4 / 4 | 2 / 4 |
| Same two choices | `one` with ruler $R<1.0580267451965$ | 4 / 4 | 2 / 4 |
| Shifted past among three? | `one`, endpoints $P>0.0001$ | 6 / 6 | 6 / 6 |
| Same question | `split`, a nonzero central sample after rounding at $10^{-7}$ | 6 / 6 | 6 / 6 |

The first two thresholds are midpoints of baseline measurements. Digits serve reproducibility. At ±10% the centre-alone rule produced one miss and one false positive. The ruler-normalised rule classified all four as exposed.

For `split` the laboratory scored incomplete central records as no detection. Silence alone gives the observer no way to finish this judgement. These are small deterministic tests with similar preparations. [Counterexamples](#limits) remain when symmetric probing is uncertain.

<a id="checks"></a>
## 11. Grid, time, periodicity and balances

- In section 6 at $d=2$ using `split`, central $M$ increased about 0.45% on halving only the step at 73³. Refining both space and time from 97³ to 145³ decreased it about 1.14%. Final digits remain uncertain. Tilt signs and lateral differences can reverse on coarse grids. The 25³ `check` serves only as a smoke test.
- For `padded` prepare a dark 49³ field and tile it three times in each direction for a 147³ grid of period 72. Adding empty space from the start would also alter preparation. Use only one central source pair and retain space and time steps. Section 6’s $M$ changed about 0.44 ppm. The fixed-origin result changed about 0.46%. Boundary influence remains possible at other times.
- Across 115 basic three-point trials `pre_plane` and `pre_marks` stayed zero during earlier light. Even the smallest `min_spin` exceeded 0.2885, preserving positive rotation at all three sites. No tilt record formed with optical coupling off despite propagation of the later light.
- Total internal rotation change `spin_error` stayed below $1.5\times10^{-7}$ in magnitude across basic tests, including the larger periodic box. Section 9 replacements are counted separately.

### Numerical error larger than later light

On 97³ at $d=2$ the `split` probe adds about 0.00044636 energy. Total energy changes about −0.08560 over the next 12 units, exceeding that input in magnitude. Step errors affect background rotation and earlier light too. This total cannot measure optical loss.

Use a matched copy without only the later probe. Let $\Delta E_{\rm on}$ represent energy change since injection and $\Delta E_{\rm off}$ the change in the copy over the same time. Measure $(\Delta E_{\rm on}-\Delta E_{\rm off})/W_{\rm probe}$, where $W_{\rm probe}$ is the energy difference across injection.

| $d=2$ | `one` | `split` |
|---|---:|---:|
| 73³ | −0.1772% | −0.1818% |
| 97³ | −0.1010% | −0.1038% |

The same check from the earlier exposure through time 8 gives −0.1854% on 73³ and −0.1053% on 97³. Energy checks cannot bound tilt errors. These subtractions affect neither field nor reception records.

<a id="replay"></a>
## 12. Checking and repeating the measurements

### Read only notebooks without simulation

Run from the repository root with the standard library. The [reader](../../research/aether-optics/examples/eye_read.rs) also needs no physics crate. Adding even one condition column to the `light` table makes it refuse the input.

```sh
out="$(mktemp -d)"
rustc --edition=2021 -Funsafe_code research/aether-optics/examples/eye_read.rs -o "$out/read"
"$out/read" < docs/records/eye_axes_light.csv > "$out/axes.csv"
"$out/read" < docs/records/eye_twins_light.csv > "$out/twins.csv"
"$out/read" < docs/records/eye_delay_light.csv > "$out/delay.csv"
"$out/read" < docs/records/eye_light.csv > "$out/basic.csv"
"$out/read" 1e-7 < docs/records/eye_light.csv > "$out/rounded.csv"
# Show prior axis, central RMS and tilt after 1/8 turn on the 145³ grid in section 9
paste -d, docs/records/eye_axes_lab.csv "$out/axes.csv" |
  awk -F, 'NR==1 || ($1==145 && $14=="live") {print $6, $28, $34}'
```

Each row represents one illumination setting. `a0`–`a24`, `m0`–`m24` and `b0`–`b24` are the three internal records. Output gives RMS at A, M and B, lateral contrast $C$, ratio $R$, waveform difference $P$, signed central sample of peak magnitude and tilt `m4` at $1/8$ turn after reception. Ties take the earliest sample. Laboratory `peak_tilt` checks every step so it may differ from the notebook maximum.

### Run a small specimen

```sh
rustc --edition=2021 -Funsafe_code -Copt-level=2 -Ccodegen-units=1 \
  --crate-name aether_optics --crate-type lib research/aether-optics/src/lib.rs \
  -o "$out/libaether_optics.rlib"
rustc --edition=2021 -Funsafe_code -Copt-level=2 -Ccodegen-units=1 \
  --extern aether_optics="$out/libaether_optics.rlib" \
  research/aether-optics/examples/ether_eye.rs -o "$out/eye"
"$out/eye" growth check
"$out/eye" light check | "$out/read"
"$out/eye" light axes-check | "$out/read"
"$out/eye" light delay-check | "$out/read"
cargo test --locked --offline -j 1 -p aether-optics \
  --test volume --example ether_eye --example eye_read -- --test-threads=1
```

`light` gives notebooks, `lab` the ledger and `both` the 75 notebook columns followed by the ledger. Split one `both` invocation to get both from the same field.

```sh
"$out/eye" both axes-check > "$out/run.csv"
cut -d, -f1-75 "$out/run.csv" | "$out/read" > "$out/reading.csv"
cut -d, -f76- "$out/run.csv" > "$out/lab.csv"
paste -d, "$out/lab.csv" "$out/reading.csv"
```

### Order of archived tables

Rows correspond one to one within paired tables. Supply the second argument in the order below, concatenating with only the first header. Omit `check`, `axes-check` and `delay-check`.

| Record | Test order |
|---|---|
| [Formation](../records/eye_growth.csv), `growth` | `coarse medium` |
| [Basic notebook](../records/eye_light.csv) and [ledger](../records/eye_lab.csv) | `coarse medium fine time controls limits isolate isolate-fine history holdout padded verify` |
| [Reflection notebook](../records/eye_twins_light.csv) and [ledger](../records/eye_twins_lab.csv) | `twins-coarse twins twins-fine twins-wide` |
| [Four-direction notebook](../records/eye_axes_light.csv) and [ledger](../records/eye_axes_lab.csv) | `axes-coarse axes axes-fine axes-time axes-seed axes-scale axes-free axes-wide axes-verify` |
| [Delay notebook](../records/eye_delay_light.csv) and [ledger](../records/eye_delay_lab.csv) | `delay-coarse delay delay-wide delay-wide-fine` |

Large grids need several GiB and minutes or longer. At this stage small checks ran locally. Numerical runs used private Kaggle CPU with GPU, TPU and external communication disabled. No Colab session was used for those records.

In the [basic ledger](../records/eye_lab.csv) `pre_` covers earlier illumination to just before probing. Even at `fresh=1` it follows the three markers before reattachment. `pre_side` is peak $|\dot w|$ at one off-plane point. `pre_z` and `final_z` give spatial $Z$ coordinates. `late_middle` gives peak absolute central tilt and `late_marks` peak magnitudes of optical and tilt displacements and velocities across three markers. `external_` uses an external clock and `fixed_` uses clocks fixed at attachment positions for RMS. `old_work` and `probe_work` are injection energy increments, `old_error` and `late_error` total energy changes after each injection and `intervention` energy change across state replacement.

Even with a dark centre, where we send later light from changes what the same history reveals. In distributed computation, test an empty reception record at a late arrival separately from a reset of the medium carrying the next signal. This experiment cannot establish delivery or reconstruct past messages.
