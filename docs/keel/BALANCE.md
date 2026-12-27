# A balance that changes when read

[Keel](README.md) · [Balance](index.html#balance) · [Retry](index.html#retry) · [Rust balance](../../research/aether-keel/src/balance.rs) · [The preparations](MEMORY.md)

An impact has at least two lives here. It is a lost part of the energy of a collision. It is also a change of trajectory. A client can mistake the second for evidence of the first. A balance can use the second directly.

## Keel

Place two rigs on opposite arms. Each has finished the two-strip preparation at 128 strips per unit and coasted for 0.5. Local coordinates point outward on either arm. Translate each rig by one unit on its local axis, then vary the left placement. Put a reader of mass $b=1/128$ at rest in the middle. Give it a common emission event and two opposing rays, each of energy $e=1/4096$ with speed 8. Equal launch momenta cancel. Each target reflects locally and recoils. Each returning wave ends at the reader.

The reader follows its own trajectory between arrivals. When the first packet deposits momentum, the second intersection must be solved again. A tie gives a single combined impulse. The mechanism has no time register or electronic branch. The reported position is sampled at the later receipt. The exterior laboratory knows which event this is.

Write $E_L,E_R$ for the returned energies and $e_L,e_R$ for the emitted energies. Positive velocity points right. Starting from rest,

$$
b v_{\rm final}=\frac{e_L-e_R+E_L-E_R}{c}.
$$

For equal launch energies, final momentum depends on the difference between the returns. Displacement also depends on the time spent carrying just one impulse. If the right and left returns balance, displacement can survive **at rest**. A subsequent uniform translation would change this statement, so the preparation is part of the device.

| Left / right | Left placement | First arrival | Displacement | Final velocity |
|---|---:|---|---:|---:|
| Away / Away | 0.5 | left | +0.000487864 | 0 |
| Away / Away | 1 | together | 0 | 0 |
| Away / Away | 1.5 | right | −0.000487864 | 0 |
| Toward / Away | 0.5 | left | +0.000753836 | +0.000378798 |
| Toward / Away | 1 | left | +0.000242337 | +0.000378798 |
| Toward / Away | 1.5 | right | −0.000245372 | +0.000378798 |

Changing the arrival order in the last three rows reverses the displacement, leaving the reader moving right. Its kinetic energy is $5.6050\times10^{-10}$ against launch cost 0.00048828125. Displacement is not an enduring order bit when the reader keeps moving. Nothing holds it in place.

**What must be supplied.** A common split, paired orientation, calibrated masses and an initial rest preparation are provided. In the [bias trials](bias.csv), $e_L=e(1+s)$ and $e_R=e(1-s)$. For Toward / Away at equal placement the reader still moves right at $s=-1/64$ and moves left at $s=-1/32$. Even a pair of misses can move it. Replacing the left Toward by Aligned gives the same positive direction in the balanced case. A comparator of physical motion inherits every ambiguity of its inputs. See [176 placements](scale.csv).

## Read twice

A separate free lamp of mass 1/2 rests at coordinate −0.25 at the end of the comparison. This is an externally prepared diagnostic. The lamp sends a pilot right, recoils, catches the reflection and immediately sends another at the same energy. The second shot starts from the actual positions and velocities of the lamp and target. This diagnostic uses the two free bodies on its own optical path. It adds no further arm light.

Try **Away on the left, Toward on the right** at equal placements. Initial reader velocity is −0.000378797837. In [Read twice](index.html#balance) choose one sixteenth of an arm's energy. The two equal questions have opposite answers.

| Each question | Return one | Velocity after one | Return two | Velocity after two |
|---|---:|---:|---:|---:|
| $e/16$ | 0.000015259303 | +0.000109492 | 0.000015257440 | +0.000597751 |
| $e/32$ | 0.000007629884 | −0.000134649 | 0.000007629419 | +0.000109492 |
| $e/64$ | 0.000003815000 | −0.000256723 | 0.000003814884 | −0.000134649 |

In the first row each incident packet has energy 0.000015258789. The first return gains energy while reversing the reader. The second loses energy. For initial velocity $v<0$, reversal needs more than $b(-cv-v^2/2)/2$, about 0.000011837. A return can still gain up to the incident threshold $-bcv$, about 0.000023675. There is an interval in which the question can reveal the approach and end it in one act.

### One shot and two half shots

The free [reflection law](FLIGHT.md#what-one-ray-costs) gives a useful identity for right-going light. With $j=b(v'-v)$,

$$
(c+v')^2-(c+v)^2=\frac{4E}{b}.
$$

Sum this across any admitted sequence of independent reflections from the same side. As long as the target coasts freely between hits and $|v|<c$, the positive root fixes the signed final velocity at a given initial velocity, mass, wave speed and total incident energy. The total energy returned follows from the target's kinetic change. This is a small physical accumulator. No accumulated energy variable was introduced in the rig.

In [pilots.csv](pilots.csv) there are **128** matched one-shot versus two-half-shot pairs across 16 ordered preparations. The largest absolute velocity difference was $8.68\times10^{-19}$ or less. The largest total reflected energy discrepancy was below $2.8\times10^{-20}$. Compare the velocity after one question in each row above with the velocity after two in the row below it. Individual echoes, positions, acquisition times and the lamp's costs can still differ. An intervening spring impulse, absorption or a reversal of the incident direction would change the calculation.

## Reading a position

The `probe_flight` column in [scale.csv](scale.csv) varies with the displacement even when the reader stops and `probe_back` is unchanged. This measurement needs a prepared lamp and a clock. In [a second construction](RELAY.md) the light that will read the position leaves at the original launch. The two returning rays compete to reflect first.

## The client

The client sees a line containing only `sent returned`. A separate listener emits `W` for a gain, `T` otherwise. A weak or equal return supplies the tick. Silence alone supplies nothing. [Ebb standby](../../research/aether-ebb/src/client.rs) with threshold 1 treats `W` as `original` and `T` as `copy` on this first decision. The copy emits 0.75 from the present lamp, which has already paid for the probe and absorbed the answer. A physical die contact alone counts as work.

| Original preparation | Query | Tag | Decision | Before | During query | On copy | Total |
|---|---:|---|---|---:|---:|---:|---:|
| Toward | 1/4096 | W | original | 1 | 0 | 0 | 1 |
| Away | 1/4096 | T | copy | 0 | 0 | 1 | 1 |
| Drift | 1/4096 | W | original | 0 | 0 | 0 | 0 |
| Aligned | 1/4096 | W | original | 0 | 0 | 0 | 0 |
| Away | 1/2 | T | copy | 0 | 1 | 1 | 2 |

The [process driver](../../research/aether-keel/examples/keel_measure/process.rs) keeps `keel exchange` alive, passes its two energies through `keel listen` and `ebb standby 1` and writes the decision to the same body's process. Simulation time pauses for this external decision. Wall-clock scheduling does not drive the physical system. No EOF creates work. The instrument logs contacts for the table, outside the motion and outside the listener.

The driver also runs each one-way shell replay separately and requires the printed result to agree. Try it after [building](README.md).

```sh
k=target/release/keel
e=target/release/ebb
"$k" probe aligned 0.000244140625 | "$k" listen | "$e" standby 1 | "$k" retry aligned 0.000244140625
"$k" probe away 0.5 | "$k" listen | "$e" standby 1 | "$k" retry away 0.5
"$k" scale away away 0.5
"$k" scale away away 1.5
```

The first command reports zero total, the second two. The last two print equal and opposite displacements with zero final speed. The weak Away copy costs 0.758800504497 and the strong Away copy 0.776949650940 despite the same emitted energy. The lamp's motion accounts for the different price.

Counts cover the history, the query, an optional copy and a further 0.5 of quiet travel. In all five [live cases](standby.csv) the die recedes from a seated hammer by then. Other prices can leave the domain of the equations. The [56 price trials](price.csv) include every such result. The gain rule is intentionally vulnerable to ambiguity. No reliability property follows.
