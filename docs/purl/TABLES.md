# Reading the 23 tables

[Construction 49](README.md) · [Reproduce](CHECKS.md) · [Material](MODEL.md) · [All preparations](PROTOCOL.md)

The archive has 31,614 data rows and 23 headers. One row can be a complete trajectory, one point or just one component. All files use comma-separated ASCII with one header. There is no cost or date column in the free material.

Unless qualified below, a tick is 1/16 unit since release. A **step** is 1/`rate` unit. A **duration** is in physical simulation units. Sites start at zero. Absent event dates and indices are −1 in the main screen. In the auxiliary dense screens some absent fields use zero. An unheld sign is 0. Require a present event and its applicable flags before using a numerical placeholder. The signs ±1 label sides of a moving saddle. Force is the extra axial force on the right support, positive outward. Work into the third motion is positive when the rest of the line pays.

## First and second

| Generator | Table | Rows | One row |
|---|---|---:|---|
| `purl_survey` | [warm](warm.csv) | 2,048 | Thermal line with reciprocal exchange |
| | [free](free.csv) | 2,048 | Same start with gain zero |
| | [still](still.csv) | 2,048 | Initially still third motion with reciprocal exchange |
| `purl_restart` | [restart](restart.csv) | 189 | A strict pair replayed from the end of its first checked gap |

`initial` counts places at release. `energy` and `third` are initial energies. `first,second` are confirmation ticks. `ties` counts simultaneous arrivals. `i,j` are centres. `born` dates the current place, `depth` the instantaneous reserve. `f,min,max` give the exchange at confirmation and its range across the 17-sample unit. `shear` is relative speed in the third wave. `power` is instantaneous signed work per unit time. `gap` ends the first candidate interval. `floor` bounds the negated discriminant throughout the numerical drifts. `gone` tests the old place at the second date. [Outcome order](HISTORIES.md#the-warm-survey). `error,violation` are maximum absolute discrepancies in the total energy and the six sums at sampled times.

In `restart`, `released` dates the old second record from the original release. `first` dates the same record from the cut. Add `gap` to compare. `checks` counts shared integration endpoints and `scalars` counts comparisons across the whole ring.

## Different histories

| Generator | Table | Rows | One row |
|---|---|---:|---|
| `purl_twins` | [twins](twins.csv) | 376 | A remote swap at one of 94 prescribed endpoints |
| | [causes](causes.csv) | 94 | Interventions at the old site, scored on the original second date |
| `purl_lives` | [lives](lives.csv) | 202 | Fixed starts at a given integration rate |
| | [boundary](boundary.csv) | 256 | One point in a start or prescribed endpoint for four selected pairs |
| `purl_distance` | [distance](distance.csv) | 8 | One member of a pair on a long or short ring |
| | [unheard](unheard.csv) | 1,732 | One integration endpoint for the pair |

In `twins`, `equal` checks the prescribed local state. `change` is the maximum component change anywhere. `visit,count,visit_site,visit_side,birth` describe B's first confirmation. `sign` asks what B holds at the original date. `clear` tests absence of even a short held sign before the intended unit, at sampled instants. `anchor_error` is the largest endpoint residual over the ring. `window,force` are maxima against the forward image of the original anchor backed up one unit. `error` bounds the replay energy residual. In `causes`, `open` counts integration steps after the first confirmation. Work is measured up to the opening or the target date. `after` dates a possible later fork at disappearance. `partner` means an alternative old height at equal energy was available. Interpret `turned` only in that case.

In `lives`, `a,b` are coarse classifications. `first_a,first_b` are first dense confirmation steps and `at_a,at_b` the latest unique confirmation steps at j through the anchor. `prior` is the longest other or interrupted earlier hold, as a duration. `birth,last` bound the comparison interval around the prescribed present with at least one place present. `complete` requires a joint absence after the visit. `hold,life` are largest component discrepancies in the one-unit and life intervals. `force,life_force` give corresponding pressure discrepancies. Change flags include a difference in the existence of a place. `q3,q5,q7,q9` and `life3,life5,life7,life9` test rounding every component at every endpoint after multiplying by 10 to the indicated power. `margin` is the minimum reserve for the expected side in the scored units.

In `distance` all dates are steps. Zero denotes no old event. `early` and `confirm` date confirmations. `old_last,birth,last` concern places. `radius` is the six-unit stencil bound and `separated` compares it with the support distance. `same` counts bitwise equal local tuples, including release. `other` counts other point-step pairs with a place. `gap,before,remote` bound the gap discriminant expression, the early single-line expression and the signed axial separation outside the two centres. In `unheard`, `old_a,old_b` are the two old signs and `well_a,well_b` are place flags. `place,side,z,force,power` refer to the antipode in A. `equal` compares all fifteen local components across both.

## Forks

| Generator | Table | Rows | One row |
|---|---|---:|---|
| `purl_recoil` | [held](held.csv) | 3,015 | One of three arms from first confirmation |
| | [lost](lost.csv) | 2,844 | One of three arms from the first eligible loss |
| `purl_release` | [release](release.csv) | 140 | Seven selected losses × five arms × four rates |
| | [separation](separation.csv) | 112 | A point at a loss in the 64-step calculation |
| | [motion](motion.csv) | 6,921 | A sample for three seeds × three arms × 769 ticks |

`fork` is an absolute tick. `open` is a step **relative to the fork**. `s,ds` give initial chord and speed in the fork tables. `into,min,max` give final and extreme cumulative work on the third wave from the selected chord during the intervention. `external` includes supplied work. `all,remote` count new confirmations anywhere and on disjoint triples over 48 units. `second` is the absolute tick of the next confirmation. `away,multiple,k,mark,new` are the corresponding tick, multiplicity, centre, sign and birth of the first disjoint confirmation.

In `release`, `j` is a fixed receiver for comparison. `emitted` is the isolated wave energy at opening and `cross` the inner product of that component with the remaining wave. `second,place,sign` refer to the original screen over 96 units. `any,remote,at` are first dense one-unit holds anywhere, on a disjoint triple and at j, **in steps from the fork** through 48 units. The dense counter begins empty at the fork and includes ongoing holds if they persist another full unit. `next,next_j` continue the count through 96 in the same coordinates. `span,far_span,span_j` are longest durations in the first 48. `part_error` checks the energy of the isolated part against its own driving work.

In `motion`, `tick` is absolute. `s,power,into` concern the old chord. `part` follows its isolated wave. `target,well,side,z,reserve,force` describe the chosen new chord. `source_shear,source_force` use only the [old component](RECOIL.md#the-old-wave-can-push-the-other-way) at the same actual receiver geometry.

## Building and breaking an operation

| Generator | Table | Rows | One row |
|---|---|---:|---|
| `purl_turns` | [turns](turns.csv) | 3,999 | A turn of a velocity triple at release |
| `purl_reserved` | [reserved](reserved.csv) | 3,120 | A design with a disturbance or a reference at one resolution |
| `purl_nearby` | [neighbourhood](neighbourhood.csv) | 476 | A smaller disturbance of design 1118 |
| `purl_session` | [narrow](narrow.csv) | 24 | Four pairs at six rates |
| | [arrivals](arrivals.csv) | 160 | One point at release for ten trajectories |
| | [local](local.csv) | 165 | One of fifteen local components at eleven instants |
| | [windows](windows.csv) | 1,607 | Every other step around a visit at 64 steps per unit |
| | [exits](exits.csv) | 30 | One of three controls at the birth of the new place |

In `turns`, `seed` names the original line. `mode,k` specify which speeds to turn and the numerator in 32nds. `a,b` are A's second and B's first tick. `force_a,force_b` are signed minima in magnitude across the sampled unit, with zero for a change of direction or a missing event.

In `reserved,neighbourhood,narrow`, `design` selects a [fixed preparation](RESERVED.md). `seed` selects an added perturbation of variance parameter `2^(−bits)` when `bits` is positive. Zero means no addition. `divisor` additionally scales the amplitude. `i,j,side,dir` are the requested source, receiver, sign and A force direction after spatial rotation. `a` classifies A. `first,gap,second,b` are ticks. `fa,fb` are sampled signed floors. `result` tests the coarse assignment. `dense` strengthens it over the unit and `whole` over the place's life. `second_step` and the suffixed `first,birth,closed` are integration steps. `clean` concerns all held instants in the current place. `long` counts successive correct endpoints. `pass` checks order, margin and direction through the unit. `force` is the minimum correctly oriented signed force there. `margin,impulse,work` give the corresponding minimum reserve, signed impulse and energy transfer. Consult [the exact criterion](../../research/aether-purl/examples/common/criterion.rs) before interpreting partial or failed visits.

The session names `triple,whole,rare,push` identify 80, 1118, disturbed 514 and 915. In `local`, `n` indexes the [fifteen inputs](MODEL.md#the-observer-that-can-disappear) from zero. `twin` is a prescribed state only. In `windows`, `k` counts steps from release and `tick` is the reference tick. In `exits` the control begins at the place's birth and continues through the last endpoint before the free place disappears. `side,held` test the reference instant. `longest` counts consecutive endpoints. All saved states use the field order `x y r a b p`.
