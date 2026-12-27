# Which part of the return bought a second stroke?

[Free motion](index.html#return) · [Unscreened trials](index.html#jobs) · [Notebook](README.md)

## The brake becomes a line

[Yoke’s order experiment](../yoke/ORDER.md) ended in a brake with coefficient 0.01. Keep a slider X and a bearing of inertia 0.01, initially at π/4 and at rest. At the bearing resolve the two incident velocities along and across the slider as A and B. Put g = 0.1. A line of flight L now carries the brake motion to a remote load. Let r be the velocity coming back from that line.

```text
dX/dt = 2A
I dω/dt = 2XB + 2gr − (X² + g²)ω
dθ/dt = ω
light launched on the third line = gω − r
```

Incoming r exerts torque, with its sign. [The rocker](../../research/aether-chime/src/rocker.rs) uses the same discrete angular chord as the [three-slider joint](../yoke/JOINT.md), substituting the chord lever for X and mean speed for ω. Recover the original brake with a matched termination. The two outgoing main fields leave the apparatus. Work, remaining kinetic and elastic energy, escaped light, heat in any screens and both directions of the third line together exhaust the source budget.

The sources prepare **A** = (1/2,1/2) and **B** = (1/2,−1/2), each for half a unit, starting at 1 and 1.75. In these names A and B denote the two preparations. The along and across components in the equations rotate with the bearing. A second pair starts a gap G after the first. Each pair has a sign multiplying its B. Thus `+-` reverses only the second B. Each unit-amplitude pair costs 1/2. A stroke costs 1/128. With the lamps off, let every remaining joule buy work before excluding a future stroke. We apply a margin of 10⁻⁵ on either side of a threshold.

## A reversal without a reset

Set `(m,k,d) = (1/16,1,3/4)`, L = 3/4 and G = 2.125. No light returns to the bearing until 3.25. The first stroke is paid at **2.876018** and the next A starts at **3.125**. At the first crossing we leave the slider, shaft tally, line contents, mass and strain alone. In the diverted control we collect the entire answer as heat at the bearing after its return flight.

| Pair signs | Route | Total resistance work | Reversible at 12 | Time of second purchase | Bounded total |
|---|---|---:|---:|---:|---:|
| ++ | Divert | 0.01445005 | 0.00000038 | — | 1 |
| ++ | Return | 0.01679548 | 0.00179718 | 5.014056 | 2 |
| +− | Divert | 0.01637905 | 0.00000066 | 5.090230 | 2 |
| +− | Return | 0.01486145 | 0.00011092 | — | 1 |

The second price is 0.015625. Even the generous upper limit for the last row is only **0.01497236**. The work already deposited cannot disappear. The motion that would have earned the next price can be prevented.

## Before and after the first payment

One could blame an early reflection or a return caused by the second source. Place a [laboratory screen](../../research/aether-chime/src/series.rs) at the bearing. It can divert a selected part of the field to heat. Sort by **when the wave left the load**. The crossing strip belongs to the earlier portion.

| Admitted light | ++ | +− |
|---|---:|---:|
| No return | 1 | 2 |
| All returns | 2 | 1 |
| Only through the crossing strip | 1 | 2 |
| Only after that strip | 2 | 1 |
| Before the second A could reach the load | 2 | 1 |
| After the first payment and before the second A could reach the load | 2 | 1 |

In the last row the second stroke on ++ occurs at **4.967814**. The earliest a return caused by the second pair could have reached the load again is **5.375**. The screen is a test of causal dependence. It knows more than the machine.

## Remove the continuing incident field

An end can both reflect and move. Isolate its **free** radiation. On the first whole strip after payment divert the incident light before it touches the mass. Reopen the forward path at `1 + G + L`. Admit only returns emitted during that darkness, delayed by L. Both interventions absorb the excluded energy separately. There is no power source at the end.

The first trial with the amplitude unchanged **lost the reversal**. Only one job finished in all four cases. Repeating the 1,728-setting grid, 1,326 met the timing and glow criteria. In 32 a dark return could add a second stroke. None showed the reverse change under those criteria. We then varied the second pair’s amplitude only. [Twenty of 65 tested values](dark-gain.csv) recovered both changes on the original apparatus. The largest common margin on this grid occurred at **1.28125**.

In this preparation the mass is dark from 2.876465 to 3.875000. During this interval `a = 0`, hence `b = u`. Every strip spends `h u²` on radiation and `h d u²` on the resistance. This predicts their ratio independent of the waveform.

| At the start of darkness | Energy | At the end | Energy |
|---|---:|---|---:|
| Motion | 0.0005485245 | Remaining motion and strain | 0.0006984773 |
| Strain | 0.0017996473 | Light emitted | 0.0009426826 |
| | | Further resistance work | 0.0007070119 |

The emitted light is 12.07% of a stroke. Its energy and the state from which it leaves are identical across the following four runs. Total source energy is 1.32080078125 in each. Diverting incident light takes another 0.001820345 out of circulation in all four.

| Signs | Free glow admitted | Work at 12 | Work plus all live energy | Second stroke |
|---|---|---:|---:|---:|
| ++ | No | 0.01435369 | 0.01435400 | — |
| ++ | Yes | 0.01693845 | 0.01693942 | 4.982403 |
| +− | No | 0.01644563 | 0.01644680 | 5.130849 |
| +− | Yes | 0.01473490 | 0.01473533 | — |

On ++ the work increase exceeds the returning energy. Less light escapes on the main lines. On +− more escapes. The sign of the later source changes how a fixed return affects the bearing. [These records](dark.csv) and the [second integration](audit.csv) retain the failed setting and the successful reversal in separate comparisons.

## Counting trouble

Give a single AB pair a load `(1/2,1/4,2)` at L = 1/8. With the returning field stopped there are zero strokes. Reconnect the line. At 2.25, when the source stops, the resistance has earned only 0.005439. It pays twice, at **2.306782** and **2.519630**. BA gives zero in both controls.

Another preparation uses `(1/32,4,2)` at L = 1/8. Follow AB with a wholly inverted pair after 1.25 units. The same one unit of drive gives **one** purchase with the return diverted and **six** with it admitted. A service that counted arrivals from purchases would invent a history. [Chime](CHIME.md) instead uses where the second purchase occurs.

[All work trials](jobs.csv) · [Dark return ledger](dark.csv) · [Time bins](afterglow.csv) · [Tests](../../research/aether-chime/tests/dark.rs)
