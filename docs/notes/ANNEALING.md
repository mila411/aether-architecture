# When does the ether forget an old light path?

In [the plasticity experiment](PLASTICITY.md) a stress-free shape survived the passing light. Now we add a force tending to recover the shape and a mechanism for loaded bonds to come apart and reconnect in another orientation. We observe **shape, bonds, the next light and decoded requests**. The four change at different times.

## Move only the rest interval

Four flashes from side A then 3 from side B. Finally send the same request across the full entrance. Two receivers each integrate local light. The sender names neither receiver. Give both samples a rest of 64 time units, changing only where it falls.

| Order from time 0 | A emission times | B emission times | Request time | Integral at A | Integral at B | Reader and time since emission |
|---|---|---|---:|---:|---:|---|
| Rest → A4 → B3 | 64, 72, 80, 88 | 96, 104, 112 | 120 | 0.072788 | 0.070177 | A only, 21.36 |
| A4 → rest → B3 | 0, 8, 16, 24 | 96, 104, 112 | 120 | 0.069679 | 0.074201 | B only, 20.16 |

**Even with the same 7 flashes in order and the same times for the last 3, the gap since the first 4 changed the reader.** No communication follows request emission in this comparison. Integrals are maxima while current amplitude meets the decoding floor. Both thresholds are 0.071. Join 6 time units after the request and stop observing after 32. All quantities are dimensionless. See `link_recent` and `link_gap` in [the real-frame record](../records/anneal_links.csv).

- With bonds fixed in their original distribution or slow to recover, A alone read in both trials.
- Exchanging sides gave B alone → both. Grid refinement gave both → B alone. Both comparisons reversed the order of integrals, but the same threshold does not always reach exactly one site.
- The regions absorbing earlier light, the connected changes in bonds and the areas reached by later light differ. In particular, preserving only the interior changes decreased work passing through a narrow strip under same-side focused light in all 39 comparisons.

This model shows that **material history can change where a new request is received**. The next emission site is an external input. Autonomous destination search, a self-sustaining waveguide and guaranteed unique delivery remain unverified.

| Question | Record |
|---|---|
| [What properties did we add?](#material) | Temperature-dependent flow, two bond orientations and energy accounting |
| [How fast do shape and bonds recover?](#repair) | [Recovery times on 30 vertices](../records/anneal_cells.csv) and [regrowth of vanished bonds](../records/anneal_repair.csv) |
| [How do rest, heat and rewriting differ?](#competition) | [Absorbed work over time](../records/anneal_readings.csv) and [side exchange controls](../records/anneal_pairs.csv) |
| [Can a new strip form after an old one vanishes?](#paths) | [Individual bond orientations](../records/anneal_orientations.csv), [connected regions](../records/anneal_paths.csv) and [work crossing a section](../records/anneal_cuts.csv) |
| [Can we read requests with the same sensitivity?](#receivers) | [Actual decoding](../records/anneal_links.csv) and [admissible thresholds](../records/anneal_windows.csv) |
| [What if the entrance stays fixed and receivers return light?](#local) | [Response sequences](../records/anneal_cycles.csv) and [local light and heat](../records/anneal_loop.csv) |
| [Reproduction and errors](#repeat) | [Commands, row counts and SHA-256 per experiment](../records/anneal_cases.csv) |

### Reproduce the first two rows

Run from the repository root with dependencies available locally. We use numerical Rust experiments and in-memory `Wave` frames. No external services, certificates or real data are involved.

```sh
cargo rustc -q --locked --offline -j 1 --manifest-path prototype/Cargo.toml -p aether-core --example anneal_link \
  --config profile.dev.package.aether-optics.opt-level=3 -- -Copt-level=3 -Ccodegen-units=1
prototype/target/debug/examples/anneal_link --idle 64 --a 4 --b 3
prototype/target/debug/examples/anneal_link --a 4 --idle 64 --b 3
```

Rows with nonnegative `dose_decoded` denote actual readers. The value is elapsed time since the request and `-1` indicates no read by the end. Append `--locked` to the **binary’s arguments** to retain initial bond elasticity but stop exchange. Cargo’s `--locked` pins dependencies.

<a id="material"></a>

## 1. Forces that restore shape and rearrange bonds

[Maxwell’s “Ether”](https://en.wikisource.org/wiki/Encyclop%C3%A6dia_Britannica%2C_Ninth_Edition/Ether_%282.%29) discusses the medium holding energy between source and absorber, with elasticity and finite density to support oscillation. The laws of annealing and bonding here are our hypotheses for taking this further in a digital space.

In densified silica glass, network heterogeneity reportedly intensifies during part of an anneal even as density decreases monotonically. [Cornet et al., J. Chem. Phys. 146, 094504 (2017)](https://arxiv.org/abs/2402.05315) led us to measure stress-free area and bond orientation separately. We also drew on [the polymer network model of Wagner, Hobbs and Vernerey (2021)](https://doi.org/10.1039/D1SM00753J) for bonding and dissociation. We import no material constants and fit no physical glass or polymer.

### API

Choose [annealing](../../research/aether-optics/src/elastic/annealing.rs) and [bond exchange](../../research/aether-optics/src/elastic/bonds.rs) independently. The small example adds a little external heat. Comparisons with cooling use [the 30-vertex example](../../research/aether-optics/examples/anneal_cell.rs).

```rust
use aether_optics::{
    Annealing, BondExchange, Compaction, Dissipation, ElasticSheet, Material, Viscoplasticity,
};

fn main() -> Result<(), &'static str> {
    let mut sheet = ElasticSheet::<1>::uniform(6, 5, Material::REFERENCE, 0.08)?
        .with_dissipation(Dissipation::viscous(0.16))?
        .with_viscoplasticity(Viscoplasticity {
            compaction: Some(Compaction {
                time: 4.0, yield_compression: 0.0002, limit: 0.12,
            }),
            ..Viscoplasticity::maxwell(4.0)
        })?
        .with_annealing(Annealing {
            shear_memory: 0.025, area_memory: 0.025, activation: 5.0,
        })?
        .with_bond_exchange(BondExchange {
            mechanical: 0.1, optical: 0.8, cohesion: 0.0003,
            rate: 1.0 / 120.0, activation: 5.0,
        })?;
    sheet.kick_with_work(0, 0.2, |p| if p == [2, 2] { 1.0 } else { 0.0 })?;
    for _ in 0..100 { sheet.advance()?; }
    let supplied = sheet.deposit_heat(|_, node| 0.1 * node.capacity)?;
    for _ in 0..100 { sheet.advance()?; }
    let b = sheet.balance();
    println!("external heat {supplied}, bond work {}", b.generated.rearrangement);
    println!("first cell {:?}", sheet.bond_cells().next());
    println!("residual {}", b.accounted_energy() - 0.2 - supplied);
    Ok(())
}
```

Configure before the first time step. Annealing requires in-plane plasticity. `area_memory > 0` also needs `Compaction`. Add the bond network to an unstrained sheet with heat capacity. `deposit_heat` returns external heat supplied. On valid input it updates temperatures and forces without changing time, node positions, light or bond count at that instant. Negative heat, nonfinite values and properties outside the allowed range are rejected. The same operation through `SpatialAether` consumes no communication slot.

### Temperature changes the rate

Let reference absolute temperature be 1 and temperature rise $\theta$. Normalize the [Arrhenius expression](https://goldbook.iupac.org/terms/view/A00446) by its reference-temperature value to give local flow and bond exchange the same form of rate multiplier. Each process can have its own activation coefficient $Q$ and reference time $\tau$. For a half step $h=\Delta t/2$,

$$
T=1+\theta>0,\qquad
a(T)=\exp\{Q(1-1/T)\},\qquad
f=1-\exp[-h\,a(T)/\tau].
$$

At $Q=0$ temperature no longer accelerates evolution. The clock still runs at $T=1$. Higher temperature speeds both relaxation and structural change under continued optical loading. Warming need not erase history. Average the 3 vertex temperatures on a triangle for in-plane plasticity and the 4 on a square for bonds. Read all relevant temperatures together at the start of each process to prevent heat just released by a neighbor in a sweep from accelerating only later elements.

### Recovery of the stress-free shape

Extend [the in-plane flow law](../../research/aether-optics/src/elastic/plasticity.rs). Let $F$ denote the current deformation gradient, $C=F^\mathsf{T}F$ and $J=\det F>0$ the area ratio. The stress-free area ratio is $e^{-p}$. Store shear in a symmetric positive definite inverse metric $B$ with $\det B=1$. Initialize $B=I,p=0$. With $z=\ln J+p$ and $r=\lambda_0/\mu_0$, a triangle of reference area $1/2$ has in-plane energy at reference temperature

$$
W_0=\frac{\mu_0}{4}\left[
\operatorname{tr}(CB)-2J+2(e^z-1-z)+rz^2
+\kappa_s(\operatorname{tr}B-2)+(1+r)\kappa_p p^2
\right].
$$

The last 2 terms store more energy as shape departs from its initial condition. The same force acts during deformation and recovery. At a fixed instantaneous shape define $M=C+\kappa_s I$ and $j_*=\sqrt{\det M}$. The shear minimum is $B_*=j_* M^{-1}$. The implementation uses

$$
s^2=\operatorname{tr}(MB)/j_*-2,\qquad
s'=s-f\max(s-s_y,0)
$$

to advance from $B$ toward $B_*$ with determinant preserved. Work released is $\mu_0 j_*(s^2-s'^2)/4$. Flow stops below yield $s_y$. `rest_shear` gives stress-free shape shear and `elastic_shear` the mismatch between current and stress-free shapes. Here $s$ tests flow including the restoring force.

At $\kappa_p>0$ both compaction and area recovery are possible. Let $k=(1+r)\kappa_p$ and choose direction by the derivative sign. $c$ is the compaction yield threshold.

$$
D=e^z-1+rz+kp,\qquad
d=\begin{cases}
-D & D>0,\\
\max\{0,-D-(1-e^{-c}+rc)\}& D\le0,
\end{cases}
\qquad
p'=\operatorname{clip}_{[0,p_{\max}]}
\left(p+f\frac{d}{\max(1,e^z)+r+k}\right).
$$

The denominator bounds curvature over the step. Only compaction meets resistance. Work is the change in $W_0$. Setting $\kappa_p=0$ explicitly restores the previous one-way compaction law and differs from approaching zero through positive values. `Annealing::default()` preserves the earlier flow law including timing.

### Rearranging bonds in each square

Retain the original triangles and mass and add massless springs in two directions. Positive slope, negative slope and unbound fractions are $m=(m_+,m_-,m_0)$. Each component is nonnegative, the sum is 1 and the initial vector is $m_*=(1/2,1/2,0)$. There is no exchange across squares. Let $\ell_d$ be a diagonal length and $\Delta u_{dn}$ the endpoint displacement difference in each transverse mode.

$$
E_d=\frac{k_m}{2}(\ell_d-\sqrt{2})^2+\frac{k_o}{2}\sum_n(\Delta u_{dn})^2,\quad
V=m_+E_++m_-E_-+\frac{H}{2}\lVert m-m_*\rVert^2.
$$

The same $V$ determines both nodal forces and bond fraction changes. $H>0$ controls the return toward the original distribution. `rate` is $1/\tau_b$ at reference temperature. Zero freezes the distribution. At fixed load for half a step,

$$
m'=\Pi_\Delta\left((1-f)m+f\left[m_*-(E_+,E_-,0)/H\right]\right).
$$

$\Pi_\Delta$ projects in Euclidean distance onto three nonnegative components summing to 1. In the interior the step equals exponential relaxation at constant load. At edges or vertices solve for a constrained minimum. We have $V(m')\le V(m)$ and distribute the decrease equally among 4 vertices. At $m_d=0$ the corresponding diagonal force vanishes. It returns when the fraction becomes positive. The change in $V$ includes work to stretch a spring upon rebinding. The underlying triangles stay continuous. Fracture welding and atomic transport are outside this model.

For transverse displacement of constant gradient, bonds contribute the following optical stiffness in reference coordinates.

$$
K=k_o\begin{pmatrix}
m_++m_- & m_+-m_-\\
m_+-m_- & m_++m_-
\end{pmatrix}
$$

The sum sets weakening and the difference sets directional dependence. `bond_cells()` exposes `bound`, `unbound()` and `optical_tensor`. Background elastic stiffness remains separate. Changing bonds changes the equations of the next wave. Material properties store no send history, destination, path number, usage count or idle duration.

### Where work goes

- `Balance::hardening` represents stored in-plane restoring energy and `bond_storage` the energy stored by changing the bond distribution. Both already belong to `strain`. In-plane diagonal spring energy enters `strain` and transverse energy enters `optical`.
- `Heat::compaction` accounts for dissipation during compaction and `decompaction` during recovery. Both belong to `mechanical()`. Bond exchange can be driven by both transverse and in-plane motion, so it has its own `rearrangement` counted once in `total()`.
- In [the temperature-dependent elastic medium](THERMAL_FEEDBACK.md) let $b$ be the spring temperature coefficient and $\beta$ the thermal pressure coefficient. The thermoelastic term is $D=bW_\mathrm{ref}-\beta\ln J/2$. Here $W_\mathrm{ref}$ gives reference work of temperature-sensitive springs including the new in-plane storage. Internal energy adds kinetic energy and temperature-independent springs to $W_\mathrm{ref}+C_\mathrm{heat}\theta-D$. If flow at fixed position reduces reference work by $L$, sensible heat changes by $(1-b)L$. Local cooling is possible at $b=2$. Accumulated dissipation differs from net warming. The diagonal springs are independent of temperature, so all exchange work enters sensible heat.
- For applied work $W_\mathrm{in}$ and external heating $Q_\mathrm{in}$, starting at zero energy take residual `balance.accounted_energy() - W_in - Q_in`. Net heat released to the bath is already in `accounted_energy()`. Avoid adding `generated` again.

Existing code listing all fields of `Heat` and `Balance` must also initialize the additions. For zeros use `..Default::default()`. Sheets without these mechanisms allocate no bond or temperature multiplier arrays.

<a id="repair"></a>

## 2. Split one sample and heat only one copy

[anneal_cell](../../research/aether-optics/examples/anneal_cell.rs) uses 6×5 vertices, 40 triangles and 20 squares. Supply one flash of work 0.2 and wait 40. In the standard `mobile` sample optical energy then stands at about $1.06\times10^{-10}$. Call this elapsed time 0. Duplicate the state and heat all vertices in one copy alone by $\Delta T=0.25$. External heat is 5, or 25 times the first flash’s work, deliberately large to isolate the effect of heat.

Use $\Delta t=0.1$, $\tau_s=\tau_p=1.1$, $\kappa_s=\kappa_p=0.025$, $\tau_b=50$, $Q=6$, $k_m=0$, $k_o=0.8$ and $H=0.0003$ with surface cooling coefficient 0.025. For `mobile` disable thermal expansion and thermal changes of modulus and viscosity to isolate the temperature dependence of rates.

The table gives elapsed time to first reach half the starting value, linearly interpolated between observations spaced by 5. We fit no single exponential. Shear and compaction $1-e^{-p}$ use root mean square (RMS) over triangles. Unbound fraction is a mean over squares. [Summary and final values](../records/anneal_cells.csv)

| Sample | Heating | Stress-free shear | Compaction | Unbound fraction | Stress-free shear at elapsed 320 |
|---|---:|---:|---:|---:|---:|
| `mobile` | 0 | 44.22 | 42.90 | 34.14 | 4.80e−6 |
| `mobile` | 5 | 25.76 | 23.91 | 11.92 | 2.53e−6 |
| Fixed temperature multiplier `constant` | 0 and 5 | 44.67 | 43.34 | 34.67 | 4.59e−6 |
| No in-plane annealing `one_way` | 5 | Unreached | Unreached | 11.92 | 1.18e−3 |
| Yield 0.0002 `yield` | 5 | Unreached | Unreached | 11.92 | 1.02e−3 |
| Also couple expansion, stiffness and viscosity `coupled` | 0 | 44.17 | Zero initially | 34.15 | 4.59e−6 |
| `coupled` | 5 | 23.95 | Zero initially | 11.97 | 2.29e−6 |

Shear in `mobile` fell to 0.69% of its initial $6.95\times10^{-4}$ with natural cooling and 0.36% with heating. In `yield` shear and compaction stayed unchanged through elapsed 320 even as unbound fraction recovered. **Increasing the rate may leave a condition that stops flow intact.** Since every material law acts before illumination, only pairs copied from the same sample share an initial state across rows.

Without mechanical diagonal springs and in the limit of vanishing transverse load, the bond equation predicts the following for one square.

$$
m_0(t)=m_0(0)\exp\left[-\frac{1}{\tau_b}\int_0^t a(T(t'))\,dt'\right]
$$

Using temperature of square $(2,2)$ and trapezoidal integration over time gave maximum absolute discrepancy at most $5.22\times10^{-8}$ between prediction and observation. We do not extend this expression to the whole sample under temperature gradients or load, shear or reception.

### What remains even without light

In `dark` with heat alone, current shear RMS reached $3.31\times10^{-4}$ at elapsed time 5. Another dark experiment used [thermal fluctuations](THERMAL_FLUCTUATIONS.md) with coefficient $10^{-6}$ and seeds 1, 2 and 3. At absolute time 360 the one-way compaction law gave RMS compaction 0.05119–0.05201. Allowing recovery gave 0.00111–0.00132. Deformation from fluctuations persists even there. Three cases cannot establish long-term equilibrium or a probability distribution.

### Does a spring that reached zero actually reconnect?

In the next section’s medium of 25×15 vertices reduce only $H$ to 0.00005 and illuminate side A at 0, 8, 16 and 24. Follow all 672 diagonals at fixed material coordinates immediately after every time update. Only the instrument holds an `ever_empty` flag. [Records every 8 units](../records/anneal_repair.csv)

| Time | Currently zero | Ever zero | Of those, at least 90% of original | Mean unbound fraction |
|---:|---:|---:|---:|---:|
| 24 | 40 | 91 | 0 | 0.2393 |
| 32 | 51 | 115 | 0 | 0.2952 |
| 40 | 4 | 133 | 0 | 0.3134 |
| 48 | 2 | 137 | 0 | 0.3035 |
| 56 | 0 | 137 | 0 | 0.2870 |
| 320 | 0 | 137 | 108 | 0.0317 |
| 328 | 0 | 137 | 121 | 0.0296 |
| 336 | 0 | 137 | 137 | 0.0277 |

Some diagonals vanished for the first time after the last emission. By time 56 all vanished springs could transmit force again but none had regained 90% strength. The first **observation** of all 137 simultaneously reaching at least 0.45 against initial 0.5 was at 336. Full restoration time remains unmeasured.

<a id="competition"></a>

## 3. Send new light while old light still matters

### Separate transmission and measurement

Neither [the input procedure](../../prototype/aether-core/examples/thermal/anneal.rs) nor [the source](../../prototype/aether-core/examples/thermal/plastic.rs) reads reception results. The default medium has 25×15 vertices. Specify source, absorbing region and structural measurement region in undeformed material coordinates and move them with the medium. Fix both receivers in laboratory coordinates.

| Item | Setting |
|---|---|
| Reference medium | $\rho_0=\mu_0=\lambda_0=1$, $\Delta t=0.08$, in-plane viscosity 0.16, optical viscosity 0.10, specific heat 0.1, thermal conductivity 0.05, surface cooling coefficient 0.002 |
| Temperature feedback | Expansion coefficient 0.03, modulus slope 2, viscosity slope 1. Thermal fluctuations off |
| Reference shape | $\tau_s=\tau_p=4$, $s_y=0$, $c=0.0002$, $p_\mathrm{max}=0.12$, $\kappa_s=\kappa_p=0.025$, $Q=5$ |
| Bonds | $k_m=0.10$, $k_o=0.8$, $H=0.0003$, $\tau_b=120$, $Q=5$ |
| Earlier light | Excite only $x<6$. Centers A at $y=4$ and B at $y=10$. Gaussian width 1.9, work 0.24 per flash, spacing 8 |
| Later light | Work 0.00017 across the same entrance. Also test equal-work light focused on A or B |
| Readout | Both halves of absorbing layer $x\ge19$ and laboratory points $(19,4),(19,10)$. Observe for 32 after later emission |

`--a 4` emits at 0, 8, 16 and 24 and advances to 32. `--read` measures at the specified time, with the final state always included. [anneal_lab](../../prototype/aether-core/examples/anneal_lab.rs) sends prior light in 2 modes for A and B. Even when pulses on one side overlap, `kick_with_work` matches actual added work. `--independent` uses a distinct orthogonal mode per flash, corresponding to emission with real frames below.

`live` copies the current sheet, then advances weak [LightProbes](../../research/aether-optics/src/elastic/drag.rs) alongside the field without further prior pulses. Probes exert no backreaction. For `cold` transfer only current shape, density $\rho_0/J$ and bonds to a separate [FrozenOptics](../../research/aether-optics/src/elastic/frozen.rs) sample at reference temperature, at rest and with structure fixed. `cold` is an intervention distinct from waiting for actual cooling. Measurements leave the original history untouched.

[Exposure integration](../../prototype/aether-core/examples/thermal/readout.rs) divides $y=7$ equally and defines $w_A,w_B$ as work absorbed in each half divided by incident work. A’s share $P_A=100w_A/(w_A+w_B)$ is a **percentage conditional on absorption**. We also save the amounts in [readings](../records/anneal_readings.csv). In an unused sheet $P_A$ is 49.59769%. Create a pair exchanging all emission locations and compute

$$
C=\tfrac12(P_A^{A\ldots}-P_A^{B\ldots}),\qquad
b_\mathrm{pair}=\tfrac12(P_A^{A\ldots}+P_A^{B\ldots})-50
$$

Positive $C$ favors the side used first and negative the opposite. $b_\mathrm{pair}$ measures the component surviving exchange from causes such as the grid. Units are percentage points. For example `live` gives 57.100% for A4 and 42.366% for B4, hence $C=+7.367$ and $b_\mathrm{pair}=-0.267$.

### How much fades naturally?

After A4 wait until time 64, measure and immediately give one copy uniform heating $\Delta T=0.2$. Input heat is 6.72 versus prior light work of 0.96. Use `cold` for comparison and subtract a dark sample at the same time from each column. For the heated branch use the equally heated dark `heat_dark`. [quiet_a, heated_a and heat_dark](../records/anneal_readings.csv)

| Time | Increase in $P_A$ under natural cooling | Increase with heat | Mean unbound fraction under natural cooling | Mean unbound fraction with heat |
|---:|---:|---:|---:|---:|
| 32 | +10.043 | +10.043 | 0.07837 | 0.07837 |
| 64, just before heating | +7.685 | +7.685 | 0.06621 | 0.06621 |
| 128 | +4.380 | +3.052 | 0.03821 | 0.02803 |
| 224 | +1.933 | +1.210 | 0.01706 | 0.01130 |
| 384 | +0.508 | +0.313 | 0.00449 | 0.00292 |

Final $P_A$ on the heated side was 49.911%. Even below 50% it favored A relative to the equally heated dark case. Ignoring the unused baseline could make a weakening old history look like a new B path.

### Separate which places change

Compare A4 → B4 → A4 with B4 → A4 → B4. Vary retention of shape, density, bonds and regions including entrance and interior. In `shape` reset bonds to their original distribution. From `links` onward reset shape and density and transfer only bonds from selected locations. Every sample has the same diagonal springs with $m_+=m_-=1/2$ in unused areas. See `zones` and `zones_ba` in [the side-exchange summary](../records/anneal_pairs.csv).

| Sample | $C$ at 32 after initial 4 flashes | 64 after 4 opposite flashes | 96 after 4 original-side flashes |
|---|---:|---:|---:|
| Evolve from this instant `live` | +7.367 | −1.753 | +5.687 |
| Shape, density and bonds `cold` | +9.868 | −3.673 | +8.007 |
| Shape and density `shape` | +0.186 | −0.042 | +0.161 |
| Bonds alone `links` | +9.684 | −3.607 | +7.781 |
| Entrance $x<6$ | +7.425 | −2.837 | +6.082 |
| Interior $6\le x<19$ | +2.238 | −0.726 | +1.236 |
| Absorbing layer $x\ge19$ | +0.092 | +0.018 | +0.035 |
| Everything except entrance | +2.325 | −0.709 | +1.257 |
| Unused `virgin` | 0 | 0 | 0 |

At time 64 A4 → B4 gave $P_A$ of 46.10%. Waiting in darkness for the first 32 and applying B4 gave 39.91%. Concentrating equal work in A8 gave 64.33%. A’s history persists even after the bias starts favoring B. In `modes`, a variant of `live` assigning each prior pulse its own mode, $P_A$ progressed through 57.01%, 48.27% and 56.13%.

The opening **experiment moving only the rest interval** also used independent modes and exchanged sides. At time 120 in `recent` and `gap`, $C$ changed from +1.502 to −1.054 for `live`, +0.430 to −3.243 for `cold`, +0.416 to −3.179 for `links` and +0.015 to −0.051 for `shape`. Even interior bonds alone changed sign from +0.263 to −0.566. The bond distribution reproduced bias without heat or motion. The transfer results are nonadditive and cannot give fractional contributions of each factor.

### Heat the old side or the new one?

At time 32 just before illuminating B supply external heat 0.96 once. Local heating centers on A or B with width 2 along $y$ and the same distribution from entrance to exit. `--heat-a` and `--heat-b` give maximum rise 0.0818335 and uniform heating gives 0.0285714. We match actual heat supplied by weighting with the nodal heat capacities.

| Added heat | $P_A$ at time 64, $Q=5$ | $Q=0$, temperature-dependent expansion, modulus and viscosity |
|---|---:|---:|
| None | 46.10% | 47.84% |
| Old side A | 45.67% | 48.07% |
| New side B | 44.97% | 48.16% |
| Uniform | 45.30% | Unmeasured |

Comparing `cold` samples here, heating the new side gave 0.70 percentage points more bias toward B. At $Q=0$ the difference reversed to about 0.09 points. Heat accelerates both removal of old deformation and creation of new deformation. We vary $Q$ from the start so the states at time 32 already differ between $Q$ values. [on_old, on_new, uniform and controls without temperature multiplier](../records/anneal_readings.csv)

### Ease of recovery and ease of writing

Hold $H\tau_b=0.036$ fixed to match the small-step coefficient multiplying load in the bond equation. This matches initial $f/H\simeq h\,a(T)/(H\tau_b)$. Full load histories and saturated responses can differ. The experiment also varies $H$. [slow_ab, switch_ab and fast_ab](../records/anneal_readings.csv)

| $\tau_b$ | $H$ | 32 after A4 | 56 after adding B3 | 64 after adding B4 | 96 after adding A4 again |
|---:|---:|---:|---:|---:|---:|
| 12000 | 0.000003 | 61.26% | 53.08% | 48.92% | 59.57% |
| 120 | 0.0003 | 59.64% | 49.76% | 46.10% | 58.02% |
| 30 | 0.0012 | 55.97% | 46.72% | 44.99% | 54.87% |

The table gives $P_A$ for `cold`. Faster recovery favored the new side sooner but also weakened the initial bias. In the slowest case B’s share was slightly larger at time 64 yet the integrating receiver below could not read a request at B.

<a id="paths"></a>

## 4. Connecting a structure and guiding light

### Did bonds change orientation in place?

The unbound fraction $m_0$ alone misses reattachment of the same number of bonds in different directions. Follow each square and check the sign of $d=m_+-m_-$. The two eigenvalues of optical stiffness added by diagonal springs are $2k_o m_+,2k_o m_-$. When $d$ changes sign, the diagonal contributing greater stiffness switches too.

Consider interior square $(6,6)$ during A4 → B8 → A8. In the side-exchanged pair use its mirror $(6,7)$. Reflection exchanges the diagonals so we expect the opposite sign for mirrored $d$. The table shows the site with the highest score defined below within the interior.

| Time | $m_+$ | $m_-$ | Unbound fraction | $d$ | Mirrored $d$ |
|---:|---:|---:|---:|---:|---:|
| 32 | 0.42069 | 0.48793 | 0.09139 | −0.06724 | +0.05672 |
| 96 | 0.45467 | 0.40104 | 0.14428 | +0.05363 | −0.05112 |
| 160 | 0.27549 | 0.42619 | 0.29832 | −0.15070 | +0.14972 |

Unbound fraction rose over the three observations. At the same time positive-slope bonds grew from 32 to 96 and negative-slope bonds from 96 to 160. Total count alone cannot represent that exchange.

In [results for all squares](../records/anneal_orientations.csv) use $d_1,d_2,d_3$ at the three original times and $e_1,e_2,e_3$ at the mirror to form $v=(d_1,-d_2,d_3,-e_1,e_2,-e_3)$ and score $\max(\min v,\min(-v))$. A positive value means both experiments changed dominant direction twice and signs opposed the mirror at each time. Above 0.02 all 6 differences in bond fractions exceed 2 percentage points. This threshold serves only for post-measurement comparison.

| Earlier light pair | Interior squares | Score > 0 | > 0.01 | > 0.02 | > 0.05 |
|---|---:|---:|---:|---:|---:|
| 4 each, 32, 64, 96 | 182 | 31 | 19 | 5 | 0 |
| 4, 8 and 8 flashes, 32, 96, 160 | 182 | 50 | 41 | 31 | 1 |

The test shows changes in the principal direction of local optical stiffness. The brightest path across the whole sheet is a separate measurement.

### Loss of an old strip and appearance of a new one

Measure structure using `--map` independently of optical readout. Compare A4 → B8 → A8 with B4 → A8 → B8. Within $6\le x<19$ excluding entrance and absorber take a strip of width 4 centered on the initial side and follow squares sharing edges. Corner contact never connects squares.

On the first side take the lower unbound fraction in each square across the two experiments after aligning sides. Subtract the larger of the two at the mirrored site on the other side. Find a path crossing all 13 columns that maximizes **the minimum difference on the path**. Repeat for the opposite side. A positive value allows crossing entirely through squares that lost more bonds than the other side in both experiments. A negative value requires at least one violation. Only [the Rust reducer after measurement](../../prototype/aether-core/examples/thermal/records.rs) makes this comparison.

| Time | First-side connectivity score | Opposite-side score | Full-width probe $C$, `cold` |
|---:|---:|---:|---:|
| 32 | +0.03849 | −0.14066 | +9.868 |
| 56 | +0.02276 | −0.01997 | +0.074 |
| **64** | **−0.04322** | **−0.00688** | **−3.673** |
| 72 | −0.09095 | +0.00445 | −6.856 |
| 96 | −0.24354 | +0.04973 | −11.828 |
| 120 | −0.06152 | +0.03448 | −0.382 |
| **128** | **−0.01288** | **−0.01701** | **+3.025** |
| 136 | −0.00176 | −0.08635 | +6.107 |
| 144 | +0.00919 | −0.13980 | +8.545 |

**Both times, the next light already favored the opposite side while neither side had a continuous strip.** At time 128 even mean unbound fraction on the original side, 0.187, remained below 0.200 on the opposite side. Neither connectivity nor area averages determine where light goes. The disappearing strip met a strict relative criterion. Earlier structure could still remain. Compare `long_ab` in [path coordinates and scores](../records/anneal_paths.csv) and `long_trace` in [side exchange results](../records/anneal_pairs.csv).

### Does restoring the entrance carry extra work through a narrow strip?

Use A4 → B4 → A4 and its reversed pair. Preserve history **only in interior bonds**. Integrate work crossing each cut to the right over 32 time units for both original triangles and diagonal springs. For diagonal $i\to j$,

$$
\Phi_{i\to j}=-\tfrac12 k_o m_d (u_j-u_i)(\dot u_i+\dot u_j)
$$

assign this work to midpoint height. Include negative flux and count both edges of width 4 at half weight. At each time focus light on the side used most recently and divide net work through that strip by incident work. Average the two side-exchanged samples. For `focused_aperture` in [all cuts](../records/anneal_cuts.csv), use `first` at 32 and 96 and `other` at 64.

| Read time | Section 19 unused | Section 19, interior copied | Relative change from unused |
|---:|---:|---:|---:|
| 32 | 0.058753 | 0.055025 | −6.35% |
| 64 | 0.058753 | 0.055093 | −6.23% |
| 96 | 0.058753 | 0.050666 | −13.76% |

Across 13 sections from 7 to 19 at 3 times, none of 39 comparisons increased. With full-width light, work through the same width 4 increased in 13 comparisons. Work through full section height never increased. Adjacent sections sample the same wave, so the 39 comparisons are dependent. Redistributing light can be distinguished from confining light to reduce loss.

### Can the bias reverse without new transmission?

Stop A4 → B3 at the final flash at time 48. Pair with the reversed run and examine $C$ in `cold`. [coast series](../records/anneal_pairs.csv)

| Grid and time step | 56 | 64 | 72 |
|---|---:|---:|---:|
| 25×15, 0.08 | +0.074 | −0.286 | −0.190 |
| 25×15, 0.04 | +0.073 | −0.287 | −0.191 |
| 49×29, 0.04 | −0.027 | −0.276 | −0.156 |

On the standard grid the bias reversed after emission ceased. On the fine grid the sign already differed at 56. The original standard A4 → B3 sheet still had light energy 0.114 at 56 and 0.031 at 64. Even removing light to make a measurement sample retains changes previously driven by residual light. **Path evolution continues at rest. The exact reversal time and spontaneous switching after all light vanishes remain open.**

<a id="receivers"></a>

## 5. From optical bias to decoding a request

[anneal_link](../../prototype/aether-core/examples/anneal_link.rs) sends earlier light and requests as `Wave` frames and verifies ID, channel, payload, one hop and read time. The sender knows neither receiver and uses no retries based on reception or comparison to select a worker. The input moves. Destination discovery with no user-supplied emission location remains untested.

### Place two kinds of receiver at the same site

Ordinary `with_threshold` on [Station](../../prototype/aether-core/src/spatial.rs) reads instantaneous local level $L$. At a fixed laboratory point $L$ is the norm of material velocity of transverse vibrations in the band divided by coupling 0.005. The new `with_exposure_threshold` uses levels actually measured after joining to compute

$$
D_{i+1}=D_i+\tfrac12\Delta t(L_i^2+L_{i+1}^2)
$$

The integral is a reception index analogous to exposure and differs from work over the absorbing layer. Reading requires exceeding the integral threshold while **the current light** satisfies the amplitude floor and existing decoding conditions.

- At first observation $D=0$. Repeat observations in one step add nothing and missed steps get no interpolation. Reading `exposure` also adds nothing.
- Accumulate separately per observation point, channel and interference key. When several bands match, observe all before decoding. Earlier light in a reused band can help the next decision but the integral contains no message. Extracting the field changes its generation and clears the integral.
- Use a separate band per emission time with one request per band. Work of different frequencies stays separate. The 12 independent prior pulses and 3 requests occupy all 15 modes. No field reset or mode recycling occurs mid-run.
- Receivers join after request emission and read the same channel. Default instantaneous threshold is 0.161, integral threshold 0.071 and common amplitude floor 0.01. We chose them from pilot readings and kept them fixed across reversal, rest and grid changes.

### Three requests without clearing earlier light

Send a full-width request at the end of each A4 → B4 → A4 interval. These requests act on the shared field, unlike weak probes in `anneal_lab`. Immediately after each of the first 2 requests, earlier light for the next interval also starts. Request 3 travels without new prior light. The values below use join delay 6.

| Request emission time | A integral | B integral | Integrating reader and time | Instantaneous |
|---:|---:|---:|---|---|
| 32 | 0.078917 | 0.056839 | A, 19.52 | A, 13.92 |
| 64 | 0.063693 | 0.073056 | B, 21.52 | B, 14.08 |
| 96 | 0.075767 | 0.060860 | A, 20.32 | No reception |

In `link_short` stop earlier communication at time 64, omitting the last A4. Even then the integrating receiver read request 2 only at B. Time in the table is elapsed since request emission. [Time, amplitude and integral records](../records/anneal_links.csv)

Read actual decodes of 3 requests from left to right. `*` means both A and B. `-` means neither. `--no-anneal` disables in-plane recovery forces and temperature scaling of flow but retains diagonal exchange.

| Earlier light and properties | Instantaneous, join 6 | Integrating, join 6 | Integrating, join 12 | Integrating, join 20 |
|---|---|---|---|---|
| Standard A→B→A | `AB-` | `ABA` | `A--` | `---` |
| Reflected B→A→B | `BA-` | `BAB` | `B--` | `---` |
| Half time step | `AB-` | `ABA` | `A--` | `---` |
| 49×29, A first | `---` | `ABA` | `---` | `---` |
| 49×29, B first | `---` | `BAB` | `---` | `---` |
| Frozen bonds | `*BB` | `--B` | `---` | `---` |
| No in-plane annealing | `AB-` | `ABA` | `A--` | `---` |
| Slow recovery group | `A--` | `A-A` | `A--` | `---` |
| Fast recovery group | `ABA` | `ABA` | `---` | `---` |
| No earlier traffic | `***` | `***` | `---` | `---` |

With no earlier traffic send only the same full-width requests at 0, 32 and 64. Fixed bonds retain prior plasticity, cooling and thermal stiffness changes. At these sensitivities rearrangement affected which sites decoded the 3 requests. Removing in-plane annealing preserved their order. **These results leave annealing dispensable for this particular reconstruction.**

### Can sensitivity eliminate all duplicates and missed receptions?

For independent bands let $d$ be the greatest value during a readable interval. For instantaneous reception use maximum `peak` above the amplitude floor. For integrated reception use maximum integral `usable_dose` while above the floor. Both are zero if the floor is never exceeded. Final `dose` may include times too dim for decoding. Since reception requires $d>q$ the common threshold range for only the target site to read is

$$
\left[\max d_\mathrm{other},\quad \min d_\mathrm{wanted}\right)
$$

Here `expected` is a string used afterwards to test this range. It never goes to the sender or sheet. If intervals are disjoint `width=0`. `decoded` keeps actual outcomes. [Ranges per condition](../records/anneal_windows.csv)

| Cases sharing one sensitivity at join 6 | Integrating lower | Integrating upper | All unique at 0.071? |
|---|---:|---:|---|
| Three-request standard run, reflection, half step and both orientations on the fine grid | 0.06534266 | 0.07144196 | Yes |
| Pair shifting the rest, its reflection and the pair starting A on the fine grid | 0.07160336 | 0.07234078 | No |
| Both groups | 0.07160336 | 0.07144196 | No shared interval |

The three-request standard run alone allows an instantaneous interval. Across the same 5 conditions it becomes empty with lower 0.156638 and upper 0.150990. **Even the integrating receiver has no single threshold for unique handling across these two experiment groups.** Requests here use independent bands and stay valid throughout observation. This expression alone cannot settle readings with same-band interference or arbitrary payloads.

### What can this do in a distributed system?

| Phenomenon | Distributed interpretation | Caveat |
|---|---|---|
| Bond exchange and reattachment | Previous communication spacing changes where the next request is easily received | No sensing of computing capacity or health |
| Rest, heat and yield | Material properties change sensitivity to use history | Heat speeds writing too. No guarantee of erasure or expiry |
| Late receiver | Can observe waves still arriving | Past integrals are unavailable and late joining can miss reception |
| Independent local decisions | Responding site changes without a sender routing table | Duplicates, gaps and races in reading order remain. Side effects need separate idempotency or ownership coordination |

Here `SpatialAether` is a shared simulation in 1 process. Ordinary `Aether` delivery rules, NATS and the frame format remain unchanged. The values cannot predict service throughput or recovery time.

<a id="local"></a>

## 6. Keep the entrance fixed and let only readers return the next light

Up to now switching followed externally moved earlier light. In [anneal_loop](../../prototype/aether-core/examples/anneal_loop.rs) we fix the entrance at full width and send equal-work requests at 0, 32, 64, 96 and 128 with distinct IDs and bands. Each receiver joins after 6. Only a site that decodes the request emits one flash of work 0.24 from its corresponding material region at the next interval start. We watch for the next request reaching that site again.

At time 0 alone, try one initial flash from A, one from B or none. Thereafter each responds only to its own reading without a race for first arrival. Both reading yields 2 flashes and neither yields 0. Each site has a separate power source. The reply work is external to the request. Every emission uses its own band, with at most 14 slots. Observation ends at the close of request 5.

We first tried 0.071 as above. Both kept reading, so we also explored 0.076 separating the initial response strengths. This latter choice came from pilot data and belongs outside the fixed-threshold check above. [Five response rounds](../records/anneal_cycles.csv) and [all observations](../records/anneal_loop.csv)

| Initial light and response | Integral threshold | Service emission sites by interval | Request decoding sites |
|---|---:|---|---|
| No initial light | 0.071 | `-****` | `*****` |
| No initial light | 0.076 | `-----` | `-----` |
| Start at A | 0.076 | `AAAAA` | `AAAAA` |
| Start at B | 0.076 | `BBBBB` | `BBBBB` |
| Initial A flash alone `--once` | 0.076 | `A----` | `AAA--` |
| Initial B flash alone | 0.076 | `B----` | `BBBBB` |
| Fixed bonds, start at A or B | 0.076 | `A----` or `B----` | `-----` |
| Heat distributed as for A’s light | 0.076 | Heat A at start | `-----` |
| Fast recovery, start at A | 0.076 | `A----` | `-----` |
| Fast recovery, start at B | 0.076 | `BBBBB` | `BBBBB` |
| Fast recovery, initial B flash alone | 0.076 | `B----` | `B----` |

**Responses could entrench one worker.** In the A-first sample mean unbound fraction over 2×2 around the A source rose from 0.0807 after the first interval to 0.2097 after the fifth. A’s integral rose from 0.07842 to 0.08985. With only the first pulse it fell below threshold to 0.07456 by the fifth. Both the half-step and 49×29 cases also gave `AAAAA` at 0.076. The latter started at 0.07620 with little margin.

The standard B-first run read 5 times even with a single flash, so this duration cannot tell whether additional light is necessary. With fast recovery, removing responses dropped B’s second integral to 0.07556 while responses raised it to 0.07966. In the same group A first gave 0.07584 on request 1 and never began replying.

`--heat-only` supplies intended emission work as heat at the same vertices. The reply center is the vertex initially coinciding with the receiver. It can drift away under deformation. For initial offset $(d_x,d_y)$ from the center, weight velocity by $\max(0,1-|d_x|/2)\max(0,1-|d_y|/2)$ and match work using mass and squared velocity. Heating alone at A gave `*B**B` at 0.071 and `-----` at 0.076. Small margins preclude concluding that heat alone enables alternating distribution.

`cycles` uses actual readers and nonreaders in each interval to find the threshold range preserving that sequence. Small shifts in decoding time leave subsequent input unchanged while success remains the same. For A first, B first and no initial light the common threshold interval reproducing `AAAAA`, `BBBBB` and `-----` respectively was about $[0.075040,0.078423)$. A threshold that changes decoding alters the next interval’s light. Merely reclassifying saved records cannot predict a different history.

Local responses produced concentration on one side, duplication and silence. We found no sustained autonomous alternation between sites at fixed entrance. Persistence of a route could impede replacement of a failed worker or even sharing of work.

```sh
cargo rustc -q --locked --offline -j 1 --manifest-path prototype/Cargo.toml -p aether-core --example anneal_loop \
  --config profile.dev.package.aether-optics.opt-level=3 -- -Copt-level=3 -Ccodegen-units=1
prototype/target/debug/examples/anneal_loop --start a --dose 0.076
prototype/target/debug/examples/anneal_loop --start a --dose 0.076 --once
```

<a id="repeat"></a>

## 7. Reproduction and numerical limits

### Reduction and small experiments without external packages

[anneal_summary](../../prototype/aether-core/examples/anneal_summary.rs) only reads saved CSVs. It creates neither sheet nor communication machinery. These commands write to a new temporary directory. `anneal_cell` and `anneal_lab` run on `aether-optics` and the standard library alone.

```sh
out=$(mktemp -d)
build_annealing_example() {
    rustc --edition=2021 -Funsafe_code -Dwarnings -Copt-level=2 -Ccodegen-units=1 "$@"
}
build_annealing_example prototype/aether-core/examples/anneal_summary.rs -o "$out/anneal_summary"
build_annealing_example --crate-name aether_optics --crate-type lib \
  research/aether-optics/src/lib.rs -o "$out/libaether_optics.rlib"
build_annealing_example --extern aether_optics="$out/libaether_optics.rlib" \
  research/aether-optics/examples/anneal_cell.rs -o "$out/anneal_cell"
build_annealing_example --extern aether_optics="$out/libaether_optics.rlib" \
  prototype/aether-core/examples/anneal_lab.rs -o "$out/anneal_lab"

"$out/anneal_cell" > "$out/cell.csv"
"$out/anneal_summary" cells "$out/cell.csv" > "$out/cells.csv"
cmp "$out/cells.csv" docs/records/anneal_cells.csv
```

Select one pair at a time below. `pairs` uses side-exchanged prior light, `paths` uses paired full sheets of triangles and `cuts` uses paired fluxes by height at each cross section. To read only selected times omit `--every` and specify times with `--read`.

```sh
"$out/anneal_lab" --a 4 --b 4 --a 4 --every 8 --cold > "$out/switch_ab.csv"
"$out/anneal_lab" --b 4 --a 4 --b 4 --every 8 --cold > "$out/switch_ba.csv"
"$out/anneal_summary" pairs "$out/switch_ab.csv" "$out/switch_ba.csv"
"$out/anneal_summary" readings "$out/switch_ab.csv"

"$out/anneal_lab" --a 4 --b 8 --a 8 --every 8 --map > "$out/long_ab.csv"
"$out/anneal_lab" --b 4 --a 8 --b 8 --every 8 --map > "$out/long_ba.csv"
"$out/anneal_summary" paths "$out/long_ab.csv" "$out/long_ba.csv"
"$out/anneal_summary" orientations 32 96 160 "$out/long_ab.csv" "$out/long_ba.csv"

"$out/anneal_lab" --a 4 --b 4 --a 4 --every 32 --flux > "$out/flux_ab.csv"
"$out/anneal_lab" --b 4 --a 4 --b 4 --every 32 --flux > "$out/flux_ba.csv"
"$out/anneal_summary" cuts "$out/flux_ab.csv" "$out/flux_ba.csv"
```

For `anneal_link` use the binary built at the start. The second argument of `windows` is the sequence to test afterwards.

```sh
prototype/target/debug/examples/anneal_link --a 4 --read --b 4 --read --a 4 \
  --also-join 12 --also-join 20 > "$out/link_aba.csv"
"$out/anneal_summary" windows ABA "$out/link_aba.csv"
```

### Reading the data

[The manifest](../records/anneal_cases.csv) lists 78 conditions and 66,379 raw rows excluding headers. Each `command` begins with the binary name followed by arguments. `sha256` covers all standard output before tabulation. Computation used Apple Silicon and Rust 1.92.0-nightly (a454fccb0). Different compilers and math functions can change final digits. The `cmp` above gives exact comparison within the same environment.

| Table | How to read it |
|---|---|
| [cells](../records/anneal_cells.csv) | `rest` gives stress-free shear, `compact` compaction and `free` unbound fraction. `_half = -1` means zero initially or no halving within observation. `heat` is heat supplied |
| [repair](../records/anneal_repair.csv) | Raw `--state` records. `empty`, `ever_empty` and `repaired90` use all diagonals as denominator. `temperature` gives maximum absolute vertex temperature rise |
| [readings](../records/anneal_readings.csv) | `input=broad` alone. `half_a` and `half_b` are fractions of incident work. `free_a` and `free_b` average unbound fraction in each interior half of the original sheet before any transfer |
| [pairs](../records/anneal_pairs.csv) | Both `share_a` columns always describe A’s share. `first_work` and `other_work` give mean absolute absorbed work aligned across sides, with incident work set to 1 |
| [orientations](../records/anneal_orientations.csv) | `d1` through `d3` are differences in bond fractions at 3 selected times. `mirror_d1` through `mirror_d3` give mirror readings before sign reversal. `margin` scores the directional switches across both samples |
| [paths](../records/anneal_paths.csv) | `margin` is the connectivity score. `path` gives a shortest sequence reaching it, joining `x_y` with `/`. Fold coordinates into the first-side strip. Even negative scores retain a sequence for comparison |
| [cuts](../records/anneal_cuts.csv) | `total`, `half` and `aperture` use full height, one half and width 4 under broad illumination. `focused_aperture` uses illumination focused there. Incident work is 1 for each |
| [links](../records/anneal_links.csv) | All `anneal_link` rows with `case` added. `join` runs from emission to joining. `rank` and `balance_error` refer to the end of that request’s observation |
| [windows](../records/anneal_windows.csv) | `expected` is the sequence tested and `decoded` the measurement. For rest first test unique reception at the first side, for rest midway at the opposite side. Use ABA in `link_plain` for comparison |
| [loop](../records/anneal_loop.csv) | `load` indicates service activity at interval start. `free_before` and `free_after` give local mean unbound fraction before and after. Temperature gives final local rise |
| [cycles](../records/anneal_cycles.csv) | `loads` lists active sites and `decoded` actual readers. `upper_exclusive=-1` means no read and no upper bound. A sample command is `anneal_summary cycles loop_a_high.csv` |

### Checks

- [Optical integration tests](../../research/aether-optics/tests/annealing.rs) cover rollback of failed heating, combined temperature dependence, momentum, angular momentum, energy, entropy and bounds on unbound fraction. Module tests also check decreases of structural energy under constant load and constrained minimization of bond fractions.
- [Frozen sample tests](../../research/aether-optics/tests/frozen.rs) compare total triangle and diagonal flux with energy change within a region. [Communication tests](../../prototype/aether-core/tests/annealing.rs) cover late joining, repeated observations at one instant, missing observations, distinct interference keys, expiry and absorption.
- At recorded instants in `anneal_lab` series reporting residual and area, maximum relative energy residual with input was $1.96\times10^{-5}$ and minimum triangle area ratio at least 0.99942. In `link_aba` maximum absolute residual at observation ends was $5.21\times10^{-5}$. In the half-step `link_fine` it was $1.30\times10^{-5}$. Differences in local level between reference weak light and actual frames traveling in the same field stayed below $7\times10^{-16}$ across recorded conditions.
- `--refine` halves the time step only. `--grid` halves physical spacing in both axes and the time step. For the latter with coordinate factor $s=2$, multiply grid time by $s$, work by $s^2$ and bond exchange rate by $1/s$ and convert back to physical units for comparison. These controls probe discretization. They leave continuum convergence open.

Two questions can be challenged next. Can interior changes alone concentrate light into a narrow strip when entrance bonds cannot change? When the site that kept returning the initial light stops, can the remaining site alone receive requests again? Both can be tested without feeding these connectivity or reception judgments into material evolution.
