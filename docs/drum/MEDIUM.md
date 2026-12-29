# One pressure at each place

[Drum](README.md) · [Plan](PROTOCOL.md) · [What the observer sees](ORDER.md) · [Change the footprint](index.html#light)

## What came from the literature

Huygens asks how waves in a common medium can pass through one another in [*Treatise on Light*, chapter I](https://www.gutenberg.org/files/14725/14725-h/14725-h.htm). Maxwell relates the energy density of a wave to normal pressure in [*A Treatise on Electricity and Magnetism*, vol. II, arts. 792–793](https://en.wikisource.org/wiki/A_Treatise_on_Electricity_and_Magnetism/Part_IV/Chapter_XX). A string can carry two travelling functions in opposite directions, as in [d’Alembert's representation](https://teaching.smp.uq.edu.au/scims/Appl_analysis/dalembert.html).

We borrow three questions. What passes through a crossing? Where does pressure act? How far can an impulse travel before a second illumination arrives? The following material, energy rule and optical turn are **digital hypotheses**. The historical sources supply no law for this particular reflector. A clocked ring with two speeds has a supplied rest frame.

## The old capacity to push

In [Bellows](../bellows/ORDER.md#one-mode-and-two) each incoming guide brought a separate force scale $F$. Repeat the [guide comparison](guides.csv) at rest with $F=1/2$ and two equal inputs $E=0.00024413689976654387$. At 512 steps per reference turn on the bound faces, one guide carrying $2E$ releases at $0.0003830117851$. Two coincident guides release at $0.0001913878248$. One guide carrying $2E$ with force scale $2F$ matches the two. A single guide carrying more energy alone changes the motion.

In [Drum](../../research/aether-drum/src/field.rs) a launch is a signed scalar field on a section of a bundle of parallel optical paths. There is one value at each place and optical depth. No source index, pulse count or guide strength survives launch. The material still supplies a path at each site and a prescribed direction profile through the depth.

## Preparing one field

Use material coordinate $x$ on a ring of length $L$ and a free flight coordinate $z$ measured in units of optical travel time. For $n$ sites per unit, $h=1/n$ is both the spatial and temporal step. Position and initial flight distance are sampled at midpoints, $x_i=(i+1/2)h-L/2$ and $c z_j=c(j+1/2)h$, with $c=8$. All of the preparation is specified before its first sample enters. The incident plane for kick $j$ is the next free flight cell. It is consumed once.

A spot at $x_0$ starting at $z_0$ contributes

$$
A(x,z)=a B_w(x-x_0)B_d(z-z_0-d/2),\qquad
B_w(u)=\sqrt{2/w}\cos(\pi u/w)\quad (|u|<w/2).
$$

Use the shortest distance on the ring and zero outside the support. The usual $w=d=1/2$ gives raised cosine intensity. The squared amplitude of an isolated normalized spot integrates to $a^2$. At a sample, sum **signed amplitudes** first. Store $U=\sqrt h\sum A$, with energy per unit length $U^2$. A missing cell is zero. There is no polarization, continuous carrier phase or transverse diffraction.

The whole field costs $Q=h\sum U^2$ in light. An initially still source of mass 8 takes momentum $-Q/c$. Its recoil costs $Q^2/1024$. This source then leaves the experiment. Each additional launch pays again. The shutter and the means of preparing the shape are external. Opposite equal contributions at coincident samples prepare darkness at zero price. This describes a specification of one field. It cannot dispose of the energy of two already powered lamps.

[overlap.csv](overlap.csv) varies distance, delay and sign. At equal amplitudes, exact coincidence gives $Q=1$ or $0$ for two nominal quarter doses. At distance zero and delay $1/8$, the negative combination still carries $0.1221144327$. The `price` control rescales the net field before payment to target $Q=1/2$ within floating point error. A vanishing field cannot be rescaled.

[matched.csv](matched.csv) removes the last rounding ambiguity from the comparison of prices. Use a half-unit rectangular exposure. All four shapes use the **same computed charge triple** within each mesh. At $n=64$ the price is exactly $0.500244140625$ and the recoil is $-0.0625$.

| Footprint | Lit sites per plane | Amplitude | Elastic energy at 1 |
| --- | ---: | ---: | ---: |
| Unit width | 64 | 1 | 0.006343346731 |
| Quarter width | 16 | 2 | 0.012103241685 |
| Two half widths centred at ±1 | 64 | 1 | 0.004996361893 |
| One site in four on each half of a unit | 16 | 2 | 0.006724519242 |

The last microstructure changes when the lattice is refined. The sequence tests how that preparation depends on the mesh. The [identity comparison](identity.csv) separates another question. A signed field $A$, its binary sum $A/2+A/2$ and $2A-A$ give identical input, motion, work and output samples. Reversing the sign on just one disjoint spot changes 256 signed output samples, while every compared skin value, push and transfer agrees.

## Motion along the strip

Two periodic skins have unit linear mass density and unit wave speed. Each [skin](../../research/aether-drum/src/drum.rs) holds right and left characteristics $R,S$. Its normal speed is $R+S$, its slope $S-R$, its elastic plus kinetic energy density $R^2+S^2$. The conserved component of momentum is along the optical axis. The ring coordinate is transverse to that axis. Only strain and velocity matter. Absolute normal translation has been factored out.

An impulse $J$ per unit length adds $J/2$ to each characteristic. A right shift of one cell for $R$ and a left shift for $S$ then propagate the waves exactly at unit speed on the lattice. Periodic shifts preserve the momentum and energy sums. The material does not move the incident sampling grid. Transit is prescribed in material coordinates. No changing optical distance to a remote source is integrated here.

## The turn

There are $m=n/4$ steps through the [contact](../../research/aether-drum/src/contact.rs). At depth $j$, light with energy density $e_j=U_j^2$ has normal momentum $\mu_j e_j/c$. Set $\mu_j=\cos(\pi j/m)$ or use the control $1-2j/m$. The endpoints are $+1$ and $-1$. The prescribed turn time $1/4$ replaces Bellows' energy-dependent contact. The projection is a constitutive coefficient. No untracked transverse component is used to do work.

All depths at this position share one midpoint normal speed $v$. Insist that the momentum surrendered by a cell go to the surface, and that the work done on it be $vJ_j$. Eliminating the outgoing energy $e'_j=e_j-vJ_j$ gives

$$
J_j=\frac{e_j(\mu_j-\mu_{j+1})}{c-\mu_{j+1}v},\qquad
U'_{j+1}=U_j\sqrt{\frac{c-\mu_j v}{c-\mu_{j+1}v}}.
$$

Keep the sign. Advance the entire column together. The last value escapes once and never comes back. For a prescribed constant $v$ the factors telescope to the energy ratio $(c-v)/(c+v)$ for either profile. In a free exposure $v$ can change during each turn.

## The two skins share a load

Let $a,b$ now denote the incoming speeds of the front and back skins. With $J=\sum J_j$ the front receives $J-G$ and the back $G$. A local resistance of strength $\gamma$ yields beyond relative midpoint speed $y$. Set $\gamma=0$ outside its footprint. Eliminating the relative midpoint speed gives

$$
D=a-b+J/2,\quad
G=\frac{\gamma h}{1+\gamma h}\operatorname{sign}(D)\max(0,|D|-y),
\qquad v=a+(J-G)/2.
$$

There is one scalar solve per occupied site, including the load. The material has no branch that chooses which beam goes first. The two skins gain $vJ-(D-G)G$. The nonnegative residual $(D-G)G$ goes to a passive work port. The laboratory integrates it. It cannot enter a later force evaluation. No mechanism here recycles the load's dissipation.

Let $w=\sum e_j(\mu_j-\mu_{j+1})$. On $|v|\le c/2$ we have $0\le J\le2w/c$. The bridge changes by at most half the change in $J$. The midpoint update has Lipschitz bound $2w/c^2$. The solver accepts $w\le c^2/8$ and $\max(|a|,|b|)+w/c<c/2$. This maps the interval into itself with factor at most $1/4$. It returns an error outside this sector, on failed convergence or on an unclosed optical section. The [ledger checks](CHECKS.md) also run after the solve.

## What the lattice supplies

A finite site can carry arbitrarily many overlapping descriptions but only one amplitude per depth. During dark transport the parity of site plus step is invariant along either characteristic. The two characteristics, biased choice of normal, common kick, oriented strip, circumference and time step remain gifts of the laboratory. Refinement tests a family of such grids. All of them supply this structure.
