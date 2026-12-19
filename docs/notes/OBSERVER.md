# Can light alone reveal our own motion through the ether?

**The light clock beside you has ticked 4,095 times. Light has returned 2,047 times from each of four directions. Are you at rest?**

Both an apparatus at rest and one traveling at 0.6 times light speed produced this record. Conversely, a stationary apparatus could yield delayed returns from one direction alone. What we use as a ruler and which light measures time affect the phenomena we can see.

[Aim](../../ARCHITECTURE.md#research) · [Observer’s notebook](#inside) · [Ruler bonds](#matter) · [One-color limits](#one) · [Mirror edges and closed paths](#rim) · [Lattice observer](#sheet) · [Two kinds of light](#two) · [Reproduction](#replay)

| Question | Answer in this model |
|---|---|
| Does my world have directional differences? | Send light in four directions on one scale and count with one clock. Two perpendicular directions alone miss some orientations. |
| Am I moving relative to the ether? | Assuming an equal-arm rigid body, we could estimate speed and axis. When the ruler deformed according to the same propagation law as light, closed paths of one color could not identify uniform motion. |
| Can I tell forward from backward? | Single-color round trips lost the distinction. With two optical modes of different speeds, switching modes between outward and return legs sometimes revealed direction. |
| Can I prove that the ether exists? | These measurements give no unique answer. Estimating motion within a model leaves open whether other models can explain the same observations. |

Here “one color” means one optical mode with one propagation speed. We count returns of short flashes. The carrier cycles play no role. “Absolute motion” means uniform linear motion relative to the chosen ether rest frame. Position or speed relative to the external numerical laboratory is unavailable. We separate the experimenter’s settings from the observer’s record below.

<a id="inside"></a>
## 1. What fits in the observer’s notebook?

In [the earlier interferometer](WIND.md) the experimenter could read both legs in seconds. Now emit from one central point and count only returns there. Emission and reception use the same point on the moving body.

- **Ruler.** Mark X, D, Y and A on one sheet of material. Before deformation these lie at 0, 45, 90 and 135 degrees and equal distances from the center. These instrument labels disclose no external bearings.
- **Light clock.** Mount a clock mirror on the same material opposite Y at half the distance. One return from this mirror to the center gives one tick. Even the experimenter leaves the period unspecified.
- **Observer.** Emit simultaneously in five directions. Each returning flash triggers the next along its path. Close the four counters when the clock reaches $M$ ticks. Count an arm first in a tie. We use no remote clock, synchronization signal or one-way duration.

[The Rust observer](../../research/aether-optics/src/observer/reader.rs) receives only the `Port` identifying a returning flash. The notebook `Counts` keeps the tick count and four round-trip counts. Build [the reader](../../research/aether-optics/examples/observer_read.rs) from the standard library and the counting and estimation code alone. It leaves out [the apparatus](../../research/aether-optics/src/observer.rs) and rejects rows with experiment names or external coordinates.

### How far the sources take us

| Source | Borrowed ideas and additional assumptions |
|---|---|
| [Michelson and Morley, 1887](https://en.wikisource.org/wiki/On_the_Relative_Motion_of_the_Earth_and_the_Luminiferous_Ether) | Send light on round trips in different directions on a moving apparatus. Here we read integer return counts in place of fringe shifts. |
| [Lorentz, 1904, Sections 8, 10 and 12](https://en.wikisource.org/wiki/Electromagnetic_phenomena) | Consider changes in body dimensions with motion. We chose the material energy for this experiment. |
| [Barceló and Jannes, 2007, Eqs. 3.6–3.7](https://arxiv.org/pdf/0705.4652#page=3) | Relate bonds mediated by interactions through the medium to equilibrium dimensions of an apparatus made inside it. We limit deformation to a uniform one in two dimensions. |
| [Todd and Menicucci, 2017](https://arxiv.org/abs/1612.06870) | Build clocks from signals traveling through a medium and ask what internal observers can read. We use a single readout point requiring no synchronization of multiple clocks. |

These hypotheses come from distinct settings. The counters, bonding law, two-mode estimator and active lattice responses below are comparison experiments in this repository.

<a id="matter"></a>
## 2. What sets the period of the clock and the shape of the ruler?

### Light meets a moving target

We now take the experimenter’s perspective. Use reference light speed $c_0$, undeformed arm length $L$ and $L/c_0$ as units of speed, length and time. Let $a=\sqrt{G/\rho}$ be light speed relative to the medium. Let $\mathbf v$ be apparatus velocity minus medium velocity expressed in apparatus axes, of magnitude $v=|\mathbf v|$. This section uses a uniform medium with $v<a$.

For displacement $\mathbf d$ to the target at emission the target travels another $\mathbf v t$ before arrival. Pass wind $-\mathbf v$ in the instrument frame to [`Wind::flight`](../../research/aether-optics/src/wind.rs) and solve the wavefront intersection on each leg.

$$
|\mathbf d+\mathbf v t|=a t,\qquad
t_a(\mathbf d)=
\frac{\sqrt{s_a|\mathbf d|^2+(\mathbf v\cdot\mathbf d)^2}
+\mathbf v\cdot\mathbf d}{s_a},\qquad
s_a=a^2-v^2 .
$$

A mirror is an ideal reflecting point that returns light toward the moving center. Apply the same calculation twice for the clock. We assume weak point sources and omit recoil, oscillator delay, attenuation and stray boundary reflections. Since each cycle takes the same time under uniform motion, the $k$-th return occurs at $k$ times the period. Only flashes already back by each local tick enter the count. The relative tolerance for numerical ties is `512 × f64::EPSILON`.

### Make the instrument from matter in the same world

[`Ruler`](../../research/aether-optics/src/observer/ruler.rs) holds the two basis vectors of a piece of material. The original mark $\mathbf e$ goes to $F\mathbf e$ after deformation. We set no separate length per arm. The clock mirror also sits at $F(0,-1/2)^\mathsf{T}$.

Let $b$ be the propagation speed of the binding field. Insert a distribution steady in the frame of a uniformly moving source into the medium equation $\partial_t^2 q=b^2\nabla^2 q+f$. The spatial derivative coefficient contains $B=I-\mathbf v\mathbf v^\mathsf{T}/b^2$. For $v<b$ the coordinate change to $B^{-1/2}\mathbf d$ makes the spatial operator isotropic.

**Here we introduce an assumption.** Material bonds seek to preserve lengths and right angles measured in these coordinates. With $H=B^{-1}$ choose the following dimensionless elastic energy and gradient.

$$
W(F)=\tfrac14\|F^\mathsf{T}HF-I\|_F^2,\qquad
\nabla_F W=HF(F^\mathsf{T}HF-I).
$$

`Bench::relax` starts at the identity and moves the two basis vectors downhill in energy while preserving the sign of area. Preparation ends when residual $\|F^\mathsf{T}HF-I\|_F$ is at most $10^{-13}$. Nonconvergence and $v\ge b$ return failure. Iterations measure minimization effort and carry no physical relaxation time.

The bonding law makes a strong assumption by adopting the spatial anisotropy of a steady field as a material equilibrium condition. A microscopic derivation from field and matter dynamics remains open. We varied the following conditions.

| Support | Preparation |
|---|---|
| `rigid` | Hold dimensions independent of speed with $F=I$ |
| `relax` | Choose a binding speed and measure with the material after relaxation to equilibrium |
| `held` | Freeze a shape previously relaxed in motion along Y at speed 0.6 with $b=1$ and measure at rest. We omit deceleration |

With both light and binding speeds 1 and motion along X at 0.6, minimization reached residual $4.33\times10^{-14}$ in 19 steps. The X mark lay at 0.8 and the Y mark at 1. In [the experimenter’s records](../records/observer_key.csv) clock period changed from 1 at rest to 1.25. Outward X took 2, return X took 0.5. Both Y legs took 1.25. Internally either round trip costs two ticks.

These values follow from equilibrium of the chosen energy and wavefront intersections. We also [refer to the earlier comparison dimensions](../../research/aether-optics/src/michelson.rs) and [check them independently](../../research/aether-optics/tests/observer.rs).

<a id="one"></a>
## 3. Motion visible and invisible to one color

First pass [25 notebooks](../records/observer_counts.csv) to [the estimator](../../research/aether-optics/examples/observer_read.rs). Only after writing [the estimates](../records/observer_fits.csv) compare them row by row with [the experimenter’s conditions](../records/observer_key.csv). The table samples runs of 4,095 ticks. Speed is relative to light speed. The estimator assumes equal rigid arms throughout. Axis angles run counterclockwise from X, with 180 degrees identified.

| Prepared state | X | D | Y | A | Estimated speed assuming rigidity | Slow axis |
|---|---:|---:|---:|---:|---:|---:|
| At rest | 2047 | 2047 | 2047 | 2047 | Includes 0 | Unknown |
| Rigid, +0.6 along X | 1638 | 1808 | 2047 | 1808 | 0.59996 | 0° |
| Rigid, −0.6 along X | 1638 | 1808 | 2047 | 1808 | 0.59996 | 0° |
| Relaxed, $b=1$, +0.6 along X | 2047 | 2047 | 2047 | 2047 | Includes 0 | Unknown |
| At rest with earlier deformation retained | 1638 | 1808 | 2047 | 1808 | 0.59996 | 0° |
| Relaxed, $b=1.25$, +0.6 along X | 1867 | 1951 | 2047 | 1951 | 0.40987 | 0° |
| Relaxed, $b=0.8$, +0.6 along X | 2476 | 2231 | 2047 | 2231 | 0.56247 | 90° |
| Rigid, speed 0.6, apparatus rotated 45° | 2047 | 2317 | 2047 | 1854 | 0.59984 | 135.00° |

**There are two ways to get the same record.** For the rigid body moving at 0.6, X and Y round trips take 3.125 and 2.5 with clock period 1.25. For the stationary body with frozen deformation they take 2 and 1.6 with period 0.8. In clock units both have X at 2.5 ticks and Y at 2 ticks. All ratios including both diagonals agree. Alternatively, when motion changes clock and ruler together a moving apparatus can reproduce the record at rest.

At speed 0.6 with $b=0.8$ the forward mark contracted to about 0.66144. This outweighed the round-trip delay and the observer reported the transverse direction as slower. In the 45-degree rigid case X and Y agreed while D and A differed.

The `comoving` case with apparatus and medium both at $(0.3,-0.1)$ in the lab matched rest. With apparatus $(0.7,-0.1)$ and medium $(0.1,-0.1)$ the `boost` case matched `forward`. Adding a common velocity leaves round trips unchanged.

### Include clock resolution in the estimate

Let arm round-trip time be $T_i$, light clock period $P$ and their scaled ratio $r_i=T_i/(2P)$. Both $T_i,P$ are hidden. Counting $n_i$ returns in $M$ ticks constrains the ratio only as follows.

$$
\frac{M}{2(n_i+1)} \le r_i \le \frac{M}{2n_i}
$$

Include both endpoints to allow for ties. Under the hypothesis of equal rigid arms moving at speed $\beta=v/a$ along angle $\phi$, the double-angle component $\mathbf q$ gives

$$
\mathbf q=\frac{\beta^2}{2-\beta^2}(\cos 2\phi,\sin 2\phi),\qquad
r_i^2=\frac{1+q_x\cos 2\theta_i+q_y\sin 2\theta_i}{1-q_x}.
$$

Upper and lower bounds per arm form two linear constraints in the $\mathbf q$ plane. [`Counts::rigid_fit`](../../research/aether-optics/src/observer/reader.rs) clips a square with four constraint pairs. From the minimum distance to the origin and the maximum vertex distance it finds the range of $\beta=\sqrt{2|\mathbf q|/(1+|\mathbf q|)}$. Only $|\mathbf q|<1$ is physical. Use the vertex mean as an illustrative estimate or the nearest point if the mean lies outside the unit circle. When the origin is admissible use 0 and leave the axis blank. **Zero cannot prove rest.** The interval reports compatibility with integer counts alone. It has no statistical interpretation as a confidence interval under noise.

| Clock ticks | Allowed speed for true 0.02 along X | Allowed speed for true 0.6 at 31° | Estimated axis at 31° |
|---:|---:|---:|---:|
| 31 | 0〜0.34818 | 0.56091〜0.66606 | 30.957° |
| 255 | 0〜0.12476 | 0.59383〜0.60915 | 30.869° |
| 4095 | 0〜0.03125 | 0.59961〜0.60048 | 30.989° |
| 65535 | 0.01992〜0.02067 | 0.59996〜0.60003 | 30.998° |

Counting longer distinguished a rigid body at speed 0.02. A rigid body at speed $10^{-4}$ still gave the counts at rest after 65,535 ticks. Where the equations remove the difference itself as below, no duration of counting will reveal it.

<a id="rim"></a>
## 4. What survives bends in the light path and what appears at a mirror edge?

For a polygonal route at one speed ending back at the center, $\sum_i \mathbf d_i=0$. Thus the sign-dependent travel time term $\sum_i\mathbf v\cdot\mathbf d_i/s_a$ cancels. **Reversing uniform translation leaves the time of a fixed closed optical path unchanged.** This argument excludes rotation and spatially varying flow.

Further, if $b=a$, all points share the same support and equilibrium gives $F^\mathsf{T}HF=I$, then

$$
s_a|F\mathbf e|^2+(\mathbf v\cdot F\mathbf e)^2=s_a|\mathbf e|^2,\qquad
\sum_i t_a(F\mathbf e_i)=\frac{\sum_i|\mathbf e_i|}{\sqrt{s_a}}.
$$

The clock period changes by the same factor. Measured in ticks, a circuit costs the same as at rest. This result concerns single-color paths in uniform motion visiting marks prepared under the same law.

We sent light around [a triangle and an asymmetric quadrilateral](../records/observer_paths.csv) in both directions. In 4,095 ticks the triangle completed 1,199 circuits each way and the quadrilateral 1,167 each way. Results agreed at rest, +0.6 and −0.6. The notebook cannot record times at intermediate mirrors.

Next, distinguish two points 0.1 ahead of and behind the centers of the X and Y mirrors along each arm. Keep the equilibrium law for mirror centers and clock position. Change only the material setting mirror half-width.

| Mirror edges | Near X | Far X | Near Y | Far Y |
|---|---:|---:|---:|---:|
| At rest | 2275 | 1861 | 2275 | 1861 |
| Speed 0.6, edges deform with the sheet | 2275 | 1861 | 2275 | 1861 |
| Speed 0.6, centers move with fixed half-width | 2340 | 1820 | 2275 | 1861 |

The anisotropy lost at the mirror centers appeared at the fixed-width edges. Multiple point reflectors isolate the effect of different supports. This leaves the cause of the finite-aperture results in the next section open.

<a id="sheet"></a>
## 5. Make a light clock with three moving bodies

So far ideal apparatuses have allowed return times to be calculated in advance. In [`observer_sheet`](../../research/aether-optics/examples/observer_sheet.rs) we placed three [earlier mobile bodies](MOBILE_NODES.md#law) on a deformable `ElasticSheet<7>`. The central one observes. The other two emit and receive on X and Y. The grid advances the light.

### An observer and two responders

1. The undeformed arms each have length 7. Start from the undeformed or `relax` equilibrium shape. Release the supports at emission and let all three move freely with equal initial velocity. No force holds the lengths during measurement and no operation restores coordinates.
2. Emit one pulse from the center. The X and Y bodies respond with light when the absolute time derivative of displacement measured over their own moving apertures reaches the sensitivity threshold. Responders use external work. We assume neither passive reflectivity nor photon number conservation.
3. The center also detects replies through its own aperture alone and sends the second pulse on the corresponding arm. Independent transverse modes carry the initial common pulse, two replies, two repeat emissions and two final replies. All seven travel at the same speed. Previous light stays in the field.
4. A Y round trip is itself a tick here. We also count X returns. Record how often X has returned when Y returns once and twice, then the converse with X as reference. Include detections on the same computational step in both counts. Steps with no response never invoke the central counter.

The experimenter reads all three apertures each step before applying emissions. Computational time 48 is an external cutoff. Incomplete measurements return no counts. All 30 conditions finished two trips.

### Order in the notebook and external time

Selections from [26 conditions](../records/observer_sheet.csv) and [4 further refinement cases](../records/observer_fine.csv). Only the two count columns belong to the observer. The two on the right are separate records of first detection by the experimenter. No one-way times enter.

| State | X by Y returns 1, 2 | Y by X returns 1, 2 | External X | External Y |
|---|---|---|---:|---:|
| At rest | 1, 2 | 1, 2 | 10.32 | 10.32 |
| +0.5 along X | 0, 1 | 1, 2 | 17.76 | 12.24 |
| −0.5 along X | 0, 1 | 1, 2 | 16.68 | 12.24 |
| +0.5 along Y | 1, 2 | 0, 1 | 12.24 | 17.76 |
| +0.5 along X, equilibrium start | 0, 1 | 1, 2 | 13.32 | 12.24 |
| Same equilibrium, spacing 1/4 | 0, 1 | 1, 2 | 12.21 | 11.76 |

At rest both returned in the same step. With motion along X, the first Y tick came before X returned. Reversing the direction preserved this order. A difference between signs seen externally on a coarse grid disappeared in `forward_mesh` and `reverse_mesh` at spacing 1/2. Both gave first X at 15.24 and Y at 11.88.

In `carry` and `boost` we added the same velocity $(0.3,-0.1)$ to all three bodies and the entire medium. Against rest and X motion respectively the notebook and all four return times stayed unchanged.

**Even starting at equilibrium left a difference in detection order.** Compare the ideal paths of Section 2 at the same speed 0.5 and arm length 7. An ideal Y round trip takes two ticks of the half-length light clock. The following directly compares X counts when Y returns once and twice. Use `observer_lab --trial 0.5 0 0 1 2` and `observer_lab --trial 0.5 0 0 1 4` to reproduce the equilibrium ideal paths. Read actual return counts in these two conditions.

| Initial arrangement | Ideal paths | Bodies on the grid |
|---|---|---|
| Undeformed | 0, 1 | 0, 1 |
| Equilibrium | 1, 2 | 0, 1 |

Both ideal round trips at equilibrium took about 16.166. On the grid a spatially extended field makes a body emit and we measure when the central aperture crosses threshold. Both routes return to the source under different arrival criteria.

| Grid spacing | First difference $t_X-t_Y$ at standard sensitivity | First difference at half threshold |
|---:|---:|---:|
| 1 | 1.08 | 0.48 |
| 1/2 | 0.66 | 0.24 |
| 1/3 | 0.44 | 0.16 |
| 1/4 | 0.45 | 0.18 |

- Halving only the time step gave a difference of 1.14 at standard sensitivity. Shifting initial positions 0.375 cells on both axes gave 0.84 and expanding the boundary by 6 on each side gave 1.08. Reducing both impulse and threshold tenfold also gave 1.08.
- At spacing 1/3, receiver radii 1.2, 1.8 and 2.4 gave differences of 0.32, 0.44 and 0.88. The aperture is circular in every orientation, converts absorbed light to heat and responds on the rise of the local signal. Detection time includes aperture extent, grid dispersion and delay to threshold.
- At spacing 1/4 the step in common time units is 0.03. Unchanged detection order on the last two grids alone cannot establish the size of a continuum difference or a unique cause.

### Conditions and balance

Use the reference medium, `Dissipation::default()`, mass 1 per body, radius 1.8, optical absorption coefficient 2, heat capacity 1, zero slip friction and heat transfer coefficient 0.04. Use transverse impulse $J=0.01$ and zero emission tilt. Standard threshold is $0.004J$ and low threshold $0.002J$. The [contact law for moving bodies](../../research/aether-optics/src/elastic/mobile.rs) sets momentum and heat received.

Write $u$ for cells per unit length. Multiply grid lengths, absorption coefficient and heat transfer coefficient by $u$ and mass, heat capacity and impulse by $u^2$. The internal step is normally 0.12. Divide time by $u$ and energy and momentum by $u^2$ to recover common units. Only `shift` stays in grid cells.

Across all 30 conditions final energy balance error $|E_\text{end}-E_\text{start}-\sum W_\text{flash}|$ stayed below $2.19\times10^{-7}$ and below 0.239% of emission work. The norm of the in-plane momentum difference was below $1.05\times10^{-11}$. The change in arm length from start to finish stayed below $2.23\times10^{-5}$. Small balance errors alone cannot establish convergence of detection times.

<a id="two"></a>
## 6. What if one apparatus could emit two kinds of light?

Add one assumption. Allow optical modes A and B with different isotropic speeds in the same ether rest frame. Set the two speeds with `Material` and share one wind. Mirrors switch modes without delay according to the assigned combination. This experiment uses the uniform-medium path model. Physical color dispersion and the seven equal-speed lattice modes are separate questions.

**The observer receives no information about which mode is faster, the speed ratio or ruler deformation.** Using the same light clock and state, measure AA, AB, BA and BB. First letter gives the outward mode and second the return. All four clock runs use A. The observer receives five integers per run.

### A readable reversal

X records for `matched` and `matched_reverse`. Each run uses 4,095 clock ticks. [All 100 records](../records/observer_colours.csv) group these four runs into 25 conditions.

| Actual motion | AA | AB | BA | BB |
|---|---:|---:|---:|---:|
| +0.6 along X | 2047 | 1990 | 1137 | 1119 |
| −0.6 along X | 2047 | 1137 | 1990 | 1119 |

AA and BB alone cannot distinguish forward from backward. AB and BA swap which wave takes the outward leg. The sign difference survives without reading one-way times.

Selections from [independent estimates](../records/observer_colour_fits.csv). The experimenter supplied speed ratio 0.8. Speeds use the faster wave as denominator.

| State | Estimated speed | Allowed speed range | Estimated wave speed ratio | Direction |
|---|---:|---:|---:|---:|
| At rest | 0 | 0〜0.00157 | 0.80024 | Unknown |
| Relaxed, +0.6 along X | 0.60027 | 0.59548〜0.60513 | 0.80017 | 0° |
| Relaxed, −0.6 along X | 0.60027 | 0.59548〜0.60513 | 0.80017 | 180° |
| At rest with frozen deformation | 0 | 0〜0.00206 | 0.80024 | Unknown |
| Relaxed, $b=0.8$, +0.6 along X | 0.60059 | 0.59559〜0.60566 | 0.80030 | 0° |
| Relaxed, $(0.48,0.36)$ | 0.60007 | 0.59551〜0.60469 | 0.79996 | 36.889° |
| Relaxed, $(-0.48,-0.36)$ | 0.60007 | 0.59551〜0.60469 | 0.79996 | 216.889° |

The stationary body with frozen deformation and the rigid one at speed 0.6 matched for one color and separated under this extra assumption. With equal mode speeds all 25 controls gave `unresolved`. The estimator also abstains when the wave speed difference falls below count resolution.

### Eliminating external rulers and clocks

Use [the estimator for this experiment](../../research/aether-optics/src/observer/colours.rs). Among modes used for both legs, call the one with the greater total returns f and the other s. In units of fast speed, write slow speed $\kappa$ and motion $\mathbf u$ with $\beta=|\mathbf u|<\kappa<1$.

Denote arm durations divided by two clock ticks by $r_\mathrm{ff},r_\mathrm{fs},r_\mathrm{sf},r_\mathrm{ss}$. Counts bound each ratio as in Section 3. First check interval compatibility with the relation obtained by pairing the same four legs in different orders,

$$
r_\mathrm{fs}+r_\mathrm{sf}=r_\mathrm{ff}+r_\mathrm{ss}
$$

then construct two symmetric matrices $A,B$ from $r_\mathrm{ff}^2$ and $r_\mathrm{ss}^2$ at the four angles. For instance the diagonal of $A$ uses the squared X and Y readings. Its off-diagonal is half the difference of squared D and A readings. Collect mixed-mode differences $\delta=r_\mathrm{sf}-r_\mathrm{fs}$ for X and Y in $\mathbf p$ and check whether both diagonal differences agree with its projections.

Why these combinations? Absorb unknown deformation and clock in the common linear map $D=LF/(c_f P)$, where $c_f$ denotes the speed of fast light. Set $s_f=1-\beta^2$ and $s_s=\kappa^2-\beta^2$. From Section 2,

$$
A=D^\mathsf{T}\left(\frac{I}{s_f}+\frac{\mathbf u\mathbf u^\mathsf{T}}{s_f^2}\right)D,\qquad
B=D^\mathsf{T}\left(\frac{I}{s_s}+\frac{\mathbf u\mathbf u^\mathsf{T}}{s_s^2}\right)D,\qquad
\mathbf p=\left(\frac{1}{s_s}-\frac{1}{s_f}\right)D^\mathsf{T}\mathbf u .
$$

Hence for $R=s_f/s_s>1$ we have $B=RA+R\mathbf p\mathbf p^\mathsf{T}/(R-1)$. The second term is positive semidefinite and vanishes in at least one direction. Therefore the notebook gives $R$ as the smaller eigenvalue of $B\mathbf x=R A\mathbf x$. Also,

$$
z^2=\mathbf p^\mathsf{T} A^{-1}\mathbf p=\beta^2(R-1)^2,\qquad
\beta=\frac{z}{R-1},\qquad
\kappa=\sqrt{\frac{1+(R-1)\beta^2}{R}} .
$$

The speed magnitude no longer contains $D$. The signed vector $\mathbf p$ reports projections onto the marks. It parallels motion for rigid bodies and the freely relaxed equilibrium shapes here. For a body retaining arbitrary twist or shear its direction may differ from the external azimuth.

Estimate from midpoints of the count intervals. Bound both matrix errors by maximum absolute row sums and the error of $\mathbf p$ by the Euclidean norm of component errors. Abstain when the minimum eigenvalue is unresolved, the lower bound of $R$ is at most 1 or the speed interval spans the whole domain. A four-path combination, projection or common-frame relation inconsistent with the intervals raises an error. The bounds exclude systematic changes in sensitivity or conversion delay.

Speed estimation here depends on a common rest frame for both modes, uniform motion during measurement, a shared constant ruler and clock and instantaneous conversion. If any remains unknown, a measured difference alone cannot establish an ether.

<a id="replay"></a>
## 7. Try it

Run from the repository root. The measurement environment used `rustc 1.92.0-nightly (a454fccb0 2025-09-15)`. These steps need no extra dependencies, communication service, image generation or external clock.

### Read just the notebook

This procedure leaves the simulator uncompiled. Someone else can prepare and supply the notebook.

```sh
out=$(mktemp -d)
rustc --edition=2021 -Funsafe_code -Dwarnings \
  research/aether-optics/examples/observer_read.rs -o "$out/observer_read"
"$out/observer_read" < docs/records/observer_counts.csv
"$out/observer_read" < docs/records/observer_colours.csv
```

The reader emits one result per single-color row or per four rows AA, AB, BA, BB for two modes. Reversing the order of 25 cases in each series preserved every individual result. Supplying `observer_key.csv` or an incomplete group raises an error.

### Send light yourself

Continue in the same shell. First build a notebook with [`observer_lab`](../../research/aether-optics/examples/observer_lab.rs), make estimates and only then open the experiment conditions.

```sh
cargo build -q --offline --locked -j 1 -p aether-optics --example observer_lab
lab=target/debug/examples/observer_lab
"$lab" > "$out/one.csv"
"$out/observer_read" < "$out/one.csv" > "$out/one_fit.csv"
"$lab" --second 0.8 > "$out/two.csv"
"$out/observer_read" < "$out/two.csv" > "$out/two_fit.csv"
"$lab" --key > "$out/key.csv"
paste -d, "$out/key.csv" "$out/one_fit.csv" "$out/two_fit.csv"
"$lab" --paths
```

`--second` supplies the other wave speed. The clock uses the first mode throughout and the observer receives no ordering of speeds. For `--trial` pass the apparatus velocity components, apparatus angle in degrees, `rigid` or a binding speed, and the count of clock ticks. The apparatus must move slower than every wave used. The next examples measure the same body moving at 0.48 along X and 0.36 along Y with binding speed 1. The last control matches both wave speeds.

```sh
"$lab" --trial 0.48 0.36 0 1 4095 | "$out/observer_read"
"$lab" --second 0.8 --trial 0.48 0.36 0 1 4095 | "$out/observer_read"
"$lab" --second 1 --trial 0.48 0.36 0 1 4095 | "$out/observer_read"
cargo test --locked --offline -j 1 -p aether-optics \
  --test observer --example observer_lab --example observer_read --example observer_sheet -- --test-threads 1
```

Each port has a 16-bit counter limited to 65,535 without wraparound. The reader rejects absent returns, missing rows and inconsistent records as evidence of rest. [External checks](../../research/aether-optics/tests/observer.rs) cover comparison with the earlier interferometer, axis rotation, common translation, changes of length unit, worlds with matching notebooks, a counterexample with conversion delay and exchange of mode names.

### Move three bodies on the lattice

These build steps use only the Rust standard library. With no arguments the three cases are rest, undeformed motion and motion from equilibrium.

```sh
rustc --edition=2021 -Funsafe_code -Dwarnings -Copt-level=2 -Ccodegen-units=1 \
  --crate-name aether_optics --crate-type lib research/aether-optics/src/lib.rs \
  -o "$out/libaether_optics.rlib"
rustc --edition=2021 -Funsafe_code -Dwarnings -Copt-level=2 -Ccodegen-units=1 \
  --extern aether_optics="$out/libaether_optics.rlib" \
  research/aether-optics/examples/observer_sheet.rs -o "$out/observer_sheet"
"$out/observer_sheet"
```

`--controls` outputs [26 conditions](../records/observer_sheet.csv) and `--fine` gives [four fine-grid conditions](../records/observer_fine.csv). The observer’s notebook is `x_at_tick_1,x_at_tick_2,y_at_x_1,y_at_x_2`. The experimenter records detection times `x1,x2,y1,y2`. `eye_absorbed` gives heat absorbed by the center body and `end_gap_change` is the larger absolute change in final arm length. When final floating-point digits vary across platforms, compare counts, detection order and energy and momentum balances too.

## Conclusion

The directly observable quantities inside were order and counts of returning light. What motion could be inferred depended on properties shared between light and matter. In particular when object, clock and ruler share a propagation law, a world moving visibly from outside can leave the same internal record as a world at rest.

The three finite-aperture bodies still showed a difference in single-color detection order even from the same equilibrium shape. The open question between the two experiments is how far the bonds supporting body centers, the parts absorbing light and the response before emission can all arise from the same medium law.

[The next experiment makes matter from motion of the ether itself](MATTER.md). We assign no individual masses or velocities. Clocks and marks move where spin concentrates. Using [the same two-trip counting rule](MATTER.md#waves), the formation history of a stationary body alone could reproduce the record of a moving sample.
