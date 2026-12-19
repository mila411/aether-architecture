# The price of looking

[Open the offline observatory](index.html) · [Research note](../notes/ETHER_BACKACTION.md) · [Equations and assumptions](METHODS.md) · [Plan recorded before the runs](PROTOCOL.md) · [Previous experiment](../fusion/README.md) · [Next, follow the absorbed light](../afterlight/README.md)

Try the two halves of [the decision experiment](index.html#asking) at two and three decimal places. Watch the requests as well as the answer. Then [prescribe the same number of exposures](index.html#stops) with both readers disconnected. The room replays observations embedded in one HTML file. Every number on the plots comes from the Rust experiments.

## Make a measurement

From the repository root, using current stable Rust, build the dependency-free research binary. A prior build is unnecessary for reading the archive.

```sh
cargo build --release --offline --locked -p aether-sea -j 1
s=target/release/sea
"$s" backaction measure +- a 0.25 | "$s" backaction read 5
"$s" backaction measure +- b 0.25 | "$s" backaction read 5
```

Each source reconstructs the same state, opens both shutters once and prints one three-band deposit. A sees `+,-` and B sees `-,+` in local order under nominal calibration. Only the header `inner,middle,outer` and one row cross the pipe. The reader has nine reference records from A under the `wave` law at local fraction 0.25. Changing the dose changes the input while leaving this library fixed. The optional precision ranges from 0 to 7. A nearest answer marked `outside` has failed the distance check. A zero-cost measurement yields no deposit and exits with an error. For an undisturbed trajectory set the dose to zero in `run`.

```sh
"$s" backaction run +- wave both 0 once
"$s" backaction run +- wave both 0.25 once
"$s" backaction run +- fast both 0.5 train
"$s" backaction run +- fast both 0.5 bright
"$s" backaction run +- wave a 0.25 once stop
```

The arguments are two signs (each `0`, `+` or `-`), propagation (`instant`, `wave` or `fast`), side (`a`, `b` or `both`), fraction from zero to one, and action (`once`, `blind`, `train`, `bright`, `ask` or `reply`). Optional `stop` zeros the rates once before exposure. Each command prints a time series at intervals of 0.05 from 8.75 through 20. Keep codes like `00` and `0+` as text when importing CSV.

The [equal-cost follow-up](FOLLOWUP.md) compares ten withdrawals at two thirds of the initial light. Its [replay](index.html#equal) can change the grid and the clock without a new run.

## Table guide

| File | Rows | Unit and comparison |
| --- | ---: | --- |
| [course](course.csv) | 4,746 | One sampling time for each of seven schedules and three propagation laws for `+-`. |
| [profiles](profiles.csv) | 651 | Activity `a0…a60` and light `e0…e60` from $-\pi/2$ to $\pi/2$ at 31 times. Full-circle counts use the solver grid. |
| [cone](cone.csv) | 438 | One integration tick after a single pixel or B's shutter absorbs. `outside` counts changed sites beyond one hop per tick. |
| [matrix](matrix.csv) | 837 | One continuation per row, including the one-time rate stop and single-side controls. |
| [long](long.csv) | 82 | Selected continuations through 64, including all nine preparations for the main four interventions at both finite speeds. |
| [dense](dense.csv) | 24 | Event detection at every integration step for `+-`, including the intervening dark samples. |
| [controls](controls.csv) | 151 | Travel delay, range, feedback channels, damping, ripple, classification gate and discretization. `law` names the comparison. |
| [reach](reach.csv) | 96 | Range reduced at 8.75 after the same wide preparation. |
| [legacy](legacy.csv) | 18,306 | One old preparation continued with three laws and three settings. Repeated for all nine codes. |
| [effects](effects.csv) | 852 | Whole-field absolute contrasts, signed contrast at one pixel and three bands on A. `b` compares `++` with `+-`. |
| [trials](trials.csv) | 990 | One port and precision at the initial exposure. `both_correct` belongs to the world and repeats on its two rows. |
| [receipts](receipts.csv) | 1,890 | A separate weak probe on a copy. `matched` uses the matching library. `passive` uses undisturbed calibration. |
| [feedback](feedback.csv) | 1,656 | One attempt by a port, including zero deposits. `paid` is incremental. The bands accumulate. The final outcomes repeat. |
| [stops](stops.csv) | 81 | All prescribed exposure counts at the two open halves, `fast` and `+-`. |
| [equal](equal.csv) | 28 | Every-step counts for five fixed and two matched schedules on four meshes. `prior` and `offer` determine the final setting on a calibration copy. |
| [transfer](transfer.csv) | 24 | Reuse or replace the feedback library after changing grid or time step. |
| [blackout](blackout.csv) | 3,888 | One port after total extraction, a cut, a dark interval and independent illumination. Record on both sides, once per test. |
| [echo](echo.csv) | 450 | A's new light at five mesh settings and five waits, holding signal speed constant. |

In the summary files `a_` tracks activity, `e_` light. `one` gives the first single after a pair, `two` the next resolved pair. `solo` and `multi` give the first times with one raw maximum and then multiple maxima, without a brightness threshold. `dim` counts frames with no above-gate region. `episodes` counts entries into the single state. A blank time is unobserved in that window. Check `ready` first. A bridge or two simultaneous peaks need not give two readable apertures. `end` is the last time checked.

The dose is the largest local fraction accepted at one exposure. `taken` and `emitted` sum all exchanges, `stored` is their net. They are fractions of the initial **whole** light. `charges` counts nonzero exposure events and `sites` counts contributing pixel visits. `limited` counts cell-steps that reached the speed clamp. The [method](METHODS.md) defines the three independent balances.

## Check the archive

```sh
cargo test --offline --locked -p aether-sea -j 1 --test backaction -- --test-threads=1
cargo test --offline --locked -p aether-sea -j 1 --bin sea backaction -- --test-threads=1
cargo test --offline --locked -p aether-sea -j 1 --test backaction_cli -- --test-threads=1
cargo test --offline --locked -p aether-sea -j 1 --test records backaction -- --test-threads=1
"$s" backaction report docs | cmp - docs/backaction/index.html
```

The live tests use small worlds, a literal delayed sum, actual optical pipes and a replay of the published tables. The record tests audit the larger sweeps without running them again. They rebuild the decision library from the zero-decimal A tapes, where neither shutter closes early, then check all 1,656 decisions without using the scored labels. To regenerate **all** records use a separate directory and a suitable CPU worker. The full sweep takes many minutes. Select a single table for a shorter run.

```sh
set -eu
out=$(mktemp -d)
mkdir "$out/backaction"
for table in course profiles cone matrix long dense controls reach legacy effects \
    trials receipts feedback stops equal transfer blackout echo
do
    "$s" backaction "$table" > "$out/backaction/$table.csv"
done
"$s" backaction report "$out" > "$out/backaction/index.html"
for file in "$out"/backaction/*.csv "$out"/backaction/index.html
do
    cmp "$file" "docs/backaction/$(basename "$file")"
done
```

Inspect any numerical differences, especially near a threshold or a rounding boundary. Rebuilding the replay from the archived CSVs is byte reproducible. Solver results can differ in their last places across platforms. The [experiment driver](../../research/aether-sea/src/lab/backaction.rs), [numerical law](../../research/aether-sea/src/continuity/local.rs) and [archived checks](../../research/aether-sea/tests/records/backaction.rs) are separate.

## Record provenance

The [initial design](https://github.com/mila411/aether-architecture/commit/186239b747a3bb6a0ea632f5903bf1804a776a27) came first. The [first ten tables](https://github.com/mila411/aether-architecture/commit/7a2402992cf9e532f581ae0557a1991e78fd5050) cover the matrix, controls, long runs, common start, course, profiles, cone, effects, trials and receipts. The [next three](https://github.com/mila411/aether-architecture/commit/7273102a3a8c557fef7628fefd7b853b7fdd1c69) cover dense sampling, blackout and feedback. The [range, calibration, echo and schedule follow-up](https://github.com/mila411/aether-architecture/commit/019b44fc73764497658a23389296f0a3dad0a1e2) also regenerated feedback byte for byte. The [equal-cost design and driver](https://github.com/mila411/aether-architecture/commit/ed9b17808334df352df68bc458a8b950a7695252) preceded its 28 outcomes.

The archive contains 35,190 data rows in 18 tables. The numerical runs used stable Rust 1.100.1 in release mode on a Linux CPU. No random draws or data downloads enter the solver. The observatory embeds selected rows from eight tables. Use the linked CSVs to inspect the remaining evidence, including every unsuccessful attempt.
