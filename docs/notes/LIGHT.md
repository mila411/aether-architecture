# Light laboratory. Where does weak light go when strong light arrives?

2026-12-15 · [Rust medium](../../research/aether-optics/src/lib.rs) · [Apparatus](../../research/aether-optics/src/bin/light_lab/) · [Connection to communication](../../ARCHITECTURE.md)

Build a world filled with a carrier of light that evolves even with no observer present. First ask **whether a different instrument at the same spot can still see weak light masked by stronger light**. Then study crossing waves, late observation, diffraction at apertures, discrete detection and motion of an apparatus relative to the medium.

For spatially varying density and shear modulus see [material properties of aether and optical boundary conditions](MATERIALS.md). Assign properties on the `Plane` grid and read time series and energy flow directly from Rust.

## Replication

Run from the repository root with only the Rust standard library. No communication broker, certificates, server or GPU are needed. The [recorded laboratory](../light/README.md) includes results of the expensive refinement check.

```sh
cargo run --release --locked --offline -j 1 -p aether-optics --bin light_lab
cargo test --locked --offline -j 1 -p aether-optics --bin light_lab
# Optional high-resolution check for a separate CPU worker
cargo test --release --locked --offline -j 1 -p aether-optics --bin light_lab screen_refinement -- --ignored --nocapture
```

Open `target/aether-optics/index.html` in a browser. Figures and numbers live inside the file. Playback speed affects only display. Rerunning updates results in the same directory. Display quantization stays out of CSVs and verification.

| Experiment | Try first | Files in the same directory |
| --- | --- | --- |
| 01 Strong and weak light | Switch polarization and amplitude during overlap | `glare.csv` with 6 settings × 15 exposures, including a B-only control |
| 02 Crossing lights | Compare electric and magnetic fields at the crossing and join late | `crossing.csv` with 721 times, central fields, total energy and right-moving components at X and Y |
| 03 Two apertures | Compare central brightness for one, both in phase and opposite phases | `screen.csv` with 513 points from top to bottom in three conditions |
| 04 Detection points | Start with one hit and watch central bright and dark lines form | `detections.csv` with horizontal positions and row indices in three conditions over 32,768 trials |
| 05 Moving apparatus | Increase speed and switch arm-length assumptions | `drift.csv` with 61 speeds × 2 cases, outward, return and round-trip differences |

The research workspace now resolves separately from the communication prototype. The commands above use `--offline`. For a standalone build use `rustc` alone.

```sh
mkdir -p target/aether-optics
rustc --edition=2021 -F unsafe_code -O --crate-name aether_optics --crate-type lib \
  research/aether-optics/src/lib.rs -o target/aether-optics/libaether_optics.rlib
rustc --edition=2021 -F unsafe_code -O research/aether-optics/src/bin/light_lab/main.rs \
  --extern aether_optics=target/aether-optics/libaether_optics.rlib \
  -o target/aether-optics/light_lab
target/aether-optics/light_lab
```

## The assumed aether

Distinguish the historical hypotheses we draw on from choices made to compute this world.

| Source of the idea | Use here | Limit |
| --- | --- | --- |
| Huygens, [Treatise on Light](https://www.gutenberg.org/files/14725/14725-h/14725-h.htm), chapter 1, especially English edition pp. 22–23 | Distributed sources, finite speed and the question of how light from opposite sides crosses unimpeded | Corpuscular collisions are omitted. The [material experiments](MATERIALS.md) cover continuum elasticity |
| Young, [Experiments and Calculations Relative to Physical Optics](https://www.btregon-astro.org/wp-content/uploads/2020/16/rstl.1804.0001.pdf), experiment 1 | Compare two contributions of the same light with each side blocked in turn | Two driven apertures stand in for the edges of a narrow obstacle |
| Maxwell, [A Dynamical Theory of the Electromagnetic Field](https://en.wikisource.org/wiki/A_Dynamical_Theory_of_the_Electromagnetic_Field/Part_VI), part VI | Propagate transverse fields | Modern variables and normalization represent only part of the 1865 theory |
| [Michelson and Morley's 1887 paper](https://en.wikisource.org/wiki/On_the_Relative_Motion_of_the_Earth_and_the_Luminiferous_Ether) | A stationary medium and two perpendicular arms moving through it | Experiment 05 computes ideal paths without recreating the instrument or fitting its historical readings |

Experiments 01–05 share a homogeneous isotropic linear medium, coordinates and clock fixed to it and constant propagation speed $c$. Fields evolve after excitation ends. Virtual measurements are passive. Use example wavelength $\lambda=600\,\mathrm{nm}$ and [SI light speed](https://physics.nist.gov/cuu/Constants/Value/c.html) $299\,792\,458\,\mathrm{m/s}$. One period $T=\lambda/c$ is about 2.0014 fs. For finite pulses 600 nm refers to the carrier wavelength. The pulses have finite bandwidth.

We keep distinct historical proposals separate. Ordinary classical wave optics without a stationary carrier can also predict experiments 01–04. Experiment 05 first introduces an apparatus moving relative to a privileged frame. Agreement here tests the program against assumptions. It gives no evidence for a physical luminiferous aether.

## 01 Distinguishing disappearance, interference and saturation

The [source and controls](../../research/aether-optics/src/bin/light_lab/line.rs) combine two waves traveling the same way and drive the left boundary. A emits for 15 periods and B only for the central five. Let RMS amplitudes be one and $r$ and polarization unit vectors $\hat a,\hat b$. For same-frequency sinusoids with phase difference $\phi$ the electric mean square over one period is

$$
Q=\langle|\mathbf E|^2\rangle
=1+r^2+2r(\hat a\cdot\hat b)\cos\phi .
$$

Use [two-wave interference](https://webs.optics.arizona.edu/gsmith/Interference.html) and [projection through a polarizer](https://openstax.org/books/university-physics-volume-3/pages/1-7-polarization). Sum real electric fields at each time. The [detector](../../research/aether-optics/src/detector.rs) averages their square over 24 samples. With a polarizer project onto its axis before squaring. Finally clip the average at 4, a limit chosen for this experiment.

| RMS ratio A to B | Polarization and phase | Combined Q | No polarizer | B only, no polarizer | With y polarizer |
| --- | --- | ---: | ---: | ---: | ---: |
| 1 to 10 | Orthogonal | 101 | 4 | 4 | 1 |
| 1 to 10 | Parallel, in phase | 121 | 4 | 4 | 4 |
| 1 to 10 | Parallel, opposite phase | 81 | 4 | 4 | 4 |
| 1 to 1 | Orthogonal | 2 | 2 | 1 | 1 |
| 1 to 1 | Parallel, in phase | 4 | 4 | 1 | 4 |
| 1 to 1 | Parallel, opposite phase | 0 | 0 | 1 | 0 |

The table rounds values during overlap. Propagate the combined field and the B-only control in separate media. The upper two traces are source contributions for comparison. They cannot be recovered from a single clipped reading. Delay to 10.8 μm is 432 steps. All emission ends after 360 steps. Weak light is visible before and after the overlap without retransmission.

**With orthogonal polarization, the detector ceiling makes the readings identical.** Parallel polarization prevents separation even with a polarizer. At equal amplitudes and opposite phases the input field is already zero at the boundary. The simulation specifies one combined input port. It excludes the other combiner output, reaction on sources and total apparatus energy balance. Independent sources need not maintain a fixed phase difference. Independent phase noise requires a separate study.

## 02 Crossing light and observing after emission

At each position the [one-dimensional medium](../../research/aether-optics/src/lib.rs) keeps just one pair of right- and left-moving real electric fields $\mathbf R,\mathbf L$, each with $y,z$ components. There are no source names, emission history or subscriber list. Decompose [one-dimensional propagation](https://ocw.mit.edu/courses/res-6-001-electromagnetic-fields-and-energy-spring-2008/5377fe7e45e4c039e178203cc78d6657_14.pdf) along characteristics with $\Delta x=25\,\mathrm{nm}$ and $\Delta t=\Delta x/c$. At time $n+1$ in the interior

$$
\mathbf R_i^{n+1}=g\mathbf R_{i-1}^n,\qquad
\mathbf L_i^{n+1}=g\mathbf L_{i+1}^n .
$$

Components leaving either end never return. Sources specify incoming components, zero in silence. At default $g=1$ sampled values match exact translation of a nondispersive wave. This uses the [one-cell-per-step condition in one dimension](https://eecs.wsu.edu/~schneidj/ufdtd/chap6.pdf). In `Line::with_gain` the optional $g=\exp(-\alpha\Delta x)$ adds absorption without reflection. Over distance $d$ amplitude scales by $\exp(-\alpha d)$ and energy by $\exp(-2\alpha d)$. Plane waves carry neither a point-source inverse-square law nor a common post-emission lifetime.

Use the relation of electric and magnetic fields to [electromagnetic energy and the Poynting vector](https://openstax.org/books/university-physics-volume-2/pages/16-3-energy-carried-by-electromagnetic-waves). Normalize electric field by $E_0$, energy density by $\epsilon E_0^2$ and flux by $c\epsilon E_0^2$.

$$
\begin{aligned}
\mathbf E&=\mathbf R+\mathbf L,\qquad c\mathbf B=\hat x\times(\mathbf R-\mathbf L),\\
u&=(|\mathbf E|^2+|c\mathbf B|^2)/2=|\mathbf R|^2+|\mathbf L|^2,\\
S_x&=|\mathbf R|^2-|\mathbf L|^2.
\end{aligned}
$$

From opposite ends of 577 sites send six-period pulses of opposite sign under sine-squared windows. At $n=360$ (about 30.02 fs) the center has $E_y=0$, $cB_z=2$, $u=2$ and $S_x=0$. Magnetic energy survives an electric node. From source shutoff until the pulses reach the ends the sum of densities over all sites stays at 54 in normalized units. The [stepwise balance test at $n$](../../research/aether-optics/tests/light.rs) subtracts outgoing flow from the previous total, multiplies by $g^2$, adds injected light at both ends and checks the result.

### An observer joining later

In experiment 02 start at $n=360$ and measure the right-moving component $R_y=(E_y+cB_z)/2$ at two sites. At X (4.5 μm) the peak has already passed at $n=252$. At Y (9.9 μm) it first arrives at $n=468$. Dashed pre-join traces are experimental records unavailable to the observer. We do not assume a lone electric probe can recover direction.

A point input corresponds to [join test J8](VALIDATION.md#join). On a separate scale of one cell per 1 ms, observation at X from 50 ms detects at 100 ms. Starting at 150 ms gives zero at X and one at Y at 200 ms. Another test splits the same line into two domains. Synchronously exchanging the previous boundary values reproduces the single-domain solution. Both are in-process checks without network clocks or rejoining.

## 03 Waves spreading from aperture edges and interference fringes

In the [two-dimensional medium](../../research/aether-optics/src/plane.rs) call the component $E_z$ of a field uniform along $z$ by the name $F$. Advance the wave equation with centered differences in space and time.

$$
\frac{\partial^2 F}{\partial t^2}=c^2\left(\frac{\partial^2 F}{\partial x^2}+\frac{\partial^2 F}{\partial y^2}\right)
$$

$$
F^{n+1}_{ij}=2F^n_{ij}-F^{n-1}_{ij}+s^2
\left(F^n_{i+1,j}+F^n_{i-1,j}+F^n_{i,j+1}+F^n_{i,j-1}-4F^n_{ij}\right)
$$

Choose $s=c\Delta t/\Delta x=2/3$ inside the [two-dimensional stability bound](https://meep.readthedocs.io/en/master/Scheme_User_Interface/) $s\le1/\sqrt{2}$. All sites read the same previous time. Use 32 cells per wavelength and 48 steps per period over $0\le x/\lambda\le30$ and $-28\le y/\lambda\le28$. Store two time layers on 961 × 1,793 points and advance 1,344 times. Numerical dispersion in this scheme makes the first nonzero grid sample unsuitable for measuring light speed.

The [apertures](../../research/aether-optics/src/bin/light_lab/slits.rs) on the left edge at $y=\pm3\lambda$ have width $2\lambda$. For offset $r$ from center use amplitude $\cos^2(\pi r/(2\lambda))$ within $|r|<\lambda$ and zero outside. Ramp up smoothly over two periods. Prescribing the field on the aperture plane excludes screen material, thickness and reflection on the incident side.

- **Boundaries.** Fix the electric field at zero on the other three edges. Display $0\le x/\lambda\le16$ and $|y|/\lambda\le8$. Shortest grid paths for returning reflections are at least $60-16=44$ wavelengths from the right and $56-4-8=44$ wavelengths from top and bottom. Even the fastest discrete influence at one cell per step travels only 42 wavelengths in 28 periods. Longer runs require more space.
- **Comparison.** Sum or subtract the upper-aperture solution and its vertical reflection for in-phase and opposed fields. Combine before squaring at each instant. Check against independent simultaneous excitation on a coarse grid. Observe at $x=16\lambda$ over the last four periods with an ideal electric probe. Local mean square and net energy flow through the plane are distinct measurements.
- **Display.** Subsample to eight cells per wavelength and eight frames per period. Encode signed square roots in eight bits. The still shows mean square and the moving display shows instantaneous electric field. The right curve always records the final four periods. CSVs and test decisions use double precision.

Central readings are 0.02478925 with one aperture, 0.09915702 in phase and 0 in opposition. Symmetry and linearity force central ratios 1, 4 and 0. Check spatial accuracy separately. [Far-field double-slit theory](https://openstax.org/books/university-physics-volume-3/pages/4-3-double-slit-diffraction) $d\sin\theta=\lambda/2$ puts the first minimum near $16\tan(\arcsin(1/12))\simeq1.338$ wavelengths. Finite width, nonuniform drive and finite range limit this approximation.

### Resolution checks

For [comparison to an analytical solution](../../research/aether-optics/tests/plane.rs) use a smooth two-period pulse uniform along $y$. After two periods compare the central row with the input delayed by $x/c$. At 12, 24 and 48 cells per wavelength RMS electric field errors are 0.02598737, 0.00633203 and 0.00157215. Halving spacing nearly quarters error.

For in-phase apertures compare mean square at all shared positions of the coarser grid. These `screen_refinement` results hold time, aperture width and screen position fixed.

| Cells per wavelength | Central mean square | First minimum from center (wavelengths) | RMS difference to next grid |
| ---: | ---: | ---: | ---: |
| 16 | 0.098475635 | 1.375000 | 0.002177297 |
| 32 | 0.099157019 | 1.375000 | 0.000537913 |
| 64 | 0.099321049 | 1.359375 | — |

We chose 32 cells as standard. At 16 the difference from the next grid exceeds the provisional tolerance of 0.001. At 32 it falls below the tolerance. The RMS difference ratio 4.0477 also exceeds the test minimum of 3. Differences between grids give no rigorous upper bound on continuum error. Minimum positions remain limited by the grid spacing used to find local minima.

## 04 Counting light as points

Distinguish the propagating field from detection events. Following a [semiclassical photodetection model](https://ocw.mit.edu/courses/6-453-quantum-optical-communication-fall-2016/f9cfc500b287e4531f4255f7e5adbfcd_MIT6_453F16_Lect19_Notes.pdf), fix total count $N$. For rows of equal area and sensitivity with response $Q_j$, draw each row index independently with probability

$$
p_j=\frac{Q_j}{\sum_k Q_k},\qquad
D_{\rm TV}=\frac12\sum_j |n_j/N-p_j|
$$

[Detection positions](../../research/aether-optics/src/bin/light_lab/detections.rs) use a fixed pseudorandom seed and a cumulative distribution. Depth $z$, assumed uniform in the calculation, gives uniform horizontal display positions. CSV `z_bin_16bit` ranges from 0 to 65,535. Row zero is the first data row of `screen.csv`. All three conditions use common random draws. The slider selects how much of the same sequence to display from its beginning.

On the in-phase standard grid, 256 hits give $D_{\rm TV}=0.5110$ and 32,768 give 0.0444. In opposition the central row still has zero hits after 32,768. This illustrates samples approaching the assigned distribution. It offers no independent validation of a theory of light. Fixed counts prevent comparison of total brightness or waiting times. Individual photon paths, aperture identity, quantum correlations and detector back reaction remain unspecified.

## 05 Looking for a rest frame from inside

Use a [moving apparatus](../../research/aether-optics/src/bin/light_lab/drift.rs). Only this exercise replaces the field grid with geometric intersections of endpoints and light traveling at $c$. Both arms have rest length $L$. The apparatus moves uniformly toward $+x$ at $v=\beta c$. Measure distance in $L$ and time in $L/c$. For the relative vector $\mathbf d$ from departure point to target at the start of each leg, travel time is the positive solution of

$$
|\mathbf d+(\beta t,0)|=t
$$

At departure and turnaround choose the direction that intercepts the moving target. Solve all four legs individually without supplying any time difference. Compare to the closed forms for [parallel and perpendicular round trips](https://courses.grainger.illinois.edu/phys419/fa2017/Lecture11_SpaceTimeAndSimultaneity.pdf). For a parallel arm of length $aL$ we have

$$
t_{\parallel}=\frac{2a}{1-\beta^2},\qquad
t_{\perp}=\frac{2}{\sqrt{1-\beta^2}} .
$$

| Assumption | $\beta$ | $a$ | Parallel round trip | Perpendicular round trip | Difference |
| --- | ---: | ---: | ---: | ---: | ---: |
| At rest | 0 | 1 | 2 | 2 | 0 |
| Fixed length | 0.6 | 1 | 3.125 | 2.5 | 0.625 |
| Contraction only along motion | 0.6 | 0.8 | 2.5 | 2.5 | 0 |

In the final control impose $a=\sqrt{1-\beta^2}$ to compare the [historical hypothesis of length change along motion](https://sites.pitt.edu/~jdnorton/teaching/Einstein_graduate/pdfs/Lorentz%20Versuch%20Wikisource%20translation.pdf#page=175). Omit clock dilation, apparatus material properties, mirror details and the rest of Lorentz's theory. The displayed clock belongs to the medium. **Equal round trips in this experiment leave the existence of a preferred rest frame undecidable for the internal observer.**

A test also inserts the original paper's $L/\lambda\simeq2\times10^7,\ \beta\simeq10^{-4}$. Rotating the fixed-length model by 90 degrees predicts a shift near 0.4 fringes. The 1887 paper reports no displacement of that expected magnitude.

### Holding the laboratory fixed and moving the aether

In [aether wind and interferometry](WIND.md) a medium with material properties moves opposite to the apparatus in experiment 05. Check agreement of each outward and return leg. Rust examples cover 16 headings, the published 1887 data, wave reflections along short arms and individual photon detection times.

## Communication and open questions

| Optical observable | Relation to communication |
| --- | --- |
| Field sign, polarization, phase and finite speed | Unavailable from `aether-core` channel names, hop count or holding time alone |
| Saturation, projection and detection probability | Observers in the same field can receive different readings. Passive observation preserves the medium's record |
| Aperture interference and crossing waves | Queue suppression by `Field::admit` and a local electric-field zero are distinct operations |
| An observer arriving after emission | Sender and receiver need no temporal overlap. The medium must keep its current state and clock |

The [heterogeneous material experiment](MATERIALS.md) independently changes density and shear modulus and checks energy balance between reflection and transmission. Anisotropy, a second polarization and frequency-dependent response remain open here. In communication applications a failure to detect a field establishes neither data erasure nor secrecy.
