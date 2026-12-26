# What is enclosed

[Whorl](README.md) · [Integer implementation](../../research/aether-whorl/src/enclose.rs) · [Bounds](bounds.csv) · [Laboratory check](../../tools/check_whorl.rs)

## Two kinds of evidence

The dated histories, sweeps and all fitted amplitudes use floating point. Some statements admit stronger checks. Run `whorl prove` for the closed preparation, both radial races, the weak pulse family and a bracket on the receipt times. This calculation takes no floating point trajectory or table as input. The integer endpoint scale is 10¹⁴. Divide both bounds by the scale. Products use all four endpoints. Quotients by a positive integer round down on the left and up on the right. Integer overflow is an error.

These are conditional results for the equations in [the junction note](JUNCTION.md). The derivative inequalities, the exact initial excursion and the continuity argument below are mathematical inputs to the check. There is no automatic proof of a general physical law.

## How much work preceded the question?

Take the positive [closed excursion](JUNCTION.md#return-the-slides-and-the-heading). Let x = t/8, v = dr/dt and d = dψ/dt. In axes rotated through ψ, the vectors of signed radial and returning velocities are respectively (v,rd) and (r(Ω−d),v). Each work rate is the square of a unit projection. The two return projections use the diagonals. Compute their squares as (g_B ± g_C)²/2.

Use composite midpoint quadrature on 8,192 panels in x. For the trigonometric functions divide the argument by 16, check its magnitude is at most 1, enclose sine and cosine by series through degrees 17 and 16 with the next terms as errors, and apply the double-angle formula four times.

For the remainder, all derivatives **in this paragraph** are in x. The extrema of Ω are at the ends and 3/7. From Ω′ = 2100 x²(1−x)²(x−3/7) we obtain |Ω| ≤ 5, |Ω′| ≤ 75 and |Ω″| ≤ 740. For the last bound use |(x²(1−x)²)′| ≤ 1/2. Both d and Ω−d have absolute bounds 6.2, 44, 370 through order two. Now |r| ≤ 0.3, |r′| ≤ 1.2, |r″| ≤ 2.4, |v| ≤ 0.15 and |v′| ≤ 0.3. Each of the two unrotated vectors has norm at most 2.01 and derivative bounds 21 and 232. With |ψ′| ≤ 50 and |ψ″| ≤ 352 the rotated bounds are 2.01, 122 and 8,170. The second derivative of a squared projection is bounded by 2·122² + 2·2.01·8,170 < 64,000. Widen each lifetime integral over the preparation by 8·64,000/(24·8,192²).

The enclosures put B in (0.87433,0.87497), C in (0.85487,0.85552), the sum in (0.46029,0.46093) and the difference in (0.39391,0.39456). Reflection preserves B and C and exchanges the other two. All rates are nonnegative, so an earlier whole turn is excluded.

## The race and every fixed proportion

For the straight ray use X,Y from [the source construction](OBSERVER.md#a-fixed-direction-and-its-turning-copy) and add S = sin(2θ), C₂ = cos(2θ) and D = ∫ S dt. At the join (X,Y,ω,S,C₂,D) = (0,0,5,0,1,0). This polynomial system has

```text
X′ = 1 − ωY               Y′ = ωX
Iω′ = −2Y − (X²+Y²)ω
S′ = 2ωC₂                 C₂′ = −2ωS            D′ = S .
```

Over 1,000 steps of width 1/1,000 build the series coefficients by polynomial convolution. For a step starting in a box Y₀, expand Y₀ by 1/4 in every coordinate. Bound each component of its right hand side on the expanded box. If the maximum possible change in a step reaches the margin, stop without a result. A first exit is therefore excluded. Evaluate the series through degree four on Y₀, with the fifth coefficient over the expanded box multiplying the fifth power of the step. This bounds the Taylor remainder at any intermediate state.

The extra work on the two rails is (t+D)/2 and (t−D)/2. Reflection exchanges these additions. Include the prior work intervals. At comparison age 0.3 one rail has crossed and the other has strictly less than one. At age 1 the two totals are strictly between one and two. There is no further radial travel once the incoming field vanishes. This certifies the job counts and first order without assigning a floating point timestamp to any crossing.

Even granting a fixed receiver its correct initial and final amounts cannot save its prediction. Write b,c for work already done and x,y for the two final totals. With a fixed split of any common nonnegative rate after the join, the fractions of the later dose needed to finish are (1−b)/(x−b) and (1−c)/(y−c). B must finish first precisely when

```text
(x−b)(1−c) − (y−c)(1−b) > 0 .
```

For the positive past the expression is between −0.01985 and −0.01886. B actually finishes first. For the negative past it lies between 0.03832 and 0.03931. C actually finishes first. This excludes all constant proportions under the stated conditions. A turning incident field or an additional drive can also vary the relative angle or rate.

## Arbitrarily weak light

For the two axial profiles of [width L = π/10](DARK.md#when-the-inquiry-passes) take 0 < ε ≤ 1/8. Write σ = ±5 and l = 0. The bound |q(t)| ≤ εt and the nonnegative damping coefficient give |ω| ≤ M = 5 + ε²L²/I. Integrating the absolute torque bound gives

```text
|ω(t) − σ| ≤ (ε²/I)(t² + Mt³/3)
|θ(t) − σt| ≤ (ε²/I)(t³/3 + Mt⁴/12)
|q(L)/ε − Q| ≤ (ε²/I)(L⁴/12 + ML⁵/60) .
```

The last step uses the Lipschitz constant 1 for the unit direction. Q is the integral of the incident direction with uniform rotation, including any sign change. For level light its norm is √2/5. For reversed light it is (2−√2)/5. Both are larger than 0.117. Use L < 0.315. The final displacement error divided by ε is less than 0.00025. Since Q lies on one mixer diagonal, at least ((0.117−0.00025)/(0.117+0.00025))² > 0.99 of the remaining energy must enter that exit. The lever cannot be exactly zero.

Both mixed loads start the inquiry between 0.39 and 0.47. The maximum additional work on either while illuminated is ε²L(1+ML)². At the cut each is below 0.503. The code bounds the final kinetic energy by applying the speed inequalities above. The selected exit ends above 1.244 and the other below 0.512. The sum of mixed travel is below two since it equals the prepared mixed work plus 0.875 + Lε². Monotone exponential release therefore gives exactly one finite whole turn. Neither radial load reaches one.

The weak rows of [bounds.csv](bounds.csv) enclose the values of the **bounds** themselves. In particular the error row is an upper estimate, independent of how small a positive ε is chosen. At ε = 0 its normalization is undefined and the exact pivot solution coasts.

## A dated receipt

The [two pasts](RECEIPT.md) need no numerical root finder to establish the existence of a common age. Run `whorl prove` for the additional `Dated` bounds. For the truncated launch evaluate the closed state at x = 1023/1024. The missing interval has length 1/128 in t. The work on either mixed load omitted by truncation is at most 2.01²/128. The energy then available to the sum exit is K(sin ψ + cos ψ)²/2. Its decay rate is 2r²/I. For the intact stroke followed by a reversed inquiry the weak bounds give 0.116 < |q|/ε < 0.118. The kinetic energy is at most 0.875 + 0.315/64 since half the incident power goes to the rails. By construction the selected floor is the sum of 0.39 and a specific lower bound on the tail, 0.99 times the minimum kinetic energy used above. The fast case applies the released fraction only to that tail term.

For a nonnegative exponent u, 1−exp(−u) ≤ u−u²/2+u³/6. For u > 1.8 the released fraction exceeds 0.77 by exp(u) ≥ 1+u+u²/2. Use absolute ages, measured from the common birth. At age 20,000 the early inquiry has been dark for at least 19,990 units. At age 50,000 the late inquiry has been dark for at most 50,000.

| Initial light | Absolute age | Bound on sum work |
| --- | ---: | ---: |
| Truncated, no inquiry | 20,000 | < 0.897 |
| Truncated, no inquiry | 50,000 | > 1.032 |
| Intact, reversed inquiry at 1/256 | 50,000 | < 0.734 |
| Intact, reversed inquiry at 1/64 | 20,000 | > 1.048 |

The other exit, both radial loads and a second turn of the sum exit are excluded by the same bounds. Over the closed amplitude interval from 1/256 to 1/64 the solution varies continuously, the release rate is positive and the limiting surplus is strict. The crossing time is therefore continuous. The two endpoint times bracket the old stroke's crossing. The intermediate value theorem supplies a matching amplitude. No monotonicity is required.

## Numerical limits

The [primary solver](../../research/aether-whorl/src/contact.rs) uses fourth-order Runge–Kutta with one-sided values at field edges. The archive records crossings by piecewise linear interpolation. The force never reads this interpolation. The largest energy and angular residuals on the positive long run at n = 2,048 are below 5 × 10⁻¹³ and 3 × 10⁻¹³ respectively. Small conservation residuals alone would say little about the correct order.

The [second solver](../../tools/check_whorl.rs) carries R(θ)q in the laboratory, integrates with two-stage implicit Gauss–Legendre collocation, and checks stage convergence. It propagates a dark gap analytically and uses one uninterrupted beam for both cuts of the map. For the weak limits it first checks the integrated nominal preparation against the exact closure and then starts its inquiry at the exact point. Perturbed mounts retain their calculated state. This is an independent numerical cross-check, separate from the interval proof.

One residual merits its own [table](residue.csv). At n = 64 the closed preparation leaves a numerical radius of about 1.27 × 10⁻⁸. If it were real it would eventually release *all* of the spin energy. Over 10⁸ time units its apparent leakage is only 4.03 × 10⁻⁷. At n = 1,024 the corresponding estimate is below 7 × 10⁻¹⁷ in the archived run. Neither extrapolation replaces the exact solution at zero. The reader refuses to extrapolate unresolved small radii. Its 10⁻⁸ floor is a numerical guard. The physical model has no such cutoff.
