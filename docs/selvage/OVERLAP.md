# Is the missing scale already in the light?

[Selvage](README.md) · [Dark-arc prediction](ARC.md) · [The undated reader](CURVE.md) · [Source replay](READER.md#a-stationary-source-for-the-entire-movie)

The two dark motions can conceal a wind. A separate calibration can expose it again. But the observer still has the illuminated part of the same record. Can it replace the second source?

## A prediction from the bright tangent

Assume a dark arc of full rank. It gives fitted mobilities Mᵢ = sᵢ² mᵢ/c² and the fitted ratio Γ = (s_B/s_C)γ, where γ = (1+U)/(1−U). Neither longitudinal scale is given. They must stay constant. The transverse scale c is common to the two incoming planes and constant as well.

Take a tangent with both inputs lit. Use the recorded units and the same local parameter λ on both sides. Write rᵢ for each positive longitudinal derivative and dᵢ for its recoil vector from the two observed bearings. Set Pᵢ = |Xᵢ′ + dᵢ|² and Dᵢ = |dᵢ|². Pᵢ here is a squared rate along the curve. The incoming power in medium time is a different quantity. Let h = s_C(1−U) dt/dλ > 0. With those substitutions the [two pressure laws](WIND.md#two-incoming-directions) read

~~~text
r_B/M_B = P_B/(Γh/γ − r_B) + D_B/(Γh + r_B)
r_C/M_C = P_C/( γh  − r_C) + D_C/( h + r_C) .
~~~

No equality of incident fields or of their histories appears. Define g_B = Γ, g_C = 1. On the interval where both residuals qᵢ are positive put

~~~text
qᵢ(h) = rᵢ/Mᵢ − Dᵢ/(gᵢ h + rᵢ)
zᵢ(h) = rᵢ + Pᵢ/qᵢ(h)
z_B(h) z_C(h) = Γ h²                  γ = z_C(h)/h .
~~~

Each z is positive and nonincreasing. Their product exceeds the right side as h approaches the lower admissible endpoint. At a positive lower endpoint some q vanishes and its P is strictly positive. At zero the right side vanishes. The product is bounded for large h while Γh² grows. There is exactly one root. At that root both incoming denominators are positive. Rescaling the tangent by a common factor rescales h by the same factor and leaves γ invariant.

Thus one exact illuminated tangent and the dark coefficients can determine U without an independently calibrated ruler or another pulse. This argument concerns a known guide law and an observer able to register both arms together through both regimes. It does not cover changing gains, arbitrary transverse distortions, or an observer born after the last ray.

## Tests

Return to the moving apparatus and the stationary replay with reshaped illumination. Hide the two longitudinal gains again. Give the reader only the same eight ordered coordinates. Retain cases where the dark fit failed, cases where a bright tangent cannot be found and records with varying sensitivity. A numerical estimate needs its own spread check. An exact solution for one tangent does not make every noisy fit reliable.

## What changed when we read the whole record

[Operate the two rulers](index.html#arc) · [Change the spacing](index.html#marks) · [109 trials](overlap.csv) · [Rust inversion](../../research/aether-selvage/src/arc.rs)

The [prediction](https://github.com/mila411/aether-architecture/blob/c05684b393a9a1d43b0de557ef72c39bf27419bf/docs/selvage/OVERLAP.md) concerned the continuous equation. For the numerical experiment we kept the [dark reader's](CURVE.md#what-the-executable-does) fit, rank and residual tests. We had to change the order of one check. Under two independent rulers let b = M_B F_B − r_B and c₀ = M_C F_C − r_C. On the dark arc these are s_B(1+U) H and s_C(1−U) H in the recorded units. Require both positive. To keep both ends slower than the incoming light we need

~~~text
r_C / c₀ < γ < b / r_B .
~~~

Intersect these intervals across the retained dark rows and check the recovered γ at the end. Checking the apparent Γ here can discard a valid trajectory. On [two extra controls](../../research/aether-selvage/tests/overlap.rs) with a scale ratio of 512 the shared-scale reader declines both fits. The combined reader recovers +1/4 and zero. The earlier check did not change the 109 rows on the selected grid. A separate test keeps only the last 90 positions of the moving record. The dark fit survives. With no bright tangent the combined reader has no answer.

Use the same nine-position tangents. Require each Pᵢ to exceed 10⁻⁴ (|Xᵢ′|² + Dᵢ). Take the last pole or zero as the open lower endpoint. A convenient upper bracket makes each qᵢ at least rᵢ/(2Mᵢ) while Γh² exceeds the resulting bound on the product.

~~~text
lo = max(0, maxᵢ [(Mᵢ Dᵢ/rᵢ − rᵢ)/gᵢ])
hi = max(maxᵢ [2 Mᵢ Dᵢ/(gᵢ rᵢ)], 2 √[∏ᵢ (rᵢ + 2 Mᵢ Pᵢ/rᵢ) / Γ])
~~~

Bisect 56 times. Sort the n single-tangent estimates of U. Keep the entries at indices ⌊n/10⌋, ⌊n/2⌋ and ⌊9n/10⌋, counting from zero. Report the middle one if its recovered ratio lies in the intersection above, n ≥ 24 and the outer two differ by at most 0.001. These exploratory cutoffs test consistency. The overlapping stencils supply no independent confidence interval. The reader works retrospectively on the positions in memory.

| World | B scale | C scale | Dark only | Same record, both regimes |
| --- | ---: | ---: | ---: | ---: |
| Moving at +1/4 | 1 | 1 | +0.249999939 | +0.249999977 |
| Same motion | 0.60 | 1 | −0.000000065 | +0.249999977 |
| Same motion | 0.36 | 1 | −0.250000059 | +0.249999978 |
| Stationary replay | 5/3 | 1 | +0.250006896 | +0.000000026 |

Each row used the motion shutter at 1,024 steps per unit and 16 decimal places. Both readings use exactly the same file. Each full reading had 570 qualifying illuminated tangents. Across the two worlds and eleven pairs of constant scales the largest error in U was below 1.2 × 10⁻⁷. The wider set with constant scales includes a ramp, other speeds, gaps, crossed light and the old Whorl strokes. Of 61 trials, 42 yielded readings, all within 0.000029. Nineteen lacked an accepted dark fit. The absence of an answer has no sign.

## A stationary instrument that passes

Change one ruler after rounding. Replace each x_B by x_B + (gain − 1) min(x_B, knee). The ruler is fixed in advance. Its sensitivity changes as the end crosses a mark. The two worlds pass through different ranges, so the four choices of mark differ between them. A zero knee in the table instead denotes an ordinary constant scale applied before rounding.

At gain 1.10 on the stationary replay, a bend at 0.001 gives a spread of 0.02432. The reader declines. Put the bend at **0.002** and the spread falls to **0.000532**. The instrument reports **+0.024132**. In the moving world a bend at 1 with gain 5/3 passes with **+0.190688**. Of the 48 trials with a mark, eight were controls at unit gain. Sixteen failed the spread test. Eleven of the 32 accepted readings missed the true speed by more than 0.001. These are counts over chosen settings.

There is a stronger ambiguity if we permit *arbitrary* monotone graduations. Consider only the exact [stationary replay](READER.md#a-stationary-source-for-the-entire-movie) of one chosen transverse history. Both mobilities are positive on each side. The pressure laws make each extension strictly increase wherever the common aᵢ or dᵢ is nonzero. The two extensions are constant on exactly the same intervals. We can therefore assign a graduation Φᵢ(xᵢ*(t)) = xᵢ(t) to each stationary ruler without assigning two values to one mark. Even the eight positions then agree along that trajectory. The argument permits two specially prepared scales and a different source. It supplies no universal graduation that continues to work for an unforeseen next inquiry.

The [dark continuation](CURVE.md#two-dark-instruments) made a different promise. It matched the returning light at the supports while granting a new initial state. The replay here matches a history at the contact. An observer allowed both kinds of evidence has another experiment to do.
