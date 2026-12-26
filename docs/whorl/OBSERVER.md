# The missing bearing

[Whorl](README.md) · [Switch instruments](index.html#observer) · [Paired samples](bodies.csv) · [Refinement](compare.csv) · [Tests](../../research/aether-whorl/tests/observer.rs)

## Which history survives?

The rails give their holder the signed radial velocities z and the present signed positions q. Keep both positions, both amounts of work and even a perfect record of z **from the join onwards**. The reader has no surviving signed record of the earlier preparation, no bearing on the outside world and no access to angular momentum or the outgoing guides. We grant it elapsed time during the comparison. The equality below therefore holds even if its clock works perfectly. The join specifies what evidence is being compared. The instrument is always coupled.

The two opposite [preparations](JUNCTION.md#return-the-slides-and-the-heading) have identical q and work at that join. Their magnitudes of angular velocity are equal. Seeing the signed past, feeling a gyroscopic reaction or listening to another guide would define another observer.

## A fixed direction and its turning copy

Set the join at comparison coordinate t = 0. Send the positive mount a constant f₁ = (1,1)/√2. Call the solution q, θ₁, ω₁. For the negative mount prepare another initial optical profile

```text
D(t) = −10 exp(−∫₀ᵗ |q(u)|² du / I)
A(t) = ∫₀ᵗ D(u) du
f₂(t) = R(A(t)) f₁(t) .
```

If θ₂ = θ₁ + A and ω₂ = ω₁ + D, the second mount receives the same z = R(−θ)f. Its slide positions therefore agree. The torque difference is exactly −|q|²D. The initial conditions and the equations for the pair hold identically. Uniqueness on the finite interval gives the equality of both signed histories. The incident powers agree pointwise. Because D starts at −10 the second laboratory actually changes the direction of its field.

The [light generator](../../research/aether-whorl/src/light.rs) uses X,Y, the components of R(θ₁)q along and across the fixed ray, to lay down this second beam. It solves

```text
X′ = 1 − ω₁Y      Y′ = ω₁X
Iω₁′ = −2Y − (X²+Y²)ω₁        ID′ = −(X²+Y²)D .
```

These are design coordinates for the source. The experiment runs *two independent forward receivers* on the resulting profiles, with no coupling or callback between them. The terminal headings are about 1.789 and −4.060 radians. The first completions at B and C, the slide positions and every partial amount of radial work agree. The light and the instrument can turn together without changing either signed reading.

| Panels in the later unit | Peak gap in z | Peak gap in cumulative radial work |
| ---: | ---: | ---: |
| 128 | 1.53 × 10⁻⁷ | 1.12 × 10⁻⁷ |
| 256 | 9.51 × 10⁻⁹ | 6.97 × 10⁻⁹ |
| 512 | 5.94 × 10⁻¹⁰ | 4.35 × 10⁻¹⁰ |
| 1,024 | 3.64 × 10⁻¹¹ | 2.66 × 10⁻¹¹ |

The gaps are sampled Euclidean norms. The equality rests on the construction above. In the same 1,024-panel run the peak gap between laboratory inputs is almost 2 and the gap between signed tangent readings exceeds 2.70. Retain the launches and change the actual inertia from 0.07 to 0.08. The radial gap reaches 1.37. Attach a witness of radius 0.125 instead and the gap reaches 1.67. A new inverse design for the modified instrument could ask another question.

## Even separate powers can agree

For a different pair let both rails receive z = (1,0). Then q = (t,0) and the two exact angular velocities during the inquiry are

```text
ω±(t) = ±5 exp(−t³/(3I))
f±(t) = (cos θ±, sin θ±)             θ± = ∫₀ᵗ ω±(v) dv
(g_B,g_C) = (tω±, 1) .
```

Each incident field tracks a different turning receiver. Both were specified before the trial. The signed radial readings agree throughout the inquiry. Each radial and each separate outgoing **power** agrees from birth, including the preparation and subsequent dark release. The signed g_B does differ. Interfering the two departing waves gives a cross term proportional to g_B g_C. Its sign survives. This is the observation used by the [two additional loads](DARK.md). The incoming fields in this second pair both turn. The first pair supplies the fixed-direction comparison.

## How to recover the missing motion

Knowing the heading at the join is insufficient. Knowing the **signed initial spin** as well as the subsequent q and z is sufficient. With witness radius l, solve the scalar linear equation

```text
Iω′ + (|q|² + l²)ω = 2 q × z .
```

A complete signed record back to known rest also supplies that initial condition. Integrating ω recovers rotation relative to the initial heading. On bright intervals one may even use z · dq / |z|² as elapsed time. It gives no elapsed time in a dark gap.

A local observer with both signed departures has another route. In our signs g = ωq + Jz. Hence

```text
ω = q · (g − Jz) / |q|²                       for q ≠ 0 .
```

The error from an additive velocity error of norm δ can grow as δ/|q|. At the pivot every spin is compatible with the same instantaneous q, z and g. A separate signed witness at l > 0 reads lω even there. The [reader](../../research/aether-whorl/src/contact.rs) returns no value below its declared resolution. The formula assumes simultaneous access to the signed components. Measuring them and consuming the full waves elsewhere would spend the same light twice. The optional witness creates a real extra outlet and changes the torque.

In this model the lab polarization angle on a continuous bright segment is θ + arg z modulo π. With the extra evidence the observer can recover its changes up to a constant rotation of the laboratory. None of these operations identifies an absolute direction in a rotationally symmetric world.
