# Two kinds of darkness

[Cradle](README.md) · [Prediction before mixing](JOINTS.md) · [Compare the three laws](index.html#mix) · [Watch the loss](index.html#edge)

At zero background an opposite writing can leave the middle stationary. On a linear line that same writing can also be added to a moving background without changing the middle. Which of those statements survives a change in material?

## One unequal pair of stiffnesses

Replace one bond between the first and second internal masses at each end. Use a piecewise quadratic energy `k(r)r²/2` in the physical extension r. Both the energy and its first derivative join continuously at zero. On the left let k be 2 in compression and 8 in tension. On the right use the same spring or turn it around. A pair of ordinary 4/4 bonds tests the solver.

[Wave propagation through an elastically asymmetric architected material](https://comptes-rendus.academie-sciences.fr/mecanique/articles/10.5802/crmeca.100/) gives a physical example of different responses to tensile and compressive waves. The choice of two sites, the constants, the thermal preparation and the optical interpretation here are our own.

During one local move the moving mass is 1/4 and the other spring has stiffness 4. Their total extension s is fixed. For a region of constant k, put `c = 4s/(k+4)`, `ω = 2√(k+4)` and `v = dr/dt` at the beginning. The first positive crossing within the remaining time is found from

~~~text
r(t) = c + (r − c) cos(ωt) + (v/ω) sin(ωt)
u = tan(ωt/2)
(2c − r)u² + 2(v/ω)u + r = 0
~~~

The [solver](../../research/aether-cradle/src/joint.rs) carries the crossing speed into the next region and uses the remaining fraction of the move. A tangency changes no side. The [independent solver](../../tools/cradle/physical.rs) uses physical positions and bisection. These trajectories are marched individually. A superposition of impulse responses would already assume an answer.

## Warm the new law too

The scaled spring coordinate is `r√k`. Transforming the uniform energy shell in physical phase space to scaled coordinates weights each sign by `1/√k`. Keep the spherical magnitudes. For each asymmetric bond independently, assign positive extension with probability

~~~text
√k_compression / (√k_compression + √k_tension)
~~~

This gives 1/3 at A and 2/3 at a turned C. A 50–50 choice would prepare the wrong background. Each local flow conserves energy and preserves physical phase volume, including through the force-continuous join. The palindrome is reversible. The warm distribution is invariant. At the chosen date the turned unwritten mean W_F is +0.001198 with standard error 0.007147. This small sample alone could not establish equilibrium.

## Turn one bond over

With like bonds the apparatus has left–right reflection symmetry but the force law no longer changes sign under sign reversal. Cold opposite light now moves F. Turning C around gives a different symmetry, reflection **together with** sign reversal. It fixes a cold opposite launch and negates the motion at the centre. Thus the centre remains still. A general warm preparation lacks that symmetry. Subtracting the blank no longer gives an independent cold solution.

| End bonds | Cold opposite, peak E_F | Warm opposite, changed hand | Warm opposite, changed F | Warm relative push, changed F | Warm like, mean W_F at 98.1875 |
|---|---:|---:|---:|---:|---:|
| Ordinary | 0 | 0 | 0 | 0 | +1.269826 |
| Same way round | 0.001544 | 256 | 256 | 0 | +1.349355 |
| One turned | 0 | 256 | 256 | 0 | +1.284702 |

Each count is out of 256 pairs. For a change, require a difference above `10⁻⁸` in at least one local reading or scaled follower coordinate at a tick endpoint through 128. This test uses a comparison world. It gives no guarantee of detection by an uninformed observer in one world. In the turned experiment the opposite writing raises final W_F in 112 cases and lowers it in 144. The mean paired difference at 128 is −0.001744 with standard error 0.000555. These are exploratory comparisons across several conditions. No estimate of a thermalization time follows.

The rocking test has a different protection. The [midpoint](CRADLE.md#what-is-built) does not couple to the difference of identical receiver motions, whatever happens at the outer two bonds. [All warm counts](mixtures.csv) · [Cold and warm variants](joints.csv) · [Sampled coordinates](mixing.csv)

## A missing receipt with positive work

The first 256 turned pairs had **10** unwritten springs reach the mark, **9** with opposite light, no additions and one loss. Follow that loss, seed 159. Keep the stiffness and mark chosen before the change of material. At time 22.71875, tick 727, read all chambers together.

| Preparation | Scaled f at tick 727 | W_F at tick 727 | First mark | Largest absolute f through 128 |
|---|---:|---:|---:|---:|
| No light | +1.001560 | +0.442137 | 727 | 1.002239 |
| Opposite | +0.996966 | +0.438473 | None | 0.997237 |
| Opposite, signs reversed | +1.012912 | +0.452494 | 724 | 1.014350 |
| Like | +1.490324 | +1.120947 | 260 | 2.185532 |

Check [the crossing](edge.csv) and [peak times](refinement.csv) separately. With opposite light the payment is smaller by about 0.003665. The mark disappears for the entire window. Positive work at the unwritten crossing survives. By 128 both the blank and opposite accounts are negative (−0.029236 and −0.030573). A receipt would have had to say **when** it was issued.

Repeat that preparation at 16, 32, 64, 128, 256 and 512 ticks per unit in both orders. Eleven of the twelve comparisons lose the mark. At 16 with the probe first, even the blank misses (0.997648). With the hand first at 512 the peaks are 1.002229 and 0.997225. The comparison survives all the finer grids tested. Nothing here establishes a continuum crossing theorem.

In the [next block](search.csv) of seeds 256 through 511, one more mark disappears and none is added. This time the blank reaches the negative side. In seed 402 its extremum is −1.007059 against −0.994782. At tick 3,102 the two W_F values are +0.508203 and +0.494507. Two selected losses in these finite blocks establish examples. They are poor evidence for a general loss rate or a preferred direction of mixing.

~~~sh
cargo run --release --offline --locked -p aether-cradle -j 1 -- edge 159
cargo run --release --offline --locked -p aether-cradle -j 1 -- edge 159 16 probe
cargo run --release --offline --locked -p aether-cradle -j 1 -- edge 402
~~~

The next physical expense is still outstanding. Who touched the spring long enough to remember its first crossing?
