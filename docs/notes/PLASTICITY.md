# Does a path remain in the ether after the light is gone?

In [the preceding experiment](FLOW.md) the medium still moved after the last light left. This time we waited for that motion too to become very small. If we send the same light from the same place again, will it arrive somewhere different from light in an unused medium?

**Deformation remained.** In a medium receiving 12 flashes, 3,600 time units after the last emission root mean square (RMS) shear strain was $1.65\times10^{-8}$ for elasticity and $7.39\times10^{-3}$ with in-plane flow. In the latter, both shape and stress-free reference changed. Element deformation histories store neither sender nor communication route.

**Delivery changed too.** Concentrating earlier traffic on A or B changed the fractions absorbing a later broad wave. Even for a `Wave` with no preregistered recipient, one history let A alone read and another B alone at a shared threshold. With focused light and a transmitter fixed in laboratory coordinates, some conditions reduced exposure on the side used earlier.

**Where is the memory?** Deforming only the source entrance reproduced most of the standard bias. Changing thermal feedback produced a dense strip across 13 interior sections with neither input nor absorption. Yet after restoring entrance and exit, subsequent light focused on that side sent less work through a strip of width 4 just before the exit than in an unused sheet in all 15 pairs. **History biased reception. We have yet to demonstrate a waveguide confining and carrying light through the interior strip alone.**

**Deformation arose even in darkness.** Adding thermal fluctuations with irreversible compression memory let deformation accumulate even without illumination. Retained memory alone cannot establish that communication occurred.

Values are dimensionless observations of this finite 2D model. They describe neither a real luminiferous ether nor the performance of a physical network.

| Question | Discriminating test |
|---|---|
| [1. Does shape survive loss of heat and motion?](#residual) | Long runs and an equilibrium solution with exactly zero energy |
| [2. Does the next light reach the same place?](#readout) | Matched work and different transmitter mountings |
| [3. Did the entrance or the interior change?](#regions) | Transfer shape and density separately and check dense-region connectivity |
| [4. Does a connected strip guide light?](#transport) | Section work, distribution width, entrance reset and dark fluctuations |
| [5. Can a late receiver read a new request?](#stations) | Frame 13, sensitivity and slot limits |
| [6. What does another observer see in the same history?](#symmetry) | Exchange source and receiver and compare comoving instruments |
| [Checks and reproduction](#repeat) | Commands, data and numerical limits |

The next experiment asks [whether heat and time restore an old shape and replace light paths](ANNEALING.md). It measures bond recovery, optical bias and actual request readers separately.

## First checks to run locally

[A small Rust experiment](../../research/aether-optics/examples/shape_memory.rs) illuminates 6×5 vertices once and lets them cool naturally under 3 material laws. [A second](../../research/aether-optics/examples/transverse_flow.rs) compares a 4-vertex calculation to an analytic solution when transverse oscillations carrying light also flow. Both fit in one process.

```sh
cargo run -q --locked --offline -j 1 -p aether-optics --example shape_memory
cargo run -q --locked --offline -j 1 -p aether-optics --example transverse_flow
```

### Illuminate once

Initial work is 0.2. Thereafter apply no force or erasure. Record current shear `shear`, stress-free shear `rest_shear` and elastic shear between current and stress-free shapes `elastic_shear` for each triangle. The table gives individual maxima at time 320, possibly on different elements. [Full series](../records/shape_memory.csv)

| In-plane law | Current shear | Stress-free shear | Elastic shear | Sheet strain energy |
|---|---:|---:|---:|---:|
| Elastic | 9.42e−21 | 0 | 9.42e−21 | 8.10e−41 |
| Maxwell type, relaxation time 1.1 | 0.00273310 | 0.00273310 | 8.60e−11 | 4.24e−19 |
| Same time, yield strain 0.001 | 0.00170924 | 0.00212921 | 0.00053973 | 1.58e−6 |

In the middle row light energy was $1.19\times10^{-31}$, in-plane kinetic energy $3.07\times10^{-21}$ and maximum absolute deviation from initial temperature $1.37\times10^{-12}$. The deformed sheet rests under almost no force. In the last row flow stopped at yield, leaving stress because neighboring stress-free shapes no longer fit.

### Entry points

```rust
use aether_optics::{Compaction, Dissipation, ElasticSheet, HeatBath, Material, Viscoplasticity};

fn main() -> Result<(), &'static str> {
    let mut ether = ElasticSheet::<1>::uniform(9, 7, Material::REFERENCE, 0.08)?
        .with_dissipation(Dissipation::viscous(0.16))?
        .with_heat_bath(HeatBath { surface: 0.02, ..Default::default() })?
        .with_viscoplasticity(Viscoplasticity {
            compaction: Some(Compaction {
                time: 4.0,
                yield_compression: 0.0002,
                limit: 0.12,
            }),
            ..Viscoplasticity::maxwell(4.0)
        })?;
    ether.kick_with_work(0, 0.2, |p| if p == [2, 2] { 1.0 } else { 0.0 })?;
    for _ in 0..400 {
        ether.advance()?;
    }
    let max = ether.deformation_elements()
        .map(|e| e.rest_shear)
        .fold(0.0_f64, f64::max);
    println!("max rest shear = {max}, work = {:?}", ether.balance().generated);
    Ok(())
}
```

Configure heat capacity with `with_dissipation` before the first time update. `Viscoplasticity::maxwell(4.0)` alone preserves stress-free area. A positive `yield_strain` can retain small shear elastically indefinitely. `with_transverse_flow(4.0)` independently allows transverse flow. Omitting both keeps the existing elastic law. The same types are available from `aether_core::spatial`.

Existing code initializing every `Heat` field must also initialize `plastic_shear` and `compaction`. For zeros use `Heat::default()`. `Heat::mechanical()` includes both new terms. They stay zero for existing elastic sheets. The `Dissipation` settings and frame format remain compatible.

## Translating a historical question into a model

[Stokes’s 1846 luminiferous ether](https://en.wikisource.org/wiki/On_the_Constitution_of_the_Luminiferous_%C3%86ther) responds like an elastic solid to minute vibrations and like a fluid to progressive motion or motion of appreciable magnitude. He treated it as incompressible when discussing Earth’s motion. We separate this dual behavior into experiments on **time scale**, **yield** and **compressibility**. Relaxation times and plasticity laws here are our additions.

- From [Maxwell’s discussion of relaxation time](https://fnorio.com/0140Maxwell_distribution_1/Maxwell_1867/Phil_Trans_157_p49_88_1867.pdf#page=6) we take a time $\tau_s$ for loss of elastic response at constant shear deformation.
- Following [Saramito’s elastoviscoplastic model](https://saramito.artliba.org/evp.pdf#page=2) we investigate behavior on either side of yield. Our finite-deformation law places the threshold on local elastic strain.
- Drawing on [multiplicative decomposition in finite plasticity](https://www.uni-due.de/imperia/md/content/mathematik/ag_neff/on_a_viscoplastic_approximation_in_finite_plasticity.pdf#page=1), separate current deformation from natural shape. Rigid rotation contributes no memory.
- Permanent densification under compression is an additional hypothesis inspired by [models of glass compaction and saturation](https://www.sciencedirect.com/science/article/pii/S1359645413007520). We use two-dimensional area strain with our own constants and pressure law. We also disable compaction to see whether in-plane flow alone retains memory.

### Distinguish short and long time scales

Apply a small sinusoidal shear to one triangle. Measure the in-phase stress $G'$ and quadrature component $G''$ over the last cycle. Use zero yield strain, amplitude $10^{-5}$ and 4,096 divisions per period. Remove ordinary parallel viscous stress to study the flowing spring alone. [Constitutive tests](../../research/aether-optics/src/elastic/plasticity.rs)

| $\omega\tau_s$ | Storage modulus $G'/G_0$ | Loss modulus $G''/G_0$ |
|---:|---:|---:|
| 0.1 | 0.009901 | 0.099009 |
| 1 | 0.500000 | 0.500000 |
| 10 | 0.990099 | 0.099010 |

For small shear $\dot\sigma+\sigma/\tau_s=G_0\dot\gamma$ with $u=\omega\tau_s$ gives $G'/G_0=u^2/(1+u^2)$ and $G''/G_0=u/(1+u^2)$. Numerical absolute errors were below $3\times10^{-6}$ for both. Under a slow push the material flows. Under rapid oscillation it tends to recover shape. Parallel shear viscosity $\eta_s$ adds $\omega\eta_s$ to loss modulus, so high frequency need not mean low loss.

We also checked creep at constant force. With $G_0=1$ and target shear stress $10^{-5}$, solve for deformation again after each relaxation to restore stress. Divide $8\tau_s$ into 8,000 parts. Without a yield threshold the final strain reached 8.9960 times its initial value. At yield equal to half the initial strain the ratio was 4.9980 and at twice the initial strain 1.0000. Small-strain predictions are 9, 5 and 1 respectively. External force control on one element checks the law independently of light.

## What counts as remembered deformation?

In [the implementation](../../research/aether-optics/src/elastic/plasticity.rs) `RestShape` holds 3 real numbers per triangle. It holds no message, frequency, sender, receiver or use count. Each step adjusts the stress-free shape in response to **actual deformation** caused by light and in-plane motion.

Let $F$ be the gradient from initial to current shape with area ratio $J=\det F>0$. Represent stress-free area ratio $J_p=e^{-p}$ and inverse area-normalized plastic metric $B$ as follows.

$$
q=\sqrt{1+x^2+y^2},\qquad
B=\begin{pmatrix}q+x&y\\y&q-x\end{pmatrix},\qquad
C_p=J_p B^{-1}.
$$

Here $\det B=1$ and $C_p$ is exposed as `rest_metric`. The components $x,y$ are independent of position coordinates. Elastic shear $s$ is the absolute difference of elastic principal stretches divided by their geometric mean,

$$
s^2=\frac{\operatorname{tr}(F B F^\mathsf{T})}{J}-2,\qquad z=\ln J+p.
$$

Left multiplication of $F$ by a rigid rotation preserves $s$. To avoid cancellation at small shear the code evaluates a sum of squares using differences and sums of components of $F\sqrt B$. `shear` evaluates the same expression at $B=I$.

### Energy, stress and flow

For a triangle of initial area $1/2$ the cold in-plane strain energy is

$$
W_0=\frac14\left[G_0\{J s^2+2(e^z-1-z)\}+\lambda_0 z^2\right].
$$

Without history at $B=I,p=0$ this matches [the earlier elastic material](MOTION.md). Write the current moduli as $\mu=G_0(1+a\theta)$ and $\lambda=\lambda_0(1+a\theta)$, temperature rise as $\theta=T-1$ and thermal pressure coefficient as $\beta=2\alpha(G_0+\lambda_0)$. Before optical backreaction the first Piola stress is

$$
P=\mu F B+
\left[\lambda z-\mu+\mu J(e^p-1)-\beta\theta\right]F^{-\mathsf T}.
$$

Neither original mass nor transverse modulus gets a correction for frequently used routes. Current density per element is $\rho_0/J$. Even after temperature recovers, a lasting change in $J$ alters the cooled speed $\sqrt{G_0 J/\rho_0}$. This expression omits additional transverse stress and frequency dependence.

Hold deformation $F$ fixed for time $h$ and relax only the part exceeding yield strain $s_y$.

$$
s'=s-(s-s_y)_+\,(1-e^{-h/\tau_s}),\qquad (u)_+=\max(0,u).
$$

Move $B$ along a determinant-preserving curve toward the zero-shear $B_*=J(F^\mathsf{T}F)^{-1}$. Define $\ell=2\operatorname{asinh}(s/2)$ and similarly form $\ell'$ from $s'$. When flow occurs the update is

$$
B'=\frac{\sinh \ell'}{\sinh\ell} B
   +\frac{\sinh(\ell-\ell')}{\sinh\ell} B_* .
$$

With compaction enabled, set compression yield $c_y$ and cap $p_{\max}$ independently.

$$
p'=p+\big[\min(-\ln J-c_y,p_{\max})-p\big]_+\,(1-e^{-h/\tau_p}).
$$

Tension alone gives no compaction. A cap of 0.12 permits area to shrink to $e^{-0.12}$ times the original. This stage includes no thermal annealing law. **Irreversible compaction is an assumption.** We test whether light alone can cross yield, where it does so and how communication changes. Area-preserving flow permits later deformation to move the stress-free shape again.

### Heat balance

In [the existing temperature law](THERMAL_FEEDBACK.md), let $W$ be cold energy of the main springs combining in-plane and transverse contributions. The temperature coefficient of free energy is $D=aW-\beta\ln(J)/2$. Thermal pressure acts on total area $J$. We do not subtract thermal expansion from the compaction reference strain. Divide each element’s quantities equally among 3 vertices to obtain nodal energy and entropy contributions

$$
E=W+C\theta-D,\qquad S=C\ln T-D.
$$

At fixed $F$ a reduction in $W$ of $L$ also reduces $D$ by $aL$. Sensible heat therefore changes by $(1-a)L$. For example at $a=2$ this contribution cools the material. Dissipated work stays positive and $dS=(1+a\theta)dL/T$. `Heat.plastic_shear`, `Heat.compaction` and `Heat.relaxation` integrate work including the temperature dependence of the modulus. They cannot be obtained by simply summing thermometer differences. Avoid counting this work twice in energy. [Temperature update](../../research/aether-optics/src/elastic/feedback.rs)

Combine a flow half step, elastic motion and a reversed half step. Keep the earlier change of $D$ so both elastic stages use the same entropy reference. Reject inverted triangles, invalid temperatures and updates outside numerical range, leaving tentative shape or heat outside the next history.

## Allow transverse vibration itself to flow

With flow restricted to the plane, springs transmitting transverse vibration retain static stiffness. Changing this raises a prior question. Can the wave reach a receiver at all? [The implementation](../../research/aether-optics/src/elastic/relaxation.rs) allows 3 choices.

| Setting | Transverse spring | Long-time static stiffness |
|---|---|---:|
| No additional option | Main spring and ordinary viscosity | $\mu$ |
| `--relax T` | Put a relaxation spring of modulus $\eta_u/T$ in parallel with the main spring | $\mu$ |
| `--transverse T` | The main spring’s natural gradient flows over time $T$. Ordinary viscosity can coexist | 0 |

In the last condition stress arises from the difference between the gradient of transverse displacement $u$ and the relaxed gradient $Z$. We have $\dot Z=(\nabla_X u-Z)/\tau_u$, with $Z$ attached to material coordinates per triangle and transverse mode. Instantaneous modulus follows temperature and $\tau_u$ stays constant. With `--relax` the added spring has constant stiffness and the relaxation time changes with viscosity. The two options are exclusive.

### A boundary visible on four vertices

Take weak light on a stationary grid at initial temperature and remove parallel viscosity and absorption. For transverse velocity $v$ and squared angular eigenfrequency $\Lambda$ of the elastic case,

$$
\ddot v+\tau_u^{-1}\dot v+\Lambda v=0
$$

with $v(0)=1,\ \dot v(0)=0$. Motion oscillates with decay when $\Lambda>1/(4\tau_u^2)$ and is overdamped below the boundary. See [Gapped momentum states](https://arxiv.org/abs/1904.01419) for a related continuum dispersion relation. We do not apply this test directly under absorption or temperature gradients.

Order the four vertices of a unit square as lower left, lower right, upper left and upper right. Lumped masses are $(1,2,2,1)/6$. Initial velocities $(1,0,0,-1)$ and $(0,1,-1,0)$ give eigenmodes with $\Lambda=6,3$ respectively. At $\tau_u=0.25$ the boundary is 4. Divide weak-probe velocity by initial velocity and follow to time 32. [Measurements and analytic solution](../records/transverse_flow.csv)

| $\Lambda$ | First negative velocity time | Displacement at time 32 | Asymptotic displacement $1/(\tau_u\Lambda)$ | Peak velocity error |
|---:|---:|---:|---:|---:|
| 6 | 1.790 | 0.666644 | 2/3 | 3.57e−5 |
| 3 | None observed | 1.333289 | 4/3 | 2.37e−5 |

Step 0.005. Count a negative reading at $v<-10^{-9}$ to avoid roundoff. The same medium supports both oscillating shapes and shapes relaxing without rebound. Both transverse velocities approach zero, but displacements can remain. We test reception with residual static displacement below.

## Write history without specifying a recipient

Separate [the experimental settings](../../prototype/aether-core/examples/thermal/plastic.rs) from [the instruments](../../prototype/aether-core/examples/plastic_lab.rs). Place only the source until writing ends, then introduce probe light and receivers. The side of repeated emission is an experimental condition. No rule assigns the next reader from earlier results.

| Quantity | Default |
|---|---|
| Space | Initial shape 24×14, 25×15 vertices, 672 triangles, all edges free |
| Initial material | $\rho_0=G_0=\lambda_0=1$, specific heat 0.1, conductivity 0.05, two-face cooling coefficient setting 0.002 |
| Mechanics | Shear and bulk viscosity 0.16, optical viscosity 0.10, in-plane relaxation time 4 |
| Temperature dependence | Expansion coefficient 0.03, modulus slope 2 and log viscosity slope 1. Thermal fluctuations only when specified |
| With compaction | `--compact` gives $\tau_p=4,\ c_y=0.0002,\ p_{\max}=0.12$ |
| Time | Step 0.08, two reversible stages, 12 earlier flashes from time 0 spaced by 8, work 0.24 each |
| New light | Work 0.00017. One emission after the specified wait since the last flash. Observation duration 32 |
| Measurement | Fixed laboratory receivers $(19,4),(19,10)$. Material absorbing layer $19\le X<24$, absorption increasing by 0.6 per original column |

CLI defaults are one flash, wait 8 and in-plane flow alone for easy trials. “Standard with compaction” below means `--shots 12 --compact --wait 800`. Flash 12 is at time 88 and `wait` starts then. Negative time in `--history` means writing is still underway. We solve for amplitude including the cross term with the existing velocity field to match source work.

### Source and reading positions

Use initial coordinates $X,Y$. Place the source only at $0\le X<6$. With $b=(X-3)/1.1$ the transverse velocity profile is

$$
b e^{-b^2/2}\sin^2(\pi X/6)\,\exp[-(Y-Y_i)^2/(2\cdot 1.9^2)] .
$$

Use $Y_i=4$ for A and $Y_i=10$ for B. The later broad pulse sets the final Gaussian factor to 1. No direct injection occurs inside $6\le X<19$. The earlier comparison case `--spot` alone uses another distribution with an interior source, so it cannot establish path formation.

- **Writing.** Use two independent transverse modes, repeatedly exciting the same mode on a given side. `--side split` assigns half to each side per emission, `alternate` alternates from A and `ab` and `ba` put half the pulses on either side in opposite orders.
- **Reading.** Copy the history, then simultaneously test broad light and light focused on A or B using `LightProbes`. Shape, temperature and velocities continue evolving. Probes have no backreaction and leave subsequent history unchanged. Read other wait times from the original history.
- **Source mounting.** `live` constructs the source by original material point index. `lab` evaluates the same function at current vertex coordinates. Both match work using actual lumped masses. The latter still samples discrete points, so the continuous field need not match exactly.
- **Decoding.** Use `SpatialAether` and `Station` separately. Stress and heating from the messages themselves act here. High received intensity alone never counts as decoding.

### Measurements

At each absorbing vertex integrate power $m_i\gamma_i v_i^2$ over time and divide by probe input. Use the trapezoidal rule from 0 to 32 without adding viscous loss. Split `half_a` and `half_b` at material $Y=7$ and assign half the centerline to each. `band_a` and `band_b` cover strips of width 4 within distance 2 of each center, half weighting the ends. `peak` is the maximum absolute transverse velocity at a fixed receiver divided by coupling 0.005. Quantities like `x7` integrate intensity over time at a fixed point. For energy moving forward we use `--flux` below.

Cutting triangles along diagonals of one orientation breaks exact vertical reflection. Even an unused medium gave A an absorption share of 49.6440%. Always compare histories with A and B exchanged and report the broad-light response as

$$
f(H)=\frac{E_A(H)}{E_A(H)+E_B(H)},\qquad
\Delta=50\{f(H_A)-f(H_B)\}.
$$

$H_A,H_B$ denote histories concentrated on A or B. $\Delta$ is in percentage points (pp), positive toward the side of earlier traffic. Subtraction removes fixed side differences but leaves grid errors varying with history. `matched` is the same-side amount $[E_A(H_A)+E_B(H_B)]/2$ relative to input and `opposite` the amount on the other side. We examine absolute amounts too because **a fall on the opposite side alone can raise the received share**.

<a id="residual"></a>

## Observation 1. Shape after light, heat and wind subside

In [the long records](../records/plastic_histories.csv) we sampled immediately after emission and every 4 time units to 3,600 after 12 flashes at A. Shear is RMS over triangles of equal initial area. “Quiet” marks the first sample after which all 3 criteria held through observation end, optical energy $<10^{-8}$, mass-weighted in-plane RMS speed $<\epsilon$ and maximum absolute temperature difference $<\epsilon$. We exclude transient zero crossings and make no guarantee between samples or after observation ends.

| In-plane condition | Quiet $\epsilon=10^{-5}$ | Quiet $\epsilon=10^{-6}$ | Current shear | Stress-free shear | Elastic shear | Strain energy |
|---|---:|---:|---:|---:|---:|---:|
| Elastic | 1680 | 2872 | 1.65e−8 | 0 | 1.65e−8 | 6.49e−14 |
| Maxwell | 616 | 1408 | 0.007391 | 0.007391 | 1.76e−7 | 1.38e−9 |
| Yield 0.0006 | 1368 | 2544 | 0.005254 | 0.005275 | 1.68e−4 | 2.09e−5 |
| Maxwell + compaction | 616 | 1536 | 0.007422 | 0.007422 | 2.08e−7 | 1.93e−9 |
| Yield 0.0006 + compaction | 1328 | 2500 | 0.005254 | 0.005265 | 1.59e−4 | 1.08e−5 |

With compaction and zero yield strain at 3,600, light energy was $4.94\times10^{-20}$, maximum absolute temperature difference $1.98\times10^{-9}$ and in-plane RMS speed $1.24\times10^{-7}$. RMS area change was 0.00035851 in the current shape and 0.00035861 in the stress-free reference. With area-preserving Maxwell flow alone, current area change was 0.00000203. **Shape can persist even when density nearly recovers.**

At 800 the standard compacting case had just met the looser quiet condition and the elastic body still moved. We therefore check later readings both by waiting longer and by transferring only current shape to a separate cold sample.

### Did the material merely look still for an instant?

The compaction time series shows strong motion, heating and shear immediately after the last flash. Even while motion and temperature differences keep falling, shear magnitude need not decrease monotonically.

| Wait | Light energy | In-plane RMS speed | Maximum absolute temperature difference | RMS shear | RMS elastic shear |
|---:|---:|---:|---:|---:|---:|
| 0 | 0.337824 | 9.43e−4 | 0.09820 | 0.007152 | 6.11e−4 |
| 8 | 0.097768 | 9.37e−4 | 0.09985 | 0.007762 | 6.08e−4 |
| 80 | 6.67e−5 | 4.72e−5 | 0.01368 | 0.007664 | 3.23e−5 |
| 320 | 2.41e−7 | 5.99e−6 | 1.08e−4 | 0.007500 | 9.54e−6 |
| 800 | 1.73e−9 | 2.44e−6 | 5.57e−8 | 0.007431 | 3.91e−6 |
| 1600 | 1.54e−12 | 9.29e−7 | 1.54e−8 | 0.007416 | 1.54e−6 |
| 2400 | 1.58e−15 | 4.07e−7 | 6.59e−9 | 0.007418 | 6.80e−7 |
| 3600 | 4.94e−20 | 1.24e−7 | 1.98e−9 | 0.007422 | 2.08e−7 |

Across 501 samples from wait 1,600 to 3,600, the range of RMS shear divided by its mean was 0.0853% with compaction and 0.0935% for Maxwell flow without compaction. Stress-free area change with compaction stayed constant through this interval despite slight motion of the current shape.

### Can we tell shapes apart at exactly zero energy?

Neither heat nor motion vanished exactly in the long experiment. We therefore **constructed an equilibrium directly as a separate check**. Suppose a compatible shape across all elements satisfies $J=J_p$ and $B=J(F^\mathsf{T}F)^{-1}$. Then $FB=JF^{-\mathsf T}$ and $s=z=0$. In the absence of light and temperature differences, stress terms cancel, giving $P=0$. Flow leaves shape unchanged. Thus the model has a solution resting without external force in a shape different from the original.

In [a 6×5 vertex test](../../research/aether-optics/src/elastic/plasticity.rs) shift one central row horizontally by 1/4 to get shear $+1/4,-1/4$ on the two sides. Every triangle has area ratio 1. Placing vertices there with unchanged reference shape initiated motion in a single step. Matching the stress-free shape by the equations above kept total background energy, generated heat and the energy bound for signal velocity exactly zero in floating point for 100 steps, as in the flat control.

Send nonreacting `LightProbes` from the unchanged $(1,1)$ with equal normalized work 0.5 into both sheets. Peak difference in transverse velocity at the unmoved $(4,3)$ was **0.00412050**. Probe energy lies outside the background. Shape differences include boundaries and grid geometry. This check establishes distinguishable states without retained energy. It leaves open whether the preceding 12 flashes could produce this particular state.

### Can memory survive near-incompressibility?

To approach Stokes’s incompressibility condition, vary resistance to area change for a Maxwell material with compaction off. The two-dimensional bulk modulus for small initial isotropic deformation is $G_0+\lambda_0$. Increase $\lambda_0/G_0$ via `--lambda` through 1, 8 and 32 and decrease time step through 0.08, 0.04 and 0.02 as longitudinal speed rises. Use 12 flashes and wait 800. Area change and shear are RMS after using A. Compare absorption shares across both histories and attach the later broad source to material points.

| Temperature dependence | $\lambda_0/G_0$ | Area change | Shear | $\Delta$ (pp) |
|---|---:|---:|---:|---:|
| On | 1 | 3.53e−5 | 0.007428 | +0.76971 |
| On | 8 | 1.83e−6 | 0.007438 | +0.64430 |
| On | 32 | 1.02e−6 | 0.007692 | +0.65994 |
| Off | 1 | 4.25e−5 | 0.008876 | +0.91409 |
| Off | 8 | 2.18e−6 | 0.008833 | +0.75562 |
| Off | 32 | 2.30e−10 | 0.008826 | +0.74851 |

Thermal expansion also varies $\beta$. At ratio 32 and wait 800 maximum absolute temperature difference still reached $1.76\times10^{-5}$. We therefore disable all thermal changes of material properties in the bottom 3 rows. At ratio 32 shear and optical bias persist while area nearly recovers. **This bias can persist with negligible density contrast.** Measurements use finite compressibility. They establish neither an incompressible solution constraining $J=1$ during illumination nor convergence to that limit.

<a id="readout"></a>

## Observation 2. Does later light favor the previously used side?

[Sample states and exposure](../records/plastic_readouts.csv) and [differences under side exchange](../records/plastic_contrasts.csv) cover all conditions. First fasten the transmitter to the material and send broad light.

| Condition | Wait | A share after A | A share after B | $\Delta$ (pp) | Same-side amount / input | Opposite-side amount / input |
|---|---:|---:|---:|---:|---:|---:|
| Elastic | 800 | 49.6556% | 49.6326% | +0.01151 | 6.5165% | 6.5135% |
| Maxwell | 800 | 50.6989% | 49.1595% | +0.76971 | 6.6466% | 6.4451% |
| Yield 0.0006 | 800 | 50.5238% | 48.8950% | +0.81438 | 6.6490% | 6.4359% |
| Maxwell + compaction | 800 | 50.6999% | 49.0778% | +0.81107 | 6.6543% | 6.4419% |
| Same | 1600 | 50.6456% | 49.1684% | +0.73862 | 6.6444% | 6.4510% |
| Same | 3600 | 50.6109% | 49.2135% | +0.69869 | 6.6391% | 6.4562% |

History changed the response without turning earlier intensity peaks or temperature directly into route weights. Reception shares still shift even when deformation changes too slowly to see. One crossing of a quiet threshold cannot settle the final state.

### Time, amount and order

At 0.24 per flash and wait 800, increasing count with compaction from 1 to 12 and 48 gave $\Delta$ of +0.0710, +0.8111 and +3.4088 pp. Total input rose too, so this alone cannot isolate an effect specific to repetition.

Holding 12 flashes and work fixed, varying flow and compaction times together through 0.5, 4 and 32 gave +4.8530, +0.8111 and +0.1432 pp. Shorter times left a stronger trace under these conditions. We kept transverse relaxation time unchanged.

Comparing 6 at A then 6 at B with the reverse order and counting the **first side** as positive gave +3.5962 pp at wait 8, +0.0115 at 160 and +0.0239 at 800. Concentrated one-sided histories cannot simply predict alternating traffic. Only `order_a` and `order_b` compare this order.

### What grows under equal total work?

Match total work at 2.88, time step at 0.04 and wait after last emission at 800. Transfer shape and density to a stationary sample at initial temperature and measure with a broad lab-fixed transmitter. `cold` transfers everything. `path` keeps interior shape away from source, absorber and outer edges, retaining density only in interior columns. Observation 3 describes the masks. Stress-free shear and area change are RMS for the A-exposed sample.

| Flashes | Work per flash | Interval | First to last | Stress-free shear | Current area change | Whole $\Delta$ (pp) | Interior $\Delta$ (pp) |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 2.88 | — | 0 | 0.003779 | 0.0016044 | +0.194392 | +0.061209 |
| 4 | 0.72 | 8 | 24 | 0.006288 | 0.0010624 | +0.361269 | +0.015588 |
| 12 | 0.24 | 8 | 88 | 0.007429 | 0.0003583 | +0.442320 | +0.000901 |
| 48 | 0.06 | 8 | 376 | 0.008179 | 0.0000369 | +0.477176 | +0.000037 |
| 4 | 0.72 | 41.36 | 124.08 | 0.007020 | 0.0014142 | +0.452146 | +0.061226 |
| 12 | 0.24 | 11.28 | 124.08 | 0.008411 | 0.0003706 | +0.524022 | +0.007328 |
| 48 | 0.06 | 2.64 | 124.08 | 0.008160 | 0.0000818 | +0.402674 | +0.008324 |

At fixed spacing 8, finer subdivision left more shear and less area change. **The stronger bias across the whole sheet nearly disappears with only the interior retained.** In the last 3 rows with matched first and last times, 12 flashes gave the largest overall bias. Count, work per pulse and spacing cannot all vary independently. A history weight based only on total work or count fails to explain this series.

### Later light focused on the same side

Above we sent broad light. Keep a transmitter focused on A and compare reception at A after earlier traffic at A and B. Repeat with sides exchanged and average the results. [Fixed focus comparison](../records/plastic_focus.csv)

| Transmitter frame | Wait | After using same side | After using opposite side | Difference (pp of input) |
|---|---:|---:|---:|---:|
| Material | 800 | 7.05657% | 6.96532% | +0.09126 |
| Laboratory | 800 | 6.89916% | 6.93752% | −0.03836 |
| Material | 3600 | 7.05229% | 6.96937% | +0.08292 |
| Laboratory | 3600 | 6.90524% | 6.93271% | −0.02746 |

Even doubling resolution in both directions at wait 800 gave +0.09416 pp on material points and −0.06336 pp in the laboratory. Depending on whether the transmitter deforms with the field, the same history appears to reinforce or suppress. The mounts are physically different.

<a id="regions"></a>

## Observation 3. Where does the effect originate?

With temperature, velocity, shape and density all changing it is hard to attribute easier passage. [`FrozenOptics`](../../research/aether-optics/src/elastic/frozen.rs) creates a separate stationary sample from selected parts of the measured shape and density. Restore initial temperature and zero velocity, stop thermal and mechanical feedback and retain optical friction, relaxation, absorption and time integration.

- `cold` keeps both measured shape and $\rho_0/J$. `mass` transfers only measured density to the initial grid. `shape` uses uniform initial density on the deformed grid. Assign mass as selected density times new area. `cold` also reproduces the original mass. `regular` resets both.
- `entrance` retains displacement through $X\le5$ and tapers linearly to zero by $X=8$. `beyond` takes the complement. `rim` uses a similar weight falling to zero 3 from the boundary and `inside` takes its complement. All 4 have uniform density.
- `middle` multiplies the weights of `inside` and `beyond` and further tapers displacement linearly over $16<X<19$. `mass_middle` retains density only in $6\le X<19$. `path` combines the shape of `middle` with density from `mass_middle`. These samples extract parts of a history. Free mechanical equilibrium is not guaranteed.
- The `--controls` option includes simplified cases such as `density` using $2\rho_0/(J_1+J_2)$ per square. In the following `--isolate` uses density per triangle. Keep these decompositions separate.

### The entrance alone preserves bias

With compaction, wait 800 and a broad lab-fixed transmitter, report reception $\Delta$ in pp. Compare `fixed` input per sample to limit the effect of a source following deformation. [All samples](../records/plastic_contrasts.csv)

| Stationary sample | Standard grid | Double both axes |
|---|---:|---:|
| Unused `regular` | 0 | 0 |
| Shape and density `cold` | +0.442545 | +0.474400 |
| Shape alone `shape` | +0.442405 | +0.467646 |
| Density alone `mass` | −0.000093 | +0.006368 |
| Entrance shape `entrance` | +0.416101 | +0.440316 |
| Shape beyond entrance `beyond` | +0.025179 | +0.025047 |
| Boundary shape `rim` | +0.425091 | +0.454193 |
| Interior shape `inside` | +0.019498 | +0.013591 |
| Midsection density `mass_middle` | +0.002121 | +0.005783 |
| Midsection shape and density `path` | +0.000901 | +0.005128 |

`cold` is close to +0.441676 pp in `lab` with residual heat and motion. Mounted on material points, `cold` gave +0.811935 pp and `entrance` +0.786550 pp. Entrance and boundary overlap, so values cannot be added to infer contribution fractions. The tiny density-only effect changes sign across grids. Entrance shape alone consistently reproduces substantial bias.

With only in-plane Maxwell flow and no compaction we still saw +0.419218 pp overall, +0.393011 pp from entrance shape and −0.001357 pp from the midsection alone. With compaction and 48 earlier flashes we saw +1.968867 pp overall and +1.851484 pp for entrance shape but only +0.000826 pp from the midsection. Interior paths alone struggle to explain how the response grows with pulse count.

### Heating history can survive the heat

For [density and deformation by section](../records/plastic_sections.csv) average $1/J-1$ in strip A $2\le Y<6$ and strip B $8\le Y<12$ for each initial grid column with reference-area weights. Call half the difference between A-minus-B after A and A-minus-B after B $d_X$. Dense-column counts in the table give columns denser on A after A, denser on B after B and with $d_X>0$, each across the 13 interior columns. The last column gives the absorption-share difference for a broad lab-fixed source on `path` samples.

| Expansion | Thermal modulus response | Thermal viscosity response | Case | Denser columns A / B / difference | Mean $d_X$ (ppm) | Interior $\Delta$ (pp) |
|---|---|---|---|---:|---:|---:|
| Off | Off | Off | `off` | 13 / 13 / 13 | +456.4 | +0.056815 |
| Off | Off | On | `vis` | 13 / 13 / 13 | +423.0 | +0.051866 |
| Off | On | Off | `mod` | 13 / 13 / 13 | +793.4 | +0.067425 |
| Off | On | On | `modvis` | 13 / 13 / 13 | +726.4 | +0.060673 |
| On | Off | Off | `exp` | 13 / 13 / 13 | +114.9 | +0.005150 |
| On | Off | On | `expvis` | 13 / 13 / 13 | +112.3 | +0.005208 |
| On | On | Off | `expmod` | 3 / 7 / 5 | −67.1 | +0.001006 |
| On | On | On | `dense` | 3 / 7 / 5 | −71.7 | +0.000901 |

Each omission zeros only that coefficient. Conversion into heat and cooling continue in all runs. The band of density changes breaks in both histories in the two cases with **both** thermal expansion and a temperature-dependent modulus. Disabling the temperature dependence of viscosity alone does not restore the band.

Doubling both grid dimensions and measuring over the same physical width gives 7 / 7 / 7 columns with all terms active. Disabling only thermal expansion gives 13 / 13 / 13 and `path` of +0.045474 pp. With all temperature dependencies off we get 13 / 13 / 13 and +0.044955 pp. The model can form a continuous band of higher mean density. Individual triangles in that band may have lower density. A consistent sign alone says little about the confinement of light.

### Do the dense cells actually connect?

Column averages can turn isolated dense spots into an apparent band. Take the current mass density $2/(J_1+J_2)$ of each square and allow travel from input to output only across shared edges. This analysis uses recorded data. Light in the calculation has no access to the search result.

Reflect each cell of strip A into strip B. Let $u_A,u_B$ be the densities on the previously illuminated sides in the two histories and $v_A,v_B$ the corresponding unused sides. For each cell compute

$$
m=\min(u_A,u_B)-\max(1,v_A,v_B)
$$

Take the minimum $m$ along each path between the ends of the interior. A positive maximum over paths guarantees at least one path shared by both histories that exceeds both the initial and the unused density throughout. Separate paths at different heights can fail this test.

| Material | Maximum of the minimum margin, standard grid | Fine grid | Cells on fine path |
|---|---:|---:|---:|
| All terms | −133.04 | −30.72 | 33 |
| Thermal expansion off | +123.36 | +38.03 | 26 |
| No temperature dependence | +235.99 | +179.94 | 27 |
| No temperature dependence, compaction time 0.5 | +633.08 | +487.82 | 29 |

Wait 800. Density margins are in parts per million of initial density. With all terms active, comparison with the initial density alone gives +161.03 on the standard grid. Adding the unused control removes evidence for a band specific to the earlier communication. [Path coordinates](../records/plastic_connectivity.csv) record `x_y` in traversal order. Negative rows give the closest candidate. Bisect the critical margin and use breadth-first search for a shortest crossing at that margin.

<a id="transport"></a>

## Observation 4. Counting light that passes through

Returning waves also contribute to bright spots. On a stationary specimen at its initial temperature, `--flux` computes the net work transferred into the next column from each triangle at each time. Reverse flow counts negatively. The live specimen also exchanges work with in-plane motion and requires a different budget.

Call the right-angle vertex of a triangle $i$, its horizontal and vertical neighbors in material coordinates $j,k$ and the transverse nodal velocities $v_i,v_j,v_k$. Write the nodal forces from elastic, viscous and relaxation stresses of the light as $(f_x+f_y,-f_x,-f_y)$. Sharing spring energy and internal loss equally among vertices gives

$$
b=\{f_x(v_j-v_i)+f_y(v_k-v_i)\}/3,\qquad
P_x=\epsilon(b-f_xv_j),\quad P_y=\epsilon(b-f_yv_k).
$$

$\epsilon$ is $+1$ when both legs from the right angle point in the positive coordinate directions and $-1$ for the reverse. This choice of horizontal and vertical transfers specifies how to distribute energy within each element in a **discrete energy balance**. Summing $P_x$ across a column boundary gives the increase in kinetic and spring energy to its right plus absorption and internal loss. `FrozenOptics::flux_elements` returns power per edge, stored energy per element and the internal loss rate.

[Regional balance tests](../../research/aether-optics/tests/frozen.rs) use a deformed grid with heterogeneous density and relaxation. They cover the entire grid, left and right, top and bottom and disconnected node sets. Halving the step from 0.04 to 0.02, 0.01 and 0.005 gives maximum absolute errors of $1.64\times10^{-4},4.09\times10^{-5},1.02\times10^{-5},2.56\times10^{-6}$ across both probes. A test with a flowing main spring and ordinary viscosity gives $7.37\times10^{-7}$ at the last step.

[Throughput comparisons](../records/plastic_flux.csv) exchange histories A and B as in the absorption test, computing $\Delta_X$ from the net energy across each material column. On finer grids average the sections in a physical width of one. `n_half` counts columns with $\Delta_X>0$ among the 13 at $X=6,\ldots,18$. `n_band` counts the same in a central strip of width 4. `lateral` sums work across the midline in the interior, divides by input and averages over histories. Positive work points toward the previously illuminated side. Midline nodes contribute equally to the two halves. `matched18` and `opposite18` are the fractions of input transferred just before the absorbing strip.

A broad source fixed in the laboratory follows a wait of 800. Subscripts mark the left edge of the material column. The fine grid doubles both dimensions. Positive counts alone tell us little about magnitude or significance, so the table also reports signed changes by position.

| Material and part retained | Positive columns (half / width 4) | $\Delta_6$ (pp) | $\Delta_{12}$ (pp) | $\Delta_{18}$ (pp) |
|---|---:|---:|---:|---:|
| Standard, entire | 13 / 13 | +0.04207 | +0.14531 | +0.37874 |
| Standard, entrance shape | 13 / 13 | +0.06276 | +0.20129 | +0.36964 |
| Standard, interior | 0 / 0 | −0.02624 | −0.03767 | −0.00009 |
| Standard, interior, fine | 1 / 0 | −0.02623 | −0.06826 | +0.00074 |
| Thermal expansion off, interior | 3 / 2 | −0.03966 | −0.06914 | +0.04987 |
| No temperature dependence, interior | 2 / 2 | −0.04346 | −0.07814 | +0.04567 |
| No temperature dependence, interior, fine | 2 / 2 | −0.04179 | −0.08468 | +0.03420 |
| No temperature dependence, compaction time 0.5, interior | 5 / 3 | −0.07451 | −0.03925 | +0.24472 |
| Same, fine | 4 / 3 | −0.05910 | −0.05228 | +0.16549 |

Interior refers to the `path` specimen. In the full standard sample, 7.183% and 7.075% of input cross $X=18$ on the previously used and opposite sides respectively. Net work across the midline toward the used side in the interior is 0.120% of input. Entrance shape alone can bias the entire length.

With temperature dependence off and the compaction time set to 0.5, the interior alone gives absorption $\Delta$ of +0.29349 pp and +0.20276 pp on the finer grid. Some intermediate sections carry more on the opposite side and reverse near the exit. The midline transfer toward the earlier light is 0.0705% of input, or 0.0458% on the fine grid. Retaining only interior density to avoid effects of cutting out the shape still gives 7 / 13 positive columns on each grid. At $X=18$ the changes are +0.24834 and +0.16990 pp.

**Decision rule.** We would take a consistent increase throughout the interior and in the output band at several resolutions after restoring the entrance as strong evidence for a self-written path. The interior specimens here fail this strict test. Interior changes alone can nevertheless affect output. Even a uniform sign would leave redistribution by reflections and edge waves as alternatives to a guided mode. Testing confinement requires a longer medium and measurements of lateral leakage and dependence on input width.

### Focusing light again on a previously used narrow path

Does placing a narrow source where the earlier light entered increase the amount passing within that width? The [section comparisons](../records/plastic_aperture.csv) measure a strip of width 4 centered at $Y=4$ for `fixed_a` and at $Y=10$ for `fixed_b`. Test three histories, unused `regular`, same side lit and opposite side lit. Compute differences on each side and average the two. The table gives net transfer just before the exit at $X=18$ in the interior-only `path` sample. The denominator is **injected energy**.

| Condition | Unused | Same side used | Opposite used | Same side minus unused (pp) |
|---|---:|---:|---:|---:|
| Standard | 4.29399% | 4.29105% | 4.29324% | −0.00294 |
| Standard, fine | 4.39387% | 4.39074% | 4.39362% | −0.00312 |
| No temperature dependence, compaction time 0.5 | 4.29399% | 4.27950% | 4.30031% | −0.01450 |
| Same, fine | 4.39387% | 4.38277% | 4.39714% | −0.01110 |
| Standard, 48 pulses | 4.29399% | 4.28489% | 4.28935% | −0.00910 |
| `--relax 4`, compaction time 0.5 | 24.87227% | 23.52725% | 25.31628% | −1.34502 |
| Same, no temperature dependence | 24.87227% | 18.63039% | 24.81631% | −6.24188 |

In all 15 `--flux` settings, same-side reuse transfers less just before the exit than the unused control. This holds for 30 of 30 sides before averaging and for 28 of 30 against opposite-side use. The 15 settings include repeats with different steps and grids and are statistically dependent. Across 13 interior sections and 15 settings, the two-side mean exceeds the unused value in 6 of 195 comparisons.

For example, with temperature dependence off and compaction time 0.5, broad light increases the absorption share on the previously lit side. **Focusing on the same spot decreases the absolute throughput there.** In the absorber downstream the used half takes 7.01379% of input versus 7.01046% after opposite-side use, while the narrow strip takes 3.67678% versus 3.69072%. Receiver size reverses the verdict. Some elements in the last row hit the compaction cap, limiting comparisons of magnitude with other materials.

`band_vs_blank_pp` and `band_vs_other_pp` give strip differences between same-side reuse and each control. `half_vs_blank_pp` and `total_vs_blank_pp` give differences over a half and the full section. Only `share_vs_blank_pp` compares strip shares using each specimen's total throughput as denominator. All are in pp. For 48 pulses the share changes by +0.02312 pp, opposite in sign to absolute throughput in the strip.

### What is lost when the entrance is restored?

Retaining only the entrance tests whether it suffices to reproduce the effect. `--ablate` resets selected parts of the whole measured specimen. Blend the shape smoothly with the same weights as `entrance` and `middle`. Switch density by column at the entrance $0\le X<6$ and in the interior $6\le X<19$. Reassign mass to match the retained density and new shape after resetting.

| Condition | Whole | Keep entrance only | Restore entrance | Restore entrance shape | Restore entrance density | Restore interior |
|---|---:|---:|---:|---:|---:|---:|
| Standard | +0.442545 | +0.414011 | +0.027377 | +0.025228 | +0.444640 | +0.441680 |
| Standard, fine | +0.474400 | +0.441331 | +0.030734 | +0.031614 | +0.473399 | +0.469115 |
| Standard, wait 3,600 | +0.381373 | +0.346733 | +0.033765 | +0.031653 | +0.383451 | +0.380442 |
| Thermal expansion off | +0.757296 | +0.674378 | +0.081776 | +0.237708 | +0.600415 | +0.697552 |
| No temperature dependence | +0.916356 | +0.837630 | +0.077849 | +0.325826 | +0.667143 | +0.861270 |
| No temperature dependence, compaction time 0.5 | +1.497786 | +1.235229 | +0.265210 | +1.555759 | +0.212418 | +1.208555 |

$\Delta$ in pp for broad laboratory-fixed light at the initial temperature. The wait is 800 unless indicated. Columns correspond in order to `cold`, `entry_full`, `no_entry`, `no_entry_shape`, `no_entry_mass` and `no_path`. `entry_full` retains both entrance shape and density. `no_middle_mass` restores only interior density and `no_rim_shape` only perimeter shape. [Results by retained region](../records/plastic_contrasts.csv)

In the standard case, restoring the entrance reduces the bias to about 6.2% of the full value. Restoring the interior leaves about 99.8%. On the fine grid the corresponding figures are 6.5% and 98.9%. Entrance shape dominates in this case. In the last row restoring only entrance shape increases the bias while restoring only entrance density greatly reduces it. The same location affects later light through different mechanisms depending on material. Each ratio compares separate specimens. There is no requirement that they sum to 100%.

### Did the light spread sideways or did its center move?

In photopolymerization [Dorkenoo and colleagues](https://pubmed.ncbi.nlm.nih.gov/18033362/) compare illumination conditions yielding one path without spreading to those yielding several paths. A [review of self-written waveguides](https://www.mdpi.com/2073-4360/9/8/337) distinguishes transient focusing from sustained suppression of diffraction. Other [experiments measure transmitted light](https://pubmed.ncbi.nlm.nih.gov/31878601/). All involve photochemical material changes. Our mechanical model has no photosensitivity or polymerization law. We borrow the practice of measuring lateral spread separately from output intensity.

`--widths` records local transverse kinetic energy separately from net work to keep the weights in a transverse distribution nonnegative. At each section $X=6,\ldots,19$, integrate $m v^2/2$ at each material node by the trapezoidal rule through time 32. Divide by injected work and physical column width to obtain $w_j$. In the absorber also divide the total work absorbed at all nodes of each height by injected work. The first measure includes returning light and residence time. The second measures energy actually transferred to the whole absorber. Align transverse positions in initial material coordinates.

Set $d_j=Y_j-4$ for source A and $d_j=10-Y_j$ for B, positive toward the midline. Using the weighted average $\langle f\rangle=\sum_j w_jf_j/\sum_jw_j$, calculate the displacement $c$ from the source axis, the intrinsic width $\sigma$ and the RMS distance $r$ from the source axis.

$$
c=\langle d\rangle,\qquad
\sigma=\sqrt{\langle d^2\rangle-c^2},\qquad
r=\sqrt{\langle d^2\rangle}.
$$

In the [width and center records](../records/plastic_widths.csv), `section` denotes a cross section and `absorption` the absorbing strip. Calculate each quantity per source before averaging over the two sides, so $\sigma^2+c^2=r^2$ need not hold after averaging. `weight` is the total weight, `band` the sum over width 4 opposite the source, and `offset,width,radius` give $c,\sigma,r$ respectively.

Add five settings to the previous 15 throughput cases. They cover a wait of 3,600, thermal expansion off on the fine grid, a relaxation spring with temperature dependence off and compaction time 0.5 on the fine grid, and main spring relaxation time 4 on both grids. Independently summing the row distributions for 170 absorption entries also measured by `--isolate` gives a maximum absolute discrepancy below $3.89\times10^{-16}$.

These results use `path`, which retains interior shape and density. Subtract the unused value from the same-side focused result. Count the sections among the 14 at $6\le X\le19$ where $\sigma$ decreases. The remaining columns refer to the distribution in the absorber. Widths and center shifts use initial grid spacings. The last column is in pp of input.

| Condition | Sections that narrow | Change in offset | Change in width | Change in absorption within width 4 |
|---|---:|---:|---:|---:|
| Standard | 0 / 14 | +0.001535 | +0.000113 | −0.001322 |
| Standard, fine | 0 / 14 | +0.000799 | +0.000146 | −0.000692 |
| Standard, wait 3,600 | 0 / 14 | +0.001474 | +0.000152 | −0.001278 |
| No temperature dependence, compaction time 0.5 | 3 / 14 | −0.016839 | −0.002990 | −0.008403 |
| Same, fine | 2 / 14 | −0.012241 | −0.002432 | −0.005714 |
| Add `--relax 4`, standard grid | 0 / 14 | −0.062382 | +0.177024 | −6.457551 |
| Add `--relax 4`, fine grid | 9 / 14 | −0.184148 | −0.041442 | −2.303200 |

In the standard case unused $\sigma$ goes from 2.75824 at $X=6$ to 3.99629 at $X=19$. After same-side use it goes from 2.75969 to 3.99772. None of the 14 sections narrows relative to the unused case. In the last two rows, changing grids **reverses the sign** of the width change in the absorber. Large differences on the standard grid deserve particular caution.

The absorber distribution narrows in 12 of 20 settings. Absorption within width 4 and in the entire strip falls below the unused case in all 20. Of 280 sections, 18 narrow. Keeping **only interior density** in `mass_middle` raises the count to 182, with all 14 sections narrowing in four settings. Yet absorption within width 4 still falls in all 20. Reduced spreading, axis displacement and loss of total light can occur together. Reflections through time 32 and the finite perimeter affect every reading. The existence of an isolated guided mode remains open.

### When even the spring carrying light flows over long times

The standard case relaxes in-plane shear and keeps static stiffness in the main transverse spring. Now give the latter a relaxation time $\tau_u$. Ordinary optical viscosity stays at 0.10. For one broad pulse on an unused sample, measure total absorption and peak velocity at receiver A. Only the last two columns use 12 previous pulses, compaction and a wait of 800. They give shear after using A and bias under broad light tied to material points.

| $\tau_u$ | Unused absorption / input | Unused peak at A | RMS shear after earlier light | $\Delta$ (pp) |
|---:|---:|---:|---:|---:|
| 1 | 0.002078% | 0.001291 | 0.001517 | +0.04506 |
| 4 | 0.132125% | 0.013693 | 0.003761 | +0.19060 |
| 16 | 3.629037% | 0.077717 | 0.005953 | +0.52388 |
| 64 | 9.395922% | 0.119050 | 0.006992 | +0.72344 |
| 256 | 12.002053% | 0.132497 | 0.007316 | +0.78792 |
| No relaxation | 13.030327% | 0.137315 | 0.007431 | +0.81107 |

At $\tau_u=4$, allowing the main spring to flow cuts absorption to approximately 1/99 of the standard value. $\Delta$ tracks the division of absorbed energy and can stay positive for a weak signal. Halving the time step gives +0.19051 pp and also doubling both grid dimensions gives +0.19136 pp. For laboratory-fixed sources the corresponding small values of +0.01427 and −0.01858 pp disagree in sign.

With the same $\tau_u=4$ and a wait of 3,600, the maximum absolute temperature difference is $9.30\times10^{-10}$, RMS in-plane speed $4.36\times10^{-8}$, light energy $7.21\times10^{-30}$ and RMS shear 0.003794. In-plane shape persists even without static stiffness supporting transverse waves.

In the control, `--relax 4` replaces ordinary optical viscosity with a relaxation spring while retaining main spring stiffness. Unused absorption is 70.643% and $\Delta$ after the earlier light is +4.01536 pp. At the same numerical relaxation time, propagation depends strongly on which stress relaxes. Every absorption measurement depends on the time window of 32 and the finite strip.

### Does symmetric light also pick a side?

`--side broad` uses the same distribution for all 12 earlier pulses as for the broad probe, without distinguishing top from bottom. Use one emission mode and the same total work of 2.88. Measure the A share of a broad material-point probe on a stationary `cold` sample. On the standard grid it goes from 49.6440% unused to 49.9560% after exposure. Halving only the time step gives 49.9561% after exposure. The fine grid goes from 49.9092% to 50.0105%. The result crosses 50% as the grid changes. A bias following concentrated illumination gives no evidence here for spontaneous selection of the same side under symmetric input.

### Deformation in the dark

Enable [thermal fluctuations](THERMAL_FLUCTUATIONS.md) at each strength $k$ with seeds 3701 through 3706. For each seed evolve 12 pulses on A, 12 on B, 12 symmetric pulses and a dark control to the same time 888. Corresponding viscous stresses use the same random sequence for a given seed. Use `--shots 0 --wait 888` in the dark and `--shots 12 --wait 800` with light. Ongoing noise violates the quiet criterion. For the readings below transfer just the instantaneous geometry and density to a separate stationary sample.

| Strength $k$ | Stress-free shear in darkness | Stress-free area change in darkness | Stress-free area change after A | Mean material-point $\Delta$ [min, max] (pp) |
|---:|---:|---:|---:|---:|
| 0 | 0 | 0 | 0.000359 | +0.81193 |
| $10^{-7}$ | 0.001216 | 0.002900 | 0.002364 | +1.02616 ［1.02530, 1.02703］ |
| $10^{-6}$ | 0.004560 | 0.025508 | 0.020798 | +1.12350 ［1.12223, 1.12455］ |

Shear and area changes are RMS over elements, averaged across seeds. $k=0$ gives one deterministic case. Even in darkness at zero light energy, RMS change in stress-free area reaches about 2.55% at the largest $k$. Inferring traffic from compaction could classify an unused region as congested.

Laboratory-fixed mean $\Delta$ at $k=10^{-7},10^{-6}$ is +0.55845 and +0.57242 pp respectively. Resetting the entrance gives +0.02396 and −0.00837 pp. Continuing motion and fluctuations in `alive_a,alive_b` with $k=10^{-6}$ and seed 3701 gives +0.57442 pp in laboratory coordinates and +1.12451 pp at material points. Ranges describe six observed seeds only. They provide no population confidence interval.

At strong fluctuations the bias grows, yet the peaks of the material-point probe after use stay below 0.13510 at both receivers for all six seeds. They miss the 0.1375 threshold used next. Relative preference and absolute signal need separate tests.

### The origin of compaction in darkness

At seed 3701 compare dark `idle` to `busy` with 12 pulses on A from time 0 through 88 using a common clock. Entries are RMS changes in stress-free area $1-J_p$, initially zero. Times run from experiment start, so the final column at 888 represents a wait of 800 after emission. The 12 [end states and balances](../records/plastic_histories.csv) have names beginning with `aging_`.

| $k$ | Compressive yield $c_y$ | Dark, time 88 | Dark, 488 | Dark, 888 | 12 pulses, 888 |
|---:|---:|---:|---:|---:|---:|
| $10^{-7}$ | 0.0002 | 0.0003011 | 0.0015961 | 0.0028963 | 0.0023623 |
| $10^{-6}$ | 0.0002 | 0.0027656 | 0.0141656 | 0.0254693 | 0.0207738 |
| $10^{-6}$, half time step | 0.0002 | 0.0027670 | 0.0141755 | 0.0255192 | 0.0208184 |
| $10^{-6}$ | 0.002 | 0.0000126 | 0.0000465 | 0.0000734 | 0.0000614 |
| $10^{-6}$ | 0.005 | 0 | 0 | 0 | 0 |

Strain fluctuates in both directions in time. The compaction law acts only above a compression threshold and has no reverse step. **As long as fluctuations continue, a dark medium can change its own stress-free shape.** Halving the time step gives the same trend. The step changes the mapping of the random sequence to physical time, so individual fluctuations differ.

At $k=10^{-6}$, raising the yield value through 0.0002, 0.002 and 0.005 gives broad material-point $\Delta$ of +1.12379, +0.77630 and +0.76999 pp for the same seed. At the last setting both the dark and 12-pulse time series match the compaction-off control throughout. Stress-free shear is 0.002060 in darkness and 0.007721 with 12 pulses. Shear still changes when compaction stops. These observations give no general safety threshold at 0.005.

Here fluctuations enter only the preexisting in-plane viscous stress. There is no reverse process for the internal variables that change stress-free shape and no thermal recovery law. Deformation in darkness partly reflects these assumptions. The evidence cannot establish permanent one-way flow at thermal equilibrium.

<a id="stations"></a>

## Observation 5. Can a new request actually be received?

The [communication test](../../prototype/aether-core/examples/plastic_link.rs) uses the `SpatialAether` simulation clock and `with_material_attenuation`. Each `Station` joins independently and checks the ID and payload of a received `Wave`. The sender queries neither the number nor the positions of the receivers. All tests run in process without contacting an external broker or live service.

### Sending a thirteenth request with the first twelve still present

`--frames` sends the 12 earlier messages on distinct channels from `work.past.0` to `work.past.11`. Independent modes avoid cross terms with earlier transverse velocities and keep work at 0.24 per emission. The test checks actual work and mode count at each pulse. Earlier frames expire during the 800 wait. The field stays intact and frame slots remain occupied. Send `{"job":37}` on `work.new` and let both receivers join for the first time 12 units later. Times in the table start at that last emission. [Decoding and waveform differences](../records/plastic_links.csv)

| Prior side | Source | Join | Threshold | A maximum | B maximum | Decode time |
|---|---|---:|---:|---:|---:|---|
| None | Material | 12 | 0.1375 | 0.137313 | 0.137196 | Neither |
| A | Material | 12 | 0.1375 | 0.138471 | 0.136178 | A only, 18.56 |
| B | Material | 12 | 0.1375 | 0.137176 | 0.137787 | B only, 18.64 |
| A | Material | 20 | 0.1375 | 0.088919 | 0.089945 | Neither |
| A | Laboratory | 12 | 0.1375 | 0.135743 | 0.136472 | Neither |
| B | Laboratory | 12 | 0.1375 | 0.136571 | 0.136222 | Neither |
| None | Laboratory | 12 | 0.1364 | 0.137313 | 0.137196 | Both, 18.56 |
| A | Laboratory | 12 | 0.1364 | 0.135743 | 0.136472 | B only, 18.64 |
| B | Laboratory | 12 | 0.1364 | 0.136571 | 0.136222 | A only, 18.64 |

Rows without history send the new request directly into an empty medium. Receivers measure local velocity from joining through time 32. **We chose thresholds after inspecting the earlier probe waveforms.** Doubling both grid dimensions drops all probe peaks below 0.130. The same 0.1375 no longer singles out a recipient. Selection occurs at a specific sensitivity and offers no guarantee of unique delivery.

Default `plastic_link` gives a separate control. Build history with the same two modes as `plastic_lab`, measure and remove residual light with `absorb_light()` and send a new frame in an empty message basis. At wait 800 the extracted energies are $1.73\times10^{-9}$ after A and $1.69\times10^{-9}$ after B. This adiabatic operation may shift temperature slightly. Single reception occurs in the same direction as in the table. Both methods compare a simultaneous weak reference light in the very medium evolving with the actual frame. That reference shares back reaction with the frame.

For actual frames with `--transverse 4`, joining at 12 gives peaks between 0.013682 and 0.013732 at all six points across unused, A-used and B-used histories. None reaches 0.1375. Lowering the threshold to 0.01 allows both receivers to decode at 13.52 in every condition. Reachability and single reception can conflict at fixed sensitivity. A change in threshold crossing time does not directly measure wave speed.

### How finely must sensitivity be tuned to let only one side read?

[Station detection](../../prototype/aether-core/src/spatial.rs) attempts decoding when the level **exceeds** the threshold. Require no detection on either side when unused and detection only on the earlier side after use. With $L$ the maximum of the four unwanted peaks and $U$ the minimum of the two wanted peaks, the sensitivity must satisfy $L\leq h<U$. This calculation uses levels alone. Expiry and decodability are checked separately with actual messages.

| Source attached to material points | $L$ | $U$ | Width / midpoint | Tested threshold |
|---|---:|---:|---:|---:|
| No transverse relaxation | 0.137312721 | 0.137786677 | 0.34457% | 0.1375 |
| Transverse relaxation time 4 | 0.013694237 | 0.013697524 | 0.02400% | 0.013696 |

Even in the latter case, `--frames --shots 12 --compact --wait 800 --side a --transverse 4 --threshold 0.013696` (use `--side b` on B) gives silence when unused, only A after A and only B after B. Both successful decodes occur at 14.72. See the three cases beginning with `link_tuned_light_`. Every threshold was tuned to measured peaks. The interval width gives no probability of noise tolerance. Sensitivity, mounting and incidence can switch the same material among duplicate, single and missed delivery.

### When can we free a communication slot?

[Two tests with actual frames](../../prototype/aether-core/tests/plasticity.rs) probe how residual deformation affects old messages.

1. On a 6×5 grid with one mode, 160 units after the first request, light energy is about $1.3\times10^{-31}$ in all three conditions. A late receiver cannot decode. The existing `level_bound` conservatively allows all strain energy to return to light. It gives $9.76\times10^{-11}$ for elasticity, 0.000179 for Maxwell relaxation and 0.872 for yield at 0.001. The first two fall below the detection floor 0.01 and `reclaim_if_quiet()` frees the slot. With yielding the slot persists and a new request returns `CapacityExceeded`. Explicit `absorb()` retains shape and allows the next request through.
2. Use 5×4 nodes, in-plane relaxation time 1 and transverse relaxation time 0.5. A second receiver measures an initially readable and still valid request 140 units later. Two points retain a transverse displacement difference of 0.167646. Light energy is $1.08\times10^{-32}$ and the bound is $3.08\times10^{-7}$. A velocity receiver cannot recover the old request. Reclamation succeeds, zeroing the transverse displacement difference while leaving the stress-free in-plane shape intact.

Loss of observability, decoding expiry and conservative slot release occur at distinct times. `Station` offers no replay of unread history. Residual physical displacement precludes inferring erasure or cryptographic secrecy from a missed detection. With thermal fluctuations active, [existing policy](THERMAL_FLUCTUATIONS.md) rules out release based solely on current energy.

<a id="symmetry"></a>

## Observation 6. Can directional differences fade while a path persists?

Place extended transceivers at $(3,4),(3,10)$ on the left and $(17,4),(17,10)$ on the right. Mirror left profiles to the right. Against one history all four positions emit weak light simultaneously. Integrate the other end's waveform using the same shape and mass weights. Normalize each source and receiver to unit mass norm. This probes a different property from peak values at fixed points or round trips emitted at different times. [All transceiver exchanges](../records/plastic_exchange.csv)

Define relative disagreement between the forward series $u_k$ and the reverse $v_k$ by

$$
R=\sqrt{\frac{2\sum_k(u_k-v_k)^2}{\sum_k(u_k^2+v_k^2)}}
$$

The values below give $100R$. For unused A positions at equal height, $R=1.18\times10^{-15}$. These measurements follow 12 pulses on A with compaction enabled.

| Wait | Left A to right A | Left A to right B | Left B to right A | Left B to right B |
|---|---:|---:|---:|---:|
| 8 | 9.032% | 9.897% | 3.728% | 3.854% |
| 800 | 0.003223% | 0.003116% | 0.005760% | 0.003229% |
| 3600 | 0.000187% | 0.000159% | 0.000267% | 0.000156% |

At wait 3,600 the broad-light bias toward the earlier side is +0.69869 pp. By then reversing the measurement on the same shape makes little difference. **A path can remember its shape while losing evidence of a preferred direction.** At wait 8 the background still moves and temperature changes as the light travels. Unidirectional flow alone cannot be inferred from the early discrepancy.

### Where the result seems to suggest relativity

Duplicate a deformed medium and impart a uniform velocity $(0.16,-0.08)$ to one copy. In a [test following the same history](../../research/aether-optics/tests/plasticity.rs) over 80 steps the maximum signal velocity difference is $6.94\times10^{-18}$ for probes given the same motion and $1.99\times10^{-3}$ for probes fixed in space. Stress-free area and shear also agree in the first comparison.

All nodes share a common time. The transformation is $x'=x+Ut,\ t'=t$. An instrument moving with the medium from the same initial state cannot determine their shared constant velocity from this light. An instrument crossing material can still detect relative motion. Of the [principles Einstein proposed in 1905](https://en.wikisource.org/wiki/On_the_Electrodynamics_of_Moving_Bodies), invariance of the speed of light in vacuum was never imposed here. The test checks classical Galilean consistency. It contains no Lorentz transformation or clock dilation.

To probe this medium, illuminate only part of it, allow it to cool and repeat the pre-exposure experiment. This gives more information than pushing the entire medium and moving with the light. An observer blind to uniform motion can measure **histories that vary by location**. What the instrument is attached to becomes a condition of the experiment.

The two answers coexist. The speed of the entire space disappears from a comoving instrument. The same instrument can ask whether something passed here before. Thermal fluctuations show how different causes can leave similar shapes. The observable is a present difference in the medium. A unique past need never follow.

## Limits for distributed systems

| Observation | Communication analogue | Open limitation |
|---|---|---|
| A later signal can strengthen on the previously used side without listing destinations | Requests tend toward previously used workers | Automatic assignment by current load remains unproved and may amplify congestion |
| Mounting the source differently reverses the response to focused light | Leaving a service on the same material and redeploying at the same spatial coordinates give history different meanings | Stable ranking across placements |
| Other materials develop a dense band in the middle too | The propagation environment changes without a forwarding table | Interior guidance independent of the endpoints and reachability of arbitrary destinations |
| Both, one or neither may receive | Deduplication, retries and deadlines need design | Exactly-once execution, ordering or delivery guarantees |
| Residual stress can prevent reclamation after reception fails | Mode capacity can run out first | Safe release based solely on when an old request becomes unreadable |

A path here means a transport bias in a shared medium. In concentrated runs the input supplies the initial asymmetry. Long-term stability in a loop where the last recipient determines the next emission and state synchronization across independent processes remain untested. Normal `Aether` and NATS delivery policies remain unchanged.

<a id="repeat"></a>

## Verification and replication

The original archive contained **417 files and 206,316 data rows**. There were 393 numerical `plastic_lab` runs, 22 `plastic_link` reception tests and two small experiments. All 24 cases beginning with `verify_` matched the corresponding original bytes, including comparisons at selected times from longer records. The archive samples chosen conditions and does not represent 417 independent trials.

The [experiment index](../records/plastic_cases.csv) gives `case`, output type, example name, arguments, exit status, row count, environment, batch number and SHA-256 of the original CSV. These hashes identify archived files. Other floating-point environments may differ in the last bit. Entries beginning with `verify_` serve as repeat checks and are excluded from independent sample counts.

```sh
d=$(mktemp -d)
rustc --edition=2021 -Funsafe_code -Copt-level=2 -Ccodegen-units=1 \
  --crate-name=aether_optics --crate-type=lib research/aether-optics/src/lib.rs \
  -o "$d/libaether_optics.rlib"
rustc --edition=2021 -Funsafe_code -Copt-level=2 -Ccodegen-units=1 \
  --extern aether_optics="$d/libaether_optics.rlib" \
  prototype/aether-core/examples/plastic_lab.rs -o "$d/plastic_lab"
rustc --edition=2021 -Funsafe_code -Copt-level=2 -Ccodegen-units=1 \
  prototype/aether-core/examples/plastic_summary.rs -o "$d/plastic_summary"
"$d/plastic_lab" --help
"$d/plastic_lab" --shots 1 --compact --wait 8 --side a > "$d/a.csv"
"$d/plastic_lab" --shots 1 --compact --wait 8 --side b > "$d/b.csv"
"$d/plastic_summary" pairs "$d/a.csv" "$d/b.csv"
```

[`plastic_summary`](../../prototype/aether-core/examples/plastic_summary.rs) reads completed CSVs and builds the following tables without rerunning the simulation. If using the experiment archive with originals, run `shasum -a 256 -c SHA256SUMS` in its extracted directory to check files. Run `sh replay.sh rebuilt` to build ten summaries in a fresh `rebuilt` directory and compare them with the supplied tables. Case names are input filenames without extensions. Paired inputs take `A.csv B.csv` in that order and allow successive pairs. Comparisons match times and specimens.

| `plastic_lab` output | `plastic_summary` subcommand | Result |
|---|---|---|
| Default, `--controls`, `--isolate`, `--ablate` | `readouts` | [State just before readout and broad material-point probe](../records/plastic_readouts.csv) |
| Same, paired A/B | `pairs` / `focus` | [Broad probe](../records/plastic_contrasts.csv) / [Focused one-sided probe](../records/plastic_focus.csv) |
| `--history 4` | `history` | [Time to quiet, extrema and final state](../records/plastic_histories.csv) |
| `--map` | `sections` / `connectivity` (paired for the latter) | [Material by column](../records/plastic_sections.csv) / [Connectivity of dense cells](../records/plastic_connectivity.csv) |
| Paired `--flux` | `flux` | [Net throughput and lateral transfer](../records/plastic_flux.csv) |
| Paired `--flux` | `aperture` | [Throughput within the width of the narrow source](../records/plastic_aperture.csv) |
| Paired `--widths` | `widths` | [Measured center displacement and width](../records/plastic_widths.csv) |
| `--exchange` | `exchange` | [Waveform differences under exchange of source and receiver](../records/plastic_exchange.csv) |

In `readouts`, `shape,rest,elastic,area,compact` give RMS current, stress-free and elastic shear, $1-J$ and $1-J_p$ respectively. `changed_share` is the fraction of elements where stress-free shear or $1-J_p$ exceeds $10^{-4}$. `wind` is RMS in-plane speed. `shear_work,compact_work` give total plastic dissipation. `bath` gives net heat lost to the surroundings. `balance_error` subtracts cumulative input from energy including exported heat. Even for stationary specimens the state fields record the original medium immediately before extraction.

Only the actual message tests use the existing external libraries. Here is a short smoke test.

```sh
cargo run -q --locked --offline -j 1 --manifest-path prototype/Cargo.toml -p aether-core --example plastic_link -- \
  --frames --shots 1 --compact --wait 8 --join 12 --threshold 0.05
```

In the [actual frame records](../records/plastic_links.csv), `extracted` measures residual light removed, always zero for `--frames`. Empty `decoded` means no reception in the observation window. `reference_error` is the maximum over time of the intensity difference between the probe and the new frame in the same field. It stays below $5.14\times10^{-16}$ for every receiver in the 22 experiments.

Long, fine-grid and repeated runs are CPU intensive. Numerical runs used private Kaggle CPU sessions with synthetic inputs only. Small frame tests and verification ran on macOS. Verification used Rust 1.92.0-nightly (2025-09-15). To preserve units when refining space by $s$, `--grid` sets physical node spacing to $1/s$ and scales the physical step by $1/s$ (one flag gives $s=2$). In grid units multiply length, time, viscosity, thermal conductivity and relaxation time by $s$, injected work by $s^2$ and absorption rate and surface heat transfer coefficient by $1/s$. `--refine` halves only the time step.

### Numerical limits

- In [shear, heat balance and observer tests](../../research/aether-optics/tests/plasticity.rs) using two stages and modulus slope 2, steps of 0.08, 0.04 and 0.02 give maximum relative energy errors of $7.57\times10^{-5},1.71\times10^{-5},4.17\times10^{-6}$. A separate case with simultaneous in-plane and transverse flow gives decreasing maximum absolute errors of $1.71\times10^{-6},3.47\times10^{-7},8.16\times10^{-8}$ after accounting for additional emissions.
- Across five in-plane materials with 12 earlier pulses and waits through 3,600, the largest sampled balance error divided by total input 2.88 stays below $1.86\times10^{-5}$. Total momentum magnitude stays below $4.6\times10^{-16}$ and absolute angular momentum below $3.1\times10^{-15}$. With the main transverse spring also flowing at time 4 another sample gives maximum relative balance error $3.68\times10^{-5}$. The thermoelastic correction to internal energy makes a direct comparison of `bath` alone with total input misleading.
- With standard compaction, a wait of 800 and a broad material-point probe, halving only the time step changes the result from +0.811066 to +0.810734 pp. Doubling both spatial dimensions as well gives +0.905919 pp. Spatial convergence remains open. Across the 21 rows of `--shots 4 --wait 16 --compact --controls` the largest absolute difference between Linux and macOS is below $1.60\times10^{-15}$.
- This two-dimensional finite-element model keeps its neighbors fixed. Large shear can collapse triangles. It omits particle exchange, fracture, out-of-plane bypass in three dimensions, plastic annealing and relativistic synchronization with external clocks. Deformation may still fade after observation ends.
