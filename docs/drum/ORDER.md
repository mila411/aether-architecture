# When brightness remembers order

[Drum](README.md) · [Try the detector](index.html#order) · [The medium](MEDIUM.md) · [Reverse incidence](ANTIPODES.md)

## What is visible

Cut the ring at $x=\pm8$. Give the left port all the light released at $x<0$ and the right port the rest. Point two equal spots at $x=-1,+1$ from the same side and take away the load. A positive delay $g$ means the left spot lights first. Each has energy $E$ and the same orientation. The port reader receives only the two integrated energies. The laboratory has the complete signed field and its timing.

For a quarter dose and 64 sites per unit, [order.csv](order.csv) gives the following values. The detector rounds each port to the nearest multiple of $2^{-24}$ before comparing them.

| Delay | Left minus right | Brighter port after rounding |
| ---: | ---: | --- |
| 0 | 0 | tie |
| 0.75 | 0 | tie |
| 1 | $7.15\times10^{-11}$ | tie |
| 1.5 | 0.0001459072 | L |
| 2 | 0.003754537949 | L |
| 2.5 | 0.0001457031 | L |
| 3 | $7.12\times10^{-11}$ | tie |
| 3.25 | 0 | tie |
| 4 | 0 | tie |

The early arrival can pass through before any instruction from its neighbour reaches it. More surprisingly, a later arrival can **wait too long** for that instruction. The travelling impulse has already gone by. Equality of the port energies leaves the signed outgoing movies free to differ.

## A prediction from the skin alone

Consider one short unbonded passage at weak light. Translate the spatial footprint to $[0,W]$ with $W=1/2$. Let $f(t)=(1-\cos(2\pi t/W))/W$ on that interval and zero outside. It integrates to one. The temporal intensity has the same shape. A unit energy element of age $a$ gives pressure kernel $k(a)=-\mu'(a)/c$. For the cosine turn this is $\pi\sin(\pi a/\tau)/(c\tau)$ on $[0,\tau]$, with $\tau=1/4$.

The first-order drive is the product of the spatial intensity and the convolution of temporal intensity with $k$. Project it along either travelling characteristic. Up to translation the complete wave has velocity $E b/2$ with $b=f*f*k$. Its support has length $D=2W+\tau=1.25$. Define

$$
R(\delta)=\tfrac12\int b(u)b(u+\delta)\,du.
$$

Two travelling waves carry $E^2 R(0)$ after an isolated spot, to leading order. Only one reaches the other spot by the short route. The energy in the sum of the two right-going profiles has the cross term $E^2R(g-2)$. The first light has gone. The later light pays for that cross term. Thus, for $g>0$ before any long return,

$$
E_{\text{left}}-E_{\text{right}}=E^2R(g-2)+O(E^3).
$$

Reflection of the preparation exchanges the two ports. The two profiles overlap strictly for $0.75<g<3.25$. Autocorrelation is maximal at zero shift. The peak is therefore predicted at delay 2. This argument uses disjoint optical footprints and a resting free skin. It gives no order rule for arbitrary overlapping or unequal fields.

The [continuum calculation](../../research/aether-drum/examples/drum_acoustic.rs) evaluates the projection independently. With $\omega=\pi/\tau$ and $z=\omega\min(t,D-t)$, let $F(z)=0$ at $z\le0$ and

$$
F(z)=z+((z^2-15)\sin z+7z\cos z)/8
$$

otherwise. On the support, $b(t)=[F(z)+F(z-\pi)-2F(z-2\pi)]/(cW^2\omega)$. The primitive comes from convolving two copies of $1-\cos z$ with $\sin z$ and truncating their supports. The [14-delay check](weak.csv) integrates the product and compares it to a piecewise integral at whole quarter-unit lags. It gives $R(0)=0.0625166915154$.

## Finite lattice and finite dose

There are $n/2$ spatial cells, $n/2$ entrance planes and $n/4$ turning cells per spot. The discrete projection has $5n/4-2$ samples. For integer delay steps, two such profiles can overlap at separations up to $5n/4-3$ steps. On the short route the range is therefore $0.75+3h\le g\le3.25-3h$. Very small overlaps may still be below floating point or detector resolution.

[The sampled projection](../../research/aether-drum/examples/drum_characteristics.rs) convolves normalized cell weights and exact turn increments. It computes no recoil and reads no data from the nonlinear solver. With $q$ the resulting vector it predicts $R_h(jh)=(n/2)\sum_i q_i q_{i+j}$. At delay 2, [refinement.csv](refinement.csv) and [characteristics.csv](characteristics.csv) separate these limits.

| Sites per unit | Weak prediction $R_h(0)$ | Measured difference divided by $E^2$, $E=1/1024$ |
| ---: | ---: | ---: |
| 16 | 0.06201159 | 0.06200194 |
| 32 | 0.06239207 | 0.06238230 |
| 64 | 0.06248563 | 0.06247584 |
| 128 | 0.06250893 | 0.06249913 |
| 256 | 0.06251475 | 0.06250495 |
| 512 | 0.06251621 | 0.06250640 |

At 512 sites with $E=1/4$ the scaled result is still 0.06010084. Taking the grid spacing to zero at a fixed dose leaves a finite recoil correction.

## More than one road

On a ring, add the contributions at distances $d$ and $L-d$, repeated at whole circuits. At an antipode both count. For $L=16,d=2$, [the coarse scan](return.csv) detects order at delays 2, 14 and 18 among the even delays 2 through 24. Change the circumference to 12 and those hits move to 2, 10, 14 and 22. A single brightness difference cannot tell which way the evidence travelled.

For $n=128,E=1/4$, [routes.csv](routes.csv) gives 0.06009413 for the scaled cosine peak on an isolated path, 0.05700657 for the linear turn. At the antipodes on the 16-ring the two routes give 0.11930967 and 0.11321918 respectively. The nonlinear answer is close to twice the isolated result.

Across 830 **rows**, including repeat controls in four tables, both characteristic profiles miss on 317 occasions. In these rows the stored ports are equal. In all 513 remaining rows the earlier side has greater raw energy. Rounding to $2^{-12},2^{-24},2^{-36}$ hides 257, 83 and 26 of those differences. No probability law was placed over these preparations.

## The false inference

At $g=1.5$, reduce the earlier dose by a fraction 0.0005 and increase the other by the same fraction. The total energy is unchanged within rounding. The right port now wins by about $0.00009646$. Reversing incidence can also [reverse the result](ANTIPODES.md).

In the [Bellows control](bellows.csv), the later side wins on coupled faces at a normalized left lead of two. Uncoupling the faces gives a tie. The guides oppose one another, their contact time changes with the energy and the underlying bodies differ. We changed the sign of incidence alone **within Drum** to isolate its contribution. The old guide time unit and a unit of travel on the new skin have no shared calibration.
