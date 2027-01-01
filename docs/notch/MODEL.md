# What pushes back

Construction 47 · [Notch](README.md) · [Cradle's geometry](../cradle/MODEL.md) · [Local turns](../../research/aether-notch/src/turn.rs)

## The part inherited from Cradle

A transverse line of nine sites carries two buried asymmetric joints, one at either end, each between the first and second internal masses. The line and its columns have 222 internal masses. One joint has stiffness 2 in compression and 8 in extension, the other the reverse. A hand at B and probe X support two identical unit receivers U and V. F, a third unit mass, hangs from their midpoint on a spring of stiffness 1/2. The bench fixes B with a spring. A [local load callback](../../research/aether-cradle/src/joint.rs) reuses the road and the sign changes of both joints.

Write z for F's absolute position, m for the midpoint and f = (z − m)/√2. An **arrival** at |f| ≥ 1 costs at least 1/2 in that spring alone. The **work on F** since release is the change in E_F = (f² + ż²)/2. A warm mass can arrive after supplying some of its own kinetic energy. It can also gain half a unit without arriving. We keep both tests.

## New matter

A unit spring with three relaxed extensions supports a body at Y. Write g for the lever by which f moves its support. The body of mass 1/ω² has mass-scaled speed p = Ẏ/ω. An optional body at Z, of mass 1/ν² with scaled speed u = Ż/ν, rides another unit spring. Its support moves by λ times the recorder's relative displacement. The model is dimensionless. A mounting displacement is a linear combination of physical coordinates, with reciprocal forces on all the supporting bodies.

~~~text
x = Y − g f                  s = Z − λ x
V(x) = min over j ∈ {−1,0,1} of (x − 2bj)² / 2
E_M = p² / 2 + V(x)          E_O = (u² + s²) / 2
H = H_Cradle + E_M + E_O
~~~

The [state](../../research/aether-notch/src/lib.rs) has coordinates and scaled speeds. The current x determines the well. No event label, well index, arrival bit, previous tick, temperature source or seed lives in the integrator. At a ridge the potential is continuous and the force jumps. The velocity stays continuous. The two outer wells extend to infinity. When the output is absent its coordinates stay zero.

For a fixed well j set D = x − 2bj − λs. The recorder feels −D, the output feels −s and the original tip feels −(f − gD)/√2. The common support feels the opposite of the latter force in addition to the U and V spring forces. The new term can assist or obstruct the motion. The [single-well control](RECOIL.md) forces j = 0 everywhere. Coupling g = 0 disconnects the attachment. Controls retain all local extensions and speeds. Changing a support can change an absolute position at preparation.

An **outside shape** requires |x| > b. A **stored record** also requires E_M < b²/2. With its support frozen and the extra body removed the mass could then no longer pass the ridge. We do neither of these things. The [survival test](EQUILIBRIUM.md#leaving-the-instrument-alone) lets the support continue to move. An outside position is a candidate receipt for a visit. Its origin is still in question.

## Discrete experiment

Each chamber uses a specified reversible splitting. One road pass sits between two receiver half passes. With h = 1/rate, each half uses output, recorder, F, common support, F, recorder, output. The common turn lasts h/2, the others h/4. Omit the output turns if absent. The antisymmetric receiver motion rotates independently by an angle h per half. We also interchange recorder and F and interchange the road colours. No attempt is made to read simultaneous continuous trajectories out of this order.

Let the first strain be the sum of the two scaled U and V spring extensions divided by √2. Take the remaining strains as f, x, s. One scaled coordinate travels d while the others are held. The vector G gives the change of strains per unit d.

| Turn | Common | f | x | s |
|---|---:|---:|---:|---:|
| Common support | 2 | −1/2 | g/2 | −λg/2 |
| F | 0 | 1/√2 | −g/√2 | λg/√2 |
| Recorder | 0 | 0 | ω | −λω |
| Output | 0 | 0 | 0 | ν |

Within a well, subtract 2bj from x to form the vector of residual extensions e. With a = −G·e, k = G·G, w = √k and initial scaled speed v, the elementary trajectory is

~~~text
d(t) = v sin(wt)/w + a (1 − cos(wt))/k
v(t) = v cos(wt) + a sin(wt)/w
~~~

To find a ridge a distance r along this coordinate, solve (2a/k − r)q² + 2(v/w)q − r = 0 for the earliest positive q = tan(wt/2). Resume on the other side with the remaining time. A turning point can lie between identical endpoint signs. Every allowed elementary turn is shorter than a quarter period. Test both monotone pieces. A tangency stays in its well. An exact endpoint tie is assigned to the middle for scoring. The outgoing velocity chooses the next side on a ridge. A mass poised exactly on a cusp with zero speed needs a convention. These sets have zero Gibbs measure.

The reported tick of a visit uses the first endpoint, including release. **Swept** peaks also test every substep and interior turning point. During an F move, E_F is a concave quadratic in d, so the maximum can require its vertex. On a support pass it is convex. Other passes leave E_F unchanged. A tick containing a crossing need not end above the mark. An interior date belongs to the split path. It has no shared time for all positions.

The [other solver](../../tools/notch/bench.rs) uses physical positions and velocities, direct forces and bisection in time. It shares the discrete law and uses the earlier independent [position-space road](../../tools/cradle/physical.rs). It has no dependency on either runtime crate.

## Who paid

The [bench](../../research/aether-notch/src/study.rs) integrates work across four nested cuts by changes in spring potential during motion of the support. When an outer body moves inside a cut, the energy of that whole cut is unchanged. The right side of each identity is recomputed every tick.

| Signed transfer | Change in energy |
|---|---|
| Road into the recipients | Δ(E_U + E_V + E_F + E_M + E_O) |
| Midpoint into the tip and attachments | Δ(E_F + E_M + E_O) |
| Tip and supports into recorder and output | Δ(E_M + E_O) |
| Moving support into output | ΔE_O |

Positive and negative contributions are also added separately at segment boundaries. Gross figures depend on the partition. Differences give the signed transfers. The archive checks the largest discrepancy of these identities and the total energy at integral times. Repeated exchanges can easily sum to more than the energy present.

## What came from physics

In [Ether, 1878, p. 572](https://ether-wind.narod.ru/Maxwell_Britannica_Ether_1878/Maxwell_Britannica_Ether_1878.pdf#page=6), Maxwell considers how rearranging groups might disperse regular motion into agitation and asks what might sustain motion in a medium. His question survives here. Our finite springs, three wells and definition of a record are inventions. [Dago, Pereda, Ciliberto and Bellon](https://arxiv.org/abs/2201.09870) study an underdamped oscillator with a virtual double well maintained by feedback. Here a fixed potential and reciprocal coupling are postulates. The apparatus has no feedback controller. We do not infer a natural aether, microscopic information loss or a quantum measurement law.
