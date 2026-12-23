# One of these waves has done a job

[Scrub the two histories](index.html#press) · [Selection record](EMPTY.md) · [Press design](PRESS.md) · [Rust](../../research/aether-ebb/src/press.rs)

One wave paid a receiver. The other supplied no work at all. At time four they have the same velocity at every phase and the pressure has fallen away. A listener who arrives then can inspect the entire light for the rest of time.

## The press

Put the [mill](MILL.md) at every shock. Excess power `(J³−g³)₊/12` now lifts a spring. Each completed stroke spends price p and releases one `W`. Keep the fractional stroke under continuous pressure, even across a bend of the drawing. When pressure drops to the threshold, release the unused energy as heat. At a physical merger unload all incident springs. Let a coincident finite payment go first. A new shock starts with an empty spring. No time signal operates the device. No spring can use a neighbour’s balance.

The [tests](../../research/aether-ebb/tests/press.rs) compare the continuous pressure law with the [field without a first productive event](SCALES.md#what-if-even-useful-work-has-no-first-onset). At price 0.01 the general solver on 8, 16 and 20 levels and the independent infinite sum all give the same seven strokes within 10⁻¹² in time. This instrument trades the perfect hold of the [clock](CLOCKS.md) for a memory that lasts only under pressure.

## What was selected

The positive half of each wave has six knots one unit apart. Extend by odd reflection to a period of ten.

```text
phase   0  1  2  3  4  5   6   7   8   9
A       0  1  2  3  1  0  −1  −3  −2  −1
B       0  1  3  2  1  0  −1  −2  −3  −1
```

Reversing the graph between one and four preserves its velocity distribution. In each case the initial momentum is zero and the energy is 41/3. We chose these two profiles and the threshold **after** an exploratory calculation. The following expressions allow direct checks without the search.

### Wave A

At t = 1/2 the two slopes of −2 focus. On the positive half a shock moves towards five. On one side the incident labels are on the initial rise of slope one. On the other they belong to the fall of slope −1 into five. The primitive at five is seven. Equality of the two minimized actions gives

```text
x²/[2(1+t)] = 7 − (5−x)²/[2(1−t)]
x = (5/2)(1+t) + √[3(1−t²)/4].
```

The shock begins at 4.5. It meets its reflection at five at `t=11/14`. Until then either shock connects velocities of one sign. Neither jump can exceed three. The single shock at contact has jump `10/(1+t)=28/5`. It only fades from then on.

### Wave B

The central fall of slope −1 focuses at one. At that instant a single shock of jump six appears at five. The velocity in the positive half until four is

```text
u = x/(1+t)           from zero to 1+t
u = (2x−1)/(1+2t)     from 1+t to five.
```

The shock has jump `18/(1+2t)`. At four the second interval disappears. In both histories for every `t ≥ 4` the whole profile is now `u=x/(1+t)` on (−5,5) with a single downward jump across the cut. At four there is still 5/3 of optical energy.

The [measurements](union.csv) restore a common phase origin and compare 257 points at 18 dates. At four even the two complete arrays of widths and traces agree exactly. Later cuts evaluated afresh from their different launches can differ by a rounding step. The largest sampled difference at and after four is less than 3 × 10⁻¹⁶. The equality in the continuum follows from the two formulae. In the row for 11/14 the two shocks in A are still recorded separately. The computed merger rounds one step later.

## A job at positive cost

Take g = 23/4, between the two peak jumps. Only B moves a spring. Its active interval runs from one to 49/46. Integrate the excess of the equal-slope shock to that finite closure. With starting jump J and expansion m on both sides the result is

```text
work = (J−g)²(J+2g)/(24m) = 35/512       for J=6 and m=2/3.
```

A price of 1/16 buys one stamp at about **1.04573572**. The remaining 3/512 becomes heat. At exactly 35/512 the stamp arrives at closure. Increase the price by one binary64 step and the entire stroke is lost. [Forty measurements](stamps.csv) include lower pressures that allow both histories to pay and higher pressures at which neither can. The press does not give a universal one-stroke guarantee.

```sh
bin=target/release/ebb
"$bin" press 5.75 0.0625 10 0 1 2 3 1 0 -1 -3 -2 -1
"$bin" press 5.75 0.0625 10 0 1 3 2 1 0 -1 -2 -3 -1
```

The first command emits nothing. The second emits `W`. The wire carries no signature of A or B.

## Where could a receipt survive?

The [process harness](../../research/aether-ebb/examples/clients.rs) starts two independent copies of `ebb standby never`. One receives every job. The other hears the continuation from time four. All springs in this test have already unloaded, so the latter can be computed directly from the late field. Neither process is told the cut. No more stamps arrive.

Now the laboratory repeats the initial preparation separately and appends every resulting stroke to each open pipe. For B at price 1/16, the first process replies `original` then `duplicate`. The second replies `original` just once. [Compare all eight runs](receipts.csv). The duplicate judgement is a one-job convention. The new illumination is a deliberate intervention. Nothing in the late light spontaneously repeated the input.

The two worlds have different heat accounts by exactly the work that left. The receiver can have a record. We have identified what the optical state alone has lost. No claim of complete physical erasure follows.

The converse limit is sharp in this model. A closed optical field cannot return to any previous shape, even up to phase translation, across an interval of **positive** dissipation. Its energy would have to be equal. Two distinct histories can end in precisely the same motion. A single history that did work cannot get its own old light back for free.
