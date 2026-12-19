# Phase III. Clocks crossing the sea

**No cavities yet. No light either. Two regions begin moving independently and two cavities form. One tilts, emits light and tilts the other. Eventually the first tilts again.**

The regions evaluated internal springs 274 and 478 times. Their clocks yielded 267 and 466 samples. No site was assigned to emit and no return time was specified. Strip time and position from both records. From rotation and tilt alone half the round trip measures **1.690380 turns**. Add **−0.130766 turns** to the second dial to bring its reception marker to the midpoint of the first clock’s round trip.

Reread [the two records](../phase3/hands.csv) from the repository root. `rise`, `hands` and partitioning run on macOS or Linux. `align` needs only local text.

```sh
cargo build --offline --release -p aether-sea -j 1
s=target/release/sea
"$s" align < docs/phase3/hands.csv
"$s" hands | "$s" align
```

```text
A begins 0.353771741  B responds 2.174917217  A responds 3.734531448
half round trip 1.690379854 turns  add to B -0.130765622 turns
```

Remove the second cloud initially and the later peak vanishes. Disconnect light everywhere and tilting the first cavity leaves no marker at the other. Yet when both emit spontaneously, an apparent echo survives removal of the other. A number on a clock alone cannot establish a round trip.

[Assumptions](#sources) · [Sea dynamics](#medium) · [Cavities and inertia](#holes) · [Light and clocks](#clocks) · [Wavefront](#front) · [Asynchronous execution](#strips) · [Regularity and forgetting](#memory) · [Failures](#limits) · [All CSVs and reproduction](../phase3/README.md)

The next study asks [whether a body can pass through light-bearing stiffness](ETHER_DILEMMA.md). This page uses the earlier springs and 80 bytes per site. Optional stress relaxation adds natural edge differences to the state and lets the same material determine light speed and resistance on clocks.

<a id="sources"></a>
## 1. Which assumptions did we remove?

In [Phase I matter](MATTER.md) a distribution of internal rotation and waves across the grid produced localisation. In [light exchange](EXCHANGE.md) own emission and a peer signal could become indistinguishable. Phase III continues to remove prescribed positions and test what happens without a peer.

[Phase II](ETHER.md#challenge) exposed three limits.

| Earlier observation | Change here |
|---|---|
| [From 25² to 50²](../ether/sheet.csv) the central phase persisted, while four externally chosen sites lost their response in three refinement cases. | Remove amplifiers selecting sites. Give every site the same direction variables and local interactions. Use concentrated rotation itself as source, reflector and clock. |
| [Moving the recorder with the medium](../ether/drift.csv) gave a maximum difference of $7.46\times10^{-17}$ over 96 readings. | Hold spatial samples fixed, impose a small initial rotation phase gradient and look for the phase boundary moving across sites. |
| [Partitioned intervals](ETHER.md#process) exchanged boundaries twice per step through a parent. | Advance interior motion and cross-region springs at separate times. Only the pair computing a boundary spring meets. |

This calculation leaves behind Phase II’s 19 variables, thermal equilibrium, plasticity, density advection, mounted apparatus and storage format. Treating dissipation as heat to a bath and measuring only its balance also loses feedback from temperature to phase. We wanted motion to determine which sites form a body. Keep `aether-optics` and its data for comparison. [`aether-sea`](../../research/aether-sea/src/lib.rs) is an independent experiment using only the Rust standard library.

### Historical questions and our assumptions

The page numbers in Olivier Darrigol’s *Poincaré’s Light* guided this stage through the proposed questions and [earlier references](ETHER.md#roots). The original experiment had neither the attachment available for inspection nor external access. The table records interpretations of the questions. We claim no direct quotations or reconstruction of historical equations.

| Starting point | Computational extension |
|---|---|
| [p. 40](https://seminaire-poincare.pages.math.cnrs.fr/darrigolpoin.pdf#page=40) Matter as cavities in the aether | Call a region and its boundary a cavity when internal rotation depletes the base direction. Add no matter variable. |
| [pp. 29–38](https://seminaire-poincare.pages.math.cnrs.fr/darrigolpoin.pdf#page=29) Simultaneity under optical clock synchronisation and the light ellipsoid | Read local peaks and troughs on rotating bodies. Slice the wavefront at equal laboratory time and equal time inferred from a light exchange. |
| [pp. 19–21](https://seminaire-poincare.pages.math.cnrs.fr/darrigolpoin.pdf#page=19) Gouy and Poincaré on white light, regularity and resolution | Compare spectra of light and optically driven tilt in the same cavity. Distinguish sign loss from finite sensitivity. |

The sphere, coefficients, dissipation, initial profiles, integration and reader sensitivity below are our hypotheses. These experiments settle neither the existence of historical aether nor the physical principle of relativity.

<a id="medium"></a>
## 2. What exists?

Length and time are dimensionless. At each site on a two-dimensional periodic plane put a direction and its motion. Uppercase $X,Y$ denote grid position and lowercase variables the direction coordinates.

$$
 n=(x,y,z,w,u), \qquad n\cdot n=1,\qquad p=\dot n,\qquad n\cdot p=0.
$$

`Turn` holds two sets of five components with eight independent state degrees of freedom. The empty resting direction is $(0,0,0,0,1)$. $x,y$ span the rotation plane, $z$ measures tilt, $w$ is read as light and $u$ is the base direction. Put $s=x^2+y^2+z^2=1-w^2-u^2$. Growth of any component leaves less length for the others. One constraint binds them all.

$$
\begin{aligned}
U(n) &= \tfrac12 s(1-a s)
      +\tfrac12[d_o+(d_i-d_o)s]z^2
      +\tfrac12 o s w^2+g s z w+\eta s x z,\\
H &= h^2\sum_i\left[\tfrac12 |p_i|^2+U(n_i)\right]
    +\tfrac12\sum_{\langle ij\rangle}\sum_{\alpha=1}^{5}
       C_\alpha^2(n_{j\alpha}-n_{i\alpha})^2 .
\end{aligned}
$$

$h$ is spacing. Count each spring once. Set $C=(b,b,b,c,b)$. Near the empty state $w$ is a wave without a local restoring force and has lossless long-wave speed coefficient $c$. Small oscillations of the rotation plane do have local restoration. Restricting light to one component follows [the Phase II out-of-plane displacement](ETHER.md#law).

With $P_n v=v-n(n\cdot v)$ the motion is

$$
\begin{aligned}
 F_i &= C^2\Delta_h n_i - \nabla_n U(n_i)
       -\gamma p_i-\gamma_z p_{iz}e_z-\gamma_w p_{iw}e_w,\\
 \dot p_i &= P_{n_i}F_i-|p_i|^2 n_i,\qquad \dot n_i=p_i .
\end{aligned}
$$

Each site sees only four neighbours. Light feels local force $-s(o w+g z)$. In turn $z$ feels $-g s w$ and a contribution through the derivative of $s$. A cavity can scatter passing light, tilt and emit again. Nonzero $\eta$ lets rotation generate tilt even with initially zero $z,w,\dot z,\dot w$. For $\eta=0$ this initial surface is invariant. No instruction schedules a flash or counts turns to send a reply.

| Experiment | $b$ | $c$ | $a$ | $d_o,d_i$ | $o,g$ | $\eta$ | $\gamma,\gamma_z,\gamma_w$ |
|---|---:|---:|---:|---|---|---:|---|
| Baseline and recoil | 0.65 | 1 | 0.78 | 4, 0.36 | 0.65, 0.4 | 0 | 0.0008, 0.36, 0.01 |
| Spontaneous `luminous` | Same | Same | Same | Same | Same | 0.035 | Same |
| Round trip `clear` | Same | Same | Same | Same | Same | 0 | 0.0008, 1.2, 0.01 |
| Irregular light and memory | Same | Same | Same | Same | Same | 0 | 0.0008, 0.13, 0.10 |

Change coefficients uniformly across each control. No apparatus gets a separate material. Strong tilt damping in round trips reduces ringing at the emitter. A single material giving both spontaneous emission and easily distinguished echoes remains elusive.

### Stored and observed quantities

[`Sea::freeze`](../../research/aether-sea/src/state.rs) writes only row-major little-endian binary64 values in $n,p$ order per site. The $80 N$ bytes have no header. Supply shape, spacing and law on resumption in the same vessel. State omits recipients, coordinate tables, emission history, previous input and output, step counts, clock turns, dissipated heat and observations. Loading checks length, unit and tangent constraints and bounded finite velocities. A different sea of the same length or a wrong material can pass.

[Observation](../../research/aether-sea/src/measure.rs) distinguishes the following quantities.

- On the $z=w=0$ section, $U$ peaks at $s_* = 1/(2a) = 0.64102564\ldots$. Count one four-neighbour connected component of $s>s_*$ as one cavity. Tilt and gradients change the actual saddle. This threshold enters measurement alone.
- Cavity centre is the coordinate mean weighted by $(s-s_*)^2$ and width the standard deviation on each axis. Unwrap small cavities crossing a periodic seam. A strip winding around the ring has no unique centre.
- The vector mean of $(x,y)$ with those weights is the hand. Average $w,z$ similarly. This finite aperture supplies the internal reading. Table generation never feeds back into motion.
- For $\eta=0$ total rotation $J=h^2\sum_i(x_i p_{iy}-y_i p_{ix})$ decays only by uniform resistance. The centred-difference momentum indicator $-h^2\sum_i p_i\cdot D n_i$ carries no exact continuous translation conservation law on this lattice.
- The optical indicator $E_w$ adds kinetic energy of $p_w$ to spring energy of $w$. Include light–tilt interaction only in total energy. Lost motion exits at $\dot Q=h^2\sum(\gamma |p|^2+\gamma_z p_z^2+\gamma_w p_w^2)$. `error` means $(H_{\rm end}+Q-H_{\rm start})/H_{\rm start}$. Measure light directly and keep the residual separate.

### Formation and integration

Apply no forcing after [initial preparation](../../research/aether-sea/src/prepare.rs). The first preparation uses $n=(\sin f\cos\phi,\sin f\sin\phi,0,0,\cos f)$, $f=0.8A$ and $A=\exp(-r^2/12)$ tapered smoothly over radii 5.5 to 7. Initial velocity rotates in the tangent plane at angular speed $0.85/0.8$. A phase gradient such as $\phi=-kX$ imparts momentum. No destination, translation speed, contraction ratio or time correction is specified. Initial conditions supply rotational energy.

To match shapes in a control, solve radially for a candidate stationary rotating profile. Put $z=w=0$, $\eta=0$ and $\dot\phi=\omega$ in the lossless continuum approximation to obtain

$$
 b^2(f''+f'/r)=\sin f\cos f(1-\omega^2-2a\sin^2 f)
$$

Shoot from $f'(0)=0$, choosing an initial angle giving $f\to0$ far away. `rest_profile` adds a phase gradient to this profile. Initialisation imposes no speed-dependent shortening. Distinguish this preparation with an existing cavity from a subthreshold cloud.

[Synchronous integration](../../research/aether-sea/src/motion.rs) provides a reference. Apply free rotation for half a step, projected local and spring forces for a full step and free rotation for another half. Apply exponential damping along projected component directions symmetrically around the force step. [Partitioned integration below](#strips) treats the same forces at different steps. Both share preparation and observation.

<a id="holes"></a>
## 3. A cavity leaves its grid sites behind

### Without initial cavities

In [`holes.csv`](../phase3/holes.csv), `birth` uses width 15 and $k=0.25$. Initial maximum $s$ is $\sin^2 0.8=0.51460$, with light and tilt at rest. One cavity is present by the $t=1$ sample and at **every integration point** for $8\le t\le40$. Exterior light is $E_w$ at least 4.5 away from the current centre. Split spring energy equally between endpoints and report the maximum across integer times.

| Grid | $h$ | $\Delta t$ | $X(40)$ | Area | Peak exterior light | $Q(40)$ | Relative balance error |
|---|---:|---:|---:|---:|---:|---:|---:|
| 25² | 0.60 | 1/5 | 4.16547 | 8.640 | 0.00361746 | 0.34033 | −4.71e−4 |
| 50² | 0.30 | 1/10 | 4.25918 | 9.990 | 0.00336557 | 0.33562 | −1.06e−4 |
| 75² | 0.20 | 1/15 | 4.29167 | 10.640 | 0.00330297 | 0.33478 | −4.90e−5 |
| 100² | 0.15 | 1/20 | 4.30816 | 10.755 | 0.00328856 | 0.33450 | −2.82e−5 |

Halving only the step on 50² gave position 4.25795, peak exterior light 0.00336127 and error −2.65e−5. Extending 50² to 200 gave unwrapped travel 20.82539, optical indicator 0.00216951 and cumulative heat 1.53476. One rotating cavity survived more than a domain width from the start. Waves also return on a periodic plane. This finite run establishes neither perpetual motion nor radiation at infinity.

- Reverse the gradient to obtain $X(40)=-4.25918$, or set it to zero to obtain 0. No variable moves the whole medium. No registry inserts a new cavity behind the passing one.
- At $\eta=0$ or $g=0$ localisation and motion persist but $E_w$ is exactly zero. Restoring both lets rotation, emission and dissipation coexist.
- Even `no_spin` without spin crosses the barrier briefly. By $t=40$ there is no cavity. With common resistance 0.36 in `strong_drag`, no cavity appears from $t=8$ onwards and at $t=40$ the value $E_w$ is $8.18\times10^{-12}$. **A cavity can survive strong directional losses yet fail under uniform loss of motion.**
- The already formed `rest_profile` starts with $\omega=0.69$, $k=0.30$ and velocity $p_z=0.25\sin f$. Values of $X(40)$ are 5.5015, 5.6881, 5.7022 and 5.7062. Both preparations move. Threshold area remains sensitive to coarse grids.

### Leave positions and counts open

In [`scatter.csv`](../phase3/scatter.csv), `mist` sets $f=0.5$ uniformly. No initial peak is placed. Vary only initial angular velocity by

$$
 \sqrt{1-2a\sin^2 f}\left(1+\frac{\epsilon}{\sqrt M}
 \sum_{\mathbf m}\cos[2\pi(\mathbf m\cdot \mathbf X/15+\xi_{\mathbf m})]\right)
$$

The square root follows from radial force balance for uniform circular motion. Take 40 modes, one per sign pair of integer wave numbers $0<|\mathbf m|\le5$, with phases from seed 101. Set $\epsilon=0.003$. Refinement preserves physical perturbation wavelengths.

| Grid and preparation | $t=20$ | 40 | 50 | 60 | 70 | 80 |
|---|---:|---:|---:|---:|---:|---:|
| 25², 50² and 75² each, seed 101 | 0 | 1 | 3 | 2 | 2 | 2 |
| 50², seed 305 | 0 | 3 | 4 | 2 | 2 | 2 |
| 50², seed 101, three regions `mist_flight` | 0 | 1 | 3 | 2 | 2 | 2 |
| 50², zero perturbation, synchronous | 0 | 0 | 0 | 0 | 0 | 0 |

Synchronous seed 101 gives light gradient energies at $t=60$ of 0.004918, 0.004901 and 0.004907 respectively. Uniform oscillation would give 0. We see instability in a sea supplied with initial rotational energy. Spontaneous matter from a quiescent, unperturbed vacuum remains untested. These are component counts per slice. A change from three to two alone cannot distinguish merger from dissolution.

### Push with light and reverse its sign

[`recoil.csv`](../phase3/recoil.csv) uses width 51.2 and zero gradient. Initially at distant $X=\mp 11$ rotate the empty direction in the $w,u$ plane with Gaussian widths 1.25 and 3. Set a velocity there selecting propagation direction and thereafter use only the common law. `sign` sets direction and `strength` the signed rotation angle. Wave sign and travel direction can vary independently.

For `rest` from the stationary profile on 128² with incident angle amplitude 0.25, centres at $t=30,33,36$ are 0.06723, 0.07554 and 0.08801. Final momentum indicator within radius 5 is 0.08079 with optical contribution $-9.43\times10^{-7}$. Reverse incidence gives centre −0.08801 and darkness gives zero to rounding. At 160² it is 0.09040. Motion survives passage of the crest. This is our evidence for inertia. We infer no prescribed constant particle mass.

Now push an initially cavity-free `birth` cloud with the same light. Initial angular gradient is zero. Both signs give the same initial momentum in the same direction.

| Condition on one cloud | $X(36)$ at +0.25 | $X(36)$ at −0.25 |
|---|---:|---:|
| $\eta=0$, 128² | 0.089320 | 0.089320 |
| $\eta=+0.035$, 128² | **0.071802** | **0.107059** |
| $\eta=-0.035$, 128² | **0.107059** | **0.071802** |
| $\eta=+0.035$, 160² | 0.073283 | 0.109120 |

Even without incident light $\eta=+0.035$ gives $E_w(36)=0.004333$ and centre 0. When the cavity emits, **the sign of earlier incident light enters position**. Reversing $\eta$ together with $(z,w,p_z,p_w)$ preserves the equations. This symmetry explains the exact exchange of two table values. Computation gives their separation.

<a id="clocks"></a>
## 4. The body receiving light is the clock

### A first round trip in two regions

In [`genesis.csv`](../phase3/genesis.csv) the `forward` case has side 64, 128² sites and two partitions. Only at time 0 place clouds cut off at radius 7 around $Y=-8.5,+8.5$. Both take phase gradient $k=0.3$ with origin at their respective centres. Only the first has $p_z=0.2 A$. Light is at rest everywhere. The second has neither tilt nor tilt velocity. We give excess internal energy to one side. All subsequent emission, reflection, absorption and effects on the hand come from the same local force.

At $t=36$ cavity centres are $-3.979$ and $13.068$. Both moved about 4.5 in the positive direction from their clouds. The integrators find no cavity for their first 7 and 12 readings respectively. Recording starts with the first single cavity. Reject a continuous clock if several cavities appear in its region, one reaches an edge or disappears. We never identify the nearest successor automatically.

```sh
"$s" rise | "$s" align
"$s" hands | "$s" align
"$s" hands 0.3 0.2 | "$s" align
```

[Light readings](../phase3/newborn.csv) contain `ear,hand_x,hand_y,light`. [Tilt readings](../phase3/hands.csv) replace the last column with `tilt`. `ear` only distinguishes the separately extracted series. Row order matters within each clock. Sample numbers are never matched across observers. In particular `hands` passes no raw received light to the reader.

[Reading the clock](../../research/aether-sea/src/chronometer.rs) proceeds as follows.

1. Start with the hand azimuth. Accumulate turns from cross and dot products of adjacent readings. Fail on a vanished hand, reversal or apparent separation at least a right angle. Whole missed turns between samples can escape this check.
2. Fit a parabola through three points around each extremum in local turns. In light require magnitudes of 0.005 for A’s negative trough, 0.00014 for B’s negative trough and 0.000065 for A’s positive return. For tilt use negative 0.005, positive 0.00005 and negative 0.00001 respectively. Search for a return after two turns from the first marker. Sensitivities and recovery time belong to the reader.
3. Write $A_0$ for A’s start, $B_1$ for B’s response and $A_2$ for A’s response. Range $D=(A_2-A_0)/2$ is in turns. **By convention** take equal one-way durations and add $\delta_B=A_0+D-B_1$ to B’s display. This calculation uses no speed, coordinates, light speed or time. Neither hand is forced to match the other.

| Window on the same sample | $A_0$ | $B_1$ | $A_2$ | $D$ | $\delta_B$ |
|---|---:|---:|---:|---:|---:|
| Light $w$ | 0.270492 | 2.071327 | 3.604941 | 1.667224 | −0.133610 |
| Tilt $z$ | 0.353772 | 2.174917 | 3.734531 | 1.690380 | −0.130766 |

The two corrections differ by about 0.002845 turns. With `reverse` motion the two corrections diverge to +0.333595 for light and +0.420814 for tilt. Delay of the clock organ varies. Reducing the maximum `forward` step from 0.16 to 0.10 gives a light correction of −0.133950, refining to 192² gives −0.147785 and using 96² gives −0.095574. Sign survives, magnitude remains grid-dependent.

### Hide the markings, remove a peer, listen late

- In [`origins.csv`](../phase3/origins.csv) rotate direction and velocity in the future B cloud’s rotation plane together. Hide initial phase from the reader. The experimenter adds the offset back and wraps the difference from reference by one turn. With $k=0.3$ on the tilt clock the residuals for +0.20, −0.20 and +0.45 turns are −0.000295, −0.010017 and −0.013429 turns. At +0.20 turns scaling B’s initial velocity alone by 0.98 gives −0.010839 turns. Changing a hand’s starting point changes material initial data. Whole turns before birth are unidentifiable.
- In `genesis` case `quiet` remove excess initial tilt velocity from both clouds. In `decoupled` set $g=0$. Both give two cavities without successful optical alignment. Without the peer in `forward` only the first tilt survives.
- When both emit in `both_bright`, A’s apparent return occurs at 3.144982 turns with the peer and 3.144893 without. B’s trough appears almost alongside A’s own trough. Either can mistake its own light for the other’s. `align` establishes no causality.

[`handoff.csv`](../phase3/handoff.csv) asks another question. Stop the children, save the full domain and start new children on a different schedule without giving them observations. Compare an external reader retaining the first half with one starting in the second half.

```sh
d=$(mktemp -d)
"$s" clouds "$d/first"
"$s" pass "$d/first" "$d/cut" 12 > "$d/before.csv"
"$s" pass "$d/cut" "$d/end" 24 830 > "$d/after.csv"
"$s" inspect "$d/end" pair
if ! "$s" align < "$d/after.csv"; then echo "Missing emission marker"; fi
{ cat "$d/before.csv"; sed '1d' "$d/after.csv"; } | "$s" align
```

Every state file has 1,310,720 bytes. A reader with the first half gets $D=1.691613$ and $\delta_B=-0.129492$. The late reader witnesses B’s first response yet cannot reconstruct A’s start. The experimenter compares the two extrema within B’s own series.

| Save time | A’s start readable after save | Chosen B peak still the first | $\delta_B$ from joined records |
|---|---|---|---:|
| 0.5 | Yes, no cavity yet | Yes | −0.130919 |
| 2 | Yes | Yes | −0.129070 |
| 5 | No | Yes | −0.126585 |
| 12 | No | Yes | −0.129492 |
| 18 | No | Yes | −0.130825 |
| 24 | No | No | −0.130806 |
| 30 | No | No | −0.130821 |

B’s second half loses whole turns before resumption. At 24 and 30 the reader also selects a different peak as the first. Receiving a wave leaves its departure time ambiguous. Joining the records retains the schedule difference from an uninterrupted run, with RMS direction differences about $2.79\times10^{-5}$ to $5.62\times10^{-5}$.

### Laboratory simultaneity and optical simultaneity

[`clocks.csv`](../phase3/clocks.csv) uses a separate preparation with matched shapes. Place two candidate rest profiles at $\omega=0.69$, separation 17, with $p_z=0.2\sin f$ only on the first. Taper between radii 5.5 and 7.25. Give both the same phase gradient. Only the laboratory knows position, speed and time. `along` and `across` are separate specimens aligned parallel and normal to travel.

| $k$ and arm | Measured mean speed | Hand turns / time | Half laboratory round trip | Hand range $D$ | $\delta_B$ | Simultaneity offset |
|---|---:|---:|---:|---:|---:|---:|
| 0, both | About 0 | 0.109861 | 14.5474 | 1.59652 | +0.02633 | +0.02765 |
| +0.30, parallel | +0.14081 | 0.107225 | 14.9696 | 1.60321 | −0.20791 | −0.20584 |
| −0.30, parallel | −0.14080 | 0.107223 | 14.9296 | 1.59829 | +0.25355 | +0.25382 |
| +0.30, normal | +0.14090 | 0.107214 | 14.6942 | 1.57305 | +0.02483 | +0.02566 |
| +0.50, parallel | +0.21960 | 0.103123 | 15.5445 | 1.60120 | −0.33598 | −0.33314 |
| +0.50, normal | +0.21966 | 0.103107 | 14.9127 | 1.53625 | +0.02396 | +0.02380 |

Interpolate A at the laboratory time of reception at B. Subtract this from $B_1+\delta_B$ to obtain the simultaneity offset. Even the roughly 0.028 turns at rest include response delay. In parallel, reversing motion reverses its sign. In the normal arrangement it stays near the resting result. This is local time here, a display relation set by one exchange with no guarantee of equal rates afterwards.

At $k=0.5$ A’s mean lengthwise width shrinks from 0.7860 to 0.7338 and transverse width changes from 0.7860 to 0.7892. Average over $8<t\le40$. The clock slows too. Parallel $D$ changes by only about 0.3% relative to rest. Adding the normal arm reveals a gap of 0.06495 turns. At $k=0.3$ the gap is 0.03016 on 128² and 0.02810 on 192². **Moving cavities deform and clocks slow. Compensation in both directions remains incomplete.** The experimenter sets initial separation. No bonded rod determines it. The optical marker also includes emitter size and response time, leaving unknown absolute velocity ambiguous.

### False agreement at equal speed coefficients

The first measurements had unequal $b=0.65$ and $c=1$. In [`speeds.csv`](../phase3/speeds.csv) bring them closer and vary initial phase gradient to obtain speeds around 0.20. Add speeds to the table after measurement. After seeing residual ringing, try a recovery of 2.8 turns alongside the usual two. The longer recovery is exploratory.

| $b$ with $c=1$ | Wait | Parallel $D$ | Normal $D$ | Peak selected by the same rule without a peer? |
|---|---:|---:|---:|---|
| 0.65 | 2 turns | 1.60168 | 1.54758 | No |
| 0.85 | 2 turns | 1.06757 | 1.06762 | Yes |
| 1.00 | 2 turns | 1.11497 | 1.11641 | Yes |
| 1.00, 192² | 2 turns | 1.11568 | 1.11721 | Yes |
| 1.00 | 2.8 turns | 1.76451 | 1.69361 | No |
| 1.00, 192² | 2.8 turns | 1.74655 | 1.68630 | No |

At $b=c$ on 128² a two-turn wait gives nearly three-digit agreement between the two orientations. Yet in parallel A selects a return at 2.493359 turns with the peer and 2.493661 without. Self-oscillation can create the same reading. Cases `slow_light` and `low_loss` in `clocks` also produce such false detections.

A 2.8-turn wait enlarges the directional difference on the same sample. Without a peer the threshold is never reached. Even then parallel initial separations 15, 17 and 19 give $D=1.55709,1.76451,1.60498$ in nonmonotone order. Removing the peer is necessary but insufficient to establish comparable echoes. `passes_absence` records that one control alone. Large $b$ also enlarges the rest shape and speeds non-optical disturbances. Speed coefficients alone cannot determine success.

<a id="front"></a>
## 5. Whose simultaneity slices a circular wave?

[`front.csv`](../phase3/front.csv) studies a two-dimensional light ellipsoid. Launch one source from the previous section at the origin without a peer. The [wavefront instrument](../../research/aether-sea/src/lab/front.rs) is external. Along 32 directions from **the current cavity centre** at each time, scan inwards for the first trough satisfying $w<-0.001$. Interpolate between sites cubically and fit parabolas to extrema. This measures a finite-amplitude surface, distinct from the front of an infinitesimal precursor.

1. Join troughs at laboratory $t=14$. `lab_x,lab_y` measure from the departure origin and `moving_r` from the instantaneous cavity centre.
2. In separate samples measure optical corrections $\delta_+,\delta_-$ at distances 17 ahead and 17 behind. For the rear use reflected reversed motion. Difference them to remove common response delay and obtain $q=(\delta_+-\delta_-)/34$. $q$ has units of turns per length. This adds the assumption of **linear interpolation between two measurements**.
3. With source hand $A(t)$ and trough coordinate $X_{\rm rel}(t)$ relative to the current centre, locate two samples bracketing $A(t)+q X_{\rm rel}(t)=A(14)$. Interpolate and store `local_x,local_y`. This construction needs laboratory spatial samples. It cannot stand in for measurements from 32 physical clocks.
4. Fit $A_x X^2+A_y Y^2+B X=1$ to each point cloud by least squares, respecting vertical reflection symmetry. Allow free centre and semiaxes. Tabulate centres relative to the instantaneous cavity. Residual is maximum deviation of normalised radius from 1.

| $k$, grid | Laboratory centre | Semiaxes $X,Y$ | Optically interpolated centre | Semiaxes $X,Y$ | Maximum optical residual |
|---|---:|---|---:|---|---:|
| 0, 128² | 0 | 13.167, 13.167 | 0 | 13.167, 13.167 | 0.00428 |
| 0.30, 128² | −1.721 | 13.145, 13.143 | −0.137 | 12.952, 13.032 | 0.00629 |
| 0.50, 128² | −2.771 | 13.127, 13.098 | −0.207 | 12.630, 12.826 | 0.00727 |
| 0.50, 192² | −2.793 | 13.193, 13.162 | −0.186 | 12.684, 12.885 | 0.00457 |

At $k=0.50$ the source reaches $X=3.105$. The wave centre at equal laboratory time moves only about 0.334 from departure. Clock alignment reduces the apparent separation. An independent correction at 45° is −0.225545 turns versus a two-point prediction of −0.228011, a gap of about 0.00247. The 192² row refines only the wavefront, retaining the 128² timing calibration. Time interpolation convergence remains untested.

Residuals exist even at rest. Scan sensitivity, grid orientation, source motion and extent all contribute. No ellipse is propagated and no speed-dependent conversion of clocks or lengths is imposed. We obtain sections approximated by ellipses and measure the errors.

<a id="strips"></a>
## 6. Free distant regions from a common step

[`tide`](../../research/aether-sea/src/tide.rs) and [`peers`](../../research/aether-sea/src/tide/peers.rs) start independent children on one host. The parent distributes initial data and collects the final state. During execution neighbouring children communicate directly over unnamed Unix socket pairs. There are no network destinations or ports.

### When do forces exchange?

Partition the plane into periodic strips along $Y$. Each strip has only three schedules, one for internal springs and one for each seam. No participant chooses a global next time.

1. Interiors and seams choose their own interval lengths. In variable trials multiply the upper bound by successive interior factors 1, 0.57 and 0.77 or seam factor 0.93. Multiply again by a number in [0.65,1) per interval. Seed, component and local interval number reproduce the variation. Only the pair sharing a seam knows its schedule.
2. Each chooses the earliest of its three midpoints. Break ties by lower component number. Advance only required rows from their last motion to that midpoint. Normally a [fourth-order local integrator with reprojection](../../research/aether-sea/src/flight.rs) advances each site’s own forces and damping without visiting others. Springs act separately at midpoints, so no fourth-order claim applies to the whole system.
3. An interior update computes only springs with both ends in one strip. A seam exchanges one row of directions and applies mutual forces. Check edge, interval number, midpoint and interval width for agreement. Also send internal completion counts to measure gaps without waiting for counts to match.
4. Pairs still rendezvous across shared edges. If no event were possible, even the earliest pending event would be blocked. Yet it is either internal or a seam that comes first for both endpoints. Among healthy participants the waiting chain cannot close. A halt, corruption or prolonged delay fails the run.
5. When asked to observe, each strip reads its own cavity during internal updates. No parent or peer sends a sampling time. At the end each strip completes its remaining local motion. Assemble a global snapshot only there.

**We removed synchronisation at every global step.** The equations retain a time parameter, shared start and end points and mutually meaningful encounter times. These are never input to the physical $x,y$ rotation as a clock reading. Time has not disappeared entirely from the medium.

### Delayed delivery and different steps

In [`async.csv`](../phase3/async.csv) a cavity crosses a seam near $Y=2.4$ in a three-way split. An independent audit `tide::reference` orders the same events by time. **Across all 12 rows the distributed run matched the audit in both saved bytes and every local record.** The audit never drives the children. Delaying one sender by 700 microseconds every 17 exchanges also left results unchanged.

Check schedule accuracy separately. For 50² at time 40 use synchronous $\Delta t=1/64$ as reference and take the RMS of sitewise $\lvert n_{\rm split}-n_{\rm sync}\rvert$.

| Upper bound | Interior evaluations | Maximum count gap at meeting | Whole plane | Both sides of seams | Cavity $Y$ |
|---|---|---:|---:|---:|---:|
| 1/8 | 389 / 677 / 502 | 288 | 0.002865 | 0.003697 | 4.27694 |
| 1/16 | 777 / 1359 / 1006 | 582 | 0.000678 | 0.000881 | 4.26241 |
| 1/32 | 1547 / 2714 / 2017 | 1166 | 0.000149 | 0.000202 | 4.25875 |

Seam errors exceed the domain average but shrink with it. A large difference in counts alone does not imply a causal violation. `optical` places a boundary between two already formed clocks. [Raw records](../phase3/independent.csv) have 274 and 478 samples. $\delta_B=-0.209323$ remains unchanged under delay. At maximum step 0.10 it is −0.209293 and in synchronous `clocks` it is −0.207907.

### An unexpected structure made by the computer

In [`scatter.csv`](../phase3/scatter.csv) set perturbation exactly to zero. Start all sites on 50² with identical directions and velocities. The continuum law has no reason to prefer a location. Yet `uniform_async`, which applies interior local forces only at spring midpoints, produced bands aligned with the partition.

| Perfectly uniform sample | Components at $t=60$ | 70 | 80 | Magnitude of $Y$ difference at $t=40$ |
|---|---:|---:|---:|---:|
| Synchronous, or three strips with equal intervals everywhere | 0 | 0 | 0 | 0 |
| Midpoint, bound 0.10 | 2 | 0 | 1 | 0.1817 |
| Midpoint, bound 0.05 | 0 | 2 | 0 | 0.04338 |
| Midpoint, bound 0.025 | 0 | 0 | 0 | 0.01043 |
| Local fourth order, bound 0.10 | 0 | 0 | 0 | 0.0004894 |
| Local fourth order, bound 0.05 | 0 | 0 | 0 | 0.00003078 |

Directional difference is $\sqrt{\sum_i(s_{i+e}-s_i)^2}$. Every case gives zero along $X$. Exact alignment with partitioning gives us no basis to call these isolated two-dimensional bodies. Each time is a separate run from identical initial data. Halving the step sometimes only delayed formation. Smaller error at time 40 led us to adopt more accurate local force integration for ordinary partitioned runs. Perturbations still amplify. Even local fourth order at bound 0.10 gives a $Y$ difference of 0.585 by $t=80$.

With genuine velocity perturbations `mist_flight` gives differences of 3.058 and 2.564 in the two directions at $t=60$ and two components. This distinguishes it from computational bands. In `genesis` case `cross_cut` a fast cavity crosses a boundary and both regions lose continuous clock readings. Two cavities remain in the final sea. **A body can persist beyond the ability of either partition to track a clock.**

<a id="memory"></a>
## 7. Who makes regularity? When does the past disappear?

### Two movements in the same cavity

The [`white.csv`](../phase3/white.csv) sample has width 40 and 80² sites. At the four corners $X,Y=\pm10$ prepare four rotating profiles with $\omega=0.65,0.68,0.72,0.75$. Only within radius 3.25 of the origin, set $p_w$ to mean-subtracted pseudorandom values normalised by $h^2\sum p_w^2=0.25$. No repeated emissions are commanded. This single finite irregular impulse models a question about white light. It has finite bandwidth.

Interpolate 32 points per local turn, discard the first turn and use 224 points over the next seven. Subtract means from light $w$ and tilt $z$ in the same cavity and apply the same periodic Hann window and discrete Fourier transform. For one-sided powers $P_j$ excluding zero frequency define the effective number of bins by

$$
N_{\rm eff} = \frac{(\sum_j P_j)^2}{\sum_j P_j^2}
$$

`share` is the fraction of total power in the maximum bin and its two neighbours. `peak` counts cycles per hand turn. Report zero for each measure if the response vanishes.

| Observer, seed 93 | $N_{\rm eff}(w)$ | $N_{\rm eff}(z)$ | Near light maximum | Near tilt maximum |
|---|---:|---:|---:|---:|
| 0 | 8.55 | 7.07 | 49.5% | 49.7% |
| 1 | 9.26 | 3.10 | 41.8% | 79.8% |
| 2 | 9.71 | 2.68 | 43.6% | 89.6% |
| 3 | 17.02 | 3.20 | 22.3% | 87.5% |

At seeds 93, 831 and 642 all four cavities per seed, 12 cases in total, had smaller $N_{\rm eff}$ for tilt. The average fell from 11.83 to 4.29. Disconnecting light left tilt at zero as light passed. Removing perturbation eliminated both. All four cases of `tilted_source`, where a fifth central cavity emits through irregular tilt, also gave narrower tilt spectra.

Reducing $\gamma_z$ to 0.03 gave mean tilt bin count 2.95 across four cases. Raising it to 1.2 gave 10.35, leaving only one narrower than light. In `shifted`, substituting a different rotating solution at site 3 for seed 93 moved the tilt peak from 1.857 to 1.571 cycles per turn. This implicates the receiver in creating regularity. Since the receiver belongs to the sea, changing material or initial rotation also acts back on light. Identical undisturbed incident fields were never guaranteed.

### Two histories differing only in sign

[`memory.csv`](../phase3/memory.csv) reverses the entire irregular initial velocity at seed 93 between two seas. Initial energy and all cavity preparations agree. Advance 24 units, write only the current state of each and resume. The four bodies already exist. Reading begins here with no previous record.

At $\eta=0$, reversing $z,w,p_z,p_w$ together preserves the motion of the other three directions and their velocities. Since $z=p_z=w=0$ initially, this symmetry connects the two launches. An observer reading only hands, shapes and squared light and tilt has no distinguishing information from the start. This differs from a tiny rounded difference. Across all rows `hand_diff`, `intensity_diff` and `light_intensity_diff` were zero. `intensity_diff` measures the difference in squared tilt and `light_intensity_diff` serves as optical intensity difference.

Now allow tilt sign. With sensitivity $L$, return no response for $|z|<L$ and otherwise positive or negative. A turn is visible if the two records differ at least once among 32 samples. Report **the last distinguishable turn** during the next 240 time units. Each observer counts from the start of its own reading.

| Observer | Complete turns measured | $L=10^{-4}$ | $10^{-5}$ | $10^{-6}$ | $10^{-6}$, half step |
|---|---:|---:|---:|---:|---:|
| 0 | 25 | 2 | 6 | 11 | 12 |
| 1 | 26 | 2 | 7 | 14 | 14 |
| 2 | 28 | 4 | 8 | 12 | 12 |
| 3 | 29 | 4 | 8 | 15 | 15 |

- Observer 1 saw a difference at turn 12, lost it at 13 and recovered it at 14. Peaks at 13 and 14 were $9.806\times10^{-7}$ and $1.027\times10^{-6}$. With half steps they were $9.381\times10^{-7}$ and $1.051\times10^{-6}$. Sampling every integration point also crossed sensitivity in the same order. The first silence is too early to declare disappearance.
- On turn 15 at observer 3 with step 1/16, eight samples per turn gave a peak of $8.81\times10^{-7}$ and 32 gave $1.09\times10^{-6}$. Sampling rate alone changes the verdict for identical motion.
- At observer 0 halving the step delayed the last turn at sensitivity $10^{-6}$ by one. A marginal turn carries little absolute significance.

**For these four observers, two histories and this window at 32 points per turn and sensitivity $10^{-6}$, turn 15 was the last distinguishable one. From turn 16 through each final complete turn none recovered the difference.** Clocks with different rates supply no simultaneous global disappearance time. This is a finite-resolution detection horizon. The test establishes neither full erasure from the field nor an infinite-time limit.

### Give each sea its own steps

[`wake.csv`](../phase3/wake.csv) splits four cavities across two regions. The lower child reads observers 0 and 1, the upper 2 and 3. Use asynchronous steps even for the first 24 time units. Restore state alone. Each region begins reading independently at its first internal force calculation after restart. In the next 240 units, bound 0.16 gives 1,814 samples per lower clock and 3,180 per upper clock. At 0.10 these become 2,905 and 5,091.

In `paired`, opposite histories on identical schedules yield last turns at $10^{-6}$ of **11, 14, 12, 15** for 0.16 and **12, 14, 12, 15** for 0.10. Observer 1 again loses the difference at 13 and recovers it at 14. The same last turns appear under `separate` with independent step seeds.

In `repeat`, **the same history under different schedules** gives disagreements near threshold or zero crossings. Count 108 completed turns across four clocks per specimen. A single qualifying sample counts its turn. `opposed` requires opposite signs with both above sensitivity.

| Initial signs and step seeds | Different symbols at 0.16 | Of those, opposite signs | Different symbols at 0.10 | Of those, opposite signs |
|---|---:|---:|---:|---:|
| Opposite velocities, same seed | 51 | 51 | 52 | 52 |
| Same velocity, different seeds | 14 | 1 | 6 | 0 |
| Opposite velocities, different seeds | 51 | 51 | 52 | 52 |

At identical initial velocity with different steps and bound 0.16, opposite signs occurred on the first turn of observer 3. Starting phase of the reading and integration both differ. This control sets a limit on interpreting a difference as distinct history. The 108 windows belong to one correlated sample. They provide no independent-trial error rate.

### When bodies emit, the past enters the hands

[`remains.csv`](../phase3/remains.csv) compares fields at equal laboratory times. For each cavity take the signed angle between the two mean hand vectors in turns and report the largest absolute value. Direction difference is RMS over all sites.

| $t=264$, pairs differing only in initial sign | Direction difference | Peak hand difference in turns | Peak squared-tilt difference |
|---|---:|---:|---:|
| $\eta=0$ | 9.09e−9 | 0 | 0 |
| $\eta=+0.035$ | 4.06e−4 | 2.681e−4 | 1.635e−6 |
| $\eta=-0.035$ | 4.06e−4 | 2.681e−4 | 1.635e−6 |
| $\eta=+0.035$, half step | 4.07e−4 | 2.687e−4 | 1.663e−6 |
| $\eta=+0.035$ with $g=0$ | 9.35e−9 | 0 | 0 |

The two $\eta=0$ states still differed bytewise at the end. With broken symmetry the hand difference grew from $9.95\times10^{-6}$ turns at $t=24$ to $2.68\times10^{-4}$ turns at $t=264$. Setting $g=0$ erased the difference. Motion sensitive to the sign of $w$ reached the material clock hand. The laboratory detects this by comparing specimens. A single clock with no reference has yet to identify its own unique history.

<a id="limits"></a>
## 8. Where did the construction fail?

1. **Cavities require conditions.** We supplied rotation or initial perturbations. Cavities are finite phase boundaries without permanent protection by singularities or winding. Evidence covers emission and motion under the grid changes tested.
2. **The same clock can suggest different histories through different windows.** A reader starting after the first peak treats the next as first. Spontaneous emission concealed echoes. We found no way to separate source fluctuations from propagation delay reliably in one exchange.
3. **Cavities shortened and clocks slowed, yet a directional difference remained.** Light gives local alignment without establishing continued rate agreement or a principle of relativity. Cavity width and round-trip turns serve as rulers. A freely transported bonded rod remains a separate problem.
4. **The reading rule is a hypothesis.** Sources, reflectors, hands, tilt and physical changes due to history belong to the sea. Peak choice, failure criteria and display offsets belong to the external observation protocol. No mechanical feedback continually corrects clocks and no agent remembers the judgement.
5. **The integration schedule could make apparent matter.** Better local integration delayed false asynchronous bands. We cannot guarantee independence of partition for arbitrarily long times. Spatial and temporal discretisation, periodic returns and unreadable boundary crossings persist.
6. **Forgetting had no absolute time.** A past hidden by symmetry from the start returned for a different reader as late as turn 15. Enabling spontaneous emission alone then made previously identical hands show different times.

Phase III’s largest change is the ability to study the light-reading body’s own alteration as history. As light fades, its recipient can be elsewhere or its clock in a different phase. No emission ledger was needed to retain that distinction.

[18 generation commands and column definitions](../phase3/README.md) · [Independent dynamics checks](../../research/aether-sea/src/check.rs) · [Real process tests](../../research/aether-sea/tests/peers.rs) · [Record comparisons](../../research/aether-sea/tests/records.rs)
