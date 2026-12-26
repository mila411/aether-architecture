# A fold that works on the light

[Reed](README.md) · [Prediction](PROTOCOL.md) · [Move one front](index.html#flight) · [Material law](../../research/aether-reed/src/fold.rs) · [Transport](../../research/aether-reed/src/line.rs)

A lamp can go out before the duration of its signal has been decided. Put a movable fold halfway along the path. There are two dates to keep apart. At departure the light has a definite velocity history. At the fold it trades energy with the material it finds there. A signal leaving the opposite end **later** may take part in that trade.

## What still holds the apparatus up

The medium has a time t, an orientation and unit wave speed. Ship the two supports at constant speed U, with separation 1−U². This is [Shuttle's family of different specimens](../shuttle/CLOCK.md#the-guide-and-the-mass), selected for the same unextended round trip of two. Nothing contracts the apparatus during a run. The [finite bridge](../shuttle/BRIDGE.md) supplying the shafts stays in place. The new guides carry the clocks, the reports and the returning work.

~~~text
            half flight cL             half flight cL
 L  ───────────────────────→ ◇ ───────────────────────→ R
 L  ←─────────────────────── ◇ ←─────────────────────── R
            half flight cR             half flight cR
                             ║
               common spur   ║ outward with U, back against U
                             ◇ sliding end, spring and brake
~~~

Each directional path has two fixed halves. At the middle, every selected mode visits the same translating spur in the same orientation. Its extra length x starts at zero. The return from the spur can leave on the next half or split back toward the source. These are ideal turns on a network. Modes have separate matched ports. Intensities add on a common support. No phase cancellation between independent ports is assumed. The springs anchor to that support. We do not solve for recoil of the whole platform.

| [Mount](setups.csv) | Clock and three taps | Reports, optional echoes and spring light |
| --- | --- | --- |
| `fixed` | Clamped | Clamped |
| `pinned` | Clamped | Moving |
| `split` | Moving | Second independent slide |
| `shared` | Moving | Same slide as the clock |

## Meeting a moving surface

Let i and j be the sending and receiving ends. Let s be the departure date, q the arrival at the root of the spur and r the arrival at j. The dates belong to the calculation. A hand sees positions and absorbed light.

~~~text
cL = (1+U)/2       cR = (1−U)/2        α = cL
q = s + cᵢ         z = 2x/(1−U²)
t = q + α z        r = q + 1 + z − cⱼ
~~~

Here z is excess flight. The light must cross x/(1−U) = αz **before** touching the moving surface. It then takes x/(1+U) = (1−α)z to get back to the root. Both lengths use x at the encounter. A transmitted mark arrives at s+2cᵢ+z. A reflected mark returns at s+1+z. Both reach their respective next ports at the same *label* r+cⱼ = q+1+z.

Put h = dz/dq. Then

~~~text
dt/dq = 1 + αh        v = dz/dt = h/(1+αh)
dr/dq = 1 + h         J = dq/dr = 1/(1+h) .
~~~

Preserve transverse displacement at the turn. An incoming velocity V on dq leaves with velocity JV on dr, before a fixed orthogonal split. Its integral is unchanged. Squared velocity integrates to J times the incident energy. A withdrawing fold stretches and weakens light. A returning one can compress and strengthen it. Even at an instant of unit gain the extra flight z can be positive.

## Where the energy goes

Use unit impedance. Sum the squared velocities of the incoming modes to obtain I. Incoming energy I dq less outgoing energy J I dq gives I J dz. We choose this continuous expression for the force conjugate to z, including at zero velocity. The spring and drag coefficients K and B are in **delay units**. A change of specimen need not preserve their values in distance units.

~~~text
K z + B v/(1+εv) = I J
d(K z²/2) + B v² dt/(1+εv) = (1−J) I dq .
~~~

The usual slide has ε = 0. The [material test](READING.md#two-materials) introduces skew. This is a massless, resistive slide with memory in its extension. Returning energy comes from the spring. Dissipated heat stays on the ledger and cannot push back. Pressure is a constitutive choice for this device. The model gives no equation for curvature of spacetime.

In a strip of width w with constant input the [solver](../../research/aether-reed/src/fold.rs) finds the root of

~~~text
K (z + wh/2) + B h / (1+(α+ε)h) − I / (1+h) = 0 .
~~~

The derivative on h > −1 is positive for 0 < α+ε < 1. A positive root lies at or below I/B. The other bracket runs from −1 to zero. Newton steps stay inside the bracket, with bisection available. Midpoint strain makes the finite change in elastic energy exact for the chosen step. The code requires forward time, positive gain, nonnegative extension and a resolved energy balance. A dark, tight spring can try to overtake the last ray. The [rejected example](../../research/aether-reed/tests/fold.rs) has K = 4 and B = 1/8. We stop with the previous state intact. That boundary needs a new physical model.

## Two hands without a shared dial

Shuttle's [sliding contacts](../shuttle/CLOCK.md) survive. Each carries a mass M, initial impulse H, local transverse positions X on the mass and Y on the guide. The pairs (M,H) are (1/2,1) and (5/4,0). For an arriving velocity multiplied by through amplitude g = 0.999 call the result a. Let b be the outgoing main velocity.

~~~text
b = X′/2          M X″ = a−b          Y′ = a+b
M X′ = H+Y−X      b_mid = (2 M X′_start + w a)/(4 M + w) .
~~~

Slip costs (a−b)² per unit time. Each of three taps takes amplitude √((1−g²)/3) times the unsplit arrival. One terminates here, one across the guide and one here after another crossing. They press the fold at every visit. Each hand releases a finite [lamp](../../research/aether-reed/src/driver.rs) when its own Y reaches one. The optional extra lamp opens at the third left pitch. Prepared springs supply the light. The [old bridge](../../research/aether-shuttle/src/bridge.rs) applies its two optical brakes, a variable divider and a twist. Its new pickup exposes the matched work **before** any fee. [Reed](REED.md) then splits that power once.

A causal prefix supplies both first pitches. If needed, the third pitch comes from a run with the earlier illumination present. The [complete run](../../research/aether-reed/src/lib.rs) must reproduce the triggers exactly. These replays exploit the matched ports and the finite number of prepared lamps. They would be unsafe for arbitrary coupling. The program rejects an inconsistency.

## What a cut must contain

The characteristic sweep advances q. A single step updates the two ports at dates q−cL and q−cR. Their outputs meet at one physical event. The order of the two updates can be reversed. An ordered queue carries the outgoing strips to their next q. Each step ends at a grid boundary, a change of incoming field, a change of shaft power or a local shutter crossing. A 2×10⁻¹³ tolerance resolves roundoff at shared endpoints. The time step 1/n limits the maximum strip width. Base half flights must span whole cells. Extra flight need not.

The laboratory stops at **t = 16**, a different cut from constant q. A strip crossing that cut at the fold is solved again for the partial incident width. Its remaining input is still upstream. An outgoing strip can have arrived at one port while its other share is still downstream. For each guide compare

~~~text
initial clock energy if fitted + matched bridge work if fitted
  = upstream + downstream + elastic storage + slide heat
    + kinetic energy + slip and terminated taps
    + shaft work outside the catch + remaining spring
    + absorbed reports and returns outside the feedback loop .
~~~

[Balances](balances.csv) also apportion the signed exchange to the clock, the two senders and the return. [Bills](bills.csv) check every report by source, both in energy and in displacement. A reflected fraction ρ contributes √ρ times its measured first-component travel, the transmitted fraction √(1−ρ) times its own. The total includes displacement in transit. The guide uses the same reduced work on the translating supports as the [bridge account](../shuttle/BRIDGE.md). The bridge separately accounts for the energy upstream of its matched outlets. This audit does not close a momentum budget for the restraints, measure numerical accuracy from energy alone or make the two clocks interchangeable.

## An independent time coordinate

The [second calculation](../../research/aether-reed/examples/audit.rs) steps all parts on medium time, locates fronts in cumulative histories, uses a quadratic for the resistance variable v/(1+εv) and evolves a clock under cell-averaged input with the exponential solution. It recomputes closures and spring discharges. It imports Shuttle and shares the bridge, lamp preparation and physical assumptions. It has no dependency on Reed's queue, root finder or contact code. [Its 70 runs](medium.csv) test the shared guide with no echo. The [marginal feedback case](REED.md#how-much-light) is sensitive to both integrations.

The [fixed-path test](../../research/aether-reed/tests/bench.rs) compares triggers, both strokes, charges, receipts and delivered returns with Shuttle for three preparations, including negative drift. The tests also reverse port order and follow a mark to its transmitted and reflected destinations. Passing these checks says something about this implementation. A different mechanical law could still give a different result.
