# One blank must pass both tests

[Murmur](README.md) · [Inspect the difference](index.html#double) · [Rust experiment](../../research/aether-murmur/examples/murmur_double.rs) · [Independent replay](../../tools/murmur/replay.rs)

It is easy to change the subject in the middle of the experiment. Show a blank with a good record. Show another blank that did the work. Let the reader supply the missing continuity.

Here we keep the same initial state from the first reading until the last receiver has left. This was an additional test after seeing [the separate examples](EQUILIBRIUM.md).

## First keep the 144 matches

Return to the 11 Whole, 64 Seated and 69 Bath preparations that agreed with all 41 pairs of signs. Fit both output masses **at release**. Check the first 41 pairs again, then follow each copy through 128. No selection on its later behaviour is allowed.

| Reading and output | Trials |
|---|---:|
| All earlier pairs preserved with the masses present | 144 |
| Neither receiver touched | 142 |
| Negative alone touched | 1 |
| Positive alone touched | 1 |
| Both touched | 0 |

The two small contacts were Bath seeds 415 and 406 respectively, under the conditional draw for two positive readings at 10. Neither mass was beyond reach at 128. [Every continuation](sequence.csv) is keyed to [the original draw](matches.csv). In this set requiring both departures rejected every imitation. That is a useful observation. It leaves a question of principle open.

## Then choose a second state deliberately

Let $x$ be the internal motion remaining from like ends cleared at age 32. We want another state $y$ at exactly the same energy, with a still road, hand and load. Even the global energy-coordinate dot product with $x$ should vanish. Can the observer find the difference by measuring its own displacement **and velocity**, or by letting two actual masses leave?

Use the free response at a middle date to construct a trial subspace. The following numerical choices were made in exploration. The basis is a way to propose a state. The **forward loaded simulation** is the test.

1. Start with the four unit vectors of the load and hand, speeds included. Apply the free adjoint $U^\top$ to the last vector, remove the existing basis twice by modified Gram–Schmidt and normalize. Append 128 such directions.
2. Treat these 132 directions as readings at time 8. Pull each back eight units to release. Orthonormalize them and add the 16 unit vectors of the visible road outside the instruments. Call the resulting 148-dimensional projection $P$. The remaining four visible coordinates are checked at the end.
3. Decompose $x=s+r$ with $s=Px$. Write $c=\lVert s\rVert^2/\lVert x\rVert^2=0.440226249851$. Because $c<1/2$, we can keep the same projection, the same energy and impose orthogonality to $x$.

In detail, take $a=c/(1-c)$ and choose $u$ perpendicular to the basis and $r$. Use the residual of an ordinary Whole draw with seed zero to fix its direction. Choose its length and form

$$
\lVert u\rVert^2=(1-a^2)\lVert r\rVert^2,\qquad y=s-ar+u.
$$

Then $\langle x,y\rangle=\lVert s\rVert^2-a\lVert r\rVert^2=0$ and $\lVert y\rVert=\lVert x\rVert$. Check that the visible residue is below $10^{-11}$ in each coordinate before clearing it. Recheck the energy and overlap afterwards. The measured cosine was $-1.43\times10^{-15}$.

**This is a constructed state.** The bench used the written past to find it. Orthogonal vectors can share an entire observable projection. They need not be statistically independent. We give both [initial arrays](initial.csv) so the calculation can be tested without the construction or the original light. None of the search or projection is present during motion.

## The two loaded futures

Track the largest absolute difference $D$ among the hand extension, its mass-scaled speed, the load extension and its mass-scaled speed. Track separately the largest difference in the two receiver kinetic energies. Both chambers have two cold receivers at 1.5 from release.

| Event | Tick at 32 steps per unit | Time |
|---|---:|---:|
| Negative receiver touched in both | 419 | 13.09375 |
| Positive receiver touched in both | 500 | 15.625 |
| End of close comparison | 576 | 18 |
| First $D>10^{-9}$ | 715 | 22.34375 |
| First $D>10^{-6}$ | 750 | 23.4375 |
| First $D>0.01$ | 816 | 25.5 |
| First unequal pair of ternary signs | 905 | 28.28125 |

Through 18 the largest local difference was $6.89\times10^{-15}$ or less, and the largest work difference was below $7\times10^{-16}$. Each chamber had delivered 0.030677093241 to the negative body and 0.114858978374 to the positive one by then. Both bodies eventually escaped reach in both runs. At tick 905 one hand read −0.991270 and the other −1.079687. The first lies inside the dead band. The second has made a negative mark. [Read all four coordinates and both energies](double.csv)

The four dates of disagreement refer to the laboratory comparing **two** worlds. A single observer cannot take their difference. A stored word, a calibration curve or a tolerance would have to come from somewhere.

## Keep the states or rebuild the states

The projection is adapted to one discrete evolution. Here are maxima of $D$ through 18 from [the precision controls](precision.csv). Every column has the same apparatus and end date. The first two reuse both original arrays. The last repeats the light, clearing and construction at the new rate.

| Steps per unit | Original pair | Original pair, opposite update order | New pair at this rate |
|---:|---:|---:|---:|
| 32 | 6.88 × 10⁻¹⁵ | 9.51 × 10⁻⁴ | Same as first column |
| 64 | 7.87 × 10⁻⁴ | 9.38 × 10⁻⁴ | 1.20 × 10⁻¹⁴ |
| 128 | 9.84 × 10⁻⁴ | 1.02 × 10⁻³ | 1.49 × 10⁻¹⁴ |
| 256 | 1.03 × 10⁻³ | 1.04 × 10⁻³ | 3.31 × 10⁻¹⁴ |

First contact ticks within each pair still agree in all these comparisons. A rotation of the second initial state by $10^{-6}$ radians towards the first gives a largest gap of $4.99\times10^{-6}$ through 18. At $10^{-3}$ radians a disagreement in signs already occurs at tick 319, yet the first contacts keep their dates. At 0.1 radians even the dates change.

There are three distinct claims. The selected blanks show finite **signed** overlap with equilibrium. The constructed pair demonstrates what a specific finite-resolution local measurement can miss, including paid work. The refinement controls expose dependence on the calculator. Near-roundoff agreement establishes neither identical real trajectories nor a frequency for spontaneous imitation. There is no conclusion of universal unobservability.
