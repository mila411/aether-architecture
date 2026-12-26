# A simultaneous pair, conditional on a speed

[Shuttle](README.md) · [Try the reader](index.html#order) · [Clock prediction](PAIR.md) · [Heat prediction](LOCAL.md) · [Near-tie challenge](NULL.md)

At a support speed of 0.15625 the two readers can make **the same mistake**. Each knows when its own shaft moved and when the other shaft's light arrived. Even if both are given the correct speed, linear interpolation on the local dial puts the left shaft first. The right shaft finished first.

## One report in the last round trip

Use the [charged experiment](SHUTTLE.md). Each contact samples its own guide position Y and mass position X at fixed increments of Y. Mark Y at the local stroke. Close that record on receipt of the other shaft's paid light. At closure three absorbing meters supply the [previous local position](CLOCK.md#paying-for-a-comparison) a whole round trip ago. Require the local stroke strictly inside this bracket. The actuator has moved throughout the interval.

Let r be the fraction of the bracket before the local stroke. The clock identity gives a local procedure for measuring that fraction.

~~~text
M v = J + Y − X          I(a,b) = ∫[a,b] dX/(J+Y−X) = (t_b−t_a)/M
r = I(start,stroke) / I(start,receipt) .
~~~

The mass cancels. The initial impulse J is known, one or zero according to the end. The [Rust reader](../../research/aether-shuttle/src/pairing.rs) integrates the polygonal path exactly piece by piece using log1p for small changes. It declines a missing bracket, reversed motion or insufficient denominator. The laboratory can reconstruct the clock after the run because that mode receives no feedback from the work. It checks that the two local launches reproduce exactly. The reader gets a single card of ordered positions, one stroke position and four local dials. No date is on it.

The report and clock travel with the same directional delays. A left report arrives at the right at t_L + τ+. A right report arrives at the left at t_R + τ−. Write ℓ = (t_R−t_L)/(2D), positive for left first. Then

~~~text
r_left  = (1+U)/2 − ℓ           U* = 2 r_left − 1
r_right = (1−U)/2 + ℓ           U* = 1 − 2 r_right

ℓ = (U − U*)/2 .
~~~

Each end can therefore find the **speed at which the two events would coincide** in the equal-trip family, before learning the actual speed. The sign convention requires a known orientation. They need no shared epoch or exchange of clock values. The following numbers are two separate calculations on the same [preparation](thresholds.csv) with fee 1/64, n = 2,048 and U = 0.15625.

| Reader | U* from the left | U* from the right |
| --- | ---: | ---: |
| Linear in Y | 0.154844438 | 0.149858155 |
| Integral, 8 marks per unit Y | 0.157891452 | 0.157969557 |
| Integral, 128 marks | 0.158157860 | 0.158157757 |
| Integral, 1,024 marks | **0.158158682** | **0.158158678** |
| Medium audit | 0.158158699 | 0.158158699 |

All 36 finest position comparisons across speeds, fees and integration meshes land within 10⁻⁶ of the corresponding audit. Change the fee to 3/128 and the threshold is about 0.218853. At 0.028 it is 0.253928. The observer is positioning different physical events as the report changes. U* alone identifies no rest frame.

## A clock made from lost work

The [two active brakes](BRIDGE.md#two-live-brakes) reproduced the poses and accumulated work. Remaining slide heat differed. Expose eight scalars at the left divider, sampled at a fixed step of total angular travel. They are transverse X and Z (two each), angle α, slide reading s, cumulative slide heat Q and retained work W. Here X refers to the divider's input plane. The passive pickup of existing heat is ideal. Its own energy cost, sensor noise and a mechanism for storing precise marks remain outside the law.

With known retained fraction K = p/(p+c), the first matched outlet has position Y = cos α X + sin α Z and dE = dW/K. Its resistance sets a time scale. In the differential limit use

~~~text
dt = |dY|²/dE            z = ds/dt
Dᵣ = |Z dα/2|²/dt²      A = |dX + Z dα/2|²/dt²
dQ/dt = z [A/(L−z) + Dᵣ/(B+z)]
L = (1−U)/λ              B = (1+U)/λ              x = λs .
~~~

A dark interval gives B. A lit interval then gives L. The ratio U = (B−L)/(B+L) cancels constant ruler scale. In these equations Q includes all slide losses, regardless of their partition between drag and the optical brake. Finite increments approximate the differentials and lose accuracy at changes of illumination. Time inferred from a finite chord is especially vulnerable to a reversal within the exposure.

The [estimator](../../research/aether-shuttle/src/thermal.rs) accepts dark intervals with A ≤ 10⁻⁵ Dᵣ and uses a lit cut at 0.1 Dᵣ. It requires positive slide travel, dE above 10⁻¹¹, dQ above 10⁻¹² and at least eight estimates per median. Each central 80% span must be below 2% of its median. The receipt and heat channels are private to the same observer. The first closure need not be late enough to estimate U. The combined decision is **retrospective**.

## Calibration can create a wind

Take the first 7/16 radian of angular travel, or 13/16 with a later probe released at the third left pitch. Turnbacks count. Record length reveals the preparation. It supplies no launch date. In the stationary run a meter collecting 90% of the heat gives a plausible drift of +0.033075 on the shorter strip. The mechanism is at rest throughout.

For unknown constant capture f, correct Q by dividing by a candidate f. Split the lit intervals by slide rate z at the midpoint of its two quartiles. Require at least 32 lit intervals and 3% separation of the quartiles. Solve for equal median L in both groups by bisection over 0.5 to 1.05. Reject a missing bracket, a residual above 10⁻⁷ times the upper quartile or f above 1.002. Retain the ordinary spread check.

| Stationary divider, longer strip, n = 2,048, density 4,096 | Nominal U | Fitted capture | Corrected U |
| --- | ---: | ---: | ---: |
| Straight ruler, all heat | −0.000009 | 0.999999 | −0.000010 |
| Ruler multiplied by 3.7 | −0.000009 | 0.999999 | −0.000010 |
| 90% heat | +0.033082 | 0.899999 | −0.000009 |
| 70% heat | +0.106283 | 0.699999 | −0.000009 |
| s = x(1 + 0.005x), all heat | +0.000471 | 0.843981 | **−0.053503** |

The last row passes the spread test and gets worse. An additional check differentiates smooth dark segments over five marks. There, z Dᵣ/(dQ_measured/dt) = (B+z)/f. Take the median slope between low and high quartiles of z separated by at least 1%. Its reciprocal gives another f. Require relative agreement within 3%. For the bent ruler the dark value is 0.193845. The new check rejects this particular error. It is ill-conditioned when dark speeds vary little.

[All 216 fits](thermal.csv) include one and two illuminations, rounded positions, missing heat and bad rulers. `consistent` there is the two-group spread test only. [One complete input](positions.csv) allows a separate process to repeat the calculation. [The 42 paired cases](order.csv) add the dark check in `agrees`. They give 21 predictions and 21 abstentions. Each predicted sign agrees with the auditor in that set. At U = 0.15625 and 90% heat the estimated drift is 0.156240790. The left reader assigns ℓ = −0.000958946 against −0.000954350. The next experiment tests how much that success means.

## Too close to call

Choose the fee **after** seeing the [charged boundary](boundaries.csv). At fee 0.027487, U = 1/4, true unit capture and a straight ruler, the left shaft finishes slightly earlier. Try the [recorded warning](NULL.md) on the same motion. Keep every other position, preserving the endpoints, receipt and stroke. Repeat the two capture checks. Retain a sign only if both estimates exist and the magnitude of the finer one exceeds twice the change on thinning. This is a sensitivity test. It cannot bound an error common to both records.

| Solver cells per time unit | Marks per radian | Audited ℓ | Local ℓ | Thinned ℓ | Sign after warning |
| ---: | ---: | ---: | ---: | ---: | --- |
| 1,024 | 8,192 | +0.000001217 | −0.000002660 | −0.000003888 | **right first, wrong** |
| 2,048 | 8,192 | +0.000001269 | −0.000000706 | −0.000003219 | withheld |
| 4,096 | 8,192 | +0.000001277 | +0.000000224 | −0.000002718 | withheld |

The [second integration](../../tools/shuttle_audit.rs) gives +0.000001275. Its largest difference from the finer audit across eight charges is 2.48 × 10⁻⁹ round trips. The extra lamp cannot cause these crossings. Both already happened before pitch three. All timing comparisons here are numerical.

[The challenge](nulls.csv) contains 81 settings, including the original charge and stationary control. Of 54 estimates five signs are wrong. Of 25 retained signs one is wrong. At rest the 1,024-cell calculation with 8,192 marks also retains a spurious negative velocity of −0.000008533. Increasing only the number of marks on a discretized movement can make the reader confident about a numerical artefact. The cases were selected to find counterexamples. Their counts do not estimate a population error rate.

The contact can recover a component of motion in this model given the stated access to matched work, transverse motion and local dissipation. The experiment leaves open exact coincidence, exact rest, an independent ruler, and what remains if clock light and report light cease to share the same path.

[Local pipe](../../research/aether-shuttle/src/history.rs) · [Thinning](../../research/aether-shuttle/src/resolution.rs) · [Tests](../../research/aether-shuttle/tests/pairing.rs)
