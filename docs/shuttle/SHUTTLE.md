# A stroke sent back through the gap

[Shuttle](README.md) · [The apparatus](BRIDGE.md) · [Change the fee](index.html#work) · [Rust](../../research/aether-shuttle/src/shuttle.rs)

## The inherited load

Selvage could give one of two shafts a turn according to the incident polarization history. Move the second shaft across the [bridge](BRIDGE.md). With separate ports it receives the second output after a flight. With the inherited joined load let P be total output power. The local matched drag assigns a fraction P/(P + 0.125²) to the near shaft and sends the remainder to the far shaft. The two alternatives draw the same total power. The joined price is 3/4. A fee buys a report through an additional matched line.

| Half trip D | Whorl preparation | Fee | Left work | Right work | Paid turn |
| ---: | --- | ---: | ---: | ---: | --- |
| 0.25 | level | 1/32 | 0.875118 | 0.533712 | left |
| 0.25 | reversed | 1/32 | 0.630575 | 0.781928 | right |
| 1 | level | 1/32 | 0.833587 | 0.525901 | left |
| 1 | reversed | 1/32 | 0.584208 | 0.743101 | neither |
| 1 | reversed | 1/64 | 0.596130 | 0.758267 | right |

The [free bearings at n = 128](spans.csv) lose one of the two answers. The changed return of light acts on the divider before it has finished. Merely delaying a previously selected answer would preserve the work. Reducing the report charge restores a turn, but the left end receives evidence of it only at 668.105636 in medium time. The classifications include the [remaining work screen](BRIDGE.md#work-through-a-moving-support).

## Two undated records

Start over with the [translating apparatus and its copies](BRIDGE.md#two-live-brakes). D = 1. Use separate outlets. An independent [guide clock](CLOCK.md) with g = 0.999 releases the spring at **each end's own first pitch**. A release is a trigger with no modelled energy cost. Two unit springs supply the light in addition to the clock impulse. For U = 1/4 the springs release at 2.633749 and 2.727558 at resolution n = 256. The supports receive no launch date.

With price p = 3/8 and fee c = 1/64 send a continuous fraction c/(p+c) of each arriving shaft input towards the other end. Mechanical work retains p/(p+c). Both are paid even during a partial turn. The work crosses p just as its outgoing signal reaches c in accumulated energy. Count a report at the **recipient** when c actually arrives. With c = 0 no light carries a notice.

| Local event in order, pitch 3 | Left guide position | Right guide position |
| --- | ---: | ---: |
| S · shaft turns | 2.459281190 | 2.400880255 |
| R · other report arrives | 2.763149897 | 2.821843443 |
| T · pitch | 3 | 3 |
| W · returned work releases the latch | 3.194051650 | 3.293836435 |

Each column is a separate record. The printed columns survive a change from rest to U = 1/4. Compare the [laboratory audit](races.csv) at the same resolution.

| U | Left to right | Right to left | Left stroke | Right stroke | First |
| ---: | ---: | ---: | ---: | ---: | --- |
| −0.25 | 0.75 | 1.25 | 6.611156 | 6.203002 | right |
| 0 | 1 | 1 | 6.611156 | 6.453002 | right |
| +0.25 | 1.25 | 0.75 | 6.611156 | 6.703002 | left |

The lab can draw [a common picture](film.csv) every 1/16 of its time. That picture includes partial work at a common cut. Shifted motions can therefore have slightly different accumulated totals at that cut. No such slice is passed into the two `end` readers. The equality concerns the specified local records, with a retuned material on each platform. A heat reading will enlarge that record.

## The return

A single-use catch at each shaft collects only mechanical work **after** its first turn and **before** the incoming receipt closes the catch. The work goes into an ideal spring. It is already included in that shaft's total. When the receipt arrives the spring discharges into a matched lane.

~~~text
x′ = −x       S = x(0)²/2       delivered after flight and age a ≥ 0 = S (1−exp(−2a))
~~~

No receipt leaves the spring charged. An empty catch sends nothing. A recipient latches a reciprocal stroke W once its own catch closed with positive surplus and the far spring actually paid 1/128. The solver requires local surplus above 10⁻⁷ and delivery above price by 10⁻⁹ at the cut, then dates the first crossing analytically. Stored, flying and delivered parts sum to the original surplus. At U = 1/4 and n = 256 the catches hold **0.012922455** and **0.140008533**.

A W at one end witnesses a pair of facts. Each end had enough time to turn before the other end's report reached it. Which turn was first in the medium is immaterial to this test. It works in both orders without the observer assigning a clock reading to the other end. The two catches, fixed routing and initial empty conditions are supplied. It is a one-use physical comparison. A W here does not imply a W there. Silence by a cut alone does not prove failure.

| Fee at U = 1/4 | Mechanical result | Receipt or reciprocal result |
| ---: | --- | --- |
| 0 | both | neither receives a report |
| 1/64 | both | both receive W |
| 3/128 | both | left alone receives W. The left catch of 0.005317 is too small to pay the right |
| 0.028 | both, order reversed | left alone receives W |
| 0.0295 | both crossed by the cut | left receives a report before turning. Its catch stays empty |
| 1/32 | right only | the report cost has removed the left turn |

[Fee boundaries](boundaries.csv) use the common total power of the matched loads. Interpolate accumulated power, bracket the first crossing of p+c, then bisect the fee locally. At n = 1,024 the right return falls below price around 0.020840, the strokes exchange order near 0.0274873, the left catch vanishes near 0.029088 and available left work is exhausted near 0.029588. The last bracket adds unused energy at 24. Mesh changes exceed several of the bisection widths. The [near-tie trial](HEAT.md#too-close-to-call) uses actual charged runs.

## A waiting process

Take the old [Ebb](../ebb/README.md) standby with budget one. The raw adapter labels both S and R as work. The return adapter waits for W. Both pass one local pitch T. Neither receives a side name, fee, velocity or timestamp on its wire. At c = 1/64, either end yields

| Pitch | Contact order | Raw wire | Raw result | Return wire | Return result |
| ---: | --- | --- | --- | --- | --- |
| 3 | SRTW | WWT | original + duplicate + wait | TW | copy + duplicate |
| 4 | SRWT | WWT | original + duplicate + wait | WT | original + wait |

Waiting for a physical witness can turn a duplicate into a premature copy. At 3/128 the two ends can also disagree about whether any witness has arrived. The [48 decisions](decisions.csv) and [16 mirror controls](delivery.csv) run both as library calls and with independent `shuttle` and `ebb` processes. The harness copies only their symbols over standard I/O. These are finite traces with deterministic preparation. They establish neither fault tolerance nor a bound on future silence.

[Read both clocks](CLOCK.md) · [Try to recover the actual order](HEAT.md) · [Work tests](../../research/aether-shuttle/tests/shuttle.rs)
