# The only bill came from the receiver

[Open the silent arm](index.html#isolation) · [All control runs](isolation.csv) · [Independent replay](isolated_check.csv) · [Two guides in Rust](../../research/aether-yoke/src/isolation.rs)

The first attempt at a control locked the whole flight. It also changed the lamp releases. The left shaft finished at 6.542688 in [that apparatus](trials.csv), before the right shutter closed. We needed to change the flight of the bill without changing the launch of the job.

## Keep the lamps

Let the clock and its taps keep their own soft slide. Both lamps open on the same first pitches as before, **3.050183** and **3.072631** in the medium at n = 2,048. The matched drive supplies 0.38389520138 and 0.56186275390. These values agree across every row at this spacing. The clock has its own energy account. It cannot push the post guide or launch a second job. Open the left shaft to all arriving spring work and terminate all such work on the right in a separate absorber.

| Post guide | Joint | Right closure | Left stroke |
| --- | --- | ---: | ---: |
| Fixed | Locked through | — | — |
| Soft | Locked through | — | — |
| Fixed | Free | 8.051639 | 8.805252 |
| Soft | Free | 8.078418 | 8.853043 |

The free joint here has inertia and resistance 0.01 each. Moving the joint is sufficient for this result on a fixed path. A dash means no crossing through 16. The ability of [Reed's slide](../reed/REED.md#an-unearned-receipt) to lend energy depended on other light using the same support.

## Take the left bill away

Still on the fixed post guide, put a matched absorber directly at the left bill source. The left shaft **pays the same fee**. The absorber ends both transverse components locally. The spring line is untouched. The right shutter integrates energy as before.

| Setting | I and μ | Right closure | Spring energy reaching left | Left work | Left stroke |
| --- | ---: | ---: | ---: | ---: | ---: |
| `mute` | 0.01 | — | 0 | 0.37441014 | — |
| `light` | 0.001 | 8.429100 | 0.00206198 | 0.37642118 | 9.239207 |
| `lighter` | 0.0001 | 8.184799 | 0.00033397 | 0.37473586 | — |

These three settings were selected after exploration. Both mechanical constants change. A [second set of trials](BEARINGS.md) varies them independently. It also rules out a future first closure in the `mute` setting. No critical mass or general monotonic relation is inferred.

For `light` the entire bill incident on the joint was sent by the **right** contact. Its own bill closes its shutter. Hold the right spring and the closure remains at 8.429100 while the stroke disappears by 16. Release it. The left is short by about 0.000590 before feedback. A small part of the spring light crosses and the job finishes. By the front responsible for the stroke, spring light has already given up **0.00001236136** at the joint. By the final cut the exchange is 0.00053003. The right load receives 0.16744680 from the spring channel.

The same error survives closing on displacement instead (`light-travel`, 8.369934) and restoring the independent soft slide (`light-soft`, 8.450617). Lock the bearing (`mute-locked`) or absorb the right bill instead (`right-muted`) and the right shutter stays open. These interventions change the physical inputs to the joint. They do not tag the sources of an overlapping field.

## A job invisible even to the hand that paid for it

In `light` send the arriving spring work at the left to a separate absorber instead of the shaft. The stroke is then outside the budget. Reconnect the shaft and the stroke happens. The two right records agree bit for bit at **all 32,769 samples**, including the independent clock. This holds across the four retained meshes, with 65,537 samples on the finest. Both paths into the right hand matter. The left bill ends at its source and the left spring has never opened for discharge. The unchanged clock cannot carry the news either.

Can the left spring still speak? At the cut give one hypothetical event every remaining store in the connected post system.

~~~text
U = unused bridge bound + light on all three legs + strain + spin + both springs
~~~

The brake and matched dumps have no route back. Free slider positions store no potential energy. The clock has exhausted its releases. For `light` the left load has absorbed **0.00347835** in the bill modes. Even counting its own trapped spring in U gives only 0.00142332 more. Their sum with a 0.00001 numerical margin is below the 0.0095 energy shutter. The disconnected trial has even less available. With these passive laws, no fresh light and those cut states, the left shutter cannot close. No left bill or spring can tell the right which job occurred. This last inference is conditional on the energy bound and continued evolution under those laws. It does not require extrapolating a fitted decay. It does not apply to the displacement shutter.

For `lighter` even the connected shaft has too little work. All future stores together give **0.00000200124**. Count every unit as shaft work, waive the fee on that future input and add the margin. The result is still below 0.375. No left surplus exists before its first stroke, all left bills terminate at launch, and the right never recycles spring input. A future unit cannot be spent twice toward that first stroke. The right has received enough of its own light to make a convincing error and sent too little across to make the error come true.

## Check the second calculation

The [medium-time solver](../../research/aether-yoke/examples/audit.rs) runs the clock separately, fixes the post transit and zeros the left bill at the joint input while retaining its cost. At n = 4,096 it gives right closure 8.429063 and left stroke 9.239183. The characteristic calculation gives 8.429100 and 9.239208. Both calculations keep the two other settings below price.

~~~sh
cargo build --release --locked --offline -j 1 -p aether-yoke --bin yoke
bin=target/release/yoke
"$bin" isolate light 0 2048
"$bin" isolate light 1 2048
"$bin" isolate lighter 1 2048
~~~

[Return to the common guide](RECEIPT.md) · [Where a displacement survives in the dark](ORDER.md)
