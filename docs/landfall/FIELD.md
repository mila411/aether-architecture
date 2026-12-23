# A place lasts for one overlap

[Design](PROTOCOL.md) · [Observatory](index.html) · [Law](../../research/aether-landfall/src/encounter.rs) · [Data guide](README.md)

## The subtraction

A [Vestige contact](../vestige/FIELD.md) has a phase, an angular velocity and two appointed neighbours. It can receive light while there is no working observer. Its persistence answers a question we would like to ask.

Here the entire state between encounters is a multiset of signed optical amplitudes. At a meeting four incoming values are consumed and four exits are resolved. A rotation exists only inside that encounter. There is no receiving object to put back. Only the signed light and any externally delivered work can survive. The work has no path back in. The more restrictive [active medium](../../research/aether-landfall/src/radiance.rs) drops even the zero exits.

The experiment contains **no metric**. A different meeting means that its four inputs have been drawn afresh after the old local motion ended. We can test recurrence of a relation among fronts. Absolute displacement and equality of coordinates have no observable in this model.

## What we borrowed

* Huygens lets disturbance spread through many secondary waves. He retains a space, contact between neighbours and matter able to carry simultaneous motions. We keep the question of how light might be reconstituted from parts. The spatial construction in his account would give us something to return to. [Huygens, *Treatise on Light*, chapter I, pp. 18–22](https://www.gutenberg.org/files/14725/14725-h/14725-h.htm)
* Leibniz describes sameness of place by the relation a successor bears to other things whose mutual situation has held still. He also asks what trace we imagine when nothing immovable remains. This is a demanding comparison here. Even the things against which one might make the measurement disperse. [Fifth paper to Clarke, article 47](https://monadica.org/t/3408-leibniz-to-caroline-princess-of-wales-fifth)
* An equal-impedance four-port junction is an established numerical device. Van Duyne and Smith connect such junctions in a fixed mesh. We use the local scattering algebra. We remove the mesh, its neighbours and its unit delays. [*Physical Modeling with the 2-D Digital Waveguide Mesh*, section 2.2](https://www.ece.uvic.ca/~bctill/papers/numacoust/VanDuyne_Smith_1993.pdf#page=3)

Disposable overlap, scalar signs as the two optical phases, the transient flywheel, its price and both opportunity laws below are construction choices. This is a new finite model. The preceding sources supply no prediction for its prices or probabilities. A wavefront here has no wavelength, propagation direction or spatial profile. Dispersion below means division and mixing of motion. It carries no claim about an optical dispersion relation.

## The only input to a meeting

Use dimensionless units. Four real incident amplitudes form a vector `x`. A common junction value `P` makes each outgoing pressure `P − xᵢ`. Equal impedances and zero net flow give `Σ(2xᵢ − P) = 0`, so

```text
yᵢ = (x₀ + x₁ + x₂ + x₃) / 2 − xᵢ
```

The map fixes the vector of ones and reverses every component perpendicular to it. Its square is the identity. It preserves both the signed sum and `Σxᵢ²`. Port permutations commute with the reflection. A single signed input against three dark inputs gives four equal energies, one with reversed sign. No code looks at the origin, destination, number of previous meetings, or even whether an input is a question.

An exit has the velocity of a short-lived rotational mode. Start each motion at zero displacement. One optical overlap lasts one unit of internal evolution. Speed `v = |yᵢ|` advances `v/g` half turns per unit overlap, with `g = √(17/16)`. Kinetic energy is `v²` in this convention. The standard material takes `W = g² = 17/16` when the first half turn completes. A lighter load, including zero, can be set at the same threshold.

* At `v < g` release the original velocity, with no stroke.
* Otherwise reaching the first crest takes `g/v` of the overlap. Extract `W` and continue at `u = √(v² − W)` with the original sign. The remaining fraction is `h = 1 − g/v`. The absolute excursion in turns is `(1 + h u/g)/2`.
* The laboratory scores one body if `h u ≥ g`. This requires speed about 2.197865 in the standard material. A short-lived body has made one complete rotation by this criterion. A client attached to the first load gets **only its signed stroke**, including the ones that fell short.
* In the [second experiment](BODY.md) reaching a whole turn can pay an additional price `F`. On the remaining fraction `h − g/u` use `√(u² − F)`. Only the second load supplies the completion report. At zero price it supplies nothing.

Both loads detach after one use in the overlap. They act on each eligible mode independently. The overlap ends and every remaining velocity returns to light. Each mode obeys `yᵢ² = outgoingᵢ² + first work + second work`. The apparatus supplies a common overlap duration, zero starting angle, sign convention and thresholds. No work rate or persistent rotor was derived from a continuum theory. In particular a signed notification is an assumed use of extracted energy. It is no model of cognition.

## Three ways for light to meet

1. **Optical bench.** The [folded experiment](CROSSING.md) appoints groups and empty arms. The laboratory catches selected departures and records the diverted energy. It can aim meetings quite precisely. All input and output accounting is external.
2. **Fixed capacity.** [Pool](../../research/aether-landfall/src/pool.rs) holds an unordered collection, including zero amplitudes. Draw four distinct entries uniformly, without replacement within a meeting. Return all four exits, then canonicalize. A rank names one entry for one collision only. Every ordering of an equal multiset has the same continuation under the same opportunity draws.
3. **Moving light only.** [Radiance](../../research/aether-landfall/src/radiance.rs) removes all zeroes. The relative weight of a quartet is the product of its four squared amplitudes. If fewer than four fronts are moving the medium must wait for more light. Adding a zero never helps it. This rule can be read as competition among all quartets in a perfectly mixed gas. It has a global choice of encounter. Spatial locality and the times between events are left open.

For the active law let `Z(i,k)` be the sum of products of `k` energies selected from the suffix starting at `i`. Use `Z(i,0) = 1` and zero weight for insufficient entries. The recurrence is `Z(i,k) = Z(i+1,k) + xᵢ² Z(i+1,k−1)`. The second term divided by the total is the conditional probability of including entry `i`. A common energy scale cancels. Sampling costs linear storage in the number of moving fronts. Only the four selected values enter the encounter. Suffix tables die before the next one.

## Where a hidden place could still enter

Unselected fronts remain in flight. A sign can endure perfectly until contact. Every experiment assumes the material can separate individual incident fronts. Sorting for a deterministic draw uses the entire multiset. Prepared convergence uses a supplied opportunity graph. The [initial expansion](../../research/aether-landfall/src/optics.rs) gives a single ray three empty inputs even when the later active gas cannot do so. The laboratory chooses when to admit a fresh flash. These are substantial remaining assumptions.

An opportunity count is the order of a calculation. A later reader has no count. SplitMix64 supplies reproducible external choices. The exact probability calculations use ideal draws. The implementation uses binary64 with rejection for uniform indices and 52-bit midpoints for weighted choices. Tiny positive probabilities can be below sampler resolution. An unrepresentable product gives an error, separate from a lack of moving fronts. Zeros and equalities in the measurements are exact machine comparisons unless a tolerance is explicit.
