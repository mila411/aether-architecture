# Where does a load start moving?

[Map of the rotors](index.html#rotor) · [Conservative step](../../research/aether-undertow/src/rotor.rs) · [Mesh tests](convergence.csv)

The [contact](CONTACT.md) had a privileged position and preserved the signal that operated it. Remove both advantages. Give every element of a period-two circle the same initially still pair p,q. They borrow motion from the field and can give it back. Their location and the local rule persist. Nothing instructs a site to start at a particular date.

## Angular sensitivity has a cost

A homogeneous response to the instantaneous scalar U that ignores every possible value at launch would ignore every later free average too. A continuous launch already takes every value in that range. We give the material a second sense, a quadrupole moment Z.

```text
U = ⟨f⟩                              Z = ⟨(1−3c²) f⟩
h(a) = max(a,0)² / (1 + max(a,0)²)
G = 64 h(−U−0.05) h(Z−0.25)        B = ω + q ∂ᵤ G
(∂ₜ + c ∂ₓ) f = −G p
ṗ = G U − B q                        q̇ = B p
```

At fixed position the source adds the same change to every f, leaving Z invariant during that operation. The derivative in B holds Z fixed. The local vector field on (U,p,q) is the cross product of the gradient of ωU+qG with (U,p,q). It has zero divergence in these coordinates. The sign-sensitive response and the frequency ω = 12 are supplied constitutive choices.

```text
∂ₜ [⟨f²⟩/2 + (p²+q²)/2] + ∂ₓ ⟨c f²⟩/2 = 0
```

This is a reversible exchange. Reverse the carrier directions and the sign of p. Leave q unchanged. The law has no heat sink, source of work, receipt bit or forced discharge. It need not preserve integrated U. Here a response means a radius √(p²+q²) reaching a specified value. The associated energy is present in the load at that instant. This criterion does not require a complete revolution.

## Two dark worlds with empty instruments

Launch one of two waves, constant across directions,

```text
uσ(x) = σ cos(πx) + η [cos(2πx) + cos(3πx)]
σ ∈ {+1,−1}            η = 1/1024              p = q = 0.
```

The common perturbation breaks the simple translation and sign equivalences. Total excitation is ½+η². The two histograms need only agree in their first two moments in this test. For the unperturbed free fundamental write a = πt. The factors multiplying σ cos(πx) are

```text
U       sin(a)/a
Z       2 [(3/a³−1/a)sin(a)−3cos(a)/a²].
```

The second expression follows by differentiating sinc twice. Its value at zero is zero. Through t = 1 it is nonnegative by the covariance of 1−3c² and cos(ac), two decreasing functions on [0,1]. The first has mean zero. Whenever the main contribution to U is negative the main contribution to Z is nonpositive. The small harmonics add at most 2η to |U| and 4η to |Z|. The two thresholds cannot open together. The free solution with empty rotors therefore solves the coupled problem all the way to t = 1. At that instant all light vanishes, each position has internal energy ¼+η²/2, and all the rotors are still.

## A local response without a named site

For σ = +1 some site within 0.21 of zero reaches radius R = 2⁻¹⁷ by t = 1.21. For σ = −1 none there has moved by then. Exchange the two conclusions near x = 1.

* Suppose all radii in the first patch stay below R. Characteristics arriving at zero by 1.21 could only have felt the patch since t = 1. Their change from free flight is bounded by 0.21 × 64 R. The bound doubles for Z.
* At x = 0 and t = 1.2 the main terms are about −0.15591 and +0.58755. Over [1.19,1.21] they change by at most 0.01π/2 and 0.01π respectively, by differentiating the angular integrals. Including the perturbation and the possible feedback still gives U < −0.13 and Z > 0.50.
* Hence G ≥ 64 h(0.08) h(0.25) and |B| ≤ 12+64 R. This gives ṗ < −0.003 over a duration 0.02, a change greater than 2R in magnitude. The proposed bound on the radius fails.
* For the other sign the backwards cones after one stay within 0.42 of zero. The free fundamental is nonnegative in U throughout these cones. Even the perturbed U cannot reach the opening threshold. The idle solution persists there by locality and uniqueness. The calculation at one exchanges the sign of the fundamental and retains the same perturbation bounds.

The estimates use bounded propagation and the locally Lipschitz source on the stated finite interval. The proof locates a patch. No recorder inside the model sees the cone, the laboratory age or both solutions.

## Let the load push back

The [finite run](rotors.csv) resolves 16 directions and 64 steps per unit. At age 1.25 the positive launch has radius 0.00119843 at zero and zero at one. The negative launch acts at the other end. The [positions](locations.csv) display the signed p and q as well as radius. The larger threshold 0.001 in the convergence table is a sampled diagnostic distinct from the existence bound R.

In the positive run, measured mechanical energy peaks near 9.99709 × 10⁻⁷ and falls to 8.38157 × 10⁻⁷. Its decrease returns to the carriers. At age two the free control has peak light below 3 × 10⁻¹⁶. The coupled run retains 3.35 × 10⁻⁶ of peak amplitude and 6.45 × 10⁻¹² of integrated optical energy. Only a small part of the returned carrier energy appears in the optical integral. The two coupled worlds differ by about 3.00 × 10⁻⁶ in maximum pointwise optical difference. [Check the free control at the same resolution](aliases.csv). These second-frame numbers are numerical findings. The proof above concerns the first response.

Set ω = 0. Starting with q = 0 keeps q zero. Then ṗ = G U ≤ 0. The integral of U becomes nondecreasing as −Gp ≥ 0. Once a region has acted it leaves a strictly positive mean, preventing any later global blackout in this variant. Lowering the angular threshold to −0.25 instead can spoil the first dark present by engaging too early. These alternatives test different materials.

## Numerical law

N midpoint directions and r steps per time unit give 4Nr cells. A half-flight is an exact row permutation by 2j+1−N cells. The discrete angular polynomial subtracts its small mean 1/N². The local solve uses implicit midpoint. Each trial axis gives a skew linear system with an explicit solution. The code iterates only the two midpoint coordinates that set the axis and fails on nonconvergence. Another half-flight completes the step. The quadratic balance is preserved to the accuracy of the solve. We claim no exact preservation of phase volume by the discretization.

Changing the number of directions and the step independently exposes coarse-grid returns. The [reversal test](convergence.csv) flips the motion at two, flies back the same duration and flips again. The largest state error is 2.23 × 10⁻¹⁶ or less. This deliberate intervention plays no part in the spontaneous trials. See [numerical limits](ACCURACY.md).
