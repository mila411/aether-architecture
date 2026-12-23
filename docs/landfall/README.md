# Landfall · A place without an address

Construction 16 · [Observatory 24](index.html) · [Stage note](../notes/ETHER_LANDFALL.md) · [Rust](../../research/aether-landfall/) · [Previous experiment](../vestige/README.md)

Let the last observer and its place both disappear. Can the next observer know whose light made it?

* [Restore a local event](index.html#return). Change the past to one in which nobody turned. The whole moving field after dispersion agrees. [The material](FIELD.md) · [The cuts](RETURN.md) · [The shortest local paths](GAS.md)
* [Give the work to a new client](PROCESS.md). A receipt survives removal of the question. A full turn can report its own completion at a price that removes the next turn.
* [Build a load around the surviving phase](index.html#five). The next flash can pay once, anywhere. Six preparatory jobs have already passed through the same output. [Bounds and failures](LOAD.md) · [Keep all the light](SURPLUS.md)
* [Require the entire field to return](index.html#tide). Compare a rare route under one pulse with a sampled pair of opposite turns. [Charge for verification](index.html#dark) and keep listening in the dark. [Derivation and limits](HOME.md)

## A short run

From the repository root with stable Rust. The crate uses only the standard library. All inputs here are generated locally. The observatory replays selected rows offline.

```sh
cargo build --release --offline --locked -j 1 -p aether-landfall --bin landfall
bin=target/release/landfall
"$bin" demo
for past in born apart
do
    ("$bin" spray "$past" && echo -1.5) | "$bin" drift 327661 4
done
```

Both last lines are `+`. The [program](../../research/aether-landfall/src/main.rs) gets a collection of amplitudes. It can spend work without receiving the label. The seed was chosen for an exact return. For a different experiment try the continuous [five-front preparation](SURPLUS.md#a-quartet-that-never-repeats-on-the-way-in) or [both clients after the fourth flash](HOME.md#listen-after-the-fourth-flash).

## Reproduce all 34 tables

The [frozen source, checks, measurements and offline room](https://github.com/mila411/aether-architecture/tree/f70133bdc765f35279be0f425f95a7145b679fdb) use rustc 1.89.0 on aarch64-apple-darwin and binary64 arithmetic. The reference archive contains **14,068 data rows**. Use a clean directory for the new output. Build the binary alongside the experiment because the process comparison invokes that sibling executable.

```sh
set -eu
fresh="$(mktemp -d)"
cargo fmt --all -- --check
cargo clippy -p aether-landfall --locked --offline --all-targets -j 1 -- -D warnings
cargo test --offline --locked --release -p aether-landfall -j 1 -- --test-threads=1
cargo build --release --offline --locked -j 1 -p aether-landfall --bin landfall --example landfall_measure
rustc --edition 2021 -D warnings tools/check_landfall.rs -o "$fresh/check"
rustc --edition 2021 -D warnings tools/landfall_room.rs -o "$fresh/room"
"$fresh/room" --check
measure=target/release/examples/landfall_measure
for name in \
    events crossings names cycles exchange focus census \
    questions gas bounds loads breaks paths chances \
    faint drift selection trace processes collector transfer \
    closed trials tolerance delayed prices five company \
    report early tide renewals dark vanishing
do
    "$measure" "$name" > "$fresh/$name.csv"
done
"$measure" inline > "$fresh/inline.txt"
cmp "$fresh/inline.txt" "$fresh/processes.csv"
"$fresh/check" "$fresh"
```

The [checker](../../tools/check_landfall.rs) takes an optional directory. With none it checks the archive alone. With a fresh directory it also requires the exact CSV file set and byte-for-byte agreement. It independently accounts for work, cuts, multiplicities and selected path probabilities. A difference across toolchains should be examined before interpreting any new threshold. The [room builder](../../tools/landfall_room.rs) checks 14 embedded projections. Use `--write` only when deliberately regenerating the page from reviewed tables.

## Data guide

Table links show **rows**, excluding the header. A row can describe a single port, an entire trial or many paths. The [experiment dispatcher](../../research/aether-landfall/examples/measure.rs) accepts each file stem. Every intervention is in the laboratory. Nothing in those tables is needed by the material to decide a collision.

| Measurements | Read with |
| --- | --- |
| [events](events.csv) (72) · [crossings](crossings.csv) (672) · [names](names.csv) (192) · [cycles](cycles.csv) (576) · [exchange](exchange.csv) (14) | [Each port of a single return, seven interleaved histories, alternative pairings, loss and opposite histories](RETURN.md) |
| [focus](focus.csv) (5) · [census](census.csv) (192) · [questions](questions.csv) (97) | [Exit classes, weighted encounter types and questions offered to the surviving triples](GAS.md) |
| [gas](gas.csv) (4,608) · [early](early.csv) (16) · [chances](chances.csv) (8) | [Fixed-capacity trajectories, short path counts and weights under three opportunity laws](GAS.md) |
| [drift](drift.csv) (39) · [selection](selection.csv) (4) · [trace](trace.csv) (768) | [Active trials, the stopped seed search and the winning trajectory with its neighbours](PROCESS.md) |
| [processes](processes.csv) (30) · [prices](prices.csv) (65) · [report](report.csv) (2,145) | [Operating system processes, price transitions and powered renewals](PROCESS.md) |
| [bounds](bounds.csv) (204) · [loads](loads.csv) (72) · [paths](paths.csv) (4) · [breaks](breaks.csv) (88) · [faint](faint.csv) (14) | [Sufficient tests, finite trials, a second act, a vacancy and a faint substitute](LOAD.md) |
| [collector](collector.csv) (910) · [transfer](transfer.csv) (84) · [delayed](delayed.csv) (65) | [Every output of the collector, recovered waste light and delayed work](LOAD.md) |
| [closed](closed.csv) (64) · [trials](trials.csv) (72) · [tolerance](tolerance.csv) (663) | [Four-front launch, early or perturbed light, and precision](SURPLUS.md) |
| [five](five.csv) (1,875) · [company](company.csv) (20) | [All five-front paths and the forward execution with seed 873](SURPLUS.md) |
| [tide](tide.csv) (148) · [renewals](renewals.csv) (8) | [All shortest paths in the search and unfiltered runs under both preparations](HOME.md) |
| [dark](dark.csv) (220) · [vanishing](vanishing.csv) (54) | [Sixteen later opportunities in each matching trial and the approach to zero charge](HOME.md) |

A full rotation and a payment can have different counts. A price in `units` is in sixty-fourths. In `tide` the source and work are cumulative. Route numbers start at zero. In `renewals` the two cases use four and nine opportunities. `turns` counts runs with at least one turn. `signs` requires the event-by-event first payments of a reference path, allowing all four patterns for a pulse. `matching_turns` also requires the turns at those steps. `home` checks the entire field directly. The two first-seed columns use −1 for no match. `dark` continues every matching four-step trial. In `vanishing` exponent zero denotes the free control, unused amplitude columns are padded with zero, and conditional probabilities are −1 if a meeting is impossible. The 16 later opportunities include the next one.

## Design record

1. [Initial test](PROTOCOL.md) · [Seven preparations and a wiring correction](CROSSING.md) · [Remove the appointed receiver](MIXING.md) · [A finite search after a null sample](EARLY.md)
2. [Price of a turn](BODY.md) · [Remove even the empty channels](VACANCY.md) · [Select a replay](SELECT.md)
3. [A load with no destination](BUILD.md) · [Use the old observer](INHERIT.md) · [Keep the waste light](CLOSED.md) · [Change the company](FIVE.md)
4. [Return the whole field and try to observe it](TIDE.md)

No geographic coordinates, fixed sites or stable contacts exist in the active gas. Individual fronts remain separable. The material, the supply of light and the random opportunities are assumptions. The experiment is silent on absolute displacement, personal identity in nature and transport safety.
