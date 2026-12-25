# What can be moving when all the light has gone?

[Plan](PROTOCOL.md) · [Experiment guide](README.md) · [Six initial shapes](launches.csv) · [Rust](../../research/aether-undertow/src/field.rs)

## The historical wager

[Huygens, *Treatise on Light*, chapter I, pp. 17–22](https://www.gutenberg.org/files/14725/14725-h/14725-h.htm) asks one part of the ether to carry many simultaneous disturbances, even in opposite directions. His account of undisturbed passage raised a problem for [Ebb](../ebb/FIELD.md). We made overtaking an irreversible operation.

[Maxwell, *Ether*, 1878, p. 572](https://en.wikisource.org/wiki/Encyclop%C3%A6dia_Britannica%2C_Ninth_Edition/Ether_%282.%29) considers the loss of regular vibration to agitation. He mentions Tolver Preston’s long mean free path and then sketches a possible model. Molecules travel in all directions at the speed of light. They can carry a vector property without changing their translation. The local average of that property can vary. Maxwell asks whether that variation can serve as light. He also points to the difficulty of maintaining small vortices against dissipation. [Page image and text](https://ether-wind.narod.ru/Maxwell_Britannica_Ether_1878/Maxwell_Britannica_Ether_1878.pdf#page=6)

We try that particular speculation. It differs from Huygens’ account of transmission through particles that stay near their places. Our plane symmetry, scalar component, preparation, observation rule, energy and couplings below are explicit choices. We make no identification with the vacuum or a thermodynamic temperature.

## Keep the motion

Take an axis x with period L. A unit direction on a sphere has axial cosine c. Isotropy gives uniform measure dc/2 on [−1,1] since a spherical strip of height dc has area 2π dc. A signed component f of internal motion travels with that direction. The unit translation itself is a supplied kinematics. The energy account is for the variable excitation above that fixed background. Nothing draws power from translation.

```text
⟨a⟩ = ∫₋₁¹ a(c) dc / 2
∂ₜ f + c ∂ₓ f = 0                      f(x,c,0) = u(x)
U = ⟨f⟩           F = ⟨c f⟩             light and its signed flux
E = ⟨f²⟩/2        J = ⟨c f²⟩/2          excitation and its energy flux
K = U²/2          H = ⟨(f−U)²⟩/2         optical and internal densities
```

A cold launch has H = 0 everywhere. It costs the full integral of u²/2 and the preparation of perfect alignment. Every subsequent density is a measurement of the current f. There is no second store called heat. In particular, adding H to E would count the very same motion twice.

```text
∂ₜ U + ∂ₓ F = 0                         ∂ₜ E + ∂ₓ J = 0
∂ₜ K + ∂ₓ(U F) = F ∂ₓ U                 ∂ₜ H + ∂ₓ(J−U F) = −F ∂ₓ U
```

The two terms on the right exchange exactly equal amounts. The sign of the correlation can change. Integrate around the circle and the divergence terms vanish. No heat crosses a boundary. A fold of the average is harmless here. The directional motions pass through each other.

The mathematical precedent is phase mixing under free transport. See [Mouhot and Villani, *On Landau damping*, §3](https://arxiv.org/pdf/0904.2760#page=25). This calculation has no electric field, second external pulse, collisional thermalization or appeal to a plasma echo. The apparent disorder still contains organized dependence on direction. Calling that disorder heat is an operational choice that we test against other observations.

## What a window sees

For this preparation, f(x,c,t) = u(x−ct). Write T = L/2. For t > 0,

```text
                   x+t
U(x,t) = (1/2t) ∫      u(y) dy
                   x−t
```

The same formula averages any scalar function of f. At every positive integer multiple of T every point therefore sees the entire initial histogram. A balanced launch has **zero light everywhere**. The histogram can be the same in two different worlds. The ordered function of c is still there.

There is a small departure from the historical wager. For smooth u, or weakly across corners, **tU** obeys the ordinary one-dimensional wave equation. The measured U obeys Uₜₜ + 2Uₜ/t = Uₓₓ. The apparent damping depends on the age since preparation. Starting that equation afresh with only U at a dark frame changes the problem. A second instrument with access to the age and the rate can undo the interpretation. We keep the autonomous transport law.

For zero mean, one complete turn contributes zero to the integral. With s positive,

```text
U(x,T+s) = s U(x+T,s)/(T+s)
Uₜ(x,T)  = u(x+T)/T
```

Every nonzero cold profile here reappears immediately after that dark frame, somewhere. The shape first looks like a weak displaced image of its past. Its energy came from the same field. All complete turns can be peeled off. For all t > 0,

```text
|U(x,t)| ≤ ∫|u| dx / (4t).
```

The positive and negative areas are equal. A remaining arc collects at most one of them. Also, any nonconstant continuous u has strictly positive integrated variance for every t > 0. Zero variance would require constancy on every averaging interval. Thus no full return to the initial light, even after translation, occurs under this straight law. The [turning control](RETURN.md) changes the answer.

## Keep the old drawings

The [bridge](bridge.csv) constructs the same two continuous velocity profiles in the original Rust library and the new one. Their unit-spaced knots follow. The last sample joins the first.

```text
A    0  1  2  3  1  0 −1 −3 −2 −1
B    0  1  3  2  1  0 −1 −2 −3 −1
P    0  1  0  1  0 −1  0 −1
Q    0  1  0 −1  0  1  0 −1
```

For A and B, total excitation is 41/3. Four different laws spend it differently.

| Law | Total optical energy at 4 | At 5 | At 5½ |
| --- | ---: | ---: | ---: |
| Common translation | 13.666667 | 13.666667 | 13.666667 |
| Ebb, entropy solution | 1.666667 | 1.157407 | 0.986193 |
| Isotropic direction | 0.728385 | 0 | 0.108127 |
| Direction concentrated near zero axial speed | 6.986323 | 4.871429 | 3.948268 |

Each scalar entry applies to both drawings. Compare the actual fields. Ebb’s [press](../ebb/STAMP.md) delivers one paid job from B and none from A. Its light agrees thereafter from t = 4 by the earlier derivation. The table also reports bit equality of its arc arrays. Re-evaluating the cuts can cost a rounding step after four. Passing the scalar loss of a Burgers shock into an unspecified heat account cannot reconstruct its incident states. Undertow rebuilds **from the launches**. The choice of closure changes the history before four.

In the isotropic construction A−B has period five and mean zero. Its moving integral first vanishes everywhere at t = 2½. The two waves agree then in a nonzero optical field. At four the squared field difference integrated with factor ½ is 0.01692708333. At five both go dark. Each sees the same signed distribution and H = 41/30 everywhere. At x = 7 and t = 5½ we measure 2/11 versus 21/88. B(x) = −A(x+5) makes the two integrated optical energies equal for **all** times. An observer measuring only that integral will miss the split.

P and Q give the second comparison. At t = 4 the two whole fields are dark, H = 1/6, and all local marginal distributions agree. At six Q is dark again by its period four. For P the magnitude of 12U is x² on [0,1] and 2−(2−x)² on [1,2], repeated by symmetry in four quadrants. Integrating gives **23/540** of optical energy. A reading of total optical energy now suffices. [Complete cuts](field.csv) · [A clock made of this motion](TWINS.md)

## Resume without the drawing

[Sheet](../../research/aether-undertow/src/sheet.rs) samples the state at T on n horizontal positions and n+1 angular rows for an n-knot drawing. The angular spacing is 2/n. Phase advances one knot as c advances one row. All corners lie on the diagonals of the resulting cells, so affine interpolation in two triangles per cell represents the entire sheet. An odd period needs a half-cell offset. The sheet can be transmitted as numbers alone. It is allowed to contain enough information to recover the old profile.

The receiving process starts from the triangles. It integrates each ray across the horizontal, vertical and diagonal grid lines. It gets no launch name, direction history, age or per-collision receipt. The laboratory supplies a new flight length to probe the continuation. A column copied across all positions preserves the local signed distributions and energy at the cut. It changes directional correlations. The resulting field is spatially uniform, so it stays dark for all time. This is a deliberate intervention. Negative flight is a separate reversal check.

[Restart errors](restart.csv) · [Pipes between fresh processes](passages.csv) · [Who could tell?](SIGHT.md)
