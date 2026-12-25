# Crease

**Can a road change the light that tells us how many times it was used?** · Construction 22 · [Open the observatory](https://mila411.github.io/aether-architecture/crease/) · [Offline](index.html) · [Field note](../notes/ETHER_CREASE.md) · [Design record](PROTOCOL.md) · [Rust](../../research/aether-crease/)

When the first ray gets back, the guide already measures 4.94115 for a round trip. The ray took 4. The light following it has a different journey ahead.

| Try this | What to look for | Derivation |
| --- | --- | --- |
| [Release the guide](index.html#shafts) and [watch a ray](index.html#travel) | The reaction of A prevents B from making one turn. C can still finish. Pin the end and C falls short too. | [Three simultaneous loads](WORK.md#three-simultaneous-loads) |
| [Compare one crest with two](index.html#reader) | A single crest pushes the end hardest in its middle. The entire return can match that of two overlapping emitters. | [Same return](READER.md#make-the-whole-histories-coincide) |
| [Reverse two episodes](index.html#order), then [ask again](index.html#ask) | Reading the drag during passage can reveal an order that a later optical inquiry misses. | [Two powers](READER.md#use-the-end-as-a-second-source) · [Feedback](READER.md#ask-again-with-the-light-that-came-back) |
| [Release both arms of Swell](index.html#arms) | Both lengthen by exactly the same amount. The differential can lose its sign distinction. | [Characteristics and power](ROAD.md) |
| [Change the last junction](index.html#choice) and [read the receipts](index.html#receipt) | B or C can receive the only downstream turn. The reports sound the same to Ebb. | [Orientation](WORK.md#the-orientation-experiment) · [Outside reader](WORK.md#who-hears-a-turn) |
| [Change the material](index.html#map) or [load the slide](index.html#brake) | A second measurement can take away the third turn. | [Cost of measurement](WORK.md#reading-the-moving-end) |
| [Vary a fixed length](index.html#constant) and [race two copies](index.html#race) | Two stationary paths can copy the full final rotations. A mark at nine tenths of a turn separates their histories. | [All common delays](WORK.md#every-constant-delay) · [An exact match](WORK.md#when-even-fractions-agree) |

These experiments use independent preparations of a transverse field. Each trial supplies the optical entrances, junctions, orientation, initial lengths and material response. The three shafts are present from birth. Calling a whole turn a job is an outside measurement. No force depends on the number of jobs, on an arrival list, on a reset or on a report of completion. Several experiments ask what an observer would need to be given to tell the trials apart.

[Initial design](https://github.com/mila411/aether-architecture/commit/a14a73e2bd111ee6f43af281ac97951f5f41b285) · [First solver](https://github.com/mila411/aether-architecture/commit/3e9b41c2d95be81cbcb8e83ac31d989d539b5931) · [Optical records](https://github.com/mila411/aether-architecture/commit/4739fa625bfcee7c5aa75ce113c6731d880aaab1) · [Work records](https://github.com/mila411/aether-architecture/commit/c5243fabfddb0de81a10af82aabf4e311d0b0dd2) · [Independent checks](https://github.com/mila411/aether-architecture/commit/00ffade813deae4abb49b3e6dce3098196d60bc5) · [All common delays](https://github.com/mila411/aether-architecture/commit/2790f7737d5b7431db58e5b06c0f63c2f235a8bb) · [Stationary copy and race](https://github.com/mila411/aether-architecture/commit/2794ac7c053537deb4c211e315425003790f9253)

## Run the instruments

Run from the workspace root with the default target directory. The library and CLI need only the Rust standard library. Examples and tests use the existing Swell and Ebb workspace crates. The last two process comparisons also need their binaries. Everything below works offline.

```sh
export CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true
cargo build --release --locked --offline -j 1 -p aether-ebb --bin ebb
cargo build --release --locked --offline -j 1 -p aether-swell --bin swell
cargo build --release --locked --offline -j 1 -p aether-crease --bin crease --example crease_measure
bin=target/release/crease
"$bin" --help
"$bin" shaft shared 4
"$bin" shaft shared 64
"$bin" shaft pinned 64
"$bin" sweep 0.15 0.75 4
"$bin" prove shared box
"$bin" constant
"$bin" race moving
"$bin" race fixed
```

`shaft` takes an installation and age in [0,64]. `sweep` takes drag, the fraction through C's stores and initial round trip. `prove` prints integer bounds on travel. Divide both endpoints by the scale in that row. `constant` tests the stationary absorber. The two `race` commands report the order B C and C B at the same mark. They use the integer enclosures. The ordering is supplied by a single local reader. No distributed delivery order follows from this result.

```sh
"$bin" arms pinned pinned
"$bin" arms 2 2
"$bin" inertia one 0.25
for launch_case in one two one-two two-one
do
  "$bin" echo "$launch_case" 0.5
  "$bin" powers "$launch_case" 0.5 | target/release/swell read order
done
"$bin" line one 0.5
```

`arms` takes the resistance at the two ends. `inertia` compares the primary field with its partner at positive mass. The fraction in `echo` is recycled primary power. The fraction in `powers` and `line` is drag recovered in place. `powers` selects one ray at the laboratory. The continuous opposed drive in `line` has no such request. The trace uses a shorter integration domain and a finer step than [the leak sweep](orders.csv).

```sh
for region in positive negative meter
do
  "$bin" work shared "$region" | target/release/ebb standby never
done
printf 'W\nW\n' | target/release/ebb standby never
```

Ebb receives one letter per report, with no identity or time. The first two trials each give `original` then `duplicate` for two genuine completions. The meter trial gives just one letter. Repeating that letter recreates the first two replies. See [the driver](../../research/aether-crease/examples/work.rs) for dropped, repeated and faithful deliveries.

## Replay the evidence

Build the three executables above first. The [measurement example](../../research/aether-crease/examples/measure.rs) generates 24 tables. Its native modes launch local processes with pipes. The [standalone checker](../../tools/check_crease.rs) imports no solver code. It checks the inventory, row shapes, byte fingerprints, optical identities, energy ledgers, fixed and moving paths, work enclosures and reports. A separate integration accumulates powers over receipt intervals for the map, corner trials, delayed copies and crossing records. The [room tool](../../tools/crease_room.rs) checks all embedded rows against the archive.

```sh
(
  set -eu
  export CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true
  fresh="$(mktemp -d)"
  printf 'New records in %s\n' "$fresh"
  measure=target/release/examples/crease_measure
  for table in profiles emitters orders equivalence masses echo arrivals ports \
      responses lengths pinned drag turns ends wall corners bounds map \
      response delivery projection constant race replica
  do
    "$measure" "$table" > "$fresh/$table.csv"
  done
  for table in ports delivery
  do
    "$measure" "$table-native" > "$fresh/$table-native.txt"
    cmp "$fresh/$table-native.txt" "$fresh/$table.csv"
  done
  rustc --edition 2021 -D warnings -C overflow-checks=yes -C opt-level=1 tools/check_crease.rs -o "$fresh/check"
  rustc --edition 2021 -D warnings tools/crease_room.rs -o "$fresh/room"
  "$fresh/check" "$fresh"
  "$fresh/room" --check
)
cargo test --release --offline --locked -j 1 -p aether-crease -p aether-swell -p aether-ebb -- --test-threads=1
```

The expected total is **11,098 data rows**. Run the checker with no argument to audit just the archive. The directory argument also requires byte-for-byte agreement with the rerun. Platform math can change the last printed digits. Inspect any difference, including its effect on signs and thresholds, before replacing a record. Only a reviewed change to the checked-in CSVs calls for refreshing the fingerprints and running the room tool with `--write`.

## Data guide

Numbers are in the units of the constructed guide. Times and labels belong to the laboratory unless a port is explicitly given one. `none` can indicate an absent ray, no observed crossing through the recorded horizon, or an empty report. Each row is a measurement, bound or paired control. Rows from the same trajectory share its preparation.

| Files | Recorded quantities |
| --- | --- |
| [profiles](profiles.csv) · [emitters](emitters.csv) | Paired incident profiles on their own launch axes, returned magnitude, length, drag signal, stores and the two single-crest sources with the unused exit |
| [orders](orders.csv) · [equivalence](equivalence.csv) · [ports](ports.csv) | Drag sharing, leakage, reverse order, finite-domain drift and the two numbers sent to Swell |
| [masses](masses.csv) · [echo](echo.csv) · [arrivals](arrivals.csv) | Inertial sensitivity, a second physical trip, its energy balance and time traces |
| [responses](responses.csv) · [lengths](lengths.csv) · [pinned](pinned.csv) · [drag](drag.csv) | The two arms of Swell, grid refinement, a direct comparison with the original code and the resistance sweep |
| [turns](turns.csv) · [ends](ends.csv) · [wall](wall.csv) | Simultaneous laboratory readings, convergence through age 64, and the launch, contact and receipt of each sampled ray |
| [map](map.csv) · [response](response.csv) · [projection](projection.csv) | 961 storage and resistance settings, four material changes and five ways to vary optical alignment |
| [bounds](bounds.csv) · [corners](corners.csv) · [delivery](delivery.csv) | Integer lifetime enclosures, numerical corner controls and the reports reaching Ebb |
| [constant](constant.csv) · [race](race.csv) · [replica](replica.csv) | Fixed-delay response, interval certificates for coincident totals and reversed order, and numerical crossings at 105 marks and three resolutions |

[Where the evidence stops](index.html#archiveNote) · [Previous construction](../swell/README.md) · [Stage notes](../notes/README.md)
