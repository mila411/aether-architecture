# What a remnant can move

[Open the instrument](index.html#history) · [The primary field](FIELD.md) · [All records](README.md) · [Rust](../../research/aether-vestige/src/junction.rs)

The [service](PROCESS.md) demanded a reason for a payment. Here we simply spend it. Can two different pasts do different work under exactly the same later illumination? The decision to build this instrument followed the [first interventions](FOLLOWUP.md). No component waits for a particular date.

## A receiving place can prefer a history

Change just the initial sign of the motion at one site of the advancing stack. At draw 1/16 the site still sees the same later light. In [pairs of preparations](pair.csv) the initially aligned twist fails to form a second complete rotation by 47. Its mirror completes one at 43. Start the column with two equal rays of amplitude 2 instead and the preference reverses. All these starts complete their first turn at 4. Reversing the entire column preserves the preference.

The mechanical twist costs 4.5, the optical start 4. We sampled 33 angles `jπ/32` for j from −16 to 16 at each energy, adjusting the rate and including the reflected local launch. In the [fixed-energy test](phase.csv) a whole column prepared at energy 4 supports 24 renewals in 66 cases. At 4.5 the count is 54. Varying only the local motion under the original upstream field gives 37 and 53. Angle matters even at fixed energy. The two preparation methods can even have identical futures at zero angle, as in [the mixed starts](FIELD.md#how-much-equality-was-supplied).

Take a released amount W on port s to a cold [receiving contact](../../research/aether-vestige/src/glass.rs). Its local energy unit costs μ primary units. One bond later each of its two incident amplitudes is `s √(W/μ)`. The pair costs exactly W. Its outgoing light escapes. Its local payments are multiplied by μ before use. This conversion, matched splitting and the one-way outlet are supplied. They allow the same contact equations to run at a smaller scale.

At μ = 1/1024 and draw 1/8, the mirrored twist sends positive work at 2 and negative work at 38 and 44. The downstream contact first pays **positive** at 47. Clear only the secondary motion after 23. Both late inputs are unaffected. The first payment is now **negative** at 41 and the rotation completes at 44. Blocking either late payment individually eliminates secondary work through 47. Clearing either the primary remnant after 23 or the turning peer on layer 37 after 22 also eliminates it. In the [longer run](window.csv) the single payment through 47 becomes five through 111.

The first version of [controls.csv](controls.csv) cleared the receiver just before its meeting 23. The [original test](../../research/aether-vestige/tests/glass.rs) and the [stated account](TWINS.md) used just after. Both are retained as `dim_before` and `dim`. All eight pairs of outcomes agree. The division between removed and scattered energy changes. The intact [joint trace](coupled.csv) is unaffected.

## Make the two pasts equal in energy

Keep the primary draw at 1/16. Connect the paid outlets at position 0 on layers 0, 1 and 3 of the advancing stack. Reflect the initial twist on layer 0. Give the [four-port junction](TWINS.md) signed amplitudes `u, v, z, 0` where each nonzero input is `s √W`. The four outputs are

    (u + v + z)/2       (u + v − z)/2
    (u − v + z)/2       (u − v − z)/2.

This is an orthogonal transform. Drive two receivers with the first row and absorb the second. The three early payments at 2 have amplitudes `+a, −a, −a`. They reach the receivers at 3 as `−a/2, +a/2`. Matching energy has produced opposite signs. Subsequently, whenever only u is present both receivers get the same light. They coast even in darkness. The contacts at the two outlets have never completed a previous rotation. This part tests inheritance by fresh matter. The primary experiment separately tests re-formation after an actual turn has died.

Both receivers have the same material and a load that spends one fixed price per sufficiently large pulse, dumping the surplus. It cannot wait for a better offer, remember a previous stroke or ask which input led to the release. `Instrument::step` advances a live field and returns only the two stroke directions, with zero for no action. There is no tape driving this program. The pulse price, the direction convention, a fourth dark port and the three chosen terminals are material assumptions.

## The work that preceded its worker

* The first [two receivers](junction.csv) at μ = 1/4096 and draw 1/8 pay left negative at 41, left positive at 46 and right positive at 47. Retaining only the first answer on each side would require precisely the witness we removed.
* [Varying scale](scale.csv) at that draw gives no success at the stated price in 560 trials. [Varying draw](draws.csv) at the original scale gives seven usable intervals under the [first-payment test](PRICE.md). The largest, at 117/128, admits a price of 1/8192. There is one stroke each, left negative at 41 and right positive at 47 through slot 111. **The left motion reaches only 0.876412 of a turn.** The [continuation](repeat.csv) adds actions at 115 and 116 while the incident sequences still agree. They first separate at 153. The [earlier interventions](switches.csv) include exchanged, absent and sign-reversed contributions.
* At draw 17/32 and price 9/65536, [both paying episodes](both.csv) do complete turns, at 44 and 47. Both loads act again at 113. Doubling the numerical subdivisions from four to eight already introduces extra strokes at 67 and 68. The [integration study](mesh.csv) varies the source and receiver separately. The [material changes](soft.csv) include the loss of one ray and of the matched orientation. Fifteen [changed primary runs](changes.csv) encounter a flight too large to resolve. They are explicitly disqualified.

### Selecting a load without choosing an instant

Let the largest and second-largest releases be `L₁,L₂` on the left and `R₁,R₂` on the right, missing amounts zero. A fixed price c allows exactly one stroke per side in the inspected interval precisely when

    max(L₂,R₂) < c ≤ min(L₁,R₁).

The peaks must also have the early signs and occur at or after the first shared input, and the prepared pair must be verified. If a single pulse can buy several strokes the lower bound must also exceed or equal half the larger peak, with the bound itself excluded. [The search](TURN.md) requires a turn in the direction of each stroke **in the same uninterrupted episode**. A later turn in another episode cannot qualify it.

| Requirement over slots 0–111 | Choices in the [four-substep grid](frontier.csv) |
|---|---:|
| Tested scales and draws | 2,112 |
| Some price admits exactly the two desired strokes | 225 |
| Both paying episodes also complete the directed turns | 43 |
| Both complete and a price works even with repeated purchases per pulse | 14 |
| Both complete with the original price of 1/8192 and at most one action per pulse | 1 |
| Both have already completed at payment time, allowing any price | **0** |

All 43 left strokes precede completion by three or four slots. A body defined by its completed turn would have to perform work before it qualifies. These counts concern the tested grid and interval only.

## A second construction

Repeat the search with 8, 16 and 32 subdivisions. Intersect the price intervals across those integrations. The [2,112 intersections](refine.csv) leave 125 for the two strokes and 16 with both turns. The [selection](SELECTION.md) fixes the widest qualifying interval, `(0.000432504086655756, 0.0005905892546809525]`, and its midpoint. The resulting price is **0.0005115466706683543**, energy scale 1/3500, draw 51/64. There is no runtime adjustment.

The [six additional integrations](hold.csv) at 4, 12, 24, 48, 64 and 96 subdivisions join the three design runs in producing exactly the following two strokes through 111. These are numerical consistency checks of a fitted device. Conservation alone does not certify timing. See [Cieśliński and Ratkiewicz on pendulum discretizations](https://arxiv.org/abs/0810.1378).

| Slot | What arrives in [the 24-substep run](rebuild.csv) | What follows |
|---:|---|---|
| 3 | −9.34603 and +9.34603 | Each local energy is 0.729636, below the unit barrier. |
| 38 | Darkness at both | Energy is 0.272570 each. Left rate +0.521008, right rate −0.521008. |
| 39 | −3.933618 at both | Left energy 5.226826, right 1.858383. |
| 40 | Darkness | Left spends in the negative direction. |
| 43 | Darkness | The paying left motion completes its negative turn. |
| 45 | −6.537360 at both | Right spends in the positive direction. |
| 47 | Darkness | The paying right motion completes its positive turn. |

After the opposite pair, both incident histories agree through 124 in this run. The first unequal pair is at 125. The right acts again at 127. At initial rate −1.999 both act again by 103 even under equal later illumination. In the 4-substep check the first unequal input shifts to 153. Slots 0–111 describe a finite observation. The load has no end condition. `vestige rebuild` prints every action through 159 including the five extra ones.

## Where the distinction resides

The [last test](LOCATION.md) freezes this instrument. After each slot from 3 through 38 in a separate run, change the two motions. Both remain below the barrier throughout the cuts. At 38 a total of 0.00884191526 in primary energy units is already on the final two bonds. No intervention touches it. All [180 trajectories](location.csv) use the same incident light, including the early signed pair. Compare **entire** action sequences through 111.

| Change after 38 | Left actions | Right actions |
|---|---|---|
| None | − at 40 | + at 45 |
| Exchange both motions | + at 45 | − at 40 |
| Exchange phases only | − at 40 | + at 45, + at 72 |
| Exchange rates only | + at 45, + at 72 | − at 40 |
| Erase both | + at 104 | + at 104 |

* The whole exchange reverses the two scripts at **36 of 36** cuts. The clearing produces the same positive stroke on each side at 104 for every cut. Both later inputs can therefore produce fresh work in a place whose old distinction has been lost.
* At the cut the two states are `(q,p)` and `(−q,−p)`. Each coordinate exchange preserves each contact's instantaneous energy. Exchanging just one coordinate reproduces either full ordered script pair at **0 of 36** cuts. At eight cuts both loads stay silent after either partial exchange. At 10 and 38 a phase swap gives the original two actions before producing extra work.
* Since swapping phase and swapping rate produce interchanged pairs of states, their later scripts must exchange under identical input. They do. The old light on the left was negative. Its rate is negative at 17 of the 36 cuts and positive at 19. The instantaneous sign is a poor substitute for the full motion.

This is a way to spend a surviving difference without a reader that knows what it means. The experiment establishes sensitivity to the joint motion in this apparatus. It does not identify a minimal representation of memory, establish personal continuity or infer who sent the late light.
