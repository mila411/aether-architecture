# A force can distinguish two preparations

[Construction 49](README.md) · [Watch one life](index.html#life) · [Disturb the line](index.html#spread) · [Settings in Rust](../../research/aether-purl/src/design.rs)

We tried to make something useful to the medium out of [a poor historical test](HISTORIES.md#the-warm-survey). Supply two different initial motions of the **same energy**. Require a future place to hold the same sign in both. Let the pressure at that place push the supports in opposite directions. No count, clock, direction switch or sign detector is connected to the force.

## One mark, two directions

In line 1118 the first negative record appears at point 2 at tick 485. A checked gap ends at 554. At 757 a new place at 14 holds another negative record. Call this preparation A.

In B turn **only the initial third velocities at points 1, 2 and 3** through 6/32 of a revolution around their common mean. All fifteen initial components at 14 are unchanged. The sum and sum of squares of the three speeds are preserved. At tick 824 the line's very first record is negative at point 14.

| What the new supports experience | A · return | B · first |
|---|---:|---:|
| Side on every held sample of that place | − | − |
| Direction of the exchange on the right | In | Out |
| Smallest force magnitude in the scored unit | 0.335039 | 0.295978 |
| Impulse on right support in that unit | −0.920071 | +0.465090 |
| Work into third motion there | −0.813653 | +0.044683 |
| Smallest confinement reserve in the unit | 0.00006644 | 3.656713 |

These [measurements](narrow.csv) use 2,048 steps per unit. The pressure direction distinguishes the pair at **every integration endpoint with a held side from birth to loss**, at all six rates from 64 to 2,048. We count short holds even outside the scored unit. No direction is promised when the side is loose. The impulses and works are trapezoidal integrals over the unit ending at each 16-sample confirmation. They are diagnostics. The law never selects such an interval.

A support experiences all forces on it. The measured impulse is one term in its momentum balance. The result is a mechanical distinction between these two preparations. A new observer given some other preparation has no warrant to translate inward into “again”.

## Which part of the old motion did it need?

Changing the [exchange at point 2](causes.csv) starting at the original confirmation removes the intended hold at 14 on its original date, for both disconnection and outside supply. Wait until the original place first disappears at tick 538 and try the same changes. **The hold survives both.** The remaining net work of the old chord on the free third wave is only −0.00011338. This experiment gives no evidence that 1118 needs the final act of losing the place.

We also tried [disconnecting the new chord itself](exits.csv) at its birth. Both intended holds in 1118 persist at their appointed instants, even with its local exchange cancelled. The sign and the ability to do this particular work can come apart.

## How we found it

The [search rule](DESIGN.md) used the original 94 warm repeats. Forty-three kept one direction of pressure through the later sampled unit. For each we [rotated](../../research/aether-purl/src/press.rs) the three axial, light or third speeds at the original site by each nonzero multiple of 1/32 of a turn. This gives [3,999 trials](turns.csv) with a known alternative. All start at release. Only B's first record may answer A's second.

| First failing condition or output | Trials |
|---|---:|
| Missing or tied first | 828 + 2 |
| Wrong place | 3,024 |
| Wrong side | 68 |
| Pressure changes direction or reaches zero | 23 |
| Same pressure direction | 35 |
| Return out, first in | 10 |
| Return in, first out | 9 |

We ranked by the weaker of the two force floors and retained one turn per seed for each polarity. [Twelve preparations](RESERVED.md) survived. At each of 64, 128, 256 and 512 steps per unit, all twelve pass the 17-point test, eleven pass at every endpoint in the unit with the right event order, and one passes throughout the lives of both receiving places. The failures remain in the tables.

## The visit we missed

For each of those twelve, add the same previously unused thermal disturbance before the turn, rotate both rings together and allow the dates to move. This tests both sensitivity and the absence of a privileged address. The 64 perturbations at each amplitude are reused across the twelve designs.

| Variance parameter of addition | Pairs | Sampled | Dense unit and order | Whole life |
|---|---:|---:|---:|---:|
| 2⁻²⁴ | 768 | 419 | 407 | 1 |
| 2⁻¹⁶ | 768 | 71 | 70 | 0 |
| 2⁻⁸ | 768 | 0 | 0 | 0 |
| 2⁻⁴ | 768 | 0 | 0 | 0 |

At 64 steps per unit the sole [whole-life result](reserved.csv) was 514 with perturbation 49214. At 128 it still worked. At 256 the record intended to be second became third. At 2,048 the missed first occurs at step 28,578, around time 13.954. The [independent calculation](CHECKS.md) also finds three visits. Even a perfect pressure history at the later place would have answered the wrong question.

## How little room

The [follow-up](SENSITIVITY.md) used 32 new disturbances around 1118 at variance parameter 2⁻²⁴. Divide the amplitudes of **all six added fields** by the divisor. The original line stays warm. The two main resolutions have to pass on the same disturbance.

| Divisor | Dense at both 128 and 512 / 32 | Whole at both / 32 | Whole at 2,048 / 4 |
|---:|---:|---:|---:|
| 1 | 0 | 0 | 0 |
| 4 | 0 | 0 | 0 |
| 16 | 2 | 0 | 0 |
| 64 | 15 | 3 | 1 |
| 256 | 29 | 19 | 4 |
| 1,024 | 32 | 32 | 4 |
| 4,096 | 32 | 32 | 4 |

[Each row](neighbourhood.csv) includes the unsuccessful preparations. The finer checks use every eighth disturbance. These counts establish a small family of functioning inputs. They supply no guaranteed neighbourhood, equilibrium operating temperature or probability of recognising a past. The operation is selective enough to deserve its counterexamples.
