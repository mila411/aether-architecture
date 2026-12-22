# Reading a distance between interruptions

[Instrument](index.html#ruler) · [First prediction](RULER.md) · [Run the reader](README.md#send-only-the-marks) · [Source](../../research/aether-fathom/src/ruler.rs)

## What gets through

Two taps A and B sit on the same side of the drive on each of five separate guides. A source makes two deposits with a delay local to the source. The two taps need no shared time origin. They each need a fresh first-use latch, adjacent samples at the same instant, consecutive local readings and an orientation convention. The field still runs on a common numerical step. We do not derive an asynchronous update scheme.

On first arrival at either ridge interpolate between the prior and current sample to q = sπ with s = ±1. Interpolate rate p and b = (qᵢ₊₁ − qᵢ₋₁)/2 by the same fraction. The mark holds s and the nearest integer to 64a, where

```text
a = atan2(−10 s b, s p).
```

The number 10 is a fixed gain for pitch 0.1. The comparison uses the raw neighbouring difference, rate units and a calibrated physical length. One-tap reach on each side means separations 0.1 and 0.2 share at least one sampled rotor. All 878 pairs with two or more blanks on every line have disjoint tap supports. The aperture and calibration are provided. No travelling object has to record a separation.

The pipe contains one pair per line in a fixed order. `p` or `n` is the face, followed by the signed integer. `_` means the bench ended without collecting a mark. This leaves a pending reading. The running reader has no independent operation that proves nothing else will arrive.

## What the laboratory supplied

We first mapped eighteen preparations, using 81 near taps per line at x = 7, 7.1, …, 15. The [source](../../research/aether-fathom/src/lamp.rs) makes two identical work deposits, at 0 and the given offset, with the [smooth taper](FIELD.md#how-light-pays). Traverse the near taps in space. Start k at zero and increment it whenever the first sign changes. Fit x = b₀ + kP + ua + va² by unweighted least squares using unrounded angles. This counts observed changes. A skipped spatial band would bias the fitted pitch. The chosen lines had a mark at every near tap.

| Lane | Work per deposit | Offset | Delay | Fitted half period P | Mean absolute near error |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 7 | 1.5 | 1 | 0.924935 | 0.01028 |
| 1 | 7 | 1.5 | 1.5 | 1.215642 | 0.01901 |
| 3 | 7 | 2 | 1 | 1.035585 | 0.01644 |
| 9 | 7.5 | 1.5 | 1 | 1.108177 | 0.01581 |
| 11 | 7.5 | 1.5 | 2 | 1.412040 | 0.02229 |

These are empirical lengths between successive sign changes. Selection used the [near errors and pitches](fit.csv). The [protocol](RULER.md) then froze the five choices, the tolerance, range, grid and prediction before the far trial. The source work is 72 in all, equivalent to 576 earlier optical payments or 2,304 units of incident energy under that contact. One field can be sampled at many locations in the passive bench. A single loaded experiment uses fresh guides. Preparing the apparatus, the record and its computation has no assigned mechanical price.

## From two marks to a set of distances

Use the rounded angles divided by 64. Let G(a) = ua + va². The intercept and the absolute band index cancel on subtraction. For each integer m with the parity of the sign change, consider a possible signed displacement d satisfying

```text
|d − [G(aB) − G(aA) + mP]| ≤ ε,     ε = 0.20.
```

Merge overlapping intervals on each line. Intersect across lines within −12 ≤ d ≤ 12, then take absolute values and merge again. Taking an absolute value separately on each line would let each line invent a different ordering. An empty set is inconsistent. Retain multiple components. A single interval can be wrong. Missing a required mark takes precedence over an empty intersection.

For the [pair at 16 and 24.2](index.html#ruler), the only information in the pipe is

```text
n73 p66 p40 p80 n97 n81 p89 p60 p56 p47
```

Lane zero admits seven intervals, including 8.002181 to 8.646650. The five-line result is 8.003958 to 8.335753. A laboratory that knows the registration can check 8.2. A reader with only the marks still has a range.

## Why five lines can exclude alternatives

Suppose d and d′ both fit. On each line the integer difference is even. Therefore D = |d − d′| must lie within 2ε of some nonnegative multiple of 2P on **every** line. Intersect those sets. Within 0 to 24 the sole surviving set is [0, 0.4]. The [next allowed difference](aliases.csv) begins near 31.20669. This necessary condition alone does not exhibit two physical readings there.

For a short check with integers, round each P to millionths. For multiple 2k expand its radius in those units from 400000 to 400000 + k to cover rounding. Checking k from 0 through 16 suffices since the smallest P exceeds 0.92. Only the interval at zero remains within 24. If the selected m changed on any line, D would be at least 2 × 0.92 − 0.4. Hence all surviving solutions use the same m on every line and their intersection is connected. Folding a connected interval about zero keeps it connected. This argument bounds ambiguity under the fitted rule. It cannot prove accuracy in the field.

The separate [checker](../../tools/check_fathom.rs) verifies the normal equations on all 18 fits, enumerates first-line translations and tests the nearest centres of the other four. Its test of containment uses the recorded coordinates only after the intervals are reconstructed.

## Checks against the field

The far trial used fixed ends at ±224, h = 0.1, τ = 0.025, through t = 210. Each of the nine A positions from 16 through 20 in increments of 0.5 is paired with 120 positive separations from 0.1 to 12. The [1,080 pairs](blind.csv) reuse 805 first readings from five fields. They are neither independent trials nor a probability sample. Swapping A and B preserves the answer. The mean absolute midpoint error is 0.01903 and the largest is 0.09905. Intervals are clipped to the permitted range. The worst midpoint error occurs on its upper boundary.

The [gap audit](breaks.csv) independently replays the same fields. The matching first steps, signs and angle bins in [crossings](crossings.csv) and [far](far.csv) tie each reading to that replay. Subtract the cumulative numbers of certified gaps at the two taps. The numbers include neither the initial quiet field nor intervals during which one tap alone was quiet. Excluding all pairs with fewer than two blanks on some line leaves 878. The intervals for these pairs all contain the intended distance.

| Perturbation | Question answered |
| --- | --- |
| [One line](choices.csv) | All 1,080 have multiple possible intervals. The signs alone cover the entire permitted range if the two unknown offsets within their bands vary independently. That is a limit of this reader. |
| [Longer range](choices.csv) | Widening the reader to ±48 on the same measured records leaves one interval each. The physical separations tested still stop at 12. |
| [A takes work](price.csv) | At the first sampled entry, after recording the interpolated mark, replace p by p√(1 − f). Debit hf p²/2 on each line. At B sample the resulting trajectory. Its different marks are measured on 120 passive alternatives on that trajectory. |
| [Friction and power](changes.csv) | A smaller grid uses A = 16 to 18 by 0.5, distances 0.1 to 4, half-length 164 and time 148. At γ = 0.001 only 16 of 200 give one correct interval. Another 89 give one wrong interval and 95 are empty. |
| [Resolution](resolution.csv) | On that smaller grid, halving τ preserves all 200. Halving h and τ with gain 10 gives 38 correct, 72 wrong and 90 empty. Changing the gain to 20 to account for half the tap spacing restores all 200. |
| [Ridge depth](depth.csv) | At 1.25π, lanes 1 and 3 never reach the trigger at any far tap. At 1.5π none of the five reaches it. At 1.1π every tap fires. |
| [Alternative triggers](rivals.csv) | We repeated the near regression after seeing the main result. With full drive, 0.75π gives 1,080 correct single intervals. With half drive, no point reaches the first well boundary during the recorded field. Lowering the trigger to π/4 and re-fitting yields 8 correct singles and 192 wrong singles. These tests vary both motion and selection. |

## Could the vibration itself have travelled?

The [first blank audit](blanks.csv) picks the best window anew at each sample. That leaves open whether one moving window can connect two actual readings. We tested this after the main trial, using [a separate laboratory replay](../../research/aether-fathom/examples/energy.rs). The distance reader has no access to its results.

For each pair on each line take the first sampled entry steps a and b. On the chord joining the two events, the centre in site indices at step t is

    j(t) = A + round[(B − A) (t − a) / (b − a)].

Round ties to the right. Sum site energies out to 30 neighbours on each side and divide by the full line energy on that sample. The window has radius 3 in length units. Include both endpoints of the journey. This procedure never searches for the energy maximum. It uses positions and times known after both marks have arrived. There is no implication that a signal moved at the slope of this chord. In 32 of the 5,400 comparisons the slope exceeds c, all at separations of at most 0.8. First threshold crossings do not identify a causal transit time.

For a stationary comparison, let F(j,t) be the fraction in the same window at site j. Evaluate every possible centre, including outside the measured region. The most any fixed window could retain throughout the journey is bounded above by

    max_j min{ F(j,a), F(j,b) }.

A value below half rules out a fixed majority. A higher value says nothing about the intervening samples. A window centred between sites could only lose a boundary site relative to some site-centred window of the same radius.

| [5,400 comparisons](energy.csv) | What survives |
| --- | --- |
| Radius 3 on the chord | At least 71.19% of the line energy on every sampled step. The minimum is on lane 9 from 16 to 24.9 at step 3,784. |
| Same window on samples with no walls anywhere | At least 82.15% on the 5,166 journeys with such samples. Both minima are on the same journey. This conditional minimum selects a subset of the samples. |
| Radius 1 on the chord | Every journey has a sample with less than 45.6%. This tests the prescribed path only. |
| Radius 3 at a fixed site | On 520 of 1,080 pairs, the endpoint bound rules out a fixed majority on every one of the five lines. |

The [independent check](../../tools/check_fathom.rs) compares the times and number of empty samples with the crossing and gap archives. It replays the weakest journey with a position recurrence and direct sums in place of prefix differences. These are measurements at numerical samples. The interpolated clearance check in the [mechanical note](FIELD.md) applies to the disappearance of walls. It gives no energy guarantee between those samples.

A moving concentration survives the wall test. Its width matters. This leaves a tenable reading in which something material persisted. The procedure cannot identify individual portions of energy or assign them a common history.

## The missing length unit

Set h′ = 2h, c′ = 2c, τ′ = τ. Double the width and offset of each taper and the work given to each. The spring coefficient depends on c/h, the gains depend on a ratio of lengths and the squared rate increment depends on work per length. Therefore q and p at corresponding indices agree initially and by induction at every step. Energies double. The unscaled neighbouring differences and tap rates also agree. At index offsets 160 and 201 the two separations are 4.1 and 8.2.

The [scale check](scale.csv) compares every rotor at each of 5,281 times for each lane through t = 132. The rows report cumulative maxima every 240 steps. Equality is numerical. A separate meter for energy, a measured physical spacing or a gradient divided by the true h could distinguish these worlds. The reader lacks those observations.
