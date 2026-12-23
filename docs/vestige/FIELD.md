# An interval with no witness

[Research note](../notes/ETHER_VESTIGE.md) · [Experiment and records](README.md) · [The service](PROCESS.md) · [The load](LOAD.md)

## What persists

In chapter I of [Huygens, *Treatise on Light*, p. 19](https://www.gutenberg.org/files/14725/14725-h/14725-h.htm), a point reached by light becomes a centre of secondary waves. We take seriously the possibility that the place which returns a wave can itself be made of disturbed medium. The rotor, the following contact law, the definition of a body and all the connections are inventions of this series. The [previous construction](../knock/FIELD.md) gives the background.

A contact in [the field](../../research/aether-vestige/src/field.rs) retains exactly a phase `q ∈ [−π,π)` and a rate `p`. Two real incident amplitudes `a,b` occupy the arriving bonds. The signs distinguish two phases of light. These are the complete dynamical data of the primary experiment. The stored angle cannot say how many turns have gone by. A cold place has zero phase and rate. The **place**, its pair of channels and the law survive a rotation.

We keep the [contact in Knock](../../research/aether-knock/src/medium.rs). In dimensionless units write

    E = p² + k sin²(q/2)          L = (a² + b²)/2
    u = (a + b)/2                w = (a − b)/2
    θ = acos(1 − η(1 − cos q)) + 2 atan(χab)
    U = u cos θ − p sin θ        P = u sin θ + p cos θ
    a′ = U + w                   b′ = U − w.

The rate becomes P. Orthogonality preserves `u² + p²`, the odd amplitude w passes through, and q stays fixed during scattering. A single ray passes a cold site freely. The square of the sum in U includes interference, so there is no additive accounting of which source owns each outgoing joule.

Coast for one flight divided into n equal parts of length h. In each part solve

    d = h (p + p′)/2
    p′ − p = −(h k / 4) sin(q + d/2) sinc(d/2)
    q′ = q + d.

Multiplication by `p + p′` gives the negative of the potential change. Take `sinc(0) = 1`. Unless specified, `k = 1`, `η = 1/8`, `χ = 1/4`, `nh = 1` and `n = 4`. The primary sites update synchronously. Both rays leaving a meeting become inputs to the next one. The contact has no access to the slot number.

### A passage, a payment and a completed turn

Crossing a potential maximum changes the representative of q by a signed turn when the phase is wrapped. A crossing can operate a load. Take `W = λ max(E − k, 0)` at the end of that flight only, reduce `p²` by W, preserve the sign of p and send W down the port selected by the crossing direction. The potential is bounded by k. Hence `0 ≤ W ≤ p²` for `0 ≤ λ ≤ 1`. The work leaves every site under the same rule, including during the original rotation. There is no stored balance. A whole flight of absolute displacement at least 2π is unresolved and rejected.

The laboratory calls a consecutive run of **post-payment** energies above k an episode. The first sample at or below k ends it. Sum signed angular displacements of the flights in that episode. A magnitude of at least 2π completes a turn. Counterrotation cancels travel. The laboratory retains failed attempts. No contact has this sum or receives the verdict. The definition is operational. A sample above the barrier proves neither a turn nor a durable observer.

The release, the existence of a complete turn and the story one tells about it can disagree. The [load experiment](LOAD.md) measures this separation directly.

## What the experimenter sees

One contact A at position 0 on a 24-site ring starts at `(π/2, −2)` with no incident light. B is opposite at position 12. All 49 layers start this way in the principal comparison. Supply is `49 × 4.5 = 220.5`. Each layer costs energy even if it never contributes to A. Slot 0 includes the first departure. [Individual fields](paths.csv) and [all episodes](episodes.csv) give the following sequence.

| Event | No withdrawal | Draw 1/64 |
|---|---:|---:|
| A completes its initial turn | 4 | 4 |
| A first falls to or below the barrier | 10 | 9 |
| B enters its first episode, completes a turn, falls below | 15, 22, 27 | 15, 22, 27 |
| A receives its first returning light | 24 | 24 |
| A begins a failed episode before renewal | 26, 29 | 30 |
| A begins a new successful episode | 37 | 38 |
| A completes its second turn | 43 | 43 |
| A pays in that episode | none | 39, 44 |

At draw 1/64 **every** site is below or at the barrier at 9, 27 and 35. The receiver still has energy 0.612671222 just after 23. Its next light leaves it below the barrier. Another passage pays at 80 in an episode reaching only 0.3253 of a turn. With draw 1/16 the uniform initial state loses the renewal entirely through 111. These are different materials once extraction is coupled.

## Change the cause while keeping the observations

In the ring each direction increments or decrements position modulo 24. In the advancing stack both directions also advance one layer modulo 49. In the reciprocal stack the positive channel advances a layer, the other retreats. These are fixed lossless permutations. The advancing stack receives a nonreciprocal transport law by construction.

**Equality argument.** Project each contact to its position, forgetting the layer. At fixed position all layers start alike. Every contact takes its two ordered inputs from the same two projected positions, then applies the same deterministic operation. The equalities propagate by induction, including darkness, phase, outgoing light and work. For these preparations the argument lasts as long as the update is defined. It applies even to a hypothetical passive witness with the entire local trace. Its power comes from the symmetry of the initial conditions and bonds. A missing observer alone would give no such theorem. The argument is a physical instance of the lifting idea in [Boldi and Vigna, *An Effective Characterization of Computability in Anonymous Networks*, Lemma 1](https://vigna.di.unimi.it/ftp/papers/Effective.pdf#page=8).

[The measurements](routes.csv) compare 112 samples including 88 nonempty pairs in each case. The [binary64 record](local.csv) preserves the local values. The measured field agrees with a run that drops all measurements, a run that only collects one paid port and a run in reverse iteration order. The [separate audit](../../tools/check_vestige.rs) rebuilds the short trajectory with unwrapped angles, trigonometric rotation, a Newton solve and rays pulled from their sources. It has access to more information than any inhabitant.

**Causation.** In the advancing stack a departure must travel a positive multiple of 49 hops to return. Every closed horizontal walk is even. The minimum is 98. Storage in a contact can add delay. Until then, changes to A's own outward light cannot influence its incoming light. A ring has two-hop walks, but the first ray passes cold contacts, so the first measured effect is at 24. Use [interventions](cuts.csv) on fresh copies of the entire world. In the following table each cell gives the **first changed input** through 111 and the **new completed turn** through 47. A dash means absence within that interval. All draws are 1/64.

| One external intervention | Ring | Advancing | Reciprocal |
|---|---:|---:|---:|
| Catch just A's first outgoing pair | 24 / — | 98 / 43 | 24 / — |
| Catch all of A's departures | 24 / — | 98 / 43 | 24 / 29 |
| Catch the first ten at layer 25, position 0 | — / 43 | 24 / — | 24 / — |
| Clear only A's motion after 23 | 26 / — | — / — | 26 / — |
| Clear B on layer 0 after 22 | 35 / — | — / 43 | — / 43 |
| Clear B on layer 37 after 22 | — / 43 | 35 / — | 35 / — |

The opposite motion matters even with the departing wave still in flight. At a distance of 12, the first possible difference from an erasure **after** 22 arrives at 35. Of the 49 [individual opposite erasures](tied.csv), seven affect the advancing input by 47, at layers 25, 27, 29, 31, 33, 35 and 37. Only 37 prevents the completed turn. In the reciprocal case either 12 or 37 suffices to prevent it. Direct transmission, re-emission and local motion can be jointly necessary. None carries a sender tag.

Changing the free integration to [eleven different resolutions](routes_mesh.csv) preserves 24 and 98, the turn at 4 and the renewal at 43. The first two late payments move to 38 and 43 at one and two substeps. Changing n refines the coasting calculation while leaving the global encounter interval fixed.

## One connected world

[Design](SPLICE.md) · [All 2,401 source and recipient combinations](splice.csv) · [Interactive experiment](index.html#crossed)

Exchange the two pairs of incoming destinations at position 0 in layers 0 and 24 of the advancing stack. Every contact can still be reached from every other contact. The directed search from each of the 49 initial sites visits all 1,176 places. Reversing the search reaches all 1,176 from each of the same sites. The equality argument still holds. All 49 pay −36 and −62 in the two late meetings. All 49 have completed the same amount of travel.

| Sites at position zero | Shortest nonempty walk | Catch their own first light | Collect every outgoing ray at their own site |
|---|---:|---|---|
| Layer 0 | 24 | Input changes at 24, no new turn by 47 | Same loss |
| Even layers 2 through 22 | 24 | No input change through 47 | First change at 26 through 46 respectively, turn at 43, two acceptances |
| Remaining 37 | 74 | No change through 47 | No change through 47 |

The last column is a follow-up prompted by the eleven short paths with no effect from the first pair. Each erasure takes place in its own copy. Collecting every departure also catches transmitted light. A change under this intervention need not have originated in the site's original rotation.

For recipient y, undo the exchange of 0 and 24 to get z. The two straight paths of length 24 originate in layer `z − 24` modulo 49. Removing that first pair **alone** prevents the new turn. Removing the opposite motion in layer `z − 12` after 22 also prevents it. Each of these two tests has exactly one such layer per recipient. For layer 2 these are 27 and 39. For layer 48 they are 24 and 36. Only layer 0 needs its own first departure. A different removal can retime a turn or change a receipt without preventing rotation. The finding concerns necessity under these cuts, with the other starts held fixed.

## How much equality was supplied?

The coincidences are deliberately prepared. Their frequency in an uncontrolled medium is unknown.

* With [sparse mechanical starts](sparks.csv) on successive even upstream distances, 24 starts including A reproduce all inputs through 47. With 23 the first difference is at 46 and both late payments survive at draw 1/64.
* In a [second preparation](OTHER.md) only A begins moving, with `(q,p) = (0,2)`. Twenty-three other places receive `(2,2)` on cold contacts and 25 stay dark. These rays turn u fully into p at first contact. A itself has a dark first departure. Supply is 96, draw 1/16. The [two runs](elsewhere.csv) agree at A through 48. Its original episode ends at 12, light arrives at 25, payments occur at 38 and 47, and the turn finishes at 43. The first input difference is at 49. Collecting A's first ten departures prevents the renewal in the ring, collecting layer 25's prevents it in the advancing case. With all 48 other places lit the agreement extends through 111.
* A [locally asymmetric intervention](PROCESS.md) can expose the wiring. The equality argument requires corresponding sites to continue applying the same law.

The remaining assumptions include sites that survive, oriented paired channels, fixed bonds, a common flight interval and a prepared symmetry. Erasing the recorder has exposed the persistence of the place where it used to be.
