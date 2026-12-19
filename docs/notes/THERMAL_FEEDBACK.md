# Where does a warmed aether send the next light?

**Light arrives earlier on the warm side while more energy reaches the other side.** Both happen together in this hypothetical material. After four prior communications at B, the share of incident work absorbed in A's receiver region rises from 12.22% to 14.44%. The comparison receives the same prior communication with only the material response to temperature disabled.

Decoding at identical fixed sensitivity per site gives eight alternating requests when just one side starts active. Starting with both cold misses all eight, and starting with both active duplicates all eight. The aim is to **test the conditions that yield sharing through material properties alongside those that break it**.

- The [thermal response](../../research/aether-optics/src/elastic/feedback.rs) and [mechanics](../../research/aether-optics/src/elastic.rs) use only the standard library. They build on [material point motion](MOTION.md) and [viscosity, stress relaxation and heat conduction](DISSIPATION.md).
- The [communication interface](../../prototype/aether-core/src/spatial.rs) uses `SpatialAether` and `Station`. The [experiment](../../prototype/aether-core/examples/thermal_routing.rs) checks the ID and value of each synthetic `Wave` on decoding. Material updates never use destinations, job counts or observer presence.
- This is a two-dimensional numerical experiment in one process. Heat is a state variable of the medium. We assign no conversion to CPU temperature, queue length or network latency.

## 1. Replication

Run from the repository root with dependencies and `Cargo.lock` already present. Reuse the development cache and optimize optical computation and the example. Default output is CSV. For a minimal run use `--rounds 1`.

```sh
cargo rustc --locked --offline -j 1 --manifest-path prototype/Cargo.toml -p aether-core \
  --config profile.dev.package.aether-optics.opt-level=3 \
  --example thermal_routing -- -Copt-level=3
lab=prototype/target/debug/examples/thermal_routing

"$lab"                                           # 0, 1, 2, 4 prior emissions, control and reflection
"$lab" --controls                                # Isolate expansion, elasticity and viscosity, test softening
"$lab" --trace                                   # Trace every step after four emissions at B
"$lab" --refine                                  # Halve the time step
"$lab" --grid                                    # Double divisions per axis, halve the step

"$lab" --local 0.18 --conductivity 0.05          # Each station decides locally
"$lab" --local 0.18 --conductivity 0.05 --mirror # Start at A
"$lab" --local 0.18 --conductivity 0.05 --cold   # No prior communication
"$lab" --local 0.18 --conductivity 0.05 --both   # Both sides previously active
"$lab" --local 0.18 --conductivity 0.05 --passive
"$lab" --local 0.18                              # Reduced heat spreading
"$lab" --local 0.182
"$lab" --jobs                                    # Choose one by amount received
"$lab" --arrival                                 # Choose the first to decode
```

`--local` accepts `--rounds 1` through `--rounds 16`, `--delay T`, `--refine` and `--grid`. `T` is the delay from prior communication to request emission, from 0 to 32 in integer multiples of the step, default 4. `--jobs` and `--arrival` accept `--mirror` or `--refine`. Adding these options prints only rows with thermal response enabled. `--local` also supports `--work W`, `--surface H`, `--edge H` and `--radiation R`. All tables here use the earlier defaults, $W=0.24$ and zero cooling coefficients.

## 2. Historical sources and our assumptions

| Starting point | Use in this experiment |
|---|---|
| [G. G. Stokes, *On the Constitution of the Luminiferous Æther* (1846)](https://en.wikisource.org/wiki/On_the_Constitution_of_the_Luminiferous_%C3%86ther) | We carry forward the idea of an elastic response to small oscillations in the carrier of light. We choose the thermal coefficients and planar constitutive law below. |
| [A. Dreischuh et al., *Observation of Attraction between Dark Solitons* (2006), p. 043901-1](https://backend.orbit.dtu.dk/ws/portalfiles/portal/4765832/Alexander.pdf#page=2) | In weakly absorbing liquid the authors study thermal reductions of density and refractive index and conduction beyond the beam. We borrow the idea that heat changes propagation conditions for subsequent light across space. Our parameters do not model their particular material or solitons. |
| [A. Mielke & T. Roubíček, *Thermoviscoelasticity in Kelvin–Voigt rheology at large strains*, equations (2.10)–(2.13)](https://arxiv.org/pdf/1903.11094#page=6) | Differentiate free energy to obtain elastic stress and entropy and separate dissipative heating from reversible thermoelastic work. Our discrete system includes inertia and transverse light displacement. |
| [R. Banirazi et al., *Heat-Diffusion: Pareto Optimal Dynamic Routing for Time-Varying Wireless Networks*](https://arxiv.org/abs/1902.05649) | A comparison. The paper routes using queue occupancy and channel state. Here work lost by waves and the medium supplies heat. Receivers can act from local signals alone. The paper's optimality result does not transfer. |

No historical aether properties are measured. Modulus and viscosity slopes with temperature may have either sign. We choose a positive modulus slope to test a medium where warming speeds up light.

## 3. Feeding temperature back into mechanics

Set material point heat capacities through `ElasticSheet::with_dissipation` or `with_dissipation_fn` and call `with_thermal_feedback` on a cold unstrained state. All three coefficients in `ThermalFeedback::default()` are zero. Omitting feedback also gives the earlier passive calculation. Temperature coefficients are currently shared across the domain. Reference properties can vary by cell.

Use equilibrium dimensionless absolute temperature $T_0=1$ and change $\theta=T-1$. Each node has $T_i=1+Q_i/C_i$. Material values for a linear triangle use the arithmetic mean of its three vertex temperatures. In `at(point)` and `SpatialReading`, `temperature_rise` is interpolated at the observer and `element_temperature_rise` is the triangle mean used for forces. Read current properties from `material` and `dissipation`. On an edge, the first containing element supplies material values.

| Coefficient | Action | Propagation setting |
|---|---|---:|
| `expansion`, $\alpha$ | Small linear expansion of a free two-dimensional body. Use $\beta=2(G_0+\lambda_0)\alpha$ for thermal stress | 0.03 |
| `modulus_slope`, $a$ | $G=G_0(1+a\theta)$, $\lambda=\lambda_0(1+a\theta)$ | 2 |
| `viscosity_slope`, $b$ | Multiply reference in-plane shear, bulk and optical viscosities by $\exp(b\theta)$ | 1 |

With relaxation, scale relaxation time $\tau$ by the same factor to hold added spring stiffness $H=\eta_u/\tau$ fixed. Specific heat, conductivity and local absorption rate also stay fixed. Temperature never overwrites nodal masses.

### Deformation determines density

Set $F=\nabla_X x$, $J=\det F>0$ and $g_m=F^{-T}\nabla_X u_m$. All expressions below are per reference area. Define reference energy stored in in-plane strain and optical displacements by

$$
W_0=\frac{G_0}{2}\left(\lVert F\rVert^2-2-2\ln J\right)
+\frac{\lambda_0}{2}(\ln J)^2+\frac{G_0 J}{2}\sum_m\lVert g_m\rVert^2,\qquad
D=a W_0-\beta\ln J
$$

The mechanical part of temperature-dependent free energy is $W_0+\theta D+W_r$, where $W_r$ is [relaxation spring](DISSIPATION.md) energy. Nominal in-plane stress is $(1+a\theta)\partial_F W_0-\beta\theta F^{-T}+\partial_F W_r$. The optical restoring force uses the same change in modulus. Temperature distribution changes local restoring forces and stresses, affecting the light at every step.

With fixed nodal masses, density is $\rho=\rho_0/J$. At uniform temperature with no applied force, light or relaxation stress, isotropic expansion satisfies

$$
G_0(1+a\theta)\left[J-1+(\lambda_0/G_0)\ln J\right]=\beta\theta.
$$

For small temperature differences $J\simeq 1+2\alpha\theta$. Deformation takes time and is constrained by surrounding material. Equal temperatures need not imply equal densities. In a uniform stationary medium without relaxation springs, $\sqrt{G/\rho}$ estimates light speed for small amplitudes and weak losses. Arrival time and amount received also depend on steep thermal gradients and residual motion in these experiments.

### Separating cooling by expansion from dissipative heating

Multiply $D$ in each triangle by reference area $1/2$, divide equally among three vertices and sum nodal contributions into $D_i$. Choose thermal free energy $\sum_i C_i(T_i-1-T_i\ln T_i)$. The nodal entropy change $S_i$ and temperature update across a lossless position step are

$$
S_i=C_i\ln T_i-D_i,\qquad
T_i^{\rm new}=T_i^{\rm old}\exp\!\left(\frac{D_i^{\rm new}-D_i^{\rm old}}{C_i}\right).
$$

Changing stiffness with temperature in isolation would omit work from the budget. Use the relation above during velocity Verlet drift, displacement excitation and light extraction to compute reversible temperature changes. $\theta_i$ can be negative while absolute $T_i$ must stay positive. For viscosity and relaxation first estimate local dissipative work and reevaluate coefficients at midpoint temperature. Discard trial velocity and heat increments and add only actual work lost, once.

| Quantity in `Balance` | Definition |
|---|---|
| `field_energy()` | In-plane and transverse kinetic energies, $W_0$ at reference temperature and relaxation spring energy. `relaxation` is included in `optical` |
| `generated.total()` | Accumulated irreversible dissipation. Conduction and adiabatic expansion leave it unchanged |
| `thermal` and `thermoelastic` | $\sum_i C_i\theta_i$ and $-\sum_i D_i$ respectively. The former may differ from `generated.total()` |
| `energy()` | `field_energy() + thermal + thermoelastic`, compared with net external work |
| `entropy_change()` and `availability()` | $\sum_i S_i$ and $E-T_0\sum_i S_i$. The latter equals `field_energy()` plus $\sum_i C_i(\theta_i-\ln T_i)$ |

`absorb_light()` includes the change in internal energy across extraction and stays outside dissipative work. With expansion or stiffness responding to temperature, `signal_speed_bound()` adds available thermal energy to mechanical energy excluding uniform in-plane translation. Since `reclaim_if_quiet()` uses this bound, heat retained under insulation can conservatively prevent release. Temperature dependence of viscosity alone cannot recover mechanical work from heat and does not trigger this addition.

Nonpositive absolute temperature or modulus, coefficients out of range, triangle inversion or unresolved wave speed fail a step. Time, field, temperature, internal strain and cumulative heating commit together. On a unit grid let $M_L=(2+\lambda_0/G_0)G+T\beta^2/(\rho_0 c)$ and $M_T=G+H$. Require $\Delta t\sqrt{\max(M_L,M_T)/\rho_0}\le 0.25$. This small-deformation guide still requires step refinement tests for large deformation or rapid temperature change.

## 4. Experiment I. How much does earlier communication redistribute light?

### Equal work in separate bands

- Cover a free, insulated $24\times14$ domain with 25×15 nodes. Set $\rho_0=G_0=\lambda_0=1$, specific heat $c=0.1$, conductivity $\kappa=0.0007$, in-plane shear and bulk viscosities 0.16 each, optical viscosity 0.10, relaxation time zero and time step 0.08. Place an absorber at the right in reference coordinates $19\le X\le24$. Local absorption rate increases by 0.6 per unit width from 0.6 to 3.0 and vanishes elsewhere.
- Divide at $Y=7$, calling the lower side A and upper side B. Local traffic `traffic.local` from processing is centered at $(10,4)$ or $(10,10)$. At offsets $(x,y)$ from the center, transverse emission velocity is proportional to $\cos(\pi x/2)\cos(\pi y/2)\exp[-((x/3)^2+(y/2.6)^2)/2]$. Each emission injects work 0.24. No operation prescribes a temperature directly.
- Prior communications occur at times 0, 3.2, 6.4 and 9.6. For fewer pulses fill from the latest time backward. At 16.8 send subsequent request `jobs.probe.42` from the left. Transverse velocity is proportional to $z\exp(-z^2/2)$ with $z=(X-3)/1.1$, uniform along $Y$. Work is 0.00017. The source specifies no recipient.
- `emit_velocity_profile` adds transverse velocity at material points. Each transmission uses a fresh orthogonal band normalized by $\frac12\sum_i m_i(\Delta w_i)^2$. Initial work is independent of temperature and stiffness and checked against the measured energy difference at each emission. Earlier waves and motion remain. Bands share deformation and heat without direct interference.
- `with_material_attenuation()` lets material properties determine amplitude in transit. Coupling is 0.005. Place fixed `Station` receivers at $(19,4)$ and $(19,10)$. Record the first time level exceeds 0.01 and the original frame decodes within 32 of sending. `first_A/B` is that relative time, distinct from an exact wavefront arrival. `peak_A/B` marks peak absorbed power per receiving region. `level_A/B` gives peak level at each point.

Measure received amount independently of point decoding. Project only the subsequent probe band in the right absorber. Integrate absorbed power from `absorption_power` by the trapezoidal rule and split midline nodes equally.

$$
f_R=\frac{1}{W_{\rm probe}}\int_0^{32}
\sum_{i\in R}\gamma_i m_i\sum_{m\in\mathrm{probe}} w_{im}^2\,dt,\qquad
p_A=\frac{f_A}{f_A+f_B}.
$$

`fraction_A/B` gives the absorbed fractions $f_A,f_B$ of injected work. `share_A` gives A's share $p_A$ of total absorption in the two receiver regions. Viscous loss elsewhere, work exchanged with in-plane motion and light remaining after the window are excluded. We leave $f_A+f_B$ unnormalized. In `--trace`, `power_A/B` is instantaneous power divided by work input and `received_A/B` its integral.

### Measurements

| Condition | A absorption / input | B absorption / input | A share received | First decode A | First decode B |
|---|---:|---:|---:|---:|---:|
| No prior communication | 12.222% | 12.405% | 49.63% | 11.20 | 11.20 |
| Four at B, thermal response off | 12.217% | 12.411% | 49.61% | 11.20 | 11.20 |
| One at B | 12.883% | 12.009% | 51.76% | 11.12 | 10.96 |
| Two at B | 13.453% | 11.622% | 53.65% | 11.04 | 10.72 |
| Four at B | 14.444% | 10.909% | 56.97% | 10.96 | 10.40 |
| Four at A | 10.759% | 14.567% | 42.48% | 10.40 | 10.96 |

After four pulses at B, immediately before the probe, temperature rise at $(10,10)$ is 0.304197 and the corresponding element mean 0.221465. Density is 0.992434, shear modulus 1.442929 and optical viscosity 0.124790. Absolute reception at A rises about 18.2% over four pulses with thermal response off. B's power peaks at 18.40 and A's at 19.12. B leads in both first decode and peak.

**Why does A receive more?** Use `--controls` to hold the four prior emissions at B fixed and isolate the thermal coefficients.

| Active response | A absorption / input | B absorption / input | A share received |
|---|---:|---:|---:|
| Expansion alone | 12.204% | 12.431% | 49.54% |
| Stiffening alone | 14.717% | 11.201% | 56.78% |
| Viscosity change alone | 12.072% | 11.895% | 50.37% |
| Expansion, softening $a=-1$ and viscosity change | 10.557% | 12.403% | 45.98% |

Thermal stiffening dominates the bias in this set. Varying viscosity alone raises A's **share** while lowering its **absolute amount**. A claim of congestion avoidance needs both quantities. Softening reverses the bias. This finite domain includes reflection, diffraction, interference and residual motion. We have no individual ray tracks isolating refraction.

### Resolution and numerical error

| Nodes, step | A share without history | A share after four at B | A absorption / input after four at B | Peak relative energy error |
|---|---:|---:|---:|---:|
| 25×15, 0.08 | 49.629% | 56.971% | 14.444% | 0.004956 |
| 25×15, 0.04 | 49.629% | 56.975% | 14.456% | 0.001245 |
| 49×29, 0.04 | 49.908% | 56.867% | 14.678% | 0.001424 |

`peak_energy_error` is the largest departure from one of total energy divided by cumulative input at that time. For $s$ cells per unit length, scale time, viscosity and conductivity in grid units by $s$ and local absorption rate by $1/s$. Divide energy by $s^2$ for comparison. Times and properties in output return to original units.

A triangular grid that cuts every square on the same diagonal lacks exact top-bottom symmetry. The small bias with no prior communication shrinks on refinement. The increase at A after heating B exceeds this bias and reverses with placement. Yet interpolated temperature rise at the center of B changes from 0.304 to 0.201. Point temperatures and sensitivity need further resolution checks before claims of continuum convergence.

## 5. Experiment II. Who takes the next request?

### Local decoding without comparing assignments

`--local` places two equally sensitive receivers. Each request uses a separate `jobs.probe.i` band. The sender repeats the same light shape and work. Every site where `Station::try_recv` succeeds during the window takes that request. In the next round a single local emission occurs in the corresponding region. This assumes processing adds traffic without dispatching any real CPU job. The local source and receiver lie apart on the same side.

Start with one prior emission at B. If both decode, both emit. If neither decodes, there is no local communication before the next job. No assignment comparison, alternation rule, retry or direct temperature measurement governs this decision. Recorded temperatures, peaks and absorption power serve only as observations. The experiment supplies shared round times and a window for each job.

Below, `A` and `B` denote single reception, `*` a duplicate and `.` a miss. Sensitivity and conductivity were chosen by exploration. Each sequence follows eight consecutive jobs with accumulating heat and motion. They cannot serve as independent trials for estimating a population success rate.

| Prior activity and settings | $\kappa$ | Sensitivity | Order over eight jobs | A count | B count | Duplicates | Misses |
|---|---:|---:|---|---:|---:|---:|---:|
| B, thermal response off | 0.05 | 0.180 | `. . . . . . . .` | 0 | 0 | 0 | 8 |
| B | 0.05 | 0.180 | A B A B A B A B | 4 | 4 | 0 | 0 |
| A | 0.05 | 0.180 | B A B A B A B A | 4 | 4 | 0 | 0 |
| None | 0.05 | 0.180 | `. . . . . . . .` | 0 | 0 | 0 | 8 |
| Both | 0.05 | 0.180 | `* * * * * * * *` | 8 | 8 | 8 | 0 |
| B | 0.0007 | 0.180 | `A * * * * * * *` | 8 | 7 | 7 | 0 |
| B | 0.0007 | 0.182 | `A . . . . . . .` | 1 | 0 | 0 | 7 |

At $\kappa=0.05$ with B initially active, temperature rises just before the first job are 0.00567 and 0.03524 at A and B. Point peaks are 0.18214 and 0.17670. Only A reads. After A emits the rises are 0.04160 and 0.01771 and the levels 0.17848 and 0.18146. Only B reads. Material evolution continues during the window. With `--delay 0` the initial temperature difference before sending is zero, yet earlier light becomes heat during propagation. Even changing the wait to 0 or 16 or halving the step preserves eight alternating decodes in this case.

At $\kappa=0.0007$ and sensitivity 0.180, second peaks of 0.18071 and 0.18051 let both sites decode. Raising the threshold to 0.182 prevents both. **Total assignment counts alone would make eight duplicate jobs at both sites look fair.** This motivates recording `accepted_count` for every job.

### Dependence on sensitivity

Each synthetic job uses a fresh band and remains valid through its peak. A site reads only when it **exceeds** sensitivity $L$. The maximum of the lower peaks and minimum of the higher peaks over rounds bound the common sensitivity range preserving the alternating trajectory. Table endpoints are rounded to CSV precision.

| Condition, $\kappa=0.05$ | Inclusive lower bound | Exclusive upper bound |
|---|---:|---:|
| 25×15, 0.08, B first | 0.17927315 | 0.18145845 |
| 25×15, 0.08, A first | 0.17927300 | 0.18156811 |
| 25×15, 0.04, B first | 0.17935030 | 0.18147066 |
| 49×29, 0.04, B first, calibrated | 0.16680416 | 0.16918916 |

Refining while keeping 0.180 fixed misses both of the first two requests tested. Use the two sites' mean peak $L_0$ from **experiment I without prior communication** for independent calibration. It is 0.178718195 on the standard grid and 0.16695419 on the fine grid. With sensitivity $0.180\times0.16695419/0.178718195\simeq0.16815162$, repeating eight jobs gives A B A B A B A B. This calibration ignores results after warming. Robustness of sharing at fixed absolute sensitivity remains unproved.

```sh
"$lab" --local 0.18 --conductivity 0.05 --grid --rounds 2
"$lab" --local 0.16815162 --conductivity 0.05 --grid
```

### Comparison with selecting a single worker after reception

`--jobs` and `--arrival` restore sensitivity 0.01 and verify that both sites decode the same request. The former chooses the larger received amount at window end and the latter the first decoder. Ties favor A. Only the selected side emits locally on the next round. This explicit assignment control uses $\kappa=0.0007$, a different conductivity from the successful local alternation case.

| Decision | Thermal response off, B first | Thermal response on, B first | Thermal response on, A first |
|---|---|---|---|
| Amount received | A 0, B 8 | A 4, B 4 | A 3, B 5 |
| Earliest decode | A 8, B 0, all ties | A 0, B 8 | A 8, B 0 |

Without thermal response the amount difference is small enough for grid bias to affect the choice. With B first and thermal response on, halving the step still gives four each by amount and all eight at B by arrival. In a medium where stiffening speeds up the warm side, preferring early arrivals can further load the already active side.

## 6. Verification and limits

Run the [thermoelastic tests](../../research/aether-optics/tests/feedback.rs), [force difference checks](../../research/aether-optics/src/elastic.rs), [communication tests](../../prototype/aether-core/tests/thermal.rs) and [example regression tests](../../prototype/aether-core/examples/thermal_routing.rs).

```sh
cargo test -j 1 -p aether-optics --lib --test feedback -- --nocapture --test-threads=1
cargo test -j 1 --manifest-path prototype/Cargo.toml -p aether-core --lib --test thermal --test spatial -- --test-threads=1
cargo test -j 1 --manifest-path prototype/Cargo.toml -p aether-core --example thermal_routing -- --test-threads=1
```

- Let a free 4×4 sheet absorb uniform transverse velocity 0.7 with $\alpha=0.075,\ a=0.8,\ b=1.4$. At time 48, $\theta=0.235958,\ J=1.029994,\ \rho=0.970879$. The rise is below 0.245 predicted by conversion entirely to heat. The stress-free equilibrium residual stays below $10^{-6}$ and total mass is unchanged.
- In a 2×2 sheet absorb uniform transverse motion and remove the remaining uniform component to set temperature rise to 0.3112793. Give a mode of eigenvalue 3 initial velocity $10^{-5}$. For unit initial velocity the linearized exact solution is $u(t)=e^{-ht}\sin(\omega t)/\omega$ with $h=(\gamma+3\eta_u(T))/2$ and $\omega^2=3G(T)-h^2$. Disable expansion. At $(a,b)=(1.5,2)$ and $(-1.5,-2)$ with step 0.002 through time 2 the respective maximum absolute errors of normalized displacement and velocity are $8.07\times10^{-7}$ and $3.31\times10^{-7}$.
- In a heated deformed heterogeneous medium compare central energy differences at fixed nodal entropy with forces in all 48 in-plane and transverse degrees of freedom. A separate combination of viscosity and relaxation springs through time 4 gives peak relative errors in total energy of 0.005024, 0.001257 and 0.000314 at steps 0.08, 0.04 and 0.02. Also check momentum, angular momentum, nondecreasing entropy and rollback on failure.
- Check agreement in motion, temperature and stress relaxation between an orthogonal basis reduction and direct integration. Check absorption power isolated from other residual bands, properties at receivers and local reception after switching the previous traffic side.

Light and heat evolve continuously through all rounds without `absorb()` or `reclaim_if_quiet()`. In `--local` each job uses one request band and up to two local bands. Capacity is up to 24 for eight jobs and 48 for 9–16 jobs. The `rank` column shows usage. Insulated boundaries let conduction redistribute heat without removal. Long-term temperature stability remains open.

History changes how waves arrive. Some conditions give negative feedback on reception. The next study of [cooling and thermal equilibrium](THERMAL_EQUILIBRIUM.md) varies cooling, local emission work and request intervals to test sustained sharing and recovery after shutdown. General startup from arbitrary initial states and exactly-once execution across real asynchronous nodes remain unproved.
