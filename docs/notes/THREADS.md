# What remains in the ether after the rings disappear?

**At time 0 two rings were linked. At time 8 we could read one. At time 10 we could read none.** At that same time 10 the integral of the squared current carrying internal rotation still held about 43% of its initial value. Reversing the motion at every point brought the linked pair back. We let the calculation run further to see what light could read.

[The preceding experiment](PAIRS.md) asked whether two peaks could serve as the ends of a ruler. Here we exchange the instrument and the object of measurement. Peaks and rings that look like matter help us ask **what the ether transports, what it preserves and what it gives to light**.

Three experiments are worth following closely.

- [Start without placing a ring](#radial). No nontrivial real linear combination of the initial displacement and velocity has a zero. With a spatially uneven initial velocity, internal rotation first passed to neighboring sites. Only later did a ring appear.
- [Give the same displacement two futures](#light). At time 10 we matched displacement, energy, spin and current at every point and changed only the direction of expansion or contraction. A later optical waveform differed by about 11% at the center.
- [Send only light at first](#flash). Two waves canceled at one point in a uniformly rotating field. Even though the optical displacement and velocity there were always zero, internal spin changed. The difference in [a later pulse](#readback) was about 0.00279% at 145³.

The sequel, [An observer on the dark plane](EYE.md), builds a clock and ruler from motion of this same three-dimensional ether. We compare histories while the first light vanishes at three receivers, then send light from a different direction to see what the central observer can read alone.

[Sources](#sources) · [Ideal fluid](#fluid) · [Optical medium](#medium) · [Reading rings](#read) · [Prepared rings](#knots) · [Starting without rings](#birth) · [Reconnection](#event) · [Disappearance](#absence) · [Including velocity](#mixture) · [A stricter start](#radial) · [Field memory](#echo) · [Aperture](#aperture) · [Light](#light) · [Changing the field with light alone](#flash) · [Later light](#readback) · [Reproduction](#replay)

<a id="sources"></a>
## 1. Did we put the chicken and the egg in the initial conditions?

[Thomson’s 1867 lecture On Vortex Atoms](https://zapatopi.net/kelvin/papers/on_vortex_atoms.html) considers how a knot in a closed vortex centerline or a link between two such lines could survive deformation. [Sections 1 and 59–60 of On Vortex Motion](https://empslocal.ex.ac.uk/people/staff/gv219/classics.d/Kelvin1869.pdf) treat circulation along a closed curve moving with the fluid. We test this in a smooth, incompressible ideal fluid of constant density with no external force.

[At the opening of his lecture](https://zapatopi.net/kelvin/papers/on_vortex_atoms.html) Thomson attributes permanence to a vortex once formed and leaves its creation and destruction to a creative power. Here lies the difficulty with the starting point. Under the conditions above, a smooth ideal fluid with zero initial vorticity remains irrotational. Preserving rings we supplied already linked would leave the origin of the first ring unexplained. We therefore use **two different equations of motion** in the following experiments.

| Experiment | Given initially | Evolved | Read afterwards |
|---|---|---|---|
| [Classical control](../../research/aether-optics/examples/ether3/classic.rs) | Fluid of density 1 and a specified vorticity distribution | Divergence-free 3D velocity field. Reference markers passively follow the flow | Fluid energy and helicity, circulation and linking of marker curves |
| [Light-bearing ether](../../research/aether-optics/src/matter/volume.rs) | Uniform inertia and springs, internal and optical degrees of freedom at each site | Displacement and velocity at every site | Spin current, lines of undefined phase and light that actually arrives |

The second extends [our earlier physical hypothesis](MATTER.md#sources). Lines where the phase of an internal oscillation becomes undefined let us study both creation and disappearance without imposing the conservation law for fluid vortex filaments. We measure the phase of the ether’s internal displacement separately from the phase of light it carries. The two models run in separate worlds.

We draw on the following modern observational and numerical methods.

- [Moffatt, 1969](https://doi.org/10.1017/S0022112069000991) related vortex-line linking to velocity-field helicity. [The experiments and simulations of Scheeler et al.](https://pmc.ncbi.nlm.nih.gov/articles/PMC4217404/) illustrate the need to separate centerline linking, writhe and twist inside a tube. A single helicity cannot identify a knot type.
- [Berry and Dennis, 2007](https://doi.org/10.1088/1751-8113/40/1/004) studied local conditions for birth, death and reconnection of lines of zeros in complex waves. We used [experiments creating optical knots](https://doi.org/10.1038/nphys1504) and [equations 20–22 of a stereographic construction](https://advanced.onlinelibrary.wiley.com/doi/full/10.1002/apxr.202400083) to inform our initial data. The apparatus and propagation equations of these optics experiments fall outside our model.

<a id="fluid"></a>
## 2. Shape is specified only at the initial instant

In [the fluid calculation](../../research/aether-optics/examples/ether3/classic.rs) we advance velocity $\mathbf v$ and vorticity $\boldsymbol\omega$ in a periodic cube as follows. $P$ projects out the gradient component. The spatial mean of the velocity is zero.

$$
\boldsymbol\omega=\nabla\times\mathbf v,\qquad
\partial_t\mathbf v=P(\mathbf v\times\boldsymbol\omega)+\nu\Delta\mathbf v,\qquad
H_v=\int\mathbf v\cdot\boldsymbol\omega\,d^3X .
$$

Let $d$ be the distance from a circle of radius $R$ and $a=0.45R$ the tube radius. The initial vorticity is the unit tangent to the circle multiplied by $3[1-(d/a)^2]_+^2/(\pi a^2)$. The continuum flux of vorticity through a cross section is $\Gamma=1$. We initialize velocity at each wave number from $i\mathbf k\times\widehat{\boldsymbol\omega}/|\mathbf k|^2$. Projection and truncation introduce errors on the grid.

We place [two rings of the same shape](../../research/aether-optics/examples/ether3/math.rs) either coaxially or linked once with centers at $\pm R/2$ on the $X$ axis and respective normals $+Z,+Y$. A control reverses the second normal in the linked case. Initial center separation and minimum distance are both $R$ for each pair. For two untwisted planar circular tubes the initial mutual contribution is $H_v=2\,\mathrm{Lk}\,\Gamma_1\Gamma_2$. We use this expression only to check measurements.

| [Initial helicity](../records/ether3_initial.csv) | One ring | Coaxial pair | Link $+1$ | Link $-1$ |
|---|---:|---:|---:|---:|
| 32³ | 0 | 0 | 1.989682 | −1.989682 |
| 64³ | 0 | 0 | 2.001846 | −2.001846 |
| 128³ | 0 | 0 | 1.999976 | −1.999976 |

We advect 128 markers on each circle by cubic interpolation of velocity. A test verifies identical flow with the markers absent. Initially the circulation $\oint\mathbf v\cdot d\mathbf l$ along a centerline picks up mainly the flux of the **other tube** passing through it. A small loop around the tube itself measures something different.

| [Link $+1$, inviscid](../records/ether3_fluid.csv) | Steps per unit time | Initial circulation | Final circulation | Final center separation | Final perimeter |
|---|---:|---:|---:|---:|---:|
| 32³ | 32 | 1.014070 | 1.070710 | 1.030894 | 6.666199 |
| 64³ | 32 | 1.000476 | 0.994418 | 1.020983 | 7.056001 |
| 128³ | 64 | 0.999628 | 0.999792 | 1.020583 | 7.022757 |

The endpoint is $\tau=t\Gamma/R^2=2$, with $R=1$ and period $6R$. Our [in-house FFT](../../research/aether-optics/examples/ether3/classic/fourier.rs) retains integer modes $|m|<N/3$ on each axis. We advance time by fourth-order Runge–Kutta. The inviscid discretization favors energy and helicity conservation, so we report those errors separately from marker errors. Halving the time step at 64³ changed final $H_v$ from 2.001846431 to 2.001846409 and circulation from 0.99441752 to 0.99441765. Spatial interpolation and a finite number of segments also affect the markers.

- With $\nu=0.04$ at 64³, marker linking stayed at $+1$ to the end while fluid $H_v$ fell from 2.001846 to 1.209710. Tracking markers alone would miss the difference.
- Doubling $R$ and the box together changed the separation from 1.020983 to 2.041966 at the same $\tau$. This checks similarity at fixed circulation. The integer linking number alone sets no unique ruler.
- Keeping 64³ and changing the period to $8R$ gave a final separation of 1.027692. Grid spacing also changes in this test. The result belongs to a finite domain.

Claims about the ideal fluid hold only while a smooth solution exists. The numerical check covers a finite time. The table cannot establish that passive marker curves stayed on exact vortex lines or that a three-dimensional solution stays smooth forever.

<a id="medium"></a>
## 3. The same springs in three directions

[`matter::Volume`](../../research/aether-optics/src/matter/volume.rs) and the earlier [`matter::Lattice`](../../research/aether-optics/src/matter.rs) share one time stepper. Physical coordinates are $(X,Y,Z)$. Each site carries internal displacement $\mathbf q=(x,y,z)$ and velocity $\mathbf p$, optical displacement $w$ and velocity $\dot w$. Physical $Z$ and internal $z$ can vary independently. Light is **one scalar wave** propagating in three dimensions. A two-polarization electromagnetic field and the full vector equations of [MacCullagh’s rotational elasticity](MATTER.md#sources) remain open extensions.

Write $s=|\mathbf q|^2$ and $u=w-gz(x^2+y^2)$. $D$ is a one-sided difference along each positive grid direction divided by spacing $h$. Counting each spring once across periodic boundaries gives

$$
E=\frac{h^3}{2}\sum_i\left[
 |\mathbf p_i|^2 + s_i\{1+\beta s_i(s_i-2)\}
 + b^2(|D\mathbf q_i|^2+\chi|Ds_i|^2)
 +\dot w_i^2+c^2|Du_i|^2\right].
$$

The force is the negative gradient of this energy. At all sites $b=c=1$ and $\chi=0$, usually with $\beta=0.5,\ g=0.2$. We advance displacement by half a step, accelerate simultaneously from six neighbors, then advance displacement by another half step. For data uniform along $Z$ we checked that [each layer matches the two-dimensional implementation](../../research/aether-optics/tests/volume.rs). Until a wave is applied, $z=w=\dot z=\dot w=0$.

Write the in-plane displacement as $\phi=x+i y$, angular momentum density as $\ell=x p_y-y p_x$ and total spin as $Q=h^3\sum\ell$. The current per unit area toward neighbor $j$ is

$$
J_{i\rightarrow j}=\frac{b^2}{h}(y_i x_j-x_i y_j).
$$

With the three current components returned by [`Volume::spin_fluxes`](../../research/aether-optics/src/matter/volume.rs), the change in $\ell$ at each site in one step equals the half-step inflow less outflow times $\Delta t/h$. The local potential, coupling to light and $\chi$ force act radially in the internal $x,y$ plane and drop out of this balance.

### Rest and uniform rotation

- In `rest` all quantities vanish. Nothing initiates motion. Phase is undefined everywhere, so we leave the ring count blank.
- In `uniform` we set $\phi=1,\ \dot\phi=i\Omega,\ \Omega=\sqrt{1-\beta}$. In continuous time $\phi=\exp(i\Omega t)$ and the phase can be read everywhere. Initially there are 0 rings. The ring experiments below start from this energetic background.

Uniform rotation supplies a large background. Dividing the error by total energy alone understates the change. We also record the following difference in the dark at $\chi=0$.

$$
E-\Omega Q=\frac{h^3}{2}\sum_i\left[
 |\dot\phi_i-i\Omega\phi_i|^2+\beta|\phi_i|^2(|\phi_i|^2-1)^2+b^2|D\phi_i|^2
\right].
$$

`excess` denotes this difference. It has no fixed proportionality to ring count. The `energy`, `spin` and `excess` columns give separate checks on conservation errors in the integrator.

<a id="read"></a>
## 4. No registry of rings

Once [initialization](../../research/aether-optics/examples/ether3/medium.rs) ends, the equations receive no ring radii or counts. We locate $\phi=0$ only at observation. Where the two gradients are independent the intersection of surfaces $x=0$ and $y=0$ has direction $\nabla x\times\nabla y$.

1. [Divide each cube into six tetrahedra](../../research/aether-optics/examples/ether3/curve.rs). The complex displacements at the vertices of each triangle give the barycentric coordinates of the origin and hence the piercing point. The three vertex indices of the face shared by adjacent tetrahedra connect the segments. Proximity alone never joins them.
2. At a periodic boundary we unwrap the curve and measure the offset after one circuit. We count curves winding around a periodic direction in `wrapping` and leave the ordinary linking number blank. Other ambiguities such as a bounding box wider than the period or a zero on a grid edge also leave the result unresolved.
3. [Five oblique projections](../../research/aether-optics/examples/ether3/diagram.rs) give overcrossings, undercrossings and signs for each pair. Half the sum of the crossing signs between components gives linking number $\mathrm{Lk}$. See [the sign and linking conventions](https://web.math.princeton.edu/~petero/GridHomologyBook.pdf#page=24). We check every periodic image with overlapping bounding boxes and distinguish the signed sum from the sum of absolute values. At least two valid directions must agree. A link can still be nontrivial at $\mathrm{Lk}=0$.
4. On each component we check self-crossings and start a new arc at every underpass. At each crossing we solve “incoming color + outgoing color = twice the overpassing color” modulo 3. A solution beyond the uniform colors gives a [Fox tricoloring](https://lpde.maths.qmul.ac.uk/a.shao/teaching/notes/notes_mth5109.pdf#page=76) witness to a nontrivial knot. `fox3` counts components with a witness. Zero cannot certify an unknot and a positive result cannot identify a unique knot. `crossings` sums the smallest crossing counts among projections tried per component, only an upper bound on the true minimum. We discard projections above 192 crossings to bound the cost.
5. We read the same vertex values at the same instant again with the choice of tetrahedral diagonal reversed along $X$. We report `agreement=yes` only when component counts, winding counts, both linking sums and counts of tricolorable components agree. `no` denotes disagreement and `unresolved` means at least one reading was inconclusive. Agreement is one necessary check. A continuum proof would require more.

There are no object numbers anywhere in space. Seeing the same linking number at two instants leaves open both continuous linking in between and the survival of the same two rings.

<a id="knots"></a>
## 5. Starting with a knot

The cube has period $W=24$ and $h=W/N,\ \Delta t=h/4$. Grid points on each axis are at $(j-(N-1)/2)h$. We fix the origin offset $(0.073,0.123,-0.147)$ to keep initial zeros from landing accidentally on grid points. The default tests read the field afresh every 0.25 from time 0 through 12.

### How much we supplied

For displacement $\mathbf d$ from the circle center and normal $\mathbf n$ we use the following complex factor in the initial field. For a pair we multiply two factors. We set $\xi=0.85$.

$$
F=|\mathbf d|^2-R^2-2iR\,\mathbf n\cdot\mathbf d,\qquad
\phi_{\rm ring}=\frac{F}{\sqrt{|F|^2+(2R\xi)^2}}.
$$

For a trefoil we use the distance $r$ from the shifted origin and scale $a=2.5$ in the following initial condition.

$$
U=\frac{r^2-a^2+2iaZ}{r^2+a^2},\qquad
V=\frac{2a(X+iY)}{r^2+a^2},\qquad
F=U^2-V^3,\qquad
\phi_{\rm trefoil}=\frac{F}{\sqrt{|F|^2+0.38^2}}.
$$

To join a uniform field at the boundary, smoothly reduce the center coordinates of the circles and $R,\xi,a,0.38$ to zero between distances $0.30W$ and $0.46W$ from the origin. Set $\dot\phi=i\Omega\phi$ at each site and release. The `erased` control keeps the initial amplitude of the linked pair, aligns all phases and applies the same rotation. This changes gradient energy.

### What we could read

From [the time series and both readings](../records/ether3_knots.csv) we show $R=3$ at 72³ with $\beta=0.5$. A dash indicates an undefined quantity or conflicting readings.

| Time | Count and linking number | Separation of the two arc-length centroids | $\int \lVert\mathbf J\rVert^2\,d^3X$ | $E-\Omega Q$ |
|---:|---|---:|---:|---:|
| 0 | 2 rings, +1 | 2.995 | 344.63 | 266.48 |
| 1 | 2 rings, +1 | 2.811 | 200.52 | 266.95 |
| 1.5 | 5 or 6 rings | — | 181.33 | 266.88 |
| 2.5 | 2 rings, +1 | 2.534 | 177.53 | 266.61 |
| 3.75 | 2 rings, +1 | 2.754 | 120.81 | 266.72 |
| 4 | 5 or 7 rings | — | 118.40 | 266.65 |
| 8 | 1 ring | — | 129.13 | 266.63 |
| 10 | 0 rings | — | 148.64 | 266.64 |
| 12 | 0 rings | — | 147.34 | 266.64 |

The two readings differed in count or other measures in 13 of 49 samples at 48³ and in 9 at 72³. At 72³ the maximum relative changes were $6.7\times10^{-5}$ for total energy, at most $3.5\times10^{-12}$ for $Q$ and 0.177% for excess energy. A separate run with half the time step kept the change in excess below 0.044% through time 8. Even with close conservation the count remains sensitive at some instants.

The [initial shape check](../records/ether3_geometry.csv) distinguished both a linked pair and a trefoil at five resolutions from 24³ through 144³. At 72³ the trefoil still admitted a tricoloring at time 3.75. At time 5 one ring remained visible but the witness was lost. Positive readings returned later. The first negative reading gives no lifetime.

At $R=2$, both 48³ and 72³ showed two rings linked once at time 0.5 and one ring at 0.75. At $R=4$ a pair was still linked at time 5. The phase-aligned control at $R=3$ had 0 rings in all 49 readings. Varying radius and phase gave no evidence of repeated return to a particular two-point separation.

<a id="birth"></a>
## 6. Can rings arise without an initial ring?

### A control soluble by hand

In [`two_loops_follow_from_interference_alone_with_an_exact_lattice_solution`](../../research/aether-optics/examples/ether3/birth.rs) take linear springs $\beta=0$ and set $\phi=1$ everywhere. With $k=2\pi/W$ the initial velocity about the shifted origin is

$$
p_x=-1-0.32(\cos kX+\cos kY),\qquad p_y=0.3+0.9\cos kZ.
$$

Everywhere $p_x\le-0.36$. Initially both displacement and velocity have well-defined phase. As time passes, the two planes of zero imaginary part cut the surface of zero real part. Its sections are contours of $\cos kX+\cos kY=\text{constant}$.

On the lattice the uniform mode has angular frequency 1 and the cosine mode has angular frequency $\sqrt{1+4\sin^2(\pi/N)/h^2}$. Setting $\theta=2\arcsin(\omega\Delta t/2)$ in each mode gives the exact displacement after $j$ steps of the half-displacement update

$$
q_j=q_0\cos(j\theta)+p_0\Delta t\left(1-\omega^2\Delta t^2/4\right)\frac{\sin(j\theta)}{\sin\theta}.
$$

At 24³ we compared both components at every site with this expression every 0.25 from time 0 to 1.5, with absolute tolerance $2\times10^{-14}$. The ring counts were **0, 0, 0, 2, 2, 0, 0**. The same detector correctly reads lines born and lost through interference alone.

### An independent test with a different stimulus

In [`birth::packet`](../../research/aether-optics/examples/ether3/birth.rs) we start at $\phi=1$ everywhere and change velocity just once. The spatial functions $A,B$ each sum 18 cosines with independently chosen phases and multiply by $\sqrt{2/18}$. Wave vectors are $(2\pi/W)\mathbf m$ with integer components from −4 to 4 satisfying $4\le|\mathbf m|^2\le25$. The random sequence is identical across grids.

Let $f$ be a window equal to 1 out to $0.27W$ from the center and 0 beyond $0.41W$ with a cubic transition. With strength $a$,

$$
p_x=-af(1+0.8\tanh A),\qquad p_y=1/\sqrt2+afB .
$$

Inside, $p_x<0$. Outside the stimulus, $p_y>0$. The initial velocity also avoids the origin of the complex plane. We gave the linear control **exactly the same velocity**. Its background follows an ellipse. The `knots` control in Section 5 used a different preparation in which the speed of the circular background varied with $\beta$.

We compared [all 3,600 rows](../records/ether3_birth.csv) at 48³ and 72³ over 25 samples from time 0 to 6 for each initial condition. We counted a reading when all four combinations of two grids and two decompositions agreed and no component wound around the period. Unresolved readings are a separate category.

| Stimulus | Initial conditions | At least one confirmed ring | Resolved samples | With rings | Unresolved | Nonzero linking | Tricolorable |
|---|---:|---:|---:|---:|---:|---:|---:|
| $a=1,\ \beta=0.5$ | 32 | 32 | 474 | 279 | 326 | 0 | 0 |
| $a=1,\ \beta=0$ | 32 | 32 | 701 | 157 | 99 | 0 | 0 |
| $a=0.25,\ \beta=0.5$ | 8 | 0 | 200 | 0 | 0 | 0 | 0 |

Strong stimuli used seeds 0–31 and weak stimuli the first 0–7. For example, seed 0 at $\beta=0.5$ gave 10 rings at time 0.75, 9 at 1 and 0 at both 1.75 and 2. At 1.25 the two decompositions gave 10 and 11 at 48³ and 10 and 12 at 72³. More nonlinear readings were unresolved. Ratios of confirmed samples cannot directly estimate relative birth rates or lifetimes. This finite set of stimuli shares a window and wave number band, and short events can fall between samples.

These conditions established that countable rings can appear. We excluded runs with prepared knots when counting evidence for spontaneous knot formation.

### Remove the background rotation only inside the window

After seeing the first results we ran [a separate survey of 32 initial conditions per group](../records/ether3_offset.csv) using the same seeds with $p_y=(1-f)/\sqrt2+fB$ and strength 1. We removed the uniform rotational velocity in the central window while retaining the fluctuations. Initial $p_x$ was unchanged and both displacement and velocity remained free of zeros initially. Total energy and $Q$ changed. We tabulate this run separately under the same decision rule.

| Changed background | Initial conditions | At least one confirmed ring | Resolved samples | With rings | Unresolved | Linked | Tricolorable |
|---|---:|---:|---:|---:|---:|---:|---:|
| $\beta=0.5$ | 32 | 32 | 430 | 218 | 370 | 1 | 0 |
| $\beta=0$ | 32 | 32 | 636 | 117 | 164 | 1 | 0 |

Each group contained 4 seed–time pairs in which at least one of the four readings had positive `abs_link`. The following two cases agreed down to the counts.

- Linear, seed 20, time 1. Eight rings, signed sum −1, absolute sum 1.
- Nonlinear, seed 31, time 1. Five rings, signed sum 0, absolute sum 2. **Opposite signs cancel. A signed sum alone misses these links.**

We selected these two cases for [follow-up tests at different resolutions and origins](../records/ether3_witness.csv). They measure the robustness of selected cases and add no independent samples.

| Check at time 1 | Seed 20, linear | Seed 31, nonlinear |
|---|---|---|
| 48³, 72³, 96³, 144³, 192³ | Always 8 rings, −1, absolute sum 1 | Always 5 rings, 0, absolute sum 2 |
| Half time step at 72³ | Same | Same |
| Shift initial data by $(0.17,-0.13,0.11)$ at 72³ | 9 and 8 rings. Counts disagree. Both −1, absolute sum 1 | Same |

We ran 192³ to time 1 and the other follow-ups to time 6. Among samples 0.25 apart, only time 1 showed nonzero linking. This table cannot resolve its duration.

### Information already present

We returned to time 0 and [changed only how we read displacement and velocity](../records/ether3_projection.csv). We sampled $\phi\cos\alpha+\dot\phi\sin\alpha$ at $\alpha=j\pi/64$ for $j=0,\ldots,32$ and at $\alpha=1$. Velocity carries a factor of one unit of time. For $\pi/2<\alpha<\pi$ the initial real part is always negative, and an offset of $\pi$ changes only the overall sign. This covers the remaining angular domains, though gaps between samples remain.

- Seed 20, $\alpha=18\pi/64$. All of 72³, 96³ and 144³ gave 7 rings and linking number −1.
- Seed 31, $\alpha=16\pi/64$. Both 96³ and 144³ gave 4 rings and linking number +1. At $\alpha=19\pi/64$ the same grids gave 5 rings and linking number −1.

Initial displacement and velocity each showed 0 rings alone. Yet **combining them revealed links before taking a single step**. Neither case establishes that the same pre-existing rings moved. For seed 20, $\alpha=1$ also gives the exact time 1 solution of linear oscillators with the neighbor springs removed. Both decompositions at every resolution gave absolute sum 0 in this control, though at 144³ the counts differed at 9 and 11.

### Count again without projection

Drawing on [equation 3 of Arai](https://www.math.sci.hokudai.ac.jp/~zin/papers/linking_number.pdf#page=4), [an independent calculation](../../research/aether-optics/examples/ether3/gauss.rs) checked every pair of the same polygons. The direction between two points moving independently on two segments sweeps out a quadrilateral on the unit sphere. Split it into two triangles. For vectors $a,b,c$ to the vertices the signed solid angle is

$$
2\,\operatorname{atan2}\left(a\cdot(b\times c),
 |a||b||c|+(a\cdot b)|c|+(b\cdot c)|a|+(c\cdot a)|b|\right)
$$

Sum over all segment pairs and divide by $4\pi$. We check with ordinary floating point and omit the paper’s interval arithmetic guarantee. We restrict the check to curves fitting in the periodic box and measure minimum distance between distinct components including segment interiors.

We ran [20 checks with two cases, five grids and two decompositions](../records/ether3_gauss.csv). For every component pair the difference between the real value above and the integer obtained by projection was below $1.5\times10^{-13}$.

| Time 1 at 192³ | Pairs with nonzero linking | Participating components | Minimum distance between linked components, both decompositions |
|---|---:|---:|---:|
| Seed 20 | 1 | 2 rings | 0.8810, 0.8605 |
| Seed 31 | 2 | 3 rings | 0.6751, 0.6622 |

At seed 31 one ring linked the other two with numbers $+1$ and $-1$ respectively. We could read this relation on all five grids. This agreement between two calculations on the same polygons supplies neither a guarantee under other interpolations nor a lifetime.

<a id="event"></a>
## 7. Find the instant of reconnection in the field

A change in count alone cannot say where or what happened. We built [an independent local check](../../research/aether-optics/examples/ether3/event.rs) that uses neither the polygons of Section 4 nor tracking markers. We test a condition from [Berry and Dennis](https://eprints.soton.ac.uk/42450/1/JPA40_65.pdf) that the curl of the current vanishes at a change in the zero lines.

Use four-point cubic interpolation in each spatial direction and Hermite interpolation in time from positions and velocities at the ends of a step. Name the internal displacement components $a,b$ in decreasing order of gradient magnitude. Solve for three coordinates, time and $\lambda$ using the five equations

$$
a=b=0,\qquad \nabla b-\lambda\nabla a=\mathbf 0
$$

by Newton’s method. At a root with $D=\partial_t b-\lambda\partial_t a\ne0$ and $\nabla a\ne0$, time on the spacetime zero surface admits a local expansion in two coordinates. Restrict the following matrix to the two directions orthogonal to $\nabla a$.

$$
K=-\frac{\nabla\nabla b-\lambda\nabla\nabla a}{D}
$$

Two positive eigenvalues give birth of a ring at a local minimum of time. Two negative eigenvalues give disappearance at a maximum. Opposite signs indicate a saddle where the two strands through a neighborhood reconnect. This classifies the interpolated field locally. Global ring membership before and after needs an independent check.

| [Candidates from time 0 to 1](../records/ether3_event.csv) | Saddle time for link $R=2$ | First detected birth from seed 0 stimulus |
|---|---:|---:|
| 48³ | 0.65939 | 0.53504 |
| 72³ | 0.65612 | 0.53468 |
| 96³ | 0.65365 | 0.53448 |
| 144³ | 0.65227 | 0.53434 |
| 72³, half time step | 0.65700 | 0.53437 |
| 72³, small shift of initial distribution | 0.65527 | 0.53465 |

The saddle at 144³ lay at $(0.0008,-0.5942,-0.5928)$ relative to the initial origin with eigenvalues $(-0.704,0.130)$. The birth under stimulation lay at $(-2.5980,0.7894,-2.6262)$ with eigenvalues $(0.00149,0.00895)$. These are locally distinct changes. We prescribed neither directions nor coordinates for the search.

### Remaining uncertainties

We searched cells in which the 16 vertex values across the two time levels bracketed zero for both components, using one initial guess per cell. We may miss zeros bracketed only after interpolation, multiple roots within a cell and degeneracies in both gradients and time derivatives. `found` counts accepted roots. `residual` gives the maximum equation residual in grid and time-step units. It does not measure error in the event time.

We selected search intervals after observing counts. For $R=3$ over times 3–5 we detected one saddle at 48³ and one saddle, three births and three deaths at 144³. Trefoil event counts also differed over the same interval. **We cannot reconstruct a complete event history or time the disappearance of the last ring exactly.**

<a id="absence"></a>
## 8. When does failure to see a line establish its absence?

[Another check](../../research/aether-optics/examples/ether3/audit.rs) takes the eight complex displacements $q_i=(x_i,y_i)$ of each cube without choosing a decomposition. If a unit vector $\mathbf n$ satisfies $\mathbf n\cdot q_i\ge d>0$ for all vertices, any nonnegative weights summing to 1 give

$$
\left|\sum_i w_i q_i\right| \ge \mathbf n\cdot\sum_i w_i q_i \ge d .
$$

Screen first along the vertex mean. If necessary, find the direction to the closest edge or vertex from the origin and retest all vertices. Values at or below $10^{-12}$ remain unresolved. We record the minimum cell bound in `lower_bound`. The minimum vertex amplitude `min_site` gives an upper bound on this value.

| [Amplitude lower bound at time 10](../records/ether3_audit.csv) | From a linked pair | From a trefoil |
|---|---:|---:|
| 48³, period 24 | 0.06730 | 0.06011 |
| 72³, period 24 | 0.07413 | 0.07215 |
| 96³, period 24 | 0.07935 | 0.07890 |
| 144³, period 24 | 0.08186 | 0.08153 |
| 144³, period 36 | 0.07851 | 0.07677 |

At period 36 we kept the physical window of Section 5 as for period 24 and added a uniform exterior. At 144³ and period 36 the spacing is 0.25, matching 96³ at period 24. The period 32 control in `knots verify` also changed the window width.

In [all 19 conditions tested](../records/ether3_audit.csv), every cell passed at times 10, 11 and 12. The phase winding around each of the three periodic directions was zero. **At these three instants there is no zero in any convex combination of the vertices, including tetrahedral linear and trilinear interpolation.** Cubic interpolation permits negative weights and lies outside the guarantee, as do intermediate times and an unknown subgrid continuum field.

<a id="mixture"></a>
### Could the zeros have moved to a different variable?

Even after zeros of displacement $\phi$ vanish, zeros of velocity $\dot\phi$ might remain. We therefore [changed the observable](../records/ether3_state.csv) at the same place and instant.

$$
\psi_\theta=\phi\cos\theta+\frac{\dot\phi}{\Omega}\sin\theta,\qquad
\theta=j\pi/16.
$$

$j=0$ gives displacement and $j=8$ gives normalized velocity. Other angles mix the two without predicting a future state. We checked $j=0,\ldots,15$, restricting 144³ to $j=0,3,8$. Copies used for these readings never feed back into evolution.

To verify a zero, traverse the four edges of each grid face in the complex plane and count oriented crossings of the positive real axis. With linear interpolation along the edges, a nonzero count and no zero on the boundary guarantee at least one zero in any continuous filling of the face. `pierced_faces` counts such faces. A line can pass through many faces and opposite passages through the same face can cancel. We do not convert this count to rings.

This check has three outcomes. A positive convex bound establishes absence. A face with winding establishes presence. Otherwise the result stays open. This is independent of counting total components by two tetrahedral decompositions.

| Condition | Time | Faces with displacement winding | Mixture $j=3$ | Velocity $j=8$ |
|---|---:|---:|---:|---:|
| Seed 0, original stimulus | 0 | 0 | 1,448 | 0 |
| Same run | 1 | 1,084 | 42 | 0 |
| Same run | 2 | 0 | 862 | 1,638 |
| Initially linked pair | 10 | 0 | 0 | 394 |
| Initial trefoil | 10 | 0 | 0 | 720 |

The table uses 144³. In the first row the displacement lower bound was 1 and that for normalized velocity was 0.1130. Yet $j=3$ gave 11 rings. Both 72³ and 96³ also gave 11. In the next two rows, zeros appear in velocity as zeros in displacement arise and vanish.

For the linked pair at time 10, velocity winding occurred on 130, 190, 252 and 394 faces at 48³, 72³, 96³ and 144³ respectively. For the trefoil the counts were 380, 520, 604 and 720. Both have zeros in velocity, but reconstructed ring counts depend on grid and decomposition. The lines known to disappear at time 10 are **those visible in displacement**. We lack any correspondence showing the original rings simply moved into velocity.

In a small 24³ check starting from a trefoil, 24 faces still showed displacement winding at time 12. The 19 conditions above start at 48³ and exclude this coarse grid.

<a id="radial"></a>
### A test with no initial rings at any mixing ratio

In response to these findings we tightened one requirement. In addition to displacement and velocity separately, **every nontrivial real linear combination must be free of zeros** initially. Use the same $A,f$ as in Section 6 and leave tangential motion untouched. Supply equal speeds in the direction of decreasing amplitude `inward` and increasing amplitude `outward`.

$$
\phi=1,\qquad p_x=\pm f(1+0.8\tanh A),\qquad p_y=\Omega_0=1/\sqrt2 .
$$

The two conditions match energy and internal angular momentum pointwise. Initial current $\mathbf J$ vanishes everywhere. The initial velocity varies in space by construction. The experiment leaves open symmetry breaking from completely uniform positions and velocities.

The real matrix with initial columns $\phi,\dot\phi/\Omega_0$ has determinant 1. Since $|p_x|\le1.8$, the largest singular value is at most the Frobenius norm bound $\sqrt{2+2(1.8)^2}$ and the smallest is at least its reciprocal. Thus $|\psi_\theta|\ge 1/\sqrt{8.48}>0.343$ for every angle. The inequality survives any convex interpolation between vertices of the initial data.

To track this condition at each point, use $\ell=\operatorname{Im}(\bar\phi\dot\phi)$. It is the determinant of the two real vectors. At points with $\ell\ne0$ no nontrivial real combination can vanish. The conserved spin is the integral $Q$. Neighbor currents can change local $\ell$. `min_spin_site` gives the minimum at vertices. `spin_lower_bound` bounds spin below when displacement and velocity share interpolation weights, using the minimum of $(\mathbf q_i\times\mathbf p_j+\mathbf q_j\times\mathbf p_i)_z/2$ over every vertex pair within each cell.

In the linear control the initial displacement and velocity of $y$ are spatially uniform and stay that way. When $y\ne0$ the field $\phi$ has no zero. Even at an instant of global $y=0$, we have $\nabla x\times\nabla y=0$ and no ordinary oriented zero line. In the nonlinear case motion of $x$ changes the restoring force on $y$ locally through $s$.

### Predict the first transport without using rings

This preparation gives a prediction that can be checked without tracking shape. Discretize space alone and leave time continuous. Write $\Delta_h$ for the six-neighbor Laplacian. The balance of Section 3 gives

$$
\dot\ell=b^2(x\Delta_h y-y\Delta_h x).
$$

At time 0 all points share $x=1,\ y=0,\ \dot y=\Omega_0,\ \ddot y=0$, hence $\dot\ell(0)=\ddot\ell(0)=0$. One more derivative gives $\ell^{(3)}(0)=-2b^2\Omega_0\Delta_h p_x$. Therefore

$$
F_i=-b^2\Omega_0(\Delta_h p_x)_i,\qquad
\ell_i(t)-\Omega_0=\frac{t^3}{3}F_i+O(t^4).
$$

Even with the same energy and internal rotation, reversing spatial variations in initial $p_x$ interchanges the first donors and recipients of spin. Removing every neighbor spring would hold $\ell$ at its positive initial value at each point, preventing $\phi=0$ from this preparation.

One subtlety is that a single step gives a coefficient of **exactly 1/4** because the first half-step gives $x=1+p_x\Delta t/2,\ y=\Omega_0\Delta t/2$. The [one-step test](../../research/aether-optics/examples/ether3/birth.rs) checks this everywhere. Dividing time $t$ into $m$ steps and adding the midpoint transfers gives leading coefficient $\sum_{j=0}^{m-1}(j+1/2)^2/m^3=1/3-1/(12m^2)$. Its limit under refinement is 1/3.

| [Time $t=1/32$, 24³, seed 0, nonlinear](../records/ether3_onset.csv) | Predicted leading coefficient | Measured inward | Measured outward |
|---|---:|---:|---:|
| 1 step | 0.250000 | 0.250000 | 0.250000 |
| 4 steps | 0.328125 | 0.327989 | 0.327983 |
| 16 steps | 0.333008 | 0.332864 | 0.332857 |

We measure the projection of $Y_i=(\ell_i(t)-\Omega_0)/t^3$ on $F$ with coefficient $\sum F_iY_i/\sum F_i^2$. The residual `residual` is $\lVert Y-\mathrm{coefficient}\, F\rVert_2/\lVert F\rVert_2$. With 16 inward steps it fell from 0.00394 at time 1/4 to 0.0000628 at 1/32. The prediction enters neither initialization nor evolution.

### Did rings appear after the spin moved?

We classified [all 4,000 rows](../records/ether3_radial.csv) by the four-way agreement rule of Section 6. Strength was 1, with seeds 0–31 for nonlinear runs and 0–7 for linear runs. Samples span 0 to 6 every 0.25.

| Initial motion | $\beta$ | Initial conditions with agreed ring counts above zero | Resolved samples | With rings | Unresolved |
|---|---:|---:|---:|---:|---:|
| Inward | 0.5 | **32/32** | 755 | 132 | 45 |
| Outward | 0.5 | **7/32** | 798 | 10 | 2 |
| Inward | 0 | 0/8 | 200 | 0 | 0 |
| Outward | 0 | 0/8 | 200 | 0 | 0 |

Outward seeds 0, 4, 7, 14, 25, 28 and 31 have a sample with agreement down to the ring count. **If we require four-way agreement only on presence of at least one ring, seed 12 also qualifies, giving 8/32.** Inward runs still give 32/32. This rule detects rings in 170 inward and 11 outward samples. Presence itself was disputed in 7 and 1 respectively. The absolute linking sum and positive tricoloring count were zero in both directions at every recorded instant on both grids and both decompositions.

Spin flows even in the linear tests. At 72³, seed 0 and time 1.5, $\int|\mathbf J|^2$ was 154.73 in both directions in the linear case and 442.57 and 43.50 in the nonlinear case. The medium moves even at times without visible rings. Over all nonlinear initial conditions the largest relative change of total energy was at most 0.705% at 48³ and 0.315% at 72³. For $Q$ it was at most $6.2\times10^{-12}$ on both grids.

These 32 pairs are deterministic data generated with the same band of wave numbers and window. Given the inward solution $\phi_-(t)$, the outward solution is $\phi_+(t)=\overline{\phi_-(-t)}$. Reversing time and flipping the internal $y$ axis matches initial conditions and leaves the dark field equations unchanged. [We tested the correspondence numerically](../../research/aether-optics/examples/ether3/birth.rs). The directional difference also reflects different time intervals on the same trajectory. It gives no irreversible law of formation.

### What happened at seed 0

We tracked the [redistribution of spin](../records/ether3_flow.csv). The following inward run uses 144³. Volume of negative spin is the number of vertices with $\ell<0$ multiplied by $h^3$.

| Time | Minimum vertex $\ell$ | Volume of negative spin | Displacement bound | Faces with winding | Reconstructed rings |
|---:|---:|---:|---:|---:|---:|
| 0 | +0.7071 | 0 | 1 | 0 | 0 |
| 2 | −0.4009 | 165.08 | 0.7492 | 0 | 0 |
| 2.5 | −0.3733 | 231.88 | 0 | 14 | 1 |
| 2.75 | −0.2872 | 212.03 | 0 | 192 | 3 |
| 3.5 | −0.1509 | 183.75 | 0 | 606 | 7 |
| 3.75 | −0.2211 | 247.92 | 0.0100 | 0 | 0 |
| 5 | −0.5810 | 602.58 | 0.6427 | 0 | 0 |
| 6 | −0.5764 | 632.61 | 0 | 82 | 1 |

**At time 2 some of the field was already rotating in reverse. Displacement was still bounded away from zero everywhere.** Ring count also failed to grow consistently with the volume in reverse rotation. An oriented zero line requires $\ell=0$. A point with $\ell=0$ need not carry a ring.

| [Earliest birth candidate found over times 2–5](../records/ether3_events_radial.csv) | Inward | Outward |
|---|---:|---:|
| 48³ | 2.50926 | 3.60563 |
| 72³ | 2.49840 | 3.63181 |
| 96³ | 2.49391 | 3.64088 |
| 144³ | 2.49101 | 3.64620 |

At 144³ the respective coordinates were $(-3.367,-1.345,-4.288)$ and $(-3.326,-1.051,-4.401)$. Inward at time 2.5 we read a small ring at 96³ and 144³ while 48³ and 72³ both read 0. All four grids agreed on 3 rings at 2.75 and 7 at 3.5. Outward at 3.75 and 4 all four grids found one ring. The death candidate at 144³ was at 4.03186.

### Separating presence from count

Both disputed outward samples occurred at time 4. We [remeasured just these two cases](../records/ether3_presence.csv). Each entry gives the number of faces with winding followed by ring counts from the two decompositions.

| Condition | Seed 12 | Seed 14 |
|---|---|---|
| 48³ | 8 faces, 1 ring | 6 faces, 1 ring |
| 72³ | 16 faces, 1 and 2 rings | 0 faces, 0 rings |
| 72³, half step | 16 faces, 2 rings | 0 faces, 0 rings |
| 72³, shifted origin | 14 faces, 1 ring | 4 faces, 1 ring |
| 96³ | 24 faces, 1 ring | 4 faces, 1 ring |
| 144³ | 34 faces, 1 ring | 6 faces, 1 ring |

For seed 12 all conditions establish zeros. The count of rings varies. For seed 14 every condition gave one ring at time 3.75. At time 4 and 72³ with the standard origin, the lower bound on displacement was 0.00149 and fell to 0.00059 with half steps. **Even the presence of a zero depends on spatial grid and origin.** Certainty within a decomposition cannot settle the continuum answer.

<a id="echo"></a>
## 9. Return of a ring and return of a field

The [time reversal experiment](../../research/aether-optics/examples/ether3/echo.rs) advances to time 10, manipulates only the velocity at each point and advances another 10 under the same equations. A copy of the initial state serves exclusively to calculate error and never enters a site update. An external experimenter intervenes simultaneously at every grid point. We assume no autonomous repair.

- `all` reverses all velocities. The symmetric half drift, simultaneous acceleration and half drift retrace the motion up to roundoff. This checks reverse playback.
- `angular` reverses rotation and leaves radial expansion and contraction alone. In the dark field set $\mathbf p'=-\mathbf p+2\mathbf q(\mathbf q\cdot\mathbf p)/|\mathbf q|^2$. At $\mathbf q=0$ reverse fully. The operation preserves local kinetic energy and reverses $\ell$. It leaves displacement, spring energy and current $\mathbf J$ unchanged at the instant of intervention.
- `inside` and `outside` fully reverse velocities only within or beyond the chosen radius respectively and apply `angular` elsewhere. The `continue` control advances the same duration without intervention.

From [the full record of interventions](../records/ether3_echo.csv) we show the initially linked pair. Error is the root mean square of vector displacement differences over all sites relative to initial displacement. The velocity reference is the negative initial velocity.

| Intervention at time 10 | Endpoint at 48³ | Endpoint at 72³ | Displacement error at 72³ |
|---|---|---|---:|
| Full reversal | 2 rings, +1 | 2 rings, +1 | $1.05\times10^{-15}$ |
| Reverse rotation only everywhere | 1 ring | 2 rings, +1 | 0.1038 |
| Full reversal outside radius 3 | 2 rings, +1 | 2 rings, +1 | 0.00913 |
| Full reversal inside radius 6 | 2 rings, +1 | 2 rings, +1 | 0.05344 |
| Full reversal outside radius 9 | 1 ring | 1 ring | 0.09686 |
| Continue | 0 rings | 0 rings | 1.501 |

At 96³ both full reversal and reversal of rotation alone ended with two rings and linking number $+1$. Displacement errors were $1.24\times10^{-15}$ and 0.1035 respectively.

Across full and partial reversals on all three grids, the immediate energy difference was at most $1.9\times10^{-12}$ and the absolute sum of $Q$ before and after was at most $3.7\times10^{-12}$. **Even matching energy, internal rotation, current and the presence of lines leaves later displacement undetermined.** Differences survive even when the same linking returns. Ring count after reversing rotation alone varies with the grid, so the change to one ring is conditional.

For the prepared trefoil at 72³, 0 rings at reversal became one tricolorable ring after full reversal and another 10 time units. Displacement error was $1.04\times10^{-15}$. In the unseeded-ring experiment with seed 0, full reversal at time 2 with no visible ring gave 9 rings after elapsed time 1 and 0 after 2. Initial displacement returned with error $3.23\times10^{-16}$.

These results show that the whole field retained enough information for restoration. We found no identifier for a particular ring or location of a local memory store. The total velocity change also varied between radii, so radius alone cannot locate the memory.

<a id="aperture"></a>
## 10. Which quantity carries the link?

The model imposes a limitation we can establish before computing. In the smooth limit the spin current satisfies

$$
\mathbf J=b^2(y\nabla x-x\nabla y),\qquad
\nabla\times\mathbf J=-2b^2\nabla x\times\nabla y.
$$

Therefore **$\mathbf J\cdot(\nabla\times\mathbf J)=0$ holds identically at every point** however many times two zero lines link. We apply no singular $1/|\phi|^2$ factor. At finite spacing `j_curl_j` differs from zero because finite differences lack an exact product rule. Section 2 constructs $H_v$ from fluid velocity and vorticity, so the values are not directly comparable.

We [varied the observation width](../../research/aether-optics/examples/ether3/aperture.rs). Average fluxes from both faces to each site and take the curl by centered differences. Let $H(F)=\int F\cdot(\nabla\times F)\,d^3X$ and let $A_d$ average over a cube of half-width $d$. The trapezoidal rule gives half weight at each end along each axis. Averages never feed back into the field.

| [Initial link $+1$](../records/ether3_aperture.csv) | $H(\mathbf J)$ | $H(A_1\mathbf J)$ | $H(\mathbf J[A_1\phi])$ | $H(A_2\mathbf J)$ |
|---|---:|---:|---:|---:|
| 48³ | 3.06256 | 16.57888 | 0.87432 | 15.39201 |
| 72³ | 1.47695 | 16.53780 | 0.43138 | 15.98283 |
| 96³ | 0.85592 | 16.50033 | 0.25176 | 16.19591 |
| 144³ | 0.38876 | 16.46555 | 0.11488 | 16.35016 |

Reversing one orientation at 144³ gave $H(A_1\mathbf J)$ of −16.46555. A single ring and a coaxial pair both gave 0 to displayed precision. Averaging over the whole domain gives a spatially constant vector with zero curl.

**Averaging measured currents and constructing a current from averaged displacements** even show different trends under grid refinement. Current contains products. The first method retains correlations between local displacements and gradients. The second again constructs a current from two smooth real functions and obeys the identity above.

At times 1 and 3 on 72³ we read the same linking number but $H(A_1\mathbf J)$ was 2.42545 and 1.97225. At time 10 with 0 rings it was still 0.14512. Comparing this quantity requires a specified aperture. It cannot replace an integer linking number or a conserved quantity.

<a id="light"></a>
## 11. Can light read field history?

In [the light experiment](../../research/aether-optics/examples/ether3/light.rs) $z=w=\dot z=\dot w=0$ until just before emission. For the pair alone we zeroed the $Y$ component of the origin offset for an exact mirror comparison. Let $d$ be distance from $(-4.5,0,0.35)$. At time 0 or 10 we applied once

$$
\Delta \dot w=\epsilon\,\max(0,1-d^2/2.5^2)^3
$$

Receivers sit at $(1,\pm1.25,0.65)$ and $(1,0,0.65)$. An external experimenter reads local $\dot w/\epsilon$ by trilinear interpolation, with no assumption of a comoving observer. Through the mixed spring light acts on the same medium and receives its response. We sample every step from dimensionless elapsed time 0 through 9. Given two time series $A,B$ at a single receiver, the table reports

$$
D(A,B)=\sqrt{\frac{\sum_j(A_j-B_j)^2}{\sum_j A_j^2}}
$$

This measures waveform difference. It does not estimate pulse energy loss, accuracy or transmission success.

### Reverse one winding

`linked` and `reversed` have equal amplitude at every site initially and are mirror images in $Y$. This symmetric arrangement tests whether a one-dimensional optical record can determine the entire field.

| [Right receiver $Y=+1.25$](../records/ether3_light.csv) | Two rings at emission, time 0 | 0 rings at emission, time 10 | Against `erased` at time 10 |
|---|---:|---:|---:|
| 48³ | 18.92% | 10.07% | 23.43% |
| 72³ | 20.06% | 10.22% | 24.35% |
| 96³ | 20.12% | 10.37% | 24.66% |

We use $g=0.2,\ \epsilon=0.01$. At 96³, 6.125 units after emission at time 10, normalized readings at the same position were −0.027244 and −0.021072. Reducing $\epsilon$ tenfold changed waveform difference $D$ at time 10 from 0.103724493 to 0.103724494. The fields have different histories and retain differences in amplitude and velocity at emission. This provides no basis for saying light directly measured the integer link.

- Comparing opposite receivers related by reflection reduced the difference to roundoff. The central receivers did the same, as predicted by reflection symmetry.
- `conjugate` reverses both $y,p_y$ at every point. This reverses $Q$ and $\mathbf J$ while the mixed spring sees the same motion of $x^2+y^2$ and of the light-coupled $z$. Optical differences from `linked` were 0 throughout. **Some pairs with opposite signs of internal rotation are optically indistinguishable under this coupling.**
- In the time 0 control with $g=0$ both changing one winding and aligning phases gave optical difference 0.

We extended the period from 24 to 36 by adding uniform ether outside the same initial distribution at fixed grid spacing and time step. With emission at time 10 the right-side differences at $h=1/2,1/3,1/4$ were **9.91%, 9.97% and 10.11%** respectively. Changing the box at the finest resolution shifted the result by about 0.26 percentage points. The periodic boundary may contribute, but the asymmetry survived a larger box.

### Can light read motion alone?

For [light after reversal](../records/ether3_memory.csv) we copied a single field at time 10. We applied `all` and `angular` from Section 9 separately and immediately sent identical light. Just before emission the two fields match $\mathbf q$, kinetic energy, spring energy, $\ell$ and $\mathbf J$ at every site. They differ in the radial velocity of internal motion.

Just before emission $s=x^2+y^2$ and its rate of change is $\dot s=2(xp_x+yp_y)$. The two operations give opposite signs for this rate. Even from the same current amplitude a difference can reach the light-coupled spring $u=w-gz(x^2+y^2)$ from the next instant onward.

| Grid | Period | Right $Y=+1.25$ | Left $Y=-1.25$ | Center |
|---:|---:|---:|---:|---:|
| 48³ | 24 | 8.08% | 7.02% | 10.52% |
| 72³ | 24 | 7.13% | 8.16% | 11.33% |
| 96³ | 24 | 8.61% | 8.75% | 10.99% |
| 108³ | 36 | 7.36% | 8.10% | 11.05% |

We use $g=0.2,\ \epsilon=0.01$. The full reversal trace supplies the denominator. At period 24 reducing $\epsilon$ tenfold changed $D$ at each receiver by less than $2\times10^{-8}$. Removing optical coupling at 48³ gave zeros throughout. The 108³ box of period 36 shares the space and time steps of 72³ at period 24. The difference shows no monotone convergence with grid refinement.

**Even the central receiver, blind in the mirror test, saw a difference here.** Global pointwise agreement of displacement, energy, internal angular momentum and its current before emission left the subsequent optical response open. The history retrievable from a field depends on which quantities the instrument senses. Complete states including all velocities already differ at time 10. A single waveform has yet to recover past ring counts or positions.

<a id="flash"></a>
## 12. Can light alone set the ether moving differently?

So far we have imposed spatial patterns on initial internal velocities or displacements. Next we [start with uniform internal displacement and velocity everywhere](../../research/aether-optics/examples/ether3/flash.rs). At time 0 change only optical velocity at two locations, then remove the source. Write the envelope from Section 11 as $F(\mathbf r)=[1-|\mathbf r|^2/2.5^2]_+^3$ and set

$$
\Delta\dot w=\epsilon\{F(\mathbf r+3.5\mathbf e_X)\ \pm F(\mathbf r-3.5\mathbf e_X)\}.
$$

Because the spheres are disjoint, equal signs `even` and opposite signs `odd` start with equal energy **at each point**. The optical velocity at one source points the other way. Reversing both signs merely reverses $w,z$ and their velocities while $x,y$ move identically. A test verifies this symmetry.

### When light alone cannot start anything

- With all internal degrees of freedom at rest at zero displacement, the $w$ wave travels but internal motion never starts. Every internal derivative of $z(x^2+y^2)$ in the mixed spring vanishes. Increasing light intensity alone cannot leave this solution.
- Even under uniform rotation the internal motion stays spatially uniform if $g=0$. The [simulation](../records/ether3_flash.csv) gave zero spin current in both cases.

### With uniform rotation

Start from $\phi=1,\ \dot\phi=i/\sqrt2,\ z=\dot z=0$. At $g=0.2$ the mixed spring producing $\ddot w$ contributes acceleration $-g(x^2+y^2)\ddot w$ along $z$. The resulting change in $z$ alters $x,y$ through local and mixed springs. This force acts radially in the rotation plane and applies no direct torque to local $\ell$. **Any local change of $\ell$ requires exchange with a neighbor.**

`spin_l2` gives $\sqrt{h^3\sum_i(\ell_i^{\rm even}-\ell_i^{\rm odd})^2}$ on the same grid. `face_flux2` is the sum of squared currents through positive faces times $h^3$, without the prior average over opposite faces used in Section 5 for `j2`.

| 72³, period 24 | $\epsilon=0.125$ | 0.25 | 0.5 | 1 | 2 | 4 | 8 |
|---|---:|---:|---:|---:|---:|---:|---:|
| `spin_l2` at time 8 | 0.0001254 | 0.0005015 | 0.002005 | 0.008009 | 0.03184 | 0.12464 | 0.47074 |

For weak light, doubling amplitude roughly quadrupled the spin difference between the two conditions. The difference is invariant under joint sign reversal of the first pulses, consistent with cancellation of odd orders in a smooth expansion in optical amplitude. At strength 1 we measured 0.007957 with half steps at 72³, 0.008008 at 108³ with only the box enlarged and 0.008063 at 144³ and period 24.

In all uniform-rotation runs at every recorded instant the lower bound for $\ell$ with common interpolation weights on displacement and velocity exceeded 0.375. Hence there were no displacement zero lines at those instants. **Even without a ring, the direction in which light oscillated leaves a trace in the motion of the medium through interaction with a second wave.**

### Error when adding faint light to a large background

Time integration produces a small variation in the energy of uniform rotation even without light. For example at 48³ and strength 0.125 the initial background was 6,912 and the light added about 0.06974. Simply dividing the largest total energy change in the opposite-sign test by this input gives about 85%.

We computed [background energy density without light](../records/ether3_baseline.csv) $e_0(t)$ with the same spacing and time step. Every site stays identical, so 3³ suffices. At each time evaluate $E(t)-W^3 e_0(t)$ and divide its change since the start by the input. At strength 1 and period 24 the maxima were 0.6261% at 48³, 0.2807% at 72³, 0.1583% at 96³ and 0.0705% at 144³. Halving the step at 72³ gave 0.0702%. This diagnoses numerical error. We never feed corrected energy back into evolution.

### Where the first pulses cancel

With opposite signs, reflection in $X$ reverses $w,z$ and their velocities and preserves $x,y$ and their velocities. Thus on the symmetry plane $X=0$ we always have $w=\dot w=z=\dot z=0$. Spatial gradients of light can still be nonzero. “Dark” here refers only to displacement and velocity read at a receiver.

On an even grid the center averages eight sites. We added one site on each axis at fixed spacing and time step, giving period $24+h$ and an actual grid point at the origin. From pre-update quantities we predicted the central increment of $\ell$ from both neighbors along each axis as

$$
T_d(t)=\sum_{k<t/\Delta t}\frac{b^2\Delta t}{h^2}
\big[\mathbf q_{0}^{k+1/2}\times
(\mathbf q_{+d}^{k+1/2}+\mathbf q_{-d}^{k+1/2})\big]_z
$$

Here $k+1/2$ denotes displacement after the first half step. At every recorded time we checked whether $T_X+T_Y+T_Z$ matched central $\ell(t)-\ell(0)$.

| Actual site, $\epsilon=1$, opposite signs | Peak first optical signal | $\ell-\ell(0)$ at time 4 | $\ell-\ell(0)$ at time 8 |
|---|---:|---:|---:|
| 49³ | 0 | −0.000604 | −0.000093 |
| 73³ | 0 | −0.000626 | −0.000288 |
| 97³ | 0 | −0.000590 | −0.000298 |
| 145³ | 0 | −0.000550 | −0.000285 |

At 145³ and time 8 the contributions were $T_X=-0.00020791,\ T_Y=T_Z=-0.00003851$. Spin at the center decreased by precisely the outflow across its six faces. Across all runs and records measured central change differed from integrated inflow by less than $10^{-14}$. The optical record at this point is 0 both before and after arrival of the first pulses. Another observable can reveal the internal change.

<a id="readback"></a>
### Does a later pulse feel the difference?

Release two opposite pulses at time 0 and wait at the central point until time 8. Then send one pulse of strength `probe` with the same envelope centered at $(0,-4.5,0)$ on the $X=0$ plane. Read $\dot w$ at the center every step for 8 time units and divide by `probe`. The [receiver traces](../records/ether3_readback.csv) retain four columns.

- `reference` sends only the later pulse into a uniformly rotating medium evolved to the same time without the first pair. A small periodic box with the same spacing and step gives an identical uniform solution.
- `full` uses the medium left by the first pair unchanged.
- `no_probe` advances that medium another 8 and records without the later pulse. This controls for leakage of the first pair.
- `planar` sends the later pulse into a copy that keeps $x,y,p_x,p_y$ everywhere at time 8 and externally zeros all $w,\dot w,z,\dot z$. Removing residual light and tilt waves changes energy but preserves $\ell$ at each site and $\mathbf J$ on each face.

We compute $D$ from Section 11 using `reference` for the denominator.

For readability the table multiplies relative waveform difference $D$ by one million. First light has $\epsilon=1$, later light 0.01 and $g=0.2$. The period is $24+h$ unless indicated.

| Grid | Steps per unit time | Intact `full` | Rotation plane only `planar` |
|---|---:|---:|---:|
| 49³ | 8 | 28.239 | 55.885 |
| 73³ | 12 | 26.728 | 56.048 |
| 73³ | 24 | 27.330 | 56.573 |
| 73³ | 48 | 27.466 | 56.647 |
| 97³ | 16 | 27.591 | 56.135 |
| 97³ | 32 | 27.847 | 56.457 |
| 109³, period $36+h$ | 12 | 26.728 | 56.048 |
| 145³ | 24 | 27.867 | 55.792 |

**About 0.00279% in the intact medium at 145³.** The difference is tiny. The copy retaining only motion in the rotation plane still gave about 0.00558%. For comparison the small `flash read-check` run at 25³ gives about 0.0235% for the former. That resolution proved too coarse to estimate the magnitude.

- `no_probe` was 0 at every step in every condition. With $g=0$ at 49³ the `full` value of $D$ was below $5.1\times10^{-15}$ and `planar` gave 0.
- At 73³ and 12 steps per unit time a tenfold reduction of the later pulse changed $10^6 D$ for `full` from 26.72794 to 26.72799. First-pulse strengths of 1, 0.5 and 0.25 gave 26.728, 6.701 and 1.676 respectively.
- The difference survived time refinement alone. Spatial refinement changed the values nonmonotonically. Digits in the table allow comparison with reruns.

In this medium **a later pulse reaching the center changed even though the center never received the first light directly**. Retaining just the motion in the rotation plane is sufficient to cause a change. The later light also samples its surroundings in transit, so the difference cannot be localized to one central point. The nonlinear `full` and `planar` experiments start from distinct states. Subtracting their values cannot isolate the contribution of previous light.

### Boundaries of this experiment

**What connects yesterday’s ring to today’s?** In an ideal fluid we can follow a supplied vortex with the flow. In the internal displacement field the equations give no assignment of earlier to later rings after reconnection. Reversing the motion at all sites required no object numbers.

From the perspective of the ether one quantity we could follow continuously was the **balance of internal spin** at each site. Even in intervals with no ring, spin lost at one site passes through faces to neighbors. That continuity alone says little about the permanence of a shape or survival of a particular ring.

[Rings born under the stricter condition](#radial) left no recorded nonzero linking number or tricoloring witness. In [two linked cases from another stimulus](#birth) a combination of the initial motion already revealed links. Within these conditions we found neither a stable bond length nor a mechanism by which linking permanently holds one object together.

We supplied a spatial grid, a time step, inertia and springs at each site, coupling to light and initial motion. In particular the two axes for internal spin and the degree of freedom read as light are assumptions. This calculation leaves open whether that machinery could emerge from a simpler ether. The historical hypotheses do not uniquely prescribe this equation as one theory.

Back in the distributed computing model, two histories that look identical to a late observer locally may differ when read elsewhere. Connecting this observation to history recovery or delivery guarantees would require sources, receivers and clocks built inside the field. Here we measured which information the medium itself retains.

<a id="replay"></a>
## 13. Reproduction and reading the records

First use only [the reducer](../../research/aether-optics/examples/ether3_read.rs) to recompute stimulus classifications and waveform differences from saved values without running the simulation. Run from the repository root. These tools use only the Rust standard library.

```sh
out="$(mktemp -d)"
rustc --edition=2021 -Funsafe_code research/aether-optics/examples/ether3_read.rs -o "$out/read"
"$out/read" < docs/records/ether3_birth.csv
"$out/read" < docs/records/ether3_offset.csv
"$out/read" < docs/records/ether3_radial.csv
"$out/read" < docs/records/ether3_light.csv
"$out/read" < docs/records/ether3_memory.csv
"$out/read" < docs/records/ether3_readback.csv
"$out/read" --baseline docs/records/ether3_baseline.csv < docs/records/ether3_flash.csv
```

`with_loops`, `with_links` and `with_fox3` count **sample times** meeting each condition. `disputed` counts unresolved times. `present_all` counts times when all four readings found positive counts, relaxing agreement on the number. `disputed_presence` counts disagreement even on presence or unresolved readings. Winding around the period always leaves a reading open.

`reverse` compares the same receiver with one winding reversed, `mirror` the opposite receiver, `mid` the center, `erased` the phase-aligned control, `conjugate` a global reversal of internal spin and `uniform` uniform rotation. These are relative differences. `memory` compares `angular` against `all` as reference. Columns with missing comparisons remain blank. In `readback` the `full` and `planar` columns give relative differences from uniform rotation and `peak_without_probe` is the largest absolute normalized signal when the later pulse was omitted.

The final command compares records of spin and light with the background table. `centre_change` is central spin change at time 8. `max_transfer_error` is the maximum absolute difference between this change and inflow from neighbors. `energy_drift_over_input` is the maximum background-subtracted energy change divided by the optical energy supplied. `spin_l2_final` gives the final difference between sign tests. `spin_floor` is the smallest lower bound on spin including interpolation across all samples.

### Small check

```sh
cargo test --locked --offline -j 1 -p aether-optics \
  --test matter --test volume --example ether3 --example ether3_read \
  -- --test-threads 1
```

Build [`ether3`](../../research/aether-optics/examples/ether3.rs) as follows without resolving other workspace crates. Reuse the temporary directory above. `check` exercises small grids. Use the tables below to assess resolution.

```sh
rustc --edition=2021 -Funsafe_code -O --crate-type=lib --crate-name aether_optics \
  research/aether-optics/src/lib.rs -o "$out/libaether_optics.rlib"
rustc --edition=2021 -Funsafe_code -O --extern aether_optics="$out/libaether_optics.rlib" \
  research/aether-optics/examples/ether3.rs -o "$out/ether3"
"$out/ether3" --help
"$out/ether3" fluid check
"$out/ether3" birth check
"$out/ether3" audit check
"$out/ether3" flash site-check
"$out/ether3" flash read-check | "$out/read"
```

### Full calculations

Arguments are `ether3 EXPERIMENT CASE`. Each invocation produces one CSV with a header. For example `ether3 fluid fine` emits all fluid controls at 64³. The archived tables concatenate the cases below in order with duplicate headers removed. Large grids and repeated conditions require time and memory. Each `Volume` workspace takes 160 bytes per site, about 1.05 GiB at 192³. Some comparisons keep two fields in memory. The reducer above suffices to read the values locally.

| Record | Experiment | Cases in order |
|---|---|---|
| [Initial fluid](../records/ether3_initial.csv) | `fluid` | `initial` |
| [Fluid evolution](../records/ether3_fluid.csv) | `fluid` | `coarse`, `fine`, `resolve` |
| [Initial phase geometry](../records/ether3_geometry.csv) | `knots` | `initial` |
| [Evolution of prepared rings](../records/ether3_knots.csv) | `knots` | `coarse`, `fine`, `verify` |
| [Birth after stimulation](../records/ether3_birth.csv) | `birth` | `coarse`, `fine` |
| [Uniform rotation removed](../records/ether3_offset.csv) | `birth` | `offset48`, `offset72` |
| [Follow-up on two linked cases](../records/ether3_witness.csv) | `birth` | `witness` |
| [Mixing initial displacement and velocity in the two cases](../records/ether3_projection.csv) | `birth` | `projection` |
| [Solid angle checks of both cases](../records/ether3_gauss.csv) | `gauss` | `candidates` |
| [Local event candidates](../records/ether3_event.csv) | `event` | `coarse`, `fine`, `verify`, `time`, `shift`, `high` |
| [Testing absence of zeros](../records/ether3_audit.csv) | `audit` | `box`, `padded`, `fine` |
| [Displacement and velocity combinations](../records/ether3_state.csv) | `audit` | `state-check`, `state` |
| [First transfer of spin](../records/ether3_onset.csv) | `audit` | `onset` |
| [Stimuli matched in initial spin](../records/ether3_radial.csv) | `birth` | `radial48`, `radial72` |
| [Spin redistribution](../records/ether3_flow.csv) | `audit` | `radial` |
| [Two disputed outward cases](../records/ether3_presence.csv) | `audit` | `presence` |
| [Birth and death candidates after matching spin](../records/ether3_events_radial.csv) | `event` | `radial` |
| [Time reversal](../records/ether3_echo.csv) | `echo` | `coarse`, `fine`, `verify` |
| [Observation width](../records/ether3_aperture.csv) | `aperture` | `initial`, `later` |
| [Light and reflection](../records/ether3_light.csv) | `light` | `coarse`, `fine`, `verify`, `padded` |
| [Light after reversal](../records/ether3_memory.csv) | `light` | `memory` |
| [Motion driven by light alone](../records/ether3_flash.csv) | `flash` | `coarse`, `fine`, `site`, `verify` |
| [Uniform rotation energy density without light](../records/ether3_baseline.csv) | `flash` | `baseline` |
| [Later light at the node](../records/ether3_readback.csv) | `flash` | `read`, `read-verify`, `read-time` |

### Columns and environment

- All values are dimensionless. `side` counts samples per edge, `width` gives the period and `ticks` counts steps per time unit. The `light` table uses $W=4\,\text{side}/\text{ticks}$. At 72³ or 73³, the `knots verify`, `birth witness`, `event time`, `audit presence` and `flash` runs with `ticks=24` use half the standard time step. `flash read-time` tests a quarter step at 73³ and a half step at 97³. Check `origin_x`, `origin_y` and `origin_z` for shifted origins. Blank fields are inapplicable or unresolved.
- For the fluid, `tau` is dimensionless time, `time` the actual time integrated and `curl2` the integral of squared vorticity. `marker_gap` measures separation of the arc-length centroids of the marker curves. `length_a`, `length_b` and `circ_a`, `circ_b` give perimeter and circulation of the two marker chains respectively.
- `loops` counts reconstructed rings. `link` and `abs_link` aggregate linking over component pairs. `length` is total length. For two rings only, `centre_gap` and `vertex_gap` give arc-length centroid separation and minimum vertex distance. The latter bounds true minimum polygon distance from above. Columns starting with `alt_` use the opposite diagonal. `j2` integrates squared current and `abs_j_curl_j` integrates the absolute dot product.
- In `gauss`, `reflected=1` denotes the same decomposition as `alt_`. `pairs` counts pairs with nonzero linking and `participants` counts components involved. `gap` measures minimum distance between any distinct components and `linked_gap` between components with nonzero linking, including segment interiors. `max_error` is the largest absolute discrepancy over pairs between the real solid-angle result and the projected integer.
- In `event`, `from,to` give the search window. `candidates` counts spacetime cells containing both signs. `found` counts accepted roots, repeated for the window. `x,y,z` are absolute physical coordinates. `cross_rate` gives $|D|/\sqrt{1+\lambda^2}$. `packet`, `inward` and `outward` all use seed 0. `radius=0` means no radius was specified.
- In `projection`, `angle` is in radians. In `state`, `angle_step` is the readout angle index $j$. `negative_volume` gives the volume of sites with $\ell<0$ and `negative_spin` integrates the absolute internal angular momentum over that region. `audit radial` follows the two nonlinear, spin-matched conditions at seed 0.
- In `echo`, `turn` gives the intervention time, `elapsed` the time since intervention and `velocity_change` the RMS velocity difference from full reversal. For light, `launch` gives the emission time and `incident` the optical energy just after injection. `energy0`, `spin0` and classifications ending in 0 refer to just before emission. `tilt_plus` gives $z/\epsilon$ at the right receiver.
- In `flash`, `peak_signal` is the maximum absolute value among $w,\dot w,z$ checked at the origin every step. `transfer_x`, `transfer_y` and `transfer_z` integrate the central transfer by axis. `spin_max` is the largest absolute local spin difference between the two runs at the same instant. In `readback`, `elapsed` measures time since the later emission. In both, `epsilon` gives the initial optical strength. In `baseline`, `side,width,ticks` describe the larger reference grid and `density` gives uniform rotation energy density under matching conditions.
- The full runs used private Kaggle CPUs with networking disabled. We compiled the same Rust code locally for Linux with `rustc 1.92.0-nightly (a454fccb0 2025-09-15)` and linked against standard system libraries on Linux. Tables retain the raw output. Small examples were cross-checked locally. Final digits of trigonometric functions and rounding can vary by platform. Even a tiny change near a degenerate zero can change an integer classification.
