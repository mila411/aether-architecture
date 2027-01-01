# What counts as a place?

[Construction 48](README.md) · [Protocol](PROTOCOL.md) · [The measurements](RESULTS.md) · [Rust state](../../research/aether-loom/src/lib.rs)

## The historical question

At the end of his [1878 article on ether, p. 572](https://ether-wind.narod.ru/Maxwell_Britannica_Ether_1878/Maxwell_Britannica_Ether_1878.pdf#page=6), Maxwell considers the possibility that the motion of a homogeneous medium could make it heterogeneous. He points to Thomson's vortices. That possibility motivates our question. The law below is a new numerical hypothesis. We assign the role of light to transverse motion in a single mechanical medium.

[Ducceschi and Bilbao](https://arxiv.org/abs/2112.15008) treat the interaction between longitudinal and transverse waves in a geometrically exact string. [Gomez, Moulton and Vella](https://arxiv.org/abs/1807.05978) study loss of stability in a loaded viscoelastic structure. We borrow two questions from mechanics. Can a transverse wave load its own supports? What happens to a retained displacement when one of the stable positions disappears?

We supply a dimensionless polynomial strain law and a conservative periodic line. We do **not** derive it from Maxwell, electrodynamics, a literal elastic string or the mechanics of a historical ether. In particular, the compressions used here exceed the range in which one should trust a small-strain expansion for a physical string. Material indices remain neighbours even under large excursions. No contact or exclusion law prevents them from passing through one another in an embedding.

## One material

Every site has a longitudinal displacement u and a transverse displacement v. Store only forward differences x and y, and mass-scaled speeds a and b. The transverse mass is one. The longitudinal mass is 1/ρ², so the two linear wave speeds in material units are ρ and 1. Here ρ is a speed ratio.

~~~text
xᵢ = uᵢ₊₁ − uᵢ                     yᵢ = vᵢ₊₁ − vᵢ
aᵢ = u̇ᵢ / ρ                         bᵢ = v̇ᵢ
eᵢ = xᵢ + yᵢ²/2                     Wᵢ = (eᵢ² + yᵢ²)/2
H  = Σᵢ [ (aᵢ² + bᵢ²)/2 + Wᵢ ]

ẋᵢ = ρ(aᵢ₊₁ − aᵢ)                   ẏᵢ = bᵢ₊₁ − bᵢ
ȧᵢ = ρ(eᵢ − eᵢ₋₁)                   ḃᵢ = (1+eᵢ)yᵢ − (1+eᵢ₋₁)yᵢ₋₁
~~~

The transverse wave enters the axial tension even if x starts at zero. The same tension acts back on that wave. Each right force has a left partner. Sum the differences to get conservation of both displacement closures and both momenta. Multiply the last two equations by a and b, sum over the line and shift the indices once. The result cancels Σ dW/dt exactly.

[The step](../../research/aether-loom/src/flow.rs) has no date, record, lamp, selected site, label, sink, noise generator or decision about memory. There are 4N real components with four zero sums in the preparations. The laboratory knows the material order, the integration step and the length of the experiment.

### No resting register

In a static configuration e is constant. The two closures give e = mean(y²)/2 ≥ 0. The transverse force then requires y to be constant, hence zero. It follows that x is zero too. Uniform displacement is immaterial. The relaxed line has only one shape. We never assign it a symbol. There is no persistent blank and no pair of static letters.

## An instantaneous local question

Imagine translating the neighbours of point i at the speed of their midpoint and varying only its height. The laboratory asks this question from a copy. Neither neighbour is clamped in the evolution. L and R are the bonds on either side.

~~~text
d = (yL + yR)/2                    z = (yL − yR)/2
ż = bᵢ − (bᵢ₋₁ + bᵢ₊₁)/2
A = 2 + xL + xR + 3d²              B = d(xL − xR)
U(z) = z⁴/4 + Az²/2 + Bz
~~~

Expanding W on the two bonds at fixed d gives U plus a constant. Its stationary points are the roots of z³ + Az + B. [The local test](../../research/aether-loom/src/bend.rs) asks three separate questions.

1. A **place** exists if Δ = −4A³ − 27B² > 0. The two outer roots are minima, the middle root s a maximum. The double root at a fold fails the test.
2. A **side is held** if R = U(s) − U(z) − ż²/2 > 0. Its sign is that of z − s. With R ≤ 0 we report a loose point. The sign of z alone can give the wrong answer in a tilted potential.
3. A **new record** requires an earlier single minimum at this site, followed by the same held side at 17 consecutive readings, 16 intervals or one time unit. The first reading may establish absence. The clock restarts on a loose reading or sign change. A site that starts with two minima has to lose them first.

R is the margin against the instantaneous barrier **if the supports kept that translation**. It is a laboratory observable. Acceleration of the midpoint, deformation of the chord and variation of A and B can all end a hold. No infinite lifetime or memory of its cause follows from a positive margin. Dense checks inspect every integration endpoint in selected windows.

### A finite energy threshold for making a place

Write S = xL + xR and C = (yL² + yR²)/2. Two minima require A < 0, hence S < −2. The energy of the two bonds is at least (S+C)²/4 + C by the sum of squares inequality. At fixed S < −2 its minimum for C ≥ 0 is −S−1 > 1. The remaining N−2 stretches sum to at least −S, so their cost exceeds 2/(N−2). Therefore

~~~text
H > N/(N−2).
~~~

The infimum is sharp. Take both x near −1 from below, distribute the balancing positive displacement uniformly over the remaining bonds and set y and all speeds to zero. There are two minima at the centre arbitrarily close to the bound. Exact transverse symmetry leaves the centre at the separating maximum. The energy to make a place gives no instruction to choose a side. See [the equality and symmetry runs](threshold.csv).

## Where the reaction enters

In the laboratory control only, replace the extra y²/2 in the **axial** tension of each adjacent bond by d²/2. Leave the transverse force unchanged. The removed contributions on L and R are ±dz + z²/2 respectively. At a common state, the natural acceleration of xL + xR differs from that in the relieved copy by −ρ²z². The difference in the acceleration of xL − xR is −6ρ²dz. The first term initially favours compression. The second changes the tilt. The ensuing motion of the supports can lengthen or shorten the life of the place.

This counterforce acts on both ends of each bond. It preserves momentum and exchanges energy with the laboratory. A kick of length h contributes h times the extra force in mass-scaled variables times the mean speed during that kick. We monitor H(t) − H(0) − Wlab. The controlled dynamics lack the natural reciprocal potential. A long-lived place with the controller attached is a comparison with a different apparatus. The intervention changes later propagation as well as the disappearance time.

## Heat, precision and the gap

[Preparations](../../research/aether-loom/src/prepare.rs) use a seeded generator only before release. For the thermal draws we condition the classical Gibbs law on the four closures. Project each velocity vector onto its zero-sum subspace with Gaussian variance parameter T. For fixed y, draw a centred x with the same parameter, then add (mean(y²) − y²)/2 componentwise. The marginal Boltzmann exponent of y is −(S/2 + S²/(8N))/T with S = Σ yᵢ². Draw a centred Gaussian of variance parameter V solving V + (N−1)V²/(2N) = T and accept with probability exp(−(S − (N−1)V)²/(8NT)). Completing the square gives this correction. T describes the background **before** any added dose. The zero-temperature control starts straight.

We integrate with a symmetric sixth-order splitting using [Yoshida's solution A, Table 1](https://aiichironakano.github.io/phys516/Yoshida-symplectic-PLA00.pdf#page=6). It preserves the two momenta in exact arithmetic. We report the finite energy error. The discrete map need not preserve a Gibbs density exactly. The Hamiltonian and its time reverse retain the whole state in the ideal calculation.

For a **sampled gap** require nine successive inspections with at most one minimum at every site. In a pair use the same dates when testing a joint gap. To check between readings, [bound](../../research/aether-loom/src/probe.rs) 4A³ + 27B² on each drift. The endpoint minimum bounds xL + xR from below. For d and xL − xR, take the smaller endpoint magnitude or zero if the signs differ. They are linear along a drift. These bounds give lower bounds on A and |B|. Use the smallest bound over all sites and all drifts, including negative stages. Kicks leave x and y fixed.

A positive bound excludes all double minima along those computed segments, up to floating-point error. Failure of the bound leaves the interval unresolved. This is neither an interval-arithmetic proof for the differential equation nor evidence that all microscopic information disappeared. [An independent integration](CHECKS.md) checks the most consequential cases.
