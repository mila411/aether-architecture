# A receipt with three possible histories

[Compare the hands](index.html#receipt) · [Full runs](trials.csv) · [Local records](hands.csv) · [Joint law](JOINT.md)

At **8.315498** the right shutter closes. At **9.990704** its spring load has received enough for the old witness of mutual work. By then the job on the left can have happened, still be in the future, or be beyond the total remaining supply.

These are laboratory dates on the shared soft guide at n = 2,048. The two hands have no common clock. The right discharges a spring on its first bill receipt. The later spring payment is a separate event. Neither tells the receiver who sent the light.

## How the load works

Keep [Reed's matched bridge and local fee](../reed/REED.md#what-counts). The two first local clock pitches release the two lamps. A shaft receives raw power from [Shuttle](../../research/aether-shuttle/src/bridge.rs) and a fraction λ of any absorbed spring power. The rest of the spring input ends at a separate load. For shaft power P, price p = 0.375 and fee c = 0.0095, emit

~~~text
B = c P / (p+c)                 bill velocity = (B, √(B(1−B)))
~~~

The squared norm is B. A stroke occurs when cumulative retained work reaches p. One transverse displacement **at launch** then equals c. At reception the [hand](../../research/aether-yoke/src/hand.rs) integrates a single composite field. Either its dose or its signed first displacement closes the shutter upon reaching c. The threshold is fixed by the source fee. There is no supplied division by which to adjust it. Motion can undo a displacement after its first crossing.

Before closure the shaft catches any surplus above p. Closing stops collection and allows the spring to radiate power 2A exp(−2a) at age a for closure charge A. Integrate that decay over a strip and emit its mean power. A premature closure on the receiving shaft can leave a permanently empty catch. There is no new work at a closure.

## Connect the load on the left

Lock the joint through. The [old loop](../reed/REED.md#an-unearned-receipt) returns with right closure 8.712453 and left stroke 9.717696. Release it at the same initial angle. Give it inertia and resistance 0.01. With full recycling **on both sides**, the dates move to 8.315498 and 9.325882. Hold the right spring and the left still has only 0.37441014 at the cut. Send the spring light into the right shaft alone and the left cannot finish.

For the cleaner comparison, **always put the right spring arrivals in a separate absorber**. Vary only the left fraction.

| Run | Left fraction | Left work by 16 | Left stroke | At the right spring mark |
| --- | ---: | ---: | ---: | --- |
| `empty` | 0 | 0.37441014 | Outside the budget | Impossible under this supply |
| `one-percent` | 0.01 | 0.37505425 | 10.584348 | Still ahead |
| `full` | 1 | 0.45833336 | 9.325882 | Already done |

At zero feedback the unused bridge work is bounded by 0.00000173626. Even granting it all and a numerical margin 0.00001 leaves the left below price. The left catches nothing. No left spring light enters the joint. The right still receives **0.06077738** from the spring channel by 16, above 1/128. Only the right spring populated that channel. Its subsequent energy also depends on work exchanged with the moving parts.

At 1% the left receives 0.06604214 in the spring channel by 16. Only 0.00066042 re-enters the fee split. At full feedback the left finishes before its own shutter closes at 9.501268. That lets it catch a surplus and emit a second discharge. The different end states follow from the local charging rule.

## Count only light that could have helped

Trace the first left stroke in `one-percent` back to the joint. Integrate work only up to the front that reached the hand then. The [front account](fronts.csv) differs from the [simultaneous final cut](costs.csv).

| Through that front | Energy |
| --- | ---: |
| Spring input from right | 0.1290788513 |
| Spring output towards left | 0.0654318584 |
| Spring output towards right | 0.0448929051 |
| Net spring work into joint | 0.0187540879 |
| Work returned to the bill modes | 0.0169995115 |
| Dissipated by brake | 0.0016675614 |
| Remaining kinetic energy | 0.0000870150 |

The last three entries sum to the net spring payment within rounding. They do not identify individual packets. Both bill components and the spring mode push the same bearing. The stroke consumes only its connected share of the left output, together with the bridge drive. The right output is measured at the joint and may still be travelling. Turning the divider is already in the price.

The calibrated displacement test also fails. In `reed-travel` the right shutter never closes by the cut. In `travel-empty` it closes on displacement at **8.540409** despite the left being out of reach. In `travel` it closes at the same instant and the left finishes at 9.547773. The source still pays for each displacement. The new joint has removed the inference about its origin.

## What the waiting process hears

Compare all seven local quantities on the right at every sample, including zero. The [first 22,435 rows](prefix.csv) agree bit for bit across the three left fractions. The first difference is at 10.954590, after even the later stroke. The comparison uses the full mesh. The [small film](samples.csv) is for display. The common history has a causal explanation. A change in the left wiring first has to meet returning energy and send a disturbance back.

The [adapter](../../research/aether-yoke/src/wire.rs) can emit W for a closure, a displacement, a stroke or a paid reply. The last requires an independent return load, local closure with surplus above 10⁻⁷, and a received 1/128 checked with a 10⁻⁹ margin. A payment recycled at this hand cannot also buy that witness. T marks the selected local pitch. Only those letters go to the unmodified [Ebb standby](../../research/aether-ebb/src/client.rs).

On the right in all three worlds, the [actual processes](processes.csv) at n = 128 give T then W at pitch 3 (`copy` then `duplicate`), and W then T at pitch 4 (`original` then `wait`). Lock the empty control through and the latter yields only T (`copy`). A delay policy can suppress a replacement on a job that will never finish. The words describe process decisions. The standby does not implement consensus.

## Resolution

The [second calculation](../../research/aether-yoke/examples/audit.rs) starts from the same Shuttle source. It marches on medium time, interpolates cumulative launch records, solves the moving surface with the positive characteristic root of a quadratic, and advances the continuous angular equations by fourth-order Runge–Kutta. It has its own contacts and release calculation. It averages intercepted energy over swept intervals and can smear a release edge. Comparison with the characteristic solver tests the integration, leaving the source model and constitutive assumptions in common.

One angular step at n = 128 left residuals as large as 3.60×10⁻⁶. Two trials exceeded the 10⁻⁶ acceptance limit. The [table](medium.csv) retains these rejected residuals. Four angular steps per interval bring the maximum to 1.01×10⁻⁸ or less. At n = 4,096 the left stroke at 1% occurs at 10.584727 and 10.586012 in the two integrations. Both place the right payment before it.

At **0.915%** of returning power on the left the calculation is too close to the threshold. This case was chosen after examining the [transfer sweep](transfer.csv).

| n | Left stroke by fronts | By medium time | Retained by fronts |
| ---: | ---: | ---: | ---: |
| 128 | 13.469632 | 11.799668 | 0.37500314 |
| 256 | 14.157149 | 15.636952 | 0.37500046 |
| 512 | — | — | 0.37499967 |
| 2,048 | — | — | 0.37499945 |
| 4,096 | — | — | 0.37499945 |

A sharp numerical first crossing is insufficient here. The verdict stays open at every spacing. More generally we report a positive verdict only above price plus the margin. A negative verdict needs an upper bound on future work. A missing mark at 16 by itself supplies none.

[Leave the clock alone and silence the left bill](SILENCE.md) · [Measure the flight without a source label](BLIND.md)
