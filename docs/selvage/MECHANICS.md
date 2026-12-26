# The comparison moves

[Selvage](README.md) · [Release the plate](index.html#plate) · [Local law](../../research/aether-selvage/src/law.rs) · [Flight solver](../../research/aether-selvage/src/solver.rs)

## Why the last support matters

[A clear glass vane in 1905](https://doi.org/10.1038/072198c0) and [Beth's torsion experiment in 1936](https://journals.aps.org/pr/abstract/10.1103/PhysRev.50.115) suggest two questions. Who takes the longitudinal load of the light? Who takes the moment when a device turns a transverse field? The mechanism here is our invention. A unit-impedance mechanical wave replaces an electromagnetic field. No photon law or claim about a natural medium enters the calculation.

[Whorl](../whorl/JUNCTION.md) put two slides on one bearing. Its second instrument rotated one departing field through a quarter turn and brought the two together with equal flight and equal leverage. That arrangement could read the product of two signs. We keep the first mount and let the second instrument move.

## The source

Take the original closed positive or negative stroke of length 8, at inertia 0.07. The same Rust [contact](../../research/aether-whorl/src/contact.rs) starts from rest. It returns to the pivot at angular speed ±5. Follow it immediately with an axial field of amplitude 1/8 for π/10. The level version holds its sign. The reversed version changes sign halfway. The incident powers are identical. The two nominal outgoing fields carry a combined 1.73475290 units including the late release of the flywheel. The first mount has already paid its radial loads. There is no second copy of its light.

If n is the first mount's axis, J a positive quarter turn in a transverse plane and g the two signed Whorl departures, the source profiles are

~~~text
e_B =  g_B Jn             e_C = −g_C n .
~~~

Both **vectors** travel. Instantaneous orthogonality at launch need not survive unequal retardation. Each return from the second contact terminates at a supplied matched dump. This routing prevents further feedback to the first mount. The new experiment starts its mechanical accounting at the two source profiles. A later [translation trial](WIND.md) prescribes the same displacement histories to moving sources and pays for the change of frame.

The closed control has no inquiry. Its ideal lever is exactly zero and its 0.875 units stay in the first rotor. A second control cuts the original stroke at 7.875. That small residual lever can empty the rotor without any later light. The crossed control uses the straight Whorl drive (1,−1) for one unit from rest. It supplies two orthogonal constant unit speeds. The [position experiment](READER.md) also permits a fixed change of direction on C during preparation.

## A local law

Set guide speed and impedance to one. Incoming guides have separate, positive lengths and terminate in a single ideal mechanical linkage. Each end retreats by xᵢ under load. The linkage identifies their contact times. Its internal size and its propagation time are zero by hypothesis. The extensions represent amounts of guide taken up by the two sliders. They need not be distances between two distinct bearings.

For clarity take a stationary base first. At contact age t the incoming label is sᵢ = t − Lᵢ − xᵢ and the reflected label is rᵢ = t + Lᵢ + xᵢ. Let vᵢ = xᵢ′. Call the transverse displacement of the end Xᵢ, the incoming velocity fᵢ and the returning velocity bᵢ. Use the incoming and returning rates at the **moving** end.

~~~text
a = (1−v) f                 −d = (1+v) b
X′ = a − d                   H = a + d
P = (1−v)|f|²                R = (1+v)|b|²
pressure = P + R             P − R = H · X′ + v (P + R) .
~~~

H is the transverse traction. The pressure is the mechanical choice that pays the difference of fluxes through the moving boundary. The law extends [Crease](../crease/ROAD.md) to a moving transverse end. With X′ = 0 the old reflection coefficient returns.

Let α be the angle of the division between guides, β the angle through which the linkage twists the C coordinate. Write Q for a rotation through −α **between guides**, and Rβ for rotation **in a transverse plane**. Call the full position map T.

~~~text
Y = T X = Q ( X_B, Rβ X_C )                Q = [ cos α   sin α ]
                                                [−sin α   cos α ]
~~~

Two matched loads exert force −Y′. Force balance on the massless ends gives H = TᵀY′. Differentiating the position constraint gives the reflected field and the driving moments of the two bearings.

~~~text
G_j = Tᵀ ∂T/∂j                 j ∈ {α,β}
2d = (α′ G_α + β′ G_β) X
Y′ = T (a + d)
I_j j″ = −(G_j X) · (a + d) − μ j′ .
~~~

The generators are skew. Orthogonality of a time-dependent position constraint alone would not conserve power in a calculation that just rotated the velocities. The terms containing d are essential. Motion can radiate back down the incoming guides even while a vanishes. α is an internal lever coordinate. β is a torsional coordinate with a supporting reaction on the frame. The model balances both generalized forces. It supplies the linkage and the base. It does not claim a free three-dimensional body with no external reaction torque.

On a stationary base with mobility m, solve v = m (P + R) for the subsonic root. The reflected term uses |d|²/(1+v). The code rejects a missing subsonic solution. With zero mobility the end is pinned. A held angle has zero inverse inertia. Constraint forces at rest do no work.

~~~text
K = Σ I_j (j′)² / 2
Σ P = Σ R + Σ v (P + R) + μ Σ (j′)² + K′ + |Y′|² .
~~~

Indeed K′ plus bearing loss is −2d · H. Adding |Y′|² leaves (a−d) · H. The record includes every partial load from birth. No threshold changes a force. Only one of the [two terminal assemblies](WORK.md) is installed in each run.

## Undo the supports one by one

Lengths start at 1 and all speeds, displacements and load totals at zero. A released slider has m = 1/4. A released bearing has inertia 1/10 and damping μ = 0.01 unless stated otherwise. The first six rows begin at α = π/4 and β = −π/2. The last two begin straight through at zero. Outlet A is the first row of Q and B the second. Only in the locked equal-flight control are the names sum and difference warranted throughout.

| Rig | Released parts | Positive level | Positive reversal |
| --- | --- | --- | --- |
| whorl | none | B at 42.19 | A at 163.89 |
| paths | both lengths | B at 44.62 | A at 199.90 |
| divider | lengths and α | A at 61.47 | B at 251.60 |
| twist | lengths and β | A at 48.93 | B at 302.39 |
| angles | both angles | neither | neither |
| aligned | all four | neither | neither |
| free | all four, straight start | neither | neither |
| damped | straight start with μ = 0.075 | B at 43.08 | neither |

[Read the 44 runs](runs.csv) · [Follow the motions](trace.csv)

Times include the first unit of flight. Locking the plate recovers all four [Whorl comparisons](../whorl/DARK.md#when-the-inquiry-passes). Releasing either bearing alone reverses the winning port for each positive question. Releasing both destroys both completions in this preparation. The straight level run reaches work 0.681248 and 0.781593 by 384. The two extra lengths are 0.176057 and 0.301405.

Increasing loss can help one job. With the same straight drive the [brake sweep](brake.csv) finds a B turn in 14 of 44 settings, from 0.050 through 0.115 on this grid. The largest B travel occurs at 0.070. The earliest completion occurs at 0.075. Increasing damping to 0.2 loses it again. No monotonic law or optimal continuous coefficient follows.

## Can a better initial division help?

Add δ to the initial α. Each generator is independent of α, so every subsequent speed, extension, pressure and angular increment agrees. The output pair rotates through the same fixed offset at every instant. Write W₁, W₂ for the two integrated powers and C for the integral of the dot product of their signed velocities. For the same cut,

~~~text
H = (W₁ + W₂)/2           D = (W₁ − W₂)/2
W₁(δ) = H + D cos(2δ) + C sin(2δ)
W₂(δ) = H − D cos(2δ) − C sin(2δ)
largest possible single work = H + √(D² + C²) .
~~~

C is an outside calculation. No third load collects it. On the free positive trials even this maximum is only 0.79588 and 0.95133 at the respective cuts. Adding all remaining work cannot reach one. In the damped level trial δ = 0, π/4, π/2 gives B, neither, A, all on the same motion of the arms. The α offset persists exactly. The apparatus does not self-calibrate.

[Explore the angle map](index.html#map) · [Sampled β and work matrices](map.csv) · [What a reader can tell](READER.md)
