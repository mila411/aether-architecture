# Can the ether choose a length of its own?

**We struck the same places with the same strength. A half-turn in one phase separated two outcomes. The gap between concentrations shrank from 12 to 10.936 in one case and opened to 12.743 in the other.** A lattice site knows only its own oscillation and the state of its neighbors.

One counterrotating pair approached and repeatedly exchanged left and right rotation directions. Across several preparations the separation at peaks of rotation clustered near 6. Even after compression or expansion it returned close to this value. Stopping there would suggest a molecular bond length.

With a longer wait, the spacing changed. Energy eventually concentrated at the center even while two peaks of rotation were visible. We tested separately **whether two objects persist, whether the motion repeats and whether a length can be read repeatedly**.

[Sources and vortices](#vortex) · [Hypothesis and preparation](#law) · [Approach and repulsion](#approach) · [Force and spin flux](#cut) · [Bond test](#bond) · [Lifetime](#life) · [Beats](#beats) · [Ruler and light](#ruler) · [Reproduction](#replay)

The sequel on [three-dimensional ether](THREADS.md) links two rings. Light enters after the shape vanishes. Can it distinguish the past that made the shape?

<a id="vortex"></a>
## 1. The length preserved by classical vortices

[Section 5 of Helmholtz’s 1858 paper](https://21sci-tech.com/Articles_2009/Helmholtz.pdf#page=22) describes the mutual motion of two thin parallel straight vortex filaments in an infinite fluid. In [the English translation](https://fluid.dtu.dk/-/media/centre/fluid_dtu/journal_papers/aam_chap3_final.pdf#page=15) the motion is perpendicular to the line joining them and their distance is constant. [Thomson’s On Vortex Atoms (1867)](https://zapatopi.net/kelvin/papers/on_vortex_atoms.html) lists interactions of vortex rings as a research problem and considers interlinked rings. Here we give straight vortex filaments finite thickness to make cylindrical vortices. Linked 3D rings lie outside this experiment.

We extend [the earlier contour integral](MATTER.md#column) to [two independent closed curves](../../research/aether-optics/examples/kelvin/pair.rs). Vorticity occupies only the interiors of polygons of radius 1. We move every vertex at the velocity induced by both contours, allowing deformation. From the area centroids of the sections we measure separation, accumulated angle of the joining line and displacement of its midpoint.

Set left vorticity to 2 and right to $2\sigma$. Let $d$ be the initial center separation and the left circulation be $\Gamma=2\times$ the initial polygon area. Thin filaments induce speed $\Gamma/(2\pi d)$ at the other filament. For an initially horizontal pair we can check orbital angular velocity for like signs and translation speed for opposite signs against

$$
\Omega=\frac{(1+\sigma)\Gamma}{2\pi d^2},\qquad
V_Y=\frac{(1-\sigma)\Gamma}{4\pi d}.
$$

| $d=6$, 32 vertices each, time 120 | Observed motion | Measured mean | Thin filaments | Maximum change in spacing |
|---|---|---:|---:|---:|
| Like signs | Orbit of 6.63733 rad | 0.055311 | 0.055199 | 0.001326 |
| Opposite signs | Upward translation of 19.84086 | 0.165341 | 0.165598 | 0.000044 |

[The full record](../records/kelvin_pair.csv) includes area errors at separations 4, 6, 8 and 12 with 32 and 64 vertices each and step 1/16. Different initial separations each stay nearly fixed. The pair can **carry a length given at the start**. We found no mechanism here for choosing one length among many.

<a id="law"></a>
## 2. Make two examples of the earlier matter in one space

We now use [the ether hypothesis with internal degrees of freedom](MATTER.md#law) in a calculation independent of the classical vortices. There is no object list, partner search, pair potential, target distance or transition rule for molecules. [`Lattice::step`](../../research/aether-optics/src/matter.rs) uses the previous equations of motion. The new `Lattice::from_fn` accepts initial displacement and velocity at the same instant.

Until probe light enters, $z=w=\dot z=\dot w=0$. Write $X,Y$ for spatial directions, $\mathbf q=(x,y)$ for internal displacement at a site, $\mathbf p$ for velocity and $s=x^2+y^2$. We use the following part of the model.

$$
V(s)=\tfrac12s[1+\beta s(s-2)],\qquad
\ddot{\mathbf q}=b^2\Delta_h\mathbf q-[1+\beta s(3s-4)]\mathbf q.
$$

We set $b=1$ and $\beta=0.5$ with extra amplitude-gradient term $\chi=0$. A local spring that softens then stiffens already favors concentration of oscillations. The linear control has $\beta=0$. Here $\ell=xp_y-yp_x$ denotes internal angular momentum density, distinct from fluid vorticity or physical charge. Its integral is $Q$. Default parameters are dimensionless, with spacing $h=1/2$ and time step $\Delta t=1/8$. `span` measures the width between the outer samples. The period is `span` $+h$.

### What modern models already show

- [Figures 13–15 of Q-ball Dynamics by Battye and Sutcliffe](https://arxiv.org/pdf/hep-th/0003252#page=18) show how two localized oscillations can approach, repel and transfer a conserved quantity depending on phase.
- [Copeland, Saffin and Zhou](https://arxiv.org/abs/1409.3232) studied localized structures in which opposite internal rotations alternate. [Equation 2.2 and Section 3 of Xie, Saffin and Zhou](https://arxiv.org/pdf/2101.06988#page=4) address their lifetime. Writing $\phi=x+iy$ and doubling the entire dark energy density of our model gives continuum potential $|\phi|^2-|\phi|^4+0.5|\phi|^6$. This corresponds to a sextic coefficient of 0.5 in their model. Their $g$ differs from our optical coupling $g$.

Phase dependence and alternating rotation have precedents. Here we ask if striking our previously chosen uniform medium for a finite time can produce these effects and whether the internal clock and both ends can actually be used.

### Two preparations

In [the two-strike preparation](../../research/aether-optics/examples/pair/mod.rs) we strike the resting field at $X=\pm d/2$. At radius $r$ from each center the velocity increment has magnitude $\max(0,1-r^2/25)^2$. At times $-1.5$ and 0 strike the left in internal directions $x,y$ in order. The right strikes transform the left by $R(\varphi)\,\mathrm{diag}(1,\sigma)$. The rotations agree at $\sigma=+1$ and oppose at $-1$. The drive phase $\varphi$ leaves later phase differences free to evolve. For $d\ge10$ the driven regions do not overlap and we prescribe no approach speed. At time 0 the first oscillation has already spread.

In [the prepared single-body control](../../research/aether-optics/examples/pair/profile.rs) we separate out the radiating formation stage by relaxing the amplitude $A$ of one rotating field. Set the boundary of a square of half-width 24 to zero, take $I=h^2\sum A^2$ and $\omega=16/I$ and iterate until the maximum absolute residual below falls under $10^{-10}$.

$$
b^2\Delta_h A+[\omega^2-1-\beta A^2(3A^2-4)] A=0.
$$

This makes the energy of one object stationary at internal angular momentum 16. To account for half-step force evaluation initialize $\mathbf q=(A\sqrt{1-(\omega\Delta t/2)^2},0)$ and $\mathbf p=(0,\omega A)$. The simultaneous discrete $Q$ thus includes the square-root factor. In a single body evolved to time 24 the maximum change in $s$ was at most $4.83\times10^{-8}$. Translate, rotate or reflect a copy of that solution and add the two. Preparation ends without relaxing the pair.

Overlapping tails give different initial combined energies, $Q$ and momenta even at equal $d$. At $d=12$ for corotation, changing phase from 0° to 180° changes energy from 29.493 to 28.823. For the two strikes the same comparison gave 31.36721 and 31.36724. We record `energy0`, `spin0` and `p_x0` as measured.

<a id="approach"></a>
## 3. Did superposition alone move the peaks?

Compare two histories. In one, evolve both oscillations in a shared field. In the other, evolve each in isolation and superpose them at matching times. Interference can move peaks in the second case too. Both use the same [measurement code](../../research/aether-optics/examples/pair/measure.rs).

- `length` is the distance between left and right centroids weighted by $s^2$. Count the central column half on each side. Integrate weights vertically in each column. If the center reaches at least half the smaller peak, the two are unresolved and we leave the field blank.
- `extra_length` subtracts the independent superposition spacing from the shared field spacing. `field_residual` takes the Euclidean norm of differences in all $(\mathbf q,\mathbf p)$ components before weighting and divides by the same norm of the independent superposition.
- `spin_length` gives the left–right centroid separation $L_\ell$ weighted by $\ell^2$. A single concentration with a central node can give a value. We never use this to certify two bodies.

Compare [formation from two strikes](../records/pair_contact.csv) with [two prepared bodies](../records/pair_prepared.csv) at span 80, $d=12$, corotation and time 24. The last column gives the change in internal angular momentum of the right half.

| Preparation | Phase | Initial spacing | At time 24 | Independent superposition | Spacing difference | $\Delta Q_R$ |
|---|---:|---:|---:|---:|---:|---:|
| Two strikes | 0° | 12.000 | 10.936 | 12.165 | −1.229 | 0 |
| Two strikes | +90° | 12.000 | 12.136 | 12.007 | +0.129 | −1.2375 |
| Two strikes | −90° | 12.000 | 12.136 | 12.007 | +0.129 | +1.2375 |
| Two strikes | 180° | 12.000 | 12.743 | 11.815 | +0.927 | 0 |
| Two singles | 0° | 11.971 | 11.008 | 11.971 | −0.963 | 0 |
| Two singles | +90° | 11.999 | 12.004 | 11.999 | +0.005 | −0.7955 |
| Two singles | −90° | 11.999 | 12.004 | 11.999 | +0.005 | +0.7955 |
| Two singles | 180° | 12.026 | 12.757 | 12.026 | +0.731 | 0 |

Across 12 linear controls `field_residual` reached at most $3.98\times10^{-15}$. For instance at $d=10$, corotation and 180°, apparent spacing grew to 13.447, matching independent superposition. The nonlinear two-strike runs already have a relative difference up to $4.631\times10^{-5}$ at time 0. At time 24 the table’s two-strike cases at 0° and 180° gave 0.276 and 0.204.

Phase alone cannot predict the entire motion. At $d=16$ with corotating strikes the measured gaps at time 24 were 15.903 at 0° and 16.089 at 180°. The differences from independent superposition were **+0.0865 and −0.1002** respectively, reversing the signs at $d=12$. These readings include radiation during formation. At counterrotation, $d=10$ and 0° the gap shrank to 9.201 at time 24 while the relative momentum defined below changed in the positive direction.

<a id="cut"></a>
## 4. Two quantities crossing the boundary

### Predict approach and repulsion from the centerline

In the dark continuum limit take momentum density along $X$ to be $-\mathbf p\cdot\partial_X\mathbf q$. Differentiate in time and substitute the equations in Section 2. The momentum flux into the right half through the centerline is

$$
T_{XX}=\tfrac12\bigl(|\mathbf p|^2+b^2|\partial_X\mathbf q|^2-b^2|\partial_Y\mathbf q|^2\bigr)-V(s)
$$

Just after preparation, with quiet outer edges, integrating along the centerline estimates the rate of change of $P_{\rm rel}=(P_{X,R}-P_{X,L})/2$. A positive value drives the sides apart. The [check](../../research/aether-optics/examples/pair/stress.rs) also advanced a separate velocity-reversed sample by one step and measured a centered difference. This expression never updates the motion.

| Spacing of prepared singles | $\dot P_{\rm rel}$ at 0° corotation | $\dot P_{\rm rel}$ at 180° corotation |
|---:|---:|---:|
| 10 | −0.06369 | +0.07023 |
| 12 | −0.01996 | +0.02048 |
| 14 | −0.00588 | +0.00592 |
| 16 | −0.00172 | +0.00172 |

Of [96 cases with spacing from 1/2 to 1/6](../records/pair_stress.csv) the table uses $h=1/6$ and $\Delta t=1/24$. At separation 12 the centerline alone predicted −0.01995 and +0.02054. At 0° corotation symmetry eliminates the normal gradient and the local spring term exceeds kinetic energy in the weak tails. At 180° both central displacement and velocity vanish, leaving only the positive normal gradient term.

At counterrotation and separation 12 the initial measurements were −0.05533 at 0° and +0.05586 at 180°. This relation soon changes as phases rotate oppositely. The grid lacks continuous translation symmetry. Total momentum drift recorded in `p_x_change` reached about 0.022 even in short scans, limiting interpretation of tiny differences and long-term absolute motion.

### Where did the remaining rotation come from?

Internal rotation symmetry survives discretization. With half-step position $\mathbf q^*=\mathbf q+\mathbf p\,\Delta t/2$, read the flux of internal angular momentum between neighbors $i,j$.

$$
J_{i\to j}=\frac{b^2}{h}(y_i^*x_j^*-x_i^*y_j^*).
$$

The local spring force parallels displacement and cannot change internal spin. Include half the central column on the right, average fluxes on either side of the center, multiply by $h\Delta t$ and add inflow at the periodic boundary. Over all 188 short runs the discrepancy from $\Delta Q_R$ stayed below $10^{-12}$. For two strikes, $d=12$ and +90°, independent superposition gave $\Delta Q_R$ of +1.3279 while the shared field gave −1.2375. For prepared singles the figures were −0.0000017 and −0.7955. Even at apparently identical separations we can measure which way spin moved.

<a id="bond"></a>
## 5. Try to break a pair that looked bound

### Leave it alone

The [seven two-strike cases](../records/pair_birth.csv) evolved freely with $d=10$ and span 128 through time 224. At 0° corotation they converged on the center until the peaks became inseparable. At 180° corotation $L_\ell$ opened to 50.39. Even counterrotation at 0° eventually opened to 19.85. In one pair at 180° counterrotation **the sign of $Q_R$ on the right changed 6 times**.

We read every 0.5 and took one time of maximum $|Q_R|$ per interval of constant sign of $Q_R$. We mark the first and last intervals `censored=true` because the observation window may have truncated them. The next 5 rows are all intervals with both bounding reversals observed.

| Time | $Q_R$ | $L_\ell$ | Separation of two spin peaks on the central axis |
|---:|---:|---:|---:|
| 66.5 | +12.19 | 9.22 | 8.51 |
| 107 | −12.15 | 6.18 | 5.30 |
| 147.5 | +10.41 | 6.54 | 6.40 |
| 176 | −10.31 | 6.39 | 5.87 |
| 207.5 | +8.87 | 5.92 | 5.67 |

By time 66.5 net spin crossing the center was +28.44553 and net transfer through the periodic boundary +0.000015. At time 107, $L_\ell$ remained within 6.17–6.19 [with half steps, finer spacing or span 240](../records/pair_refine.csv). But from time 96 on, reading irrespective of spin strength gave 4.75–9.52 even among saved samples. At weak $\ell$ the centroid denominator also shrinks.

### Counting signs alone favors the linear field

We sampled [controls following the same two strikes to the end](../records/pair_control.csv) every 4 from time 0 through 224 at span 128. Even as radiation leaves, we keep the same region and use spin $Q_{R,10}$ integrated over the right half-disk of radius 10. For threshold $q_*$, count one change on going from at least $+q_*$ to at most $-q_*$ or vice versa.

| Local spring and evolution | Sign changes | Across ±0.1 | Across ±1 | Disk energy fraction at time 224 |
|---|---:|---:|---:|---:|
| Nonlinear, shared field | 6 | 6 | 6 | 74.54% |
| Nonlinear, independent then superposed | 0 | 0 | 0 | 91.15% |
| Linear, shared field | 9 | 0 | 0 | 1.84% |
| Linear, independent then superposed | 9 | 0 | 0 | 1.84% |

At time 64 in the nonlinear shared field $Q_{R,10}=+11.921$, against −15.222 in independent superposition. The largest positive reading in the linear field was +0.02863. Relative differences between the two linear fields stayed below $1.23\times10^{-14}$ throughout. We can distinguish small sign changes from phase overlap and repeated exchange of strong rotation.

The two singles in the [reference superposition](../../research/aether-optics/examples/pair/control.rs) share no history. The table reports disk energy as a fraction of the total combined field at each time. Adding nonlinear singles afterwards gives no conservation law for their combined energy. Even with the same two strikes, the spring changes the response to the first strike. At time 0, $Q_{R,10}$ was −16.254 for nonlinear springs and −13.899 for linear ones.

### Vary preparation and symmetry

- [Superpose prepared singles at different separations](../records/pair_spacing.csv). At 0° counterrotation and $d=4,5,6,7$, the readings of $L_\ell$ at intervals with both ends observed from time 96 on clustered at 5.72–6.58. At $d=8$ the range was 5.12–9.25. At 9 and 10 they separated widely. At 12 they approached then opened. At 14 change was slow. Strong initial tail overlap at short range prevents identifying this with capture of two independent bodies.
- [Break symmetry in preparation](../records/pair_stability.csv). Taking the two-strike case at 180° counterrotation as reference, we separately changed left and right strengths to $(1\mp a)/\sqrt{1+a^2}$ for $a=-0.01,0.01,0.05,0.10$, phases to 160°, 175°, 185° or 200°, and axis tilts to 22.5° or 45°. We evolved the full grid and tracked the $\ell^2$ centroids of the positive and negative $\ell$ populations without assigning sides. Every 2 time units project the positive centroid minus the negative centroid onto the initial axis. Count an exchange when both integrated magnitudes exceed 4 and the projection crosses the opposite ±2 threshold. Skip the first sign. All 11 cases including the reference gave 5–6 exchanges by time 224. Long-term stability under asymmetric disturbances remains open.

### Push once and compare the subsequent distance

In [the perturbation test](../records/pair_press.csv) at time 108 let $\xi$ be the outward local coordinate from each spin peak **visible at that instant**. Add the following once.

$$
\delta\mathbf p=J\,\xi\,\exp[-(\xi^2+Y^2)/(2\cdot 2.6^2)]\,\mathbf q
$$

At the instant of application each $\ell$ is unchanged. We chose $J$ by measuring the unit-amplitude response in a copy of the same field to match $\Delta P_{\rm rel}$. We supplied no target spacing and made no further intervention. A distant pair of singles at $d=16$ received the same momentum for comparison.

| $\Delta P_{\rm rel}$ | Alternating pair, time 112 | Time 148 | Time 224 | Distant pair, time 112 | Time 148 | Time 224 |
|---:|---:|---:|---:|---:|---:|---:|
| −0.15 | 7.252 | 6.627 | 6.887 | 15.880 | 15.163 | 13.639 |
| 0 | 7.366 | 6.634 | 7.277 | 15.992 | 15.993 | 16.024 |
| +0.15 | 7.483 | 6.622 | 8.481 | 16.103 | 16.821 | 18.430 |

All readings are $L_\ell$. The spread in the alternating pair first shrank from 0.231 to 0.012 and opened again by time 224. Aligning on the next peak of $|Q_R|$ gave 6.48, 6.54 and 6.54. This temporary recovery alone determines neither a spring constant nor a static equilibrium length. The work supplied also differed, at −0.215 and +0.397 for ±0.15 on the alternating pair. The CSV includes stronger ±0.45 perturbations.

<a id="life"></a>
## 6. Measure the lifetime of an apparent bond

### Move the periodic boundary away

The [long calculation](../../research/aether-optics/examples/pair/horizon.rs) covers only the two strikes at $d=10$ and 180° counterrotation. Under reflection of $X$ the component $x$ is odd and $y$ even. Under reflection of $Y$ both are even, so we store only the first quadrant. There is no averaging over annuli about the origin. From two consecutive half-step displacements $u_-,u_+$ we reconstruct simultaneous $\mathbf q=(u_++u_-)/2$ and $\mathbf p=(u_+-u_-)/\Delta t$. A test compares displacement and velocity at every point and integrated energy with the full grid even after wraparound. This long calculation excludes symmetry-breaking motion.

To reduce the influence of outgoing radiation we restrict $Q_{R,10}$ and $L_{\ell,10}$ to the disk of radius 10 about the origin. As above take the sample of maximum $|Q_{R,10}|$ between consecutive reversals. Each interval covers about half a period. We omit the first and last intervals.

| Peak time range | Intervals | Mean $\lvert Q_{R,10}\rvert$ | Mean $L_{\ell,10}$ | Standard deviation of length |
|---|---:|---:|---:|---:|
| 96 to below 224 | 4 | 10.481 | 6.240 | 0.236 |
| 224 to below 320 | 3 | 8.678 | 6.185 | 0.276 |
| 320 to below 640 | 13 | 6.884 | 5.663 | 0.196 |
| 640 to below 1024 | 18 | 4.682 | 5.162 | 0.168 |
| 1024 to below 2048 | 54 | 2.774 | 4.814 | 0.144 |
| 2048 to below 4096 | 110 | 1.714 | 4.655 | 0.206 |

[The span 256 record](../records/pair_horizon.csv) contains 203 intervals including one before time 96. The standard deviation reports population spread among intervals. Disk energy divided by initial total energy was 74.19% at time 224, 52.06% at 1024 and 39.34% at 4096. The largest relative change in total energy was about 0.184%. Energy moves outward while the total stays nearly constant.

| Span | $h$ | $\Delta t$ | Mean $L_{\ell,10}$ from 640 to below 1024 | Disk energy fraction at time 1024 |
|---:|---:|---:|---:|---:|
| 256 | 1/2 | 1/8 | 5.162 | 52.06% |
| 256 | 1/2 | 1/16 | 5.164 | 51.99% |
| 512 | 1/2 | 1/8 | 5.158 | 51.74% |
| 1152 | 1/2 | 1/8 | 5.179 | 51.74% |

From time 96 to below 224 the means were 6.263 at span 736 and $h=1/3$ and 6.270 at span 384 and $h=1/4$. Within the comparisons made, larger boxes also showed early passage near 6 and later departure.

### Absorb outgoing motion

In [a separate long test](../../research/aether-optics/examples/pair/horizon/rim.rs) we applied drag proportional to velocity only near the edges of a periodic box of span $W$. For radius $r$,

$$
\gamma(r)=\left[\mathrm{clamp}\left(\frac{r-(W/2-24)}{24},0,1\right)\right]^2.
$$

At $W=128$ drag vanishes through radius 40. Writing $a=\gamma\Delta t/2$ gives the half-step displacement update $(1+a)u_{\rm next}=2u_+-(1-a)u_-+\Delta t^2 F(u_+)$. Here $F$ is the acceleration in Section 2. We accumulate work removed `work_out` by summing $\gamma\left|(u_{\rm next}-u_-)/(2\Delta t)\right|^2h^2\Delta t$ over sites. This boundary treatment is specific to this test and allows some reflection.

In [the boundary comparison](../records/pair_rim.csv) we recorded time 0 separately, then summarized windows of width 128 open at the previous record and closed at the current one.

- Read spin in the right half-disk every 0.5. Count each passage from at least $+1$ to at most $-1$ or the reverse. Retain the preceding sign across windows. `peak_q_r10` gives the maximum absolute reading in the window. If it falls short of 1, leave `peak_length_r10` blank. `max_spin_r10` is the largest single-site $|\ell|$.
- Every 8 time units we integrated disk energy by column and divided the central value by the highest. `min_valley_r10` is the window minimum and `split_samples` the count of samples below 0.5. This is independent of the $s^2$ criterion in Section 3. `energy`, `energy_r10` and `work_out` give values at the window end.

| Span and boundary | $h$ | $\Delta t$ | End time | Exchanges | End of last window with exchange | End of last window with local $\lvert\ell\rvert\ge0.1$ in the disk |
|---|---:|---:|---:|---:|---:|---:|
| 128, absorbing | 1/2 | 1/8 | 65536 | 388 | 7680 | 2816 |
| 128, periodic only | 1/2 | 1/8 | 32768 | 220 | 5376 | 5376 |
| 192, absorbing | 1/2 | 1/8 | 32768 | 398 | 8064 | 2816 |
| 128, absorbing | 1/2 | 1/16 | 32768 | 384 | 7680 | 2816 |
| 128, absorbing | 1/3 | 1/12 | 65536 | 425 | 8320 | 2816 |
| 128, absorbing | 1/4 | 1/16 | 32768 | 439 | 8704 | 2944 |

None of the six conditions showed a deep energy valley in any sample after time 128. Even while oppositely rotating regions persisted, the energy distribution ceased to resolve two independent concentrations. Integrated spin kept alternating even when local spin fell below the sensitivity of the next section’s ruler. Times in the table depend on sensitivity and sampling interval.

At span 128 with absorbing edges and $h=1/2$ at time 32768 the disk energy fraction was 25.63% with the standard step and 31.30% with half steps. At $h=1/3$ and $1/4$ it was 38.19% and 38.81%. **Grid choice shifts the time of rapid late decay.** In two conditions extended to time 65536, 15.52% and 15.84% remained in the disk. For total grid energy plus work removed at the edges the maximum relative error stayed within 0.923% in the standard case and 0.160% through 32768 with half steps.

<a id="beats"></a>
### What sets the frequency of spin exchange?

In [the oscillation measurements](../../research/aether-optics/examples/pair/horizon/modes.rs) we read three signals independently at span 128 with absorbing edges. We measured antisymmetric $x$ off the node at $(X,Y)=(2,0)$, symmetric $y$ at the center $(0,0)$ and spin $Q_{R,10}$ over the right half-disk. The two fixed probes belong to the experimenter and are unavailable to the next section’s ruler.

Approximate the two local oscillations by $x=A\cos\alpha$ and $y=B\cos\delta$. With phase rates $\omega_x,\omega_y$ and neglecting amplitude variation,

$$
\ell\simeq\frac{AB}{2}\bigl[(\omega_x+\omega_y)\sin(\alpha-\delta)
+(\omega_x-\omega_y)\sin(\alpha+\delta)\bigr].
$$

When the frequencies are close the slower oscillation governed by their phase difference is stronger. If this persists under spatial integration, the frequency $f_Q$ of one full spin cycle should approach $|f_x-f_y|$. A single switch on one side from positive to negative covers half a cycle.

Over [all 384 windows](../records/pair_modes.csv) we interpolated negative-to-nonnegative crossings linearly between samples 0.5 apart. Frequencies follow from the first and last crossing times and count in a window of width 512. Fewer than 2 crossings leave a blank. Time 0 enters only the first difference. Each window includes its right edge. `odd_fraction_r10` gives $\sum x^2/\sum(x^2+y^2)$ over that window and disk, a squared displacement fraction distinct from energy fraction.

| Window under standard conditions | $f_x$ | $f_y$ | Absolute frequency difference | $f_Q$ | Odd squared fraction |
|---|---:|---:|---:|---:|---:|
| 0～512 | 0.140805 | 0.124668 | 0.016138 | 0.016844 | 28.20% |
| 512～1024 | 0.149787 | 0.127130 | 0.022657 | 0.022635 | 12.36% |
| 1536～2048 | 0.156313 | 0.129766 | 0.026546 | 0.026574 | 4.65% |
| 3584～4096 | 0.158083 | 0.130753 | 0.027330 | 0.027348 | 2.19% |
| 6656～7168 | 0.158516 | 0.131080 | 0.027436 | 0.027454 | 1.32% |

Set aside the initial formation window and include windows in which $|Q_{R,10}|$ reached at least 1. The absolute discrepancy between the frequency difference and $f_Q$ averaged 0.0000406 in 14 standard windows, 0.0000970 in 14 half-step windows and 0.0000748 in 16 windows at $h=1/3$. Across all 44 the maximum stayed below 0.000156. **Beats between two oscillations could account for spin exchange.** This agreement alone determines neither the identity of two objects nor the number of normal modes.

Reducing the exchange threshold from 1 to 0.5 and 0.1 increased detected counts through time 65536 from 388 to 1460 and 1739 in the standard case. From time 512 onward none of the three conditions gave a central column below half height even with valley checks every 0.5.

In the last window of width 512 all three conditions gave $\sum x^2/\sum(x^2+y^2)$ below $2\times10^{-10}$ and central $y$ RMS 0.495–0.510. After the antisymmetric component became tiny the center kept oscillating almost along one axis. The CSV retains weak zero crossings, which we exclude from readable clocks.

<a id="ruler"></a>
## 7. Read spacing from the two end oscillations alone

Previously [the experimenter placed marks inside one concentration](MATTER.md#instrument). Here measurement starts at two sites of strong rotation with no length argument. The experimenter chooses which end acts as a clock, what motion to track, detection limits and emission rules.

### Emit light each time the right clock completes a turn

We measured the ends each step using [two tracking methods](../../research/aether-optics/examples/pair/gauge.rs).

1. `peak` selects on each side of $Y=0$ the highest $|\ell|$ strictly above both neighbors and uses the vertex of the parabola through those three points.
2. `flow` starts the same way and then follows the internal angular momentum flow $J_X/\ell$ with a predictor and corrector. Check both sign and strength at the predicted point as well.

Track while the ends rotate oppositely with local $|\ell|$ of at least 0.1 at both. At the right end [the previous clock](../../research/aether-optics/src/matter/clock.rs) accumulates phase of $(x,\pm y)$ with sign chosen for the rotation direction. Terminate when rotation reverses, a mark disappears, a jump reaches or exceeds light speed, the clock stops or it advances at least a quarter turn in one step. Rediscovery restarts the clock at zero without recovering a lost trip.

First send an ideal ray from the right, reflect immediately at the left mark and read elapsed turns of the right clock. We intersect trajectories at light speed 1. [The record of all windows](../records/pair_gauge.csv) distinguishes `short` for windows too short for one turn, `lost` for lost ends and `cutoff` for returns still pending at termination. Missing returns have no assigned distance.

| Trials through time 224 | Tracking | Emissions | Round trips | Interrupted | Pending at end | Elapsed turns at return |
|---|---|---:|---:|---:|---:|---|
| Two strikes, 180° counterrotation | Peak | 13 | 3 | 10 | 0 | 1.498, 1.792, 1.685 |
| Same field | Flow | 22 | 5 | 17 | 0 | 1.892～3.698 |
| Prepared singles, $d=6$ | Peak | 18 | 4 | 12 | 2 | 1.658～1.799 |
| Prepared singles, $d=10$ | Flow | 27 | 13 | 2 | 12 | 2.139～12.431 |
| Prepared singles, $d=16$ | Peak | 28 | 24 | 0 | 4 | 4.134～4.139 |

For two strikes with peak tracking a threshold of 0.05 gave 3 round trips in 13 tries and 0.2 gave 0 in 11. At $h=1/3$ and $\Delta t=1/12$ we saw 2 in 14. Halving the time step alone gave 1 in 10. **The count of successful readings itself depends on resolution.** Flow tracking gave 5 in 22 at standard settings, 6 in 22 with finer spacing and 5 in 22 with half steps.

### Can we also read it with an emitted transverse wave?

In [the transverse wave test](../../research/aether-optics/examples/pair/gauge/wave.rs) at the emission time above we tilted the right internal oscillation out of plane. At distance $r$ from the center add $\delta p_z=\epsilon s\max(0,1-r^2/1.25^2)^2$. When $|\dot w|$ at the left first reaches $\epsilon\theta$, excite the left end in the same way. Read the clock advance until the same criterion holds at the right. Detection uses neither wave speed nor expected arrival time.

As in [the earlier transverse wave experiment](../../research/aether-optics/examples/matter/waves.rs) we solve field equations including emission backreaction on each leg. Clock and mark trajectories share the unilluminated history and the reply starts as a fresh wave in the dark reference field at that time. This small-signal experiment separates the two waves and supplies emission work externally. The formation of a passive mirror or autonomous reply by an illuminated clock in a single closed system remains open.

| $\epsilon=0.01$, optical coupling 0.2 | $\theta$ | Emissions | Detected at left | Returned to right | Round-trip turns |
|---|---:|---:|---:|---:|---|
| Two strikes, peak | 0.00125 | 13 | 8 | 4 | 1.042～1.315 |
| Two strikes, peak | 0.0025 | 13 | 8 | 3 | 1.484, 1.181, 1.067 |
| Two strikes, peak | 0.005 | 13 | 7 | 3 | 1.494, 1.744, 1.092 |
| Two strikes, flow | 0.0025 | 22 | 14 | 7 | 1.261～3.548 |
| $d=16$, peak, through time 56 | 0.0025 | 7 | 5 | 3 | 3.887～3.888 |

In [all recorded emissions](../records/pair_wave.csv) at $\theta=0.0025$, reducing $\epsilon$ to 1/10 preserved return outcomes with readings differing by less than $1.75\times10^{-6}$ turns. With optical coupling zero in the two-strike control and $\theta=0.00125$, neither method saw a left-end detection in 35 total emissions. Finite aperture, phase, lattice dispersion and detection threshold can give earlier detection than a point ray. We report local turns elapsed on the round trip without converting them to a direct length measurement.

**The easiest pair to read was the one placed far apart.** Its spacing changes under a push and fails to return in Section 5. In the pair that temporarily converges on a spacing, spin transfer interrupts the endpoints and clock. We found recurrent internal motion. A ruler choosing its own dimensions and reading the same length after disturbance remains unconfirmed.

<a id="replay"></a>
## 8. Reproduction

### Reduce the saved records

From the repository root build [the reducer](../../research/aether-optics/examples/pair_read.rs) alone. It reads one kind of CSV at a time from standard input. There is no extra library or need to rerun the numerical experiment.

```sh
out=$(mktemp -d)
rustc --edition=2021 -Funsafe_code -Dwarnings \
  research/aether-optics/examples/pair_read.rs -o "$out/pair_read"
"$out/pair_read" < docs/records/pair_control.csv
"$out/pair_read" < docs/records/pair_horizon.csv
"$out/pair_read" < docs/records/pair_rim.csv
"$out/pair_read" < docs/records/pair_modes.csv
"$out/pair_read" < docs/records/pair_stability.csv
"$out/pair_read" < docs/records/pair_gauge.csv
"$out/pair_read" < docs/records/pair_wave.csv
```

### Evolve the grid

```sh
out=$(mktemp -d)
rustc --edition=2021 -Funsafe_code -Dwarnings -Copt-level=3 -Ccodegen-units=1 \
  research/aether-optics/examples/kelvin_patch.rs -o "$out/kelvin_patch"
rustc --edition=2021 -Funsafe_code -Dwarnings -Copt-level=3 -Ccodegen-units=1 \
  --crate-name aether_optics --crate-type lib research/aether-optics/src/lib.rs \
  -o "$out/libaether_optics.rlib"
rustc --edition=2021 -Funsafe_code -Dwarnings -Copt-level=3 -Ccodegen-units=1 \
  --extern aether_optics="$out/libaether_optics.rlib" \
  research/aether-optics/examples/matter_lab.rs -o "$out/matter_lab"
"$out/kelvin_patch" pair > "$out/kelvin_pair.csv"
"$out/matter_lab" pair contact > "$out/pair_contact.csv"
```

Select arguments at [the experiment entry point](../../research/aether-optics/examples/pair/mod.rs). `cells_per_unit` is $1/h$ and `steps_per_unit` is $1/\Delta t$. The first row lists column names. Blanks represent unmeasured, undetectable or inapplicable values.

| Arguments after `matter_lab pair` | Observations |
|---|---|
| `contact`, `prepared` | Separation, full-field difference, spin flux and balance for [two strikes](../records/pair_contact.csv) and [superposed singles](../records/pair_prepared.csv) |
| `control` | [Linear, nonlinear and independent evolution through time 224 after the same two strikes](../records/pair_control.csv) |
| `stress` | [Initial stress components and measured response](../records/pair_stress.csv) |
| `birth`, `spacing` | [Free evolution](../records/pair_birth.csv) and [initial separation dependence](../records/pair_spacing.csv) |
| `press`, `refine` | [History after a momentum impulse](../records/pair_press.csv) and [spacing, step and span controls](../records/pair_refine.csv) |
| `stability` | [Initial asymmetry and axis angle](../records/pair_stability.csv) |
| `gauge`, `wave` | [All ideal-ray windows](../records/pair_gauge.csv) and [all transverse wave trials](../records/pair_wave.csv) |
| `horizon check` | [Periodic box check](../records/pair_horizon.csv) to time 224 at span 128 |
| `rim check` | [Absorbing boundary check](../records/pair_rim.csv) to time 1024 |
| `modes check` | [Two oscillations and exchange check](../records/pair_modes.csv) to time 2048 |

Append `all` to `birth`, `spacing`, `press` or `refine` for [history](../../research/aether-optics/examples/pair/history.rs) every 0.5. The default prints balances every 4 plus the start and extremum of each sign interval. Each `press` history starts at time 108. `pulse_time` is the start time. Rows with zero `target_dp_rel` have no intervention. `horizon` reports balances every 8. Early termination can change `censored` and the position of the extremum in the last interval.

### Long calculations and scope of verification

Only explicit selection of an individual argument below starts a long calculation. Use a compute environment for reproduction. Retain only the first header when joining like CSVs.

| Series | Arguments replacing `check` | Respective end times |
|---|---|---|
| `horizon` | `small`, `medium`, `half-step`, `large`, `wide`, `fine`, `finer` | 4096, 4096, 1024, 2048, 1024, 672, 320 |
| `rim` | `small`, `periodic`, `larger`, `half-step`, `fine`, `finer` | 65536, 32768, 32768, 32768, 65536, 32768 |
| `modes` | `small`, `half-step`, `fine` | 65536 throughout |

Append an end time after the case name for a shorter run with the same initial data and box. Use positive multiples of 8 for `horizon`, 128 for `rim` and 512 for `modes`. The upper limits are the times above.

```sh
"$out/matter_lab" pair horizon wide 64
"$out/matter_lab" pair rim finer 256
"$out/matter_lab" pair modes fine 1024
```

The Rust experiments use only the standard library. Rust generated the short tables. The three long series ran on a private Kaggle CPU instance without a Rust compiler. A temporary independent C++17 implementation used the same combined initial data and difference equations. We extracted `horizon` from samples every 0.5 using the rules above. The Rust implementation in this repository can run the same experiment from the start.

We compared CSV numbers from both implementations early in all 16 conditions. For `horizon` the 6 columns every 8 through time 64 gave 378 comparisons and a maximum difference of $10^{-8}$. For `rim` all 180 values through time 256 and for `modes` all 102 through time 1024 agreed to printed precision. At span 128 and standard step we extended the comparison through the end of `check` with the same precision. We did not duplicate every long-run time point in Rust. Platform and grid can affect rounding, counts near thresholds and phase at distant times.

```sh
cargo test --locked --offline -j 1 -p aether-optics \
  --test matter --test observer --example kelvin_patch --example matter_lab \
  --example matter_read --example pair_read -- --test-threads 1
```

Tests cover [lattice initialization and conservation](../../research/aether-optics/tests/matter.rs), linear superposition, spin balance across the center and periodic boundary, initial stress, single-body stability, two reversals on the full grid, work at the rim, measurement interruption and zero optical coupling.
