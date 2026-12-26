# A receipt can cause its own job

[Operate Reed](index.html#return) · [Question before connecting the shaft](RETURN.md) · [Contact law](../../research/aether-reed/src/contact.rs) · [Full trials](trials.csv)

At 8.712453 the right contact acts on evidence of a left stroke. The left shaft is short of work. Put the reply into a separate absorber and the shaft stays short. Put it into the shaft and the stroke occurs at 9.717696. At 11.350002 the right contact gets the light that actually crossed the mark.

All three dates belong to the **medium**. Use n = 2,048 throughout this note unless a different grid is given. The machine has no rule for comparing them. It takes work from two incoming beams and moves until something touches a stop.

## What counts

Let the stroke price p be 3/8 and the report fee c. Take power P from the matched outlet of the bridge and any actual power fed back. Retain pP/(p+c) at the shaft and send B = cP/(p+c). Count a stroke **S** when cumulative retained work reaches p. Pay for the report continuously, even if the shaft never finishes. A matched two-component transducer emits the following velocity.

~~~text
V = (B, √(B(1−B)))         |V|² = B          0 ≤ B ≤ 1
~~~

The first component integrates to c at the stroke. The cost of making that position readable is in the second component as well as the first. This deliberately calibrated law is an assumption. Exceeding its power range stops the experiment. With zero fee no report exists.

The [fold](FLIGHT.md) can send a power fraction ρ back as an echo. Write f = 1−ρ for the forward fraction. At the other end keep two readings on the same absorbed field.

| Mark | First crossing | What it establishes |
| --- | --- | --- |
| **E** | Absorbed energy reaches f c | This much energy has arrived. The slide can supply part of it. |
| **D** | First-component travel reaches √f c | The transmitted characteristic carrying S has arrived, under the calibrated, order-preserving propagation law. |

For one characteristic w of incident width, the first increment is f J B w and the second is √f B w. An energy arrival can precede the event. A D crossing cannot do that in this installation. D can be missing at a finite cut even after S. The meter integrates energy and position in one load. It has no second copy to spend.

## The return

One of the two marks closes a local shutter **R**. Until R a spring can catch the portion of retained work above p. Closing early leaves it empty. Later work cannot reopen it. A spring with energy A at closure emits power 2A exp(−2a) at age a. The [stepper](../../research/aether-reed/src/contact.rs) subtracts the integrated energy of each interval and sends a strip with that mean power. This light presses on the same report guide.

* **Hold** keeps the spring charged.
* **Witness** puts received spring light in a separate load. A return witness **W** requires local closure with a surplus above 10⁻⁷ and a received payment of 1/128, checked above that mark by 10⁻⁹. A paid arrival alone is insufficient.
* **Shaft** puts fraction λ of received power back through the receiving shaft's original fee split. Absorb the rest. The discharged energy cannot also pay W. The choice is set before launch and remains the same at both ends.

The stroke counter measures cumulative work through the shaft. The catch is part of that work. The [physical account](balances.csv) subtracts it before listing spring storage. It also removes recycled input from the final receiving load. There is no source of new energy at a receipt.

## Moving the clock and moving the report

For U = 1/4, K = B_drag = 1, c = 1/64, travel shutter, separate return load, no echo and n = 2,048, compare [the four mounts](FLIGHT.md#what-still-holds-the-apparatus-up). Dates are in the medium. Positive lag means left first.

| Mount | S right − S left | D right | E right | W by 16 |
| --- | ---: | ---: | ---: | --- |
| Fixed | +0.091841 | 7.861160 | 7.861160 | Both |
| Moving post only | +0.091841 | 7.875462 | 7.902486 | Both |
| Independent slides | −0.092531 | 8.209570 | 10.201899 | Left |
| Common slide | −0.092531 | 8.272676 | 8.289389 | Left |

Moving only the report leaves both first pitches alone. Moving the clock changes the lamp releases, and here it reverses the order of the work. Both movable clocks reach the same first pitches before their guides diverge. With independent slides the two ways of reading a single report differ by almost two time units. The difference falls to 0.016713 with a shared slide. The [right return load](ends.csv) then receives only 0.001971. Two strokes can still leave one witness.

## A reply meets a mark in flight

Soften the common slide to K = 1/4 and drag 3/4. Keep U = 1/4. Close on E and leave the two lamps alone. The following fees were selected after exploration.

| Fee | Configuration | Left S | Right E | Fold encounter of S | Right D |
| ---: | --- | ---: | ---: | ---: | ---: |
| 0.0083 | `held` | 8.632038 | 8.671145 | 9.412294 | 10.130448 |
| 0.0083 | `released` | 8.632038 | 8.671145 | 9.452673 | 10.195053 |
| 0.0085 | `early` | 9.028696 | 8.674444 | 9.884474 | 10.647940 |
| 0.0095 | `empty` | Absent | 8.712453 | — | — |
| 0.0095 | `loop` | 9.717696 | 8.712453 | 10.581637 | 11.350002 |

The first two rows have identical departures and identical right closures. At release the right light has a shorter trip to the fold. It can reach the surface before the earlier left mark. The extension encountered by that mark grows from 0.248410 to 0.313015. **Light already on its way takes 0.064605 longer.** The [second solver](medium.csv) gives 0.064607 at n = 4,096. No characteristic in the same direction has passed another.

## An unearned receipt

In `empty` the [right-hand energy crossing](ends.csv) occurs when the first component has travelled only 0.00946242949. The shortfall at that instant is 0.00003757051. By the cut the left shaft has retained 0.37441014439. The bridge has at most 0.00000173626 left to offer, even before the fee. The shortfall exceeds this plus the 10⁻⁵ numerical margin. For this finite input and disconnected shaft the missing stroke has a work bound.

The [left beam account](bills.csv) at the cut explains the trigger. It emitted 0.009485057, less than the fee. Its signed payment to the slide was **−0.000036665**. Even with a little light still in flight the right contact absorbed 0.009521716. The slide took net work from the clock. The two report beams drew from the slide. The figure at the cut includes light on both sides of closure.

The right spring caught 0.170609884. The separate left load receives 0.148637099. Its local shutter had closed without a surplus. No W fires there. In `loop` the return instead enters the left shaft. Of the resulting 0.519328581 retained by the cut, about 0.144918436 came from that return after its fee. The receipt makes the missing event possible.

Change one condition at a time. Hold the discharge (`locked`), close on travel (`quiet`), or give the report its own slide (`separate`). In all three, the left shaft retains about 0.374410144 by 16. In `quiet` the energy still arrives. In `separate` the right energy mark itself is missing. These controls distinguish the available surplus, the rule which releases it and the pressure which made an early reading possible.

## How much light

At full feedback the [two calculations](medium.csv) put the left stroke at 9.717697 and 9.717668 at n = 4,096. The travel arrivals are 11.350002 and 11.349975. The [feedback sweep](transfer.csv) varies λ continuously in the device and samples sixteen choices. At 0.3% there is no left stroke by the cut. At 0.5% the characteristic calculation finds S at 10.973702 and D at 12.560759.

The troublesome point is **0.407%**. A work margin of about 1.4×10⁻⁷ is enough to make a sharp recorded crossing. It is much smaller than the margin used for a certified positive verdict.

| n | S by characteristics | D by characteristics | S on medium clock | D on medium clock |
| ---: | ---: | ---: | ---: | ---: |
| 256 | 13.933 | 15.446 | 13.640 | 15.158 |
| 512 | 14.320 | 15.828 | 14.020 | 15.532 |
| 1,024 | 15.317 | — | 14.328 | 15.836 |
| 2,048 | 15.621 | — | 15.468 | — |
| 4,096 | 15.645 | — | 15.562 | — |

Both integrations can balance work yet disagree on what gets through by 16. At n = 4,096 their stroke dates still differ by 0.0824. We leave the transition unresolved. In [trials](trials.csv), `yes` and `no` are guarded by a margin and the bridge overshoot check. With any positive return share the bridge reserve alone cannot justify `no`. A missing crossing and an open verdict are different statements.

## Let a process decide

Pass only W for work and T for one chosen local pitch to the earlier [Ebb standby](../ebb/README.md). On this wire W is an anonymous letter. The adapter chooses which event produces it. The standby copies on its first tick without prior work. Its decisions have no feedback into the mechanics.

| Right adapter, third pitch | `empty` | `loop` |
| --- | --- | --- |
| Both S and R | WWT → original, duplicate, wait | WWT → original, duplicate, wait |
| R alone | WT → original, wait | WT → original, wait |
| D alone | T → copy | TW → copy, duplicate |
| Spring witness alone | T → copy | T → copy |

The two closures produce the same decision with opposite results on the other shaft. Waiting on D changes the decision again. At the fourth pitch the same `loop` travel adapter emits WT. The [144 process trials](processes.csv) at n = 128 feed the bytes from one Rust process into another and compare both sides with their library calculations. Only the ordering is measured. The clock of the host and the cost of starting a process play no part.

Reed is the one-shot machine obtained by letting the misleading receipt operate the return. It needs a prepared lamp, stored surplus, a shutter and a load near its price. It can complete the job that a correctly cautious instrument leaves unfinished. It has no reset or unlimited supply.
