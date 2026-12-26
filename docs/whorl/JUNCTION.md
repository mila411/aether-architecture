# How light turns the contact

[Whorl](README.md) · [Watch the two mounts](index.html#race) · [Contact law](../../research/aether-whorl/src/contact.rs) · [Initial fields](../../research/aether-whorl/src/light.rs)

## What came from the literature

Poynting moved from torsion in a rotating shaft to the question of angular momentum carried by light in [1909](https://doi.org/10.1098/rspa.1909.0060). Beth described a [torsion experiment in 1936](https://journals.aps.org/pr/abstract/10.1103/PhysRev.50.115) in which a plate changes the polarization of a beam. They suggest a useful demand on this imagined world. If a device can change the transverse motion of light, the light should be able to turn the device.

The two sliding terminations, their material law, the optical preparation and the definition of a job below are our hypotheses. We have no plate, photons or quantum spin in the solver. The field is a transverse velocity on a mechanical line. Its instantaneous direction, taken modulo π, is the polarization axis in this model. Reversing the sign of a field keeps that axis. A turning field here need not be monochromatic. No natural aether is inferred from the calculation.

## One contact, two accounts

Keep [Crease's](../crease/ROAD.md) guide units. The transverse displacement satisfies the wave equation with unit speed and impedance. Along a guide towards a termination the incoming and outgoing displacement profiles are F and G. Their time derivatives f and g have powers |f|² and |g|². At the end, the displacement x and force from the guide obey

```text
x = F + G            x′ = f + g             force = f − g
force · x′ = |f|² − |g|² .
```

Two such guides have the same incoming f. We charge **2|f|²**. There is no free copy. Each guide has its own transverse plane with a common choice of handedness. A rotor of inertia I carries two massless slides. Define J(x,y) = (−y,x), n = (cos θ, sin θ), n_B = n and n_C = Jn. On guide i the end is at xᵢ = qᵢ nᵢ. Each real coordinate qᵢ may cross zero. The slides are on separate guides, so crossing the pivot requires no collision rule.

Write ω = θ′ and z = R(−θ)f, the incident velocity in the rotating basis. The components along the two positive tangents are z_C and −z_B. Resistance along each rail equals the signed slide velocity. Force balance on a massless slide gives 2zᵢ − qᵢ′ = qᵢ′. The radial part of g vanishes. The tangential part must supply the rest of the end velocity.

```text
q′ = z                         W_B′ = z_B²          W_C′ = z_C²
g_B = q_B ω − z_C              g_C = q_C ω + z_B
Iω′ = 2(q_B z_C − q_C z_B) − (|q|² + l²)ω
θ′ = ω                         K = Iω²/2 .
```

Here g_B and g_C are **signed scalars on the two local tangents**. Optional radius l attaches a third guide with no incoming wave. Its end speed is lω. It takes power l²ω² and moment l²ω from the mount. It is attached from birth. Most experiments use l = 0. There is no restoring spring, bearing drag, hard stop, sliding mass or hidden motor.

The driving torque is twice q × q′, four times the signed area swept by the radius per unit time. It changes sign under reflection. Even a very bright, fixed linear field cannot initiate rotation from q = 0 and ω = 0 in this symmetric law. Then q stays parallel to z. This is one limit of the demand that every passage should turn its receiver. A single circular sweep of the incoming vector at speed amplitude 0.45 for eight units, starting at rest, gives a measured final spin of 0.3929. Reversing the sweep changes the sign. The ordinary sweep needs no inversion of the contact law.

Each matched radial resistance can pass its entire absorbed power to a shaft turning against a constant load. We define the unit of travel so a whole turn takes one unit of work. This ideal transduction and the two named sites are supplied. There is no counter, time window, clock, program branch on completion or named job inside the force law. All travel is cumulative from birth.

## What the outgoing wave pays for

The power identity at the mount is

```text
2|f|² = W_B′ + W_C′ + g_B² + g_C² + l²ω² + K′ .
```

The term involving q × z cancels between the kinetic and outgoing powers. The rotor can redistribute the radial work. Its kinetic energy cannot directly add to the sum of the two radial rates. It *can* pay the [two loads on the departing light](DARK.md).

For angular momentum take x × (f − g) at each slide. Expanding F and G gives

```text
x × (f − g) = F × f − G × g − (F × G)′ .
```

The last term matters during overlap. The [ledger](../../research/aether-whorl/src/contact.rs) integrates the two travelling fluxes and retains the cross term evaluated at the cut. Both incoming displacements are the same F, starting from zero. The sum of cross terms at a cut is F × R(θ)q. The witness contributes l²(θ − θ_birth) to the impulse given away. The pinned trial transfers the applied torque to its support at zero speed. In the free trial the remaining angular impulse must equal Iω. The angular budget ends at the rotor and its guides. No claim is made about support torques on a remote mixer.

## Return the slides and the heading

Start with q = 0, θ = 0 and ω = 0. Seek a finite field whose positive and negative versions leave angular velocities s = ±5 and exactly the same heading and slide positions. Set I₀ = 7/100, T = 8, a = 3/10 and x = t/T in [0,1]. Define the following functions **only to prepare the incoming light**.

```text
r = 4a x(1−x)
Ω = s x³ (−60 + 195x − 204x² + 70x³)
Θ = s T x⁴ (−15 + 39x − 34x² + 10x³)
k = 210 I₀ s / (16a²)
ψ = Θ/2 + k x(x/2 − 3/7)
f = R(Θ+ψ) (r′, r ψ′) .
```

Primes denote derivatives in t. For I = I₀ and l = 0, substitute q = r(cos ψ, sin ψ), θ = Θ, ω = Ω. We have Θ′ = Ω and I₀Ω′ = 2r²(ψ′ − Ω/2) because dΩ/dx = 420s x²(1−x)²(x−3/7). All three equations hold even at the ends. At T, r = Θ = 0 and Ω = s. The return requires no overwrite. The forward integrator receives only the travelling vectors. Change the actual inertia or attach a witness and the initial light stays the same.

Changing the sign of s mirrors the incident velocity in the horizontal axis. At every age during preparation z_B is unchanged and z_C reverses. The two radial loads agree separately across worlds. Each returning power agrees too, since g_B changes sign and g_C stays fixed. Signed histories and the two *mixed* powers need not agree. This distinction will matter to the [observer](OBSERVER.md).

| At age 8 | Positive past | Negative past |
| --- | ---: | ---: |
| Total incoming energy | 3.45968831 | 3.45968831 |
| Work B | 0.87464981 | 0.87464981 |
| Work C | 0.85519435 | 0.85519435 |
| Rotational energy | 0.875 | 0.875 |
| Sum exit | 0.46061143 | 0.39423273 |
| Difference exit | 0.39423273 | 0.46061143 |
| Angular momentum | +0.35 | −0.35 |

## Let both mounts see the same ray

Place f = (1,1)/√2 immediately after the preparation for length 0.3 or 1. The two pieces meet without a dark interval. A jump in velocity is permitted. Displacements, heading, spin and cumulative work are continuous. End both fields with empty guides. Then q′ = 0 exactly. The radial totals at the end of the input are lifetime totals.

| Past | B at 8.3 | C at 8.3 | First B | First C | B at 9 | C at 9 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Positive | **1.12795** | 0.90189 | 8.15395 | 8.46098 | 1.26699 | **1.46286** |
| Negative | 0.92135 | **1.10850** | 8.43634 | 8.17343 | **1.48231** | 1.24753 |

The crossing ages in this table use the longer illumination. At the shorter cut only the first job will ever finish on a rail. At the long cut both have finished once and **the one with less total work finished first**. The earlier power required to give the rotor a past is included in every column. See the [traces](trace.csv), [individual runs](runs.csv) and [integer enclosures](BOUNDS.md).

Pin the mount throughout and both preparations give C then B. Add a witness of radius 0.2 throughout and both give C then B again, with different totals. Send just a diagonal field to an empty receiver and there is no ordering. In the linear control both marks coincide at age 8.38. The numerical reader reports an unresolved order.

## A delay is an angle

Leave a dark gap d after the exact closed preparation. The mount coasts. The angle at entry changes by s d while all four loads are stationary. A gap of π/10 after the positive preparation exchanges the two *additional* radial doses, because the rails have turned by π/2. At π/5 the original division of work returns. The post-contact equations commute with a common rotation of q and z in their plane. This proves both statements without assuming that the speed during illumination stays constant.

In the [map](map.csv) the same positive launch encounters 17 inertias from 0.06 through 0.08 and 33 gaps from 0 through π/5. Off the central row the old stroke need no longer close. The end of a gap can therefore differ in heading, spin and slide position.

| Later length | B only | C only | B then C | C then B |
| --- | ---: | ---: | ---: | ---: |
| 0.3 | 280 | 240 | 21 | 20 |
| 1 | 3 | 3 | 298 | 257 |

These are 561 grid settings per row of the table. The grid counts depend on the selected intervals and spacing. The additional calculation in the [laboratory frame](../../tools/check_whorl.rs) agrees on both passages in every cell. Its maximum difference in travel was 4.41 × 10⁻⁹.
