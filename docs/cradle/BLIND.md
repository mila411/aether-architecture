# Five readings, two creditors

[Try it before looking](index.html#five) · [Direct records](blind.csv) · [Initial states](initial.csv)

Stand at the hand. At times 0, 4, 8, 12 and 16 you receive B, its speed, X and the probe speed. Take them to six decimal places. In the two supplied worlds all twenty numbers agree. In one, the receiver side gains **1.721205**. In the other, it loses **1.721205**. The largest departure in a sampled coordinate before rounding is `3.56 × 10⁻¹⁵` or less. Between those dates it reaches **0.894884**. The [tick account](SIGHT.md) recovers both directions when given the missing records.

## How to prepare a counterexample

We selected this pair on the energy-20 shell to exhibit a large difference. The later ensemble test asks how often a related operation can reverse the payment.

Let T advance one tick. Centre the movie at H = 256 ticks. At the midpoint take states `x = (e,o)` and `y = (e,−o)` with e the strain vector and o the momenta. In this paragraph coordinates are grouped by parity under velocity reversal. Start the movies by taking each state back H ticks. In mechanical time they are reversals of one another. For each of the four local probes and each sampled offset t from the midpoint, pull its row back by t and restrict it to the momenta. Pick o perpendicular to all these rows. The signed-offset constraints coincide up to sign by reversibility.

At the positive end write the receiver reading as `A e + D o`. At the negative end its energy equals that of `A e − D o`. Subtracting gives

~~~text
W(x) = 2 (A e) · (D o) = −W(y)
~~~

[The search](../../research/aether-cradle/examples/cradle_blind.rs) projects each of the four rows of D away from the measured span. It normalizes a residual o and, when the cross term survives, aligns e with `Aᵀ D o`. It keeps the best of these four trials and gives the two parts ten units each. Modified Gram–Schmidt is repeated and directions shorter than `10⁻¹⁰` are discarded. A nearly vanishing trial still gets replayed. No conclusion about rank or optimum follows from that threshold.

| Interval | Records including endpoints | Witness, magnitude of W |
|---:|---:|---:|
| 1 | 17 | below printed precision |
| 2 | 9 | 0.121432 |
| 4 | 5 | 1.721205 |
| 8 | 3 | 3.634036 |
| 16 | 2 | 9.977661 |

These rows use **different preparations**. There is no claimed sharp sampling limit. [cadence.csv](cadence.csv) varies both the observed channels and the grid. Taking exactly the five-reading preparation to 256 ticks per unit breaks the match by 0.006689. Refitting to that grid gives another pair with payments ±1.731332. The construction survives refinement. The selected states depend on the step.

## An involution on the thermal ensemble

A matched pair designed to carry a large transfer might be unrepresentative. [Partners](../../research/aether-cradle/examples/blind/partners.rs) instead take an unconstrained thermal draw at the midpoint. Let Q project onto the momentum components invisible at all sample times. Replace o by `o − 2Qo`, keeping e fixed. This is an orthogonal involution. It preserves the uniform law and the observations. Work changes by `−4(A e)·(D Qo)`.

For the written test also protect the original launch component. Add the momentum part of `Tᴴ e_launch` to the measured span **before** drawing. The exact boost computed at the beginning is then identical in both preparations. Add its propagated motion to each midpoint. The warm law is preserved before that boost. The written laws are consequently matched as well. This procedure needs the dynamical law and the laboratory's preparation apparatus. The observer receives no reflected copy.

| Number of dates | No writing, opposite work | Like 20, opposite work | Like 20, opposite effect of writing |
|---:|---:|---:|---:|
| 17 | 0 | 0 | 0 |
| 9 | 1,570 | 844 | 221 |
| 5 | 9,162 | 4,143 | 2,506 |
| 3 | 19,406 | 7,363 | 5,093 |
| 2 | 37,034 | 15,130 | 8,301 |

Each entry counts qualifying pairs in 65,536 draws at the stated cadence. Rows share seeds. To qualify, the two signs must be opposed and both magnitudes larger than `10⁻⁹`. The original readings must also stay at least `10⁻¹⁰` away from every rounding edge at a quantum of `10⁻⁶`. The largest estimated change induced by projection is below `10⁻¹¹` in every row. Selected pairs are replayed directly. [All sign changes and margin checks](partners.csv)

Any rule receiving just the same rounded record must return the same decision distribution. On opposite signs its two error probabilities sum to at least one if it must decide. With an equal choice between partners, the five-date written sample alone therefore forces at least `4143/(2 × 65536) ≈ 3.16%` errors on that finite paired set. For the unwritten set the corresponding number is 6.99%. An observer may abstain. The count concerns this pairing. Unrelated worlds and the optimal error of a classifier are different experiments. Exact algebra explains the symmetry. The sampled counts estimate how often this particular operation can exploit it.

The direction of a payment, the name of the paying body and the contribution of a particular writing are three separate questions. Even the full calibrated port record settles only the first in general.
