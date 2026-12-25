# Even the moving directions agree

[Compare the histories](index.html#exchange) · [Local rule](../../research/aether-undertow/src/exchange.rs) · [Tests](../../research/aether-undertow/tests/exchange.rs) · [645 measurements](exchange.csv)

[Free flight](FIELD.md) left the answer in the ordering of the directions. Give an observer all of those directions. Can another part of the same medium still keep a secret?

## A second material

For every speed magnitude c in [0,1] write the two moving fields as a+b and a−b. Allow the imbalance b to exchange motion with a stationary signed coordinate g at the same position. Each speed pair has its own g. There is no other space into which g can discharge. This is our constitutive experiment. It keeps the directions as coordinates but removes independent transport of their contents.

```text
∂ₜ a = −c ∂ₓ b
∂ₜ b = −c ∂ₓ a − κ c g
∂ₜ g = κ c b
∂ₜ [(a²+b²+g²)/2] + ∂ₓ (c a b) = 0
∂ₜ (κ a + ∂ₓ g) = 0
```

The second identity is a warning. The medium can retain a **stationary imprint**. It costs a local degree of freedom at each speed and a particular law of exchange. We did not derive that law from a nineteenth-century model. There is no dissipation, collision between different magnitudes of speed, clocked switch or change of law at darkness.

Take a circle of length 2π and one exact invariant subspace,

```text
a = A(c,t) cos x        b = B(c,t) sin x       g = G(c,t) sin x
d(A,B,G)/dt = c (κ,0,1) × (A,B,G).
```

Write the rotation as R(t) for each c. Its axis is fixed, its angle is cωt and ω = √(1+κ²). The signed light is L(t) cos x with L = ∫₀¹ A dc. The signed flux amplitude ∫₀¹ cB dc is −L′. Integrated energy in units of π/2 is ∫₀¹ (A²+B²+G²) dc. The energy shares are L², the angular variance of A, the mean square of B and the mean square of G. In the table, `local` is the last of these. The time variable in the equations is continuous.

## A boundary between two crossings and none

Start every c with (1,0,0). Put z = ωt, ℓ = 1/ω², d = 1−ℓ, S(z) = sin(z)/z with S(0) = 1. Rotation gives

```text
A = d + ℓ cos(cz)      B = √ℓ sin(cz)      G = √(dℓ) [1−cos(cz)]
L = d + ℓ S(z).
```

Let z₀ be the first positive minimum of S. It solves z cos z = sin z between π and 3π/2. The derivative numerator decreases from zero to −π on (0,π), then increases through zero. Subsequent negative lobes have smaller magnitude by the 1/z envelope beyond 2π. Thus q = −S(z₀) ≈ 0.2172336282 controls the whole cold history.

| κ | Light at the first trough | Consequence |
| ---: | ---: | --- |
| 0 | −0.217234 | Free transport |
| 0.25 | −0.145632 | Two zero crossings in the first negative lobe of S |
| √q ≈ 0.466083285 | 0 | One double zero |
| 0.5 | +0.026213 | Never dark |

At the critical coupling the only dark frame is at τ = z₀/ω ≈ 4.0727619262. The flux and first derivative vanish with the light. S″(z₀) = q gives L″(τ) = q. The light returns even with no flow of signed light at the cut. This claim concerns a cold sinusoidal preparation. The coupling required for a double zero is tuned to its wavenumber.

## How to prepare the other past

Keep exactly the same critical material. Let H flip only the last component. Prepare the second world with the following **initial** vector at each c,

```text
v₀ = R(τ)ᵀ H R(τ) (1,0,0).
```

This expression describes one launch. The code constructs it directly as a reflection using the third row of R(τ). It advances each history forward with the same generator. No operation occurs at τ. This deliberately correlated preparation requires advance knowledge of the material. Its stationary motion starts with about 55.48% of the excitation, whereas the cold preparation starts entirely as light. Both initial vectors have unit norm at every c. The two initial optical amplitudes are positive and different.

At τ the vectors are (A,B,G) and (A,B,−G) by orthogonality. The observer can measure **both moving fields at every position and speed**, their energy flux, the local energy densities including the stationary part, the signed light and its first derivative. All agree. The sign of g would distinguish the worlds. The time derivative of the imbalance would too. Complete states have never coincided.

### Could the two pasts both start with empty local motion?

At equal age, no. For each c the 2 by 2 block of the rotation carrying initial (A,B) into the current moving pair has determinant R₃₃ by orthogonality and determinant one. This cofactor is

```text
[1+κ² cos(cωt)]/(1+κ²) ≥ (1−q)/(1+q) > 0
```

at the critical coupling. Given a common initial G, even a nonzero one, equality of the moving pair would force equality of both initial moving components. Occupying g differently is necessary for this stronger example. [The weaker optical coincidence](FIELD.md) needs no such preparation.

## Which way is the energy going?

Write I(t) = ∫₀¹ G² dc. Its instantaneous derivative in either world is 2κ∫₀¹ cGB dc. B is identical at the cut. G changes sign. For the cold launch use S′(z₀) = 0 to obtain

```text
I′(τ) = (κ²/ω³) S′(2z₀) = q(q²−1)/[2z₀(1+q)^(3/2)].
```

| At the dark frame | Cold | Prepared |
| --- | ---: | ---: |
| Stationary energy fraction I | 0.28708184 | 0.28708184 |
| Rate of change of I | **−0.01715008** | **+0.01715008** |
| Rate of change of optical energy | 0 | 0 |
| Mean signed G | +0.46608328 | −0.46608328 |
| Second derivative of L | +0.21723363 | +0.02071974 |

One stationary component is already returning energy to the imbalance of the streams. The other is still taking energy from it. Neither is yet changing optical energy at a nonzero rate. A single measurement of the signed stationary component at x = π/2 would settle the matter. An optical reader with access to the curvature of the movie would also know.

## A quantitative answer from the hidden motion

The energy fraction in the stationary coordinate at τ is

```text
I = ∫ G² dc = dℓ [3/2−2 S(z₀)+S(2z₀)/2] = q(3+q)/[2(1+q)].
```

Here S(2z₀) = cos² z₀ = q². The entry of R(τ) taking G to A equals the entry taking A to G. In the cold history that entry is precisely G(c,τ). A second interval of length τ converts the difference 2G in the two states into a difference **2G²** in moving amplitude for each c. The terms add with the same sign across a continuum of rates.

| Signed optical amplitude | Cold | Prepared |
| --- | ---: | ---: |
| Initial | 1 | 1−2I ≈ +0.425836 |
| τ | 0 | 0 |
| 2τ | q ≈ +0.217234 | −2q/(1+q) ≈ −0.356930 |
| Limit as time increases | +d ≈ +0.178465 | −d ≈ −0.178465 |

The difference at 2τ is twice **0.2870818377**, the stationary share at the dark frame. The amplitudes have different magnitudes. Even a reader that discards sign can then separate them. The limiting optical energies agree again.

The invariant component of A is κ(κA+G)/ω². In the prepared launch its average is d−2dℓ[1−S(z₀)] = −d. All remaining terms are integrals of smooth coefficients against sin(cωt) or cos(cωt) and tend to zero by integration by parts. This is convergence of a projection. Individual directions continue to move.

## A check without rotations

The [independent verifier](../../tools/check_undertow.rs) checks both light and flux at every measured age with a scalar formula. With y = z−z₀, write

```text
J(z₀,y) = 1−S(z₀)−S(y) + [S(z₀+y)+S(z₀−y)]/2
L_prepared = d + ℓ S(z) − 2dℓ J(z₀,y).
```

This follows by transporting the difference in g from the cut and integrating a product of two cosines. Differentiate it for the flux. The verifier also integrates products of cosines for the energies and the rate of stationary exchange. The solver advances all three coordinates and uses four Gaussian nodes per panel on 64 panels. The largest difference from 32 panels over the eight compared integrals is below 2.1 × 10⁻¹¹. Stream and density gaps are maxima over sampled c and the whole spatial sinusoid. The identities at τ hold for the continuum by construction. The tests also integrate the original three differential equations with fourth-order Runge–Kutta.

For an elapsed interval u relative to τ the amplitude difference has a useful positive form,

```text
L_cold − L_prepared = 8dℓ ∫₀¹ sin²(c z₀/2) sin²(cωu/2) dc.
```

The integral is positive for every u ≠ 0. This one frame is their only optical meeting. Near it the difference is d(1/3+q)u² + O(u⁴), since ∫₀¹ c² cos(cz₀) dc = −q. The second derivative of the prepared amplitude is q(1/3−q)/(1+q). Both amplitudes first return with the same sign. Only later do their signs disagree. The factor 2I above measures a difference of signed amplitudes in the chosen units. It does not measure an amount of work.

The variable `ratio` in the table is time divided by each material’s cold trough date. The two critical histories share the same date. `standing` is a conserved projection contained in the three coordinates. Adding it to total energy would count part of the same excitation twice.
