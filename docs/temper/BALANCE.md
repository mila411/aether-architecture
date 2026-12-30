# Keeping a relation after both marks fade

[Temper](README.md) · [Try the nine squares](index.html#balance) · [Prediction](PAIR.md) · [Rust](../../research/aether-temper/src/balance.rs) · [Checkpoints](balance.csv)

The force that holds the end marks can make both of them disappear. A useful construction in this medium should be allowed to spend them.

## Build the comparison

Set A and C each to −4, 0 or +4. Give each loaded end an equal and opposite contact force so that its initial acceleration would vanish without flow. The two occupied ends each cost 10 energy units. A velocity at B is optional. A kick in either direction costs another 26.007759 units. All four strands start empty.

There is one law of motion for all inputs. The comparison is a displacement. A threshold, a time of inspection and a name for the outcome all belong to the experimenter.

For ordinary springs and $Z=2$, the [line calculation](BUDGET.md) gives $y_B^*=p_B^*=2(c-a)/(1.5+(L_A+L_C)/4)$, where $a,c$ are the initial end displacements divided by four. With either 3 + 3 or 2 + 4 flights the limits are

| A at preparation / C at preparation | −4 | 0 | +4 |
|---|---:|---:|---:|
| **−4** | 0 | +2/3 | **+4/3** |
| **0** | −2/3 | 0 | +2/3 |
| **+4** | **−4/3** | −2/3 | 0 |

Both end displacements are at most 2/3 in magnitude at rest. Their offsets approach the same positions. The only lasting marks belong to B when **both ends were loaded in opposition**. The sign then agrees with C. A blank output groups seven end settings, including three different ways to make exactly zero. An exact displacement reader could separate more than a band reader.

The medium spends the individual marks and retains a relation in the charged arms and return springs. For the opposed pair with zero centre speed, $I=4$ in magnitude and the minimum remaining mechanical energy is $8/3$. The preparation cost 20. Half of the limiting energy is in the two lines. Reusing the apparatus would require changing this physical state.

## Test the table

The experiment varies the two ends and the centre kick independently. An input passes the future test only when the hand **and** offset intervals at **all three** heads stay in the predicted bands. Each number below counts complete inputs out of 27. These are sufficient bounds on the discrete model, evaluated with the documented numerical margin.

| Flights, mesh 16 | Time 128 | Time 1,024 | Time 4,096 |
|---|---:|---:|---:|
| 3 + 3 | 9 | 15 | **27** |
| 2 + 4 | 9 | 9 | **27** |
| 6 + 6 | 9 | 9 | 23 |

All the measured hand and offset **samples** already lie in the predicted bands at time 128 in these three designs at all three meshes. The remaining energy could not certify all their future bands then. At meshes 2 and 4 all 27 inputs per flowing design pass at time 4,096. No gross slide occurs in these tests.

* In the 2 + 4 case, equal −4 ends with no kick make the hand reach magnitude 0.496617 at mesh 16. It stays blank. With equal arms it never moves. Unequal travel creates a signal here, too small to be a mark.
* With the same −4, +4 ends and zero centre kick, a 3 + 3 chamber first writes B's hand at update 5,477 and offset at 6,426. Neither is lost through 4,096 time units at mesh 16. An initial **positive** kick instead writes those bands at 181 and 681, loses them at 1,877 and 2,243, and regains them at 4,515 and 4,825. An initial **negative** kick is eventually contradicted. All three have the same limit.
* With 6 + 6 the zero-kick hand reaches precisely the same measured peak, 1.402399707. It writes at 8,549, leaves at 15,006, and the limit is 8/9. The four open bounds have opposed ends and a nonzero kick. [Following those four to 65,536](beyond.csv) gives B offset radii at most 0.144362 at time 8,192 and 0.016449 at 16,384. Only the latter is below the available 1/9 margin. At both times the hand had already entered six times. The count does not increase in the remaining run.
* With both end rates zero (`sealed`) and flights 3 + 3, the end offsets stay at their prepared values through the window. No setting with B initially at rest writes B. This is a material control. It receives no latch and `limit()` declines the two-frozen-end prediction.

An occupied end is a resource. The comparator has no program to prepare one, no autonomous declaration of completion and no subsequent reader. A nonzero terminal length is a property of these charged initial conditions. The single kick in [Unwind](DEPARTURE.md) has zero charge.

## Identical evidence, different commitments

A more severe test starts with A at −8, B moving positively, C empty. Hold the A arm at 3. Change just the **empty** C arm from 3 to 9. Both worlds begin with the same energies, head motions and signed displacement. The right arm has no way of reporting its length until a wave has gone out and come back.

At $q=16$, B regains its hand at 4,178 and its offset at 4,458. Through step **6,144**, every local mechanical and thermal coordinate, both incident components, work and the four loss terms agree at every step in both runs. [The first difference](horizon.csv) is from C at 6,145. The A input first differs at 12,289. Despite two identical restorations, one B tends to 4/3 and the other to 8/9. The [test](../../research/aether-temper/tests/distance.rs) compares the receiver before and just after the front.

An observer with only that common prefix, even one granted the raw incident components, cannot know at the instant of restoration which mark will survive. A later observation can help. This is a finite evidence limit for a receiver with no independent knowledge of the empty arm. A distributed system treating first recovery as durable completion could be wrong in a world already indistinguishable through the recovery.

~~~sh
cargo build --release --offline --locked -p aether-temper -j 1
t=target/release/temper
"$t" balance -1 1 0 16 128 near
"$t" balance -1 1 0 16 128 far
"$t" balance -1 1 1 16 128 skew
"$t" balance -1 1 0 16 128 sealed
~~~

Select `A C PRIOR` from −1, 0 or +1. Use the [archive](CHECKS.md) for long checkpoints.
