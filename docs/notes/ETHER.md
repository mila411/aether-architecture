# Phase II. What survived at a dark crossing?

**Cancel two optical displacements at the centre and the medium changes phase there. Illuminate in the same direction to brighten the centre and it returns almost to its original phase.**

After exposure save only the medium’s current state. No separate field stores direction of emission or prior waveforms. Another process attaches four receivers and illuminates once from the centre. Each receiver uses its own clock. The left and right receivers in a horizontally written world, and the upper and lower receivers in a vertically written one, emit again using their own rotation.

At half grid spacing the centre changed phase yet all four receivers stayed dark. With an [amplifier](#glow) using each site’s own rotation, even fine grids produced light without new illumination. The instruments responded to different parts of the same past.

[Run](#run) · [Inheritance](#roots) · [Field](#law) · [Dark crossing](#cross) · [Four emitters](#relay) · [Amplifiers everywhere](#glow) · [Interference recorder](#ring) · [Removing assumptions](#challenge) · [Spatial partitions](#process) · [Data and reproduction](../ether/README.md)

<a id="run"></a>
## 1. Enter one world at different times

Run from the repository root with the Rust standard library alone. No existing transport service, certificate, broker or external connection is needed. Without local Cargo dependency data use [the rustc-only instructions](../ether/README.md#build).

```sh
cargo run --offline --release -p aether-optics --bin ether -- demo
```

`demo` writes `101.0` on a one-dimensional ring. After 240 time units save the field alone, reload and illuminate from the left. After another 120 units illuminate from the right. Finally extract 0.10 heat per site, wait 240 units and read again.

```text
left  heard 101.0   reference separation 3.186409e-4
right heard 101.0   reference separation 2.901548e-4
after cooling and recovery  heard ?????   reference separation 4.551522e-5
```

### Write just an orientation onto a sheet

```sh
e=target/release/ether
lab=$(mktemp -d)
"$e" cross "$lab/sheet" x
"$e" wait "$lab/sheet" 180
"$e" field "$lab/sheet" > "$lab/medium.csv"
cp "$lab/sheet" "$lab/passive"
cp "$lab/sheet" "$lab/active"
"$e" echo "$lab/sheet"
"$e" echo "$lab/passive" 0.055 0
```

Each line starts after the previous program exits. Only the first writer receives `cross` argument `x`. `echo` illuminates the centre. The last line uses the same state with re-emission angle 0. Start a `y` exposure with a different filename. Change `wait` to `wait "$lab/sheet" 180 2` to split space between two child processes.

[`field`](../../research/aether-optics/src/bin/ether/field.rs) lets the experimenter inspect the field without advancing time. Each row of `medium.csv` represents one site. `ix,iy,iz` are material labels and `x,y,z` current coordinates. `density` gives local density, `temperature` temperature, `soft` soft phase fraction and `spin` internal spin density. `q` and `p` are internal displacement and velocity, `w` and `rate` transverse displacement and velocity, `u` the mixed optical coordinate, `d` and `v` material displacement and velocity. Per active positive direction `rest`, `length`, `strain`, `tension`, `power` and `spin_flow` give reference strain, axial length ratio, optical strain, tension, transverse power and spin flow respectively. At the centre `12,12,0` compare `w` and `strain_x`. Neither re-emitters nor the ring reader can access this table.

### Use rotation across the sheet without central illumination

```sh
"$e" amplify "$lab/active" 72 1.4 2
"$e" amplify "$lab/active" 12
"$e" field "$lab/active" > "$lab/saturated.csv"
"$e" amplify "$lab/active" 36
```

`amplify` attaches identical amplifiers at every site and advances for the specified duration. Default gain 1.4, no partition. Start with two partitions, then continue twice in one process. Gain 0 matches ordinary `wait`. Here `soft` counts sites with $m>0.5$. `spin_lost` measures net spin decrease in that invocation. Use `wait` to continue after detaching the apparatus.

### Write distinct symbols on a ring

```sh
"$e" write "$lab/ring" 101.0
"$e" wait "$lab/ring" 240
"$e" inspect "$lab/ring"
"$e" listen "$lab/ring" | tee "$lab/dials.csv" | "$e" decode
"$e" heat "$lab/ring" -0.10
"$e" wait "$lab/ring" 240
"$e" read "$lab/ring"
"$e" expose "$lab/ring" 010.1
"$e" wait "$lab/ring" 240
"$e" read "$lab/ring" right
```

- `write` and `cross` create fresh samples and refuse to overwrite files. `expose` pushes the current rotation again. It need not replace a previous imprint successfully.
- `wait` specifies time units and `steps` a step count. Normally use 12 steps per unit. A closed file never evolves with wall time.
- `inspect` reports laboratory values. `listen` illuminates, updates the field and emits only local records. `decode` reads them from standard input without opening the world file. `read` combines both.
- `read`, `listen` and `echo` save the state after measurement. Copy the file beforehand to make controls. `heat` adds or removes heat per reference volume. Phase moves on the next evolution.

[Command implementation](../../research/aether-optics/src/bin/ether/main.rs) · [Storage format](../../research/aether-optics/src/ether/snapshot.rs) · [Independent decoding](../../research/aether-optics/src/bin/ether/dials.rs)

<a id="roots"></a>
## 2. What survives from Phase I?

In an [earlier experiment](EXCHANGE.md#finding) both observers agreed on the answer in all 32 pairs, yet in 10 pairs they agreed on a past that never occurred. Transmitting a decision through light and preserving its grounds need separate mechanisms.

We change where observation memory resides. Between writer departure and reader arrival only [`World`](../../research/aether-optics/src/ether.rs) exists. Every site holds the same variables. The update law has no knowledge of former emitters, mirrors, clocks or recording surfaces. Motion, temperature, deformation and structure can retain history in current values. The experimenter selects where to attach instruments at observation and what constitutes one symbol.

| Phase I evidence | Treatment in this world |
|---|---|
| [Nine times during rotational concentration](../exchange/growth.csv) and [11 times with uncommanded emission](../exchange/birth.csv) | Adopt `matter::Site` and its internal springs. On 193² with added effects off, compare A and B spin densities and light energy directly. Maximum absolute difference over 20 times and 60 values is at most $5.02\times10^{-14}$. [Concentration](../ether/growth.csv) · [Emission](../ether/birth.csv) |
| [Temperatures on phase cycling](../records/phase_spinodals.csv) | Keep local free energy at zero mixing, mobility and coexistence temperature. All six combinations varying hold and step agree in first upward and downward crossings. [Recalculation](../ether/cycle.csv) |
| [Deformation after light](../records/shape_memory.csv) and [annealing](ANNEALING.md) | Separate elastic displacement and the stress reference. On the new grid only longitudinal reference strain on each axis evolves. We omit direct conversion from old triangular element deformations. |
| [Stationary interface optics](MATERIALS.md) and [medium wind](FLOW.md) | Check reflectance on the less elastic side, comoving clocks and laboratory speed. [Interface](../ether/interface.csv) · [Uniform translation](../ether/drift.csv) |
| [Time reversal](../exchange/reverse.csv) and [central cancellation](THREADS.md#flash) | Keep a reversible limit distinct from reversal with dissipation. Separate central displacement, velocity, internal tilt and link strain. [Tests](../../research/aether-optics/tests/ether.rs) · [Crossing](../ether/dark.csv) |

The first two rows check preservation of **the same hypotheses** across implementations. No target waveforms or reference data are written back into the grid. Degrees of freedom in `ElasticSheet` and `matter::Lattice` lack a one-to-one correspondence. This world derives forces and structural change from one energy and structural entropy. The previous worlds remain available for comparison.

### Historical material and extensions

- From [MacCullagh on crystal reflection and refraction, section 1](https://upload.wikimedia.org/wikipedia/commons/6/68/The_collected_works_of_James_MacCullagh_%28IA_collectedworksof00maccrich%29.pdf#page=163) and [Darrigol’s equations, p. 3](https://seminaire-poincare.pages.math.cnrs.fr/darrigolpoin.pdf#page=3) borrow elasticity in the curl of displacement. On an isotropic plane restricting displacement to $(0,0,w(X,Y))$ gives $|\nabla\times(0,0,w)|^2=|\nabla w|^2$. This supplies the free-light term. Even in three dimensions light remains a scalar, limiting polarisation.
- [W. Thomson, *On Vortex Motion*, 1868, section 1](https://doi.org/10.1017/S0080456800028179) inspires the question of medium motion playing the role of matter. [Spheres and jelly in the 1884 light lecture](https://sourcebooks.fordham.edu/Mod/1884kelvin-light.asp) suggest coupling internal oscillation to the surroundings. The vortex paper assumes a frictionless incompressible fluid. Our model permits compression and friction. We also measure internal rotation and fluid vorticity separately.
- [Allen and Cahn on boundary motion](https://doi.org/10.1016/0001-6160(79)90196-2) and [Penrose and Fife on temperature and phase thermodynamics](https://www.sciencedirect.com/science/article/abs/pii/016727899090015H) are later additions. Omit direct gradient energy for phase interfaces. Light, motion and heat couple neighbours.
- Apply [Gabor’s Nobel lecture, figure 2](https://www.nobelprize.org/uploads/2018/06/gabor-lecture.pdf#page=3) on recording interference and reading it with other light to the medium itself. We distinguish a relation between two emissions. General images or wavefronts remain outside this reconstruction.

These sources span different times and conditions. We choose the mixed coordinate, local springs, thermal exchange, angles and sensitivity below. There is no prescribed relativistic clock correction or ruler contraction.


<a id="law"></a>
## 3. Evolve a world from the state at one site

Use a periodic material lattice. `[n,1,1]` gives a ring, `[n,m,1]` a sheet and `[n,m,l]` a volume. Active axes have at least three sites. Units are dimensionless. Unless stated otherwise density and energy refer to reference volume.

| [`Cell`](../../research/aether-optics/src/ether.rs) value | Role |
|---|---|
| Internal displacement $\mathbf q=(x,y,z)$ and velocity $\mathbf p$ | Use $x,y$ rotation as clock and tilt $z/\sqrt{x^2+y^2}$ as optical reading. Spin density is $xp_y-yp_x$. |
| Transverse displacement $w$ and velocity $\dot w$ | Carry light. Apply force to internal motion and receive its reaction. |
| Material displacement $\mathbf U$ and velocity $\mathbf v$ | Material label $\mathbf i$ has laboratory position $h\mathbf i+\mathbf U_i$. The sites carrying light and clocks themselves move. |
| Reference strain $r_a$ per positive axis | Shift of a spring’s stress-free reference that may persist after relaxation. One per shared link. |
| Excess heat $H$ and soft phase fraction $m$ | $T=T_b+H/C>0$. Below bath temperature $H<0$. Bound $0\leq m\leq1$. |

### Energy and forces

Let $s=|\mathbf q|^2$ measure internal size and $u=w-gz(x^2+y^2)$ be displacement seen by optical springs. Site energy is

$$
E_i=\frac{|\mathbf p|^2+\dot w^2+M|\mathbf v|^2}{2}
+\frac{s}{2}[1+\beta s(s-2)]
+A m^2(1-m)^2+ S T_*m+H .
$$

For one link to the positive neighbour $j=i+\hat a$ set $D f=(f_j-f_i)/h$, $\mathbf Y=D\mathbf U$, $L=1+\lambda Y_a$ and $B=c^2[1-\chi(m_i+m_j)/2]$.

$$
E_{ij}=\frac{b^2}{2}\left(|D\mathbf q|^2+\xi(Ds)^2\right)
+\frac{B}{2L}(Du)^2
+\frac{K}{2}\left(|\mathbf Y-r_a\hat a|^2+\frac{r_a^2}{8}\right).
$$

Count each link once. Sum sites and links, multiply by $h^D$ and add net heat released to the bath to obtain `Balance::energy()`. The light column includes the entire mixed spring. Local internal tilt alone can increase it.

[Dynamics](../../research/aether-optics/src/ether/dynamics.rs) use negative gradients with respect to position. Differences in optical tension $B\,Du/L$ yield $\ddot w$. This returns $-g(x^2+y^2)\ddot w$ to internal $z$. Material longitudinal stress gains $-\lambda B(Du)^2/(2L^2)$. Light pushes the medium and stretching changes optical tension for subsequent light. No branch commands reflections or destinations.

Read local density as $M/\det(I+D\mathbf U)$ from the forward-difference deformation gradient. Project onto active axes on sheets and lines. This small-deformation model with axial stretches lacks invariance to arbitrary large rotations. Light has unit inertia per reference volume. Material translation uses $M$.

### From light to structure and from structure to heat

Sum over every link touching a site to obtain

$$
P_i=\sum_{j\sim i}\frac{\chi c^2}{4L_{ij}}(Du)^2
$$

During one step the gradient moving the phase is

$$
F'_i=2A m(1-m)(1-2m)+S(T_*-T)-P_i.
$$

$P_i$ depends on **the difference between the two ends** of an optical link. It can remain nonzero with $w$ always zero at the centre. Try $m'=\operatorname{clip}_{[0,1]}(m-\Delta t\,\mu F'_i)$. Since phase changes also change optical springs, use $V(m)=A m^2(1-m)^2+S T_*m$ to compute

$$
Q=V(m)-V(m')+P_i(m'-m),\qquad
\Delta\mathcal S=C\log\left(1+\frac{Q}{CT}\right)+S(m'-m)
$$

Return $Q$ to heat. A negative value draws on local sensible heat. Halve the change until it respects the absolute temperature floor and $\Delta\mathcal S\ge0$. Since $B$ is linear in $m$ at both ends, simultaneous endpoint updates count optical work once. Near coexistence the optical term is tiny beside latent heat. Factor the quartic difference and evaluate the linear term of the logarithm separately from the remainder.

### Dissipation, cooling and residual deformation

- Diffuse differences of optical and material velocities between neighbours. Mean endpoint temperature $\bar T$ scales coefficients by $2\bar T/(1+\bar T)$. For velocity component $v$, inertia $I$ and symmetric weights $a_{ij}=\Delta t\,\nu_{ij}/h^2$ use $\Delta v_i=\sum a_{ij}(v_j-v_i)$. Local heating is $I[\sum a_{ij}(v_j-v_i)^2-(\Delta v_i)^2]/2$. The subtraction prevents excess heat at finite step.
- Multiply $p_z$ by $e^{-\gamma\Delta t}$ and add the kinetic energy lost to local heat. This friction spares in-plane rotation directly and helps clocks persist.
- Heat diffuses to neighbours and each step sends $\Delta t\,\kappa H$ to the external bath. Bath entropy change is heat received divided by $T_b$.
- Relax $r_a$ in proportion to the excess of the magnitude of $K(Y_a-9r_a/8)$ above $\sigma_y/\bar T^2$. The hardening spring coefficient is $K/8$. Return lost spring energy equally to both ends. Below-yield offsets can persist after heat and motion subside.

### Constants and numerical update

| Part | Defaults |
|---|---|
| Phase I internal motion | $c=1,\ b=0.3,\ \beta=0.5,\ g=0.4,\ \xi=0$ |
| Local phase term | $A=0.0003,\ S=0.0025,\ T_*=1.08,\ \mu=400$ |
| Added light–matter coupling | $\chi=0.55,\ M=4,\ K=1,\ \lambda=1$ |
| Diffusion and friction | Light 0.12, matter 0.20, heat 0.04, $\gamma=0.36$ |
| Heat and deformation | $C=1,\ \kappa=0.05$, relaxation rate 0.07, $\sigma_y=0.0001$ |
| External bath | `Constitution::default()` uses 1.00. The three instruments use coexistence temperature 1.08. |

The first rows correspond to [internal motion](EXCHANGE.md#law) and [phase transition](PHASE_TRANSITION.md#law). The rest let those effects coexist. Observations do not uniquely determine these settings.

Update dissipation and structure at fixed position, then advance position half a step, force one step and position half a step. The reversible part is second order. Splitting with dissipation is generally first order. Precheck linear stability and diffusion weights. Check finite values, thermal positivity, axial collapse and local volume at commit. These tests offer no unconditional nonlinear stability guarantee. Failed steps never commit.

[Tests](../../research/aether-optics/tests/ether.rs) cover force differences, local internal angular momentum balance, time reversal, step refinement balances, compression, inversion and rollback on bad input. Light alone cannot start the completely still internal axis $\mathbf q=\mathbf p=0$. Prepare uniform rotation for this instrument.


<a id="cross"></a>
## 4. The dark crossing changed more

Use 25×25 sites with $h=1$ and $\Delta t=1/12$. Initially all have $\mathbf q=(1,0,0)$ and $\mathbf p=(0,\sqrt{1-\beta},0)$. Put two vertical three-site emitters 3 left and right of centre. Rotate each velocity by 0.84 radians in the plane of its rotation tangent and internal $z$ axis. `Cell::tip` exchanges angular momentum with the exterior. Local kinetic energy agrees before and after. Leave $w,\dot w$ untouched.

| Writing | Peak central $\lvert w\rvert$ | Peak central $\lvert\dot w\rvert$ | Peak $\lvert Du\rvert$ from centre to right | Central $m$ at time 180 |
|---|---:|---:|---:|---:|
| One side only | 0.02373 | 0.01723 | 0.01669 | 0.00000563 |
| Both, same direction | 0.04738 | 0.03383 | 0.02214 | 0.00000570 |
| Both, opposite directions | $1.50\times10^{-17}$ | $3.16\times10^{-18}$ | **0.03600** | **1.00000** |

In the [time series](../ether/dark.csv) with opposing light, central $m$ goes from 0.494 at time 11 to 0.502 at 12. By 180 the central temperature returns to 1.08000093. Two sites horizontally away $m=1$, while two sites vertically away $m=0.00001496$.

In a symmetric arrangement reflection and optical sign reversal cancel transverse displacement and internal tilt at the centre. Neighbouring sites moving oppositely can still have a large difference. Since link energy acts on phase, **the eye at a site can see nothing while the medium there receives something**. Total optical energy stays positive even with opposite signs. Mechanical flow and reference strain arise too. Their role in readout needs further controls.

<a id="relay"></a>
## 5. Four re-emitters with no record of the exposure

[`relay::interrogate`](../../research/aether-optics/src/ether/relay.rs) knows the present field and the placement of instruments about to be attached. It receives no writing direction.

1. Tilt the centre of the resumed sheet by 0.055 radians as a direction-neutral probe.
2. Attach identical detectors at four sites 2 above, below, left and right of centre. Each uses a [`Clock`](../../research/aether-optics/src/matter/clock.rs) to count its own $x,y$ rotation.
3. On the first step reaching $2/3$ turn, if local $z/\sqrt{x^2+y^2}$ falls below $-10^{-4}$, tilt that site’s own velocity by 0.44 radians once. No decision value passes to any other site.
4. Farther sites read peak absolute tilt from 1.2 to 2 turns of their own clocks.

We chose threshold and timing after inspecting pilot waveforms. The experimenter also assigns roles and starts observations together. Which circuit responds and how far light travels emerge during the run.

### Which way did light emerge?

| Previous operation and current state | $+X$ | $-X$ | $+Y$ | $-Y$ |
|---|---:|---:|---:|---:|
| Horizontal exposure | Fire | Fire | Wait | Wait |
| Vertical exposure | Wait | Wait | Fire | Fire |
| Horizontal, only phase copied into another uniformly rotating specimen | Fire | Fire | Wait | Wait |
| Horizontal, only phase reset | Wait | Wait | Wait | Wait |
| Horizontal, no probe | Wait | Wait | Wait | Wait |
| Horizontal, early probe at time 60 | Fire | Wait | Wait | Wait |

“Wait” means no re-emission operation. Internal rotation continues. In [tilts and responses for 20 cases](../ether/cross.csv) the standard pair fired even after erasing residual light alone or resetting internal rotation to preparation values. Transferring phase only in the central 5×5 left all four silent.

### Two horizontal emitters, stronger reception vertically

Probing at time 180 after horizontal writing gave left and right tilts $-1.93,-1.91$ and upper and lower tilts $+2.24,+2.24$ in units of $10^{-4}$. After response, horizontal receivers moved more at distance 3, vertical receivers at distances 4–10. At distance 5, averaging peaks over each axis’s two sites gave 0.00187 horizontally and 0.00352 vertically.

Measure optical work independently of receiver motion. Define positive link power by

$$
J_w=-\frac{\dot w_i+\dot w_j}{2}\frac{B\,Du}{L}
$$

Take outward flow across a square of half-width 5 as positive. Integrating for 16 units from the probe gives net work $3.94\times10^{-4}$ through left and right and $5.83\times10^{-4}$ through top and bottom. Disabling re-emission gives $2.73\times10^{-6}$ and $3.17\times10^{-6}$. This counts only work by tension in $w$. Internal springs and the medium also transport energy.

**History alone cannot explain all this bias.** Both sites actually fired at step 71 after central illumination. A [fixed-time control](../ether/timing.csv) applies these two operations externally at the same sites and step. On the original specimen the whole state at 16 matched the local-decision trial byte for byte.

| Timed operation following the same probe | Vertical / horizontal work |
|---|---:|
| Fresh uniform rotation, one side fires | 0.664 |
| Fresh uniform rotation, left and right fire oppositely | 0.391 |
| Fresh uniform rotation, left and right fire the same way | 1.203 |
| Transfer only the original structure to uniform rotation and fire both the same way | 1.460 |
| Transfer that structure rotated 90° and fire the same pair in the same direction | 0.561 |
| Keep the entire previous state and fire both the same way | 1.479 |

Two-beam interference biases even a fresh sheet. Adding an earlier phase pattern can change which direction carries more work. This intervention separates what activates the instrument from what transports its emission. Only the experimenter can transfer state between specimens.

<a id="glow"></a>
## 6. Rekindle the past without another probe

The four-site instrument required a person to select positions, clock readings and sensitivity. Remove those choices. At 180 time units after the writer leaves, attach **the same amplifier to every site**. Leave the centre dark. Each amplifier receives only its own internal displacement and velocity. The experimenter sets attachment time, removal time and gain.

### Spend local rotation

The [amplifier](../../research/aether-optics/src/ether/amplifier.rs) and rotation-tilting rule are our inventions. After one free step let in-plane radius be $r=\sqrt{x^2+y^2}$, tangent speed $v_t=(xp_y-yp_x)/r$ and axial speed $v_z=p_z$. Hold displacement fixed and apply only this local operation.

$$
\dot v_t=-G r^2 v_t v_z^2,\qquad
\dot v_z=G r^2 v_z v_t^2.
$$

Since $R^2=v_t^2+v_z^2$ remains constant, the exact solution multiplies the ratio $v_z/v_t$ by $\exp(G r^2R^2\Delta t)$ while preserving velocity signs and combined length. Radial velocity stays fixed. Do nothing if any of $r,v_t,v_z$ vanishes. The apparatus writes no light or heat directly. It preserves internal kinetic energy while transferring angular momentum to its support. Support motion and control cost remain outside the calculation.

Uniform rotation initially gives $r=1,v_t^2=0.5$. For small $v_z$ this operation alone has growth rate $G/2$ against axial friction rate 0.36. Compare balance at $G=0.72$ with gains 1 and 1.4. The estimate omits neighbour coupling, restoration, optical conversion and depletion of spin. It gives no grid-wide critical gain.

### Alternative pasts of one specimen

Save the sheet after horizontal writing. From that instant vary instrument settings and retained traces. With different orientations and initial states we [test 24 cases](../ether/glow.csv). Count time since attachment. Default gain is 1.4. The light column includes mixed spring energy, so measure transverse motion separately by $I_w=\int\sum_i\dot w_i^2 h^2/2\,dt$. This integrates energy over time and differs from total energy released.

| State and operation at attachment | Light at 72 | $I_w$ through 120 | Soft area at 120 |
|---|---:|---:|---:|
| Original, no instrument | $3.94\times10^{-6}$ | 0.000323 | 25 |
| Original, gain 1 | 0.0000162 | 0.0151 | 25 |
| Original, default gain | **0.760** | **9.162** | **625** |
| Phase alone copied to uniform rotation | 0 | 0 | 25 |
| Erase both light and internal axial motion | 0 | 0 | 25 |
| Disconnect internal motion from light at attachment | $3.67\times10^{-6}$ | 0.000332 | 617 |

With default gain optical energy rises from $1.084\times10^{-5}$ to 0.760 at 72 and falls to 0.0561 at 120. Spin falls from 440.53 to 236.59 and heat passed to the bath totals 111.20. **Tiny motion draws on rotation prepared across the sheet to make new light.**

Removing phase still gives $I_w=10.21$. Transferring $w,\dot w$ alone to uniform rotation gives 13.89 and transferring internal $q_z,p_z$ alone gives 13.17. Either suffices. Remove both and $q_z=p_z=w=\dot w=0$ persists even with phase, deformation, heat and in-plane rotation. Different coefficients alone cannot stretch a resting optical spring. **Phase alone suffices for the later probe. An unilluminated amplifier needs a seed of motion.**

### How much is evidence of history?

At two opposite sites 5 from centre take half the difference in internal displacement $q_z$, square it and integrate over time. Denote the horizontal pair by $D_x$ and the vertical by $D_y$. This laboratory aggregate never enters amplification.

- With horizontal writing all 625 sites reach $m=1$ at time 84. Increments **from then** to 120 are $D_x=0.866$ and $D_y<10^{-25}$. Orientation persists in motion after the phase pattern disappears. Vertical writing exchanges the axes. Same-sign horizontal writing makes strong light with both differences near zero. The detector depends on reflection symmetry.
- Even after optical decoupling, amplification of residual axial motion gives $D_x=2.65$ at 120. An internal displacement difference alone cannot establish passage of new light.
- Tilting a single site on an unwritten sheet by $10^{-6}$ radians gives $I_w=1.94$. Add 0.01 radians at the vertical observer on a horizontally written sheet and $D_y=0.927$ exceeds $D_x=0.469$. Amplification cannot select the origin of a trace.
- Halving the step changes $I_w$ from 9.16 to 9.27 and relative energy error at 120 from $1.69\times10^{-4}$ to $4.21\times10^{-5}$. Absolute error in the coarse run is about 0.053, comparable with the final light column. We measure light directly. Even on [three fine grids](../ether/sheet.csv) where the four-site apparatus fell silent, $I_w$ ranged from 9.21 to 9.77. Light at 120 ranged from 0.081 to 0.120, leaving waveform convergence open.

<a id="ring"></a>
## 7. A recorder that writes a little every time it reads

[`Recorder`](../../research/aether-optics/src/ether/recorder.rs) places crossings every 32 sites on an uninterrupted ring. The first three carry actual written templates `.01`. Then come 1–256 user symbols. No walls or independent records separate groups of 32. All sites communicate across periodic boundaries.

| Symbol | Two emitters at distance 4 on either side of the crossing |
|---|---|
| `.` | No intervention |
| `0` | $+0.60$ radians on both sides |
| `1` | Left $+0.60$ and right $-0.60$ radians |
| `?` | Appears only for an abstention |

Reading from the left tilts the site one left of the crossing by 0.055 radians. The site one right receives. Record 12 tilts every 1/8 turn by each local clock. The [decoder](../../research/aether-optics/src/ether/recorder/eye.rs) takes adjacent differences of each waveform and uses RMS distance between difference waveforms. For minimum template distance $d$, abstain everywhere if $d<10^{-4}$. Assign a template symbol only within $0.45d$ of that template. A stopped or reversed clock never invents a blank symbol.

Read [all 16 four-digit patterns](../ether/series.csv) at default settings from separate left and right copies. All four digits agreed in all 32 readings. `demo` rereads one specimen after changing direction, a different protocol. Neither known-condition test estimates reliability for arbitrary lengths or repeated writes.

| Operation on a specimen carrying `101.0` | Reading after 240 time units unless specified |
|---|---|
| Original, phase alone transferred, residual light removed | All `101.0` |
| No probe, phase erased, template phase alone erased | All `?????` |
| Replace only phase by that from a different word `010.1` | `010.1` |
| Keep message and exchange only the phase of templates 0 and 1 | **`010.1`** |
| Transfer only central site phase at each crossing | `?????` |
| Transfer phase at each centre and two sites to either side | `101.0` |
| Read strongly at 0.60 radians, wait 240 and read from the other side | `?01.0` |
| Remove 0.10 heat at each site, wait 240 and read | `?????` |
| Re-expose that cooled specimen to `010.1` and wait 240 | `010.1` |
| Add 0.10 heat at each site, wait 240 and repeat exposure as above | `?????` |

Separate [intervention results](../ether/controls.csv) and [records available to the reader](../ether/traces.csv). Even when cooling and heating yield the same output, summed $m$ across 256 sites is about 0.00140 after cooling and 256 after heating. Read failure can have different causes. Swapping templates gives the same text another meaning.

Even a standard weak read gives $\sum_i|m_i^{\rm after}-m_i^{\rm before}|$ about 0.0652, rising to about 23.51 at 0.60 radians. Phase also relaxes naturally. A control waiting for the same clock operation without illumination gives about 0.00523.


<a id="challenge"></a>
## 8. Assumptions that broke

### Is phase transition required for recording?

In [single-coefficient ablations](../ether/assumptions.csv) either stopping phase motion or removing optical contrast $\chi$ prevented reading `101.0` at 240. Yet **zeroing the barrier $A$ between phases still permitted reading at bath temperature 1.08**. Here bath and coexistence temperatures coincide. Once light and excess heat leave, there is no local slope restoring $m$ to a preferred value. At 1.07 all sites reached $m=0$ in the same span and reading failed. A specimen retaining the standard barrier remained readable there.

Removing optical pressure on the medium or reference strain relaxation also left this word readable. **Retaining a phase trace, having two stable regions and requiring mechanical deformation for recording are three separate propositions.**

### Can light reach a reader once an emitter forms?

Give nearly uniform rotation on the same 97² initial grid two small peaks and uniform $p_z=0.008$, then leave it alone. [At time 40](../ether/free.csv) A’s spin densities are 0.94824 for the reversible case and 0.94855 with all effects.

| Effects | Optical energy at 40 |
|---|---:|
| Earlier internal springs only | $3.088\times10^{-4}$ |
| Add recoil of medium | $3.088\times10^{-4}$ |
| Earlier springs plus optical viscosity alone | $2.501\times10^{-4}$ |
| Earlier springs plus $p_z$ friction alone | $1.606\times10^{-9}$ |
| All effects | $3.322\times10^{-10}$ |
| All effects with half step | $3.351\times10^{-10}$ |

Friction removed the tilt motion generating light before rotation could concentrate. We measured optical energy directly in the field. Total energy residual is a separate quantity. Relative total energy error with all effects was $-3.30\times10^{-6}$ and fell to $-8.68\times10^{-7}$ at half step.

### What survives grid refinement?

In [one dimension](../ether/mesh.csv) hold length 32 and kinetic energy transferred to internal $z$ at emission fixed. Use three launch profiles identical on the baseline grid and reduce spacing from 1 to 1/4. All cases gave a soft central phase for opposite light and nearly original phase for same-sign light. Total length with $m>0.5$ under opposite launch ranged from 6.25 to 8.50. We have no converged length.

In [two dimensions](../ether/sheet.csv) hold physical width 25, integrated initial axial kinetic energy 0.83174 and receiver locations fixed. Refine illumination too and measure which sites meet the same response rule.

| Grid | Central $m$ | $m$ at horizontal distance 2 | $m$ at vertical distance 2 | Sites reaching the local tilt threshold |
|---|---:|---:|---:|---|
| 25², reference | 1 | 1 | 0.000015 | Left and right |
| 50², profile 1 | 1 | 1 | 0.000034 | None |
| 50², profile 2 | 1 | 1 | 0.000028 | None |
| 50², profile 3 | 1 | 1 | 0.000021 | None |

Left and right responded with half the time step on 25² or with the sheet extended to 33² at unchanged spacing. Spatial refinement requires choosing how two beams fill the gaps between original sites. **This emitter fits a particular discrete aether. Its operation in a continuum limit remains open.**

### Can an insider sense uniform wind?

In [interface tests](../ether/interface.csv) stop internal rotation and structural changes and launch a prepared packet at the interface of shear moduli 1 and 4/9. Reflected energy fractions at $h=1,1/2,1/4$ were 3.9352%, 3.9838% and 3.9960%. The [Phase I steady solution](MATERIALS.md) gave 3.9991% and the normal-incidence continuum prediction is 4%. Incident waves differ across the tests.

Moving a uniform medium at $-0.2,0,+0.2$ gives laboratory optical energy centroid speeds at $h=1/4$ of 0.79978, 0.99978 and 1.19978. [Carrying the recorder at the same speed](../ether/drift.csv) changes 96 local tilts from rest by at most $7.46\times10^{-17}$. All three read `101.0`.

In material coordinates adding the same translation to every $\mathbf U$ leaves neighbour differences unchanged. Viscosity also sees velocity differences. Detectors travel with the medium. This explains invisible wind under these conditions within the dynamics. Independently moving instruments and the physical relativity principle lie beyond the result.

<a id="process"></a>
## 9. Keeping one field across partitions

The [partitioner](../../research/aether-optics/src/ether/ring.rs) divides the final active axis into contiguous intervals. Each [independent child](../../research/aether-optics/src/bin/ether/workers.rs) receives only its own share at startup. Exchange one layer with each neighbour twice per step, before thermal, viscous and structural updates and again before forces. The parent relays boundaries and reassembles the domain at the end. Interior operations follow the serial order. Only summing total heat given to the bath can introduce order-dependent rounding.

Partition `wait`, `steps` or `amplify`. Pass amplifier gain once at the start and use local variables alone at the end of each site update. Illumination and observation start from a reassembled state. This synchronous local calculation has a parent holding the domain. It omits network recovery and independent real-time synchronisation. Processes know grid neighbours. Light sources know no optical destination.

[Saved files](../../research/aether-optics/src/ether/snapshot.rs) contain version, dimensions, spacing, material, 19 floating-point values per site and a corruption check, totalling $224+152N$ bytes. Omit time, cumulative heat loss, symbols, transmission history, template positions and observer answers. Elapsed time and bath balance restart at zero for each segment. `freeze` saves internal state directly and offers no confidentiality or forgetting guarantee.

Create a sibling file suffixed `.pending` exclusively during writes. Sync verified state before replacing the main file. If interruption leaves a partial file, check for another live writer before moving it aside. No automatic recovery adopts `.pending`.

### Limits of this world

The [earlier transport system](../../ARCHITECTURE.md#transport) retains `Wave`, delivery deadlines, capture and retransmission for comparison. This instrument sends no results into them. `World` contains the medium and its evolution. We design instrument placement, external actuation torque, reader decisions and a common start. Earlier triangular elements, full polarisation, thermal fluctuations and all independent body motion remain outside a single unified derivation.

Phase II supplies a reproducible example in one discrete world where **a place that seemed untouched by light responds differently to the next light and another part of the medium emits in response**. Even on the same recording surface, observers with different sensitivities, templates or resolutions need not experience the same past.
