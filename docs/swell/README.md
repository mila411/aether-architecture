# Swell

**Can a job already in motion lose its chance to finish?** · Independent construction 21 · [Open the observatory](https://mila411.github.io/aether-architecture/swell/) · [Offline](index.html) · [Field note](../notes/ETHER_SWELL.md) · [Design](PROTOCOL.md) · [Rust](../../research/aether-swell/)

The first shaft has turned. The second is moving. When the first shaft's reaction reaches the second at time 4, both are still receiving light. The second ends up less than a tenth of a turn short. Send the same reaction elsewhere and both finish.

| Question | Workbench | Equations and limits |
| --- | --- | --- |
| Can a reaction remove a turn already under way? | [Connect, divert or lock](index.html#handoff) · [Try a receipt](index.html#receipt) | [Shaft, proof and processes](WORK.md#make-the-shaft-itself-radiate) |
| What can a body see without darkness? | [Watch the ring](index.html#blind) · [Spend the difference](index.html#steer) | [Two transverse modes](READING.md) |
| What does an extra reading cost? | [Change the tap](index.html#price) | [Energy and time](READING.md#spending-the-evidence) |
| Does the second peak require a second source? | [Split the light](index.html#fork) · [Try three peaks](index.html#ports) | [Source and resonator](LIGHT.md) |
| Does shorter travel always help? | [Delay the return](index.html#pathways) · [Remove a tooth](index.html#rack) | [Optical return and runner](WORK.md) |
| Which parts of Weft still work? | [Ask the old reader](index.html#weft) | [Continuous exchange and a scalar ring](CONTACT.md) |

All times are coordinates of the external laboratory. No internal collision receives a list of events, a reset, a count of wave peaks, a work deadline or a notice that another worker has finished. The media have prepared motion, local response times, assigned paths and selected material laws. These are existence experiments. Some give analytic identities, some give outward-rounded bounds and others are numerical.

[Solver revision](https://github.com/mila411/aether-architecture/commit/3f2b378d583415f1651441d1b1fe37e2d989f6f0) · [Evidence revision](https://github.com/mila411/aether-architecture/commit/8c2580fe45307ff844bf92d0f8b8e207d6487f07) · [Independent audit](https://github.com/mila411/aether-architecture/commit/411921a6a728601166a9bff6ff02add6dc7b0481)

## Run the instruments

Work from the workspace root. The solver and CLI use only the Rust standard library. The measurement example also uses the existing local Ebb and Weft libraries. For process comparisons build their binaries too. No network services, device drivers or external crates are required.

```sh
cargo build --release --locked --offline -j 1 -p aether-ebb --bin ebb
cargo build --release --locked --offline -j 1 -p aether-weft --bin weft
cargo build --release --locked --offline -j 1 -p aether-swell --bin swell --example swell_measure
bin=target/release/swell
"$bin" --help
"$bin" shaft coupled 1 4 0.9 0.45 4
"$bin" shaft diverted 1 4 0.9 0.45 16
"$bin" prove box
```

The `shaft` arguments are route, radiative impedance, path length, polarization overlap, second input share and observation time. The last column of `prove` is the fixed-point denominator. Use regions `nominal`, `box`, `weak`, `heavy` and `long`. Try sending the lifetime work audit to the same receiver in different installations.

```sh
for path in coupled locked diverted
do
  "$bin" work "$path" box | target/release/ebb standby never
done
"$bin" work coupled heavy | target/release/ebb standby never
printf 'W\nW\n' | target/release/ebb standby never
```

The connected and locked preparations report one stroke each, from different physical drives. Diversion reports two. Heavy loading of both coupled drives gives no stroke. The manually repeated record sounds like two genuine strokes.

```sh
for world in one two
do
  "$bin" wave "$world" 0.375 | "$bin" presence | target/release/weft rises
  "$bin" steer "$world" 0.75 1.0471975511965976 empty 4 | "$bin" read order
  "$bin" sense quartic "$world" 0.375 1 256 0.6 512 | "$bin" read contrast
done
"$bin" fork split 1.5 4.75
"$bin" fork pair 1.5 4.75
"$bin" lobes 31
"$bin" crossing 0.5 3 0.8 0.5
"$bin" rack teeth sum 1.5
"$bin" rack gap sum 1.5
"$bin" melt pairs abab
```

`wave` and `ring` use the scalar ring. `steer` uses the two-component ring and reads the store outputs only. Its arguments are the unprobed preparation, fraction extracted, extra path, initial arm and age. `sense` uses long prefilled lines, then an instrument, shape, contrast, tap strength, relaxation time, initial phase and age. `lobes` uses the integer numerator of the complex amplitude in [the resonator](LIGHT.md). Neither reading process receives the parameters used to produce its input. A report of `even` means equality of the supplied powers at the available precision.

## Replay the evidence

```sh
cargo test --release --locked --offline -j 1 -p aether-swell -- --test-threads=1
(
  set -eu
  measure=target/release/examples/swell_measure
  fresh="$(mktemp -d)"
  printf 'Measurements in %s\n' "$fresh"
  for name in bridge flux refine ring places taps orbit direction steering duration late \
    fork extrema resonance marginal tracks travel steps \
    lengths crossing regions shafts motors boxes rises meters standby
  do
    "$measure" "$name" > "$fresh/$name.csv"
  done
  for name in rises meters standby
  do
    "$measure" "$name-native" > "$fresh/$name-native.txt"
    cmp "$fresh/$name.csv" "$fresh/$name-native.txt"
  done
  rustc --edition 2021 -D warnings -C overflow-checks=yes -C opt-level=1 tools/check_swell.rs -o "$fresh/check"
  rustc --edition 2021 -D warnings tools/swell_room.rs -o "$fresh/room"
  "$fresh/check" "$fresh"
  "$fresh/room" --check
)
```

The [standalone checker](../../tools/check_swell.rs) reads all 27 tables, checks their inventory, headers, row counts, regression fingerprints and selected physical results. It also joins the original seven-site data by word. It independently recomputes powers, response, extrema brackets by numerical sign checks, path returns, mechanical travel, corner cases of the integer regions and process replies. The [solver](../../research/aether-swell/src/enclosure.rs) supplies the integer proof over whole regions. Without a directory argument the checker runs on the archive alone. With one, it also requires the regenerated 14,697 rows to agree byte for byte. Last-place rounding of transcendental functions may vary by platform. Inspect any difference before updating an archive.

The [room tool](../../tools/swell_room.rs) compares 20 embedded tables against their CSV sources. Use `--write` to refresh the embedded records after review. Each figure joins samples or shows an algebraic projection of measured columns. The laboratory play control does not advance the Rust equations.

## Data map

| Topic | Records |
| --- | --- |
| Continuous exchange | [128 words](bridge.csv) · [Trajectories](flux.csv) · [Step refinement](refine.csv) |
| Scalar observer | [Ring](ring.csv) · [Off-centre probes](places.csv) · [Charged chambers](taps.csv) |
| Two-component observer | [Unprobed](orbit.csv) · [After reading](late.csv) · [Power and travel](direction.csv) · [Path length](steering.csv) · [Extraction strength](duration.csv) |
| What a peak counts | [Two origins](fork.csv) · [Extrema](extrema.csv) · [Fields](resonance.csv) · [Marginal work](marginal.csv) |
| One runner | [Motion](tracks.csv) · [Spacing](travel.csv) · [Convergence](steps.csv) |
| Optical return | [Lengths](lengths.csv) · [In flight](crossing.csv) · [Coupling and share](regions.csv) |
| Shaft radiation | [Time histories](shafts.csv) · [Impedance](motors.csv) · [Integer enclosures](boxes.csv) |
| Separate processes | [Weft](rises.csv) · [Paired powers](meters.csv) · [Ebb](standby.csv) |

The manuscript remains at its earlier scope. [Next question](../../ROADMAP.md) · [Earlier construction](../weft/README.md)
