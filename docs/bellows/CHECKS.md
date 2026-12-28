# What could have produced the signal?

[Bellows](README.md) · [Initial plan](PROTOCOL.md) · [Table map](TABLES.md) · [Replay commands](README.md#reproduction)

We distinguish an identity of the equations, an estimate at the resolution of the calculation, and a coincidence at a particular detector. This matters most when the two arrivals are almost simultaneous.

## Two calculations of the turn

The [main solver](../../research/aether-bellows/src/motion.rs) advances positions, velocities and signed optical momenta in binary64. It evaluates all pressures, contacts and passive loads together at each of the four classical Runge–Kutta stages. Loss and work use the same quadrature. Each trial starts from the last accepted state. The solver looks for sign crossings of surface separation, optical momentum and material boundaries. It bisects a detected step 46 times, subject to a minimum advance of $10^{-8}$ of the trial step. It neither projects the state onto a balance nor assigns priority to a contact. Simultaneous forces need no tie convention.

An [independent calculation](../../research/aether-bellows/examples/bellows_audit.rs) uses the angles of the turns. During contact put $c\,d\,p=r\cos\theta$ and $Fs=r\sin\theta$, where $r$ is optical energy and $d$ denotes the incident sign. For face speed $v$,

$$
\dot\theta=F(c-dv\cos\theta)/r,\qquad
\dot r=-dFv\sin\theta.
$$

Entry and release are at angles zero and $\pi$. This solver uses centre and relative motion, two-stage implicit Gauss collocation, an iteration check and its own crossing search. It does not import the Cartesian code. Both calculations use the proposed energy law. Agreement checks the calculation and says nothing about its historical necessity.

The [comparison](../../tools/check_bellows.rs) covers four unloaded readers and six spacings per reader. Each cell below is the largest absolute difference across 24 preparations and, where applicable, both outlets. Time includes second entry and both exits. The final row reuses the finest polar run.

| Cartesian steps per $\tau$ | Polar steps per $\tau$ | Energy | Time | Loss |
|---:|---:|---:|---:|---:|
| 64 | 64 | 8.852e−12 | 3.152e−12 | 9.752e−15 |
| 128 | 128 | 5.840e−13 | 2.085e−13 | 6.643e−16 |
| 256 | 256 | 3.748e−14 | 1.498e−14 | 4.358e−17 |
| 512 | 256 | 2.374e−15 | 8.534e−16 | 3.817e−17 |

[Polar measurements](audit.csv) · [Cartesian measurements](cartesian.csv) · [Weak-light approximation](ORDER.md#a-weak-light-check)

The comparison does not cover the initially ringing mirror, the press, or the closed many-turn circuit. A tiny contrast in a different preparation cannot borrow the last row as its error bound. In particular, the [opposite-order preparation](ORDER.md#the-same-beginning-opposite-order) has a nonzero residual at a rounded starting speed. Its recorded tie refers to the detector. We also keep the unbracketed attempts.

## Forces and contacts

The symmetric triple has a [closed solution](CONTACT.md#a-collision-with-no-first-pair). An independent sum of two modes predicts when the load first comes within reach in the asymmetric triple. We vary the sign of a small initial gap, change stiffness and resolution, compare both serializations and remove the load. These controls matter because all three contact rules pass a balance check.

| Experiment | Steps per unit before subdivision | Worst absolute energy residual at each resolution |
|---|---|---|
| [Triple](trio.csv) | 2,048 · 8,192 | 1.41e−10 · 5.68e−13 |
| [Old landing](seated.csv) | 4,096 · 8,192 · 16,384 | 6.22e−13 · 3.99e−14 · 2.54e−15 |
| [Recess sweep](engage.csv) | 4,096 · 8,192 · 16,384 · 32,768 | 1.06e−11 · 1.19e−12 · 9.35e−14 · 6.77e−15 |
| [Short circuits](circuit.csv) | 8,192 · 16,384 | 5.80e−10 · 2.14e−11 |
| [Extended closed circuits](horizon.csv) | 32,768 | 1.52e−10 |

For any fixed preparation in the first four experiments, contact counts and counts of intervals of positive power agree at every listed resolution. On the short circuits the largest change in integrated work is $1.15\times10^{-10}$. The two extended cuts compare different durations at one resolution. Their last section is tested against a [sufficient escape condition](CONTACT.md#waiting-past-ten). Reaching a later numerical cut alone cannot settle a negative result.

The extension exposed a numerical problem. Updating a coordinate once for each of the four weighted slopes allowed the momentum residual to reach $5.64\times10^{-12}$ on the long runs, above our replay threshold. The solver now sums the increment before applying it and retains the rounding remainder of each accepted coordinate update by compensated addition. A trial cannot spend a discarded remainder. This bookkeeping is local to a call and ends at a restart. The longest runs now have maximum momentum residual $2.23\times10^{-16}$ or less. The two calculations differed in long-run work by less than $2.5\times10^{-14}$. Their event counts agreed.

## A stroke between samples

At rear stiffness 171.527, load drag $10^6$ and step $1/4096$ the load can begin and end a small stroke between two accepted samples with zero power. Counting positive endpoint samples gave a false zero while the quadrature already showed work. The [interval reader](../../research/aether-bellows/src/anvil.rs) also checks the bounding surfaces and the increase in integrated output. The [regression](../../research/aether-bellows/tests/material.rs) requires one delivery on three grids. The mechanical forces read none of these records.

This is a finite calculation. A bracket search can still miss two crossings of the same surface inside a step. A sampled maximum can miss an extremum. The time and force traces in the browser have additional decimation. Counts use the calculation before that decimation. No interval enclosure or universal uniqueness proof is claimed.

## What a replay checks

The generator writes into a new directory. The checker compares the header, row count, field count, row order and every cell of all 26 named tables. It checks exact discrete outcomes, explicit control columns, missing values and the sign of selected work columns. Absolute tolerances depend on the measured field. For example, most individual optical energies have a tolerance of $2\times10^{-14}$, and forces can differ by $2\times10^{-8}$. The checker then evaluates physical relations independently in the archived and regenerated directories. The replay bounds on columns `de` and `dp` are $8\times10^{-10}$ and $10^{-12}$. These rejection criteria apply only to this suite.

The [room tool](../../tools/bellows_room.rs) checks the projection of selected rows into the offline observatory. The [process tests](../../research/aether-bellows/tests/wires.rs) check the optical input boundary and refusal to launch on an invalid or missing decision. The [live trials](standby.csv) measure the cost of a real second input. The [plan](PROTOCOL.md) reports pilot information. The tuned depths, later cuts and choice of examples here remain exploratory. No random sample of media or estimate of real-world performance is intended.
