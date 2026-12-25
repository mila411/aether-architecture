# Three ways to get a light back

[Change the material](index.html#return) · [Law](FIELD.md) · [Accuracy](ACCURACY.md)

The straight continuum gives a partial recovery out of exact darkness. A laboratory can manufacture a full one. A change of material can also produce a full one. We asked what each costs.

## A finite set of directions knows the date

Approximate the uniform direction measure by N midpoint cosines cⱼ = −1+(2j+1)/N. At t = NT the displacement cⱼt is congruent to zero modulo L for odd N and to T for even N. The optical field has the full original shape, possibly translated. At 2NT every carrier has its original axial position. The straight continuum is completely dark at both dates.

Changing N moves this event linearly. At fixed t the error for a Lipschitz launch is at most Lip(u)t/(2N), by integrating the distance from the midpoint in every bin. That estimate gives no convergence guarantee along the sequence t = NT. These two experiments take different limits. [Check the comb](finite.csv). For related numerical recurrence in velocity discretizations see [Eliasson, §II.A](https://arxiv.org/abs/1007.4700).

## A distribution with no blackout

A cold Fourier harmonic with wavenumber k has multiplier ⟨exp(−ikct)⟩. Put z = kt. A uniform density gives sin(z)/z. The corners of the speed distribution matter. Use the **same** maximum speed and give axial directions the density 3(1−|c|)²/2 instead. Its integral is one. Integration of the cosine gives

```text
G(z) = 6(z−sin z)/z³,     G(0) = 1.
```

This is positive and strictly decreasing for z > 0. The sign of −G′ is the sign of z(2+cos z)−3 sin z. It is positive beyond π. Until π its derivative is 2(1−cos z)−z sin z > 0 since 2 tan(z/2) > z. Orthogonality of the harmonics makes integrated optical energy strictly decreasing for any nonconstant finite-energy preparation. Individual points may still brighten. The directional field continues to transport the entire excitation reversibly. There is no second optical rise in the integral.

Even a bias that adds εc to the uniform weight relative to dc/2 fills the old zeros. The new quadrature is ε times the derivative of sin(z)/z. At any nonzero zero of the original multiplier this derivative is nonzero. The [harmonic control](weight.csv) uses ε = ½. The [A/B comparison](bridge.csv) integrates the centrally weighted profile directly over its affine pieces.

## Bend the flight

Return to isotropic directions. Let the unit translation vector turn in the x–y plane at constant angular rate Ω. This imposes a new material period and axis. The transverse excitation rides along without work by the steering law. We do not derive a force that maintains that law. In particular this is a different world from [the loaded circle](CONTACT.md).

For initial direction (a,b,d) and θ = Ωt,

```text
cₓ(t) = a cos θ − b sin θ
Δx    = a sin θ / Ω + b (cos θ−1) / Ω
D     = 2 |sin(θ/2)| / |Ω|
```

Isotropy makes Δx uniform on [−D,D]. The light is the straight solution evaluated at width parameter D. The axial flux also includes the projection of the current direction onto the displacement axis. [Rust](../../research/aether-undertow/src/curve.rs) computes both this reduction and an independent integral over the original sphere.

Take Ω = 2/T. At a half-turn D = T and every balanced launch is dark. At that instant the current and displacement axes are perpendicular. Even the signed flux, the energy flux and the first optical time derivative vanish. The second derivative carries −u(x+T)/T². At one full turn D = 0, every direction and axial position returns, and all the internal variance becomes light again. The code never flips the velocities or reloads a launch. [All six returns](curves.csv)

The return date 2π/Ω survives arbitrarily fine angular resolution. The common period has now entered the **material**. Zero axial displacement at this date suffices under plane symmetry. We make no claim about the return of labelled particles in three dimensions. If |Ω| > 2/T, D never reaches T. An initial fundamental mode then prevents global extinction.

## What if the rates disagree?

Give a single fundamental cosine a continuum of rates from Ω to Ω(1+w), Ω = 2/T. Average signed amplitude before computing energy. Any w > 0 destroys both perfect events. At almost every rate and every fixed positive time the fundamental multiplier lies strictly between zero and one. The exceptional resonant rates have measure zero.

| Relative width | Optical fraction at the nominal half-turn | At the nominal full turn |
| --- | ---: | ---: |
| 0 | 0 | 1 |
| 0.01 | 0.0000254119 | 0.998934519 |

The [rate experiment](spread.csv) integrates this one harmonic, not a polygon. A seemingly excellent return can be measurably incomplete. No source or sink has changed. The [direct sphere calculation](sphere.csv) also records where the first numerical test missed its tolerance.
