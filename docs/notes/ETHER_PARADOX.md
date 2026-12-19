# Where does aether remain when it vanishes from observation?

**Synchronise clocks at the ends of one arm. Turn the arm to a different angle and the wind is still invisible. But when light circles the sea and returns to the same clock, there is no second clock to adjust.**

Two results emerged when we tried this distinction in Rust.

- **Some differences disappeared completely.** Quadruple density and rigidity and adjust gravity, charge and thermal scales with them. Two clocks give identical raw records and every byte of the final field agrees. Inject light of fixed external energy and the agreement breaks. [What agrees?](#scale)
- **Another measurement can bring a difference back.** In uniform wind, adjusting rulers, clocks and synchronisation collapses 17 winds into one record class. Reversing a loop at one clock restores 17 classes. Evolving the grid gives stable periods in one sea and crossing intervals that change by more than fivefold in another. [Light around a loop](#ring)

The first concerns ambiguity of the mass scale. The second concerns identifiability of motion. Confusing them would let identical records alone stand as evidence for the disappearance of absolute rest.

The next experiment separates the sea from its computational grid. [Moving the grid](ETHER_FRAMES.md#slide) even changes the sign at coarse resolution. With [independently moving grains](ETHER_FRAMES.md#strand) and [no common clock scale](ETHER_FRAMES.md#clocks), some worlds stop after giving a light reading. [Compare in the observatory](../frames/index.html#clocks)

[Sea implementation](#world) · [Rigidity, pressure and gravity](#mechanics) · [Routes to a distant clock](#remote) · [Lifting a constraint externally](#release) · [Drag and colour](#drag) · [Electromagnetism and recoil](#field) · [Heat and degrees of freedom](#heat) · [Calibration](#standards) · [Limits of observation](#observer) · [Distributed execution](#process) · [Data and reproduction](../paradox/README.md)

```sh
cargo build --offline --release -p aether-sea -j 1
s=target/release/sea
"$s" paradox
"$s" paradox ring 0.4 elastic | "$s" paradox periods
"$s" paradox listen 1e-9 < docs/paradox/dials.csv
```

The final two lines run the instrument in a separate process. The reader receives only the five columns `ear,hand_x,hand_y,tilt,light`. They omit clock positions, wind velocity, grid time, gravity coefficient and corrections applied. Resolution and selection of marks are explicit instrument assumptions.

## Questions and assumptions

We construct a computational world in which a light-bearing medium exists. Space is a square periodic on both axes. All units are dimensionless. Values have no calibration to Earth’s orbit or historical apparatus dimensions. The performance of this world cannot settle the historical theories.

| Question | Clues from earlier records | Added hypotheses and costs |
|---|---|---|
| Rigidity carrying transverse waves, drag on bodies, longitudinal waves and gravity | [Use of MacCullagh’s rotational elasticity](ETHER.md#roots), [notes on Stokes and Maxwell](DISSIPATION.md), [relaxing edges](ETHER_DILEMMA.md#bonds) | Vary in-plane shear and compression independently. Suppressing compression fixes distant flow in the same step. Positive uniform density as a gravity source admits no periodic solution here. |
| Aberration, interference, total drag and colour-dependent partial drag | [Optical laboratory](LIGHT.md), [flow and body velocity](FLOW.md) | Separate the disc including its interior from the exterior problem. Optical response also depends on where deformation memory resides. |
| Motion-dependent electromagnetic effects, recoil and thermal equilibrium | [Cavities from rotation](ETHER_PHASE3.md#holes), [fluctuation experiments](THERMAL_FLUCTUATIONS.md) | Map rotation to signed charge and apply a quasistatic field once. Vary the recipient of recoil and the number of motions coupled to heat. |
| Can successive corrections hide the rest frame? | [Rulers and clocks with a reference to Lorentz (1904)](OBSERVER.md), [reading two hands](ETHER_PHASE3.md#clocks) | Separate adjustment of standards using returned light from measurements of rotations formed in the field. |

The right column and coupling equations below are hypotheses of this implementation. The historical material is confined to the earlier references in this repository. The four questions come from several traditions. We impose no requirement for a null result in every measurement.

<a id="world"></a>
## 1. State and dynamics of the sea

[`continuum::World`](../../research/aether-sea/src/continuum.rs) contains the previous [`Sea`](../../research/aether-sea/src/lib.rs). At each site direction $n=(x,y,z,w,u)$ has unit length and $n\cdot p=0$. The rotation plane is $x,y$, tilt $z$ and light $w$. Connected regions of high $s=x^2+y^2+z^2$ are read afterwards as “cavities”. The field keeps evolving if an instrument breaks. Here we prepare two already rotating cavities. See [earlier experiments](ETHER_PHASE3.md#holes) for formation without initial cavities.

On faces in both positive directions from each site add displacement $d$ and canonical momentum per unit mass $\pi$. Let $h$ be grid spacing, $D$ a centred difference, $\nabla^+$ a forward difference and $\operatorname{div}^-$ a backward difference. $B$ averages faces on either side to read at sites. $B^T$ returns half a force to each face. $P$ projects orthogonally onto admissible flows and is normally the identity.

$$
 v=P\bigl(\pi-B^T(p_w D w)\bigr),\qquad
 \rho_b=\rho(1-\operatorname{div}^-d),\qquad
 \rho_s=\rho_b+\rho a s.
$$

$v$ is physical face velocity. The grid has 8, 16, 32, 64 or 128 sites per side. Periodic inversions for pressure and gravity use a two-dimensional fast Fourier transform. With advection $p_w$ differs from a grid time difference of $w$. $\rho_b$ approximates density at small strain and $\rho_s$ sources gravity. $a$ adds a gravity source in rotating regions by assumption. No derivation from cavity inertia is implied. Reject steps with nonpositive density.

$$
\begin{aligned}
H=E_{\rm Sea}+\rho h^2\sum_i \bigg[&
 \frac{|v|^2}{2}+\frac{c_L^2}{2}(\operatorname{div}^-d)^2
 +\frac{c_T^2}{2}(\operatorname{curl}^+d)^2\\
 &+\kappa s\operatorname{div}^-d+\frac{\Phi}{2}(1-\operatorname{div}^-d+a s)\bigg]_i .
\end{aligned}
$$

$E_{\rm Sea}$ is the energy of [the earlier rotations and relaxing edges](ETHER_DILEMMA.md#bonds). Permanent springs retain in-plane restoring forces. Light and internal rotation use relaxing edges. Both systems share inertial surface density $\rho$ and high-frequency shear modulus $G$. In-plane transverse motion, compression and light have separate degrees of freedom. Light has one polarisation.

| Main `paradox` trial | Value |
|---|---|
| Side length, resolution, step, end time | 32, 32×32, 1/16, 16 |
| $\rho,G,\tau,e_0$ and stress-bearing components | 0.25, 1, 2, 0.000016, all five share a nonlinear relaxation rate |
| $c_T=\sqrt{G/\rho},c_L/c_T$ | 2, 1.5 |
| $a,\kappa$ and gravity coefficient $g$ with mean removed | 1, 0.09, 0.008 |
| Friction $\gamma$ and tilt–light exchange $\zeta$ | 0.012, 0.4 |
| Centre separation, initial uniform flow, peak initial light velocity at A | $(6,16)$, $(0.25,0)$, 0.002 |

[Time integration](../../research/aether-sea/src/continuum/dynamics.rs) advances springs, contact, optional memory transport and light advection by half steps, advances `Sea` a full step at the centre and completes the remainder in reverse order. Use a midpoint with the sphere tangent condition for advection and implicit midpoint for contact and memory transport. Projection and dissipation preclude assuming exact time reversal. Keep numerical errors as energy residuals without crediting them to heat. A failed update leaves the original state intact.

<a id="scale"></a>
## 2. Four questions in one sea

The [`paradox` voyage](../../research/aether-sea/src/lab/paradox/harbour/equivalence.rs) starts two counter-rotating cavities. Convert local rotation to signed charge and apply a quasistatic field once at the initial flow. Evolve the sea with compression, self-gravity, light advection and friction. Collect dissipated heat in a calorimeter and return it to in-plane motion every 0.25 units of time. Electromagnetic interaction length is 0.18, charge conversion $\alpha=0.65$ and initial calorimeter energy 0.01. Start the balance after external preparation.

Each observer records tilt and light each 1/32 turn from its initial hand position, 44 points each and 88 total. If either fails to complete the window the comparison is unavailable. The first [results](../paradox/identity.csv) fix resolution at $10^{-9}$. Factors below accumulate relative to the reference.

| $\rho,G$ | $g$ | $\alpha$ | Initial heat | Initial optical velocity | Differing marks | Maximum difference in divisions |
|---:|---:|---:|---:|---:|---:|---:|
| 1 | 1 | 1 | 1 | 1 | 0/88 | 0 |
| 4 | 1 | 1 | 1 | 1 | 44/88 | 256905 |
| 4 | 1/4 | 1 | 1 | 1 | 44/88 | 36796 |
| 4 | 1/4 | 1/2 | 1 | 1 | 32/88 | 686 |
| 4 | 1/4 | 1/2 | 4 | 1 | 0/88 | 0 |
| 4 | 1/4 | 1/2 | 4 | 1/2 | 44/88 | 303441 |

**Only A, the emitter, registered any differences.** All 44 points at distant B matched at this resolution. This leaves mutual detection unestablished.

### Why the last correction restores equality

Take $\lambda>0$. Multiply $\rho,G$ by $\lambda$, $g$ by $1/\lambda$, $\alpha$ by $1/\sqrt{\lambda}$ and calorimeter energy by $\lambda$.

1. Elastic acceleration depends on $G/\rho$, gravity and density on $g\rho$. Both are unchanged.
2. Charge scales as $\rho\alpha$. Potential is proportional to charge and the phase change includes another factor $\alpha$. Hence motion sees the combination $\rho\alpha^2$.
3. Released heat scales by $\lambda$. Calorimeter momentum and mass-normalised face momentum both scale by $\sqrt{\lambda}$. Exchanging them in the same order through the same angles gives identical physical velocity increments.
4. With identical initial directions and velocities, grid, boundaries, interventions and calculation order, the next directions, velocities, natural differences, displacements and momenta per unit mass agree. No postprocessing is needed.

At $\lambda=4$ mean density rises from 0.25 to 1, initial energy from 13.057905 to 52.231619 and initial torque from 0.164170 to 0.656680. Yet all 257 samples per hand of rotation, tilt and light agree before rounding. All 196,608 bytes of the final `World::freeze()` also agree. **The file omits coefficients and calorimeter.** The full `World` values including material properties differ. At $\lambda=3$ raw floating-point values differ, with zero differences across 88 quantised readings.

Alternatives include `held_out` with initial wind −0.38, transverse offset −4, emission 0.001 and heat exchange seed 73, `refined` with a halved step and `carried` with advected stress memory. The same factors work for all three. For fixed external light **energy** we halve initial velocity to preserve $\rho p_w^2/2$. This introduces an external absolute energy scale. The experiment shows a mechanism hiding the mass scale from internal readings and an intervention that breaks it.

<a id="mechanics"></a>
## 3. Rigidity and rarity, longitudinal waves and gravity

### Who pays for stiffness?

Knowing only $c_T^2=G/\rho$ sets no absolute lower bound on rigidity. Any arbitrarily small $\rho$ admits a corresponding $G$. Drag on bodies also needs a contact law and stress relaxation. In [earlier work](ETHER_DILEMMA.md#bodies), with light and clocks sharing springs, rotation of the clock alone could obstruct light.

In [this motion trial](../paradox/wind.csv) an initial phase gradient of 0.25 moves one cavity. At 32² through time 4, contact friction $\gamma=0,0.12,0.8$ gives mean speeds 0.13944, 0.12888 and 0.05301 and total heat 0.03029, 0.53177 and 1.27672. Rotation and edge relaxation persist even without friction. Heat includes rotational losses, so it cannot all be charged to translational resistance. At 64² and $\gamma=0.12$ the speed is 0.14066. Spatial resolution still matters.

### Zero speed and incompressibility

Let $k_h=2\sin(kh/2)/h$. Start with a small sinusoidal displacement in one direction and take its inner product with the initial shape until time 4. [`modes`](../paradox/modes.csv) also gives maximum deviations from these linear predictions.

$$
 \omega_T^2=c_T^2 k_h^2,\qquad \omega_L^2=c_L^2 k_h^2-g\rho .
$$

- With gravity off and $c_L=0$, a longitudinal displacement at zero initial velocity retains amplitude ratio 1 and a density difference. There is no restoring force. The transverse wave first crossed zero around 2.013.
- At $c_L/c_T=1,2,6$, longitudinal first zeros are 2.013, 1.006 and 0.335. Increasing speed alone leaves compression.
- `Constraint::Solenoidal` solves $\operatorname{div}^-v=0$ and projects onto admissible velocities. Impose compatibility on deformation from the start. Compression disappears at the price of accessing the whole domain to determine pressure.
- With $c_L=c_T$ and $g=4$ the lowest wave number on 16² gives $\omega_L^2=-0.3910$. The amplitude ratio grows to 6.140. The corresponding transverse wave stays bounded. A force amplifying density contrasts can dominate weak longitudinal restoration.

### Where does uniform mass go?

The [periodic grid inverse](../../research/aether-sea/src/continuum/mesh.rs) has a constant mode. Since $\sum_i\Delta_h\Phi_i=0$, the equation $\Delta_h\Phi=g\rho_s$ has no solution for positive mean source. `Gravity::Literal` returns an error immediately. `Gravity::Contrast` instead adopts the following and records the removed density.

$$
 \Delta_h\Phi=g(\rho_s-\langle\rho_s\rangle),\qquad \langle\Phi\rangle=0 .
$$

In [`gravity`](../paradox/gravity.csv) subtracting 0.25 from the uniform sea leaves it still. With two cavities on 32² remove 0.258611. Initial separation 12 becomes 12.00004 without gravity, 11.93827 with gravity and 11.93952 with both incompressibility and gravity at time 4. Removing in-plane compression leaves $a s$. At $a=0$ motion returns to the no-gravity result. We have no derivation of a gravity-free uniform medium. The incompatibility concerns a positive mean, periodic boundaries and this gravity equation together.

<a id="remote"></a>
## 4. What can a distant clock learn when compression disappears?

**We distinguish changes to the initial data from later interventions.** B samples at equal increments of its own rotation. Hand length is the magnitude of the weighted mean of $(x,y)$ inside its cavity. Tilt and light are the corresponding means of $z,w$. Record differences at $10^{-15}$ resolution, a computational comparison scale.

In [`shadow`](../paradox/shadow.csv) shift just the distant half by 4 sideways. B’s half matches at every initial site and total source agrees to rounding. Changed sites are at least 7 away vertically from B’s initial region. Within the first 1/16 turn on 64² at step 1/64, gravity gives a maximum hand-length difference of $1.08\times10^{-6}$. With only local restoring forces and friction the readings agree. Initial gravitational potentials already differ across seas.

In [`pulse`](../paradox/pulse.csv) evolve the same sea until A’s hand makes 1/8 turn. Fork it and apply opposite external impulses only within radius 2 near A. Let $\xi$ be the face centre along $x$ and $\eta$ the vertical distance from A’s initial position. Write $(r)_+=\max(0,r)$.

$$
 \Delta\pi_x=\pm0.08\,\xi\bigl(1-(\xi^2+\eta^2)/4\bigr)_+^2,\qquad
 \Delta\pi_y=0.
$$

Each intervention has zero total impulse. Record work separately for each sign since it depends on the prior flow. All bytes of `Sea` remain unchanged at the intervention itself. B samples every 1/64 turn from the start through 3/16 turn, without using the intervention as a cue. All earlier marks agree.

| 64², step 1/64 | Flow difference near B just after intervention | Maximum hand-length difference at B | Maximum tilt and light difference at B |
|---|---:|---:|---:|
| Local, $c_L=3$ | 0 | 0 | 0 |
| Local, $c_L=12$ | 0 | 0 | 0 |
| Incompressible | $9.50\times10^{-6}$ | $1.73\times10^{-11}$ | $3.98\times10^{-11}$ |
| Irrotational | $9.50\times10^{-6}$ | $1.73\times10^{-11}$ | $3.95\times10^{-11}$ |
| Impose both | $5.42\times10^{-20}$ | 0 | 0 |
| Only gravity solved globally | 0 | $6.70\times10^{-10}$ | $2.47\times10^{-11}$ |

The laboratory samples flow one unit to the side of B’s initial centre. Cancellation leaves only about $1.4\times10^{-17}$ at the centre even under incompressibility. B receives no flow velocity. With gravity, density stays fixed at the impulse itself and differences develop through subsequent deformation.

- Vertical clearance between intervention and observation regions is at least 12. From intervention to the final sample, the reference longitudinal distance $c_L\Delta t$ is 1.78 or 7.13. Raising speed to $c_L=24$ on 32² brings that distance to 14.25 and local springs alone change the optical reading.
- Refining the grid reduces the incompressible hand difference by a factor of about 16. Flow difference changes from $9.58\times10^{-6}$ to $9.50\times10^{-6}$. The continuum limit of the hand difference is unresolved.

Reference longitudinal distance gives no strict numerical causal bound. Finite differences and iterations may extend small influences farther. Pressure projection and gravity inversion do connect every site within one update. A distributed implementation would need a way to collect that information. This constitutive choice allows a distant field to change before light is sent.

<a id="release"></a>
### A stored component invisible from inside

Turn the mass-scale question around. **Can the same material have different saved fields that the clocks cannot distinguish?**

In [`release`](../paradox/release.csv) define $\chi=0.125(1-r^2/4)_+^3$ supported near A. Add its forward gradient to $\pi$ in one sea only. Here $r$ measures distance from A’s initial centre. Since $P\nabla^+\chi=0$ under incompressible projection, velocity $P(\pi-B^T(p_w D w))$ stays unchanged. The equations cannot see this difference while the same admissible operations continue. The argument excludes rounding and implementation range limits.

At dimensionless time 1 the files differ, with maximum velocity-field difference $2.0\times10^{-16}$. Branch into three cases and continue to time 17. Results use 32², step 1/16 and resolution $10^{-9}$.

| Release condition | Maximum velocity difference just after release | Work on reference | Work on gradient case | Differing marks |
|---|---:|---:|---:|---:|
| Remain incompressible | $2.0\times10^{-16}$ | 0 | 0 | 0/88 |
| Release preserving actual velocity | $2.0\times10^{-16}$ | 0 | 0 | 0/88 |
| Release preserving canonical momentum | 0.10220 | 0.012038 | 0.020817 | 44/88 |

[`World::release`](../../research/aether-sea/src/continuum/dynamics.rs) returns the change in kinetic energy across release. To preserve velocity reconstruct $\pi$ as $v+B^T(p_w D w)$. Preserving canonical momentum lets the previously excluded component enter motion. This takes external work. Allowing compression from the start costs about 0.005623 work at gradient insertion and affects 44 points without a release.

Zero here means agreement at the instrument marks. Raw hand bits differ. Under fixed incompressible equations the gradient is a redundant representation of state. Only a new release rule makes it matter for future motion. Different saved files alone cannot establish the existence of invisible matter.

<a id="drag"></a>
## 5. How much drag?

### Two measurements in one uniform flow

[`orbit`](../paradox/orbit.csv) is a geometric-optics control in a uniform sea. With apparatus speed $V$ and dragged fraction $f$, the apparatus sees wind $U=(f-1)V$. Define a local apparent angle $\arctan(-U/c)$ for light entering perpendicularly in the medium frame. Let $T_x,T_y$ be round-trip times on perpendicular arms of equal length. A 90° turn changes their difference by $2(T_x-T_y)$.

Set $V/c=0.2$ and $c=2$. In a stationary medium the angle is 0.19740 radians and the change on rotation is 0.04209. Full drag removes both effects. This is one way to erase a round-trip difference in the model. A null result alone cannot select full drag. Distant stellar wavefronts and curved rays around Earth lie outside the measurement.

### A moving disc and a still far field

[`pressure`](../paradox/pressure.csv) projects initial flow of speed 1 inside the disc and 0 far away. Zero divergence and curl across the periodic grid remove all nonconstant modes. At 32² the speed is 0.077695 everywhere and slip relative to the disc is 0.922305. The mean initial flow fixes the value.

What if the interior is excluded? [`exterior`](../paradox/exterior.csv) solves a two-dimensional exterior problem for unit radius and speed. For each candidate field measure surface velocity and area-weighted root mean squares of numerically differentiated divergence and curl over $1<r<5$. Measure the far field separately at $r=16$.

| Velocity construction | Surface | Remaining discrepancy |
|---|---|---|
| Translate the whole domain | Normal and tangential match | Far speed 1 |
| Velocity potential $\phi=-\cos\theta/r$ | Normal matches, tangent reversed | RMS tangential slip $\sqrt{2}$ |
| $\phi=x F(r)$ | Both match | Divergence about 0.406 |
| Stream function $\psi=y F(r)$ | Both match | Curl about 0.406 |

Set $F(r)=(1+z)e^{-z}$ and $z=r-1$. For a potential use $v=\nabla\phi$, for a stream function $v=(\partial_y\psi,-\partial_x\psi)$. At the surface the dipole solution gives $(v_r,v_\theta)=(\cos\theta,\sin\theta)$ while the body has $(\cos\theta,-\sin\theta)$. A similar difficulty thus appears outside a periodic domain. This example leaves other boundary shapes open.

### One flow, six colours

[`colours`](../paradox/colours.csv) extends [the small-amplitude relaxing spring solution](ETHER_DILEMMA.md#waves) to a moving sea. At fixed real angular frequency $\omega$ let the complex wave number at rest be $k_0=q+i b$. When light advects and the natural difference relaxes on grid edges, in a uniform flow $U$ we have

$$
 (\omega-Uk)^2=c_T^2 k^2\frac{-i\omega\tau}{1-i\omega\tau},
 \qquad k(U)=\frac{k_0}{1+U k_0/\omega}.
$$

Phase speed is $\omega/\operatorname{Re}k$ and amplitude attenuation $\operatorname{Im}k$. For comparison define $n=c_T/v_{\rm phase}(0)$. Over $\omega=0.2$ to 8, $1-1/n^2$ changes from 0.458 to 0.000975. Multiplying the same body speed by these values would assign incompatible sea speeds to different colours. Here the sea itself moves. Differencing phase speed at $U=\pm0.01$ gives a slope varying from 0.542 to 0.999. Dispersion permits colour dependence in one flow. We claim no fit to moving-water measurements.

[`transport`](../paradox/transport.csv) is an elastic control without relaxation. Reread the phase of one sinusoid on the grid. The prediction is $(c_T k_h+U\sin(kh)/h)/k$. For the fourth harmonic the grid coefficient on advection is 0.637, 0.900 and 0.974 on 16², 32² and 64² respectively. A coarse mesh alone can mimic partial drag.

### In what frame is deformation memory at rest?

Switch between [`Memory::Fixed` and `Memory::Advected`](../../research/aether-sea/src/continuum/memory.rs). The former computes relaxation on each edge. The latter adds transport of the optical natural difference. Here alone $\delta$ is a forward difference without division by $h$ and $\Lambda$ the corresponding backward divergence. Write $a_w$ for the natural difference of light, $R=\delta w-a_w$, and denote the mean of $a_w$ on adjacent edges divided by $h$ by $A$. Add the update

$$
 \dot a_w=-\delta(A\cdot Bv),\qquad
 \dot\pi=\frac{c_T^2}{h^2}B^T[A\,\Lambda R].
$$

The change in $G\sum |R|^2/2$ is $-G\sum(\Lambda R)(A\cdot Bv)$. It cancels the kinetic energy gained in the other equation. Use the same midpoint in both. When natural differences form a displacement gradient this corresponds to advecting that displacement. Adding a gradient leaves the component detected by summing natural differences around a loop and the rotation-plane memory untransported.

In [`memory`](../paradox/memory.csv) decompose a weak single mode into six cosine and sine coefficients for light, momentum and memory. Solve independently by fourth-order Runge–Kutta and compare with the grid. Two predictions differ only in advection in the memory equation. At 32², step 1/64, third harmonic and $U=0.3$ the maximum errors normalised by peak observed mode amplitude are

| Actual law | Prediction with memory on grid | Prediction with memory moving with light |
|---|---:|---:|
| `Fixed` | 0.0001745 | 0.22844 |
| `Advected` | 0.22851 | 0.0001774 |

In still conditions the predictions coincide. Wind lets the experiment distinguish where earlier light is remembered. Even `Advected` retains the grid, periodic boundaries and other components forming the clocks.

<a id="field"></a>
## 6. What turns when charge moves?

### A single electromagnetic intervention

[`World::field_pulse`](../../research/aether-sea/src/continuum/field.rs) computes $q=\rho\alpha(xp_y-yp_x)$ from the rotation sense. Require zero total charge and supply no line or distance between cavities to the force law. The experimenter sets reference speed $c=c_T$ and rigid translation velocity $V$ relative to a uniform medium. This is a two-dimensional quasistatic hypothesis with unit permittivity.

$$
\begin{aligned}
 (\Delta_h-((V/c)\cdot D)^2)\phi&=-q,&
 {\cal A}&=V\phi/c^2,\\
 E&=-D\phi+V(V\cdot D\phi)/c^2,&
 B_z&=(D\phi\times V)_z/c^2 .
\end{aligned}
$$

Sum torque about the origin from $q(E+V\times B)$. Separately apply the interaction energy with field eliminated, $(1-|V|^2/c^2)h^2\sum q\phi/2$, once. The angle applied in the rotation plane of $n,p$ at each site is $\Delta t\,\alpha(1-|V|^2/c^2)\phi$. Local charges remain unchanged. Measure the change in orbital angular momentum from the resulting field.

[`torque`](../paradox/torque.csv) puts two counter-rotating cavities 16 apart at 45° in the centre of a square of side 40. Results use $V/c=0.2$.

| Resolution | Electric and magnetic torque | Measured rate of orbital angular momentum change | Relative difference |
|---:|---:|---:|---:|
| 32² | 0.0026070 | 0.0023333 | 10.5% |
| 64² | 0.0026078 | 0.0025358 | 2.8% |
| 128² | 0.0026131 | 0.0025948 | 0.70% |

Results were near zero at rest, parallel and perpendicular. Reversing velocity preserved sign while a tilt of −45° reversed it. **Oblique orientation leaves a motion-dependent effect in this model.** We omit retarded radiation, acceleration, material stress supporting electrodes and continuous field angular momentum accounting. A reconstruction of the Trouton–Noble apparatus would need more. Orbital angular momentum on a periodic plane depends on the cut, so use torque in the main trial only to compare scales at identical placement.

### Who receives recoil?

[`contact`](../../research/aether-sea/src/continuum/contact.rs) introduces a separate local hypothesis. Let $T$ be the matrix of non-optical spatial gradients projected onto the tangent plane, $r=p+TBv$ the relative motion and $P_n$ the sphere tangent projection. At the midpoint compute

$$
 \Delta p=\Delta t\,s\,P_n[-\gamma r+\zeta(r_w e_z-r_z e_w)]
$$

The $\zeta$ term exchanges tilt and light without doing work itself. Friction produces heat $\rho h^2\Delta t\sum s\gamma |r|^2$. `Mutual` returns $B^TT^T\Delta p$ to the faces. `Clamped` assigns just this recoil to an external support and tracks the omitted work separately. Both compensate for the change in canonical optical momentum to isolate recoil. When pressure excludes velocities record the lost kinetic energy under `rejected`.

For [`contact.csv`](../paradox/contact.csv), case `both`, 32² and step 1/32, the sum of separately accumulated material and face impulses is $2.08\times10^{-17}$ with recoil returned and −0.03613 with it exported. In the latter case the energy residual is −0.005771 without external work, $1.89\times10^{-6}$ with it restored and $4.62\times10^{-7}$ after halving the step.

Cancellation was checked for contact. A grid-wide translational momentum indicator changed from 23.7652 to 23.7518 even with recoil returned. Exact total momentum conservation including grid anchoring and stress memory remains unresolved.

<a id="heat"></a>
## 7. How many motions receive heat?

[`Reservoir`](../../research/aether-sea/src/continuum/bath.rs) has momentum $p_R$ and energy $p_R^2/2$. Extract a circulation around four edges or a gradient component of mass-normalised face motion and rotate it in a plane with the calorimeter momentum. Rotation preserves energy and the sum of face velocities. Seeded draws specify components and angles. No temperature target is imposed.

In [`heat`](../paradox/heat.csv) freeze positions and place all initial energy 1 in the calorimeter. With $M$ independent accessible face momentum components, equipartition predicts $1/(1+M)$. Discard 128 sweeps, measure two successive windows of 512 sweeps and average over three seeds.

| Accessible motion | $M$ | 8² | 16² | 32² |
|---|---:|---:|---:|---:|
| Translation only, no exchange | 0 | 1 | 1 | 1 |
| One circulation | 1 | 0.48849 | 0.48849 | 0.48849 |
| Shear only | $N^2-1$ | 0.015429 | 0.003816 | 0.000939 |
| Shear and compression | $2(N^2-1)$ | 0.007782 | 0.001927 | 0.000503 |

No exchange uses no randomness and has one recorded seed. At fixed temperature $k_B T=1$, predicted kinetic energy is $(1+M)/2$. With both kinds accessible it grows through 63.5, 255.5 and 1023.5. Finite heat leaves less per motion. Coupling to one site alone gave no change with grid size. This tests accessible momenta and classical partition. Blackbody spectra and the infinite-degree limit are outside the calculation.

[`recycle`](../paradox/recycle.csv) evolves a sea rejecting heat and another returning calorimeter heat every 0.25. At seed 37 with emission, 43 of A’s 44 points and none of B’s differ. Without emission the light and tilt differences vanish at both. Closed energy residuals with recycling are 0.008930, 0.002142 and 0.000532 at steps 1/16, 1/32 and 1/64. Sharing one calorimeter across the domain adds an external route for heat between places.

<a id="standards"></a>
## 8. Which corrections hide wind?

[`Cone` and `Standards`](../../research/aether-sea/src/instruments.rs) are a control with uniform, nondispersive propagation. They issue no commands to reshape actual cavities. Given wind $U$ and arm $\mathbf r$, take the positive solution $t$ of

$$
 |\mathbf r-Ut|^2=c^2t^2 .
$$

The reader receives a reference round trip $T_0$, two unadjusted perpendicular round trips $T_x,T_y$ and axial one-way readings $t_+,t_-$. Preparation aligns wind with one axis. This requires a reference duration and one remote clock reading. Define adjustments

$$
 l=T_y/T_x,\qquad r=T_0/T_y,\qquad s_0=rl(t_- - t_+)/2
$$

Scale axial rulers by $l$ and clock rates by $r$. Add $s_0$ times the axial mark count to the remote clock. Only now substituting propagation solutions yields $l=r=\sqrt{1-U^2/c^2}$ and $s_0=U/c^2$. No relativistic transformation is supplied as input. The experimenter did select those three adjustments. Spontaneous deformation of cavities in these ratios remains unestablished.

In [`calibrate`](../paradox/calibrate.csv) at $c=2,U=0.4$ we obtain $l=r=0.979795897$ and $s_0=0.1$. Test the same settings on a 45° arm withheld from calibration.

| Adjustment | Difference of perpendicular round trips | Largest one-way deviation from reference | Largest oblique one-way deviation |
|---|---:|---:|---:|
| None | 0.021046 | 0.125 | 0.08926 |
| Ruler | 0 | 0.11237 | 0.08248 |
| Ruler and clock rate | 0 | 0.1 | 0.07071 |
| Also remote clock origin | 0 | $5.6\times10^{-17}$ | 0 |

Keeping those settings, a second wave speed leaves a difference of 0.02654 and a 90° turn of wind leaves 0.11237. The second law uses uniform propagation at the resting phase speed for $\omega=0.5$. These one-way times follow ideal characteristics. The front and energy arrival of a dispersive, attenuating packet are different observables.

In [`classes`](../paradox/classes.csv) create 17 worlds from $-0.8$ through $0.8$ in increments of 0.1. Group equal records at resolution 0.0001.

| Available measurements | Distinct records | Worlds matching rest |
|---|---:|---:|
| Round trips alone | 9 | 1 |
| Outward and return legs separately before adjustment | 17 | 1 |
| Both legs in three directions after three adjustments per world | 1 | 17 |
| Same adjustments, also measure a second speed | 17 | 1 |
| Same adjustments, also measure local aberration | 17 | 1 |
| Same adjustments, also make a circuit back to one clock | 17 | 1 |

Calibrate each world independently. Anyone with the original readings or correction values still has the discarded information. This distinguishes 17 known candidates. Uniqueness for arbitrary unknown motion remains open.

<a id="ring"></a>
## 9. Take the final correction around a loop

**Add a clock and cancel its offset with a neighbour. What happens on the edge from the last clock back to the first?**

Add $b_i$ to each clock origin. An adjacent one-way reading gains $b_{i+1}-b_i$. Around a closed path these corrections always sum to zero. In the uniform-wind test, however, the required correction for successive intervals in the same direction totals $s_0 L$ per circuit, where $L$ is the axial mark count around the loop. A nonzero sum demands two origins for one clock. Cut the periodic boundary, introduce a discontinuity or accept the circuit discrepancy. This global property of the finite world differs from a local measurement on an infinite plane.

### Two directions at one grid point

[`cycle`](../paradox/cycle.csv) is a separate numerical experiment. Set the sea side to 8 and start uniform rotation of radius 0.12 at all sites. Initialise stress memory, then use `prepare::excite` to rotate the $w,u$ plane and place a sinusoid of one wavelength per circuit. Read one hand and light at the same site under two independent launches. A marks the positive direction and B the negative. Here the hand is one site of a uniform rotation. The next section tests two localised cavities. The experimenter supplies symmetry of the initial waves.

Match launch velocity to a travelling wave in the elastic control. Require excursions of at least $10^{-10}$ on each side of a positive-to-negative light crossing. Write $P_+,P_-$ for the first two crossing separations in hand turns in the respective directions. In the elastic small-amplitude limit

$$
 D=\frac{P_- - P_+}{P_-+P_+}
   \simeq\frac{U}{c_T}\frac{\sin(kh)/h}{k_h}
   =\frac{U}{c_T}\cos(\pi/N).
$$

This ratio needs neither absolute rotation rate nor a distant clock. At $U/c_T=0.2$ the readings for $N=8,16,32$ are 0.18476, 0.19616 and 0.19904. Wind reversal flips the sign. At rest the result is zero to rounding. Reread [the same site’s raw record](../paradox/ring.csv) in [another process](../paradox/periods.csv).

```sh
target/release/sea paradox periods < docs/paradox/ring.csv
target/release/sea paradox ring -0.4 elastic | target/release/sea paradox periods
target/release/sea paradox intervals
```

### When an interval masquerades as a period

In a relaxing sea the same excitation may include several modes. [`intervals`](../paradox/intervals.csv) records every crossing through time 24 on 32² with wind 0.4.

| Sea, forward launch | First interval | Next interval | Thereafter |
|---|---:|---:|---|
| Elastic control | 0.525766 | 0.525747 | Repeats at nearly equal intervals |
| Relaxation and contact, edge-bound memory | 0.535422 | 0.513374 | 0.507702, 0.469248 |
| Relaxation and contact, optical memory advects | 0.478953 | 2.560175 | No further readable crossing |

Halving the step from 1/32 to 1/64 shrinks the forward elastic range of intervals from $3.80\times10^{-5}$ to $9.54\times10^{-6}$. With memory transport the large change survives, with intervals 0.478998 and 2.560037. In reverse, no interval appears by time 8 and just one of 1.426412 by time 24.

Consequently an initial $D$ near 0.241 with relaxation or about 0.50 with memory transport cannot be taken as a wind speed ratio. In a 16² control at amplitude 0.002 neither direction yielded two crossings even by time 24. Blank cells mark failed observation.

<a id="observer"></a>
## 10. What remains for two observers?

[`witness`](../paradox/witness.csv) uses two cavities rotating the same way, without the initial electromagnetic pulse or heat return. Vertical separation 16 gives two equally long routes across periodic boundaries. Use transverse offsets 0 and 6 and exchange $+0.25$ and $-0.25$ winds. Compare equal counts of local marks at resolution $10^{-8}$.

| Change | Total changed marks | Of those, distant B |
|---|---:|---:|
| Repeat the same computation | 0/88 | 0 |
| Reverse wind at offset 0 | 0/88 | 0 |
| Wind versus rest at offset 0 | 44/88 | 0 |
| Reverse wind at offset 6 | 41/88 | 0 |
| Same, halve step or refine to 64² | 42/88 | 0 |
| Reverse offset and wind together | 0/88 | 0 |
| Reverse wind at offset 6 with advected light memory | 42/88 | 0 |
| Same wind, change only memory transport | 43/88 | 0 |
| Separate relaxation rates of light and other components, reverse wind | 68/88 | 27 |
| Remove large-strain softening | Unavailable | Unavailable |

The final row lost a clock needed for measurement. Record length is excluded as a wind cue. The reader infers positive direction from the first valid arc. It reports an error for apparent gaps of at least a quarter turn, reversals, vanished hands or insufficient samples. Failure after all required marks leaves the earlier record valid. Whole turns hidden between samples can escape detection.

### A wind direction produced by computation

The initial implementation read only faces in positive directions. Reversing wind changed 43/88 points even at zero offset. Averaging the two faces around each site and returning recoil with matching weights gave 0/88. Keep the one-sided rule as `Registration::Forward` and the `one_sided` control. A [regression test](../../research/aether-sea/tests/continuum.rs) also compares mirrored fields directly.

### Distinguishing records and naming a wind

[`atlas`](../paradox/atlas.csv) uses five known speeds $-0.5,-0.25,0,0.25,0.5$. Align records on common marks and find the candidate minimising squared distance between quantised readings. Abstain on ties. A calibrator knows speed labels. A separate matcher receives only candidate order and sequences of readings.

First compare samples with themselves to find duplicate templates. At $10^{-8}$ resolution and zero offset, light and tilt at both observers give three record classes. Sign disappears. At offset 6 there are five, though distant B alone gives one. Without emission, light and tilt at both give one class while hand lengths give five. Allowing different internal observables changes the classification of the same worlds.

Fix offset-6 templates and change only the unknown cases. Each row counts unique correct speed identifications from five new records.

| Departure from templates | Light and tilt at both | Hand lengths at both |
|---|---:|---:|
| Halve time step | 5/5 | 5/5 |
| Use region-dependent steps | 5/5 | 5/5 |
| Increase flash strength by 1% | 3/5 | 5/5 |
| Give both a small initial phase gradient of 0.03 | 5/5 | 1/5 |
| Mirror lateral placement | 1/5 | 1/5 |

Mirroring preserves all speed magnitudes in the answers while reversing every moving case’s sign. These trials restrict candidates to a finite set and provide known calibration records. A clock difference still has no unique interpretation as absolute motion relative to the background.

<a id="process"></a>
## 11. Evolving one sea across processes

[`tide::Team`](../../research/aether-sea/src/tide/peers.rs) reuses child processes solving neighbouring regions. Two children exchange boundary directions and spring state over Unix sockets. They advance at different times within each interval. At outer steps the parent gathers optical state and updates flow, gravity and pressure. This is a global synchronisation point. Anonymous local interactions alone do not solve every constraint here.

In [`schedule`](../paradox/schedule.csv) advance the sea including the electromagnetic pulse and heat return with two children. Replaying identical events in one process gives the same final field and raw clocks. Quadrupling mass scale at fixed partition also yields agreement. With material held fixed, changing the event seed gives up to 178 divisions of difference and switching to uniform steps up to 2,178. Both change 44 of 88 points at $10^{-9}$ resolution. Halving the step reduces the maxima to 100 and 1,460 divisions.

[`World::freeze` and `thaw`](../../research/aether-sea/src/continuum/state.rs) use 192 bytes per site when all components relax. The original sea stores 80 bytes of direction and tangent variables and 80 of natural differences on two positive edges per site. After the whole sea append 32 bytes of $d_x,d_y,\pi_x,\pi_y$ per site. All values are little-endian `f64`. Files omit grid shape, material, time, communication history, reader, calorimeter momentum and random state. Supply matching conditions on restoration.

Use `launch / drift / inspect` for trials on 32² with fixed material and heat exhausted. Uniform steps reproduce the same field across interruption and resumption. `peers` and `audit` reset event seeds on each invocation. `voyage` includes the calorimeter in one continuous experiment. Resuming its exact future would require retaining calorimeter state and intervention order alongside the field.

## 12. What remains inside this world?

A stationary grid, stress memory, global pressure, a calorimeter and clock synchronisation each introduced references. Erasing one could open a new measurement path. In a sea forbidding longitudinal vibration, for instance, the receiver’s hand registered a distant impulse.

Two worlds with different density scales left information inaccessible to these clocks. How far can worlds known to differ externally agree under permitted internal operations? We record that boundary through what moved, what was measured and the precision at which differences appeared.

[All 29 tables, conditions and commands](../paradox/README.md) · [Implementation entry point](../../research/aether-sea/src/lab/paradox.rs) · [Record checks](../../research/aether-sea/tests/records/paradox.rs)
