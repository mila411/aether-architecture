# Weft

**Who chose the next light?** · Independent construction 20 · [Open the observatory](https://mila411.github.io/aether-architecture/weft/) · [Offline](index.html) · [Field note](../notes/ETHER_WEFT.md) · [Design record](PROTOCOL.md) · [Rust](../../research/aether-weft/)

The source turns dark after one lap. It lights again with the opposite sign. Nothing has chosen a direction, supplied a fresh draw, or told the source that a lap is over. The reader releases everything it caught. It has forgotten the last sign.

| Question | Workbench | Derivation |
| --- | --- | --- |
| Can a dark state emit under a deterministic symmetric law? | [Look inside the dark](index.html#clasp) · [Test the old lamps](index.html#phase) | [Motion and the bridge from Riffle](MOTION.md) |
| What must a reader keep to recognize a return? | [Change the signs](index.html#ear) | [Local contact, binding and delivery](CONTACT.md) |
| Could an accident have looked the same? | [Wait indefinitely](index.html#judge) · [Lose the dates](index.html#gaps) | [Two laws and two monitors](EVIDENCE.md) |
| Can spending the first crest prevent the next? | [Choose who can work](index.html#pool) · [Take a walk](index.html#receipt) | [The seven-site sweep](SWEEP.md) |
| Must a whole world recur for its light to recur? | [Superpose two histories](index.html#twins) · [Break the equality](index.html#probe) | [Continuous controls](ELASTIC.md) |

All quantities belong to the stated models. The comparison materials, the passive laboratory and the charged reader have different powers. No stochastic sampling supplies any fraction. A repeated optical value, an exact return of all motion and evidence identifying a source are three different outcomes.

[Solver and evidence revision](https://github.com/mila411/aether-architecture/commit/dfe25ab33e9632a71c3630313801c03cd625fe08) · [Offline projection revision](https://github.com/mila411/aether-architecture/commit/4c94adc72a3094dd5b1f6ca761a87d353ddc21ff)

## Try a collision

Run at the workspace root with the default target directory. Weft uses the Rust standard library. Its measurement example also uses the existing local Riffle and Ebb crates. No external services are required.

```sh
cargo build --release --offline --locked -p aether-ebb -j 1 --bin ebb
cargo build --release --offline --locked -p aether-weft -j 1 --bin weft --example weft_measure
bin=target/release/weft

"$bin" flight free abab 4
"$bin" flight through abab 4
"$bin" contact clasp ahqqqqq 14
"$bin" contact clasp a.qqqqq 14
"$bin" contact clasp ahqqqqh 14
"$bin" contact compare ahqqqqq 14
```

`a` and `b` are opposite dark triples, `q` a slow balanced pair, `h` one of each of the four velocities and `.` a vacancy. A field of counts is printed as `x.y.z.w` in order +1, −1, +2, −2. Energy columns ending in `2` are doubled. `contact` stops on zero or multiple eligible senders. `flight` advances all sites together. Watch `light`, `pocket` and `cells` at 0, 7 and 14. Compare the energy required for the same light.

## Give a separate reader only the light

```sh
"$bin" shine abab point 5 | "$bin" judge 4 point
printf '0\n4\n' | "$bin" judge 4 point
printf '0\n4\n' | "$bin" gaps levels
printf '2\n0\n2\n' | "$bin" rises | "$bin" gaps levels
printf '2\n0\n2\n' | "$bin" rises | "$bin" gaps rises
```

`judge` assumes consecutive readings from flight one of an unknown all-triple word of length 3…6. Choose `point`, `magnitude`, `presence`, `field` or `population` at both ends. It prints a verdict, the two integer weights and a common denominator. `gaps` only excludes impossible closed histories at one site on the four-site ring. It tolerates arbitrary omissions. `rises` must see the actual levels, including darkness. Its receiver can trust the transitions or treat them as bare levels. Repeat a single notice twice and an unwarranted trust in the channel excludes the real world.

## Spend a crest

```sh
"$bin" drift 7 | awk -F, 'NR > 1 && $5 != 0 { n++ } END { print n }'
"$bin" take aaabbab 1111111 19 | tail -n 1
"$bin" work aaabbab 1111101 45 | target/release/ebb standby never
"$bin" work abababa 1111111 90 | target/release/ebb standby never
printf '2 -2 -2 2 -2 3 -2\n' | "$bin" receipt
```

There are 28 drifting preparations. A bit in the mask opens a site, starting at zero on the left. The pipes report `original`, then in the separate two-payment run `original` and `duplicate`. The receipt reads `1 5`. Try [the same seven values from an unspent field](walks.csv).

## Check another material

```sh
"$bin" twins 0 6.283185307179586
"$bin" string aaabbab 14
```

The two energies at x = 0 are 1.70711 and 1.47103 despite identical light. In the separate string the seven letters choose the signs of strain at birth. Compare the first three readings with the next three in reverse order.

## Reproduce all 31 tables

The following commands regenerate 9,788 data rows in a new directory. Four of the experiments also run with separate local processes. The two versions must agree. The archived floating samples were taken with Rust 1.89.0 on arm64 macOS. Library trigonometric functions and printed low bits can vary across targets. The byte check deliberately reports such a difference. Inspect it before drawing conclusions about the dynamics.

```sh
(
  set -eu
  export CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true
  cargo build --release --offline --locked -j 1 -p aether-ebb --bin ebb
  cargo build --release --offline --locked -j 1 -p aether-weft --bin weft --example weft_measure
  cargo test --release --offline --locked -j 1 -p aether-weft -- --test-threads=1
  measure=target/release/examples/weft_measure
  fresh="$(mktemp -d)"
  printf 'Measurements in %s\n' "$fresh"
  for name in bridge division scales tracks circuit audition sizes locations orders \
    costs signs curves forever graph incoming twins perturb echoes echo_counts \
    sevens masks panels walks waited wires judges standby lamps dial gaps rises
  do
    "$measure" "$name" > "$fresh/$name.csv"
  done
  for name in wires judges standby rises
  do
    "$measure" "$name-native" > "$fresh/$name-native.txt"
    cmp "$fresh/$name.csv" "$fresh/$name-native.txt"
  done
  rustc --edition 2021 -D warnings -C overflow-checks=yes -C opt-level=1 tools/check_weft.rs -o "$fresh/check"
  rustc --edition 2021 -D warnings tools/weft_room.rs -o "$fresh/room"
  "$fresh/check" "$fresh"
  "$fresh/room" --check
)
```

The [independent checker](../../tools/check_weft.rs) has no crate imports. It checks the inventory, headers, row counts and regression fingerprints. It separately reconstructs collisions, lamp phases, collector masks and the four-site transition graph, checks the absorption and exclusion certificates, and audits selected reader and continuum results. Without a directory argument it checks the archive alone. The [room tool](../../tools/weft_room.rs) verifies 20 embedded tables verbatim. Use `--write` to refresh just the embedded records after review.

## Data map

| Experiment | Records |
| --- | --- |
| The inheritance from Riffle | [Dark packets](bridge.csv) · [Opposite lamps](lamps.csv) · [Partial step](dial.csv) |
| Motion | [Sample paths](tracks.csv) · [Copy number](division.csv) · [Ring sizes](scales.csv) |
| A body in the ring | [Whole ring](circuit.csv) · [Inside](audition.csv) · [Sizes](sizes.csv) · [Placements](locations.csv) |
| Split deliveries | [Reachable orders](orders.csv) · [Peer processes](wires.csv) |
| Cost of a comparison | [All signs](signs.csv) · [Visits](costs.csv) |
| Evidence with dates | [Finite prefixes](curves.csv) · [Infinite records](forever.csv) · [States](graph.csv) · [Edges](incoming.csv) · [Judges](judges.csv) |
| Evidence without dates | [Exclusion certificates](gaps.csv) · [Rises and replays](rises.csv) |
| Spending the wave | [All starts](sevens.csv) · [Every placement](masks.csv) · [Every phase](waited.csv) · [Before and after](panels.csv) · [Walks](walks.csv) · [Standby](standby.csv) |
| Continuous controls | [Twins](twins.csv) · [Perturbation](perturb.csv) · [String](echoes.csv) · [Enumeration](echo_counts.csv) |
