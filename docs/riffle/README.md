# Riffle

**Has this light been here before?** · Independent construction 19 · [Open the observatory](https://mila411.github.io/aether-architecture/riffle/) · [Offline](index.html) · [Field note](../notes/ETHER_RIFFLE.md) · [Design record](PROTOCOL.md) · [Rust](../../research/aether-riffle/)

A positive drawing and its inverse lose every direction and become the very same four digits. The lost drawing can return exactly. The reader cannot tell which of the two histories it belongs to. The ring has kept a different secret. In another family of states it is impossible for all the light to go out.

| Question | Where to look |
| --- | --- |
| What remains after removing the order that [Undertow](../undertow/README.md) retained? | [Continuous controls](CONTINUUM.md) · [Change the rate](index.html#limit) |
| Can light form from a completely mixed population and move? | [Finite collisions and proof](SHELL.md) · [Two circuits](index.html#turn) |
| Can an inhabitant distinguish a return from a chance appearance? | [Evidence and timing](READING.md) · [Restore a little memory](index.html#memory) |
| Can a property of those very fluctuations run a system? | [Two lamps](index.html#lamps) · [Binding and the cost of reading](BED.md) · [Walk the ring](index.html#receipt) |

These are separate constructed materials. Their counts, energy units and clocks differ. A fresh random choice is a physical postulate in the finite scattering laws. All probabilities here come from enumeration, statistical identities or bounded propagation. No sampled run supplies a frequency.

## Reproduce a collision

Run from the workspace root with the default target directory. The crate has no external dependencies. Two existing local research crates supply controls to the example. No service, paid resource or network is needed.

```sh
cargo build --release --offline --locked -j 1 -p aether-ebb --bin ebb
cargo build --release --offline --locked -j 1 -p aether-riffle --bin riffle --example riffle_measure
bin=target/release/riffle

"$bin" collisions flight 8080 0 2561
"$bin" collisions flight 0808 0 2561
"$bin" collisions flight 4444
"$bin" collisions pause 4444
"$bin" contact 4444 1
```

Batch replay commands validate the supplied choices before writing any record or work stroke. Streaming readers respond to each line as it arrives. In this model a digit q encodes the signed sum 2q−8. The first two commands have different pasts and identical last two lines. Without indices, `collisions` lists the full next law and its multiplicities. With indices it replays one path, so each line counts one selected outcome. Ordinals are zero based and local to the current state. In the six-outlet sum each local packet is ordered by its six-bit mask among compatible packets. Site zero is the least significant digit of the mixed-radix choice. `contact` lists one centre's law, or the mixture of all centres when no centre is given.

```sh
"$bin" collisions flight 4444 224 2702 6 72 1008
"$bin" collisions flight 4444 224 12 1 2016 168
"$bin" collisions flight 5344 0 58 0 58 | awk -F, 'NR>1 {print $3}' | "$bin" lamp
"$bin" collisions flight 5344 0 58 0 58 | awk -F, 'NR>1 {print $5}' | "$bin" lamp
"$bin" streams 1 2.418399152312
"$bin" streams 1 2.418399152312 0
```

The first circuit moves positive light to the right. The second goes left with identical brightness at each site. The lamp processes receive only one column each. `streams` takes a mixing rate and a time. A third number switches to the separate inherited dark preparation and gives the retained fraction.

## Hand a bare present to a fresh reader

The **four-slot** controls use a pair of digits per site, plus and minus counts. The mixer assigns all vacancies, negative signs and positive signs to temporary slots. Read the base-three slot values 0, 1, 2 in that order, first offset least significant. Each site selects one of its compatible assignments, again site zero first. Supply eight digits for four sites, twelve for six sites.

```sh
"$bin" field a
"$bin" field b
"$bin" scatter 22222222
"$bin" fly 22222222 0
"$bin" movie site 8
"$bin" stream mirror 8 | "$bin" watch
"$bin" stream match 8 | "$bin" watch
"$bin" stream quiet 8 | "$bin" watch
"$bin" hand other right 5
"$bin" hand old right 5
```

The first two lines both produce `22222222`. Compare a slot-preserving reflector with a deliberately selected matching history and an admissible quiet one. The reader reports which laws remain possible and the probability of the entire prefix in the mixed law. The final two commands use the separate deterministic, handed material.

## Try to pay once

```sh
"$bin" bind three 400000040000 0 8929 | target/release/ebb standby never
"$bin" bind three 001111001111 8929 | target/release/ebb standby never
"$bin" bind either 400000040000 0 1297 11 | target/release/ebb standby never
"$bin" glow three 400000040000 0 8929
"$bin" glow three 400000040000 0 496
"$bin" glow three 400000040000 0 496 | "$bin" read
```

The first two receivers both reply `original`. Only the first preparation had a launch. The third reports `original` followed by `duplicate`. The next two lines produce `0 -1 1 0 -1 -2` with distinct stationary products. The last reader reports `spent`. Use `read` only on a simultaneous snapshot under Three with initial counts four and four. It checks whether a population with the given balance can exist. It cannot recover an unknown budget, prove reachability or detect that someone fed it a walk.

## Reproduce all 31 tables

The archive has **9,917 data rows**. The offline reader embeds 13 of the tables verbatim. The [measured physical solver](https://github.com/mila411/aether-architecture/tree/848c4b7068981dbcc900d918c383b689e9628c44/research/aether-riffle/) precedes the [archived data and checker](https://github.com/mila411/aether-architecture/commit/84290d0a6d9228b23d727de435a764fe34f19f33). The original build used Rust 1.89.0 on `aarch64-apple-darwin`. Math library rounding and formatting can affect the floating rows on another platform. Preserve any discrepancy for analysis.

Build the binaries and example above. The child-process checks use executables beside the `examples` directory. Run the following from the workspace root.

```sh
(
  set -eu
  cargo test --release --offline --locked -j 1 -p aether-riffle -- --test-threads=1
  fresh="$(mktemp -d)"
  printf '%s\n' "$fresh"
  measure=target/release/examples/riffle_measure
  for name in states edges movie wait size ancestry handed passage products locations \
      windows paths wires readers shells widths pairing drawings lamps retention \
      delay selection travel dipoles scans bridge encounters continuous trough \
      contacts asynchronous
  do
    "$measure" "$name" > "$fresh/$name.csv"
  done
  for name in readers lamps wires
  do
    "$measure" "$name-native" > "$fresh/$name-native.txt"
    cmp "$fresh/$name.csv" "$fresh/$name-native.txt"
  done
  rustc --edition 2021 -C opt-level=1 -D warnings tools/check_riffle.rs -o "$fresh/check"
  rustc --edition 2021 -D warnings tools/riffle_room.rs -o "$fresh/room"
  "$fresh/check" "$fresh"
  "$fresh/room" --check
)
```

The [checker](../../tools/check_riffle.rs) works without the solvers. It verifies the inventory, headers, counts and regression checksums. It also recounts the binary masks, signed packets, sectors, two-head frequencies and windows. It solves the passage problem backwards and checks the bounded forward calculation. Passing a directory adds an exact byte comparison against every new file. Without it only the stored archive is checked. The [projection tool](../../tools/riffle_room.rs) accepts `--write` to refresh only the embedded block after the tables have been reviewed.

### Data map

| Laboratory | Records |
| --- | --- |
| Inherited order and loss of the first zero | [Previous launches](bridge.csv) · [Clocked turns](encounters.csv) · [Two streams](continuous.csv) · [Zeros](trough.csv) |
| Six outlets | [All frames](shells.csv) · [Other widths](widths.csv) · [Examples](drawings.csv) · [Circuits](travel.csv) · [Pulse](dipoles.csv) |
| One encounter | [All transitions](contacts.csv) · [Time series](asynchronous.csv) |
| What an observer can call | [Retained packet](retention.csv) · [Two heads](pairing.csv) · [Native lamps](lamps.csv) |
| Four outlets | [All states](states.csv) · [All edges](edges.csv) · [Waiting](wait.csv) · [Refinement](size.csv) |
| Who chose the frame? | [Movie](movie.csv) · [Delayed start](delay.csv) · [Selection](selection.csv) · [Readers](readers.csv) |
| Deterministic control | [Handedness](handed.csv) · [Full predecessor sets](ancestry.csv) |
| Six sites with vacancies | [Locations](locations.csv) · [Reactions](products.csv) · [Passage](passage.csv) · [Histories](paths.csv) |
| What a payment proves | [Windows](windows.csv) · [Walks](scans.csv) · [Receivers](wires.csv) |

The main census and the four-outlet control have different stationary weights. A number printed as zero is exact for integer counts. A value displayed as zero on a curve may only be small. All rates, steps, thresholds and energy units belong to these experiments.
