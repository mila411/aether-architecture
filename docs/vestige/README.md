# Vestige · Who remembers asking?

Construction 15 · [Open observatory 23](index.html) · [Research note](../notes/ETHER_VESTIGE.md) · [Rust](../../research/aether-vestige/) · [Previous experiment](../knock/README.md)

A rotation that sent light has ended. Its place turns again. The new motion can spend work on a signal. Nobody has been keeping the appointments.

* **Test the origin claim.** In [one connected medium](index.html#crossed), 49 receipts agree exactly. Catch the original departure at each place separately. Only one of the 49 loses its own next turn. [Derivation and interventions](FIELD.md) · [Fresh processes](PROCESS.md)
* **Use the surviving motion.** In [two new contacts](index.html#history), opposite past light and identical later light produce oppositely directed strokes. Exchange the old motions. Both sequences trade places. Exchange just their phases and the first two strokes can fool you. [Construction, fit and failure](LOAD.md)

## Start with two commands

Use the repository root and a recent stable Rust toolchain. The only crate dependency is the local [Knock](../../research/aether-knock/) contact. The locked workspace has no external dependency for these runs. No account, browser connection, GPU, input file or service is needed.

```sh
cargo build --release --locked --offline -p aether-vestige -j 1 --bin vestige
target/release/vestige demo
```

`demo` shows what the laboratory can annotate. A single row of the reader's input is just `-62`. The operating program can run without the laboratory's annotations.

```sh
printf '%s\n' '-62' | target/release/vestige hear
target/release/vestige rebuild
target/release/vestige strokes
```

`rebuild` prints every action in 160 slots of the selected material. The opening `left -` and `right +` are followed by five more actions. `strokes` follows the earlier material for 512 slots. Neither knows that a visitor might like to stop after the second line.

## Reproduce all 34 tables

[The frozen source and measurements](https://github.com/mila411/aether-architecture/tree/0d9d6d902099d832d08fe571c61ce7d6ad0374d8) include the solver, checker and room. The archive was produced with rustc 1.89.0 on aarch64-apple-darwin, binary64, one build job and no randomness. The reference files have **13,052 data rows**. A labelling slot starts at 0. A run of 112 slots includes 111.

```sh
set -eu
fresh="$(mktemp -d)"
cargo fmt --all -- --check
cargo clippy -p aether-vestige --all-targets --locked --offline -j 1 -- -D warnings
cargo test --release --locked --offline -p aether-vestige -j 1 -- --test-threads=1
cargo build --release --locked --offline -p aether-vestige -j 1 --bin vestige --example vestige_measure
rustc --edition 2021 -D warnings -O tools/check_vestige.rs -o "$fresh/check"
rustc --edition 2021 -D warnings tools/vestige_room.rs -o "$fresh/room"
"$fresh/room" --check

target/release/vestige processes > "$fresh/processes.csv"
target/release/vestige inline > "$fresh/inline.txt"
cmp "$fresh/processes.csv" "$fresh/inline.txt"

measure_vestige_tables() {
    for table in "$@"
    do
        target/release/examples/vestige_measure "$table" > "$fresh/$table.csv"
    done
}
measure_vestige_tables paths episodes routes sparks local coupled window pair phase readers intervene
measure_vestige_tables cuts
measure_vestige_tables tied elsewhere controls
measure_vestige_tables junction draws scale switches repeat frontier both mesh soft
measure_vestige_tables ask match routes_mesh
measure_vestige_tables refine changes
measure_vestige_tables hold rebuild location splice
"$fresh/check" "$fresh"
```

Run the groups separately in the same shell on a small machine. Each group writes only to the new directory. The [checker](../../tools/check_vestige.rs) requires every listed file, exact headers, row counts, column order, finite values and identical bytes. Binary64 fields are hexadecimal. Every recorded `error` and `balance` must be below 2 × 10⁻¹⁰. Here the largest of those residuals is below 3.5 × 10⁻¹². These checks cannot establish precision of a period or robustness of a threshold.

With a different math library, changes can grow over the long nonlinear trajectories. `"$fresh/check" --relations "$fresh"` is a separate diagnostic with the same schemas and selected physical checks. Report any failure of strict reproduction even when this passes. The independent calculation pulls both streams in reverse wiring order, uses an unwrapped phase and solves the implicit coast by Newton iteration. It checks the first 48 meetings of both principal sites for all three primary draws, the 24/98 causal split, the crossed experiments, both load designs and the action sequences of all 180 exchanges. For the latter it uses the measured incident amplitudes. These checks cover selected claims. They do not independently simulate every number in every table.

[The page builder](../../tools/vestige_room.rs) projects seven tables into the standalone [HTML file](index.html). Its `--check` mode makes no changes. Without the flag it writes a complete replacement to standard output using the existing page as its template. Capture that output in a separate file before replacing the page. The browser draws only from those projections. The dates, interventions, paths and comparisons displayed there belong to the laboratory.

## How to read a row

* A negative **event index** of `-1` means the event was absent within the observation window. The value `-1` in a direction column is a real direction. Port 0 means no release. A zero code can also be below one whole measuring unit. Use the work or presence column to check. In action sequences `-` is empty, `-1@40|1@72` means negative at 40 and positive at 72.
* `first_in` and related columns compare to a stated control including silence. A first difference may occur after the shorter window used to count a turn. In `cuts`, later work, payment and renewal use 24–47. The first differences may use all 112 samples. Work and crest use the completed flight. The named clearing operations preserve flying rays. `dim_before` immediately precedes meeting 23 in the small contact and `dim` follows it.
* In `splice` each row gives three interventions on one layer and their effect on one recipient. `hops` and `across` are minimum optical travel times from positions 0 and 12. Unprefixed fields catch the first departure. `far_` clears position 12 after 22. `all_` catches every departure from position 0. `paid` and `accepted` count releases and acceptances during 24–47. Amounts removed and errors repeat across recipients of a single experiment.
* In the price tests `prepared` requires opposite nonzero first amplitudes, opposite nonzero motion before the shared pulse, no prior crossing above the barrier and no different subsequent input over the window. `possible` describes an open-closed price interval. `both` also requires completion in each winning episode. `by` and `before` compare completion to work. `fixed_both` tests the given price. A nonnegative `unresolved` marks a rejected flight. Its prior history remains available. It cannot qualify as a success.
* `location` uses the selected 24-substep design. The control time is **after** the numbered meeting. Phase and rate describe the left contact just before intervention. The right has the opposite values. `flying` counts both incoming bonds in primary units. Eligibility is scored against the original signs even when the motions change places. Read the actual `left` and `right` sequences to see the exchange.

## Table directory

| Table | Rows | What to look for |
|---|---:|---|
| [paths.csv](paths.csv) | 672 | All meetings at the start and opposite site at three draws |
| [episodes.csv](episodes.csv) | 22 | Complete, interrupted and unsuccessful rotations |
| [routes.csv](routes.csv) | 9 | Two local views and an unobserved field under three wirings |
| [local.csv](local.csv) | 336 | Exact bits of the two input channels, motion, outputs and work |
| [intervene.csv](intervene.csv) | 896 | Every plotted input and output under four changes of history |
| [cuts.csv](cuts.csv) | 144 | One changed event or intervention policy per world |
| [tied.csv](tied.csv) | 147 | Individual erasures of apparently equivalent remote bodies |
| [sparks.csv](sparks.csv) | 75 | Progressive removal of synchronized starts |
| [elsewhere.csv](elsewhere.csv) | 28 | One moving origin among optical preparations and cold sites |
| [routes_mesh.csv](routes_mesh.csv) | 11 | First causal difference and event stability across eleven integrations |
| [splice.csv](splice.csv) | 2,401 | All ordered pairs in the connected field with crossed bonds |
| [processes.csv](processes.csv) | 24 | Independent readers, work spent and energy rejected |
| [readers.csv](readers.csv) | 366 | Fitted one-payment orientation test with three kinds of perturbation |
| [ask.csv](ask.csv) | 108 | Autonomous shutters, symmetry and the delayed response |
| [match.csv](match.csv) | 18 | A different launch matched to a single high-gain payment |
| [phase.csv](phase.csv) | 264 | Local and column-wide preparation at fixed mechanical energy |
| [pair.csv](pair.csv) | 16 | Local and remote preparation signs and their relation to renewal |
| [coupled.csv](coupled.csv) | 448 | Primary site and a live receiving contact side by side |
| [controls.csv](controls.csv) | 102 | Erase motion, stop illumination, collect or omit individual payments |
| [window.csv](window.csv) | 40 | Count later turns and discharges over longer intervals |
| [junction.csv](junction.csv) | 1,024 | Two further receiving contacts, four-port feed and energy account |
| [switches.csv](switches.csv) | 24 | Lose an input, alter its sign, exchange the motions, clear the pair |
| [scale.csv](scale.csv) | 560 | Change the mechanical energy unit of both recipients |
| [draws.csv](draws.csv) | 129 | First-payment margins at 129 withdrawals |
| [repeat.csv](repeat.csv) | 24 | Earlier loads followed out to 512 slots |
| [both.csv](both.csv) | 39 | Retest two fitted prices and the first trial over longer windows |
| [frontier.csv](frontier.csv) | 2,112 | Admissible prices, paying episodes and completion at payment |
| [mesh.csv](mesh.csv) | 84 | Vary free-motion integration in either material and in both |
| [changes.csv](changes.csv) | 204 | Change the original field, its preparation and the travel interval |
| [soft.csv](soft.csv) | 152 | Change the receiving material, imbalance and orientation |
| [refine.csv](refine.csv) | 2,112 | Price intersections at three integration resolutions |
| [hold.csv](hold.csv) | 121 | Frozen price under additional resolutions, rates and longer runs |
| [rebuild.csv](rebuild.csv) | 160 | All 160 meetings of the selected instrument |
| [location.csv](location.csv) | 180 | Exchange or erase motion at every cut inside the dark interval |

## Decisions before and after the runs

[Initial question](PROTOCOL.md) · [Active and paid experiments](FOLLOWUP.md) · [Fitted decision bands](SERVICE.md) · [A different launch](OTHER.md) · [One connected field](SPLICE.md)

[Paired instrument](TWINS.md) · [First price](PRICE.md) · [Completion test](TURN.md) · [Resolution study](REFINE.md) · [Fixed choice](SELECTION.md) · [Final exchanges](LOCATION.md)

These documents preserve the order of the hypotheses, including designs suggested by earlier results. The tables share trajectories and parameter choices. Counts are descriptive, with no sampling claim.
