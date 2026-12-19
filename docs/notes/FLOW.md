# Aether wind from communication and the drag on later light

Emit once, then let time pass with neither sender nor receiver present. Follow the flow around the lower left region adjoining the source. Its circulation reverses between times 2.8 and 5.2. So does circulation on the lower right. Emission has moved the carrier of light itself.

This aether is a two-dimensional elastic body that tends to recover its shape. **We saw local circulation and transient rotation. We found no vortex in which the same patch of material kept turning one way throughout observation.** Later light carries a trace of when it crossed this field. Near the threshold even the site of reception changes.

**Reversing the emission order of four sites reverses the small orbit traced by a material point at the center.** At spacing 4, over the last eight cycles, the central point winds about eight times around its mean position. The net change in orientation of the surrounding patch is less than 0.003 degrees on a 49×29 grid. See observation 7 and the [trajectory summary](../records/flow_turns.csv).

- [Uniform wind](WIND.md) imposes a velocity and measures directional differences in light speed.
- [Material motion](MOTION.md) and [heating](DISSIPATION.md) study how light moves a sheet and how both light and motion become heat.
- Here all injected work enters through light. We measure how local velocity carries subsequent light on the same sheet with [temperature-dependent properties](THERMAL_FEEDBACK.md), [cooling](THERMAL_EQUILIBRIUM.md) and [thermal fluctuations](THERMAL_FLUCTUATIONS.md). Only calibration imposes uniform initial velocity.

This numerical experiment postulates a medium in digital space. Time, speed, temperature and work have dimensionless model units. They have no assigned conversion to seconds or request counts on a network.

## Two experiments to try first

With dependencies already available, run these small examples at the repository root. No destination or external service configuration is required.

```sh
cargo run -q --offline --locked -j 1 --manifest-path prototype/Cargo.toml -p aether-core --example flow_lab -- --idle 8 > pulse.csv
cargo run -q --offline --locked -j 1 --manifest-path prototype/Cargo.toml -p aether-core --example flow_summary -- motion pulse.csv
cargo run -q --offline --locked -j 1 --manifest-path prototype/Cargo.toml -p aether-core --example flow_link -- --wait 4 --join 12
```

The first example records wind after a flash. In `pulse.csv`, `gamma_ll` and `gamma_lr` give left and right circulation. `swirl_ll` and `swirl_lr` measure swirling strength from each region's mean velocity gradient. The last example emits from A at time 0, waits 4, then sends a synthetic `Wave`. Two receivers join 12 time units after transmission. An empty `decoded` means the frame went unread in this observation window.

Match `case` in the [case list](../records/flow_cases.csv) with each table below. Pass `arguments` directly to `example`. The `rows` field counts raw data rows excluding headers.

| Measurement | Summary or record | Code |
|---|---|---|
| Wind speed, vorticity, angle, lifetime and conserved quantities | [flow_experiments.csv](../records/flow_experiments.csv) | [flow_lab](../../prototype/aether-core/examples/flow_lab.rs) |
| Four-source order and central material trajectory | [flow_tracks.csv](../records/flow_tracks.csv) | [Emission sequence](../../prototype/aether-core/examples/thermal/flow.rs) |
| Winding of a point and orientation of its surroundings | [flow_turns.csv](../records/flow_turns.csv) | [Trajectory summary](../../prototype/aether-core/examples/flow_summary.rs) |
| Where heat and motion persist | [flow_regions.csv](../records/flow_regions.csv) | [Regional measurements](../../prototype/aether-core/examples/flow_lab.rs) |
| Uniform wind versus analytical solution | [wind_calibration.csv](../records/wind_calibration.csv) | [local_wind](../../research/aether-optics/examples/local_wind.rs) |
| Weak light across a common background | [drag_experiments.csv](../records/drag_experiments.csv) | [Probe emission and reception](../../prototype/aether-core/examples/thermal/probes.rs) |
| Waveform differences after exchanging sender and receiver | [flow_exchange.csv](../records/flow_exchange.csv) | [Symmetric transceiver test](../../prototype/aether-core/examples/thermal/probes.rs) |
| Reception determines the next emission | [flow_responses.csv](../records/flow_responses.csv) | [Local response and summary](../../prototype/aether-core/examples/flow_summary.rs) |
| Late arrival and frame decoding | [flow_links.csv](../records/flow_links.csv) | [flow_link](../../prototype/aether-core/examples/flow_link.rs) |

## Raising a wind with light

The nodes of `ElasticSheet` follow the material. Denote initial coordinates by $X$, current position by $x(X,t)$, deformation gradient by $F=\partial x/\partial X$, area ratio by $J=\det F$ and velocity by $v=\partial_t x|_X$. Density is $\rho_0/J$. In-plane velocity is the aether wind. No `boost`, in-plane impulse or prescribed rotational field enters the experiment.

Elastic energy of transverse displacement $u$ per reference area is $JG(T)|F^{-T}\nabla_X u|^2/2$. Differentiating that same term with respect to $u$ and $x$ gives the restoring force on light and the reaction on the medium. Local absorption and viscosity generate heat, which can drive in-plane motion via expansion and changes in modulus. See [stress](../../research/aether-optics/src/elastic.rs), [viscosity](../../research/aether-optics/src/elastic/dissipation.rs) and the [constitutive law](../../research/aether-optics/src/elastic/feedback.rs).

### Following the same patch of material

[Local measurements](../../research/aether-optics/src/elastic/flow.rs) differentiate the piecewise linear nodal velocity on each deformed triangle. Write the velocity gradient as $L=\nabla_x v=\left(\begin{smallmatrix}a&b\\c&d\end{smallmatrix}\right)$.

| Quantity | Definition | Interpretation |
|---|---|---|
| Rate of area change | $\operatorname{tr}L=a+d$ | Time derivative of log area |
| Vorticity | $\omega=c-b$ | Twice the angular speed for rigid rotation, also nonzero in simple shear |
| Circulation | $\Gamma=\oint v\cdot dx=\int\omega\,dA$ | Positive counterclockwise, opposing contributions cancel |
| Swirling strength | $\lambda_{ci}=\sqrt{\max(0,-bc-(a-d)^2/4)}$ | Absolute imaginary part of a complex eigenvalue of the gradient, zero in simple shear |
| Orientation | $\theta=\operatorname{atan2}(\bar F_{21}-\bar F_{12},\bar F_{11}+\bar F_{22})$ | Angle from the initial grid of the planar rotation nearest the reference-area mean deformation gradient |

Rotation uses the local criterion of [Chakraborty, Balachandar & Adrian, JFM 2005, section 2](https://www.oist.jp/sites/default/files/img/pages/units/fm/chakraborty-pinaki-pubs/vortex_identification_jfm05.pdf#page=4) in two dimensions. `flow_elements()` computes indicators per triangle. `flow_patch(lo,hi)` follows a rectangle bounded by two material nodes and averages gradients by current area before testing for rotation. Order matters where small regions counterrotate. Angles take principal values in $[-\pi,\pi]$ and return `None` where the average has no unique orientation. All angles here stay well away from the wrap.

A moment of local $\lambda_{ci}>0$ and repeated circuits by a particle are distinct observations. Steady transport also requires a mean flow measured over more than one cycle. See [Mixing hot and cold with sound](https://www.cambridge.org/core/journals/journal-of-fluid-mechanics/article/mixing-hot-and-cold-with-sound/0BDBCCC4108779744EFFD8CC0681DDE2) for time averaging in fluids. Here there is no node rearrangement or plastic flow. The subsequent [plasticity and flow experiment](PLASTICITY.md) lets stress-free shape evolve with the same node connectivity.

### Conditions

- Size $24\times14$, reference grid 25×15 nodes, free edges, $\rho_0=G_0=\lambda_0=1$ and time step 0.08. Two symmetric elastic stages lie between half steps of thermal and viscous evolution.
- The [emission profiles](../../prototype/aether-core/examples/thermal/medium.rs) multiply Gaussian envelopes centered at $A=(10,4)$ and $B=(10,10)$ by horizontal and vertical cosines. Only the initial velocity through the thickness is imposed. Concentrated traffic emits 12 times at A every 8 units from time 0, with work 0.24 each and 2.88 total. Set $\tau=0$ just after the final injection at absolute time 88.
- Two-site runs use two optical modes per emission and cycle through eight pairs. `kick_with_work` fixes work including the cross term with velocity remaining in that mode. `split` divides each emission equally between the sites. `alternate` sends all the work to each in turn. `line` has the same shape as the request light below, centered at $x=3$.
- Initial temperature 1, specific heat 0.1, conductivity 0.05, surface cooling coefficient 0.002, in-plane shear and bulk viscosities 0.16, optical viscosity 0.10. An absorbing strip lines the right edge. For temperature rise $\Delta T$ the modulus multiplier is $1+2\Delta T$, the viscosity multiplier $\exp(\Delta T)$ and the linear expansion coefficient 0.03. Thermal fluctuations are off unless stated.
- `--passive` disables feedback from heat to material properties. `--no-expansion` disables thermal expansion alone. `--eta` changes only in-plane viscosity. `--relax` sets optical stress relaxation time. `--surface 0` gives insulated conditions. `--refine` halves only the time step.
- Each `--grid` doubles the divisions on each edge, twice gives fourfold refinement. At factor $s$, scale lengths and times in grid units by $s$, work by $s^2$ and the externally reported time step by $1/s$. Scale absorption rate and surface cooling coefficient by $1/s$ and viscosity, conductivity and relaxation time by $s$. CSV values return to reference units. Ordinary sources use initial grid positions and receivers stay fixed in the laboratory. Exchange tests use the same position convention at both ends.

## Observation 1. A wind rises and reverses

Track patches $[7,10]\times[1,4]$ on the lower left and $[10,13]\times[1,4]$ on the lower right of the source. The table covers single emissions `pulse`, `pulse_grid` and `pulse_fine`. Two equally sized patches above the source are tracked as well.

| Time since emission | Lower left circulation | Lower right circulation | Lower left, 2× | Lower right, 2× | Lower left, 4× | Lower right, 4× |
|---:|---:|---:|---:|---:|---:|---:|
| 2.8 | −0.003174 | +0.002267 | −0.003530 | +0.003336 | −0.003599 | +0.003564 |
| 5.2 | +0.002010 | −0.000047 | +0.001687 | −0.001104 | +0.001566 | −0.001455 |
| 8.0 | +0.000235 | −0.000625 | +0.000038 | −0.000393 | +0.000009 | −0.000357 |

At 5.2 on the lower right the coarse grid gives a small value and poor amplitude agreement. At 2.8 on the lower left, circulation is large but $\lambda_{ci}$ from the mean gradient is zero. Circulation signs alone cannot establish one vortex on each side.

After 12 emissions at A, the largest $\lambda_{ci}$ across four patches after shutoff is $2.8233\times10^{-4}$ in the upper left at $\tau=18.0$. Doubling the divisions gives $2.8636\times10^{-4}$ in the same patch at 17.6. With fourfold refinement, over the first 72 time units the same patch reaches $2.8786\times10^{-4}$ at 17.6. Maximum absolute angles across the patches are 0.0483, 0.0495 and 0.0497 degrees respectively. The lower left angle changes sign on both the reference and doubled grids.

### Does sustained emission build a one-way flow?

In `steady` with 192 emissions at period 8, time averages of whole-sheet RMS speed are 0.000867 in the final 400 units up to the last emission and 0.000867 in the preceding 400. For `steady_split` the corresponding values are 0.000549 and 0.000549. Each interval spans 50 periods sampled every 0.8.

At the fixed point $(8.5,2.5)$ over the final 50 periods, $|\langle v\rangle|/\sqrt{\langle |v|^2\rangle}$ is 0.0125 for concentrated and 0.0083 for divided traffic. There is little directional mean flow at this point despite continuing motion. Other sampling positions can give different averages.

`--regions` places squares of reference area 36 around A and B and calls the rest `outside`. Integrate speed squared exactly over each triangle and divide the regional sum by current regional area. Each row of `flow_regions.csv` summarizes samples in `[start,end)`. `rms_speed` and `rms_swirl` average spatial mean squares over time before taking the square root. `net_speed` takes the magnitude after averaging velocity vectors over space and time. `mean_rotating_fraction` averages the area fraction with $\lambda_{ci}>0$ over time. It counts neither vortices nor particles completing turns.

In $[0,8)$ after a single flash, RMS swirling strength is 0.0001532 at A and 0.0000432 at B. Peak absolute circulation over the interval has the opposite ranking, 0.00199 at A and 0.00308 at B. Counterrotation can cancel in a circuit around the region.

In `zone_train` with 12 emissions at A, motion spreads to distant B while A remains hot.

| Time after shutoff | Mean temperature A | Mean temperature B | RMS speed A | RMS speed B | RMS swirling strength A | RMS swirling strength B |
|---|---:|---:|---:|---:|---:|---:|
| $[0,8)$ | 1.088707 | 1.039269 | 0.001052 | 0.001076 | 0.000179 | 0.000109 |
| $[64,72)$ | 1.013394 | 1.011562 | 0.000332 | 0.000277 | 0.0000288 | 0.0000183 |
| $[712,720)$ | 0.999992 | 1.000026 | 0.0000661 | 0.0000694 | 0.00000585 | 0.00000689 |

Motion persists as temperature approaches its starting value. Doubling the grid divisions reverses the speed ranking of A and B in the first interval, so we attach little weight to the fine ordering. Swirling strength is greater at A on both grids. Local temperature includes reversible changes from elastic deformation.

## Observation 2. Lifetimes of residual light and motion

Define whole-sheet wind speed from nodal in-plane kinetic energy $K$ and total mass $M$ as $V=\sqrt{2K/M}$. This mass-weighted RMS differs from a regional area average or the centroid speed of the fastest triangle.

Measure each lifetime against that quantity's own maximum over $\tau\ge0$. For example, `speed_1` is the **first time after which all samples through the end stay below 1% of the peak**, measured from the last emission. A rebound changes that time, so compare records with matching endpoints and sample intervals. Zero peaks and records that never settle below threshold give empty fields.

| 12 emissions, sampled every 0.4 to 720 | Peak $V$ after shutoff | $V$ at $\tau=720$ | Maximum $\lambda_{ci}$ over four patches | Light energy at 1% |
|---|---:|---:|---:|---:|
| Dark | 0 | 0 | 0 | — |
| Concentrated at A | 0.0011891 | 0.00005454 | 0.0002823 | 11.2 |
| Half each at A and B every time | 0.0007346 | 0.00002740 | 0.0001616 | 11.6 |
| Alternate A and B | 0.0009439 | 0.00005786 | 0.0001953 | 11.2 |
| Thermal feedback off | 0.0002972 | 0.00000781 | 0.0000526 | 12.4 |
| Expansion off only | 0.0003082 | 0.00000737 | 0.0000560 | 11.2 |
| Optical stress relaxation time 0.4 | 0.0011772 | 0.00004888 | 0.0002813 | 18.0 |
| In-plane viscosity zero | 0.0033423 | 0.00159295 | 0.0014888 | 11.2 |
| Half time step | 0.0011886 | 0.00005455 | 0.0002821 | 11.2 |
| Double grid divisions | 0.0012356 | 0.00006761 | 0.0002864 | 9.6 |

At this sample spacing, dividing each emission reduces peak wind speed by 38.2% at identical total work 2.88. Alternation lowers the peak but leaves slightly more speed at 720 than concentration. Allocation changes the tail. Wind persists with thermal feedback off, consistent with elastic stress alone driving in-plane motion.

| Long runs, sampled every 0.8 to 3600 | $V$ below 10% | Below 1% | Below 0.1% | Final $V$ |
|---|---:|---:|---:|---:|
| Concentrated, viscosity 0 | 3438.4 | — | — | $2.64\times10^{-4}$ |
| Concentrated, viscosity 0.08 | 841.6 | 2680.8 | — | $4.63\times10^{-6}$ |
| Concentrated, viscosity 0.16 | 546.4 | 1697.6 | 2868.0 | $2.67\times10^{-7}$ |
| Concentrated, viscosity 0.32 | 360.0 | 1007.2 | 1656.0 | $9.11\times10^{-10}$ |
| Divided, viscosity 0.16 | 437.6 | 1125.6 | 1901.6 | $6.58\times10^{-9}$ |

We also saved samples every 0.4 through 3600 to test sampling effects. The 10%, 1% and 0.1% times for `train_hist` are **528.0, 1676.4 and 2846.8**. Changing only the step to 0.04 in `train_ref_long` gives the same three values. For `split_hist` they are **408.4, 1124.4 and 1858.4**. Differences from the 0.8 table come mainly from which samples catch brief peaks. Sampling every 0.08 in `train_dense` places the peak at 1.04.

### Lifetimes with every update recorded

We therefore saved **every integration step** through 3600 for concentrated and divided input. `train_every` and `split_every` each contain 46,101 samples starting at time 0. Every fifth sample exactly reproduces the 0.4 records. We use the full records for these two cases. A step of 0.08 still leaves uncertainty in continuous-time boundaries.

| Criterion for remaining below threshold | Concentrated at A | Divided between A and B every time |
|---|---:|---:|
| Light energy below 1% of its own peak | 11.04 | 11.44 |
| Absolute thermal energy increment below 1% | 242.08 | 241.92 |
| In-plane kinetic energy below 1% | 527.60 | 408.32 |
| Maximum absolute circulation in four patches below 1% | 1342.64 | 560.24 |
| Global RMS vorticity below 1% | 1529.68 | 560.40 |
| RMS speed below 1% | **1656.24** | **1124.32** |
| Global RMS swirling strength below 1% | 1718.24 | 602.64 |
| Maximum absolute angle in four patches below 1% | 1834.16 | 865.60 |
| RMS speed below common absolute $10^{-5}$ | 1760.16 | 1020.80 |

With all steps recorded, concentrated and divided peaks are 0.00120738 and 0.00073606. Dividing every emission gives **39.0% lower peak speed and 32.1% less time to stay below 1%**. A common absolute threshold gives the same ordering. In-plane kinetic energy scales as $V^2$, so for comparisons between energies, `speed_10` corresponds to the 1% time. Rotation indicators and RMS speed can have different lifetimes.

Zero in-plane viscosity still leaves conduction, cooling, thermoelastic coupling and optical absorption. Lifetimes of these physical quantities do not determine message expiry or data erasure times.

### A limit of long runs without cooling

`steady_no_bath` stopped after the 128th emission at time 1016. We separated constitutive range errors from time-resolution errors and recorded regional data at every step in `guard`. The last committed time was 1016.24. The next update hit the step restriction for temperature-dependent wave speed. Both appear as `stopped` in the case list and are excluded from lifetime summaries.

The [material check](../../research/aether-optics/src/elastic/feedback.rs) requires $\Delta t\,c_{\max}\le0.25$ in grid units. Here small-strain longitudinal stiffness gives $c_{\max}^2=3.144+6.144\Delta T$. At step 0.08 the corresponding temperature is about 2.07774. The check also runs inside the integrator, so the last saved temperature can be lower.

Retrying at 0.04 in `guard_ref` gave a maximum observed element temperature of 2.48561. `steady_check` completed 192 insulated emissions and a further 1800 after shutoff. The final thermal energy increment was 45.36 and RMS speed $3.40\times10^{-10}$. Resolving the longitudinal wave, venting heat and bringing motion to rest are separate questions.

### With thermal fluctuations

At $k=10^{-5}$ and seeds 50001 through 50004 we compare four pairs of lit and dark runs starting with the same seed within each pair. In each interval average all samples of $V$, then average the four series.

| Time after shutoff | 12 flashes at A | Dark | Excess over dark |
|---|---:|---:|---:|
| $[0,8)$ | 0.0048318 | 0.0046572 | +3.75% |
| $[64,72)$ | 0.0047005 | 0.0046602 | +0.86% |
| $[160,240)$ | 0.0046956 | 0.0046887 | +0.15% |

Heat returns to in-plane motion, leaving finite speed even in darkness. We probe memory through departures from the dark control and effects on later light. Four pairs establish neither a disappearance time nor statistical equivalence.

## Varying drag alone

Ordinary `ElasticSheet` and `SpatialAether` already carry transverse displacement on moving nodes, giving full advection. Advancing arrival time in postprocessing or adding the wind velocity twice would overstate drag.

[LightProbes](../../research/aether-optics/src/elastic/drag.rs) integrates several linear weak lights simultaneously over one background. Force and heat from a probe are quadratic in amplitude, so the small-amplitude limit omits that second-order reaction. `work` only normalizes each probe. Ordinary light stress, heating, residual light and thermal fluctuations continue to evolve during the test.

| `LightDrag` | $\alpha$ | Transport velocity in the fixed laboratory |
|---|---:|---|
| `NONE` | 0 | Zero, with identical evolution of material properties and boundaries |
| `new(0.5)` | 1/2 | $v/2$ |
| `FULL` | 1 | $v$, as for ordinary light |
| `fresnel(n)` | $1-1/n^2$ | Use the historical coefficient for moving matter of prescribed refractive index $n\ge1$ as a comparison |

Historically the Fresnel coefficient specifies the fraction of the **velocity of a moving body** added to light in a medium. See [Michelson and Morley, 1886](https://en.wikisource.org/wiki/Influence_of_Motion_of_the_Medium_on_the_Velocity_of_Light). Here the aether itself moves and normal coupling is $\alpha=1$. `fresnel` introduces a separate assumption for calibration in homogeneous material. Local temperature and density alone do not derive this empirical rule.

### Equations and implementation

Specify the lossless comparison model by the following action. $u$ is transverse probe displacement and $D_\alpha$ the derivative along the chosen transport velocity.

$$
D_\alpha=\partial_t+\alpha v\cdot\nabla_x,\qquad
S_\alpha=\frac12\int\!\!\int
\left(\rho (D_\alpha u)^2-G|\nabla_x u|^2\right)dA\,dt.
$$

Variation gives the following equation for $r=D_\alpha u$.

$$
\partial_t(\rho r)+\nabla_x\cdot(\alpha \rho v r)=\nabla_x\cdot(G\nabla_x u)
$$

[Visser's acoustic model, equation 18](https://arxiv.org/pdf/gr-qc/9712010#page=7) gives an example of a conservation form for waves in a moving medium. Its acoustic potential in irrotational fluid and our transverse displacement in a rotating elastic body use different fields and coefficients. The action above and intermediate values of $\alpha$ are choices for this comparison.

Coordinates attached to the nodes already travel at $v$. Let $M$ be the lumped mass matrix, $K$ the instantaneous stiffness matrix, $B\simeq v\cdot\nabla_x$ the advection operator and $\gamma=1-\alpha$ the relative factor. Integrate nodal displacement $q$ and nodal $r$ as follows.

$$
\dot q=r+\gamma Bq,\qquad
\dot r=-M^{-1}Kq-\gamma M^{-1}B^\mathsf{T} M r .
$$

- The second equation uses the negative mass adjoint of displacement transport. Since the gradient of a constant vanishes, $\sum_i m_i r_i$ is conserved without losses. Applying relative transport to displacement alone would be inconsistent with the action.
- For each triangle use centroid velocity $\bar v$ and current shape functions $\phi_j$ to write $B_e=z w^\mathsf{T}$ with $z_i=(\rho_{0,e}/6)/m_i$ and $w_j=\bar v\cdot\nabla_x\phi_j$. The reference triangle has area 1/2. Evaluate the exponential of this rank-one matrix with `exp_m1`. Apply half before and half after the position update, reversing triangle order in the second half.
- For `FULL` we have $\gamma=0$. Forces use geometry, temperature and stiffness at the same stages as ordinary elastic integration. Absorption, instantaneous optical viscosity and [Maxwell element](../../research/aether-optics/src/elastic/relaxation.rs) relaxation rates also match. The relaxing internal variables move with the material. Probe dissipation stays outside the background heat balance.
- `ProbeReading::rate` gives $r$. At a fixed position `laboratory_rate` gives $\partial_tu=r-\alpha v\cdot\nabla_xu$. Communication detectors use the former, in line with ordinary `light_rate`. The latter uses the gradient on a linear triangle, so an edge reading can depend on which triangle supplies it.
- `LightProbes::advance` and `SpatialAether::advance_with_probes` advance background and probes together. Incompatible integration histories, times, relaxation states or insufficient step resolution for relative transport return an error with neither state advanced. To branch, clone sheet and probes together before integration. Copies sharing grid information cannot exchange probes after independent evolution even at the same time. Ordinary flashes and changes of initial velocity are allowed between steps.

```rust
use aether_optics::{ElasticSheet, LightDrag, LightProbes, Material};

fn main() -> Result<(), &'static str> {
    let mut ether = ElasticSheet::<1>::uniform(11, 9, Material::REFERENCE, 0.05)?;
    ether.kick_with_work(0, 0.15, |p| if p == [5, 4] { 1. } else { 0. })?;
    for _ in 0..40 { ether.advance()?; }

    let patch = ether.flow_patch([3, 2], [5, 4]).unwrap();
    println!("Γ={}  λci={}", patch.circulation(), patch.gradient.swirling_strength());

    let mut rays = LightProbes::launch(
        &ether, [LightDrag::NONE, LightDrag::FULL], 1e-5,
        |[x, _]| if x == 2 { 1. } else { 0. },
    )?;
    for _ in 0..140 { rays.advance(&mut ether)?; }
    let reading = rays.at(&ether, [8., 4.]).unwrap();
    println!("wind={:?}  rates={:?}", reading.velocity, reading.rate);
    Ok(())
}
```

### Calibration in uniform wind

At fixed points 18 units to either side of the source, compute the time centroid $\bar t=\sum_i t_i r_i^2/\sum_i r_i^2$ of squared velocity samples $r_i$. Define apparent speed as $18/\bar t$. Reference light speed is 1, initial velocity $v_x=0.12$, central Gaussian width 3 and time window 31. For the analytical value, pass $\alpha v$ exactly once to `Wind::flight`. The wavefront and the centroid of a finite pulse measure different quantities, so compare across grids.

| Refinement | $\alpha=0$ into / with wind | $\alpha=0.5$ | $\alpha=1$ |
|---:|---:|---:|---:|
| 1 | 0.990037 / 0.996944 | 0.931764 / 1.054971 | 0.873165 / 1.112907 |
| 2 | 0.997465 / 0.999151 | 0.937857 / 1.058734 | 0.878286 / 1.118239 |
| 4 | 0.999364 / 0.999781 | 0.939468 / 1.059677 | 0.879575 / 1.119573 |
| 8 | 0.999841 / 0.999945 | 0.939867 / 1.059919 | 0.879896 / 1.119893 |
| Analytical | 1 / 1 | 0.94 / 1.06 | 0.88 / 1.12 |

Left-right difference for `NONE` is 0.00691 on the coarse grid, 0.000417 at fourfold and 0.000104 at eightfold refinement. All three probes agree at zero wind. Grid dispersion, interpolation on a moving mesh and discretization of relative transport still affect the readings. This calibration alone cannot guarantee accuracy for weak local winds.

At refractive index 1.5 and wind speed 0.08 the comparison Fresnel coefficient is $5/9$. Eightfold refinement gives 0.622136 upwind and 0.711055 downwind against analytical values 0.622222 and 0.711111. `wind_calibration.csv` includes motion in the reverse direction and rest.

## Observation 3. When to send the next light

At each specified time after shutoff, clone the sheet and observe for 32 time units. Continue the unprobed system to the next wait. This keeps measurement heating and light from earlier tests out of subsequent windows. Only `--native` also injects matching ordinary light into another dark mode, comparing on a background that includes its reaction.

Request light has a Gaussian derivative profile centered at $x=3$ with work normalization 0.00017. Fixed receivers at $(19,4)$ and $(19,10)$ are called sides A and B after their respective source regions. Level is $|r|/0.005$. The time centroid of brightness uses $r^2$ as weight. Record first threshold crossing separately.

These excerpts from `ray_train` follow 12 emissions at A. Subtract the no-advection control from full drag. A positive time difference means a later centroid.

| Wait | A peak, none → full | B peak, none → full | A centroid change | B centroid change |
|---:|---:|---:|---:|---:|
| 0 | 0.171289 → 0.171311 | 0.186890 → 0.186851 | +0.00190 | +0.00272 |
| 4 | 0.172308 → 0.172364 | 0.186136 → 0.186165 | −0.00120 | +0.00074 |
| 8 | 0.173469 → 0.173543 | 0.184992 → 0.185081 | −0.00266 | +0.00201 |
| 32 | 0.176850 → 0.176872 | 0.181141 → 0.181163 | +0.00160 | +0.00004 |
| 72 | 0.178308 → 0.178331 | 0.179234 → 0.179287 | +0.00128 | −0.00374 |
| 720 | 0.178739 → 0.178743 | 0.178670 → 0.178673 | −0.00040 | +0.00051 |
| 1800 | 0.178723 → 0.178725 | 0.178699 → 0.178698 | −0.00002 | +0.00001 |

A and B differ considerably even without advection. Heat, density, elasticity, viscosity and shape already divide the light. Advection adds a small change. At threshold 0.18 and zero wait both assumptions give detection on B and a miss on A. A centroid combines several samples. A difference under 0.08 confers no such resolution on message timestamps.

At wait 8, halving the time step in `ray_time` gives A and B centroid changes of −0.00266 and +0.00201. Doubling grid divisions in `ray_grid` gives −0.00231 and +0.00163. At wait 4 side A changes to about +0.00012 on the doubled grid. Fourfold refinement gives −0.00227 and +0.00160 at wait 8 and +0.00047 at A for wait 4. Small changes can depend on grid even in sign. The unilluminated A peak itself goes from 0.178722 on the reference grid to 0.166987 at 2× and 0.158876 at 4×. Fine threshold adjustments cannot transfer directly between grids. The comparison table includes `ray_mirror` with sources, receivers and absorber reflected left to right. Triangle diagonals stay unchanged.

`ray_native` compares ordinary light velocity with `FULL` at the same points and times. Maximum absolute difference in level units is $4.58\times10^{-16}$. With stress relaxation time 0.4 in `ray_native_relax` the difference is $4.72\times10^{-16}$. Agreement checks the optical update on a common background. A world with no emission and one with actual emission and added heat then differ slightly.

## Observation 4. When reception determines the next emission

In each `flow_lab --rounds` round, sites that detected the previous request inject 0.24 of external work each, wait 4, then launch a request and observe for 32. If neither detected it, response work is zero. If both did, it is 0.48. Each request is a fresh weak probe. Only the responses leave heat and stress. A single propagation rule selected by `--control` governs the next response. Neither site sees the other's decision. The system has no first-arrival rule, exclusion or retry.

### How far does alternation persist?

Only B emits initially. A and B denote single detection, `*` duplicate detection and `.` a miss. `--cold` suppresses even the first emission.

| Condition | Round duration | Detections (no, half and full advection unless indicated) |
|---|---:|---|
| Threshold 0.180 | 36 | All alternate for 24 rounds, 12 each at A and B |
| Threshold 0.179 | 36 | All alternate for 24 rounds |
| Separate tests of reflection, half step and double divisions | 36 | Each alternates for 12 rounds |
| Separate tests of zero in-plane viscosity and double response work | 36 | Each alternates for 12 rounds |
| Thermal feedback off | 36 | All miss in all 12 rounds |
| Expansion off only, no and full advection | 36 | Both alternate for 12 rounds |
| Optical relaxation time 0.4, no and full advection | 36 | Both duplicate in all 12 rounds |
| No initial emission or fluctuations | 36 | All miss in all 12 rounds |

Only at doubled grid divisions did we use [previous calibration](THERMAL_FLUCTUATIONS.md) to set the threshold to 0.16815162. For baseline `loop_warm_full` the largest peak change against no drag on the same background is 0.000163. No detection decision changes. Wind alone cannot explain alternation here. Disabling expansion greatly reduces wind speed and preserves alternation. Giving stress a memory leads to repeated duplicates at the same sensitivity. Relaxation time 0.4 also raises the received amplitude itself, so recalibration could change this outcome.

### Starting from thermal fluctuations

With initial emission off, take $k=10^{-5}$, threshold 0.179 and seeds 40001 through 40008 for 12 rounds each. All propagation laws start from the same seeds. Once two trajectories disagree on a decision, the next location and amount of injected work can diverge.

| Light transport | A only | B only | Both | Neither |
|---|---:|---:|---:|---:|
| None | 43 | 42 | 0 | 11 |
| Half | 45 | 41 | 1 | 9 |
| Full | 39 | 37 | 12 | 8 |

The 12 rounds on one trajectory are dependent. Of the 12 duplicates with full drag, 11 come from one trajectory at seed 40004.

| Seed 40004 | Reception sequence | Response work injected through round 12 |
|---|---|---:|
| No advection | `.ABABABABABA` | 2.40 |
| Half | `.ABABABABABA` | 2.40 |
| Full | `.***********` | 4.80 |

In the first two rounds response work remains zero for every condition. **Wind from thermal fluctuations alone splits the outcomes even before any communication has raised a wind.** From the following round both sites respond on the duplicate trajectory. Reception shapes its own next environment. Persistence beyond the observed 12 rounds is unknown.

### Can sensitivity adjustments reproduce the result?

Examine the levels at B for the same seed 40004.

| Round | No advection | Half | Full |
|---|---:|---:|---:|
| 1 | 0.17887976 | 0.17881754 | 0.17875536 |
| 2 | 0.17873616 | 0.17887250 | 0.17900829 |

Under full drag B misses the first round and detects the second. Without advection this would require B's threshold to be at least 0.17887976 and below 0.17873616 simultaneously. The interval is empty. **Received strengths reverse order in a way no fixed sensitivity adjustment can reproduce.**

The [aggregator](../../prototype/aether-core/examples/flow_summary.rs) uses the peaks saved for all three propagation laws in each round. Let `lo` be the highest missed peak in the target sequence and `hi` the lowest detected peak. Feasible common thresholds lie in `[lo,hi)`. A blank upper bound means no detection constrains it. `fit_separate_*` allows separate fixed values at each receiver. The check relies on identical detection bits producing the same next medium. A system that schedules its next emission from actual reception times would require a different test.

For three of eight seeds, 40004, 40006 and 40007, even separate fixed thresholds leave an empty interval when using no advection to reproduce full drag. `trace` actually governs responses. `same_none`, `same_half` and `same_full` record simultaneous readings on the resulting background. Restarting the entire process under a different rule can change that background.

### Other seeds and a threshold boundary

After inspecting the first eight pairs, add seeds 51001 through 51008 at the same $k$ and threshold. Here compare only no advection and full drag.

| Seed group | Transport | Single | Duplicate | Miss | Total |
|---|---|---:|---:|---:|---:|
| 40001〜40008 | None | 85 | 0 | 11 | 96 |
| 40001〜40008 | Full | 76 | 12 | 8 | 96 |
| 51001〜51008 | None | 64 | 3 | 29 | 96 |
| 51001〜51008 | Full | 74 | 7 | 15 | 96 |

In three of eight additional pairs, 51002, 51005 and 51008, separate fixed thresholds without advection again fail to reproduce full drag. The effect on the number of single detections reverses across seed groups. These observations show startup delay and branching responses. They provide no general fairness or response-count guarantee under varied loads.

Around seed 40004, full drag at threshold 0.17899 gives 11 successive duplicates. At 0.17901 it gives `.ABABABABABA`. No advection gives the latter for both thresholds. We chose these two sensitivities after seeing the result to locate the boundary.

### Changes in step and spatial resolution

Compare only the first four rounds per trajectory at seeds 40001 through 40004. Each entry gives single, duplicate and missed counts out of 16. Use the [previous sensitivity ratio](THERMAL_FLUCTUATIONS.md) on the doubled grid.

| Grid | Step | Threshold | No advection | Full |
|---|---:|---:|---:|---:|
| 25×15 | 0.08 | 0.179 | 10, 0, 6 | 12, 3, 1 |
| 25×15 | 0.04 | 0.179 | 7, 1, 8 | 13, 0, 3 |
| 49×29 | 0.04 | 0.16721744 | 7, 1, 8 | 11, 0, 5 |

On the fine grid, seed 40002 also prevents reproduction of the full-drag sequence `..BA` with fixed sensitivity and no advection. B must miss round two and detect round three, yet the no-advection peaks decrease from 0.167304 to 0.167030. The same seed need not take the same branch at each resolution. Changing the step changes random number consumption. Refinement adds fluctuating degrees of freedom. Compare propagation laws on the same grid and step.

## Observation 5. Decoding actual frames

`flow_link` sends a synthetic `Wave` through [SpatialAether](../../prototype/aether-core/src/spatial.rs) and checks ID and payload on reception. An actual frame occupies an ordinary optical mode. Its heat and residual light remain. Comparison probes use no signal slots and carry no messages. The ordinary `Station` handles thresholds, lifetimes, decoding and duplicates. Thus `first_none` marks a comparison probe crossing and only `decoded` records actual decoding.

| Earlier light | Wait to request | Join after sending | Threshold | Decode A | Decode B |
|---|---:|---:|---:|---:|---:|
| None | 4 | 12 | 0.18000 | — | — |
| One at A | 4 | 12 | 0.18000 | — | 18.40 |
| One at A | 4 | 20 | 0.18000 | — | — |
| One at A | 4 | 12 | 0.17680 | 18.40 | 18.24 |
| One at A | 0 | 12 | 0.17655 | — | 18.24 |

Join and decode times run from request emission. At sensitivity 0.18 the peak at B reaches 0.181245 even without advection. At sensitivity 0.17680 the A peaks are 0.176704 without advection and 0.176900 with full drag. At zero wait and sensitivity 0.17655 they reverse, 0.176590 without advection and 0.176506 with full drag. The last two rows are boundary examples with sensitivities chosen after seeing this difference. Late arrivals read waves still reaching them during the window. There is no replay once a wave has passed.

### Checking the branch at seed 40004 with actual frames

```sh
cargo run -q --locked --offline -j 1 --manifest-path prototype/Cargo.toml -p aether-core --example flow_link -- \
  --work 0 --wait 4 --frames 2 --join 12 --noise 0.00001 --seed 40004 --threshold 0.179
```

Send two requests 36 time units apart into separate dark modes. Neither site decoded the first, so response work can stay at zero in the first two rounds, as in the local response test. Heating and motion continue through the wait of 4 after observation ends at 32.

| Request | Full-drag peak at A | Full-drag peak at B | Actual decoding |
|---|---:|---:|---|
| First | 0.17827850 | 0.17875368 | Neither |
| Second | 0.17946041 | 0.17900775 | Both A and B at 18.56 |

Raising the threshold to 0.17901 leaves only A decoding the second request. In `link_blank` omit the first request and insert the first actual frame at the same time 40. Both still decode at sensitivity 0.179. B peaks at 0.17900776. Heating by the unread first request was unnecessary for the initial split. This check decodes actual frames through request two. The 11 consecutive duplicates belong to the previous local detection experiment.

Across eight conditions and 20 observation windows at the two sites, the largest difference between the magnitudes of `level_at` and `FULL` on the emitting background is $1.03\times10^{-15}$. In every case the first sample above threshold agrees with `decoded`. No external broker, CPU, network bandwidth or retry performance was tested.

## Observation 6. Will simultaneous exchange give the same wave in reverse?

Previously we sent from one source to different locations. Now **reverse direction between the same two points**. Waiting for a reply would allow wind and temperature to change before its emission. Instead `--exchange` launches four simultaneous probes, A→B and B→A each without advection and with full drag. These independent weak lights share the motion and elapsed time of one background.

At A and B place circular transceivers of radius 2 centered at $(10,4)$ and $(10,10)$. For center distance $d_i$ and nodal mass $m_i$ use weights $w_i=\max(0,1-d_i^2/4)^2$. At emission and reception normalize instantaneous weights with the same mass inner product.

$$
p_i=\frac{w_i}{\sqrt{\sum_j m_j w_j^2}},\qquad
u(t)=\sum_i m_i\, p_{B,i}(t)\,r_{A,i}(t),\qquad
v(t)=\sum_i m_i\, p_{A,i}(t)\,r_{B,i}(t).
$$

$r_A(0)=p_A(0)$ and $r_B(0)=p_B(0)$. Here $u,v$ denote signed forward and reverse received waveforms. By default use the distance of each current node from a laboratory-fixed center. `--attached` moves the transceiver with the material originally inside its circle.

For samples at $0<t\le12$ compute with $\|f\|^2=\Delta t\sum_t f(t)^2$.

$$
N=\sqrt{(\|u\|^2+\|v\|^2)/2},\qquad
D=\frac{\|u-v\|}{N},\qquad
C=\frac{\|(u_1-v_1)-(u_0-v_0)\|}{N_1}.
$$

- `asym_none` and `asym_full` correspond to $D_0,D_1$ respectively. Multiplication by 100 gives the waveform difference as a percentage of representative signal magnitude.
- `change_of_asym` gives $D_1-D_0$, negative if drag narrows the difference. `odd_change` gives $C$, the amount by which drag changes the directional difference waveform itself. Even at equal $D$ a changed waveform can give positive $C$.
- `lag_none` and `lag_full` subtract the reverse time centroid from the forward one. Positive means A to B is later. The window can include free-edge reflections, so this cannot isolate a direct wave's flight-time difference.

### The same 12 flashes can reverse the ordering with wait

At rest in darkness the two directions agree to numerical precision. $D_1$ is $1.35\times10^{-15}$ on the reference grid and $6.15\times10^{-16}$ at double divisions. A separate test covers [exchanging transceivers on a static heterogeneous sheet](../../research/aether-optics/tests/drag.rs).

| Condition | Wait | $D_0$ | $D_1$ | $C$ |
|---|---:|---:|---:|---:|
| One flash at A | 4 | 1.4168% | 1.0893% | 0.3960% |
| 12 flashes at A | 2.8 | 2.7445% | 2.2553% | 0.6241% |
| Same | 4 | 2.4859% | 2.2173% | 0.3607% |
| Same | 16 | 0.7882% | 1.0085% | 0.2392% |
| Same | 32 | 0.3896% | 0.3675% | 0.0294% |
| Same | 360 | 0.0220% | 0.1045% | 0.0986% |
| Same | 720 | 0.0086% | 0.0120% | 0.0117% |
| Same | 1800 | 0.0019% | 0.0072% | 0.0071% |
| 12 flashes, divided every time | 4 | 0.0114% | 0.0213% | 0.0165% |
| 12 flashes, alternating | 4 | 0.8908% | 0.6824% | 0.2279% |
| 12 flashes, expansion off | 4 | 2.2371% | 2.2556% | 0.0233% |
| 12 flashes, thermal feedback off | 4 | 0.0108% | 0.0194% | 0.0161% |

Concentrating 12 flashes at A, adding drag **brings the two directions closer at wait 4 and farther apart at 16**. This persists with half steps, double grid divisions, left-right reflection and transceivers moving with the material.

| $D_1-D_0$ after 12 flashes in percentage points | Wait 4 | Wait 16 |
|---|---:|---:|
| Reference | −0.2686 | +0.2203 |
| Half step | −0.2694 | +0.2208 |
| Double grid divisions | −0.2813 | +0.1996 |
| Reflected | −0.2855 | +0.2029 |
| Moving transceivers | −0.2773 | +0.2056 |

Fourfold refinement reduces the wait-4 value from 2.4515% to 2.1605%. Wait 16 was unmeasured on this grid. At zero wait the centroid difference `lag_full` is negative on the reference grid and positive at 2× and 4×. No uniform arrival order follows.

Disabling expansion lowers $C$ at wait 4 from 0.3607% to 0.0233%. Other property changes remain and $D_0$ exceeds 2%. Dividing each emission retains about six tenths of the concentrated wind speed but cuts the directional difference in this window by a factor of about 100. **Wind speed alone cannot predict directional propagation differences.** Location and timing of motion, temperature distribution and shape changes matter too.

We compare simultaneous exchanged signals in a time-varying medium. Static reciprocity theorems concern a different setting. With thermal fluctuations at seed 50001 even darkness gives $D_1$ of 0.2733% at wait 4. A small directional difference cannot uniquely identify past communication.

## Observation 7. Changing the order of the emitting sites

Arrange four sources around a material point $O=(10,7)$ near the sheet center, at A, B, right $(13,7)$ and left $(7,7)$. Only the location of work changes. All emission profiles keep the same orientation. No in-plane angular momentum is injected.

| `--shape` | Order of four emissions | Total work per instant |
|---|---|---:|
| `ccw` | A below, right, B above, left | 0.24 |
| `cw` | B above, right, A below, left | 0.24 |
| `ring` | All four simultaneously at 0.06 each | 0.24 |
| `split` | A and B simultaneously at 0.12 each | 0.24 |
| `spot` | A throughout | 0.24 |

After one cycle `ccw` and `cw` agree in work per location and in last site illuminated. Use one of 16 modes per emission in rotation. `ring` uses four at once, reusing a mode every four emissions. Comparisons with `ring` also change work concentration and overlap with residual light.

### Measuring a point's trajectory separately from rotation of its surroundings

`--track` records displacement $p_i=(x_i-10,y_i-7)$ of central material point O, and circulation, swirling strength and orientation of the patch initially spanning $[8,12]\times[5,9]$. With interval $P$, four emissions take one period $4P$. `drive` is a period containing four emissions. The last period ends $P$ after the final flash. `idle` denotes subsequent rest intervals of the same length.

For $m$ time intervals per period, compute the mean by the trapezoidal rule with half weight at each endpoint. Measure signed trajectory area by joining the endpoints with a segment.

$$
S=\frac12\left(\sum_{i=0}^{m-1}p_i\times p_{i+1}+p_m\times p_0\right),\qquad
R=\sqrt{\left\langle |p-\langle p\rangle|^2\right\rangle},\qquad
L=|p_m-p_0|.
$$

Set $p\times q=p_x q_y-p_y q_x$. `signed_area` is $S$, `rms_radius` is $R$ and `closure` is $L$. $S$ is positive counterclockwise with reversed arcs subtracted. If $L$ is large relative to $R$, the artificial closing segment can have a substantial effect. $S$ alone cannot establish closure of the actual orbit.

**The small loop O traces near its mean position can be distinguished from a spin of the surrounding material.** Measure the latter with `angle_start`, `angle_end` and `max_abs_angle`. Emission order already carries a direction. Spontaneous selection of direction from unoriented emission is a separate question.

### How many turns did the central point make?

Fix a mean position $\bar p$ across the final eight periods and set $z_i=p_i-\bar p$. Sum the angles between successive samples. This time we add no fictitious closing segment.

$$
N_{\rm turns}=\frac{1}{2\pi}\sum_{i=0}^{m-1}
\operatorname{atan2}\left(z_i\times z_{i+1},\,z_i\cdot z_{i+1}\right).
$$

In [flow_turns.csv](../records/flow_turns.csv), `turns` gives signed turns, `min_radius` the closest sampled approach to the mean and `max_step_rad` the largest absolute angle per sample. An exact encounter with the mean leaves turns blank. Even a close pass can change winding under a small perturbation. `net_angle` gives final minus initial orientation of the surrounding patch in radians. We checked that the orientation never crossed the principal-value wrap in any period.

Use $P=4$, 96 emissions, total work 23.04 and sample spacing 0.08. The final eight periods span times 256 to 384. The last emission occurs at 380. $S$ in the table is signed area averaged over periods. Patch angles are displayed in degrees.

| Grid, step | Order | Turns of O | Mean $S$ × 1 million | Net change of patch orientation | Maximum absolute patch angle |
|---|---|---:|---:|---:|---:|
| 25×15, 0.08 | Counterclockwise | +8.029 | +11.933 | +0.00122° | 0.02773° |
| 25×15, 0.08 | Clockwise | −8.056 | −3.163 | −0.00326° | 0.02111° |
| 25×15, 0.04 | Counterclockwise | +8.029 | +11.920 | +0.00122° | 0.02771° |
| 25×15, 0.04 | Clockwise | −8.056 | −3.160 | −0.00326° | 0.02109° |
| 49×29, 0.04 | Counterclockwise | **+8.046** | +8.480 | +0.00247° | 0.01538° |
| 49×29, 0.04 | Clockwise | **−8.053** | −6.193 | −0.00295° | 0.01440° |

With doubled divisions a single material point makes about eight turns around its mean. The surrounding patch changes orientation by a net of only about 0.003 degrees. On this grid RMS trajectory radii are 0.001767 counterclockwise and 0.001617 clockwise, small compared with the distance of 3 to each source. One circuit of emissions produces one small loop of the central point.

- On the reference grid clockwise `max_step_rad` is large at 2.217 and the closest sampled approach to the center is only about 3% of the RMS radius. Doubling the divisions gives 0.254 and 27% respectively. Counterclockwise values are 0.151 and 48%. Refinement also reduces the difference in areas between directions. The coarse-grid amplitude difference need not be a material property.
- For `ring` with doubled divisions and work split four ways at every flash, mean $S$ is $9.07\times10^{-9}$. `turns` is about 2.95 but the point comes within 1% of the RMS radius of its mean position. Emitting only at A on the reference grid gives positive area in five of the last eight periods and negative in three. Concentration alone gives no consistent direction.
- Even without expansion, at interval 4 area sign follows emission order in all eight periods. Mean $S$ is $+0.547\times10^{-6}$ and $-0.576\times10^{-6}$, smaller in magnitude than with expansion. Adding thermal fluctuations at seed 50001 gives agreement in seven and six periods respectively.
- Regular emission need not produce a single loop. At spacing 8 the reference grid gives positive area in four counterclockwise and three clockwise periods. At spacing 16 all eight periods have negative area in both cases. With several loops the net winding about the center and the sign of a large loop's area may differ. Changing spacing also changes work per unit time and total experiment duration, leaving the resonance frequency unidentified.

### Does the point keep turning the same way after shutoff?

On the doubled grid in the first rest period, 4 to 20 after the last flash, $S$ is $-0.041\times10^{-6}$ after counterclockwise emission and $+0.401\times10^{-6}$ after clockwise emission. Both signs reverse relative to driving on the reference grid as well. The endpoints differ by about half the RMS radius, leaving little basis for inferring a closed reverse orbit.

Even 148 to 164 units after the last flash, RMS circulation on the doubled grid is 0.000463 and 0.000365 respectively. Motion and a response aligned with the driving order persist for different durations. We have no evidence here for a large vortex that keeps turning without forcing.

### Where does the next request arrive when only order changes?

After 96 emissions wait 8 from the last flash and launch the request light of observation 3. The window lasts 32 with thermal fluctuations off. Every history deposits 5.76 at each of four locations and 23.04 in total.

| Order | Peak A, none → full | Peak B, none → full | Detection at threshold 0.18, none → full |
|---|---:|---:|---|
| Counterclockwise | 0.18007120 → 0.18004144 | 0.17833482 → 0.17841258 | A → A |
| Clockwise | 0.17859802 → 0.17856721 | 0.17990616 → 0.18004145 | Neither → B |
| Simultaneous split | 0.17945917 → 0.17947910 | 0.17928451 → 0.17939178 | Neither → neither |

**Equal cumulative work at each location and the same final source still give different brightest sides when the order reverses.** The penultimate flash comes from B counterclockwise and A clockwise. Differences in recent heating enter this result. The point's winding alone cannot explain it. Stopping after just four flashes in `ray_turn_once_*` gives the same tendency in the brighter side, with neither reaching 0.18.

The side reversal survives removal of drag, but clockwise B crosses the sensitivity boundary. At wait 6 counterclockwise A also drops from 0.18007155 to 0.17997368 and loses detection. Each wait is a separate branch. No measurement triggers the following request.

| Reference grid, waits 2, 4, 6, 8 in order | No advection | Half | Full |
|---|---|---|---|
| Counterclockwise | `.AAA` | `.AAA` | `AA.A` |
| Clockwise | `....` | `....` | `..BB` |
| Simultaneous split | `....` | `....` | `....` |

- At step 0.04 sequences with zero and full advection persist. The half-drag clockwise sequence becomes `...B`. Reflection preserves the full-drag results at wait 8 but changes results at other waits. For reflection, `cw` and `ccw` name the original emission sites. Their rotation reverses in laboratory coordinates.
- With request back reaction in `--native` all three columns on the reference grid agree with the table for every order. The peak level difference between ordinary light and the full-drag probe stays below $4.24\times10^{-16}$. This 96-flash test measures physical levels. Observation 5 tests payload decoding.
- Full drag with doubled divisions still favors A counterclockwise and B clockwise at all waits 2, 4, 6 and 8. At wait 8 the respective peaks are (0.16736930, 0.16586804) and (0.16590394, 0.16736797). The earlier threshold 0.16815162 misses both. **The brighter side reproduced across grids. Successful reception did not.**
- From measured full-drag peaks at wait 8 we can infer fixed thresholds giving A alone counterclockwise, B alone clockwise and neither for simultaneous division. The intervals are about `[0.17947910,0.18004144)` on the reference grid and `[0.16679598,0.16736797)` at doubled divisions. Both were fitted after measuring the three conditions and exclude other cases such as darkness. Use the unrounded [peaks](../records/drag_experiments.csv) at the boundary.
- Exchanging transceivers as in observation 6 on the same histories gives `lag_full` at wait 8 of −0.003758 counterclockwise and +0.005156 clockwise, or −0.006478 and +0.006757 with doubled divisions. The same signs occur without advection. Drag acts on material properties that already change in time.

## Reading this as a communication system

A list of nodes and their total work cannot reconstruct the strength of the next wave. The following states connect the measurements to behavior visible in the implementation.

| What persists | Observable behavior | Limit of inference |
|---|---|---|
| Residual light and receiver sensitivity | Late arrivals can decode a passing wave | No replay or retry guarantee |
| Heating and temperature dependence | The site responding can change which side receives next | Relaxation and sensitivity may lead to duplicates or misses |
| Wind and deformation | Direction and wait change waveforms between the same two points | No rule to always avoid regions of high wind speed |
| History of material motion | At equal work, order and allocation affect the next response | A small point trajectory establishes neither a steady fluid vortex nor permanent memory |
| Thermal fluctuations and local response | Small differences change the next emission and subsequent work | No exclusion, equal assignment or exactly-once guarantee |

We observed these effects with the local `SpatialAether` and elastic sheet. Normal broker destination selection, retry, persistence and cryptography are unchanged. A signal too weak to receive gives no assurance of confidentiality or erasure.

## Verification and replication

At each recorded time in `motion` compute this balance for the entire sheet.

$$
\varepsilon=K+U_{\rm strain}+E_{\rm light}+\Delta E_{\rm thermal}
 +E_{\rm coupling}+Q_{\rm out,net}-W_{\rm in}.
$$

Thermal energy is the increment above the reference temperature. Net heat flow out is positive. The state already includes heat converted from light and motion. Adding cumulative heating again would double count it. Probe normalization is excluded from $W_{\rm in}$.

- For `train` with work 2.88, $\max|\varepsilon|=6.90\times10^{-5}$. Halving only the step at the same sample spacing gives $1.74\times10^{-5}$. We examine integration error separately from changes across grids.
- Over all completed `motion` samples the largest absolute balance error occurs in `steady` at $9.58\times10^{-4}$ for total work 46.08. In-plane momentum magnitude stays below $2.61\times10^{-15}$ and absolute angular momentum below $3.10\times10^{-14}$. The minimum element area ratio is 0.98906. Local motion develops without evidence of external impulse to the sheet as a whole.
- [Motion tests](../../research/aether-optics/tests/flow.rs) cover rigid rotation, simple shear, translation, expansion and a line integral along a material boundary. [Probe tests](../../research/aether-optics/tests/drag.rs) check agreement with light moving with matter, different emission profiles, an identical overall budget with probes absent, rollback including random state on failure and protection against mixing branched histories. [Communication tests](../../prototype/aether-core/tests/flow.rs) check effects on virtual time and signal slots.
- `flow_cases.csv` includes reruns. Results at different grids and steps are dependent. Two `stopped` cases document numerical limits and stay out of completed summaries. Runtime and compiler differences can affect final digits and reverse near-boundary decisions.

### Record structure

The index lists 275 runs including repeats. Of these 273 completed and two stopped at a step restriction. Raw files contain 867,621 data rows excluding headers. Eight short decoding tests and one regional measurement ran on macOS. The rest ran on Linux.

| Output | Completed runs | Summary rows |
|---|---:|---:|
| Motion | 52 | 52 |
| Regions | 9 | 78 |
| Central material point | 25 | 752 periods and 25 late-drive summaries |
| Uniform wind calibration | 9 | 162 |
| Requests | 50 | 666 |
| Transceiver exchange | 26 | 262 |
| Response | 94 | 94 series, 1072 rounds in total |
| Decoding | 8 | 20 |

With the final version, reruns `motion_final`, `track_final`, `ray_turn_final`, `pair_final` and `loop_final` agreed in every raw row with the previous Linux records `train`, `track_base_ccw`, `ray_turn_cw`, `pair_pulse` and `loop_40004_full` respectively. In short `track_short` runs the largest absolute difference between Linux and macOS stayed below $3.56\times10^{-15}$.

### Running numerical experiments with only the Rust standard library

Build `flow_lab`, `local_wind` and `flow_summary` without fetching other workspace dependencies. Run at the repository root. Use the opening Cargo commands for `flow_link`, which decodes actual frames and depends on `aether-core`.

```sh
d=$(mktemp -d)
rustc --edition=2021 -Funsafe_code -Copt-level=3 -Ccodegen-units=1 \
  --crate-type=lib --crate-name=aether_optics research/aether-optics/src/lib.rs \
  -o "$d/libaether_optics.rlib"
rustc --edition=2021 -Funsafe_code -Copt-level=3 -Ccodegen-units=1 \
  --extern aether_optics="$d/libaether_optics.rlib" \
  prototype/aether-core/examples/flow_lab.rs -o "$d/flow_lab"
rustc --edition=2021 -Funsafe_code -Copt-level=3 -Ccodegen-units=1 \
  --extern aether_optics="$d/libaether_optics.rlib" \
  research/aether-optics/examples/local_wind.rs -o "$d/local_wind"
rustc --edition=2021 -Funsafe_code -Copt-level=2 -Ccodegen-units=1 \
  prototype/aether-core/examples/flow_summary.rs -o "$d/flow_summary"
```

The short examples below inspect wind after one flash, emission order and central displacement over four flashes, and waveform differences under transceiver exchange.

```sh
"$d/flow_lab" --idle 8 > "$d/pulse.csv"
"$d/flow_summary" motion "$d/pulse.csv"
"$d/flow_lab" --track --shape ccw --shots 4 --period 4 > "$d/track_short.csv"
"$d/flow_summary" track "$d/track_short.csv"
"$d/flow_summary" turns "$d/track_short.csv"
"$d/flow_lab" --exchange --wait 0 --wait 4 > "$d/pair.csv"
"$d/flow_summary" exchange "$d/pair.csv"
```

The same binaries measure regions, compare ordinary and probe light, run two local response rounds and check uniform wind.

```sh
"$d/flow_lab" --regions --idle 8 > "$d/zone_pulse.csv"
"$d/flow_summary" regions "$d/zone_pulse.csv"
"$d/flow_lab" --probe --wait 4 --native > "$d/request.csv"
"$d/flow_summary" probe "$d/request.csv"
"$d/flow_lab" --rounds 2 --control full > "$d/answer.csv"
"$d/flow_summary" loop "$d/answer.csv"
"$d/local_wind" --index 1 --scale 1 > "$d/cal_1_s1.csv"
```

To reproduce a row from the [case list](../records/flow_cases.csv), use its `example` with its `arguments` and save standard output to a CSV named after `case`. The aggregator accepts files of a common type and emits results in path order using filenames stripped of `.csv` as case names. This applies to `motion`, `regions`, `track`, `probe`, `exchange` and `loop`. `turns` uses the same input as `track` to summarize the final eight active periods, or all active periods if fewer than eight. For `calibration` and `link` concatenate outputs after adding a `case` column.

Long runs across grids used private Kaggle CPU environments. Existing tables support comparisons without recomputation. Start with a small example to verify time units, output and stop conditions before replicating a long run.
