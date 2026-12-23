# Knock · A question makes its listener

**Construction 14** · [Observatory 22](index.html) · [The experiment](../notes/ETHER_KNOCK.md) · [Field](FIELD.md) · [Light and inference](READING.md) · [Processes](PROCESS.md) · [The closed ring](RING.md)

One question reaches a rotating motion. In a second world the old motion has stopped rotating and releases light before the question arrives. The same signed return lands in the same slot. [Try the decision](index.html#return).

Then [ask a second time](index.html#exchange) in a different pair of worlds. On the selected record, asking delays the first visible difference. It also exchanges which of the two histories can complete another turn. [Close the aperture](index.html#ringLab) to let a rotation produce a second rotation across the ring. The first has already stopped when light returns.

## Two identical beginnings

Run these commands from the repository root with stable Rust. The [crate](../../research/aether-knock/) uses the standard library. There is no network listener, model download, accelerator or installation step.

```sh
cargo build --release --offline --locked -p aether-knock -j 1 --bin knock --examples
target/release/knock demo
target/release/knock record 0 question 3 | target/release/knock watch trust
target/release/knock record 1 question 3 | target/release/knock watch trust
target/release/knock record 1 question 4 | target/release/knock watch listen
```

In each of the first two pipes the judge receives three lines. It answers `wait`, `wait`, `keep`. The last judge answers `replace` on the fourth line. A judge can receive the current sample only. It has no access to the table of alternative histories.

| Command after `knock` | Interface |
| --- | --- |
| `demo` | Show the first four samples from each fitted history. |
| `record WORLD MODE SLOTS` | Choose 0 or 1, `question`, `reverse`, `dark` or `retain`, and 1 to 96 slots. Emit four integer codes per line in the order offered near, offered far, received near, received far. |
| `watch RULE` | Read those lines. Rules are `trust`, `renew`, `listen`, `echo` and `abstain`. The first terminal answer ends the stream. |
| `write +`, `write -` | Read two incoming codes. Give a writer `0 0` initially. It emits the next pair of signed amplitudes or stops. |
| `read` | Give a new reader only the two incoming codes after the last offer. |
| `processes`, `inline` | Operate a standby in response to a judge. Compare child processes with function calls. |
| `fresh`, `calls` | Start eight writers and eight fresh readers, or use the same interfaces in memory. |

## Reproduce all 38 tables

The [reference implementation and checks](https://github.com/mila411/aether-architecture/tree/deb9d171b2b655a7598a47ef179413ac1c3c9a29) were replayed with Rust 1.89.0 on aarch64-apple-darwin. Keep the release profile. The workspace has several examples called `trials`. Build only this package immediately before running its example. The following commands keep all output separate from the tracked tables.

```sh
set -eu
lab=$(mktemp -d)
cargo build --release --offline --locked -p aether-knock -j 1 --bin knock --examples
bin=target/release/knock
"$bin" processes > "$lab/processes.csv"
"$bin" fresh > "$lab/fresh.csv"
"$bin" inline > "$lab/inline"
"$bin" calls > "$lab/calls"
cmp "$lab/inline" "$lab/processes.csv"
cmp "$lab/calls" "$lab/fresh.csv"
target/release/examples/first > "$lab/first.csv"
for name in opening beams material probe cause twins flight tune precision interval \
  grid inverse examples challenge voices exchange signs silence census letters \
  faults prior relay handoff sever train_path balance closed repeat loop_path \
  intercept again rays renewal surface
do
  target/release/examples/trials "$name" > "$lab/$name.csv"
done
rustc --edition 2021 -D warnings -O tools/check_knock.rs -o "$lab/check_knock"
"$lab/check_knock" "$lab"
rustc --edition 2021 -D warnings tools/knock_room.rs -o "$lab/knock_room"
"$lab/knock_room" --check
cargo test --release --locked --offline -p aether-knock -j 1 -- --test-threads=1
```

The [standalone checker](../../tools/check_knock.rs) requires 17,378 data rows in 38 tables and identical bytes. It also checks conservation, event times, records, decisions, the calibration test and an independent cyclic replay of 202 interventions. `"$lab/check_knock" --relations "$lab"` runs the structural and selected mathematical checks without claiming byte reproduction. Transcendental functions and fitted phases can vary by platform. Keep any difference and inspect its origin. The [room builder](../../tools/knock_room.rs) projects ten tables. With no argument it writes the updated single-file exhibit to standard output. The room needs no server.

## Reading the records

Slots and contact indices begin at zero in a closed ring. With a cut, site 1 touches the near port. A missing event index is −1. A signed direction or signed code of −1 is a measurement. `turn` and `turned` usually denote completion slots, but the grid tables count qualifying histories, and `probe.turned` is a flag. In `examples` the turn is measured relative to first entry. `world` 0 and 1 are I and II in the fitted pair. A slash separates successive process lines. A vertical bar separates scalars within a recorded tape. The event windows differ by table. Absence up to a cutoff leaves later time open.

| Experiment | Measured tables |
| --- | --- |
| [Initial question](PROTOCOL.md), [empty line](TESTS.md) | [First launch](first.csv) · [Delays](opening.csv) · [Strength](beams.csv) · [Material and flight](material.csv) |
| [Where the change began](CAUSE.md) | [Weak second light](probe.csv) · [One intercepted ray](cause.csv) |
| [Fitted histories](TWINS.md), [numerical corner](PRECISION.md) | [Both traces](twins.csv) · [Earlier light kept](flight.csv) · [Perturbations](tune.csv) · [Optical formula](precision.csv) · [Fixed replacement](interval.csv) |
| [Unselected question](PHASE.md) | [Positive](grid.csv) · [Negative](inverse.csv) · [Raw and rounded examples](examples.csv) |
| [Second question](CHALLENGE.md), [exchange](EXCHANGE.md), [relaxed test](SILENCE.md) | [Policy totals](challenge.csv) · [First changes](voices.csv) · [Paired reversals](exchange.csv) · [The quiet pair](silence.csv) · [Perturbations](signs.csv) |
| [Unknown histories](CENSUS.md) | [Full set and withheld inputs](census.csv) |
| [Service](SERVICE.md), [construction](SUMMON.md) | [Judgments](processes.csv) · [Fresh readers](fresh.csv) · [All timings](letters.csv) · [Faults](faults.csv) · [Prior motion](prior.csv) |
| [Linked media](HANDOFF.md) | [First coupling](relay.csv) · [Fitted family](handoff.csv) · [Interruptions](sever.csv) · [Traces](train_path.csv) · [Variations](balance.csv) |
| [Autonomous medium](CLOSED.md), [causal tests](AFTER.md), [renewal](AGAIN.md) | [Census](closed.csv) · [Longer visits](repeat.csv) · [Both sites](loop_path.csv) · [All contacts](surface.csv) · [Ray interventions](intercept.csv) · [Forks](again.csv) · [Departures](rays.csv) · [Nine paths](renewal.csv) |

The design notes preserve the order of the questions. Later tests deliberately use observations from earlier ones. [The previous room](../span/index.html#reveal) left a distance to an absent end. Knock discards that distance. It asks what an arriving light can certify about the other end itself.
