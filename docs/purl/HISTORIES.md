# Three meanings of “again”

[Construction 49](README.md) · [Compare two instants](index.html#local) · [Compare two lives](index.html#reach) · [Original test](PROTOCOL.md)

The previous [Loom reader](../loom/READER_RESULTS.md) saw all points and knew when it had begun looking. Here we give that privilege to a laboratory and withhold it from the material. This lets us change the time origin, change a real past and change a cause separately.

## The laboratory's definition

1. Sample the [local shape](MODEL.md#the-observer-that-can-disappear) at 16 dates per unit. A place must appear after release. A side must be held at 17 consecutive samples. Count it once, at the seventeenth sample. Another side or a break starts a new run. A simultaneous confirmation keeps its multiplicity. No index wins the tie.
2. Take the first two confirmation dates on the ring, without skipping a previous sign or waiting for a favourable destination. For a strict pair require no initial place, two unique confirmations and disjoint triples.
3. Find the first nine consecutive samples with no place anywhere after the first confirmation. Require a positive lower bound on `4A³ + 27B²` at all points throughout all intervening numerical drifts. [The bound](../../research/aether-loom/src/probe.rs) uses the minimum endpoint sum of the axial slopes and lower bounds on the absolute values of the two linear factors in B. It covers reversed stages too. We reject an unresolved first gap, even if a later one looks better.
4. The later place must be born after that half unit. The old place must be absent at the new confirmation. Equal signs give a repeat. A different sign is an opposite. The test does not assert uninterrupted absence of the old place after the gap.

This rule can miss an earlier hold that falls between the sample dates. A held instant can also occur without a full record. The physical law receives none of these classifications.

## The warm survey

For seeds 0 through 2,047, use the [conditioned thermal preparation](../../research/aether-loom/src/prepare.rs) at T = 1. For r and p use the centred Gaussian velocities of a second draw with the seed increased by 2³². Every control shares the original four fields. The disconnected wave moves but cannot exert force on the original line. The initially still wave changes both the energy and the statistical preparation. Run for 64 units at 64 integration steps per unit.

| First applicable outcome | [Warm](warm.csv) | [Disconnected](free.csv) | [Still](still.csv) |
|---|---:|---:|---:|
| No record | 1,042 | 1,019 | 1,036 |
| First tied | 1 | 0 | 1 |
| Only one date, first unique | 488 | 540 | 552 |
| Second tied | 0 | 1 | 1 |
| Place at release | 151 | 132 | 124 |
| Overlapping triples | 166 | 167 | 166 |
| No gap | 8 | 9 | 7 |
| Unresolved gap | 3 | 4 | 5 |
| Later place born too early | 0 | 0 | 0 |
| Old place still or again present | 0 | 0 | 1 |
| Repeat | 94 | 79 | 82 |
| Opposite | 95 | 97 | 73 |

In the 94 warm repeats, [the proposed outward reaction](PROTOCOL.md#remove-the-keeper-of-dates) appeared on 47 first records and 46 second records. There were 19 inward-to-outward changes and 20 outward-to-inward changes. The other 55 retained the direction. Using this rule on these two equal groups yields 93 correct labels out of 188. The initially still wave gives 18 outward firsts and 41 outward returns in 82 pairs. Its apparent advantage starts with a special state. These paired counts describe a selected population. They cannot rule out every statistical use of local motion.

## Move the beginning of the book

[Restart](restart.csv) each of the 189 separated warm lines at the end of the gap with the full physical state and a new laboratory. All second records become firsts at the same points with the same signs. Both copies are advanced until the original deadline. Across 539,825 endpoints, including the cuts, all 96 floating-point components agree bit for bit each time. That is **51,823,200 equal values**. The two books refer to one physical history. This checks the absence of a counter in the medium and the dependence of the labels on the experiment's starting date.

## Change the past at a fixed present

Take the second confirmation of every warm repeat. Call its site j. In the prescribed final state, exchange the speeds at j+7 and j+8 modulo 16, in the axial, light or third motion or in all three. This preserves energy and total momenta. Every bond and every velocity through distance six is untouched. Integrate backwards to the original release date and run forwards independently. [The construction](../../research/aether-purl/src/twins.rs) uses time reversal only to prepare a comparison.

Of [376 alternatives](twins.csv), 86 started with a place and 193 reported a prior record. In 97 alternatives on 58 original lines the prescribed repeat becomes a first on the 16-sample screen. **Every one of these 97 had some earlier brief holding.** A window containing no earlier one-unit record is weaker than a past with no earlier sign.

In line 80 a positive sign held at 2 at tick 120. Its place was absent at 125, the first gap ended at 133 and a positive record appeared at 6 at 489. The axial exchange gives its partner no earlier record under this test. At the prescribed present its local numbers [agree exactly](local.csv). In two independent forward runs the initial conditions computed by reversing a finite-precision evolution do not land exactly on the prescribed states. The maximum difference in the fifteen numbers over the unit at 512 steps per unit is about 0.00000243.

[Refinement](lives.csv) keeps the prepared starts fixed. Counting every integration endpoint uncovers an earlier record in 6 of the 97 alternatives at 64 steps per unit and in 7 at 128. In four selected pairs we continued to 256 and 512. Lines 80, 1015 and 1796 retain the first versus repeat distinction at the intended visits. In line 25 a transverse exchange seemed to work until the extra hold was resolved. At 512 steps it lasts 1.00390625 units. Even in 80, rounding every input to three decimals over the observer's life can separate the two forward replays at 512. We therefore need a stronger example for exact agreement.

## One entire life

[Prepare two long lines](../../research/aether-purl/examples/purl_distance.rs) with the same energy. At 0 and its two neighbours, put axial speeds of opposite sign with magnitude 2.25 on the supports and transverse speeds `(−0.875, 1.75, −0.875)` across the triple. In B exchange the axial speed with p and the transverse speed with r at these three points. Both include an alternating background of magnitude 1/128 in a, b, r and p. A second, identical disturbance is placed at the antipode in both at release. We chose it by evolving the compact pulse backwards for three units on a 64-point line. This is an engineered example found in exploration. No later pulse is fired.

On the 32,768-point ring, at 64 steps per unit, A confirms a positive sign at step 123. Its place is last present at 155. Both lines have a checked gap from step 168 through 200. In B the no-place bound extends from release through time 3. No other chord except the two selected ones can fold on any of the intervening numerical drifts. The new place appears at 223, confirms positive at 315 and is last present at 347 in **both** worlds.

Each drift of the [explicit update](../../research/aether-purl/src/flow.rs) can propagate a dependence by at most two point indices. The kick can use a speed two places away after a one-place elastic update. With eight drifts and seven kicks a conservative bound is 37 sites per step. At step 384 the reach is at most 14,208. The nearest changed input is at least 16,382 sites from the nearest input to the observer. No global correction or normalisation runs in the step. By induction the local histories must agree, including before and after the observer's existence.

| Points | Steps per unit | Equal reads / total | Reach bound excludes contact |
|---:|---:|---:|---|
| 128 | 64 | 385 / 385 | No |
| 128 | 128 | 769 / 769 | No |
| 16,384 | 32 | 193 / 193 | Yes |
| 32,768 | 64 | 385 / 385 | Yes |

[All fifteen components were compared as bits](unheard.csv) before writing the scalar summaries. [Both arms](distance.csv) agree even when the laboratory supplies every one of those instants to a reader. Any deterministic function of that transcript alone must agree too. The reach argument is about this discrete update. The shorter rings' matches could depend on precision.

There was no inheritance from the old event to the distant new sign in the two separated constructions. Equality here establishes a limit on detecting **a previous occurrence somewhere**. When the old disturbance can reach the new site, the [reaction controls](RECOIL.md) ask whether it matters.
