# What a stopped beam can do

[Whorl](README.md) · [Try the two exits](index.html#dark) · [Release law](../../research/aether-whorl/src/release.rs) · [Proof and numerical limits](BOUNDS.md) · [Receipts](RECEIPT.md)

## Make a machine from the outgoing light

A moving receiver spoils the assumption of a fixed comparison. It also leaves a way to finish a job after all the input has passed.

On the [rotor](JUNCTION.md) the two departing vectors are g_B Jn and −g_C n. Give the second one a fixed rotation of −π/2. It now points along the first tangent with signed amplitude g_C, for **every** heading of the mount. Use equal paths and an ideal lossless mixer. Let both exits drive matched loads from birth.

```text
M₊′ = (g_B + g_C)² / 2            M₋′ = (g_B − g_C)² / 2
M₊′ + M₋′ = g_B² + g_C² .
```

The sum and difference refer to fields. Combining measured intensities would lose the sign. The mixer and the handedness of its quarter turn are supplied. Its outputs have no return to the junction. Their common travel delay is taken as zero. An equal nonzero delay shifts their whole histories. The laboratory can instead account for separate exits, never both versions as extra energy.

The machine has no timing input, latch, explicit memory of a request, test for extinction or instruction to release energy. The same equations run throughout. There are two inputs that an experimenter can change. Mirror the old stroke. Or reverse the field halfway through a later axial inquiry. The second change preserves both intensity and the unoriented polarization axis at every age. The exit that finishes records the parity of these two changes.

## When the inquiry passes

Take the closed positive or negative stroke. Supply a velocity along the initial B axis, amplitude ε, for L = π/10. The level profile keeps its sign. The reversed profile changes sign halfway. The latter has zero net incident displacement. Both guides together cost 2Lε². At ε = 1/8 that is 0.00981748.

| Past | Inquiry | Sum at last ray | Difference at last ray | Final sum | Final difference | Sole turn | Wait from last ray |
| --- | --- | ---: | ---: | ---: | ---: | --- | ---: |
| Positive | Level | 0.46663 | 0.40023 | 0.46663 | **1.26812** | Difference | 32.87757 |
| Positive | Reversed | 0.46433 | 0.39508 | **1.33968** | 0.39508 | Sum | 154.57121 |
| Negative | Level | 0.40023 | 0.46663 | **1.26812** | 0.46663 | Sum | 32.87757 |
| Negative | Reversed | 0.39508 | 0.46433 | 0.39508 | **1.33968** | Difference | 154.57121 |

See [all amplitudes](release.csv). Neither B nor C finishes in these four trials. Each arm keeps all its preparation work. The angular energy at the join is 0.875, less than the cost of a turn. If both mixed loads began empty at the inquiry, the total they could ever receive together would be 0.875 + Lε². This is only 0.87991 at ε = 1/8. The old light prepared the mount **and** partially turned the loads. Removing either contribution would change the result.

At the end of any illumination let q, ω₀, K₀ and M₀ denote the state then. In darkness q stays fixed. Put D = |q|² + l² for witness radius l. For D > 0,

```text
ω(t) = ω₀ exp(−Dt/I)
H± = K₀ (q_B ± q_C)² / (2D)             H_witness = K₀ l² / D
M±(t) = M±₀ + H± (1 − exp(−2Dt/I)) .
```

When M₀ < 1 < M₀ + H the wait is −I log(1 − (1−M₀)/H)/(2D). Equality at the limit gives no finite crossing. There is no need to integrate billions of dark steps. With exactly D = 0 the spin remains constant and every power is zero.

## No smallest positive inquiry in this model

With the free mount at the join, the leading motion during a weak inquiry is θ = ±5t + O(ε²). Integrating the velocity on the turning rails gives, for the positive past,

```text
level        q = ε (1,−1) / 5             + O(ε³)
reversed     q = ε (√2−1) (1,1) / 5      + O(ε³) .
```

Reflection reverses the second component and exchanges the two mixed loads. At ε → 0 through positive values, the selected channel approaches the whole 0.875 of spin energy. At exactly zero the mount spins at the pivot forever. Taking infinite time before taking zero amplitude and taking zero amplitude first give different results.

The [uniform bounds](BOUNDS.md#arbitrarily-weak-light) give one finite turn at the intended exit and none at the other throughout **0 < ε ≤ 1/8**. In this range a whole turn always takes place in the dark. With d = lim |q|²/ε² the leading wait is

```text
t ε² → −I log(1 − (1 − M_prepared)/0.875) / (2d) .
```

The limit is about 0.51566 for level and 2.44353 for reversed. At amplitude 1/65,536 the numerical fields predict waits near 2.21 and 10.49 billion model time units. The theorem uses an exactly closed old path. The finite numbers are numerical estimates of the coefficients. The smallest samples put the greatest demands on accuracy at the pivot.

## A full revolution

Let a constant axial field of amplitude ε span T = 2π/s with positive initial speed s = 5. A prescribed uniform rotation would give zero displacement at the end. To see what the actual contact does, expand on this fixed finite interval. The equations are smooth in ε. Reversing the amplitude changes the sign of q and leaves the heading unchanged, so q has odd powers and θ has even powers.

```text
q₁(t) = (sin(st), cos(st)−1)/s
Iω₂′ = 2 q₁ × q₁′ − |q₁|² s = −4(1−cos(st))/s
θ₂(t) = −4 (t²/2 + (cos(st)−1)/s²)/(I s)
q(T) = ε³ (−2T²/(I s²), 6T/(I s³)) + O(ε⁵) .
```

The third line integrates the torque twice from zero correction. Integrating θ₂ times (−sin(st),−cos(st)) gives the fourth. The leading vector is about (−1.80473, 0.86169). Its difference component receives about 89% of the spin energy, enough for the prepared difference load to finish. The other stays short. Thus the wait now grows as **ε⁻⁶** for sufficiently small positive amplitude. Holding ω fixed would have missed the entire release.

| Amplitude | Wait | Wait × ε⁶ |
| ---: | ---: | ---: |
| 1/16 | 225,047 | 0.013414 |
| 1/32 | 14,233,245 | 0.013256 |
| 1/64 | 908,377,365 | 0.013219 |
| 1/128 | 58,095,984,463 | 0.013209 |

This is a tuned cancellation. A generic duration leaves a first-order displacement. The sixth power describes a limit at the stated duration, with no claim of a uniform exponent across durations or a uniform numerical certificate for these samples.

## Charge the bearing

Rotate only the axial inquiry by π/4. Starting at q = 0, rotational covariance in the slide plane rotates q by the same amount and leaves ω unchanged. Both exits now get about half the available spin energy in the weak limit. At ε = 1/64 the level trial with the positive past finishes at **0.89821 and 0.83171**. The energy still leaves the rotor. There is no turn.

Instead attach the witness from birth, retaining the original axial source. At l = 0.01 and ε = 1/64 it takes 0.74694 units over the lifetime. The two exits reach 0.46271 and 0.52027. See [the load sweep](loads.csv). With a fixed witness the earlier trajectory also changes. One cannot simply subtract a fee after the original flight.

For l = κ ε the change during preparation is O(ε²) on the finite interval. It leaves the leading weak displacement unchanged. The available fraction in the intended outlet tends to d/(d+κ²). A strict limiting surplus requires

```text
κ² < d (0.875 / (1 − M_prepared) − 1) .
```

For level light this gives κ below about 0.18856. For the reversal the limit is about 0.09241. The equality case needs higher orders. At ε = 1/8 a ratio of 0.18 already defeats the level turn. At 1/16,384 that ratio permits it and 0.19 defeats it. This is a limit for the instrument with this particular preparation.

## Bring back the moving guide

Use the [actual slide law](../../research/aether-crease/src/guide.rs) from Crease on a shared guide upstream of the inquiry. A separate prepared path brings the old stroke. Arrange the leading ray to join it at age 8. The common initial flight can be absorbed into the prepared position of the field. Both return components pay their way. No sensor on the mount determines when to send them.

The pulse launched at amplitude e = 1/8 has constant total power P = 2e² even across sign reversal. With no spring the wall speed v and K = (1−v)/(1+v) are constant during contact. For a free slide the drag γ satisfies γv = 2PK. The K = 1 control pins the end with a support. The moving end returns velocity −Ke for duration L/K and spends (1−K)PL. A fixed absorber returns −√K e for duration L and spends the same amount. Both deliver KPL. The minus sign is immaterial to work in these closed preparations.

| Fraction K | Moving end, level light | Fixed absorber, level light |
| ---: | --- | --- |
| 1 | Difference at 32.88 | Difference at 32.88 |
| 1/2 | Neither completes | Difference at 65.88 |
| 3/8 | Sum at 142.98 | Difference at 87.88 |
| 1/4 | Difference at 14,233,245 | Difference at 131.88 |

Waits in [the comparison](road.csv) start at each pulse's own last ray. No single timer has to know when that happened. At one quarter the actual received amplitude is 1/32 and the duration is exactly one free revolution. This is how the moving road finds the longer wait. Changing e with γ fixed would also change K.
