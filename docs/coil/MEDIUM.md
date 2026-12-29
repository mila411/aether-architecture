# One initial condition and a moving road

[Coil](README.md) · [Plan](PROTOCOL.md) · [Equations of motion](../../research/aether-coil/src/lib.rs) · [Weak illumination](RETURN.md)

## The inheritance

Maxwell's [discussion of radiation pressure, arts. 792–793](https://en.wikisource.org/wiki/A_Treatise_on_Electricity_and_Magnetism/Part_IV/Chapter_XX) is a reason to ask where the recoil goes. The feedback between radiation pressure and path length has a modern counterpart in [Marquardt and Girvin's account of optomechanics](https://physics.aps.org/articles/v2/40). Neither supplies Coil's geometry or predicts these measurements.

[Drum](../drum/MEDIUM.md) gave us an elastic medium and a pressure law. Coil keeps its units. Two elastic characteristics travel at speed 1 on each of two skins of circumference 16. The optical speed is $c=8$. Positions are cell centres. A step and an elastic cell both have size $h=1/n$. The front meets light on two half-unit patches centred on $-4$ and $+4$. The back meets the front only through a passive strip at $|x|<1$.

A single positive sheet is already in motion at the first section. Its leading plane occupies the entrance at A. Later planes occupy successive cells of the incoming arm. For $W=1/2$ the two local coordinates are $X,T\in(0,W)$ and

$$
f(s)=\frac{1-\cos(2\pi s/W)}{W},\qquad
e_{ij}=E h^2 f(X_i)f(T_j).
$$

The implementation squares a pressure amplitude proportional to $\cos(2\pi(s-1/4))$ in each coordinate. $T$ names depth in the initial field divided by speed. Removing the original lamp immediately changes nothing. The charge to a source of mass 8, including its opposite momentum, is $E+E^2/(16c^2)$. At $E=1/4$ this is $0.25006103515625$. We track the optical $E$ inside the apparatus. The free launch block never returns.

The primary run uses independent samples in both halves. An [additional control](symmetry.csv) reflects samples from the first spatial half to the second, optionally multiplying the two **energies** by $1-b$ and $1+b$. None of those choices accompanies the travelling field.

## The road

| Passage from A to B | Optical direction | Resting duration |
|---|---|---:|
| Half-turn on the front at A | $+z$ to $-z$ | $1/4$ |
| First arm | $-z$ | $L_A/c$ |
| First bend | $-z$ to $+x$ | $1/8$ |
| Transverse flight | $+x$ | $8/c$ |
| Second bend | $+x$ to $-z$ | $1/8$ |
| Second arm | $-z$ | $L_B/c$ |

The resting interval between face entrances is $T_0=1.5+(L_A+L_B)/8$. At B a half-turn takes the light from $-z$ to $+z$. It takes the reverse road through the same bodies. The two arms retain their lengths in material coordinates. The outer axial ends are identified periodically. A straight ray moving monotonically down a flat laboratory drawing could never visit these faces in this order. A material coordinate through a turn also supplies the angular schedule. The wave does no searching for the road.

Three controls separate effects. **Fixed** records the reactions of ideal external supports with zero kinetic price. **Material** gives each guide a mass and pays for its recoil while holding the flight distance fixed in material coordinates. **Free** additionally lets the moving horizontal endpoints set that flight. Vertical recoil still costs momentum and energy. Its displacement does not alter the axial arm lengths. The guides are rigid across an illuminated plane. No rotational inertia, bending of an entire optical fibre or three-dimensional embedding is inferred.

## A finite turn

For a guide moving with midpoint velocity $v$ and an incoming slice of energy $e$, let $u,w$ be the incoming and outgoing unit directions on this step. The step gives the body momentum $J=(eu-e'w)/c$ and work $v\cdot J=e-e'$. Consequently

$$
e'=e\frac{c-u\cdot v}{c-w\cdot v},\qquad
v=\frac{P_{\rm old}+\tfrac12\sum J}{M}.
$$

All occupied angles, transverse sites and directions on that body share **one** midpoint. A contact lasting $1/8$ rotates the direction uniformly through a quarter turn. Momentum is transferred even when the price happens to be very small. The calculation bounds the midpoint iteration on $|v|<c/2$. On that ball the ratio is at most 3 and the Lipschitz constant of the midpoint map is at most $4\sum e/(Mc^2)$. [The code](../../research/aether-coil/src/corner.rs) rejects an unresolved contact.

At the two illuminated patches the body is one local piece of the skin, of mass $h$. Only the normal momentum is resolved there. Use the same formula with the scalar projections $\mu_j=\pm\cos(\pi j/m)$, $m=n/4$. The signed normal impulse per unit length is

$$
q=\frac{1}{h}\sum_j e_j\frac{\mu_j-\mu_{j+1}}{c-\mu_{j+1}v},
\qquad v=R+L+q/2.
$$

A kick adds $q/2$ to both elastic characteristics. Then $R$ shifts right and $L$ left by one cell. Each skin stores $h\sum(R^2+L^2)$ and carries $h\sum(R+L)$. The body at a corner carries both momentum components. In a face the unresolved transverse projection is absent by construction. The scalar law retains the axial recoil of Drum. The one-sign optical energy representation cannot answer a question about phase cancellation between independent sources.

## No appointment with a moving end

[The moving span](../../research/aether-coil/src/pipe.rs) stores the energies and widths of successive slabs. For a direction of travel, project the two velocities along that direction. In one step the leaving endpoint makes a slab of width $1-v_{\rm leave}/c$ and the catching endpoint removes width $1-v_{\rm catch}/c$, measured in units of $ch$. Initially the empty width is $n$. The receiving end can cross several slabs or only part of one. Use just the intersected fraction of each. These portions occupy disjoint intervals of a single step. They are rebinned together at the next turn. This operation conserves energy and can broaden the profile numerically.

Integrating the two midpoint velocities gives displacements $s_0,s_1$. The total physical span is independently required to equal $8+s_1-s_0$. Opposite directions have separate fields. There is no queue of deadlines, particle identity or generation number. Every optical slice is somewhere on every section. The measurements label visits by uninterrupted positive flux at a face. An entrance is sampled on the old section, a departure belongs to the step just completed.

An optional tap lets a fixed fraction out parallel to the departing light at either face. For the [finite entrance](APERTURE.md) an axial arrival misses a fraction

$$
\operatorname{clamp}\left((|s_i|-a)/b,0,1\right).
$$

That share continues straight. It never turns and never pushes the bend. This is a local overlap in an unresolved transverse coordinate, with clearance $a$ and edge width $b$. The horizontal entrances stay coupled. Only **Free** integrates the slip. At no point does a body count how often a ray has visited.

## The work port

The strip never sees optical pressure directly. For a relative front-to-back speed $u$ immediately before the kick, let

$$
\lambda=\frac{\gamma h}{1+\gamma h},\qquad
j=\lambda\,\mathrm{sgn}(u)\max(|u|-y,0).
$$

The front loses impulse density $j$, the back gains it. Their energy difference before and after the kick is $h j(u-j)\ge0$. The load takes this work out of the model. It has no stored decision about the next transfer. A work episode is an externally counted run of positive transfers bounded by idle samples. Always distinguish a nominal sub-resolution debit from a resolved change in the stored state. [The tail](TAIL.md) makes that difference measurable.

The numerical laboratory still supplies a common step, a grid, facing normals, an initial shape and an observation cut. Work leaves through a non-radiating load. These are remaining assumptions of the experiment.
