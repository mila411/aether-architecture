# The reader and the wind it can be made to see

[Selvage](README.md) · [Hide the arms](index.html#replay) · [Change precision](index.html#reader) · [Position reader](../../research/aether-selvage/src/eye.rs)

## Three ways of looking

Start with the positive and negative closed strokes of [Whorl](../whorl/JUNCTION.md) and the same subsequent axial light. The feeder **vectors** in the second world are the reflections of the first in the horizontal axis. Both are reflected by the same operator F. With zero initial twist the [law](MECHANICS.md) commutes with reflection if β and its rate also reverse. The divider angle α and its rate stay the same. This follows from FJ = −JF, invariance of the dot product and reversal of the signed area. Each pressure, each extension, the two named output powers, all partial works and every completed turn agree throughout. The two arms may have different drags and lengths. A signed transverse component or the signed twist rate can expose the difference.

There is a second ambiguity even for a reader of **both signed output fields**. Rotate the entire C input through δ and subtract δ from the initial twist. The incoming C endpoint rotates through δ, while Rβ X_C is unchanged. Both velocities at the loads now agree, including their signs. The C return rotates, and the absolute twist differs. Keep the mounting unchanged while turning just the incident C field and the coincidence is lost.

The [80 samples per pair](eyes.csv) illustrate these identities at δ = 0.713 radians. The compensated pair has a largest joint output discrepancy near 2.1 × 10⁻¹⁵ and a return discrepancy as large as 0.204. In the input-only change the output gap reaches 0.387. The identities follow from the equations. No interpolation of these samples establishes them.

## The six numbers

Give a third observer only the two transverse coordinates of each incoming end and both bearing angles. At every exposure it receives six positions in the same units. It has a uniform sampling cadence without its rate, a common handedness and a constitutive law. It sees no longitudinal extension, timestamp, source speed, force, velocity, travel register, material coefficient or ground-truth velocity. Supplying samples for free is a laboratory intervention. The [charged receiver](WORK.md) addresses another question.

On the [moving platform](WIND.md) send the crossed drive with C turned through an additional 0.713 radians. The initial angle belongs to the prepared beam. Neither the linkage nor the reader receives this value. One arm begins to move. Later the overlap changes the bearings. Can the reader exploit the difference?

Make one substantial assumption. During the readings the first active feeder carries **constant** source speed magnitude E, initially unknown. On that arm write u for the signed platform velocity, A = 1−u, j = m/A², D = |d|². Form z = |X′+d| = kE from the local positions and rates. In the raw incoming planes,

~~~text
d_B = α′ Rβ X_C / 2
d_C = (β′ J X_C − α′ R(−β) X_B) / 2 .
~~~

In an initial interval with d = 0 the observed z₀ is E/(1+jE²). The later force equation has a measurable consequence. For z < z₀ put

~~~text
x = z/z₀                      y = (D/z₀²)/(1−x)
1−x = j A D/(2−A k)
y = b − p x                   p = 1 + 1/(jE²)
b = 2 p² / [(p−1) A]          u = 1 − 2 p² / [(p−1) b] .
~~~

Two distinct later points fix the slope −p and intercept b. Reverse the sign of u on C to infer U. Every velocity in the measurements may be expressed per sample. The scale cancels exactly in x and y. This also cancels a common transverse length unit. Uniform sampling, the relative scales of the two transverse guides, measured angular positions and the calibration of the mechanical law remain significant.

## What the Rust reader does

[Film](../../research/aether-selvage/src/solver.rs) records regular positions through age 5. The solver resolves each front inside a sampling interval. It never leaks an extra frame when a ray arrives. The [pipe](README.md#send-six-positions) carries six decimal numbers per line. The reader takes the first displaced arm, uses the first five moving samples to estimate z₀ and requires D/z₀² ≤ 10⁻¹² there. Each derivative uses the five-point centered formula with coefficients (1, −8, 0, 8, −1)/12 per sample.

It selects the first usable point with D/z₀² above 0.00008 and a second at or above 0.00035 at least 0.00001 lower in x. A drop below x = 0.98 ends the attempt. Singular, unphysical or missing fits give no reading. These marks and the displacement floor of 10⁻¹² are exploratory numerical choices. The answer depends on a finite prefix. The reader never uses the duration of the file to fit a speed.

| U of the moving rig | Estimated U | Stationary twin |
| ---: | ---: | ---: |
| −0.375 | −0.375000 | near zero |
| −0.25 | −0.249994 | near zero |
| −0.125 | −0.124946 | near zero |
| 0 | unresolved | unresolved |
| 0.125 | 0.125010 | near zero |
| 0.25 | 0.249999 | 0.000011 |
| 0.375 | 0.375004 | near zero |

At 1,024 intervals per unit and 16 decimal places, both ±0.5 trials also lack a usable pair. With orthogonal light there is no such reading anywhere on this grid. Simultaneous equal onsets can leave no torque, and widely separated arrivals can leave too little overlap. A failed fit leaves the velocity unknown.

This inverse is badly conditioned. At U = 1/4 the two fitted x coordinates are both above 0.9999. At 64 intervals and 16 places the estimate is about 0.759. At 1,024 intervals and 12 places the fit fails. At 1,024 and 10 it returns 0.588. Even at 16 places, a linear fall of just 10⁻⁸ in speed across the unit launch gives about 0.363. The [record](velocity.csv) includes changed strengths and both signs of taper. Last digits and threshold decisions on rough records are platform-sensitive.

## A stationary source for the entire movie

Now question the assumption of a flat incident speed. Can a motionless rig suggest the same velocity to **every** reader of those six coordinates? There is a constructive answer in the continuum model. Keep the target velocities aᵢ and recoil terms dᵢ as functions of contact age. Set a second instrument at rest with initial lengths Lᵢ/(1−uᵢ), mobility m* = 1/128 on both arms and the same bearing laws. Prepare a separate source for each arm offline.

~~~text
1 − k* = m* [ |a|²/k* + D/(2−k*) ]
ds*/dt = k*                     e*(s*(t)) = a(t)/k*(t) .
~~~

Use the root between 1/2 and 1. Consider any interval of the unit crossed-pulse experiment on which the target solution remains subsonic. The replay root exists throughout that interval, including for the oblique preparation. The target must itself satisfy mD < 2(1−u) on each arm. The integrator checks that inequality at its stages. The argument below guarantees the stationary root conditional on the target solution.

1. Here |a| ≤ 1 and the norm of the four transverse coordinates is at most 2. The skew part −d in X′ does no radial work. Each of the two unit profiles contributes at most one to the integral of |a|.
2. The positive [work balance](WIND.md#two-incoming-directions) bounds the kinetic energy by 2. With inertias 0.1 the sum of squared angular rates is at most 40. Each generator has operator norm at most one, so |d|² ≤ 80.
3. Subtract the right side of the first equation from the left. At 1/2 the difference is at least 1/2 − (2 + 80/1.5)/128 > 0. At 1 it is nonpositive. Concavity gives one root on this interval. Thus s* increases strictly, the source is single-valued and its total expenditure obeys Σ∫|e*|² ds* = Σ∫|a|²/k* dt ≤ 2Σ∫|a| dt ≤ 4.

Before either start the corresponding arm has d = 0. In this preparation the earlier beam alone is straight, with an initially empty partner and a bearing at rest. After an arm stops supplying light, a = 0 there and the remaining motion follows the same zero-input transverse equations. With identical a and initial transverse state, the transverse velocities, both angles, signed outputs and matched work histories solve the same equations. The target positions never have to be imposed on the second apparatus.

[Compose](../../research/aether-selvage/src/solver/replay.rs) tabulates the stationary source in its own launch coordinates. It integrates the two new rates by Simpson quadrature and stores five-point interpolation cells. The replay starts fresh. It receives only the second material and the two profiles. The profiles replace Whorl in this control. No assertion is made that a second Whorl rotor alone can manufacture them.

| Quantity at target U = 1/4 | Moving | Stationary replay |
| --- | ---: | ---: |
| Supplied speed U | 0.25 | 0 |
| Position-only estimate | 0.249999254 | 0.249996623 |
| Two source durations | 1, 1 | 2.798498, 1.635415 |
| Reduced source work Σ∫‖e‖² ds | 2 | 0.968812 |
| Travelling energy launched in the medium frame | 32/15 | 0.968812 |
| Extensions at age 5 | 1.351788, 0.813439 | 0.003039, 0.004858 |

At U = 1/4 the largest discrepancy over all six coordinates and 5,121 samples through age 5 was below 4.27 × 10⁻¹⁴ in the finest run. Among the six speeds at this resolution the largest was 9.91 × 10⁻¹⁴ or less, at U = 1/8. The column `output_gap` measures the Euclidean discrepancy of the two final work totals. The rounded reader's answers differ more than the positions because the inverse amplifies small errors. [Four refinements at six speeds](imitation.csv) and the [display samples](poses.csv) keep these comparisons separate. Extending the sensor to the longitudinal motion breaks this particular equality. The proof concerns transverse histories in a specified mechanical model. It yields no symmetry of spacetime.
