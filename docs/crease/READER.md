# One launch, two crests, the same return

[Crease](README.md) · [Try the receiver](index.html#reader) · [Moving boundary](ROAD.md) · [Source and receiver](../../research/aether-crease/src/alias.rs)

## What can enter the record?

The primary receiver has the complete signed velocity field on a single returning line. It cannot inspect the incident line at the sliding end, the displacement of that end, its velocity or its heat. It has the same initial state in both trials. A power sample, the output of a charge store, or an arbitrarily fine count of the peaks of this field can only discard information. Access to a second physical signal is treated separately.

Take the [sliding end](ROAD.md#the-three-ages-of-a-ray) with γ = 2, zero mass and no spring. The incident amplitude u is positive. Write w for the magnitude of the reflected velocity. Then

```text
w = K u                 v = u w
w² + (u+1/u) w − 1 = 0
w = 2 / [√((u+1/u)²+4) + u+1/u] .
```

Consequently w(u) = w(1/u). Its unique maximum lies at u = 1. A high crest that rises from below this value and comes back down crosses it twice. This produces two reflected crests and no dark interval.

## Make the whole histories coincide

Equality of heights is insufficient. Light reflected while the end is receding takes a longer time to arrive. We must match *when* each height reaches the receiver too.

Use x as a parameter of two prepared source profiles. In the first world let s₁=x and U=2/(1+x²). In the second use u₂=1/U for |x|<1 and U elsewhere. Choose a strictly increasing launch coordinate s₂ as follows.

```text
x ≤ −1                 s₂ = x
−1 < x < 1             s₂ = 2[atan x + x/(1+x²)] + π/2
x ≥ 1                  s₂ = x + π
```

The derivative is U² in the middle, one elsewhere. Equivalently ds₂/dx=U/u₂. Both worlds use the same initial path and the same constitutive law. The lab can invert each launch map to prepare the source alone. The map supplies no signal to the wall. The second profile has finite corners.

At the same x, w₁=w₂. Since dr/ds=1/K=u/w, the two derivatives dr/dx agree. The additive constant agrees in the common past. The reflected velocities agree as functions of **the very same receipt coordinate r** for the entire real line. In the interior, v in one history equals K in the other. The end can follow a different trajectory while the entrance sees exactly the same light.

The energy on the incident line is 2π in the first case and π in the second. On the exchanged core, the difference integrates to ∫(U²−1) dx = π. All the difference is dissipated at the slide. Its final advance differs by π/2 and its round trip by π. An independent measurement of the input energy would settle this particular pair.

[Paired profiles](profiles.csv) use the same initial length at x = −32 and display the central part. [Refinement](equivalence.csv) retains the tiny numerical differences. At 512 panels per unit on [−32,32], the field discrepancy sampled at corresponding labels is below 3 × 10⁻¹⁶ and the receipt coordinate discrepancy below 3 × 10⁻¹³. Equality as a function of time follows from the derivative argument above. It does not depend on a rounding rule.

### Can two emitters actually supply the second history?

Let F be U on the left tail and zero on the right. Let G be zero on the left and U on the right. In the middle set F=(1−x)²/4 and G=(1+x)²/4. In the second launch coordinate, F and G are continuous single-crest fields that overlap. F+G=u₂. Each has integrated squared amplitude 3π/4−1.

Prepare the two outlets F/√q and G/√(1−q) with q=(1−√(2/π−1/2))/2. An orthogonal combiner with first row (√q,√(1−q)) sends F+G to the line. The sources together spend 2π, equal to the single source. The other port carries π away. We equalized the source budget, leaving the energy on the actual line different. The extra exit is available to an observer with access to the emitter. [Both outlets and the unused light](emitters.csv)

## The same bill, paid in a different order

Use a double profile

```text
U(x) = 2/[1+(|x|−2)²]       for |x| ≥ 1
       (1+x²)/2              otherwise .
```

Invert only the right core (1,3) in one experiment and only the left core (−3,−1) in the other. Translate the preceding launch map to the chosen centre. One history has one crest followed by two, the other two followed by one. The join at x = 0 remains illuminated. Both return fields still agree for all r. The input energy is now 2π + 44/15 in **both** histories. Each inversion advances its own launch coordinate by π. At x ≥ 3 the coordinates have rejoined. Both final positions, total drag work and all later velocities agree.

### Use the end as a second source

Let a fraction f of the existing viscous resistance be supplied by a matched transducer. It consumes fγv² per unit wall time. Assign this energy to an independent return mode, colocated with the end, whose power on arrival is Q=fγv²/(1+v). The rest stays as heat. This is a constitutive choice of an ideal transmission with exactly the drag it replaces. An added load has [a different effect](WORK.md#reading-the-moving-end).

For primary power P=w², Q/P=2fv/(1−v). Knowing the coupling and having both powers at one instant gives v=Q/(Q+2fP) and u=v/√P where P,Q>0. There is no need for a launch clock. At the centre of the first core and f=1/2 the primary power is 0.12304735 in both worlds. The secondary power is 0.28925738 or 0.02617159. Swell's old process receives just those two numbers. The choice of sample is made in the laboratory. [Process records](ports.csv)

### Can the body remember the order without a chosen sample?

Split each of P and Q equally. One half of each feeds a store X or Y. Use the charge in each store to set how much of the *other* channel's remaining power can turn a drive.

```text
X′ = P/2 − λX                   Y′ = Q/2 − λY
positive travel rate = QX/12    negative travel rate = PY/12 .
```

The drives oppose each other. The transmission fractions X/6 and Y/6 lie below one because each store receives at most half the source energy, which is below 6 in all four preparations. Escaped power, leakage, useful travel on both sides and remaining charges are recorded. These are ideal charge-dependent transmissions. The comparison receives no sample request.

With λ=0 the total charges coincide across the two order histories. The difference of their net travels has the sign of

```text
∫ (Q₁₂ − Q₂₁)(r) [ 2 ∫_{−∞}^r P(t) dt − ∫ P(t) dt ] dr .
```

This follows by exchanging the order of integration in the two travel terms. The bracket is negative on the first core and positive on the second by symmetry. The secondary difference has the opposite signs, because the high branch has the greater wall speed. The integral is strictly negative for f>0. Time reversal exchanges the two histories and reverses net travel. Thus the two signs are opposite. A permanent position is still a resource in this construction.

At f=1/2 the measured travels are −0.11164 and +0.11164 for λ=0, and −0.03489 and +0.03489 for λ=0.1. With the transducer removed both are zero. A single symmetric episode and its folded partner also give essentially zero total net travel. The comparison is sensitive to order. [Leak and coupling sweep](orders.csv) · [Tests](../../research/aether-crease/tests/light.rs)

## Ask again with the light that came back

Keep the transducer out. Change the preparation so the reader has time to receive a report only after the two cores have passed the end. Start at x=−8 with a round trip of 16. Ramp the common leading tail by z²(3−2z) for z=(x+8)/4 between zero and one. The primary remains positive after launch. There is no second opening. The earliest return is at s=8 and the exchanged profiles have already rejoined their launch coordinates in the order experiment by s=3+π.

At the entrance immediately send fraction a of the *power* of each primary return down the same guide in a second polarization. The field amplitude is scaled by √a. The second reflection is collected once. Both channels push the same end. The delay solver reads only light that has reached the entrance. No second pulse is generated by the laboratory.

Store the remaining primary power with leakage 0.08. The echo drives a load with transmission equal to this charge divided by 12, safely above the energy budget as a capacity. This gives the receiver a physical quantity to compare without a timestamp.

| Launch | Front of the new return, a=1/2 | Travel |
| --- | ---: | ---: |
| One | 32.16976 | 0.010107 |
| Two | 29.01121 | 0.012986 |
| One then two | 36.66375 | 0.029867 |
| Two then one | 36.66375 | 0.029867 |

In the first pair the end still has different positions when the first recycled ray reaches it. The gap is not exactly π because the original tails are still driving the line. In the second pair the end has the same state, the primary input is again identical and all future recycled light is identical by causality. A deterministic downstream observer with no record of the earlier wall motion cannot recover the order in this late arrangement. A shorter loop could intervene earlier.

The [feedback integrator](../../research/aether-crease/src/echo.rs) evaluates the past primary by linear interpolation in receipt time. `front` is a laboratory diagnostic at the onset of a smooth profile. `motor` is finite travel at the last returned ray. In [the ledger](echo.csv), `dose` and `recirculated` end at the last launch label, while the receiver has already seen returns through its arrival. `feed_gap` records power integrated between those two cuts on the feedback channel. Thus dose equals primary received after splitting plus echo, drag work and the feedback gap, to numerical accuracy. The motor spends part of the received echo. [Both optical channels](arrivals.csv)

## How fragile is exact invisibility?

Give the end mass M>0, no spring and the same known initial state. In [the moving boundary equation](ROAD.md#the-three-ages-of-a-ray) eliminate the incident amplitude in favour of the return. With γ=2,

```text
dv/dr = (2/M) [ w²/(1−v) − v/(1+v) ] .
```

For any compact speed range inside (−1,1) this right side is locally Lipschitz in v. Given an exact record and the initial velocity it fixes v, hence K. The initial length fixes the constant when integrating ds/dr=K. Recover the incident field by undoing the reflection. This is uniqueness for a known body, a known single input channel and a complete record from a known initial state. It does not identify a hidden upstream splitter.

For a quantitative control let v₀ be the zero-inertia branch in launch coordinates. For M>0 the right side of M dv/ds = 2u²/(1+v) − 2v/(1−v) decreases with slope at most −2 for v≥0. With the same initial velocity the difference is bounded by an exponential convolution of |v₀′|. In particular its supremum is at most M Lip(v₀)/2 and its integral is at most M times the total variation of v₀ divided by two. Bounded profiles with a common speed bound below one therefore have converging delays and fields as mass decreases. The inverse can be very sensitive to error.

We integrate both prepared launches from x=−8 to 8, with equal initial equilibrium velocity. On the common receiving interval compare the piecewise linear returns using the union of their knots. Peak difference falls from 0.10459 at M=1 to 0.001891 at M=1/64. We include the change in kinetic energy. [Inertial trajectories in Rust](../../research/aether-crease/src/inertia.rs) · [Two resolutions](masses.csv)
