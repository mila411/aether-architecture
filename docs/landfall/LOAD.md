# Landfall · A job with no destination

[Open the instrument](index.html#five) · [Design](BUILD.md) · [The closed version](SURPLUS.md)

Take light that a vanished encounter left in motion. Use a fresh unit front to expose a relation of phase. When the signs agree, let the light keep moving. When they oppose, let exactly one new overlap pay in the direction of the old motion. Every encounter uses the same [law](FIELD.md). No recipient has to be available before the flash. None has to survive to inhibit the next one.

The output is an act, or the continued absence of one. There is no clock by which a client can declare silence final.

## Why the simplest preparation works

Take `n` old amplitudes all equal to `c = 0.4`. Sign reversal of the entire material gives the opposite example. The old light can mix indefinitely without work since every reflection fixes a constant vector. Add one unit front.

For a pool of size `N` let `m` be the mean and `d² = Σ(xᵢ − m)²`. Until a stroke both quantities are conserved. Projecting a unit coordinate vector perpendicular to the constant vector gives the bound

```text
max |xᵢ| ≤ |m| + √(1 − 1/N) d
```

With an aligned unit front, the bound equals one. The first threshold exceeds one. This proves silence at every future opportunity in exact arithmetic. If a zero disappears, the same bound still applies by padding with inert zeros in the proof.

With the opposite flash the first quartet containing it is `(−1, c, c, c)`. Its emerging velocities are `(1.1, −0.3, −0.3, −0.3)`. One mode pays 17/16 positively. It falls short of a whole turn. The total available energy was `1 + n c²`. Up to seven old fronts this is less than twice the price. Once the stroke occurs the *entire* remaining field cannot pay again, anywhere. There is no latch. A schedule that excludes the new front can still postpone the stroke indefinitely.

The [first preparation](../../research/aether-landfall/src/optics.rs) uses the inverse reflection to set one pre-payment velocity to `√(17/16 + c²)`. The others are `c`. This pays once and leaves four equal carriers within roundoff. With five to seven we explicitly add coherent companions. Eight uses two paid preparations. The seven-front trials perturb the first residual by 0.001. The ideal seven-front energy is 2.12 against a two-stroke cost of 2.125.

## How far can the light move from this example?

Products of unloaded reflections preserve Euclidean norm. Compare a perturbed field with the ideal field along the same opportunities. Any one component can change by at most the initial error norm, including flash error. The [first bounds](bounds.csv) use this conservative radius before the opposed encounter, after it and for the total energy. They also evaluate every first triple. With a uniform four-front preparation and unit flash, the inequalities for a definite first response and insufficient total energy for a second are

```text
(2√W − 1)/3 ≤ c < √((2W − 1)/4)     with W = 17/16
```

For the [closed preparation](SURPLUS.md) use a sharper sufficient test. With `n` old fronts of positive mean `m` and spread `d`, require all four conditions below.

1. `m − √(1−1/n) d > 0`. The old light stays positive under all unloaded mixing.
2. The upper bound for the old light together with a positive unit is below `√W`. This also prevents any old meeting from paying before the flash.
3. `(1 + 3m − √(3−9/n) d)/2 ≥ √W`. This bounds the speed in the opposed flash mode from below for **every** choice of three old fronts. The coefficient comes from projecting the three-entry indicator perpendicular to the constant vector.
4. `1 + Σxᵢ² < 2W`. The whole field can afford at most one new stroke.

These conditions apply at a selected cut. They need no forecast of the future encounters, provided the flash eventually participates. They are sufficient only. A finite pair of successful trials can lie outside them. We evaluate the inequalities numerically and prove their implications over real numbers. We make no assertion about arbitrarily long floating-point trajectories.

## How the guarantee breaks

* **A second payment.** Eight old fronts admit another 0.16 of energy. After an opposed encounter the field has 1.2175 left. [Enumerate](paths.csv) the next four draws from nine entries, conditioned on that first participation with ideal carriers. No second act occurs in the first three. In the fourth, 13,500 of 252,047,376 ordered draw histories give a second positive act. The [five-meeting witness](breaks.csv) uses actual light from two preparations as well. In 256 trials with no prior stirring and 256 later opportunities, 27 repeat under uniform sampling and 233 under energy-weighted sampling. These are different opportunity laws. [Uniform trials](loads.csv) · [Active trials](drift.csv)
* **One vacancy.** In the five-entry control an aligned flash and three 0.4 fronts leave `(0.1, 0.7, 0.7, 0.7)` and an unselected 0.4. The strongest next speed is one. Add a sixth entry of zero energy. Let it meet the three 0.7 fronts. It reaches **1.05** and pays. The [two chosen paths](breaks.csv) agree completely through the first meeting. With this vacancy all 256 immediate uniform trials eventually pay within 256 meetings. Without it none does.
* **One almost empty front.** Under the active law a zero cannot join. The same 256 immediate trials are silent. Add a front of amplitude 0.01 and 19 pay. At 0.001 none of those trials pays. The [specific two-step path](faint.csv) still has positive probability near 5.35 × 10⁻⁶ there. On the second meeting its candidate speed is `(2.1 − ε)/2`. At 0.039 the chosen path misses. This is a path condition, with other encounters still possible.
* **A false history.** [Flip the sign](loads.csv) of just the exceptional residual, keeping all intensities fixed. An aligned question now acts in all 256 immediate trials. Four ordinary 0.4 inputs prepared independently can also take the place of the paid history and give the intended behaviour. An operation on present phase cannot tell us how that phase came to be.

## A complete old turn as supplier

The first prepared source paid without completing a turn. [Connect the actual earlier observer](INHERIT.md) to a collector instead. Split its bright output into four and take the three forward branches. Disperse each twice. In each branch keep the four paths with equal successive port indices. Each selected path has either two sign reversals or none. Combine the corresponding three paths against one dark input and keep that fourth exit. The [collector](../../research/aether-landfall/src/collector.rs) uses fixed paths without inspecting their signs. It produces four equal signed amplitudes `3√(4−F)/16` with an old completion load `F`. Each of the unused optical exits has a destination in the [account](collector.csv).

With no completion charge, only **0.5625 of 4.1875** units of released energy enter the working field. The other **3.625** leave through 52 outlets. In the first 128 trials under each sign the selected outputs give the intended behaviour. Return just the three weak quarters. Every aligned trial pays. Return all 56 outputs. **All 128 trials of each sign now pay more than once.** Allow 16 opportunities even before the flash and 65 of 128 preparations already act. [All transfers](transfer.csv)

The direct opposed opportunity fails at 29/64 in the price scan. Enumerating every active choice on the next four five-front meetings gives a chance of about 0.000363 for first work at the fourth at that price. At 32/64, 12 of 128 sampled runs pay within 64 opportunities. The same physical system can miss the immediate action and still leave a job for a later meeting. [First work by opportunity](delayed.csv)

The collector demands both an optical arrangement and a drain. The next design [keeps all the light](SURPLUS.md).
