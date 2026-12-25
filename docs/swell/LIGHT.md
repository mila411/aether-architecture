# What counts as an emission?

[Swell](README.md) · [Compare the paths](index.html#fork) · [Inspect the resonance](index.html#ports)

A crest belongs to a particular cross-section. A launch belongs to a source. A notice belongs to a channel. There is no assumption that their counts agree.

## Two emissions, one split

Let `f(t) = 1.08 sech² t` be a velocity profile moving along a guide of unit impedance at unit speed. This solution extends through all negative times. A change of the time origin just translates the profile. Every finite point in its tail carries positive power.

Apply a balanced, lossless junction `(x,y) ↦ (x+y,x−y)/√2` twice in the first history and once in the second.

* **Split.** One outlet emits f. Divide it at the first junction. Use path lengths 4 and 4+d before the final junction.
* **Pair.** Two separately prepared outlets emit `f(t)/√2` and `f(t−d)/√2`. Both guides have length 4. Time offsets are spatial translations of prepared motion. The sources are coherent and intentionally matched.
* **Controls.** Remove the difference in length, or reverse the sign of only the second outlet of the pair. Reversal exchanges the two final ports. The second source is then optically relevant.

Immediately before the final junction in **both** histories, the two incoming velocities are

```text
f(t−4)/√2,   f(t−4−d)/√2 .
```

Consequently both outputs, including the relatively dark difference port, agree as functions on the whole real line. Total source energy is 1.08² × 4/3 = 1.5552 in either case. An observer permitted even the entire downstream field cannot infer whether the second source existed. Access to the upstream geometry breaks the premise.

The sum port has one or two maxima, depending on d. Set `y = tanh²(t−4−d/2)` and `a = tanh²(d/2)`. Apart from a positive factor the velocity is

```text
(1−y)(1+ay) / (1−ay)² .
```

Its derivative with respect to y has the sign of `3a−1−a(3−a)y`. At d = 2 atanh(1/√3) ≈ 1.31696 the central crest flattens. Beyond that length two maxima separate. This does not require a dark interval. The outgoing sum profile on t ≥ 0 at d = 1.5 is exactly the coherent illumination used for the [mechanical rack](WORK.md#one-body-two-opportunities). The rack has a specified state at t = 0. The identity of the two optical histories holds without that state.

[Source, arm and port histories](fork.csv) · [Solver](../../research/aether-swell/src/fork.rs) · [All-time energy and peak checks](../../research/aether-swell/tests/fork.rs)

## A third crest without more forward work

Here one line has two transverse components. Represent them by a complex amplitude. Let x = exp(−t), t ≥ 0, with

```text
A = x⁶(12−11x)              B = x(1−x)²
f = A + cB                  c = n(1+i)/12 .
```

The exponentials are already distributed along a semi-infinite guide. Equivalently each is a decaying mode. A and B have individual maxima at log(77/72) and log 3. The total field has no finite dark interval. A local mode h starts at rest and obeys

```text
h′ = 2f − 4h        u = f − 2h        side = 2h
d|h|²/dt = |f|² − |u|² − |side|² .
```

The direct and re-emitted waves meet continuously. Motion captured while the early lobe passes keeps radiating while the later one grows. Close the side port and the damping changes to `h′ = 2f − 2h`. Then all incident energy eventually goes forward. It would be inconsistent to keep the original damping after removing the side port.

With the port open, `u = U + cV`, where

```text
U = x⁴(−28+108x²−77x³)/3       V = x(1−x)²(4x−1)/3 .
```

For nonzero imaginary c, u can vanish only at a zero of V. Over 0 < x ≤ 1 those are 1 and 1/4, where U is nonzero. The forward power stays positive at every finite time. Pointwise positivity has no uniform lower bound on this decaying guide. The [ring](READING.md) supplies a separate bound away from darkness.

Integrating products of the real basis functions over the whole half-line uses `∫ xᵐ dt = 1/m`.

| Pair | First squared | Cross product | Second squared |
| --- | ---: | ---: | ---: |
| A, B | 61/182 | 43/2520 | 1/30 |
| U, V | 19/130 | −31/7560 | 1/630 |

In units of work at a matched forward termination the increment from admitting B is

```text
Δ = (|c|² − (31/6) Re c) / 630 .
```

With n = 31 the added component alone gives about 0.02119 forward. Together the preparations supply about 0.86823. Exactly **19/130** goes forward, the same as for A alone. About 0.72208 leaves at the side. At n = 24 the increment is negative and at 36 it is positive. The open contact has changed the useful overlap of the two components. There is no unique assignment of the interference term to a specific past light.

| n | Input maxima | Forward maxima | Marginal forward work |
| ---: | ---: | ---: | ---: |
| 12 | 1 | 3 | negative |
| 24 | 2 | 3 | negative |
| 31 | 2 | 3 | zero |
| 36 | 2 | 3 | positive |

At 31 the forward maxima are at about 0.01019, 0.55173 and 2.18752. Their powers differ by more than two orders of magnitude. A detector with a floor can easily report fewer.

## A witness for the count

The [extremum routine](../../research/aether-swell/src/resonator.rs) multiplies each velocity by 36 to obtain integer coefficients. Differentiate the squared length in x. For each open half interval use `x = (l+r z)/(2+2z)` with (l,r) equal to (0,1) or (1,2). After clearing the denominator, Descartes' sign rule bounds the number of positive roots. At n = 31 the upper counts are 1 + 2 for the input and 2 + 3 for the output. Exact sign changes on disjoint dyadic brackets attain the bounds. The shared midpoint is checked separately. A factor that vanishes only at x = 0 is outside the observation domain. Reversing from x to time preserves maxima.

The laboratory refuses an incomplete certificate. It uses floating point only to locate the isolated roots and evaluate their heights. The field itself never takes a branch at a maximum. [Certified extrema](extrema.csv) · [Finite trajectories](resonance.csv) · [Signed amplitude sweep](marginal.csv) · [Quadrature and controls](../../research/aether-swell/tests/resonator.rs)
