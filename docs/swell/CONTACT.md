# Does the next encounter need a tick?

[Swell](README.md) · [Run the old reader](index.html#weft) · [Design record](PROTOCOL.md) · [Continuous exchange](../../research/aether-swell/src/melt.rs)

An encounter in [Weft](../weft/MOTION.md) uses all eligible triples, retains the odd units, then dispatches equal numbers to the neighbours. This order helped a luminous crest travel. Which part survives when the collision never closes?

## A continuous relative of Weft

Keep the ring and the four transverse velocities +1, −1, +2, −2 at each site. Now x, y, z, w are nonnegative concentrations. With Δ the sum of the two neighbouring values minus twice the central value, use

```text
n = (x,y,z,w)                  light L = x − y + 2(z − w)
F = x²w                        G = y²z
r = κ(F − G)                   ṅ = r(−2,2,1,−1) + Δφ(n)/2
φ(v) = v   or   v²             κ = 1/4 unless stated
```

This is a change of constitutive law. The quadratic flux rewards concentration. It has no rounding or last unpaired particle. Neither law has a global departure, a contact ordinal or an orientation choice. Both conserve the sums of x+y+z+w, L, and x+y+4z+4w. Inverting the signs interchanges x with y and z with w. Reflection of the ring commutes with both laws.

Use `a = (2,0,0,1)` and `b = (0,2,1,0)`, both dark. The reaction preserves L at each point. Under linear transport, L itself follows the heat equation and remains identically zero. For the quadratic alternative the transported moments at birth are +2 and −2. At an interface a nonzero optical derivative is unavoidable. The two uniform words stay dark. In `abab` the initial derivative at the first site is −4. At 100 samples per unit the maximum magnitude is about 0.39057. Setting κ to zero also permits a transient. A flash alone does not establish that a triple reacted.

| Seven-site census | Result |
| --- | ---: |
| Preparations | 128 |
| Weft with a nontrivial drift of the recurrent state | 28 |
| Weft with 0 / 1 / 2 / 3 payments at seven open mouths | 16 / 70 / 28 / 14 |
| Any local light under linear transport | 0 |
| Any local light under quadratic transport | 126 |

These columns answer different questions. Drift concerns a translated state on an old orbit. A transient over a boundary is a much weaker result.

[All words](bridge.csv) join [the original seven-site archive](../weft/sevens.csv) by preparation. The maximum, first sampled maximizer and final height refer to 0 through 12 in steps of 0.01. The reported conservation error is a maximum over the three totals. [Three profiles](flux.csv) include the reaction-free controls. [Refinement](refine.csv) goes from 40 to 640 RK4 steps per unit. A moving maximum can fall between samples.

## Why the new crest cannot orbit forever

Let H be the sum of `v(log v − 1)` over species and sites with value zero at v = 0. The local reaction contributes

```text
−κ (F−G) log(F/G)
```

and each undirected edge for each species contributes

```text
−(φ(u)−φ(v)) (log u−log v) / 2 .
```

Both are nonpositive. The derivative is an interior calculation. Nonnegative concentrations remain nonnegative because an empty species has no outgoing flux or consumption. On a finite connected ring any species present anywhere becomes positive everywhere for positive time. Each missing reaction partner in a uniform triple is produced immediately when κ is positive. Identically absent species in the reaction-free control can be omitted.

For a quantitative bound at fixed total population M, `|log u−log v| ≥ |u−v|/M` on the positive range. For quadratic transport `|u²−v²| ≥ |u−v|²`. The time integral of every cubed edge difference in absolute value is finite, since H is bounded below. For linear transport the squared differences suffice. Bounded rates on the compact concentration region give uniform continuity, so these differences tend to zero. Total signed motion is zero. All optical levels therefore tend to zero. A persistent nonuniform state translating around this finite ring would also contradict the strict decrease of H, which is invariant under translation.

This argument needs no fixed sample interval. It also gives up finite-speed transport. Swell uses [characteristics on a string](READING.md) for the propagation experiments.

## An eye that expects darkness

The old [Onset](../../research/aether-weft/src/gaps.rs) remembers one bit. Only a zero reading can turn it off. Feed it 193 samples covering three circuits of the scalar line below. The new adapter sends `2` for every nonzero velocity and `0` for zero. It discards size and sign deliberately. This tests the old presence contract outside its original physical family.

| Input | Actual rises passed by the transducer |
| --- | --- |
| Either bright history, cold reader | one, at first contact |
| Either bright history, already lit | none |
| 1, 10⁻¹⁰⁰, 1 | one |
| 1, 0, 1 | two |
| Omit the actual zero | one |

The two genuine rises and one rise delivered twice give the same `2 2`. Weft's separate `gaps rises` process rules both records out under its own four-site assumptions. This result exposes the price of trusting a channel. It supplies no verdict on the continuous medium. [Messages](rises.csv) · [Process driver](../../research/aether-swell/examples/peers.rs)

## One contact with an unlimited record

For a second experiment, take a scalar string ring of circumference 2π. Use unit characteristic speed and impedance. Incoming transverse velocities R and L are functions of remaining travel, prepared as

```text
B = 4 + cos t                    R = B + D       L = B − D
D = c sin(2t) or c cos(2t)       c = 3/8
```

During the first circuit both beams in the sine preparation have one power maximum, both in the cosine preparation have two. For the sine case the equation for an extremum is quadratic in sin t with just one admissible root when 0 < |c| < 1/2. For the cosine case the derivative contains sin t and `1 ± 4c cos t`. The additional extrema appear for |c| > 1/4. Each beam has mean power `16 + 1/2 + c²/2` in either preparation. Peak counts here refer to a travelling profile on one geometric circuit. No collision uses this interval.

A mass of two at the contact obeys `v′ = 2B − v`, initially v = 10. Its outgoing velocities in circulation order are `v−L, v−R`. The derivative of the kinetic energy v² is incoming power minus outgoing power. On return, `B(t+2π) = v(t)−B(t)` and `D(t+2π) = D(t)`. Thus the entire history of v, acceleration and energy is identical, including all subsequent returns. On the first flight `v = 8 + cos t + sin t + exp(−t)`. The [exact recurrence](../../research/aether-swell/src/loop_line.rs) carries harmonic terms and a polynomial times an exponential across the geometric seam. The code evaluates at most twelve requested laps plus one for the in-flight field. The equality argument has no lap limit.

The constant velocity bias here is a strong preparation. It provides a uniform positivity check. Put b = B−4 and p = v−8. The conserved quantities

```text
2 ∫[t,t+2π] b² + p(t)²   = 2π + 4
2 ∫[t,t+2π] b′² + p′(t)² = 2π
```

follow by differentiating and using the return law, also for its derivative. The endpoint bound `|b(t)|² ≤ coth(2π) ∫(b²+b′²)` follows by integration by parts against `cosh(t+2π−s)/sinh(2π)` and Cauchy–Schwarz. Every characteristic is therefore at least `4 − √((2π+2)coth(2π)) − |c| > 0.74`. This covers every location on the ring. [The second ring](READING.md) removes the uniform velocity.

At displacement x the two histories of the local velocity differ by the difference of their odd parts at t−x and t+x. The RMS over a circuit is `2 |c sin(2x)|`. Move away from the centre and the difference can appear. Average the velocities at opposite displacements and it cancels exactly. A strain-sensitive or side-resolving instrument has a different observation space. [Contact history](ring.csv) · [Positions](places.csv) · [Tests](../../research/aether-swell/tests/loop_line.rs)
