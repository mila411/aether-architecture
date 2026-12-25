# The dark frame we assumed we would get

[Guide](README.md) · [Change the rate](index.html#limit) · [Continuous solutions](../../research/aether-riffle/src/continuous.rs) · [Previous field](../undertow/FIELD.md)

## Two debts to Maxwell

In [*Ether* (1878), p. 572](https://ether-wind.narod.ru/Maxwell_Britannica_Ether_1878/Maxwell_Britannica_Ether_1878.pdf#page=6) Maxwell discusses the difficulty of maintaining regular vibrations against agitation. He also considers a vector property carried by motions in many directions. The previous experiment followed that second suggestion. We now allow the directions to exchange their contents.

In [*Illustrations of the Dynamical Theory of Gases*, p. 380 of the collected papers](https://strangebeautiful.com/other-texts/maxwell-scientific-papers-vol-1.pdf#page=418) Maxwell obtains an angular probability law for impact under particular assumptions on encounters. That is a precedent for specifying a distribution over outcomes. It does not supply the probabilities of our lattice. The finite uniform redraw is closer in spirit to the use of sampling in [Seekins and Wagner, *Integer lattice gas with a sampling collision operator for the fluctuating diffusion equation*](https://arxiv.org/abs/2105.13104). The components, budgets, contacts and measurements here are our hypotheses. No part of this experiment establishes a physical luminiferous medium.

## Begin with the actual Undertow record

In [Undertow](../undertow/README.md) a signed value f travels with axial cosine c, uniform on [−1,1]. Its light is the angular mean and its total excitation density is the angular mean of f²/2. Each balanced cold preparation u has f(x,c,t) = u(x−ct) on a circle of length L. At T = L/2, integration over c covers the entire initial circle once at every position. The light vanishes everywhere. The ordered dependence on c survives.

At this cut replace the joint distribution of value and direction locally by a mixture. Keep a fraction r intact. In the rest, draw a new independent direction from the same uniform measure and keep the entire local distribution of f. At every point this conserves that distribution, including all odd and even moments. The joint distribution of the redrawn part is now the same at every position. It stays so during free travel.

Write U₀, F₀ and E₀ for the light, signed flux and total density after a further flight with the original angular order. Write e for the original total excitation divided by L. After the intervention the exact corresponding quantities are

```text
U = r U₀             F = r F₀
E = r E₀ + (1−r)e    K = U²/2    H = E−K.
```

Multiplying the signed value of every carrier by r instead would lose excitation. [Bridge](bridge.csv) restarts all six old shapes with the actual [sheet solver](../../research/aether-undertow/src/sheet.rs). At x = 7 and a further half unit of flight, ordered A gives 0.181818… and B gives 0.238636… . At r = 0 both give **zero forever**. The original local excitation of 41/30 is still present. The earlier repeated-column intervention preserved one angular ordering through the whole ring. Here the redrawn fraction has no angular ordering.

A different part of Undertow explicitly retained stationary coordinates [g](../undertow/EXCHANGE.md). We leave that experiment intact. The current control removes those coordinates altogether. The two measurements should not be combined as if they evolved the same state space.

## What allowed the dark frame to form?

Impose the same redistribution at **every** encounter, before each flight of duration h. Track a single cosine on a circle of length 2π. The free signed amplitude after time s is S(s) = sin(s)/s, with S(0) = 1. Start either cold at free age a = 0 or with an inherited dark distribution of free age a = π.

Condition on the last reorientation. All r-retained flights since then preserve one direction. A reset draws an independent direction at the last local position. The real signed amplitude follows

```text
u₀ = S(a)
uₙ = rⁿ S(a+nh) + (1−r) sum over j=1…n of r^(j−1) S(jh) uₙ₋ⱼ.
```

For r = 0 the inherited dark light remains zero. The cold launch gives S(h)^n. At the old dark time π, one flight yields zero, two give 0.405285, four give 0.657023, and 128 give 0.987231. At fixed total time, as h decreases to zero this amplitude tends to one by the expansion of sinc at zero. Repeatedly losing the direction arrests the spread on this time scale. It also removes the first total blackout whose sequel we meant to study.

[Encounters](encounters.csv) compares the angular integral with an independent midpoint grid carrying both sine and cosine coefficients. Across the tabulated starts, rates and counts the largest absolute error at eight angles is 0.005249, at 512 angles about 0.000001272. The retained tiny values of sin(π) in floating arithmetic are rounding effects. The inherited zero in the analytic recurrence is set by the integral.

## No scheduled scatterings

For a second continuum put populations P₊ and P₋ at velocities +1 and −1. Each is a distribution over the signed transverse value f. Let either direction trade places with the other at rate γ/2. For every value the local evolution is

```text
∂ₜ P₊ + ∂ₓ P₊ = γ (P₋ − P₊)/2
∂ₜ P₋ − ∂ₓ P₋ = γ (P₊ − P₋)/2.
```

Use these equations on the first moment and, separately, on the second moment divided by two. The summed light U and signed current J satisfy ∂ₜU = −∂ₓJ and ∂ₜJ = −∂ₓU − γJ. The excitation density E and its current G obey the same pair. Integrating the E equation around the circle gives exact conservation. No external sink carries away the damped current.

For a cold cosine in each direction let

```text
U = C cos x                 J = D sin x
E = (1 + B cos 2x) / 4     G = F sin 2x / 4.
```

The pairs (C,D) and (B,F) evolve by the matrix with rows (0,−k) and (k,−γ), with k = 1 and 2 respectively. Each starts at (1,0). The spatially integrated optical fraction is C². The coefficient B plotted in the room is the modulation of the total density. It can be negative while E stays nonnegative.

For 0 ≤ γ < 2 set a = γ/2 and ω = √(1−a²). Then

```text
C = exp(−at) [cos(ωt) + a sin(ωt)/ω]
D = exp(−at) sin(ωt)/ω
first zero     (π − atan2(ω,a))/ω
first reversal peak   t = π/ω,   C² = exp(−γπ/ω).
```

At the zero the current is exp(−at), strictly positive. The future light still has a cause in this present. As γ approaches 2 from below, that cause becomes very small. At criticality C = exp(−t)(1+t). At stronger mixing replace the trigonometric terms with their hyperbolic counterparts. Both expressions are positive at every finite time. The [trough table](trough.csv) uses the analytic condition to identify missing crossings. For instance at γ = 1.99 the first zero lies beyond 30 and the next reversed share is about 6.53 × 10⁻²⁸. A plot ending at 2π would miss it.

For a separate preparation take free age π/2, so the two populations hold opposite values ±sin x. Retain only a fraction r of their association with direction. Now (C,D) starts at (0,r) and (B,F) at (−1,0). At r = 0 **the first moment stays identically zero even as the second evolves**. [Continuous samples](continuous.csv) and [tests](../../research/aether-riffle/tests/continuous.rs) check both moments.

## Limits of comparison

The deterministic equations evolve distributions. A finite packet draw has a variance even when its mean is zero. Its observed optical energy involves the square of a realized sum. In the continuum the observable squares an angular mean. Confusing those two operations manufactures a contradiction. The [population refinement](READING.md) quantifies one way to shrink fluctuations. We have not derived either continuum law as a hydrodynamic limit of the flight lattice. The value 2 is specific to the unit harmonic and the two-stream normalization.
