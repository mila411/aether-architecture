# Who paid for the question?

[Construction 44](README.md) · [Reader](READER.md) · [Move the payment](index.html#balance) · [Three sources](input.csv) · [Skin exchange](swap.csv)

## Measuring speed in order to push

The standard read gives B the same kinetic work $D$ in every trial. This calls for a measurement of the old speed $v$. Compare two ways to supply the input without that measurement by the **source**. Put $m=8$ and $u=\sqrt{2D/m}=0.9015223\ldots$. Each pair uses a relative coordinate. A positive velocity means a definite choice of direction.

| Boundary | New B speed | Work or energy in | Energy out |
|---|---:|---:|---:|
| `dose` | $\sqrt{v^2+u^2}$ | $D$ | 0 |
| `kick` | $v+u$ | $D+muv$ | 0 |
| `impact` | $u$ | $D$ | $mv^2/2$ |

A specified impulse does different work on an approaching and a departing pair. In the collision control the source arrives with a specified speed and leaves with the old speed of B. This ideal equal-mass exchange conserves the momentum and kinetic energy of the two relative motions. The bench still provides the source at an appointed date. Its trajectory and return are outside the model. None of these inputs is a self-starting clock.

Give each source the same two appointments or skip the first one. Use the ten histories of the [thermal interventions](MEMORY.md). With the 64-unit wait the three methods agree in every history. A single push at the second appointment never causes a slide. With both pushes, only opposed histories slide on the second. The work varies. At eight units the three sources tell different stories.

| Gap | Mesh | Matched work | Fixed impulse | Equal masses |
|---:|---:|---:|---:|---:|
| 8 | 2 | 0.002239 | 0 | 0 |
| 8 | 4 | 0.008995 | 0 | 0.003991 |
| 8 | 8 | 0.012402 | 0 | 0.007426 |
| 64 | 2 | 0.009238 | 0.007013 | 0.009237 |
| 64 | 4 | 0.017770 | 0.015584 | 0.017769 |
| 64 | 8 | 0.021974 | 0.019799 | 0.021973 |

Entries are actual second **dry work** for A negative and C positive over 32 units. No aligned pair slips, no first push slips and no waited copy slips. All terminal force bounds are below 3.046. Across all five opposed histories at the short gap the matched input gives five slides, equal masses four and fixed impulse zero. The omitted collision slide occurs at mesh 2 with A negative. Reversing both initial signs while still pushing in the positive direction recovers a slide.

At eight units on mesh 2 in that exceptional pair, B moves at about −0.058 just before the second push. Net work at the boundary is 3.250970, 2.834355 and 3.237601 respectively. The equal-mass trial exports 0.013369. At 64 units the corresponding export is only $6.63\times10^{-7}$. The reader can operate without a source that measures B under some conditions. Changing what arrives matters even when the old hand can no longer make a unit mark.

## Who paid for the skin?

At 128 prepare the matched thermal twin and take the skin temperature at B from the other primed history. The laboratory can change that one reservoir and compensate at two distant backings. Could a signal from the latter be responsible for the change of answer?

Cross the skin intervention with its compensation. `none` changes nothing. `skin` changes only B's skin. `ends` pays the difference at the far ends without changing the skin. `both` does both. `local` pays the difference at the backing under B instead. The two single edits intentionally change the budget. The last two hold it fixed.

* In all ten [original histories](swap.csv), changing the skin alone flips the decision. Compensating at the ends alone preserves it. Combining them reproduces the change from the skin alone, including the first step and dry work within numerical tolerance.
* When A and C are both negative on mesh 2, the warmer donor skin adds 0.0362893. B slides on step 209. Changing the far ends as well first changes a stored B coordinate on step 294. There is a period of numerical agreement. The earliest **possible** effect from a backing across this arm is step 193. The timing of a floating-point difference by itself cannot exclude earlier, smaller signals. The separate interventions test their effect on the decision.
* Paying locally reverses nine decisions. The tenth was the first failed prediction. At mesh 8 the opposed copy takes a colder skin, loses 0.0363892 there and gains it in its own backing. A small slide remains at step 846. The [separate solver](CHECKS.md) reproduces this case from the initial releases and compares it to the distant payment.

The first two bullets describe three meshes. Treating the skin as a portable answer would still require the same observation to survive a change in scale.

## Refine the exception

The [follow-up prediction](REFINEMENT.md) held. On meshes 16 and 32 the exchanged opposed skin slips even when the compensation stays at the ends. Its aligned partner also slips. The original intact reader still selects only the opposed pair. Its dry work on mesh 32 is **0 / 0.02511093**.

[All 54 preparations](balance.csv) use A negative. The source is unchanged, B always starts the intervention at rest, and heat just before the final push is $20+D$. Only the intact reference retains the old mechanical components. A positive amount in the table means a slide. An equivalent load is the greatest cold cap the free trajectory can reach, measured by a replica with a cold cap of 100. The actual cap stays at 7.265625.

| Mesh | Opposed load, pay at ends | Opposed load, pay at B | Opposed dry work, ends / B | Aligned dry work, ends / B |
|---:|---:|---:|---:|---:|
| 2 | 7.228669 | 7.231016 | 0 / 0 | 0.002079 / 0.001253 |
| 4 | 7.252897 | 7.255258 | 0 / 0 | 0.010841 / 0.010020 |
| 8 | 7.265087 | 7.267455 | 0 / 0.000651 | 0.015166 / 0.014355 |
| 16 | 7.271236 | 7.273607 | 0.002028 / 0.002882 | 0.017326 / 0.016519 |
| 32 | 7.274347 | 7.276719 | 0.003153 / 0.004005 | 0.018413 / 0.017609 |

Mesh 8 lies close enough to yield that paying **one quarter** of the balance at B already changes the verdict. At the unrestricted peak on step 858, the pre-solve skin temperatures are 0.17616759 and 0.17619194 for zero and one quarter local repayment. The forces are 2.2376730 and 2.2376733. The corresponding loads are 7.2650874 and 7.2656793. The second trajectory first crosses the limit on step 856 and the actual contact spends 0.00001465 in dry work. These are sampled fractions. The first fraction to work in the table need not be a critical fraction.

The high-cap trajectories predict all 38 first slides at the observed step and all 16 holds through the window. Each final force bound is below 1.981. The largest energy discrepancy in this study is below $4.1\times10^{-12}$.

### Could a different cap save the reversal?

Take the recorded inputs to the **last push** as fixed. A common cold cap has to be at least the largest unrestricted load of the contacts that ought to hold, and strictly below the smallest load of those that ought to slide. This uses the [pre-slip argument](READER.md#why-a-threshold-can-be-predicted-without-a-slide). The two bounds each range over the five meshes.

| Desired decision | Required lower bound | Required upper bound, excluded |
|---|---:|---:|
| Opposed only, thermal field kept | 7.23974241 | 7.30605537 |
| Aligned only, exchange with repayment at ends | 7.27434680 | 7.27184888 |
| Aligned only, exchange with repayment at B | 7.27671906 | 7.26950912 |

The intact thermal pattern admits a common decision. In each exchange row **the required lower bound exceeds the upper bound**. No adjustment of that one cap at the last read will make the reversal hold across these five meshes for either fixed repayment rule. This obstruction uses just the 32-unit observation windows. It leaves other inputs, earlier changes of material and other readers open.

We can move heat between two worlds. A transferable decision would require more.
