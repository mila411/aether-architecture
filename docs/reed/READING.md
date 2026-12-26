# Can one hand date two strokes?

[Reed](README.md) · [Two worlds](index.html#worlds) · [Reader](../../research/aether-reed/src/reader.rs) · [Pressure experiment](MATERIAL.md)

A first success is easy to overstate. One hand can undo the stretching of a common return. That puts two signals in order **at the entrance to the fold**. There is still a journey between each stroke and that entrance.

## The wrong pair

Write Δ = t_R − t_L for the two stroke dates in the medium. This is twice [Shuttle's normalized lag](../shuttle/HEAT.md) in this family. A positive sign means left first. Fit both operators with the correct U as a control.

The older reader uses one local stroke and one remote receipt. Its three clock taps supply a previous position Y₀ = (d₂+g d₃)/tap. Compare local intervals before and after the stroke from Y₀ to receipt. With F the fraction before the stroke and orientation +1 on the left, −1 on the right, the inferred lag is U minus orientation times (2F−1). This uses an unchanging clock round trip of two and an equal directional flight for clock and report. It can fail even with the mass motion integrated correctly.

At U = 21/64, n = 2,048 and 8,192 position marks per unit, both readers in `wrong` get the sign wrong. In `late` they disagree. Their clocks and travel meters are functioning in each case.

| [Half-split trials](optics.csv) | Actual Δ | Old left | Old right | New left | New right |
| --- | ---: | ---: | ---: | ---: | ---: |
| `wrong` | −0.016752509 | +0.009917146 | +0.006766137 | −0.016752508 | −0.016752509 |
| `late` | +0.000002539 | +0.024052815 | −0.024665811 | +0.000002539 | +0.000002539 |
| `loop` | −2.724023965 | — | −0.104699909 | −2.724032408 | −2.724032278 |
| `empty` | — | — | −0.104699909 | — | — |

All four columns of estimates here use **supplied drift**. The right-hand old estimate is identical in the last two rows, even though one experiment has no pair of strokes. The receipt it trusts is the energy shutter. The more recent reader requires two displacement crossings.

## A second mark

At the moving surface dedicate half of each report to its own sender. This reduces the available energy across the gap. Distinct ports receive the echo of the local stroke and the transmission of the other stroke. Each is marked by [travel](REED.md#what-counts). Observe both at **one end**. No clock readings are exchanged. The echo and transmission reaching the same hand at the same instant passed the same fold at the same instant. Their sources can be different.

For incident label q and gain J use the [retarded map](FLIGHT.md#meeting-a-moving-surface). From a local stroke on either end qᵢ = tᵢ+cᵢ. Record both arrival dates in right-source minus left-source order, even if time runs through the marks in the opposite order.

~~~text
qR − qL = Δ − U
rR − rL = qR − qL + z(qR) − z(qL)
~~~

The arrival difference includes the change in the guide. To remove it, sum received energies E and form A by weighting the travel of each beam by the square root of its received power fraction f. For each beam with instantaneous launch power B,

~~~text
dE = f J² B dr        dA = f J B dr        dE/dA = J .
~~~

The ratio also holds for the sums when illuminated. The two powers need never be equal. Measure the local interval dr with the mass at the same hand. From [its equation](FLIGHT.md#two-hands-without-a-shared-dial), with known impulse H,

~~~text
dr = M dX / (H + Y − X)
incident = ∫ from rL to rR (dE/dA) dr
Δ = incident + U .
~~~

The signed integral is the local result. Only the last line requires the asymmetry of the upstream halves. In `wrong` the two marks arrive about 0.344975 apart. The inferred incident gap on the left is −0.344877508. Adding 0.328125 recovers the observed sign. In `loop` the local interval changes by more than 0.11 under the same procedure.

The [separate reader process](../../research/aether-reed/src/main.rs) receives a first-arrival flag and columns Y, X, A and E. It integrates the polygonal path by the logarithmic mean and uses energy divided by weighted travel on each increment. Sampling is by Y, interpolated from the numerical motion. Missing endpoints, a stalled or reversed dial, or increments of travel or dose at most 10⁻¹⁴ cause a refusal. Even a successful reading could have missed an unilluminated portion **between marks**. A [test](../../research/aether-reed/tests/reader.rs) removes just one position and hides this failure. The reader has no proof of continuous illumination.

## Can the fold supply U?

The [pressure reader](../../research/aether-reed/src/pressure.rs) takes a second local trace from the stroke to its own echo. Assume an unextended return of one, a half split, known K and B_drag in delay units, a linear resistance and only the two measured reports pressing the slide. Hold both springs. Put the clock on a separate slide.

At the echo, z is local elapsed time since the stroke minus one. Carry it through the measured interval using dz = (1−J) dr, running back to the first arrival if necessary. Twice the weighted area rate is the total pressure I J. Thus each proposed α = (1+U)/2 gives the following residual.

~~~text
v = (1−J) / (J+α(1−J))
residual = 2 dA/dr − K z − B_drag v .
~~~

Integrate over the two arrivals. The derivative with respect to α is B_drag v². Require a zero bracket on [1/4,3/4], integrated change above 10⁻¹⁰ and at least eight resolved pieces. Bisect the signed integral. Record the absolute residual integral separately. A clamped fold gives no useful leverage. The [shared specimen](pressure.csv) with unmeasured clock pressure fails this fit on both sides at n = 2,048 and 8,192 marks. Failure of the fit alone does not identify the extra mode.

## Two materials

There is a more interesting failure than a refusal. Give each moving fold a passive resistance B_drag v/(1+εv). In the incident coordinate this becomes

~~~text
B_drag h / (1+(α+ε)h) .
~~~

The law sees **α+ε**. Increase U by δ and reduce ε by δ/2. Keep the left history fixed and shift the right history later by δ. Each input label q moves by δ/2. Each output r = q+1+z−cⱼ then returns to the old history at the left and the shifted history at the right. The variable z follows the same input in q. The physical dates of slide motion can differ. This construction also requires [Shuttle's retuned feeder lengths and brakes](../shuttle/BRIDGE.md#two-live-brakes), the selected support spacing, a quiescent prehistory and position-indexed observation. It changes the apparatus as well as the speed.

| Prepared specimen | U | ε | Actual Δ | Left estimate of U under linear drag | Left predicted Δ |
| --- | ---: | ---: | ---: | ---: | ---: |
| A · `glass` | 0 | 0 | −0.335245569 | −0.000000732 | −0.335246301 |
| B · `mask` | 0.375 | −0.1875 | +0.039754431 | −0.000000732 | −0.335246301 |
| C · `motion` | 0.375 | 0 | +0.028699272 | +0.375000491 | +0.028699763 |

Here n = 2,048, the pressure fit has 8,192 marks per unit, the report slide has K = 0.1 and B_drag = 0.5, and a third lamp is fitted. The signed gap is read separately at each hand. The pressure residual of B looks as good as that of A.

The [optical files](copies.csv) use a different resolution. Read Y, X, the three tap positions, travel and energy of each report, and received spring work at 1,025 local positions from Y = 0 to 4. The last field is zero with the springs held. Both files together have 20,500 scalar entries. **All print identically to ten decimal places for A and B.** The maximum unrounded absolute difference is 7.82×10⁻¹⁴. At the same speed as B, C changes 10,411 printed entries relative to A. These are related positions and include prescribed and constant fields. They are neither independent trials nor a comparison of every possible internal observation.

## Heat can tell, sometimes

Take a different measurement from the **left bridge divider**, away from the fold. Keep transverse motion, slide travel, angular motion, native retained work and slide heat. [Shuttle's thermal instrument](../shuttle/HEAT.md#calibration-can-create-a-wind) estimates capture separately on lit and dark motion, checks spread and requires relative agreement within 3%. It takes a later lamp at the third left pitch to extend the measured arc to 13/16 radian. The lamp starts at a position. The inference can be retrospective.

At n = 4,096, 8,192 marks and 90% capture this gives U = 0.374998947 in B and a positive inferred gap of 0.039753138. A gives −0.000001416 for U, with the sign of that tiny velocity withheld. Its inferred gap is negative. This extra access breaks the optical imitation in these runs. It requires its own laws for the divider, motion, energy and heat capture.

The [warning](../../research/aether-shuttle/src/resolution.rs) retains a sign only when its magnitude exceeds twice its change on thinning both records. `wind` tests the velocity, `order` tests the lag independently. Withholding a sign leaves the raw estimate in [heat.csv](heat.csv).

| Trial, 8,192 marks | Solver n | Target | Local | Thinned | Warning |
| --- | ---: | ---: | ---: | ---: | --- |
| Stationary, 90% heat, U | 1,024 | 0 | −0.000008399 | −0.000010570 | False wind accepted |
| Stationary, 90% heat, U | 4,096 | 0 | −0.000002570 | −0.000009351 | Withheld |
| Fee 0.027487, all heat, Δ | 1,024 | +0.000002433 | −0.000005334 | −0.000007834 | Wrong order accepted |
| Fee 0.027487, all heat, Δ | 2,048 | +0.000002539 | −0.000001426 | −0.000006495 | Withheld |
| Fee 0.027487, all heat, Δ | 4,096 | +0.000002555 | +0.000000434 | −0.000005493 | Withheld |

The nominal stationary estimate at n = 1,024 was +0.033069164. A successful calibration can leave a much smaller, still misleading number. Finer position marks can interpolate the same inaccurate solver interval. Neither warning bounds a common error.

## When the test supplies the answer

[Disconnect the extra lamp](probe.csv) and retain its trigger as a local mark. Compare the full sampled state of each hand before that mark. At n = 4,096 the shared guide with fee 0.027487 gives **34,598 equal samples per end** through the last grid point before the third pitch. At the pitch the left shaft has 0.365953283. Without the lamp it reaches 0.366454663 by 16. Even adding the entire unused bridge reserve cannot reach 0.375.

With the lamp, it completes at 11.658808 and its travel mark arrives at 12.972479. The thermal estimate can now correctly order a pair of strokes. The act of providing the second exposure helped make the pair. At the same fee with fixed paths or only the report slide free, both strokes and the first left proof at the right are already past at the third pitch. The additional work there changes neither date. These comparisons hold across all three tested grids.

The cut, clock impulse, injection, aperture, axes, taps, splits, materials and readable registers are still supplied. There is a preferred time in the construction. Which physical marks reveal it depends on the instrument. A false residual from a discretization and a degeneracy of the continuous constitutive law are different failures.
