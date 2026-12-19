# Nodes inside the ether

**A node can stop working while its body continues absorbing light and transferring heat.** In [phase transition and shutdown](PHASE_TRANSITION.md#stop) the receiver was a physically transparent observation point. Here we place a body with inertia and temperature inside the same ether. When one site disappears, how do both light and information change elsewhere?

## Read the outcome first

Place A near the entrance and B beyond it. Send 5 address-free requests and stop A after it reads the second. Responses are emitted at the start of the next interval. `*` denotes both and `-` neither. Align both columns below by **the same request number**. For instance the gap in `A-BBB` means request 2 returned no result.

| Intervention at time 64 | Sites decoding the request | Sources of results actually received by the requester |
|---|---|---|
| No failure | `AAAAA` | `AAAAA` |
| Stop A just before replying, leave body | `AA---` | `A----` |
| Remove A and its body just before replying | `AABBB` | `A-BBB` |
| Stop A just after replying, leave body | `AA---` | `AA---` |
| Remove A and its body just after replying | `AABBB` | `AABBB` |

See `window` and `launched` in [the record of requests and replies](../records/body_frames.csv) and [decoding sequences for every trial](../records/body_sequences.csv). This table uses 25×15 vertices and a 3.6% threshold **selected by exploration**. At the standard 1% both worked from the start. Keeping 3.6% on 49×29 vertices duplicated request 2 under strong replies. [Matching reply work to request work](#equal) removed that duplicate.

- **Propagation conditions changed.** Extracting the body altered subsequent light passing through. Even stopping with the body left in place can change the future medium by cutting off replies and external heating.
- **There were conditions where the recipient of new work changed.** Local decoding conditions at B became sufficient without destination changes, failure notices, retries or comparison with the other site’s exposure. Light already reached B before the failure.
- **In-flight processing state did not transfer.** Light released before A disappeared carried result 2 in the last row. We found no sign of B reprocessing request 2. A set of 5 results alone cannot rule out duplicates.

[Body equations](#matter) · [Light and heating](#heat) · [Subsequent light](#probe) · [Real frames](#link) · [Conditions and counterexamples](#limits) · [Reply strength](#equal) · [Reproduction](#replay)

<a id="matter"></a>
## 1. How to represent the presence of a body

In [Section IV of his 1895 essay on electrical and optical phenomena in moving bodies](https://en.wikisource.org/wiki/Translation:Attempt_of_a_Theory_of_Electrical_and_Optical_Phenomena_in_Moving_Bodies/Section_IV), Lorentz considered separate equations of motion for ether in matter and vibrating ions in molecules. Paragraph 39 treats transparent dielectrics. We take up the distinction between matter and medium and choose the following constitutive laws for our mechanical transverse waves.

- Scattering by a point mass on a string motivates the effect of mass. [Georgi, *The Physics of Waves*, Section 9.1.6](https://ocw.mit.edu/courses/8-03sc-physics-iii-vibrations-and-waves-fall-2016/ef731c1b91d77a6db003f6c27e300d25_MIT8_03SCF16_Textbook.pdf#page=222) gives a one-dimensional example. We spread mass over a finite area in two dimensions.
- Give a light-absorbing body and its surroundings separate temperatures with finite heat transfer. In an optical heating model [Ekici et al., 2008](https://doi.org/10.1088/0022-3727/41/18/185501) distinguish two temperatures within a particle, surrounding diffusion and interface heat transfer. We use one temperature inside the body and choose our own constants and time scales.

An `EmbeddedBody` deforms in contact with a finite area, sharing position and velocity with the underlying ether. We omit slip, independent rigid translation and rotation, internal normal modes, gravity and static depressions due to mass alone. A cold dark stationary system stays at rest. Under applied light or force the extra inertia becomes visible in motion. This 2D mechanical observation makes no claim about real electromagnetic fields or the existence of a luminiferous ether.

### Inertia and absorption

Select a material mark and give the contact area containing it nonnegative weights $w_i$ with $\sum_i w_i=1$. This version excludes overlapping bodies. Let $M$ be total mass, $C_b$ heat capacity, $\zeta$ absorption friction and $G$ contact conductance. For original vertex mass $m_i$ and absorption rate $a_i$,

$$
m'_i=m_i+w_i M,\qquad d_i=m_i a_i+w_i\zeta.
$$

Use $m'_i$ for in-plane motion and all transverse modes. Elastic forces, optical stresses, viscosity, bonds and phase come from the existing [deformable medium](../../research/aether-optics/src/elastic.rs). Add mass to assembled nodal mass while keeping the ether’s density $\rho_0/J$ separate. No spring connectivity, reflectance, direction or destination is prescribed for the body.

In an absorption-only substep of length $h$ the velocity $r_{ik}$ of transverse mode $k$ evolves as follows.

$$
r'_{ik}=r_{ik}\exp(-d_i h/m'_i),\qquad
L_{ik}=\tfrac12 m'_i(r_{ik}^2-(r'_{ik})^2).
$$

The body takes heat $L_{ik}\,w_i\zeta/d_i$ and the remainder goes to the ether at the vertex. Both receive zero at $d_i=0$. Simultaneous absorption prevents either from taking the entire flash first. The implementation uses `exp_m1` for small losses. Observation and observer counts never enter this expression.

### Heating and thermal exchange

Reference temperature is $T_0=1$. Body sensible heat is $Q_b=C_b(T_b-1)$. All light absorbed by the body becomes heat. External work through `heat_body` independently tests heat from computation or power. We specify no conversion from body heat to a reply.

$$
\dot Q_b = \sum_{i,k}w_i\zeta r_{ik}^2 + P_{\rm ext}
     - \sum_i Gw_i(T_b-T_i).
$$

Surrounding vertex $i$ receives the opposite of the last heat transfer term. A colder body draws heat in. Advancing a single contact reduces the temperature difference between body and vertex of capacity $C_i$ by the following factor.

$$
\exp\left[-h G w_i\left(1/C_b+1/C_i\right)\right].
$$

Apply this two-body solution across the contact surface and reverse the order in the second half. Relative to simultaneous solution the splitting introduces step-size error. Within the sheet, conduction, cooling to the exterior, thermal expansion, changes in modulus and viscosity, plasticity, bonds and phase relaxation also act. A body exchanges heat with the exterior only through the ether.

`Balance::thermal` includes body sensible heat, with `body_thermal` as a subtotal. The upper bound on heat recoverable as work includes the body term $C_b(T_b-1-\ln T_b)$. `Heat::body_absorption` accumulates light absorbed by the body from the start. `Heat::absorption` counts light directly absorbed by the medium. `released` is net heat from body to medium and is never counted again as system heat generation.

### The instant of removal

In [the implementation](../../research/aether-optics/src/elastic/body.rs) `remove_body` is an open-system operation detaching only the body’s share of mass, absorption, heat capacity and contact. Underlying vertices and bonds stay. Position, velocity, temperature, transverse displacement, internal stress, phase, orientation and time remain unchanged. No shock or farewell flash is added. Writing $\mathbf v_i$ for in-plane velocity, the removed quantities are

$$
\begin{aligned}
\mathbf P_b &= M\sum_i w_i\mathbf v_i,\\
E_b &= Q_b + \tfrac12 M\sum_i w_i\left(|\mathbf v_i|^2+\sum_k r_{ik}^2\right).
\end{aligned}
$$

Squaring the mean velocity would lose relative motion within the contact area. `BodyState` also reports angular momentum, momentum in each mode and heat balance. The body leaves behind heat already given to the medium and the share of the same light carried by the medium itself. We assume no law causing disappearance. We measure propagation **after** external removal.

### Implementation boundaries

| Operation | Physical meaning |
|---|---|
| `ElasticSheet::with_body` | Add a body to a stationary contact area at time 0 after configuring the thermal model |
| `sheet.body([x,y])` | Read laboratory coordinates after motion, heat and last-step absorption work from a material mark |
| `space.body_station` | Create a receiver moving with the mark. Ordinary `space.station` stays fixed in the lab |
| `Station::with_absorbed_energy_threshold` | Decode using actual work absorbed by the body in the selected band and the current waveform at the mark |
| Drop receiver | Readout ends. Body unchanged |
| Stop service | End readout, future replies and external heating at this location. Pending results are lost |
| `space.remove_body` | Remove the body and disable attached receivers. Other receivers and in-flight frames remain |
| `space.fork_simulation` | Copy experimental clock, medium, bodies, all optical modes and waveform bases. Install receivers separately in each branch |

The receiver, body and experimental recorder have different lifetimes. A recorder can measure absorption of a stopped body even while the service never reads the request. These experimental rules leave ordinary delivery and brokers unchanged.

<a id="heat"></a>
## 2. What does a node leave in the surrounding ether?

[`body_lab`](../../prototype/aether-core/examples/body_lab.rs) places only a node’s body without service decoding. Put one body centered at $(10,7)$ on the same 24×14 sheet as before. See [shared settings](../../prototype/aether-core/examples/thermal/body.rs) for coefficients. Values are dimensionless unless indicated.

| Condition | Setting |
|---|---|
| Vertices and time | 25×15 vertices, $\Delta t=0.08$, free edges and two-stage integration |
| Body | $M=4,\ C_b=0.4,\ \zeta=4,\ G=0.08$. Normalize weights $(1-\lvert x-x_b\rvert/2)_+(1-\lvert y-y_b\rvert/2)_+$. In contact with 9 sites on the coarse grid |
| Sheet | Density 1, shear modulus 1, specific heat 0.1, thermal conductivity 0.05, surface cooling coefficient 0.002. Absorbing layer strengthens toward the right edge |
| Thermal response | Expansion coefficient 0.03, modulus factor $1+2(T-1)$, viscosity factor $\exp(T-1)$. Plasticity, annealing, bonds and phase as [before](PHASE_TRANSITION.md) |
| Earlier input | One pulse at each of 0, 8 and 16. External light is confined to $x<6$ and focused on $y=7$. Body emissions follow the contact footprint. Work 0.24 per flash or 0.04 per heat-only input |
| Observation | Center is a 2×2 material region. Rim is the 6×6 region excluding 4×4. Average triangle temperatures by reference area. Rim triangles exchange no heat directly with the body. $p$ is mean central disorder |

### Sixteen time units after the last input

Time 32 from [the time series](../records/body_history.csv). Temperatures are rises from the initial value 1. “No contact” changes only $G=0$, retaining mass and optical absorption. Positive heat flows from body to medium.

| Input | Light absorbed by body | Heat given to medium | Body temperature rise | Center | Rim | Central $p$ |
|---|---:|---:|---:|---:|---:|---:|
| None | 0 | 0 | 0 | 0 | 0 | 0 |
| Heat only, no contact | 0 | 0 | 0.30000 | 0 | 0 | 0 |
| Heat only | 0 | 0.11270 | 0.01825 | 0.00965 | 0.00596 | 0 |
| External light, no contact | 0.03790 | 0 | 0.09474 | 0.01208 | 0.01105 | 0.01516 |
| External light | 0.03779 | 0.02738 | 0.02603 | 0.01679 | 0.01301 | 0.03084 |
| Body emission | 0.34837 | 0.31963 | 0.07186 | 0.03931 | 0.02550 | 0.87146 |

Under external illumination, contact lowered body temperature and raised rim temperature. Even without contact the ether’s own dissipation warms the surroundings under light. The node accounts for only some heating. In the center of the standard system with contact the area ratio reached 1.000698 and background modulus factor 1.03357. Phase and orientation also affect diagonal bond stiffness, so this factor alone cannot determine speed.

Heat changed direction during the run. Under external light at time 4 the body rose by 0.00282 and the center by 0.00431. Cumulative heat from body to medium was **−0.000314**. So far the ether had warmed the body on balance. At time 8 the rises were 0.01773 and 0.00344 respectively and the cumulative value reached **+0.001295**. The integral crosses zero at a different time from reversal of instantaneous heat flow.

Even at the same work of 0.72, emission on the body surface raises local absorption nearly an order of magnitude because emission and absorption overlap. In actual requests and results the emission work itself differs too. These are external input settings. They establish no conversion law between information and physical energy.

### After emission stops

Copy the same history at time 32 and remove the body from one copy only. Supply no further input.

| Prior input | Time | Central rise with body | Central rise after removal | $p$ retained | $p$ removed |
|---|---:|---:|---:|---:|---:|
| External light | 32 | 0.01679 | 0.01679 | 0.03084 | 0.03084 |
| Same | 40 | 0.01447 | 0.01311 | 0 | 0 |
| Same | 128 | 0.00286 | 0.00265 | 0 | 0 |
| Body emission | 32 | 0.03931 | 0.03931 | 0.87146 | 0.87146 |
| Same | 40 | 0.02992 | 0.02487 | 0.71592 | 0.66898 |
| Same | 64 | 0.01296 | 0.00993 | 0 | 0 |

After external light, cumulative absorption by the retained body rose from 0.0377905 at time 32 to 0.0407047 at 128. Residual light continues to be absorbed without new emission. The removed body took away 0.0105127 in energy, including 0.0104136 in sensible heat, $7.394\times10^{-8}$ in in-plane motion and $9.906\times10^{-5}$ in transverse kinetic energy.

After body emission, the first recorded return of central $p$ to zero came at 48.8 with removal and 50.4 with retention. We report the first sample at intervals of 0.8. Both still had elevated temperature afterwards. **Body removal, phase recovery and thermal recovery occur on different schedules.**

<a id="probe"></a>
## 3. The next light through the vacancy

From the branch above apply the same broad probe to $x<6$ at the left edge alone. Work is 0.00017. Use a fresh mode orthogonal to previous light. Earlier light, heat, motion, phase and orientation stay. The probe itself moves and heats the medium.

The **downstream measure** divides work lost by this probe over 32 time units in the absorbing layer at $x\ge19$ by incident work. Integrate site `absorption_power` with the trapezoidal rule. The central strip covers $5\le y\le9$ with half weights on the two edges. “Body” is the probe fraction actually absorbed by the retained body. Here we directly sum work over absorption substeps.

| Prior condition | Body | Full width, stopped | Full width, removed | Central strip, stopped | Central strip, removed |
|---|---:|---:|---:|---:|---:|
| Cold, zero added mass, absorption and thermal contact | 0% | 16.907% | 16.907% | 4.822% | 4.822% |
| Cold, zero absorption | 0% | 16.150% | 16.907% | **5.553%** | **4.822%** |
| Cold, zero added mass | 4.567% | 14.371% | 16.907% | 4.314% | 4.822% |
| Cold, standard body | 4.959% | 13.840% | 16.907% | 4.693% | 4.822% |
| Three heat inputs | 4.943% | 13.856% | 16.908% | 4.683% | 4.805% |
| Three external flashes | 7.795% | **12.719%** | **17.110%** | 4.478% | 5.216% |
| Same, zero thermal contact | 7.784% | 12.739% | 17.127% | 4.482% | 5.210% |
| Same standard system, wait 96 after branching | 5.169% | 13.667% | 16.832% | 4.559% | 4.705% |
| Three body emissions | 5.165% | 13.186% | 16.358% | 4.992% | 5.463% |

[Probe comparisons](../records/body_probes.csv) record fractions from 0 to 1. The full downstream width measures only absorption there. It misses internal dissipation before arrival, reflection, light remaining after the window and work exchanged with the background. Eliminating a body loss need not recover all of it downstream.

**The center alone can brighten while the whole width darkens.** In row 2, cold with mass and no absorption, removal increases full-width reception but dims the central strip. At 49×29 vertices that strip also fell from 5.720% to 4.885%. Mass redistributes waves while absorption dissipates them. Intensity at one site cannot stand for total flux.

**What if heat stays inside the body?** Three heat inputs without thermal contact in `heat_blocked` left the body at 1.3 just before disappearance, yet both full-width and central readings matched the cold disconnected `cold_blocked` to every recorded digit. Temperature changes the surrounding ether while body $M,\zeta$ stay fixed. Allowing heat to escape produced a difference from cold.

**A vacancy retains history.** Removal after external illumination made the central strip 0.394 percentage points brighter than cold removal. After waiting 96 more it was about 0.117 points dimmer. The latter mixes residual light, heat, deformation and differences in structure. We stored no address or route pointing to the vacancy.

With phase transitions disabled the same exposure followed by removal gave 4.761% on the central strip. The cold no-transition `cold_no_phase` gave 4.822%, reversing the direction of the standard exposure effect. Since heat, phase and bond histories differ, light just after disappearance cannot uniquely recover the earlier temperature.

### Check with a different measurement

`FrozenOptics` makes a separate sample copying deformation, density, load-bearing bonds, body mass and absorption at the same instant, then restores reference temperature and stops motion. It sums optical work by direction across triangle edges and diagonal springs, subtracting returning work. The copy leaves the original system untouched.

| After 3 external flashes | Moving downstream absorption, stopped | Same, removed | Frozen net work across $x=19$, stopped | Same, removed |
|---|---:|---:|---:|---:|
| 25×15, $\Delta t=0.08$ | 12.719% | 17.110% | 12.835% | 17.886% |
| 25×15, $\Delta t=0.04$ | 12.733% | 17.129% | 12.836% | 17.888% |
| 49×29, $\Delta t=0.04$ | 13.335% | 17.381% | 13.676% | 18.418% |

Both measurements on both grids agreed on the direction of change. Differences survive freezing temperature and motion during measurement, so heat release from the body alone cannot account for them. Values shift on refinement. This matters for the reception decisions below.

<a id="link"></a>
## 4. Who read the request and whose result returned?

[`body_link`](../../prototype/aether-core/examples/body_link.rs) modulates an actual `Wave` into light on [`SpatialAether`](../../prototype/aether-core/src/spatial.rs) and decodes it from the arriving field. All of this runs inside one process.

1. Place two bodies. In series A starts at $(10,7)$ and B at $(16,7)$. In parallel use $(19,4)$ and $(19,10)$ as before. Positions are initial material coordinates and receivers move with marks attached to the bodies. Both parallel sites also overlap the absorbing layer on the right. Changing arrangement changes distance and surrounding absorption.
2. Release requests $n=1,\ldots,5$ one at a time from the entrance at 0, 32, 64, 96 and 128. Give $x<6$ the same broad velocity distribution each time with work $W=0.00017$. We use no destination, preceding emitter, fault information or retry. There is no startup pulse by default.
3. Each service squares a value decoded from the request band. Only successful readers reply at the start of the **next** interval with the original request ID, result and their own mark. Two readers give two replies. Emit over the contact footprint using default external work 0.24. `--work` changes only reply work. Extra heat defaults to zero and `--heat 0.04` adds 0.04 per emission. `--quiet` disables replies.
4. The requester passively reads reply bands at a massless receiver fixed at $(3,7)$ in the lab. It applies an instantaneous level criterion. We check original ID and square, source, reply ID, hop count, observation step and duplicates. Reading replies never changes the request sequence. The last interval from 160 to 192 only observes responses.
5. Each request and each reply uses an independent band, up to 16 modes. Bands stress and heat the same sheet. Same-band collisions are outside this test. Earlier light persists freely without extraction. Observe the target waveform only within its interval. There is no reread procedure for requests outside the window.

### Decisions by exposure

Over the whole contact surface sum the portion of actual work lost from the request band that entered the body. When exactly one step has passed since the last observation count absorption during both halves. Start at zero. Exclude repeated reads within a step, missed samples, absorption before joining, heating in other bands and computational heat. Total body temperature cannot reveal the request.

A receiver reads at a step only when every condition below holds.

- Work absorbed during observation **strictly exceeds** $fW$. Both receivers use the same fixed calibration. A receiver can compare against a preset absolute amount even when the sender knows no destination.
- Instantaneous level at the mark exceeds 0.01. Level is the norm of the band’s transverse velocity vector divided by the conversion factor 0.005.
- The current waveform demodulates and passes reception policy. We disable attenuation outside the sheet but retain age, hop and related constraints.

The earlier `with_exposure_threshold` integrated squared point level. The new `with_absorbed_energy_threshold` uses units of actual work, so their values cannot be compared directly. Observation starts at emission. Even when `--join` delays it the body acts optically from the start.

### Branching on failure

By default at time 64 after observing request 2, copy the whole system including earlier light and both pending results. `control` continues both, `halt` stops only A’s functions and `gone` also removes A’s body. Stopping A loses any result it had yet to emit. There is no state-transfer instruction to B.

With `--launched` emit the reply at the same time 64 before copying and stopping, then insert request 3. No step intervenes between emission and disappearance. Reply light is still at the source. Even now the medium already carries part of it.

| Moment A disappeared | Energy removed | All absorption at B for request 3 | Until B first decodes | Until B’s result returns |
|---|---:|---:|---:|---:|
| Just before emitting reply 2 | 0.00603079 | 3.66463% | 21.84 | 37.76 |
| Just after emitting reply 2 | 0.10439145 | 4.24139% | 17.36 | 37.76 |

The difference is 0.09836066. Write $h_i$ for unnormalized contact weights on the grid. Then $\sum_i h_i=4$ and $M=4$. Each vertex has base mass 1 and added mass $h_i$. Initial velocity of the new reply is proportional to $h_i$. The fraction of work in the added mass is

$$
\frac{\sum h_i^3}{\sum h_i^2+\sum h_i^3}
= \frac{25/16}{9/4+25/16}=\frac{25}{61}.
$$

The measured difference matched $0.24\times 25/61$. The ether carrying the remaining $36/61$ alone let the requester decode reply 2 from A **2 time units after disappearance**. B held no copy and no pulse replaced the exported energy. A result held only inside the service was lost. A wave already given to the medium kept propagating after its source disappeared.

The time measured here is the first reception threshold crossing on a finite grid from a source of finite width. Dividing center-to-center distance by this time cannot determine propagation speed.

<a id="limits"></a>
## 5. What counts as failover?

Require A alone to read the first 2 requests and to keep reading alone if it continues. After removal require B alone to read the next 3. Call this **handover of new requests**. Separately check whether all results arrived exactly once including work already read. A requester’s result count alone cannot identify the number of internal processors.

### Preset and retrospectively selected values

We started by requiring each body to absorb 1% of incident work. Both series and parallel arrangements duplicated every request during continued operation. Stopping and removing A both gave `**BBB` with results `*BBBB`. A’s result for request 2 disappeared and only the reply from B, already reading the same work, returned. We excluded this from handover.

We then sought conditions with a single reader. At 4% in series continuation gave `AAAAA`. Stopping or removing A gave `AA---`. We chose 3.6% **from the exposures recorded in this failed case** and reran every branch. No transmission specified a node, but the experimenter selected sensitivity retrospectively.

Let $U_{i,n}$ denote the largest accumulated absorption while instantaneous level at the mark exceeded its floor, divided by $W$. This is `usable`. The `body_summary` tool checks that actual decoding in each interval agrees with $U_{i,n}>f$. With one waveform per band we estimate ranges assuming demodulation succeeds above the instantaneous threshold. Reply work and launch time depend only on whether the previous interval decoded, independently of the precise step. Thus the thresholds preserving one sequence satisfy

$$
\max_{\text{observed but unread}} U_{i,n}
\ \le f <\
\min_{\text{read}} U_{i,n}.
$$

Exclude unobserved sites and intervals. A change in decoding changes the next emission. We never extrapolate a sequence beyond its boundary. Rounding affects comparisons exactly at floating-point boundaries. [`keep_lo` and `keep_hi`](../records/body_sequences.csv) give the half-open interval preserving the sequence. Displayed times and energies are rounded.

| Series, 25×15 vertices | Lower bound preserving sequence | Upper bound | Readers |
|---|---:|---:|---|
| Continue | 3.476781% | 5.099141% | `AAAAA` |
| Stop just before emission | 3.466636% | 5.099141% | `AA---` |
| Remove just before emission | 3.466636% | 3.660831% | `AABBB` |
| Remove just after emission | 3.466636% | 3.984791% | `AABBB` |

The three branches before emission agree on about **[3.476781%, 3.660831%)**. With A stopped but still present, B reached only 3.299869% for request 3, below the lower bound needed to suppress B under continuation. B was already absorbing request light. Removing A’s body brought the light already reaching B across threshold. We found no evidence of a new waveguide or fault detector.


### Does it survive time and space refinement?

| Vertices and step | Readers on continuation | Readers and results after stop | Readers and results after removal |
|---|---|---|---|
| 25×15, 0.08 | `AAAAA` | `AA---` / `A----` | `AABBB` / `A-BBB` |
| 25×15, 0.04 | `AAAAA` | `AA---` / `A----` | `AABBB` / `A-BBB` |
| 49×29, 0.04 | `A****` | `A*BBB` / `ABBBB` | `A*BBB` / `ABBBB` |

All at 3.6%, failure just before emission. In the comparison after emission the 25×15 half-step `launch_step` also matched `launched` in readers and results. The half-step handover interval was similar at about [3.476929%, 3.660954%). But on the finer spatial grid **B also read request 2 before A disappeared**. B’s reply 2 arrives even if A’s reply 2 is lost. From the requester alone all 5 appear to succeed once.

Could choosing a slightly different threshold than 3.6% fix it? Assume A alone reads request 1. This fixes the history of request 2 on the fine grid where suppressing B requires $f\ge 3.669453\%$. On the coarse grid, after A alone reads 1 and 2 and loses reply 2, B requires $f<3.660831\%$ to read request 3. The bounds miss by about 0.00862 percentage points. **This arrangement, removal just before emission, reply work 0.24 and one common sensitivity across the two grids are incompatible.** The conclusion remains specific to these conditions, with other geometries, reception laws and the continuum limit open.

<a id="equal"></a>
### What if replies and requests cost equal work?

The standard run used the previous strong pulse as A’s reply at about 1,412 times request work. To test whether handover requires this difference we matched reply work to the request at 0.00017. Placement, 3.6% reception threshold, launch times and body and sheet coefficients stayed unchanged.

**Request 2 differed before any failure.** In every condition A alone reads request 1. Alongside request 2, A emits reply 1 in another band. The only change of input at this point is reply work.

| Grid | Reply work | Usable fraction absorbed at B for request 2 | Readers of request 2 | Ether temperature rise directly under B at time 64 |
|---|---:|---:|---|---:|
| 25×15 | 0.24 | 3.466636% | A | 0.00522747 |
| 25×15 | 0.00017 | 3.296471% | A | 0.00000724 |
| 49×29 | 0.24 | **3.669453%** | A and B | 0.00523204 |
| 49×29 | 0.00017 | 3.471908% | A | 0.00000729 |

Even across bands the same ether heats and deforms. The stronger reply increased the number of readers of another request. This comparison cannot isolate temperature alone.

**Matching reply and request work reproduced the five opening rows of readers and results on both grids.** Comparing just before and after emission at 64 shows no state transfer to B. Even on the fine grid where strong replies had duplicated work, removing A before emission loses only result 2. Removing A after emission lets its reply 2 arrive after disappearance. Stopping alone delivered what was already emitted and left later requests unread.

| Equal reply and request work | B absorption for request 3, stop / removal | Time to B’s next read after removal | Time until B’s reply 3 returns | Time to A’s reply 2 after removal just after emission |
|---|---|---:|---:|---:|
| 25×15 | 3.2965% / 3.6457% | 23.84 | 39.36 | 3.12 |
| 49×29 | 3.4719% / 3.6596% | 21.12 | 39.40 | 3.16 |

All times run from failure. Absorption uses failure immediately before emission and the last column failure immediately afterwards. For this work B’s decode and reply times matched across timings. Post-emission removal gave absorption ratios of 3.6458% and 3.6597% respectively. Reply strength affects decoding times even at identical reader sequences.

On the fine-grid contact surface $\sum h_i^2=121/16$ and $\sum h_i^3=289/64$, giving an exported fraction just after emission of $289/773$. The observed difference in work at disappearance was 0.00006355757, matching $0.00017\times289/773$. **The ether kept carrying the last reply even when the fraction taken away changed.**

Combining `equal_work`, `equal_launched` and the 5 runs beginning with `equal_mesh_`, the common interval preserving sequences was about **[3.471942%, 3.641736%)**. We shared the fine-grid no-failure control. With no failure the same reply is emitted once at the same instant, so invoking emission on either side of branching gives the same physical operation. Agreement on two grids still uses a retrospectively chosen sensitivity. Continuum behavior and margins under noise remain untested.

### Change effects one at a time

Restore standard reply work 0.24. Use the series configuration at 25×15 and 3.6%, with failure before emission and identical body properties for A and B.

| Change | B absorption for request 3 after stop | Same after removal | Readers after removal | Results after removal |
|---|---:|---:|---|---|
| Standard | 3.300% | 3.665% | `AABBB` | `A-BBB` |
| Add heat 0.04 per emission | 3.298% | 3.661% | `AABBB` | `A-BBB` |
| Zero thermal contact | 3.305% | 3.676% | `AABBB` | `A-BBB` |
| Zero added mass on both bodies | 2.683% | 3.312% | `AA---` | `A----` |
| Disable phase transition of the medium | 3.300% | 3.698% | `AAB-B` | `A-B-B` |
| Read only, no replies | 3.296% | 3.646% | `AABBB` | `-----` |

- Removing mass while keeping absorption and thermal contact preserves a difference between stopping and removal. Lightening both A and B also changes B’s own reception.
- With phase transitions disabled, B’s final absorption for request 4 reached 3.60094% but peaked at 3.5977% while enough signal remained at the mark. Total heat absorbed cannot recover earlier information.
- Stopping a silent receiver left B’s absorption identical to continuation on every request. Removing the body changed it. Handover in this arrangement is possible even without reply light changing the medium, but silent receivers send no result back.


### When to inject failure

There are 4 gaps between requests. Keep series layout, 25×15 and 3.6% fixed and cut just before A sends a result. Rows correspond to `early`, `window`, `third` and `late` in order. In every continuation control A alone read and returned all work.

| Last request before removal | Results with body retained and stopped | Readers after removal | Results after removal | Until B next decodes after removal | Until that result returns |
|---|---|---|---|---:|---:|
| 1 | `-----` | `ABBBB` | `-BBBB` | 23.84 | 37.68 |
| 2 | `A----` | `AABBB` | `A-BBB` | 21.84 | 37.76 |
| 3 | `AA---` | `AAABB` | `AA-BB` | 21.20 | 37.76 |
| 4 | `AAA--` | `AAAAB` | `AAA-B` | 20.80 | 37.76 |

Leaving the body eliminated all subsequent readers in each of the 4 cases. With removal the gap in the result sequence followed the failure time. B first decoded sooner with longer histories, but replies wait for the next boundary. User-visible wait for results stayed nearly constant. These 4 comparisons branch from one initial state and give no independent success rate.

### With a different arrangement the remaining body can go dark

Compare B’s absorption for request 3 at the same 1%. In series it rose from 3.576% after stopping to 3.960% after removal. In parallel it **fell** from 3.205% to 3.120%. B read requests before failure in both. At 3.6% in parallel every branch left all 5 requests unread. B’s absorption still fell from 3.030% to 2.950%. No conservation law redistributes a missing body’s work among remaining receivers.


After inspecting the first flash we chose 3.0% for B alone to read initially in parallel, then stopped B (`reverse`). Continuation gives `BBBBB`. Both stop and removal give `BB---` and returned results `B----`. Remaining A’s absorption for request 3 fell from 2.971% on stop to 2.883% on removal. The small parallel asymmetry was observed under conditions including finite grid orientation. We make no inference of spontaneous breaking of vertical symmetry.

### Late receiver entry

In `delayed` place bodies in series from the start and begin reading 12 after each request emission. At 3.6% every request failed. A absorbed 5.105% on the first but could observe only 0.987%. Even after A disappeared, B on request 3 observed 2.232% of input against 3.646% total absorption. The body can bear traces of past absorption without the receiver counting them all as its history. Inserting matter itself mid-run belongs to a later experiment.

### Boundaries as distributed computation

Changes in propagation from mass and absorption, fields left by earlier light and fixed sensitivity all contributed. The experimenter chooses A for failure. The source has no failure information and B learns neither A’s state nor its exposure. We established only that **local physical conditions can change who reads the next request**.

The model assumes a common experimental clock, independent bands, finite observation windows, perfect symbol demodulation and computation complete by the next boundary. We did not measure timing jitter, interference on one band, slow computation or partitions of real hosts. There is no state transfer, retry, deduplication protocol, agreement on liveness or availability guarantee. Missing results and duplicate executions remain visible without external correction.


<a id="replay"></a>
## 6. Reproduction and reading the records

### Bodies and waves

Run from the repository root. Calculation and reduction use only the Rust standard library. `body_lab` lives under `prototype/aether-core/examples` to read shared example settings. It can run alone without linking the usual communications library.

```sh
out=$(mktemp -d)
rustc --edition=2021 -Funsafe_code -Copt-level=2 -Ccodegen-units=1 \
  --crate-name aether_optics --crate-type lib research/aether-optics/src/lib.rs \
  -o "$out/libaether_optics.rlib"
rustc --edition=2021 -Funsafe_code -Copt-level=2 -Ccodegen-units=1 \
  --extern aether_optics="$out/libaether_optics.rlib" \
  prototype/aether-core/examples/body_lab.rs -o "$out/body_lab"
rustc --edition=2021 -Funsafe_code prototype/aether-core/examples/body_summary.rs \
  -o "$out/body_summary"

"$out/body_lab" --drive incident --trace > "$out/tincident.csv"
"$out/body_lab" --drive incident > "$out/incident.csv"
"$out/body_summary" trace "$out/tincident.csv"
"$out/body_summary" probe "$out/incident.csv"
```

- `--drive dark`, `incident` and `local` select darkness, external illumination and body emission respectively. `--heat` adds heat at each input with or without light. `--idle` gives the delay from branching at time 32 until the probe. With `--trace` follow the system for that duration with no probe.
- `--mass`, `--capacity`, `--absorption` and `--contact` set $M,C_b,\zeta,G$ respectively. `--passive` disables thermal expansion and temperature effects on background modulus and viscosity. The separate temperature dependence of phase is removed with `--no-phase`.
- `--refine` halves only the time step. `--grid` halves both vertex spacing and step, preserving body and source dimensions. For $s$ cells per unit length multiply grid times by $s$, masses, heat capacities and input work by $s^2$ and $\zeta,G$ by $s$. Restore time and work to common units on output. See [body settings](../../prototype/aether-core/examples/thermal/body.rs), [sheet settings](../../prototype/aether-core/examples/thermal/medium.rs) and [phase settings](../../prototype/aether-core/examples/thermal/phase.rs).

### Requests and results

Use `out` from above. These commands assume a local toolchain and cached Cargo dependencies, lock versions and fetch no updates. Optimization is confined to the target crate and example.

```sh
cargo rustc -q --locked --offline -j 1 --manifest-path prototype/Cargo.toml -p aether-core --example body_link \
  --config profile.dev.package.aether-optics.opt-level=3 -- -Copt-level=3 -Ccodegen-units=1
prototype/target/debug/examples/body_link --fraction 0.036 > "$out/window.csv"
prototype/target/debug/examples/body_link --fraction 0.036 --launched > "$out/launched.csv"
prototype/target/debug/examples/body_link --fraction 0.036 --work 0.00017 > "$out/equal_work.csv"
"$out/body_summary" link "$out/window.csv" "$out/launched.csv" "$out/equal_work.csv"
```

`--layout serial|parallel`, `--stop a|b` and `--after 1..4` select layout, failure site and last completed observation interval. `--branch control|halt|gone` selects a single branch. To bound cost we ran each `--grid` branch separately and verified all columns except branch name matched up to branching. `--join` delays each reception start by a specified time from emission. `--heat` gives extra heat from reply emissions and similar operations. The requester receives no extra heating.

For reproducibility experimental requests and replies use identical bytes for identical time, request number and emitter. Different `Wave` IDs introduce rounding differences during modulation normalization, so synthetic examples alone fix IDs. Distinct requests and replies have different IDs. Normal `Wave` creation and delivery remain unchanged. Measurements used `rustc 1.92.0-nightly (a454fccb0)`. Final digits and decisions near boundaries can vary by environment.


### CSVs and checks

[Run manifest](../records/body_cases.csv) records 52 commands, row counts excluding headers and SHA-256 of each complete output. Branches from shared states and resolution comparisons mean these are dependent samples. Name files by adding `.csv` to `case` so [the Rust reducer](../../prototype/aether-core/examples/body_summary.rs) groups them under matching names.

| Record | Contents |
|---|---|
| [body_history.csv](../records/body_history.csv) | 150 rows selected from 1,238 across 6 histories at key times, around phase recovery and at branch endpoints. Time 32 at the end of `write` starts both `halt` and `gone` |
| [body_probes.csv](../records/body_probes.csv) | 18 probe pairs. `strip`, `center` and `flank` give full downstream width, center and remainder. `dose` integrates squared level at laboratory $(16,7)$ over time. `static14/19` gives net crossing fractions for the cold stationary sample |
| [body_frames.csv](../records/body_frames.csv) | All 816 rows for 28 communication runs, 68 branches, 6 intervals × 2 sites per branch. Concatenate outputs adding `case`. `round` starts at 1 |
| [body_sequences.csv](../records/body_sequences.csv) | Request sequences for 68 branches. `reads`, `replies` and `results` capture decoding, reply emission and requester decoding respectively. `exclusive_before` and `unique_after` classify readers before and after failure |

**Time and missing values.** `decoded` runs from a request emitted in the interval to first decode. `reply` and `returned` concern the previous interval’s request, reporting whether a reply was sent and time from the original emission. For example in `launched` row `gone,3,A`, `online=0,present=0,reply=1,returned=34`. A boundary emission delivered the result of request 2 sent at 32 at time 66. `first_decode` and `first_result` measure from failure until the remaining site first decodes a **newly issued** post-failure request and its reply first arrives. Time −1 means inapplicable. For `usable`, −1 means outside observation. For `keep_hi` it indicates no success from which to determine an upper bound.

**Heat accounting.** `body_rise` and `host_rise` are distinct temperatures. `modulus` and `viscosity` represent background shear modulus and optical viscosity from mean central temperature. In time series `thermal` gives sensible heat of the medium alone. `mechanical` includes in-plane motion plus strain and structural energies at reference temperature. A missing body has presence flag 0 and zero temperature and heat fields. The time series retains cumulative `absorbed,supplied,released` at removal. In communication tables body-specific columns become zero after removal and `removed` is all exported work. There `absorbed` refers to the request absorption fraction and `body_absorbed` to cumulative work in all bands.

**Energy entering and leaving.** Check the following 3 equations in every time-series row. `removed_kinetic` is exported in-plane motion and `removed_optical` exported transverse vibration. `released` is an internal transfer excluded from the third equation.

```text
body_heat + removed_heat = absorbed + supplied − released
removed = removed_heat + removed_kinetic + removed_optical
error = thermal + body_heat + mechanical + optical + thermoelastic
        + phase_entropy + bath + removed − input_work
```

We can also check the change in error across removal at time 32. Splitting and integration errors remain finite. For the probe after external illumination the larger absolute terminal residual of the 2 branches was $1.409\times10^{-5}$, falling to $3.462\times10^{-6}$ with half steps. Earlier input was 0.72 and the probe much smaller at 0.00017. We integrate losses of the dedicated probe mode directly. At 3.6% in series the largest absolute interval-end residuals were $9.663\times10^{-6}$ under continuation and $7.740\times10^{-6}$ under removal. These balances apply to observed interval ends. They provide no upper bound on propagation error or reception boundary uncertainty.

Physical [unit tests](../../research/aether-optics/tests/body.rs) cover mass, the analytic two-capacity solution, simultaneous per-band absorption, withdrawn momentum and energy, frozen samples and rollback on a failed step. Communication [tests](../../prototype/aether-core/tests/body.rs) cover repeated and missed receiver observations, band reuse, residual light after body removal and receiver lifetime.

```sh
cargo test --offline --locked -j 1 -p aether-optics --test body -- --test-threads 1
cargo test --offline --locked -j 1 --manifest-path prototype/Cargo.toml -p aether-core \
  --test body --example body_lab --example body_link --example body_summary \
  -- --test-threads 1
```
