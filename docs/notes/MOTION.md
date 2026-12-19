# Aether motion and communication

**After removing the first light, what remains for the next communication?** To test this we give aether position, velocity and strain. Optical energy changes with deformation. From that change we also derive the force moving the medium. Evolution can continue with no sender or receiver present.

[Aether wind and light drag](FLOW.md) connects elastic motion to later light as local wind. It measures flow due to reaction, thermal expansion and viscosity and distinguishes circulation from rotation.

```sh
cargo run -p aether-optics --example elastic
cargo run -p aether-optics --example elastic -- swirl
cargo run --manifest-path prototype/Cargo.toml -p aether-core --example motion
cargo run --manifest-path prototype/Cargo.toml -p aether-core --example motion -- --refine
cargo run --manifest-path prototype/Cargo.toml -p aether-core --example motion -- --trace
cargo run --manifest-path prototype/Cargo.toml -p aether-core --example motion_link
cargo run --manifest-path prototype/Cargo.toml -p aether-core --example wavefront
```

All output is CSV. The first two examples need only the standard library. The [medium](../../research/aether-optics/src/elastic.rs) and [communication implementation](../../prototype/aether-core/src/spatial.rs) share the same `ElasticSheet`.

## 1. Choosing a hypothesis

There were several proposals for the mechanics of luminiferous aether. [Whittaker, chapter 5](https://en.wikisource.org/wiki/A_History_of_the_Theories_of_Aether_and_Electricity/Chapter_5) describes Green deriving reflection and refraction from elasticity and MacCullagh choosing a different energy based on rotation. We adopt the former approach, specifying energy and deriving motion and boundary conditions.

In this computational world, displacement perpendicular to a two-dimensional compressible elastic body is called light. Translation, shear and compression occur in the plane. Choose a planar version of [compressible neo-Hookean strain energy](https://docs.fenicsproject.org/dolfinx/main/cpp/demos/demo_hyperelasticity.html) for in-plane deformation and an optical gradient energy per unit deformed area. **This coupling is our experimental hypothesis.** The historical sources leave the choice open. The experiment makes no claims about the physical vacuum.

| Model | Inputs | Solved quantities |
| --- | --- | --- |
| [Plane](MATERIALS.md) | Fixed density and modulus | Reflection, refraction and transmission of transverse waves |
| [MovingPlane](WIND.md) | Material distribution and uniform wind | Light on a moving grid and laboratory observations |
| [ElasticSheet](../../research/aether-optics/src/elastic.rs) | Reference properties, initial conditions and external excitations | Motion, density and light at each material point and their interaction |
| [SpatialAether](../../prototype/aether-core/src/spatial.rs) | Same medium and locally emitted `Wave` | Recoverable messages and material state at observation |

## 2. Two equations of motion from one energy

A material point initially at $X$ occupies $x(X,t)$ at time $t$. Dots follow the same material point. Set initial spacing and reference light speed to one. $F$ is the deformation gradient, $J$ the area ratio, $\rho_0$ initial areal density, $G$ shear modulus and $\lambda$ the first Lamé parameter. Each point keeps its initial $G$ and $\lambda$.

$$
F=\nabla_X x,\qquad J=\det F>0,\qquad v=\dot x,\qquad
\rho=\rho_0/J,\qquad g_m=F^{-T}\nabla_X u_m .
$$

$u_m$ denotes a transverse component and $g_m$ its gradient in deformed coordinates. For one light component use only $m=1$. Define kinetic energy $K$ and potential energy $\Psi$ per initial area by

$$
K=\frac{\rho_0}{2}\left(|v|^2+\sum_m\dot u_m^2\right),
$$

$$
\Psi=\frac G2\left(\operatorname{tr}(F^T F)-2-2\log J\right)
+\frac{\lambda}{2}(\log J)^2
+\frac{JG}{2}\sum_m |g_m|^2
$$

In the final term $J$ converts the current area measure to a reference-area density. $F$ changes both gradient and area. Using $\delta J=J F^{-T}\!:\delta F$ and $\delta g_m=-F^{-T}(\delta F)^Tg_m$ gives nominal stress $P$ and transverse flux $B_m$.

$$
\begin{aligned}
P=\frac{\partial\Psi}{\partial F}
&=G(F-F^{-T})+\lambda\log J\,F^{-T}\\
&\quad+JG\sum_m\left(\tfrac12 |g_m|^2 I-g_m g_m^T\right)F^{-T},\\
B_m=\frac{\partial\Psi}{\partial(\nabla_X u_m)}&=JG F^{-1}g_m .
\end{aligned}
$$

Stationarity of the action $\int(K-\Psi)\,dX\,dt$ in the absence of external force gives

$$
\boxed{\rho_0\ddot x=\operatorname{Div}_X P},\qquad
\boxed{\rho_0\ddot u_m=\operatorname{Div}_X B_m}.
$$

At free edges with reference outward normal $n$, require $Pn=0,\ B_m\cdot n=0$. Interfaces share displacement and balance forces across the two sides. Following a [finite-deformation formulation in reference coordinates](https://libceed.org/en/latest/examples/solids/), assemble nodal forces for both equations from the same triangle.

In laboratory coordinates, using $D_t=\partial_t+v\cdot\nabla_x$ and $\sigma=P F^T/J$ gives

$$
\partial_t\rho+\nabla_x\cdot(\rho v)=0,\qquad
\rho D_t v=\nabla_x\cdot\sigma,\qquad
\rho D_t^2u_m=\nabla_x\cdot(G\nabla_x u_m).
$$

Solving for $v$ thus gives wind speed. Linearizing about unstrained rest gives longitudinal speed $c_p=\sqrt{(\lambda+2G)/\rho_0}$ and in-plane shear and optical speeds $c_s=c_{\rm light}=\sqrt{G/\rho_0}$. Adding a uniform initial velocity translates the solution at that speed. Without external momentum, internal light can generate local motion while the center of mass stays at rest.

## 3. Discretization and observation

- In `ElasticSheet::<N>::from_fn(width, height, lambda_ratio, dt, medium)`, width and height count nodes. Divide each initial unit square into two linear triangles. `medium(x,y)` returns a `Material` per square. $\lambda/G$ is shared over the sheet, equal to one in `uniform`.
- Each triangle shares mass $\rho_0/2$ equally among three vertices. Nodal forces are the negative potential gradient. Transmission and observation use barycentric coordinates in current triangles. On shared edges with discontinuous properties or velocity gradients use the first containing element.
- `advance()` uses [velocity Verlet](https://fb15.pages.uni-marburg.de/ag-von-domaros/teaching/molecular-dynamics/core_algorithms.html) to advance velocities half a step, positions and transverse displacements a full step, recompute forces and advance velocities the remaining half. Default free evolution here uses no external force, damping or velocity overwrite. See [viscosity and heat](DISSIPATION.md) for extra half steps and the heat balance when using `with_dissipation`.
- Require $\Delta t\max c_p\leq 0.25$ initially. Large deformation needs further stability checks. During a step with linear node trajectories $J$ is quadratic. Even with positive endpoints, a zero in between or a nonfinite force returns an error without committing the step. Contacts between distant elements are outside the model.
- `impulse` adds in-plane and transverse momentum, `pluck` a local transverse displacement and `pluck_profile` an extended initial profile. `boost` changes the overall velocity once. `node_position` follows a material point, while `at` interpolates at a fixed laboratory point. `light_rate` gives $D_t u$ there. Observations outside the grid return `None`.
- Read mass, total in-plane linear and angular momentum, in-plane kinetic energy, strain energy, total transverse energy and minimum area ratio from `balance()`. Internal forces balance in pairs and $\sigma$ is symmetric. The continuum also conserves total energy without external work. Measure the balance error in numerical integration.

## 4. Independent checks of back reaction

### Can light alone move the sheet?

[elastic](../../research/aether-optics/examples/elastic.rs) uses 13×11 nodes, $\rho_0=G=\lambda=1$ and $\Delta t=0.005$. Impart transverse momentum 0.4 at the center and let the sheet evolve freely.

| Time | In-plane motion | Strain | Light | Total |
| ---: | ---: | ---: | ---: | ---: |
| 0 | 0 | 0 | 0.080000000 | 0.080000000 |
| 2.5 | 0.000080895 | 0.000089885 | 0.079830122 | 0.080000901 |

About $1.71\times10^{-4}$ transfers to the plane. Total energy drift is about $9.01\times10^{-7}$, or 0.53% of the transfer. Each component of total in-plane momentum stays below $10^{-15}$ in magnitude. In `swirl` four impulses supply angular momentum 0.8 without light. Vorticity at $(6.4,5.15)$ changes from 0.4000 at time 0 to −0.0342 at 2.5. Local rotation propagates while total angular momentum stays at 0.8.

### Does a moving interface still reflect and transmit?

The [density interface test](../../research/aether-optics/tests/elastic.rs) changes $\rho_0$ from 1 to 2.25 across $X_1=40$, keeping $G=1$. Give the whole medium initial speed 0.125 to the right. Center a Gaussian transverse displacement at $X_1=22$ with standard deviation 4 and amplitude 0.001. Of the two departing halves, the rightward one is incident. Two probes moving with the initial medium velocity measure signed reflected and transmitted peak displacements.

For [normal incidence in the continuum](MATERIALS.md) set $Z_i=\sqrt{\rho_i G_i}$ to obtain $r=(Z_1-Z_2)/(Z_1+Z_2)=-0.2,\ t=1+r=0.8$. On this grid we measure $-0.19477,\ 0.80272$. These are displacement ratios relative to incident amplitude. Grid dispersion and other finite-pulse effects remain in the peaks.

### Is the reaction right in direction and magnitude?

Set a small standing wave $u=(a/k)\cos\theta\cos(kt)$ with $\theta=k(X_1-X_c)+\pi/4$ in the reference medium. Use initial slope amplitude $a=0.001$. To leading order the $11$ component of optical stress is $-a^2\sin^2\theta\cos^2(kt)/2$. Longitudinal displacement therefore has twice the optical wavenumber. Writing $x_1-X_1=b(t)\sin(2\theta)$ gives

$$
\ddot b+\Omega_p^2 b=-\tfrac14ka^2(1+\cos\Omega t),\qquad
\Omega_p=2\sqrt3 k,\quad\Omega=2k .
$$

Zero initial longitudinal displacement and velocity give

$$
b(t)=-\frac{ka^2}{4}
\left[\frac{1-\cos\Omega_p t}{\Omega_p^2}
+\frac{\cos\Omega t-\cos\Omega_p t}{\Omega_p^2-\Omega^2}\right].
$$

In the [grid refinement test](../../research/aether-optics/tests/elastic.rs) use $k=2\pi/n$ and $\Delta t=0.125$. Divide the first eighth of a period into eight equal parts. Follow the central material point at the same eight times and measure relative error $\sqrt{\sum_i(y_i-y_i^\ast)^2/\sum_i(y_i^\ast)^2}$ against the small-amplitude approximation above.

| Cells per wavelength $n$ | Longitudinal displacement error | Optical displacement error |
| ---: | ---: | ---: |
| 8 | 6.1983% | 0.8241% |
| 16 | 1.4854% | 0.2087% |
| 32 | 0.3681% | 0.0523% |

Both grid and time step refine relative to wavelength and period. This checks weak smooth excitation. Strong point sources have other errors.

Varying only time step, use a 9×7 grid with in-plane and transverse impulses. Through time 6 peak relative energy errors for $\Delta t=0.12,0.06,0.03$ are 0.0138205, 0.0034408 and 0.0008573. [Internal tests](../../research/aether-optics/src/elastic.rs) also compare all 48 forces in a heterogeneous medium to centered potential differences.

## 5. Carrying messages in light

Sending in [SpatialAether](../../prototype/aether-core/src/spatial.rs) requires a location to excite and a `Wave`. Neither receivers nor arrival times are set at emission. A `Station` is a laboratory-fixed receiver with no pre-join history queue. It can join late while the medium covers that location and the wave remains readable.

1. `emit_at` checks and removes the local token through [input validation](../../prototype/aether-core/src/policy.rs) shared with ordinary `Aether`. It checks origin restrictions, format, size, age and hop limit, increments the hop and applies attenuation by default. `with_material_attenuation()` leaves amplitude changes to the medium. Phase travels on the waveform, so this path omits the ordinary delivery increment of $\pi/4$.
2. The [modulator](../../prototype/aether-core/src/modulation.rs) adds length and CRC-32 to the JSON for a `Wave` set to unit amplitude and zero phase. Prepend a reference pair, then encode each byte $b$ as a cosine and sine pair at angle $\phi+2\pi b/256$. Normalize the whole vector to unit length and scale by amplitude and coupling before adding it as local displacement. Payload length alone cannot increase excitation energy.
3. Vectors with the same channel and interference key add at observation. Other pairs use orthogonal components. Even components that never mix directly stress the same medium.
4. `Station::try_recv` reads the transverse velocity vector at the station. Divide the target pair's norm by coupling to obtain `level`. Above sensitivity, recover bytes from angles relative to the reference pair and check length, CRC, channel, key and age. Cap `Wave` amplitude at one and apply elapsed-time attenuation by default. Phase comes from the local reference pair. A velocity sign reversal shifts phase by $\pi$.
5. Until absorption, the same observer receives an ID and hop pair only once. If several pairs are readable, repeat the call in the same step. Observation consumes neither light nor material motion.

### Storage and time

One grid per byte would be costly. Instead construct an orthonormal basis $B$ from signal vectors of the same pair, storing only coefficients $q$ on the grid. Since $U=Bq,\ B^T B=I$ we obtain $\sum_i\nabla U_i\nabla U_i^T=\sum_m\nabla q_m\nabla q_m^T$. This preserves optical energy and in-plane reaction. A [comparison of six expanded components with two basis components](../../prototype/aether-core/src/spatial.rs) checks samples and motion. Reorthogonalize numerically and add no direction for a residual norm below $10^{-12}$.

- Across all channels `SpatialAether<N>` supports at most $\min(N,\text{channel_buffer_size})$ independent directions. Apply `max_pending_bytes` to the direction arrays themselves and `replay_capacity` to read IDs per receiver. Exceeding limits returns `CapacityExceeded`. The byte count excludes the grid, scratch space and channel names. Update cost scales with triangle count times $N$. Point location currently scans all triangles.
- `SpatialAether::new` shares the UTC clock of the existing services. `simulated` accepts an initial time and duration per step. Give fresh waves `.timestamp(air.now())`. Physics failure leaves the clock unchanged. After 55 steps a test wave with lifetime three seconds is readable at 50 ms per step and expired at 100 ms. Mechanical state and light energy agree between the two.
- Expiry affects observation alone. `absorb()` zeros transverse displacement, transverse velocity and optical relaxation variables everywhere and returns extracted light energy. It renews the basis and read generation for all channels. In-plane positions, momentum and clock persist, as does stored heat in this experiment. Under [thermoelastic coupling](THERMAL_FEEDBACK.md) extraction can change temperature reversibly. [`reclaim_if_quiet()`](DISSIPATION.md) estimates an upper bound on received levels everywhere from remaining energy to decide whether to reclaim. Reclamation is an explicit external operation outside automatic integration.
- The basis derives from messages and can reveal their contents. CRC detects decoding errors from interference and supplies no encryption or source authentication. Use only nonsensitive experiment data. `SpatialAether` is in-process only and rejects configurations enabling NATS or persistence. The [ordinary communication path](../../ARCHITECTURE.md) handles encryption, capture and unread expiry separately.

## 6. Can an earlier communication change later reception?

[motion](../../prototype/aether-core/examples/motion.rs) uses 25×17 nodes, $\rho_0=G=\lambda=1$ and coupling one. Assign one simulated second to each reference time unit, unit amplitude factor per hop and a one-hour decay constant. The following operations exclude direct superposition with the first wave.

1. Emit `other.flash` at amplitude 1 from the left $(11,8)$ or right $(13,8)$. Leave the control alone.
2. Advance 0.6 and remove light everywhere. Check zero light energy and zero basis directions. In lit runs at $\Delta t=0.025$ the energy extracted is about 1.968490, leaving about 0.030096 in in-plane motion and strain.
3. At the center $(12,8)$ send temperature 22 on `room.data` at amplitude 0.5. **There have been no receivers so far.** Now place receivers left and right at $(7,8),(17,8)$ and observe through $t=8$ after sending. Check the ID and payload on detection.
4. A further control omits the first wave and adds initial velocity $v_x=\pm0.15$ to the entire medium after step two.

### Observations

Use $\Delta t=0.025$. Times are relative to data emission. Left / right gives the two readings. A dash denotes no recovery by the end of observation.

| Prior condition | Peak left / right | First reception, sensitivity 0.01 | First reception, sensitivity 0.035 |
| --- | ---: | ---: | ---: |
| At rest, dark | 0.035995 / 0.035995 | 5.750 / 5.750 | 6.550 / 6.550 |
| Flash left | 0.033922 / 0.035298 | 5.725 / 5.750 | — / 6.625 |
| Flash right | 0.035298 / 0.033922 | 5.750 / 5.725 | 6.625 / — |
| Initial velocity right | 0.023112 / 0.065596 | 6.750 / 4.975 | — / 5.675 |
| Initial velocity left | 0.065596 / 0.023112 | 4.975 / 6.750 | 5.675 / — |

With prior illumination on the left, the left receiver gets a weak signal slightly earlier but a lower peak. **First readability and peak intensity are distinct observables.** We chose 0.035 after seeing the peaks to display the difference as a delivery decision. Ordinary sensitivity 0.01 lets both sides read in all conditions. A sampled threshold crossing gives no exact wavefront time. Free-edge reflections or a longer window may change the result.

`--refine` refines the time step alone. `--trace` exposes `level`, in-plane velocity and density at each time.

| Step | Peak at rest in darkness | Left peak after left flash | Right peak after left flash |
| ---: | ---: | ---: | ---: |
| 0.0500 | 0.0360175 | 0.0339551 | 0.0352998 |
| 0.0250 | 0.0359955 | 0.0339221 | 0.0352976 |
| 0.0125 | 0.0359940 | 0.0339211 | 0.0352940 |

### Material properties and sensitivity

The [communication material tests](../../prototype/aether-core/tests/spatial.rs) send from $(6,6)$ to $(10,6)$ on 17×13 nodes. In uniform material quadrupling $\rho_0$ doubles the time to reach the same state and halves transverse velocity. Quadrupling both $G$ and $\lambda$ halves time and doubles transverse velocity. Scale step and sensitivity accordingly and check ratios of first successful decoding times and `level`.

Fix step 0.05, coupling 0.3 and $G=\lambda=1$. Observe through $t=12$ after sending at two sensitivities.

| Initial density profile | Peak | First reception, sensitivity 0.01 | First reception, sensitivity 0.02 |
| --- | ---: | ---: | ---: |
| 1 throughout | 0.15297 | 2.15 | 2.65 |
| 1 for $X_1 < 8$, 4 to the right | 0.01440 | 7.50 | — |
| 4 throughout | 0.04419 | 5.25 | 10.20 |

Over this short path, making only the latter half dense delays reading more than making the entire path dense. Amplitude and sensitivity matter. Four cells from a point source, a small discrete-grid response lets the first reading on the reference medium precede the continuum distance divided by speed, 4. **This API gives no guarantee of a strict continuum light cone.** Separate wave-speed checks use small sinusoidal waves and standing waves on refined grids.

### How to identify early reception

[wavefront](../../prototype/aether-core/examples/wavefront.rs) uses `emit_profile` to send one message from an extended source. Its profile is a function of laboratory coordinates evaluated at each node. Modulation and hop update occur once.

Set source half-width to length 1 resolved by $n$ cells. Use domain $[0,4]\times[0,0.5]$, initial displacement $A f(x-1)$ with $f(s)=[\max(0,1-s^2)]^4$, amplitude $A=10^{-4}$ and zero initial velocity. Code lengths are in cells. Multiply displacement by $n$ to preserve slope. The detector at $(3,0.25)$ is one unit from the edge of the source at $x=2$.

In the linear reference medium the two half-waves sum to $A[f(x-1-t)+f(x-1+t)]/2$. The right-moving front arrives at $t=1$. Over $0\le t\le13/8$ set $r=2-t$. Normalized transverse velocity is $4r[\max(0,1-r^2)]^3$. It exceeds sensitivity 0.01 near $t=1.07218$. This solution serves only for comparison. No arrival time is supplied to the receiver.

| Cells per half-width | Maximum for $t\le1$ | Peak absolute transverse velocity error | First successful decode |
| ---: | ---: | ---: | ---: |
| 4 | 0.053328 | 0.268604 | 0.812500 |
| 8 | 0.020847 | 0.089327 | 0.953125 |
| 16 | 0.006792 | 0.019189 | 1.023438 |
| 32 | 0.001989 | 0.005247 | 1.058594 |

Under these conditions 16 cells suffice to push the early response below sensitivity. A lower threshold or sharper source can change the required resolution. Report pre-front response when discussing arrival, with emission region and sensitivity held fixed during refinement.

### Late joining and existing services

[motion_link](../../prototype/aether-core/examples/motion_link.rs) exercises `Vibrator → Aether → SpatialAether → Station → another Aether → Subscription`. Leave earlier light in place this time. Create the left probe and receiving service at $t=3$ after sending. First reception occurs at 5.750 in darkness, 5.700 after a left flash and 5.750 after a right flash. All report the same ID, origin `sensor`, temperature 22 and three hops. Light remaining here differs from the extraction runs.

```sh
cargo test -p aether-optics --test elastic -- --nocapture --test-threads=1
cargo test -p aether-optics --lib elastic -- --test-threads=1
cargo test --manifest-path prototype/Cargo.toml -p aether-core --test spatial --example motion --example wavefront -- --nocapture --test-threads=1
cargo test --manifest-path prototype/Cargo.toml -p aether-core --lib spatial -- --test-threads=1
cargo test --manifest-path prototype/Cargo.toml -p aether-core --lib modulation -- --test-threads=1
```

## 7. Scope of the result

A single evolving state in this planar elastic body captures emission, medium motion, propagation of another light and local reception. Orthogonal components per byte are computational degrees of freedom without a direct mapping to physical polarization count or bandwidth. Grid dispersion, point source shape, boundary reflections and sensitivity affect the values. The [viscoelastic extension](DISSIPATION.md) measures how much of the effect on later reception persists when earlier light stays in the system. Viscous fluids, three-dimensional electromagnetism, relativity, quantization, cross-process grid synchronization and practical throughput lie outside this test.
