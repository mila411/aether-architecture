# The cost after the last observer has gone

[Construction 49](README.md) · [Watch three copies](index.html#recoil) · [Protocol](REACTION.md) · [Forks in Rust](../../research/aether-purl/src/recoil.rs)

A bend stops being a place as soon as the second minimum disappears. The supports can still be passing one another. Through that remaining motion the old chord can keep making a wave. The free material knows only how far apart the supports are and how fast they move.

## Start three copies with the same past

At the first unique confirmation, or later at the first sampled loss of that place, fork the whole physical line. In the later test reject an intervening confirmation, a prior end of compression at an integration endpoint or a delay of more than eight units. There is no intervention on the free line.

| Copy | Old chord launches a wave | Old supports feel the extra force | External work |
|---|---|---|---|
| `live` | Yes | Yes | Zero |
| `off` | No | No | Zero |
| `supply` | Yes | Cancelled from outside | Signed work delivered by that chord to the wave |

Nothing else changes at the fork. All other chords remain reciprocal. The two controlled copies restore the ordinary law on the first endpoint with `s ≥ 0` in their own trajectories. New compression can drive the wave again. A supplied trajectory may emit a different waveform because its supports move differently.

## What failed and what worked

We count subsequent one-unit confirmations in the next 48 units. “Disjoint” excludes any triple sharing a point with the first. “Paid” requires a complete opening in all three copies and net live work into the third wave above 0.01. Outcomes here use the original 16 samples per unit.

| Question | [At confirmation](held.csv) | [After disappearance](lost.csv) |
|---|---:|---:|
| Eligible preparations | 1,005 | 948 |
| Paid | 511 | 439 |
| Both controls have a disjoint record, live has none, all eligible | 107 | 94 |
| Only live has a disjoint record, all eligible | 115 | 91 |
| Both controls have a disjoint record, live has none, paid | 47 | 38 |
| Only live has a disjoint record, paid | 55 | 42 |
| Both controls have a record anywhere, live has none, paid | 39 | 35 |
| Only live has any record, paid | 43 | 30 |

Require something stronger still. The successful copy's **very next record** must repeat the old sign after a checked global gap. If both controls succeed, they must repeat at the same new site. The losing copy or copies must have no disjoint record at all. Of the 439 paid comparisons after disappearance, **ten** meet this test in each direction. At confirmation it is thirteen each way. This additional count is a follow-up. The two equal counts do not imply a law of balance. These are conditional comparisons, selected in part by work on the live trajectory.

## A disappearing bend prevents a return

At point 8 on line 69, the first negative record is confirmed at tick 51. At 61 the place is gone, `s = −2.00864` and `ṡ = +0.39630`. All three copies have a checked gap ending at 69. On the disconnected copy a negative record is confirmed at point 4 at tick 344. On the supplied copy the same point confirms it at 340. The live copy has no later confirmation anywhere in the next 96 units, even at the denser resolution.

The following [longer replays](release.csv) count every endpoint at 512 steps per unit. Dates are **elapsed time from the loss**, as distinct from absolute laboratory ticks. The integration begins again from the thermal release at each resolution.

| Line | Work by old chord on live wave | Live first through 48 | Disconnected first through 48 | Supplied first through 48 |
|---|---:|---|---|---|
| 69 | +0.515683 | None | 4 − at 17.6465 | 4 − at 17.4355 |
| 306 | +0.772205 | None | 7 + at 16.8223 | 7 + at 16.8262 |
| 18 | +0.266683 | 4 − at 34.7383 | None | None |
| 80 | +0.778393 | 6 + at 22.7363 | None | 9 − at 38.8164 |

On 69 the supplied work is +0.552687. The longest live hold in the first 48 units is 0.376953. On 18 the opposite happens. Both controls eventually find records **elsewhere** in the second interval. The original point 4 receives one only on the live copy within 96 units. On 80 the supplied copy finds a different sign at a different point. A missed date, a changed destination and no later record in the entire window are different observations.

## The old wave can push the other way

[Isolate](../../research/aether-purl/src/part.rs) the third motion driven by the old chord alone between loss and opening, starting with zero contribution at the fork. The third wave is linear for prescribed source motions. Reuse the actual path of the supports, propagate this part freely thereafter and let the material see only the complete wave. This decomposition exists in the laboratory.

On line 69 the part's own energy is 0.180237 at opening. The old chord did 0.515683 of work. Motion already present can interfere with the part. Even the work done on the wave and the energy needed to remove one component are generally different when other chords drive it at the same time.

| Line and tick | Exchange force on the new right support | Contribution from the old chord after loss |
|---|---:|---:|
| 18 at 728 | +0.723684 | −0.070590 |
| 80 at 489 | −1.301515 | +0.001075 |
| 69 at 344, using the disconnected copy's date | −0.305133 | +0.055378 |

The signs oppose one another over **all 17 sampled instants** ending on each of these dates. On 69 the free line does not have a held sign there. [The traces](motion.csv) use the same actual receiver geometry in both force columns. The first column is the contribution of the whole third wave. The supports also feel the ordinary elasticity and neighbouring chords. We [checked the source independently](CHECKS.md#two-ways-to-follow-the-old-wave) using normal modes.

## What removing a wave means

Let W be the complete third motion at opening and U the emitted part, in the energy coordinates `(r,p)`. The change under `W → W + aU` is `a W·U + a² |U|²/2`. Subtraction uses `a = −1`. Reflection uses `a = −2 W·U / |U|²` and preserves energy. It reverses the projection of the entire wave, including older motion. These are laboratory interventions.

On 18 and 80 subtraction leaves a confirmation at the same site in the first 48 units. Reflection removes it for that interval. On 69 neither intervention restores a hold in the first 48. Subtraction gives a later one. The supports have already moved during emission. Taking away a wave afterwards cannot undo that movement.

Some later observations are sensitive. For 915 after subtraction, a second confirmation at tick 1,269 at 64 steps per unit is absent at 128, 256 and 512 in the same window. For 306 after subtraction, only 512 sees another confirmation in the second window. [Keep the different dates](release.csv).

## Necessity on one date

For the 94 warm repeats, [ask about the original destination and date](causes.csv). At the original confirmation, removing exchange at the old chord prevents the intended later hold on that date in 78 cases. Supplying it from outside gives 76 absences and one opposite sign. Of 93 eligible later forks, disconnection after loss gives 64 absences and two opposites. Supply gives 61 absences and three opposites.

In 47 cases the old height admits an alternative on the other side of the saddle at the same energy. Changing just that height leaves 46 absences and one opposite at the appointed time. That one case, 1988, is an invitation to test an altered past. The instantaneous replacement is an intervention, and a later sign can still arise at another place or date.

None of these mechanisms consults whether a memory was lost. They establish that a physical remnant of the disappearing shape can hinder or help another. Its pressure direction need not identify its origin.
