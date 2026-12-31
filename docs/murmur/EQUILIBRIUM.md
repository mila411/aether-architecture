# A chamber with no writer

[Murmur](README.md) · [Twins](index.html#twins) · [Odds](index.html#odds) · [Geometry](../../research/aether-murmur/src/shell.rs) · [Selected trials](../../research/aether-murmur/examples/angles/mod.rs)

A recovered mark can be evidence for a former light. How much evidence depends on the population of unwritten chambers, on when we look and on what we count.

## What stays in equilibrium?

Take $E_*=19.688329466566$, the remaining energy in the like experiment after clearing at 32. Sample directions uniformly on a sphere of radius $R=\sqrt{2E_*}$ in [energy coordinates](MODEL.md). The three laws differ only in the coordinates available at preparation.

| Law | Dimensions | At release |
|---|---:|---|
| Whole | 464 | The two instruments, both arms and all branches participate. |
| Seated | 460 | Both instruments have zero extension and speed. Motion may remain on the road. |
| Bath | 444 | All ten visible pairs are exactly zero. |

For **Whole** the orthogonal map of the free chamber preserves the uniform measure. The mean energy per pair is $2E_*/464$ and every coordinate has that same second moment. This is microcanonical equilibrium of the free discrete model. It requires no assumption that a single writing explores its energy sphere. A finite harmonic network can keep correlations indefinitely.

The last two laws are preparations on lower-dimensional spheres. Exact rest has probability zero under Whole. A warm internal field against a cold road can release energy on average. A flat list of equal energies with a chosen phase is yet another preparation. Installing two stationary output masses also supplies a special initial condition. None of the loaded ensembles here is an equilibrium of the enlarged apparatus.

We use one stream per seed for directions, with a polar Gaussian transform and a radial normalization. Nothing is sampled after launch. The different energies in [the survey](survey.csv) reuse directions. The three populations use overlapping streams. Treat the finite counts as reproducible numerical observations, including the zeros.

## What a short record can say

For a spring reading $s$, record $+$ for $s\ge1$, $-$ for $s\le-1$ and a dot between them. Take both signs every quarter unit, including zero. For the post-cut writing the word to time 10 is

~~~text
time          0 through 7.75    8 through 9.75    10
pairs               32                 8            1
hand                 .                 +            +
load                 .                 .            +
~~~

We asked for **both positive at 10** and drew 512 preparations from that conditional law for each sphere. Only afterwards did we compare the previous forty pairs. The date and resolution come from the bench. No spring can store its own 41-frame history.

| Law | Probability of ++ at 10 | Full prefix matches out of 512 selected | First matching seed | First disagreement if we continue that seed |
|---|---:|---:|---:|---:|
| Whole | 6.59265 × 10⁻⁸ | 11 | 42 | 10.25 |
| Seated | 3.28408 × 10⁻¹⁰ | 64 | 15 | 11 |
| Bath | 1.51069 × 10⁻¹¹ | 69 | 5 | 10.5 |

The second column is numerical quadrature of the two-cap event below. The third counts matches **among selected draws only**. Conditional seed 42 uses a different generator from ordinary Whole seed 42. [All prefixes](matches.csv) · [Extended trajectories](episodes.csv)

The closest approach to either threshold in these four 41-pair films is greater than 0.006. Since each free response row has norm one, perturbations of norm below 0.006 preserve every sign in these examples. Their neighbourhoods on the respective spheres have positive measure. This is a finite-resolution ambiguity. At 10 the first Whole match has extensions 1.015772 and 1.050394, while the writing has 1.096481 and 1.017394. A more precise measurement can reject this example. A later mark can too.

## Read between the marks

Can a faster observer reject **these same** matches? Keep every initial state and all the updates. Change only the interval at which the laboratory looks. The [short Rust example](../../research/aether-murmur/examples/murmur_twins.rs) makes the conditional draws again, screens them at eight-tick intervals and follows the survivors forward. Through time 10 we obtain

| Population, 512 conditioned draws each | Every 8 ticks, 41 pairs | Every 4, 81 pairs | Every 2, 161 pairs | Every tick, 321 pairs |
|---|---:|---:|---:|---:|
| Whole | 11 | 3 | 3 | 2 |
| Seated | 64 | 24 | 6 | 3 |
| Bath | 69 | 23 | 5 | 3 |

The illustrated Whole seed 42 disagrees as early as 7.8125 when read on every tick. **Two other Whole draws survive every tick.** For seed 179 the first different pair comes at tick 333, time 10.40625. For seed 279 it comes at tick 331, time 10.34375. Through 10 the smaller distance to either threshold across both films is at least 0.0000679. Thus the agreement tolerates a nonzero change of the initial conditions even at this finer sampling. It is still an agreement of three-valued marks.

The surviving Seated seeds and first unequal ticks are 79 at 326, 331 at 325 and 503 at 327. For Bath they are 13 at 324, 69 at 333 and 382 at 333. All eight retained their agreement when the [independent implementation](../../tools/murmur/replay.rs) fitted moving receivers from release and checked every tick. None of the eight touched a receiver through 128. These observations concern the **same** 144 [matching trajectories](sequence.csv). They add no independent draws to the sample.

~~~sh
cargo run --release --offline --locked -p aether-murmur -j 1 --example murmur_twins
~~~

## How often could a blank write that whole word?

In the free Whole ensemble, let $W$ be that particular sequence of 41 sign pairs starting at a specified sample. Let $J$ be its last pair, $++$. Since every $W$ ends in $J$,

$$
\Pr(W)=\Pr(J)\Pr(W\mid J).
$$

The integral gives $\Pr(J)=6.59265\times 10^{-8}$. Multiplying by the conditional fraction $11/512$ estimates $\Pr(W)$ at **$1.42\times10^{-9}$ per specified start**. The nominal sampling error of that estimate is about $4.22\times10^{-10}$ (one standard error using $p_J\sqrt{f(1-f)/512}$ for $f=11/512$ under independent draws). There were only eleven matches. This is a conditional Monte Carlo estimate, with no direct observation of that frequency in the ordinary trials. The chance that a particular past occurred given a record would also require a law for how histories are prepared.

Now remove the appointment. Over 513 samples there are 473 possible starts. Stationarity gives the same word probability at each. Even without the conditional experiment, the chance of **any** match in this window is at most $473\Pr(J)$, about $3.12\times10^{-5}$ by numerical integration. This conservative bound counts every qualifying last pair, regardless of what came before. There is no assumption that the windows are independent. Seated and Bath do not remain in their initial distributions, so this multiplication is specific to Whole. Searching the records is an operation of the bench.

## An ordinary wait

In a separate run take seeds 0 through 16,383 with **no selection**. Each trial has 513 dates over $[0,128]$. Count preparations with at least one mark of either sign. For a second mark require quiet energy at most 0.005 on that pair in between and a return of its first sign.

| Law | Hand at 10 | Hand ever | Hand again | Load at 10 | Load ever | Load again |
|---|---:|---:|---:|---:|---:|---:|
| Whole | 12 | 396 | 33 | 15 | 700 | 109 |
| Seated | 7 | 216 | 10 | 1 | 307 | 50 |
| Bath | 3 | 204 | 13 | 0 | 269 | 52 |

In Whole, 858 hands and 915 loads were already quiet at the first sample. Of these, 15 hands and 18 loads later reached a mark. Under Bath the visible state is exactly still and **204 hands begin a record in the absence of any writer**. For the Whole load, extending the wait from 8 to 32, 64 and 128 raises the count from 81 to 247, 431 and 700. Watching the same trajectory more often supplies correlated evidence.

## One date and a window

Pull the reading back to time zero and project onto the chosen subspace. Call the length $g$. For threshold $h>0$ write $a=h/(Rg)$ and $\nu=(d-2)/2$. In an orthonormal plane through this direction the angle is uniform and the squared radial fraction has survival function $(1-u)^\nu$ for $0\le u\le1$. This follows by taking the fraction of the total squared length in the first two of $d$ independent standard normal coordinates. For $g=0$ or $a\ge1$ the tail vanishes. Otherwise

$$
\Pr(|s|\ge h)=\frac{2}{\pi}\int_0^{\arccos a}
(1-a^2/\cos^2\phi)^\nu\,d\phi.
$$

For two **positive** readings use the plane of their projected rows, separated by angle $\theta$. Put $b=h/(Rg_2)$. Integrate over the intersection of $[-\arccos a,\arccos a]$ and $[\theta-\arccos b,\theta+\arccos b]$. The integrand is

$$
\frac{1}{2\pi}\left(1-\max\left\{
\frac{a^2}{\cos^2\phi},\frac{b^2}{\cos^2(\phi-\theta)}
\right\}\right)^\nu.
$$

The [conditional draw](../../research/aether-murmur/examples/angles/mod.rs) samples that angle by rejection, the radius from its truncated survival law and the orthogonal remainder uniformly. The [independent check](../../tools/murmur/probability.rs) integrates a one-coordinate density for the marginal and a full angular circle at time 10 for the joint probability. In Whole the two rows are orthogonal but finite total energy couples their tails.

For equal-norm unit rows in Whole, a new signed entry occurs when the later reading is over a threshold and the earlier one had a different symbol. At fixed radius each cap entering the new position sweeps an angular width limited by the smaller of the rotation angle and the cap diameter. Use the one-date integral with upper limit $\min(\theta/2,\arccos a)$ for the expected number of entries per jump. Include an initially occupied mark once. The expected count bounds the probability of any entry from above. This needs no independence assumption.

At $h=1$ the one-date tail is 0.000562157. The expected count through 128 is 0.110074 per load, compared with 1,922 entries across 16,384 ordinary trials. Only 700 distinct trials contain them. At $h=1.5$ sum over **all three local passes** per step. The numerical upper estimate for at least one free contact opportunity, including initial occupancy, is 0.0000691143. [One-date integrals](chances.csv) · [Window and contact bounds](bounds.csv)

## When a blank does work

The slider can be hit between recorded frames. In each eight-tick interval compare every free load substep row to the chord connecting the two stored endpoint rows. The projection coefficient is clipped to $[0,1]$. By Cauchy–Schwarz no intermediate absolute reading exceeds the larger absolute endpoint plus $R$ times the largest residual norm. Orthogonality makes that allowance the same in every interval. It is 0.069481353 here, including a numerical margin of $10^{-8}$. This is a floating-point screen. [Implementation](../../research/aether-murmur/examples/murmur_catches.rs)

Of the 16,384 ordinary preparations per law, this left one Whole, no Seated and two Bath candidates. Nobody started beyond the gap. Replaying all three with actual resistance gave

| Law and seed | Negative energy at 128 | Positive energy at 128 | Beyond reach by then |
|---|---:|---:|---|
| Whole 6699 | 0 | 0.000367415 | No |
| Bath 6982 | 0 | 0 | No |
| Bath 12748 | 0.004580069 | 0 | Negative |

Now select a **different** event on the unopposed load, $s(13.5)\le-1.5$ and $s(16.5)\ge1.5$. The same two-cap calculation uses a negated first row. Fit the cold masses at release, before either date, and replay each selected state with feedback.

| Law | Probability of selecting the free pair | Of 256 selected, both move | Also minus first | Also plus faster | Also both clear |
|---|---:|---:|---:|---:|---:|
| Whole | 2.78050 × 10⁻⁸ | 252 | 184 | 122 | 75 |
| Seated | 1.54853 × 10⁻⁹ | 254 | 250 | 177 | 106 |
| Bath | 4.71248 × 10⁻¹¹ | 256 | 256 | 210 | 112 |

Each column adds a requirement. These examples establish a way for a blank to deliver the same *kind* of two-part output. They do not measure how many unaided blanks do so. [Counts](screen.csv) · [Every candidate](strokes.csv) · [Free and loaded copies](copies.csv)

The two selections answer different questions. [Ask the very same state to pass both](DOUBLE.md).
