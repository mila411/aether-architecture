# How the machine invented a future

[Reproduction](README.md) · [Field equations](FIELD.md) · [Independent checks](../../tools/check_ebb.rs)

Several versions of this experiment found plausible late events that the equation did not have. Others gave up before a finite one. The links below identify executable snapshots in the history. All numerical statements here refer to the archived inputs and the reference build.

## Two calculations of the same motion

[Flight](../../research/aether-ebb/src/field.rs) moves the current field to its next change. It discards the old cut. The [other solver](../../research/aether-ebb/examples/action.rs) fixes a cut and starts from the launch each time. Let μ = M/L and let Φ be the periodic primitive of `u₀−μ`. At positive t put `q=(x−μt) mod L`. Use the action form of the [entropy solution](FIELD.md#a-candidate-law).

```text
minimize over a     Φ(a) + (q−a)²/(2t)
velocity at x       μ + (q−a)/t.
```

For each initial segment check both endpoints and any interior quadratic minimum. For every label there is a nearest representative among three adjacent periods. For a tie there can be two traces. The external comparison follows the moving cut separately and samples away from intended ties. There are 193 probes at 13 dates on each of eleven shapes, **27,599** comparisons. The largest absolute velocity discrepancy is 1.144 × 10⁻¹³ rounded up. This gives no uniform bound next to a discontinuity. [Errors](action.csv) · [Independent bounds on motion and peak](budgets.csv)

## A false end of time

The [first census](https://github.com/mila411/aether-architecture/tree/b312eec17a7a28dbef8eee680c6310b1a7827968) ran all 6,561 sequences of eight velocities in {−1,0,1} on period six. Of these, 184 failed a balance, 24 lost the whole period and 16 produced invalid affine data. A supposed crossing more than 10¹⁷ units away led to the [first correction](FORK.md).

Every absolute minimum of Φ continues to minimize the action strictly at its own phase for finite t. Adjacent material on each incident side survives. In this piecewise affine model the local action at the minimum has the strictly convex distance term, while distant competitors have strictly positive cost there. Conversely, a closed segment missing all minima has a positive gap. At any phase a nearest lift of a minimum costs at most `L²/(8t)` above the minimum. Eventually that segment can no longer supply any label.

The [integer check](../../research/aether-ebb/src/minima.rs) counts **closed affine pieces** touching the minimum set. A single minimum can touch two pieces. Count surviving shocks separately. Binary64 widths and velocities admit integer units up to a power of two. Reduce common factors and compare rational heights with checked integers. On overflow, a restricted zero-mean calculation accepts only exact sums, products and interior distances. Its fused product test bounds nonzero operands between 2⁻⁴⁰⁰ and 2⁴⁰⁰. Otherwise the certificate is absent. A missing certificate cannot establish a nontrivial terminal state of multiple parts. The certificate gives no date.

The [final census](shapes.csv) gives 3 uniform launches, 6,184 with one surviving shock, 328 with two, 40 with three and 6 with four. The checker counts the components of the minimum set directly on the eight original intervals.

## When almost simultaneous matters

In the [first scale test](https://github.com/mila411/aether-architecture/tree/a33484a2fc33ae8f998d54afbed409bd44846609) 37 of 208 drawings lacked a certificate and one of 84 tilted drawings failed. Finite-precision grouping could also combine genuinely distinct folds of the late sequence. The [final drawings](scales.csv) and [perturbations](fray.csv) all finish. At 52 levels the last two distinct dates of a sequence can be separated by a few binary steps.

* For a continuous first launch the collapse dates are direct ratios. No tolerance groups them.
* Once shocks exist the implementation groups dates within 128 times binary64 epsilon times the first **local duration**. A search just beyond the earliest free collapse uses a 256 epsilon margin. These choices can still merge unresolved events.
* For expanding ramps bracket the first loss among the remaining pieces together. Requiring a date for every hypothetical crossing had blocked earlier changes elsewhere. Rationalize the difference between nearly parallel boundary displacements.
* Each shape change checks period, momentum and energy at tolerances of 10⁻⁸ times L, √(LK) and K respectively. These are rejection tests. They cannot guarantee that the signs of small differences survived.

## A corner that lasts longer than the apparatus

In the [first phase sweep](https://github.com/mila411/aether-architecture/tree/39d56dbf8ba5cdd39b26cdb6f8d9ba6730db356c) shifts 11 and 53 out of 65 rows lacked a finite bracket. The last two rising pieces met at a smooth corner of velocity c. In its frame let `d=μ−c`. The action difference of a neighbouring lift at the corner is

```text
−|d| L + m L²/[2(1+mt)]
```

where m is the slope of the surviving ramp, chosen by the sign of d. The first tie at the corner is `L/(2|d|)−1/m` from this state. At d = 0 that crossing never comes. Storing the mean as an original velocity and a small offset protects this subtraction. The [second calculation](corners.csv) uses an independent integer unit 2⁻⁶⁴ for the launch velocities and measures the untouched initial slope. On the finite dates the maximum relative difference is below 5 × 10⁻¹⁶.

Round each harmonic to multiples of 2⁻²⁶ **before** adding. Twenty of 64 shifts lose a last corner change more than 10¹⁵ units out. Their terminal shock count remains one. The largest change in work across the whole control is below 2.28 × 10⁻⁹. The [mill](MILL.md) can close its account independently once L/t falls below both the peak already seen and the yield threshold. All residual motion above uniform drift then becomes heat. The `tail_heat` column in [phase.csv](phase.csv) records this part of the total heat. The full trajectories were checked separately.

## A stroke at infinity

In the [first price census](https://github.com/mila411/aether-architecture/tree/fa994c9f4226e5300dca9ea23f2e455e37ea71d3) take the 6,184 launches ending with a single shock and put all loss into one load. For these eight equally spaced samples the available energy is exactly representable. With `S=Σ(xᵢ²+xᵢxᵢ₊₁+xᵢ₊₁²)` it is `E=(8S−3(Σxᵢ)²)/64`. The price one binary64 step below E buys a finite stroke. At E the last part of the energy is never available at a finite time.

| Unboosted trials | Missed just below E | Paid at E | Paid above E |
| --- | ---: | ---: | ---: |
| First test | 640 | 2,648 | 576 |
| [After correction](edge.csv) | 0 | 0 | 0 |

Adding −2 or 4 to all velocities had also left 16 or 24 trajectories unresolved. All three frames now give the same counts. The three prices in three frames give 55,656 decisions.

On a final flight with just one shock and no spill, all previous unfinished work has reached that shock. The [checked energy calculation](../../research/aether-ebb/src/energy.rs) uses `S=6K` and `P=2M` for arbitrary widths, giving `E=(4LS−3P²)/(24L)`. At stroke n in one arm, the field would have to retain `E−n price/share` above drift. Invert the remaining dissipation directly if this is small. Zero would require infinite time. This conservation law is a device of the inverse calculation. Neither the clock nor the client receives a quota. If the checked arithmetic runs out of range the general floating calculation remains, without the exact comparison.

A second [contact test](https://github.com/mila411/aether-architecture/tree/9f3c5c317a9791f8add9954e6e1a38a7e5c6f6be) caught 27 incorrect dates in 153 trials. At the centre price of 9/4 the deficit could be less than one rounding step in the held credit. The largest relative date error over the test was about 22.47%. [Compensated balances](../../research/aether-ebb/src/meter.rs) retain a low part and separate the small residual of an equal-slope flight from its limit. The [new dates](contact.csv) have relative error below 1.4 × 10⁻¹⁶ against the independent account of the [remaining light](LOAD.md).

## An aperture in the dark

The [first fixed-energy comparison](https://github.com/mila411/aether-architecture/tree/33c18566c2f19612cedc83d946c7c6f26032b9e7) reported 374 agreements, 63 drifts, nine misses of the predicted bracket and four invalid measurements. For b = −2⁻⁴⁹ the forward solver returned zero at all three points **after** arrival. Its total energy checks had passed.

Between two surviving smooth corners travelling at the mean, the relative momentum I is constant. In their frame the flux at both ends vanishes. The [section representation](../../research/aether-ebb/src/sections.rs) preserves this small difference exactly where its checked binary arithmetic fits. The stored levels are defined only up to addition of a constant. Each lost corner loses its level. Rebase the others. There is no list of extinct places.

For an interval of width D holding a single shock between expanding slopes m and n, let z be the fraction on the left. The adjoining triangles give

```text
m z² − n (1−z)² = 2I/D².
```

Use the evolved slopes at any later cut. For small relative imbalance this equation gives the position without subtracting two nearly equal displacements. If I < 0 the left side disappears at `D²/(2|I|)−1/n` with n measured at the present state. Reverse sides for positive I. For a terminal set of tied minima, split each jump in proportion to the square roots of the adjacent evolved slopes. This follows by equating the two triangular areas above the minimum. It prevents a cut far into the future from rounding the two moving ramps to rest.

The sampling instrument also needed repair. Follow the cut from a surviving smooth characteristic when available. Evaluate the primitive from the nearer endpoint of each piece. The [450 comparisons](window.csv) now agree. Tests rotate the cut, interrupt a long flight with an extra reading, and check the nonzero energy of the tied launch out to 2²⁵⁰.

## What can still go wrong?

The [press](STAMP.md) needs the finite integral at closure. Factoring out the double zero at the threshold recovered a missed last stroke at 35/512. The neighbouring prices are in [stamps.csv](stamps.csv). This formula covers equal expanding slopes. The general integration is still finite precision.

Binary64 can change a launch, collapse two dates into one, obscure a small charge or place a reading on the opposite side of a shock. A solver error invalidates the run, including any prefix already printed. Work lists have explicit size guards. Failure to allocate or resolve an event supplies no evidence for an infinite wait. Neither the archive nor the integer checks prove correctness for arbitrary inputs.

## Revisit a failed trial

Use a checkout containing the history, from its root. For another snapshot change both the commit and the table name to the corresponding pair above. The first census uses `shapes`, the scale trials `scales` or `fray`, then `phase`, `edge`, `contact` and `window`.

```sh
set -eu
old="$(mktemp -d)"
git archive 33c18566c2f19612cedc83d946c7c6f26032b9e7 Cargo.toml Cargo.lock research | tar -x -C "$old"
(
    cd "$old"
    cargo build --release --locked --offline -j 1 -p aether-ebb --example ebb_measure
    target/release/examples/ebb_measure window | cut -d, -f13 | sort | uniq -c
)
```
