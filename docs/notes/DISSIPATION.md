# Aether after a flash. Viscosity, internal friction and heat

**Does a message stop affecting the next one at the instant it becomes unreadable?** Add dissipation to [moving aether](MOTION.md) and leave the light in place. After just one emission the medium continues to deform, oscillate and heat. A receiver joining later reads the transverse motion present at its location.

Equations and measurements here enable only `with_dissipation`. In [temperature-dependent properties and sharing](THERMAL_FEEDBACK.md) we add `with_thermal_feedback` to couple heat back to mechanics. This separates reversible temperature change from dissipative heating and adjusts total energy and reclamation tests. In [cooling and thermal equilibrium](THERMAL_EQUILIBRIUM.md), `with_heat_bath` separates transport of heat within the sheet from transfer to the exterior.

- [Forces and energy](../../research/aether-optics/src/elastic.rs), [viscosity and heat](../../research/aether-optics/src/elastic/dissipation.rs) and [relaxing internal stress](../../research/aether-optics/src/elastic/relaxation.rs) use only the standard library.
- The [communication layer](../../prototype/aether-core/src/spatial.rs) uses `Wave`, `SpatialAether` and `Station`. Emission specifies neither receiver positions nor join times.
- Examples use synthetic data in reference grid units. Time 1 is the travel time of reference light over one grid spacing. Temperature gives the rise from initial equilibrium. We assume no measured material constants for aether.

```sh
cargo run -p aether-optics --example attenuation
cargo run --manifest-path prototype/Cargo.toml -p aether-core --example lifetime -- --materials
cargo run --manifest-path prototype/Cargo.toml -p aether-core --example lifetime -- --materials --refine
cargo run --manifest-path prototype/Cargo.toml -p aether-core --example lifetime
cargo run --manifest-path prototype/Cargo.toml -p aether-core --example lifetime -- --trace
cargo run --manifest-path prototype/Cargo.toml -p aether-core --example lifetime -- --refine
cargo run --manifest-path prototype/Cargo.toml -p aether-core --example lifetime -- --memory
cargo run --manifest-path prototype/Cargo.toml -p aether-core --example lifetime -- --memory --refine
cargo run --manifest-path prototype/Cargo.toml -p aether-core --example thermal_link
```

## 1. What we took from the literature

| Source | Idea and scope of adoption |
|---|---|
| [G. G. Stokes, *On the Constitution of the Luminiferous Æther* (1846)](https://en.wikisource.org/wiki/On_the_Constitution_of_the_Luminiferous_%C3%86ther) | Distinguish elasticity under small oscillations from fluid behavior in progressive or appreciable motion. Fluid examples suggest motion persisting between repeated short movements. We track light and material motion separately. Static in-plane shear stiffness remains here, leaving long-term fluid behavior for later work. |
| [J. C. Maxwell, *A Dynamical Theory of the Electromagnetic Field* (1865), section 106](https://clara.nz/docs/research/Electromagnetic%20Wave/Maxwell-DynamicalTheoryElectromagnetic-1865.pdf#page=47) | Electrical energy becomes heat in a conductor as a transverse wave weakens. We model this by optional local resistance without assuming any such resistance in vacuum. |
| [J. C. Maxwell, *On the Dynamical Theory of Gases* (1867), pp. 53–54](https://fnorio.com/0140Maxwell_distribution_1/Maxwell_1867/Phil_Trans_157_p49_88_1867.pdf#page=6) | Represent viscosity as modulus times relaxation time to evolve internal stress. Transferring a gas model to a light-bearing aether is our hypothesis. |
| [B. Lombard & J. Piraux, *Numerical modeling of transient two-dimensional viscoelastic waves*, section 2](https://arxiv.org/pdf/1012.2669#page=3) | A Zener medium with finite relaxation times uses local internal variables. We select one relaxation mechanism from the generalized model for transverse light oscillations. |
| [A. Mielke & T. Roubíček, *Thermoviscoelasticity in Kelvin–Voigt rheology at large strains*, section 2](https://arxiv.org/pdf/1903.11094#page=5) | Use the relation between viscous stress, dissipation and heat flux with no heating from rigid rotation. Restrict this experiment to an insulated system with constant specific heat, no expansion and temperature-independent properties. |

These papers supply no common aether equation. We combine selected elements in one energy balance on a deforming two-dimensional grid as a hypothesis.

## 2. Deriving heat sources from material properties

Let $X$ be reference position, $x$ current position, $v=\dot x$ in-plane material velocity, $u_m$ optical displacement and $w_m=\dot u_m$ its material velocity. Use $F=\nabla_X x,\ J=\det F>0,\ \rho=\rho_0/J$. Keep the existing [elastic energy and reaction](MOTION.md). Coefficients specified with `with_dissipation_fn` travel with the cells of the reference grid.

| `Dissipation` field | Symbol | Effect |
|---|---|---|
| `shear_viscosity` | $\eta$ | Resists changes of shape |
| `bulk_viscosity` | $\zeta$ | Resists changes of area |
| `optical_viscosity` | $\eta_u$ | Resists transverse velocity gradients. Low-frequency viscosity under relaxation |
| `optical_relaxation_time` | $\tau$ | Zero for instantaneous response, positive for a stress memory timescale |
| `absorption_rate` | $\gamma$ | Local resistance proportional to transverse velocity in inverse time units |
| `specific_heat` | $c$ | Positive heat capacity per unit mass |
| `conductivity` | $\kappa$ | Isotropic conductivity in reference coordinates |

Viscosity has units of modulus times time. The default is $c=1$ and zero elsewhere. `Dissipation::viscous(a)` sets all three viscosities to $a$ for controlled interventions. Each can also be set independently.

### In-plane motion

Set $D=\mathrm{sym}(\nabla_x v)$ and $\theta=\mathrm{tr}\,D$. In two dimensions the isotropic part is $\theta I/2$. Add $\sigma_v$ to Cauchy stress and $J\sigma_v F^{-T}$ to reference stress in the in-plane equation. Heat production per initial area is

$$
\sigma_v=2\eta(D-\theta I/2)+\zeta\theta I,\qquad
R_v=J\,\sigma_v:D
=J\{\eta[(D_{11}-D_{22})^2+4D_{12}^2]+\zeta\theta^2\}.
$$

Pure translation and instantaneous rigid rotation give $D=0$. Internal friction dissipates relative deformation. With free boundaries, no external force and no external torque, total linear and angular momentum are conserved. Friction alone cannot bring a windy aether to rest relative to the laboratory.

### Instantaneous optical response and local absorption

At $\tau=0$ add $J\eta_u F^{-1}\nabla_x w_m$ to the [elastic flux of light](MOTION.md). Optionally include $-\rho_0\gamma w_m$ in the optical equation. The resulting heat source is

$$
R_u=J\eta_u\sum_m|\nabla_x w_m|^2+\rho_0\gamma\sum_m w_m^2.
$$

Uniform transverse velocity survives the first term. The second couples even that motion to a local bath whose heat stays in the same medium. A pulse with velocity gradients produces heat even with $\gamma=0$.

For small oscillations of a stationary uniform medium, let $\ell$ be an eigenvalue of $-\nabla^2$. The modal coefficient $q$ obeys

$$
\ddot q+\left(\gamma+\frac{\eta_u}{\rho_0}\ell\right)\dot q
       +\frac{G}{\rho_0}\ell q=0.
$$

In the underdamped case the amplitude envelope has $1/e$ time $2/(\gamma+\eta_u\ell/\rho_0)$. Finer spatial components of the same message can decay faster. Nothing multiplies `Wave` by this envelope. Interference among components and free-edge reflections can make local intensity rise and fall.

### Delayed relaxation of optical stress

Instantaneous Kelvin–Voigt response has divergent high-frequency phase speed. Following the relaxation idea in [Lombard & Piraux, section 2](https://arxiv.org/pdf/1012.2669#page=3), for $\tau>0$ replace the instantaneous $\eta_u$ term with one Maxwell element. Together with the existing parallel spring this forms a standard linear solid.

Store just two components of relaxed reference gradient $z_m$ per triangle per optical component. Set $H=\eta_u/\tau$, $e_m=\nabla_Xu_m-z_m$ and $a_m=F^{-T}e_m$.

$$
\dot z_m=\frac{e_m}{\tau},\qquad
\Psi_r=\frac{JH}{2}\sum_m|a_m|^2,\qquad
R_r=-\sum_m\frac{\partial\Psi_r}{\partial z_m}\cdot\dot z_m
=\frac{JH}{\tau}\sum_m|a_m|^2.
$$

The gradient of $\Psi_r$ contributes forces to both light and in-plane motion. The gradient term of $R_u$ becomes $R_r$. Local absorption remains available. At fixed deformation stress decays as $\exp(-t/\tau)$ and recoverable energy as $\exp(-2t/\tau)$. On first attachment to a deformed sheet use $z_m=\nabla_Xu_m$ to avoid injecting extra energy.

In the stationary linear limit with time dependence $e^{i\omega t}$, the complex modulus is $G+H i\omega\tau/(1+i\omega\tau)$. The low-frequency loss term approaches $i\omega\eta_u$ and high-frequency transverse wave speed approaches $\sqrt{(G+H)/\rho_0}$. Different high-frequency response changes a finite-band pulse lifetime at the same viscosity. This is a linearized optical property. A strict light cone for the full system, including in-plane viscosity, thermal diffusion and small precursor signals on coarse grids, remains unestablished.

### Heat balance and integration

Heat resides at each material point. With temperature rise $\Delta T$ and sum of local heat production rates $R$ we have

$$
\rho_0 c\,\partial_t\Delta T=R+\operatorname{Div}_X(\kappa\nabla_X\Delta T).
$$

The perimeter has zero heat flux. Exchange heat and divide by nodal heat capacity to obtain temperature rise. Equal temperature gives equilibrium even at unequal specific heats. Conduction in reference coordinates may become anisotropic in deformed coordinates. Heat travels with material points. This stage omits thermal noise, reradiation and temperature-dependent refraction.

- `balance().optical` sums transverse kinetic and elastic energy. Its `relaxation` component is energy still recoverable from internal stress.
- `field_energy()` is `kinetic + strain + optical`. `energy()` adds the heat `thermal` in the grid once.
- `generated` accumulates work from shear, compression, instantaneous optical viscosity, stress relaxation and local absorption. Compute `generated.total()` and `thermal` independently and compare. Conduction adds nothing to cumulative dissipative work.
- `thermal_node(x, y)` returns heat and heat capacity at a material point. `at(point)` interpolates temperature rise at a laboratory-fixed position. `SpatialReading` gives the same rise. A temperature drop can reflect heat moving to another point.

Split viscous force by velocity gradient row. With mass matrix $M$, row $b^T$, corresponding rate $r=b^Tv$ and local area times viscosity $d$, we have $M\dot v=-d b r$. For a duration $h$ at fixed geometry set $s=b^TM^{-1}b,\ f=1-\exp(-dsh)$ and update by

$$
v_{\rm new}=v-M^{-1}b\,fr/s,\qquad
\Delta Q=\frac{r^2}{2s}\,f(2-f)\ge0.
$$

Divide triangle heating equally among three vertices. Add the exact energy decrease for local absorption per node and relaxation per triangle. For conduction assign thermal conductance $\kappa/2$ to each axial edge of a right triangle and relax the temperature difference between the two heat capacities exponentially.

Divide cells into four groups so none within a group share a vertex. Advance a half step of dissipation and conduction, a full velocity Verlet step, then another half step of dissipation and conduction in reverse order. Reevaluate forces when internal stress relaxation changes them even at fixed positions. Exact substeps still leave splitting and integration errors in the combined step. No correction converts numerical loss into heat.

In addition to the existing longitudinal bound, require $\Delta t\sqrt{(G+H)/\rho_0}\le 0.25$ at the unrelaxed speed. Check further refinement for large deformation or short relaxation. Triangle inversion or a nonfinite value rolls back position, velocity, stress history, heat and time together. Storage scales with node and triangle counts. Relaxation adds $2N$ internal variables and work space per triangle. The number of physical internal variables is independent of earlier transmission count.

## 3. Independent checks on mechanics and heat

[attenuation](../../research/aether-optics/examples/attenuation.rs) uses a free square of 2×2 nodes. With unit properties the discrete eigenvalues after removing uniform translation are 3, 6 and 9. The table measures at time 6 for initial displacement $10^{-5}$, zero initial velocity and $\eta_u=0.1,\ \gamma=0.2,\ \Delta t=0.005$. Normalize each mode's initial energy to one for display.

| Eigenvalue | Envelope $1/e$ time | Residual light | Heat | Relative total energy error |
|---:|---:|---:|---:|---:|
| 3 | 4.000 | 0.058185 | 0.941797 | −0.000018 |
| 6 | 2.500 | 0.007720 | 0.992242 | −0.000037 |
| 9 | 1.818 | 0.001252 | 0.998692 | −0.000056 |

[Numerical tests](../../research/aether-optics/tests/dissipation.rs) provide the following independent checks.

1. For instantaneous response compare displacement and velocity to exact underdamped, critical and overdamped solutions. When all nodal transverse velocities agree, check $w(t)=w_0 e^{-\gamma t}$ and $\Delta T=(w_0^2-w(t)^2)/(2c)$ under local absorption alone at each node.
2. For relaxation set $\ell=3,\ H=8/3,\ \tau=1/3,\ \gamma=0$. The characteristic polynomial $(s+1)((s+1)^2+8)$ gives exact solutions for displacement, speed, internal stress energy, remaining light and heat. Maximum normalized absolute errors through time 4 for 250, 500 and 1000 steps are $1.167\times10^{-3},\ 2.917\times10^{-4},\ 7.293\times10^{-5}$.
3. For spatial checks use the free-edge continuum standing wave $\cos(\pi x/L)$. Convert relaxation time, viscosity and initial displacement to grid units at matched physical conditions. Compare eight times. Maximum absolute errors of heating fraction at 4, 8 and 16 divisions per edge are 0.009697, 0.002380 and 0.000590 under joint time and space refinement.
4. [Internal force tests](../../research/aether-optics/src/elastic.rs) compare forces in 48 degrees of freedom of a deformed heterogeneous medium against centered potential differences. Also check local viscous power, absence of rigid-motion dissipation, exchange across unequal heat capacities, mechanical momentum and rollback on failure.

## 4. Sending without assigning lifetime by age

[lifetime](../../prototype/aether-core/examples/lifetime.rs) uses 9×7 nodes, free edges, $\rho_0=G=\lambda=1$, source $(3,3)$ and coupling 0.65. Send value 42 once on `telemetry.load`. Explicit `with_material_attenuation()` disables per-hop amplitude factors and wall-clock exponential decay. Map one experiment clock unit to one second and observe through 48 against a 300-second acceptance deadline. Neither `absorb()` nor `reclaim_if_quiet()` is called.

At each sampled time place a fresh `Station`. Examine `level`, the norm of local transverse velocity in the target band divided by coupling, and the actual decoded ID and value. Sensitivity is 0.01. `last` is the last successful decode in the observation period and `windows` counts contiguous readable intervals. A run reaching 48 could stay readable. A last decode earlier than 48 also leaves open a return in a longer window.

### Viscosity alone

`--materials` uses $\eta=\zeta=\eta_u$, $\gamma=\kappa=0$ and $c=1$. For added stiffness $H$ multiply initial displacement by $1/\sqrt{1+H}$ to fix work at 0.845 for every emission. `--materials --refine` halves the step from 0.04 to 0.02. The table gives **last reception at $\Delta t=0.02$** with the number of windows in parentheses.

| Viscosity | Relaxation time | (6,3) | (5,3) | (3,5) | (7,2) |
|---:|---:|---:|---:|---:|---:|
| 0.10 | 0 | 36.90 (15) | 33.70 (14) | 36.22 (13) | 36.86 (8) |
| 0.20 | 0 | 18.80 (6) | 23.60 (8) | 18.86 (5) | 15.14 (3) |
| 0.20 | 0.25 | 17.76 (6) | 15.14 (7) | 18.18 (7) | 14.26 (3) |
| 0.20 | 1 | 44.00 (22) | 48.00 (31) | 40.22 (32) | 48.00 (28) |

At these four points, doubling instantaneous viscosity brings last reception forward. Longer relaxation can delay it. Across 16 conditions halving the step changes the last time by at most 0.04. At $(3,5)$ with relaxation time 1 the number of windows grows from 31 to 32. Sparse sampling can miss short windows. First reception near a point excitation cannot estimate light speed. Both [grid precursors](MOTION.md) and the high-frequency properties of instantaneous viscosity enter.

### When light alone fades and when material motion dissipates too

Plain `lifetime` and `--trace` fix observation at $(6,3)$. In the three dissipative conditions use $c=1.3,\ \kappa=0.23,\ \tau=0$. `lossless` uses defaults. Step is 0.04. The final column gives the first time the global bound falls below 0.01.

| Condition | $(\eta,\zeta)$ | $(\eta_u,\gamma)$ | First reception | Last reception | Windows | `quiet_bound` |
|---|---|---|---:|---:|---:|---:|
| `lossless` | (0, 0) | (0, 0) | 1.16 | 48.00 | 26 | Unreached |
| `optical_only` | (0, 0) | (0.10, 0.45) | 1.16 | 8.44 | 4 | Unreached |
| `mild` | (0.48, 0.336) | (0.045, 0.18) | 1.16 | 20.72 | 10 | 45.00 |
| `viscous` | (0.48, 0.336) | (0.10, 0.45) | 1.20 | 8.44 | 4 | 33.96 |

For `viscous` the readable windows are 1.20–2.52, 3.28–4.68, 5.68–7.00 and 7.80–8.44. **Reflection or interference can make an unreadable wave readable again.** An existing receiver suppresses repeated reception of an ID and hop. Another receiver first joining at time 3 can still read the wave at 3.28.

| Time | Light | In-plane motion + strain | Grid heat | Source temperature rise |
|---:|---:|---:|---:|---:|
| 0 | 0.845 | 0 | 0 | 0 |
| 1 | 0.309616 | 0.00187102 | 0.531980 | 0.191721 |
| 8 | 0.00113445 | 0.000151804 | 0.842011 | 0.038843 |
| 16 | $6.37\times10^{-6}$ | $5.12\times10^{-5}$ | 0.843239 | 0.021164 |
| 48 | $1.43\times10^{-13}$ | $5.98\times10^{-7}$ | 0.843296 | 0.014677 |

At 48, light loss accounts for 0.838418 of heat and in-plane losses for 0.004878. The source cools even as total heat grows.

`--refine` varies only the time step in `viscous`. The difference between initial energy 0.845 and heat includes both residual fields and numerical error.

| Step | Last reception | `quiet_bound` | Heat at 48 | Peak relative energy error |
|---:|---:|---:|---:|---:|
| 0.04 | 8.44 | 33.96 | 0.843295842 | 0.20160% |
| 0.02 | 8.46 | 33.96 | 0.844573518 | 0.05040% |
| 0.01 | 8.47 | 33.95 | 0.844892932 | 0.01260% |

### Motion left by one communication for another

`--memory` advances with the first wave still present then sends value 63 with amplitude 0.5 from $(4,3)$ on another channel `other.probe`. Orthogonal channels push on the same medium. Compare received level $L$ of the later wave against identical material without the earlier transmission every 0.04 for eight units. This isolates the effect from decoding two waves added in one band. Also check that the later message itself is readable.

$$
\delta=\sqrt{\frac{\sum_j(L_j-L_j^{\rm control})^2}
                       {\sum_j(L_j^{\rm control})^2}}.
$$

| Wait | $\delta$ with optical loss only | $\delta$ with in-plane viscosity as well |
|---:|---:|---:|
| 1 | 2.8855% | 1.9547% |
| 8 | 2.6719% | 0.6766% |
| 16 | 0.8426% | 0.1530% |
| 32 | 1.6621% | 0.0631% |
| 48 | 1.9041% | 0.0534% |

`--memory --refine` holds 200 observation times fixed after a wait of 48 and refines only integration. At step 0.01 the two $\delta$ values are 1.9518% and 0.05341%. Prior light energy is about $1.43\times10^{-13}$ for both, while in-plane motion and strain retain about $6.03\times10^{-3}$ and $5.98\times10^{-7}$. **The last readable instant of a message cannot tell us its effect on the next one.** Reflection and phase can enlarge the difference again. This metric gives a relative level difference. It measures neither communication error rates nor payload disclosure.

## 5. Meaning in a distributed system

| Measured quantity or action | Communication use | Boundary |
|---|---|---|
| `emit_at` and local excitation | A sensor publishes current state to a channel | A source is required, destinations and subscriber lists are unnecessary |
| `Station::try_recv` | A late node reads current state at its location | No history queue. Weak, interfering or expired waves may fail to decode |
| Light, in-plane motion and strain still outside heat | Measurement conditions can differ after earlier communication fades | Even different channels share motion in this experiment |
| Heat and temperature rise | Integrated work taken by the medium and a local reading | No conversion to CPU temperature or message count. Heat alone need not identify a sender or content |
| `max_age_ms`, hop limit and input checks | Reject old values or disallowed sources | Physical residue persists. Checks remain active with `with_material_attenuation()` |
| `reclaim_if_quiet` | Reuse finite signal slots after global residue falls sufficiently | Explicit operation with no single-channel reclamation |

### When can a signal slot be reused?

`level_bound()` uses minimum nodal mass $m_{\min}$, coupling $g$ and in-plane kinetic energy $K_{\rm cm}$ after removing translation.

$$
L_{\max}=\frac{1}{g}\sqrt{\frac{2(K_{\rm cm}+E_{\rm strain}+E_{\rm optical})}{m_{\min}}}.
$$

Consider concentrating energy on the lightest node. Orthogonal channel projection and interpolation with nonnegative triangle barycentric coordinates cannot exceed the largest nodal speed norm. One bound therefore covers all current observation points. Include strain and internal stress that might return to light. Exclude free translation and passive heat. Residual in-plane motion alone can keep the bound conservatively high.

`reclaim_if_quiet()` calls `absorb()` only with occupied slots and the bound below the medium's minimum sensitivity. Zero optical components and relaxing variables, free the basis and advance the generation for read records. The return value reports residual light extracted, outside dissipative heating. In-plane motion and heat continue. Free evolution alone never reclaims a slot. At zero sensitivity or zero in-plane friction reclamation might never occur. This decision cannot bound future increases from integration error or additional inputs.

### Connecting services

[thermal_link](../../prototype/aether-core/examples/thermal_link.rs) defaults to in-memory operation. Use `--loopback` with local `nats-server` and OpenSSL available. It creates disposable development certificates and keys in a temporary directory, starts a dedicated broker on a free port at 127.0.0.1 and tears it down on exit.

```sh
cargo run --manifest-path prototype/Cargo.toml -p aether-core --example thermal_link -- --loopback
```

1. `service-alpha` sends 42 on `telemetry.load`. The inlet receives it and excites the sheet with a `Wave` carrying the same ID.
2. The original probe reads it on step 15. `service-beta` publishes an observation with a new ID on `observations.load` containing the original ID, value, time, level and temperature rise.
3. Add another `Station` at the same location at step 150. The old value is unreadable. At step 425 the global bound falls below threshold and the sole signal slot is released.
4. `service-alpha` sends a fresh current value 63. The original probe reads at step 440 and the late probe can also read 63. Heat and in-plane motion carry over.

At step size 0.08 the energies extracted on first and second reclamation are $2.813\times10^{-10}$ and $2.667\times10^{-10}$. Stored heats are 0.838182 and 1.675894. Disable additional attenuation on ordinary transport and apply `viscous` material properties only on the spatial segment. Operational clocks use UTC. Grid time and elapsed wall time remain separate.

Renewing an observation when needed without retaining old values indefinitely recalls [soft state in RFC 2205, section 2.3](https://www.rfc-editor.org/rfc/rfc2205#section-2.3). Here the sender explicitly emits a fresh value without automatic expiry-based refresh. [Core NATS delivery](https://docs.nats.io/learn/core-nats/) is at most once to subscribers present at publication. A late joiner's opportunity to read old light arises inside the sheet, independent of broker redelivery. Commands requiring guaranteed delivery and audit records need separate acknowledgment or persistence mechanisms.

### Limits of the experiment

Even with NATS, everything except the broker runs in one process, with four independent connections for publication, inlet, observation publication and display. These tests omit grid partitioning, numerical synchronization across nodes, network failure recovery and realistic load. Material properties in this NATS experiment stay constant with temperature. Data can remain in the signal basis below receiver sensitivity. CRC checks decoding errors. It offers no cryptographic confidentiality or secure erasure. Keep sensitive information out of `SpatialAether`.

```sh
cargo test -p aether-optics --lib --test dissipation --example attenuation
cargo test --manifest-path prototype/Cargo.toml -p aether-core --lib --test spatial --test thermal --example lifetime --example thermal_link
cargo test --manifest-path prototype/Cargo.toml -p aether-core --example thermal_link -- --ignored --nocapture
```
