# Two histories after the last place goes

[Construction 48](README.md) · [Watch the two pasts](index.html#twins) · [Change the experiment](SHUTTLE.md)

## The ordinary succession of signs

Continue from each of the 1,029 first confirmations for a further 48 units. In all of them there is a half unit with no double minimum anywhere at the nine sample times. Wait for the first new one-unit record whose three sites are disjoint from the old three. Require a unique first site. The supports count even when their motion is small. A cyclic separation of three is sufficient.

| Old sign | Later + | Later − |
|---|---:|---:|
| + | 134 | 129 |
| − | 121 | 115 |

Of 1,029 histories, **529** have no such later record, **one** has a tie and **499** have a unique destination. Of those, 249 agree with the old sign and 250 reverse it. This is weak evidence for a general rule of repetition. It is compatible with particular histories carrying a distinction. The [table](elsewhere.csv) also records the first later event without the separation requirement.

## Change just the old height

A coincident sign in one history cannot establish inheritance. At the first confirmation, try the other minimum of the instantaneous [conditional potential](MODEL.md#an-instantaneous-local-question). Seek a point there with the same potential energy on the corresponding inner or outer flank. Keep the two endpoints, all other positions and **all velocities** fixed. The change in one height alters two adjacent differences by equal and opposite amounts. It preserves both closures, momentum and energy. A laboratory intervention could have a cost even when the net energy difference vanishes. These are alternative initial conditions.

In 504 of 1,029 lines the alternative exists and is held. Reversing its velocities at the fork and integrating back to the survey release finds **175** with both an earlier single minimum and at least a unit of previous confinement. The partner is constructed, so this fraction is conditional on the fork and choice of flank. No sampling weight from a second thermal draw attaches to it.

Continue each pair freely. Find the first sampled half unit without any place anywhere in **both** lines. Then look for the earliest time at which the same disjoint site has held a sign in both copies for the required interval. Choose by place and duration before comparing signs. This criterion allows intervening records at other sites. Of 46 one-unit meetings, only 20 use the first later site in both histories.

| Common interval | No meeting | Same answer to both pasts | Both repeat | Both reverse |
|---|---:|---:|---:|---:|
| ¼ | 348 | 92 | 30 | 34 |
| 1 | 458 | 33 | 6 | 7 |
| 2 | 488 | 11 | 4 | 1 |

[All 504 alternatives](partners.csv) · [Selection code](../../research/aether-loom/src/cross.rs)

## Require the past to have been lived

Recompute all 46 one-unit meetings from thermal release at 32, 64, 128 and 256 ticks per unit. The first gap or meeting details change in seeds 610 and 992. At 64, 44 gaps have a strictly positive [drift bound](MODEL.md#heat-precision-and-the-gap). Seeds 72 and 1948 do not. Failure to certify an absence leaves it open.

For different answers, also require that both old shapes held their respective sides for the previous unit, that both new shapes held for a unit, that the old place is absent at the new confirmation and that the first joint gap is certified. Inspect the holding windows at each integration endpoint. Six pairs meet these checks on all four grids with the same dates and locations. Dates below count sixteenths after the fork. The gap ends at the indicated date and starts eight readings earlier.

| Seed | Sites | Old A / B | Gap end | Joint confirmation | Later A / B | Gap bound at 64 |
|---|---|---|---:|---:|---|---:|
| 14 | 9 → 13 | − / + | 45 | 336 | − / + | 0.889 |
| 91 | 1 → 10 | − / + | 44 | 604 | + / − | 0.119 |
| 322 | 15 → 5 | + / − | 59 | 477 | − / + | 0.071 |
| 336 | 11 → 0 | + / − | 85 | 463 | − / + | 0.014 |
| 1526 | 6 → 15 | − / + | 134 | 609 | + / − | 0.802 |
| 1624 | 14 → 6 | + / − | 48 | 706 | + / − | 0.172 |

A [second solver](CHECKS.md) in absolute coordinates recovers these twelve histories from their fork states. [Refinements](refine.csv) · [States](snapshots.csv) · [Time series](passage.csv)

## The cost of a delay

In 1624, site 14 is first confirmed at 468/16. The heights at the fork are +0.780135 and −0.669079. The old double minima disappear by offsets 33/16 and 40/16 at the survey cadence. Both lines have only one minimum at every site through [40/16, 48/16]. At the end of that interval the heights at site 6 already differ by 0.0003925. The two lines carry different motion in the absence of any place to hold a sign. They are **not** identical states reaching different futures.

Site 6 is eight positions away. Each history separately chooses that site first. At +706/16 the signs there have differed for a full unit. At +722/16 both pass the two-unit test.

Relieve the pressure for only the first quarter unit in A. The laboratory removes 0.012612 units of energy. The first loss of the old place moves from tick 130 to 131 at rate 64. At 2,048 steps per unit an independent integrator brackets the two losses within one step of 2.02393 and 2.03467. The original half-unit gap still passes. The longest later + span at site 6 from time 3 through 48 falls from 4,835 to 1,054 intervals of 1/2,048. The interrupted copy misses a full unit even with freedom to move the reading date. In B the same intervention advances the loss by three ticks at rate 64 and the later sign survives. The force changes a trajectory. The delay alone is not an isolated cause.

### Disturb the surroundings

For each of the six selected pairs rotate the relative mass-scaled velocity of one neighbouring pair outside the two triples, preserving its mean. Apply the identical rotation in A and B. Test every eligible bond and both directions, keeping the old dates and signs fixed. The two histories still start with only one height different.

| Absolute angle in radians | Both old and new windows, gap and absence survive |
|---|---:|
| 1/65,536 | 96 / 96 |
| 1/1,024 | 86 / 96 |
| 1/64 | 40 / 96 |
| 1/4 | 6 / 96 |

These are disturbances of selected successes. They share backgrounds and are not independent trials. For seed 1624 the corresponding counts are 16, 16, 8 and 0 out of 16. [Perturbations and brief controls](nearby.csv)

The experiment establishes a dependence of later local confinement on a past local degree of freedom in these comparisons. A reader who only sees the later sign still lacks the sign convention, the choice of history and a reliable address.
