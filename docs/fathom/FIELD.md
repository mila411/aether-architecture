# The empty interval

[Research note](../notes/ETHER_FATHOM.md) · [Protocol](PROTOCOL.md) · [Source](../../research/aether-fathom/src/lib.rs) · [Station readings](READING.md) · [Tables](README.md)

## Three different debts

**Historical.** In [chapter I of *Treatise on Light*](https://www.gutenberg.org/files/14725/14725-h/14725-h.htm), Huygens considers a disturbance transmitted through touching spheres. Thomson's [*On Vortex Atoms*](https://www.cambridge.org/core/journals/proceedings-of-the-royal-society-of-edinburgh/article/abs/4-on-vortex-atoms/12A04500F99264C9BFB6B029DF7F798E) asks how organized motion might have the persistence of matter. Here we test the loss of that persistence. Nothing in either source supplies our rotor dynamics. [Earlier work on circulation](../notes/THREADS.md) concerns a different medium.

**Mathematical.** For a mechanical realization of the sine-Gordon equation, see [chapter 10 of the UCSD soliton lectures](https://courses.physics.ucsd.edu/2009/Spring/physics221a/LECTURES/CH10_SOLITONS.pdf). Coupled pendula have an on-site restoring torque and an elastic cost of relative twist. The model has localized oscillations known as breathers. [Rosales, §1.2, equation 1.8](https://math.mit.edu/classes/18.306/WWW2015/Notes/Breathers.pdf#page=5) gives a continuum family. We use its standing member to test the solver. We never initialize a moving breather or impose its speed, phase, trajectory or a change of reference frame on the runs that test propagation.

**Constructed.** We select a fixed line, pinned ends, a periodic well, the definition of an island, optical loads, a transfer law, sinks and the local readout. The mathematical model already admits persistent organization. Our tests concern which features of it can vanish and what can still be measured. We do not infer a physical aether, a stable atom, inertial mass or an identification of these islands with the vortices of the historical theory.

## A line with no stock

An interior point holds two finite real coordinates, unwrapped twist q and angular rate p. Adjacent turns separated by 2π still cost elastic energy. Both ends have q = p = 0. At pitch h, unit inertia per unit length, wave parameter c and drag γ,

```text
dqᵢ/dt = pᵢ
dpᵢ/dt = aᵢ − γ pᵢ
aᵢ = c² (qᵢ₋₁ − 2qᵢ + qᵢ₊₁)/h² − sin(qᵢ)
dᵢ = (qᵢ₊₁ − qᵢ)/h
V(q) = 1 − cos q
Eᵢ = h [ pᵢ²/2 + V(qᵢ) + c² (dᵢ₋₁² + dᵢ²)/4 ]
```

Missing bonds at the ends contribute zero. Include both endpoints in the sum. For the harmonic control set V = q²/2 and replace sin q by q. A π crossing there would only be a threshold comparison. The quantities are dimensionless. c is the coefficient of spatial coupling. No body is required to travel at c.

Take c = 1 and γ = 0 unless stated. With τ = h/4 by default, velocity Verlet gives

```text
p ← p exp(−γ τ/2)
w = p + (τ/2) a(q)
q′ = q + τ w
p′ = w + (τ/2) a(q′)
p′ ← p′ exp(−γ τ/2)
```

The split friction deposits the exact kinetic difference of each rate scaling in the laboratory heat account. Explicit loads and drains have separate entries. No discarded energy feeds back. The integrator approximates the mechanical dynamics. We report energy errors and step controls. Neither uniform angular momentum nor axial momentum of a moving mass is asserted. Restoring torques, endpoint supports and the source can exchange impulse.

## Which motion is called matter?

The [outside observer](../../research/aether-fathom/src/observe.rs) assigns each sample the integer floor((q + π)/(2π)). An island is a maximal connected interval of a single nonzero well. In the primary trial all active episodes have exactly one island in well +1 or −1 bounded by two edges. The total winding between the fixed ends remains zero whether such an island exists or not. A crossing alone does not have the asymptotic vacua of an isolated continuum kink.

A sampled episode begins with a nonzero island count and ends at the first zero count. Record the earliest largest |q| during that episode, its sign, time and position, and the widest interval on that row, in multiples of h. At equal spatial maxima take the leftmost. The maximum number of simultaneous islands is recorded separately. An episode cut short by the end of observation has a provisional peak. We exclude it when counting completed episodes.

The [tap](../../research/aether-fathom/src/lamp.rs) signals outward arrival at |q| ≥ π from the interior. Exactly −π belongs to the central half-open well for counting and reaches the threshold for the tap. A blank uses the stricter |q| < π everywhere. Each diagnostic has its own convention. We retain an empty step only if the entire interpolated path clears the ridge.

On a frictionless step take qᵢ(s) = qᵢ + s pᵢ + s² aᵢ/2 for 0 ≤ s ≤ τ and interpolate linearly in space. The deviation from the time chord is bounded by τ² |aᵢ|/8. Subtract this and the larger endpoint magnitude from π, then minimize across sites. A positive result is sufficient. In [four of 135 distant gaps](breaks.csv) this inexpensive bound alone was inconclusive on at least one step. There the code tests the endpoints and any interior quadratic vertex on those steps. All 135 pass, with minimum reported margin above 0.000034. These are floating-point checks of a specified numerical interpolation. They do not bound the error relative to the continuum solution.

## A stationary check and a moving preparation

Take η² + ω² = 1. For the standing continuum solution

```text
q(x,t) = 4 atan[ η sin(ωt) / (ω cosh(ηx)) ]
q(x,0) = 0
p(x,0) = 4η / cosh(ηx)
```

the first ridge is exceeded when η |sin(ωt)| > ω. At η = 0.6 the field remains localized without reaching it. At 0.8 it repeatedly crosses. On a line from −40 to 40 with pinned ends, the maximum twist errors across both checks sampled at quarter times through 20 were [0.14676, 0.03646, 0.00910 and 0.00227](standing.csv) at h = 0.2, 0.1, 0.05 and 0.025. Each halving also halves τ. The errors include truncation at the pinned ends.

For travel, use f(x) = cos²(πx/(2R)) inside |x| < R and zero outside. Prepare q = −Bx f(x), p = A f(x). The [screen](grid.csv) uses half-length 48, h = 0.2, time 40, R = 3, 4, 5, A = 2.5, 3, 3.25, 3.5, 3.75, 4 and B = 0, 0.5, 1, 1.5, 2. All start in the central well. The main run uses R = 4, A = 3, B = 1. The other travelling example uses 3, 3, 2. At h = 0.1 and half-length 96, [the main run](episodes.csv) starts with 16.687545 and has maximum observed energy error 0.001290. Doubling time resolution reduces it to 0.000322. Extending the half-length to 144 preserves the recorded episode times and positions. A continuum light cone alone would be insufficient to guarantee this on a discrete solver.

## Energy crossing an empty region

For the [blank audit](blanks.csv) use c = 1 without drag. To the right of bond b include sites b + 1 through the end. Sum the following discrete current over the intervening steps, positive to the right.

```text
Jᵢ = −(wᵢ + wᵢ₊₁)(dᵢ + d′ᵢ)/4
Cᵢ = h τ² aᵢ² / 8
Rᵢ = V(q′ᵢ) − V(qᵢ) − (q′ᵢ − qᵢ)(sin q′ᵢ + sin qᵢ)/2
Δ(Eᵢ − Cᵢ) = τ(Jᵢ₋₁ − Jᵢ) + h Rᵢ
```

Set endpoint accelerations and exterior currents to zero. Expanding the two half kicks about w gives the kinetic difference hτw(a + a′)/2 + ΔC. The shared bond terms then telescope. The trapezoid remainder satisfies |R| ≤ |Δq|³/12 since |(sin q)″| ≤ 1. The right-hand energy change equals accumulated flux plus the change in C and the integrated remainder. Across the third gap these terms are about 4.24130, 0.000151 and 0.000433. This identity audits the discrete update. It does not remove integration error.

The laboratory puts the cut on the bond containing the midpoint of the adjacent episode peaks. An exact site midpoint uses the right bond. This retrospective choice never steers the field. The last pair uses a provisional crown. [The standalone checker](../../tools/check_fathom.rs) recovers the motion by a position-only recurrence and computes flux directly from differences between consecutive twists.

## The price of a wall

A pinned line with c = 1 that reaches |q| ≥ π has a lower energy bound. Linearly interpolate q to U. Let G = ∫ Uₓ²/2. On each bond the potential trapezoid differs from the integral by at most h(Δq)²/12 since |V″| ≤ 1. Summing gives at most h² G/6. For h < √6,

```text
H ≥ (1 − h²/6) G + ∫ V(U)
  ≥ √(1 − h²/6) ∫ |Uₓ| √(2 V(U))
  ≥ 8 √(1 − h²/6).
```

The last inequality charges a trip from zero to π and back. Each half integrates 2 sin(q/2) from 0 to π. This bounds an instantaneous lattice state. To exclude a later crossing numerically we also check the energy drift and the absence of further drives.

At h = 0.1 the bound exceeds 7.99. Each side of the [split trial](sources.csv) supplies 7.5. Opposite rates give an odd field and a fixed centre, so the same bound applies on each half. Equal signs give the same initial energy at every site yet make a wall pair. With a delay of 1.5, the maximum twist 3.11649 at h = 0.1 misses the ridge, while 3.14391 and 3.14894 at h = 0.05 and 0.025 cross. Wall counts for this sharp-edged drive are particularly sensitive to resolution.

## How light pays

The [optical trials](../../research/aether-fathom/examples/trials/optical.rs) run independent copies of the earlier two-mode contact from rest. One amplitude-2 beam supplies 4. A connected load pays W = 1/8. The unused energy remains in the other mechanical mode budget, reflected light, free light and dump. We divert W to the rotors. There is no second payment into flight. The ranging bench starts directly from the equivalent work.

For the uniform half drives, spread sixty payments over 1.5/h sites at distances 0.1 + h through 1.6 on either side of the origin. For the smooth transducer, wᵢ = W m f(xᵢ − x₀)² / Σ f², where R = 4 and m is the number of payments. For wᵢ > 0 set

```text
p′ᵢ = face √(pᵢ² + 2wᵢ/h).
```

The energy increment is wᵢ. Even a small positive wᵢ can reverse an existing rate. The source supplies the sign and any required impulse. The [additive controls](twins.csv) use p′ = p + A f instead. Charge each positive change in kinetic energy and book decreases separately. Both are driven experiments. No timing or direction survives as a field attached to a body.
