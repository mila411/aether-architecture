# Foam · The local experiment

[Question](PROTOCOL.md) · [Research note](../notes/ETHER_FOAM.md) · [Implementation](../../research/aether-foam/src/lib.rs) · [Transport](../../research/aether-foam/src/water.rs)

## A boundary between borrowing and invention

Huygens used the concurrence of disturbances to explain how a wavefront advances. He also discussed light crossing light without interrupting its passage in [*Treatise on Light*, chapter I](https://www.gutenberg.org/files/14725/14725-h/14725-h.htm). Here the two travelling quantities are **mechanical remnants**. We deliberately let their coincidence feed an optical loss. In [*A Treatise on Electricity and Magnetism*, §792](https://en.wikisource.org/wiki/A_Treatise_on_Electricity_and_Magnetism/Part_IV/Chapter_XX), Maxwell relates stresses in a travelling electromagnetic wave to a pressure along propagation. That motivates allowing light to push. Our finite pressure rotation comes from [Shoal](../shoal/FIELD.md). Two travelling components as a computational representation have a modern analogue in [Julius O. Smith III, *Digital Waveguides*](https://dsprelated.com/freebooks/pasp/Digital_Waveguides.html).

We supply the rest. In particular no historical result gives us an overlap law for a receiver, an ejection threshold, an elastic refund or a criterion for knowing the past. All units are internal to the experiment. The construction makes no claim about a medium in nature.

## What can persist

At each site the complete evolving state is a pair of signed amplitudes `(r,l)`. Define velocity v, strain s and energy M by

```text
v = r + l                  s = r − l
M = v² + s² = 2(r² + l²)
```

There is no distinguished receiver object. In this material an encounter makes a receiver if **after pressure** both components are nonzero and the conversion coefficient α is positive. The encounter can emit then and there. Once the components part there is no receiver attached to either of them. The constitutive ability to receive remains at every site. This is a deliberately weak operational definition of an observer. Identity, reporting, consciousness and perception of elapsed time do not follow from it.

The laboratory looks for at least two successive contacts with zero such sites everywhere. It separately checks whether the later site ever radiated. Neither test is part of the material. Distinguish both from lack of incident light, a zero odd component, a failed payment and a small floating-point tail. No energy cutoff defines extinction. The principal dark interval follows from disjoint finite supports in exact arithmetic.

## Pressure, emission and expenditure

Let E be the squared norm of the incident optical vector X. Write p = ±1/8 for the two faces. Changing the sign of a lamp argument selects a face. It changes the sign of the pressure coupling. It does not reverse the optical carrier phase.

```text
c = (1 − p² E)/(1 + p² E)          k = 2p/(1 + p² E)
v' = c v + k E                     reflected = (c − k v) X
s' = s                             r',l' = (v' ± s')/2
```

Because c² + k² E = 1, the reflected energy plus M' equals E + M. In code, adding half the velocity change to each component preserves the motion exactly at zero input.

```text
g = 2 r' l' / (r'² + l'²)         g = 0 at rest
f = α g²                           α = 1/2 unless changed
Y = √(α/2) g (v', s')              even and odd signed outputs
```

The two faces each receive a field Y with energy f M'/2. The even coordinate survives exchanging r and l. The odd one changes sign. The strain mode can distinguish a cold flash from light arriving on a lone travelling component. One exit leaves the calculation. At the other, select either the odd component alone or both components. Let A be the squared norm of the selected vector P. A connected load can eject **one** unit mass if A ≥ W.

```text
work J  = W if paid, otherwise 0
velocity of departing mass = √(2W/A) P when paid
recoil R = η (A − W) if paid, otherwise 0
dump D = |Y|² − J − R
(r'',l'') = √(1 − f + R/M') (r',l')       for M' > 0
```

The ejection is a physical output defined by its kinetic energy, with axes in the mode plane. It leaves the system immediately. The paid action returns only a share of its excess energy to the existing mechanical modes. An unattached load loses its entire half to absorption. A connected load with η = 0 can do exactly the same thing to the medium while ejecting a mass. This choice of termination matters. We have imposed no conservation law for the total vector momentum of a mount, sheet and ejected masses.

```text
M + E = |reflected|² + |Y|² + J + D + M''
M''   = (1 − f) M' + R
```

Only one free optical exit is added to the ledger as `emitted`. Counting the other again or adding recoil to expenditure counts the same energy twice. The work variables are event outputs and measurements. There is no store of available work inside a site.

## What the lattice supplies

First translate r'' by +2 and l'' by −2. Then average each translated amplitude with weights `[d, 1−2d, d]` at offsets −1, 0, +1. The standard d is 1/8. The possible steps are 1, 2 and 3 in a single direction. Thus after a point flash the two supports move strictly apart. The control with stride 1 admits zero displacement. For d > 0 a small component can then remain. The discontinuous change in the extinction test is a property of the transport rule.

The mixer reduces energy by the weighted variance. For incoming samples x, y, z and energy norm M, the heat booked at the site is

```text
d (1−2d) [M(x−y) + M(y−z)] + d² M(x−z).
```

A ring wraps both operations. An open edge drops outgoing translated motion and uses a zero outside sample when mixing. The edge also loses d times the energy of the translated end sample. The two losses form `escaped`. Across live strips the adjacent worker supplies three travelling values on each incoming side, enough for the shift and its averaging stencil. No particle, light buffer or record of an action travels across a seam.

With no subsequent input, M summed over the sheet cannot rise. For α = 1/2, any one offer is at most a quarter of that sum. Once this upper bound is strictly below W, no further mass can leave without new energy. This sufficient bound says nothing about the extinction of receivers. Even without it the number of equally priced jobs is at most the energy supplied divided by W. We pay heat and edge losses irreversibly. Neither can be read back. In these tables the alternative to dissipation is motion, never a separately addressable memory.

## What the apparatus still knows

A site receives the incident beam, its load connection, the two local amplitudes and the material constants. The experimenter provides a lattice, a preferred time step, directions, launch geometry, schedule, available unit masses, cost and a choice of modes. Observation of the outgoing exit carries a cost already accounted for by the conversion. The diagnostics that read state and compare histories are external. The terms *receipt* and *job* refer to evidence about local ejections. They imply no message identifier, ownership or delivery guarantee.
