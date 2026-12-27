# Where the split comes from

[Construction 27](README.md) · [Joint in Rust](../../research/aether-yoke/src/joint.rs) · [Optical test](BLIND.md) · [Animate the bearing by hand](index.html#bearing)

## One material constraint

At the two ends of a pair of ideal lines, measure transverse displacement in units with characteristic impedance one. Incoming velocities are a and outgoing velocities are b. Both are pairs of three-component fields. Two components carry a paid report. One carries a spring discharge. In port space the endpoint velocity is a+b and the line force is a−b. Thus

~~~text
line power lost = |a|² − |b|² = (a+b) · (a−b).
~~~

Put the two endpoint coordinates of each component on one slider. All three sliders have to point in the same direction **in the plane of the two ports**. This angle is a generalized mechanical coordinate. It is distinct from the orientation of a polarizer in physical space.

~~~text
n = (cos θ, sin θ)                m = (−sin θ, cos θ)
Y = n X                           X has three components
Y′ = n X′ + m ω X                 ω = θ′
A = n · a                         B = m · a
~~~

The sliders are massless and free along n. Set n · (a−b) = 0. A bearing of inertia I and resistance μ takes the normal reaction. There is no spring on X or θ.

~~~text
X′ = 2 A
b  = n A + m (ω X − B)
I ω′ + μ ω = X · (2 B − ω X)
~~~

Contract the line force with the endpoint velocity. The tangential force vanishes. What remains gives the power identity

~~~text
|a|² − |b|² = ω X · (2 B − ω X) = d(I ω²/2)/du + μ ω² .
~~~

The same motions can drive a [third matched line](ORDER.md). When the local brake is fitted its power becomes heat. The figures never count both. A single field can lose more energy than the bearing keeps because another field can gain it back.

This is our constitutive law for a digital aether. We borrowed the question of mechanical backaction and the line-power convention from the [sources in the protocol](PROTOCOL.md#borrowed-ideas-and-supplied-parts). They do not predict this constraint or these numbers. The unit lines, available modes, ideal joints and comparison rules are still supplied.

## Controls with a clamp

At fixed θ, b = (2 n nᵀ − 1) a. Illuminate only the left line. The reflected amplitude is cos(2θ) and the transmitted amplitude sin(2θ). The reflected amplitude changes sign for right incidence. The [clamp table](clamp.csv) tests the squares from both sides. At π/8 the power split is equal. At π/4 the lines exchange their fields. The latter limit recovers [Reed](../reed/REED.md) at zero reflection. Reed's nonzero reflections used separate labelled modes, so a bilateral partial split is a different experiment here.

Release the joint at θ = π/4, X = 0 and ω = 0. Its first symmetry is supplied. The angle after illumination is computed. A moving joint can emit in darkness and two incoming waves can interfere. A single pair of probabilities assigned to each incoming source would lose both effects. Neither hand is informed which part of its received bill came from which end.

## A finite step with a work identity

Use constant incident velocities over h. Guess the mean speed Ω and write δ = h Ω/2. Evaluate n, m, A and B at θ+δ. The exact chord joining the two endpoint positions has tangential component cos δ ΔX and normal component 2 sin δ times the midpoint slider position. Impose the free direction on the chord.

~~~text
ΔX = 2 h A / cos δ
Z  = sinc(δ) (X + ΔX/2)
b  = n A + m (Ω Z − B)
Ω  = (2 I ω + 2 h Z · B) / (2 I + h (μ + |Z|²))
θ₁ = θ + h Ω                     ω₁ = 2 Ω − ω
~~~

Take sinc(0) = 1. Iterate the scalar equation from the old speed. Reject |δ| ≥ 1/4, a failure to settle within 32 iterations, or a mismatch of the chord or work at 2×10⁻¹². Failure leaves the old joint untouched. The locked control has Ω = 0 and its constraint can exert torque without doing work. For a free joint the discrete loss equals the change of kinetic energy plus h μ Ω² to the iteration tolerance. The [tests](../../research/aether-yoke/tests/joint.rs) compare reflection, simultaneous drives, post-illumination emission and rejected steps.

## The road to the joint

Keep [Reed's translating fold](../reed/FLIGHT.md). Let c₀ = 5/8, c₁ = 3/8 and α = 5/8. A ray launched by i at s carries the incident label q = s + cᵢ. The fold has excess delay z ≥ 0. It meets the ray at q + α z. The ray emerges at the stationary base of the spur at u = q + z. **This is where the joint sits.** Outlet j reaches its load at u + 1 − cⱼ. The next incident label there is u + 1. No remote label is passed to a load.

For a width dq the fold stretches the strip to du and multiplies all velocity amplitudes by J = dq/du. Its work is (1−J) times incident energy. It obeys

~~~text
K z + B_drag dz/dt = J P              t = q + α z
~~~

with K = 1/4 and B_drag = 3/4. Use midpoint z in the [fold step](../../research/aether-reed/src/fold.rs). P includes the returning shaft payments on their next trip, the bills and, in the shared experiment, the clock light. The clock passes the bearing on independent through lines. This surviving reference is a limitation.

[Transport](../../research/aether-yoke/src/transport.rs) splits at changes in shaft power, returning strips and shutter closures. Both endpoints launch before the new outgoing pair enters the queue. At medium time 16 a ray can still be approaching the fold, returning from the fold towards the joint, or travelling from there to a hand. A strip that straddles this cut contributes only the part that has actually arrived. The three in-flight accounts are separate.

For the reflected apparatus the clock masses, initial impulse, input contacts, legs and spring wiring exchange sides. The slide's outward direction follows its support. Its drift relative to that direction is unchanged. The [mirror test](mirror.csv) compares local records, event dates, angles, speeds and brake work. Reversing the numerical visit order is a separate control. Both tests leave the global integration time and the two outlets in place.
