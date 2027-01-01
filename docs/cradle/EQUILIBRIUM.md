# What a cold receiver gave away

[Cradle](README.md) · [Port replay](index.html#port) · [Matched copies](index.html#effect) · [Generator](../../research/aether-cradle/examples/cradle_population.rs)

A cold receiver can give nothing back **on balance since release**. Its energy at release is zero and its energy at the end cannot be negative. In a warm line, even without writing, both cold receivers together gained energy in **65,536 of 65,536** trials by time 10. A positive balance had been an exceptionally cheap receipt.

## Equilibrium before the light

Take `d = 468` energy coordinates, or 470 with the third body attached. Draw a direction uniformly on the sphere of squared radius `2E` with `E = 20`. A polar normal generator and normalization in [lab.rs](../../research/aether-cradle/src/lab.rs) implement the draw. Seeds start at zero. The generator never runs during motion. Springs and speeds, including the attachments and receivers, all have the same mean energy `E/d`. The invariant law is microcanonical. A single cold receiver on a warm line violates it.

For the linear machine every tick `T` is orthogonal. If `J` reverses velocities, `JTJ = T⁻¹`. The map `x → J Tⁿ x` preserves the warm law and interchanges the beginning and end of each receiver account. Thus the entire fixed-window work distribution at equilibrium is symmetric, even for a short window. This argument uses the reverse schedule when the order varies. The thermal ensemble alone needs no writing to produce either sign.

For a rank-four receiver projection `P` write `P_t = (Tᵗ)ᵀ P Tᵗ`, with `t` measured in ticks. The second moment of the warm state is `(2E/d)I`. For the random difference `W = xᵀ(P_b − P_a)x / 2`, the spherical fourth moment gives

~~~text
mean W = 0
sd W   = 2E sqrt((4 − tr(P_a P_b)) / (d(d+2)))
~~~

Indeed, `tr(P_b − P_a) = 0`, the trace of its square is `2(4 − tr(P_a P_b))` and the fourth moments of a uniform unit vector are the three pairings divided by `d(d+2)`. The predicted spread for the blank at 10 is 0.0593625. The measured **standard error of the mean** is 0.0002332.

For the deliberately cold intervention erase the four receiver components and normalize the remainder back to E. At t, mean receiver energy becomes `E (4 − tr(P_0 P_t)) / (d − 4)`. This predicts +0.0208814 at 10 with no optical input.

## Writing into moving light

The unit launch direction `e` lives in the momenta of A and C. Like signs use `(1,1)/√2`, opposite signs use `(1,−1)/√2`, a left launch uses `(1,0)`. For `b = x·e`, a velocity boost of amplitude `a` costs `a b + a²/2`.

- **Exact dose D > 0.** The bench measures b and sets `a = √(b²+2D) − b`. This fixes a positive final component even when b was negative. In the weak-dose limit that sign choice can still reverse a velocity. For D = 0 the code leaves x untouched.
- **Fixed impulse.** Set `a = √(2D)`. The actual price is `D + b√(2D)`. At low dose the launch can take energy back. [Thirty-two copies per preparation](copies.csv) retain both price and result.
- **Equal total energy.** Draw the blank at E = 40 by scaling the warm direction. It has the same total energy as the main exact writing and no preference for a mode.

The exact boost increases the second moment along e by `2D`. The cross terms with the orthogonal space vanish by reflection in that space. The fixed impulse has the same uncentred second moment after averaging. The resulting mean work in an intact chamber is

~~~text
D ( ||P Tᵇ e||² − ||P Tᵃ e||² )
~~~

Add the cold background term where applicable. The [population solver](../../research/aether-cradle/examples/cradle_population.rs) moves four receiver rows backward once per date. The [independent check](../../tools/cradle/theory.rs) launches material directions forward. Both methods rely on linearity.

## What changed because of the writing?

Use `Δ = W_written − W_matched`, the difference between two chambers with the same thermal draw before the boost. Only the laboratory can keep both. On the same 65,536 warm directions, from release through time 10,

| Preparation | Mean W | Predicted | Standard error | W > 0 | W < 0 |
|---|---:|---:|---:|---:|---:|
| Unwritten | +0.000156 | 0 | 0.000233 | 32,784 | 32,752 |
| Unwritten at 40 | +0.000312 | 0 | 0.000466 | 32,784 | 32,752 |
| Opposite, 20 | +0.000156 | 0 | 0.000233 | 32,784 | 32,752 |
| Like, 20 | +0.053036 | +0.053265 | 0.000439 | 45,253 | 20,283 |
| Left, 20 | +0.026525 | +0.026633 | 0.000351 | 40,377 | 25,159 |
| Fixed like, nominal 20 | +0.053039 | +0.053265 | 0.000439 | 45,246 | 20,290 |
| Like, 0.02 | +0.000188 | +0.000053 | 0.000233 | 32,780 | 32,756 |
| Cold receivers only, no writing | +0.020883 | +0.020881 | 0.000086 | 65,536 | 0 |

For like light at 20 the **paired effect** is +0.052880 with standard error 0.000374. In 5,283 cases the light helped and the receivers still paid. In 4,005 it hindered and they still gained. There were 19,804 changes from paying to gaining and 7,335 in the other direction. In 14,292 cases even the sign of the combined kinetic change disagreed with W. The springs carried the difference.

The opposite writing excites an antisymmetric motion. In a symmetric **linear** line, reflection fixes the central readings and negates the antisymmetric contribution, forcing that contribution to zero at every tick. This holds on top of a warm trajectory. Shorten C from 72 to 64. By 64 the mean W from the opposite preparation is +0.080308, against +0.010885 for like. [Local nonlinearity](MIXING.md) attacks the addition step separately.

## What can the past still pay?

**Leave the machine alone.** Count work starting at age 32, after the release. No second light arrives. For the like writing, mean W through age 64 is **−0.020505**. Through age 128 it is **+0.042779**. The corresponding paired effects are −0.020407 and +0.042555. Both directions remain possible without changing a single spring. These windows overlap.

**Intervene at 32.** In a second test let H keep only the 444 internal coordinates. Compare the untouched warm state `Tⁿx` with `Tⁿx + √(2D) H Tⁿe`, where n is 32 time units in ticks. Thus every visible coordinate, including both receivers and their links, starts the read with exactly the same motion as in the blank. The operator must know the prepared signal. The price of this projection is recorded as signed energy removed. The bench performs this reset. Dates below restart at the cut.

In seed 0 the initial impulse cost 20.295293. The operator removed 0.820169 and retained an excess of 19.475124. At 10 the receiving pair had gained 0.203216 against 0.021319 in the aged blank. Across 65,536 draws the mean retained excess was 19.524350. Mean W was +0.093168, predicted +0.092298. The paired effect was +0.093396 with standard error 0.000492. The receivers were still net payers in **15,488** cases.

The two experiments answer different questions. The first shows late transfer on an undisturbed path. The second isolates what can be paid by the interior. Neither gives the observer an unwritten copy.

[All means and counts](population.csv) · [Work histograms](distribution.csv) · [Timing, doses and column definitions](TABLES.md)
