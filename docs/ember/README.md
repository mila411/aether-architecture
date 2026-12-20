# Ember · A record made out of light

[Read the experiment](../notes/ETHER_EMBER.md) · [Open the offline observatory](index.html) · [Source](../../research/aether-ember/src) · [Initial plan](PROTOCOL.md)

A moving endpoint of a passive line wakes two still sources. At a plate, the light they exchange with the outside world nearly cancels on one side. The other side feeds a ring that lights the first source. A third, initially still, body lives on the dim side. One emitter runs out of work before its partner. For a while this is the brightest thing that has happened to the third body.

## Start with the circuit

Run at the repository root with Rust and Cargo. The only direct dependency is the existing local `aether-undertone` crate. The optical network uses memory and anonymous process pipes. It opens no socket and needs no external service.

```sh
cargo build --release --offline --locked -j 1 -p aether-ember --bin ember --example measure
s="${CARGO_TARGET_DIR:-target}/release/ember"
v="${CARGO_TARGET_DIR:-target}/release/examples/measure"
"$s" circuit
"$s" circuit cut
"$s" circuit rest
"$s" circuit weak
```

Compare the reported source debits with the lifetime of the witness. At the default preparation it is last lit at 136,483. After a single interruption it is last lit at 58,012, before either parent expires. The `rest` case has the same available work but no motion. The `weak` case reduces the initial speed by four orders of magnitude. The [default return path](../../research/aether-ember/src/circuit.rs) remains present from the first exposure.

## Take the machine apart

```sh
"$s" duet
"$s" run natural
"$s" run shutter
"$s" run passive
"$s" run local_cut
```

`duet` measures two far faces before adding the plate. `run` uses the plate and passive lines with the return removed. There are two initial endpoint kicks in this series. `natural` has no shutters. `shutter` interrupts exchange during [4096, 6144), while both paths to the plate remain open. `passive` removes the witness work. `local_cut` puts the receiver on another local cadence. All [scene names and interventions](../../research/aether-ember/src/bench.rs) are fixed in Rust. `trace NAME` emits one CSV row per receiver exposure including all three signed outputs. Use a file for the roughly 180,000 lines. The interactive room embeds measured bins of 128 contacts each, with no live solver or remote assets.

## Give two processes the same ticket

```sh
"$s" services
"$s" closed
"$s" second
"$s" late
```

Each row is an application offer. Look first at `death` and `shutter` at time 5,632. The same standby record accompanies a single spend in one world and a duplicate in the other. Compare `pause` with `app`, then `unborn` with and without optical return. In the last two commands an early tap interruption precedes a real death at 70,000. Compare the receiver's remaining work and the ticket at 71,024.

The four commands create and reap local child processes. The fault harness terminates only its own designated primary. Every native run also replays the same experiment in memory and compares all standby events and ticket outcomes. For an environment without child execution use `local`, `closed_local`, `replay` and `late_local` respectively. Those commands alone do not demonstrate process failure. See [what the parent can and cannot tell the children](SERVICES.md).

## Reproduce the archive

The sequence below uses the `s` and `v` values above. Use a new empty directory. Both multi-table commands create new files and refuse to replace existing results. The groups can be run separately in the same shell. Everything is serial. `dial`, `charges`, `tap_delay` and `circuit` are the longer individual controls.

```sh
set -eu
out=$(mktemp -d)
for name in solo pairs controls ports trajectory schedules birth tuning; do
    "$v" "$name" > "$out/$name.csv"
done
"$v" rings "$out"
"$v" joined "$out"
"$v" dial > "$out/dial.csv"
```

```sh
for name in barrier device widths light charges donor circuit feedback onset handoff tap_delay; do
    "$v" "$name" > "$out/$name.csv"
done
for name in services closed second late evidence; do
    "$s" "$name" > "$out/$name.csv"
done
```

```sh
rustc --edition=2021 tools/check_ember.rs -o "$out/check_ember"
"$out/check_ember" "$out"
rustc --edition=2021 --test tools/check_ember.rs -o "$out/check_tests"
"$out/check_tests"
rustc --edition=2021 tools/ember_room.rs -o "$out/ember_room"
"$out/ember_room" --check
cargo test --offline --locked -p aether-ember -p aether-undertone -j 1 -- --test-threads=1
```

The [archive checker](../../tools/check_ember.rs) reads all 33 tables and 76,377 data rows. It checks headers, ordering, lengths, exact discrete outcomes and the sampled optical words, with numeric tolerance for scientific-notation measurements (5 × 10⁻⁹ relative plus 10⁻²⁶⁰ absolute) and a separate ledger bound of 10⁻⁷. It recomputes selected classifications, checks the earlier orbit against the original table, selects the probe decoder again and checks ticket arithmetic. A change in libm or rounding can change a threshold crossing. Investigate any disagreement before replacing an archive. The [room builder](../../tools/ember_room.rs) prints a complete HTML file to stdout when invoked without arguments. Redirect it to a new file before replacing the existing room.

The reference run used `rustc 1.89.0` for `aarch64-apple-darwin` in release mode. The source and measurement tools are preserved in [7fb82f301](https://github.com/mila411/aether-architecture/tree/7fb82f3017939ddcef92e0e6691e014d0321d959/research/aether-ember). A second build in a separate target directory reproduced all 7,340,118 CSV bytes on the same machine. That is one implementation and platform.

## How to read the tables

Each field is a signed, energy-normalized optical amplitude. Powers are squared amplitudes and a window energy is their sum. Rates are per nominal contact unless identified as local. One nominal contact is 1,024 transport units. A comparison of opposite light histories includes the sign even when the intensity agrees. The work, angle, heat, detector and topology conventions are in [the stage note](../notes/ETHER_EMBER.md). All times and energies are dimensionless. Each row belongs to a specified intervention or run. Repeated windows, mirrors and control copies are correlated.

### A source and a path

| Records | Interpretation |
|---|---|
| [solo](solo.csv) | One row per 4,096 local contacts. `power` is the far-face mean. `exchange` is integrated energy on the near face. `spent_at` is the first empty store. `last_detected` is the latest individual far reading above 10⁻⁷ so far. Empty cells indicate no event or insufficient crossings. |
| [pairs](pairs.csv) · [controls](controls.csv) | [Phase criterion](PATHS.md). `detune` is the fractional link change in thousandths. `low` and `high` are unwrapped B minus A on the final half, `early` and `late` the ranges in each quarter. `credit` also requires a drifting disconnected twin. `missed` is projection loss. |
| [trajectory](trajectory.csv) · [ports](ports.csv) · [schedules](schedules.csv) | Phase windows end in nominal contacts. The signed free samples near interventions use absolute transport time `at`. `changed` counts bit differences between the causal burst scheduler and the time-ordered reference. |
| [birth](birth.csv) · [onset](onset.csv) | [A passive seed](BIRTH.md) or [the complete return circuit](CIRCUIT.md). `first_a/b`, `arrival_a/b` and `visible_a/b` are transport times. The latter two distinguish incident light from the first far energy above the stated floor. Zero means no detection. |

### The older machine

| Records | Interpretation |
|---|---|
| [triples](triples.csv) · [joint_triples](joint_triples.csv) | [Three sources and the periodic reference](RING.md) or [a split pair](JUNCTION.md). `first` and `last` count nominal exposures from the start of illumination, including 65,536 before closure. Individual `spent_*` values use transport units. Periodic controls use the withdrawal boundary. There is no third emitter in the joined series. `below` is the first time all remaining mobile energy is below 10⁻⁷. |
| [orbits](orbits.csv) · [joint_orbits](joint_orbits.csv) | Consecutive complete windows of width 240 in each stage. `fed` runs through the first depletion. `waning` runs through the last. `spent` starts on the next exposure. `p0…p2` integrate the three outlets. `leader` uses a fixed absolute margin. `visible` also checks total power. |
| [stays](stays.csv) · [joint_stays](joint_stays.csv) | Repeat at widths 240, 479 and 721. A change requires adjacent visible winners. A sustained stay lasts at least 2,048 contacts. A return requires sustained visits to both other outlets since a previous sustained lead here. Period bounds are zero without a return. Partial bins do not cross stages. |
| [tail](tail.csv) · [joint_tail](joint_tail.csv) | Time after the last debit. Keep motion and in-flight light separate from heat. `probe_change` integrates the squared field change caused by one flash on a copy. `cold_difference` compares this change to a cold ring's reply. The separate flash cost is 0.03. |
| [tuning](tuning.csv) · [dial](dial.csv) | Candidate source links and measured attenuation for the chosen power. The [position test](DIAL.md) uses `p0…p2` from the last 240 exposures up to first loss and `r0…r2` from a later probe. Outlets are zero-based. Empty positions and predictions are abstentions. |
| [handoff](handoff.csv) · [tap_delay](tap_delay.csv) | [Legacy transfer](HANDOFF.md) with one or two arms. `extra` is added flight on the receiver tap. The old two-arm criterion uses ±0.5, the new test ±0.8. One arm uses 0.2 and 0.6 in both. Class 0 is unresolved. A fixed upstream record supplies separate trials. `source_error` checks the source up to its free beams. Each downstream ledger counts only the light actually admitted. |

### Ember and the services

| Records | Interpretation |
|---|---|
| [barrier](barrier.csv) · [donor](donor.csv) | [Receiver selection](DEVICE.md). In the former `free` and `work` refer to the last 4,096 contacts in darkness. The [single donor test](../../research/aether-ember/examples/measure/donor.rs) scores only the second half of darkness for `late_glow`. It keeps the failed first setting. |
| [device](device.csv) · [widths](widths.csv) · [light](light.csv) | Continuous open-return trials. Start, duration and end use nominal contacts. Work and light event times in the first two tables use transport units. A zero event means it has not happened in the run. `lit_count` counts lit samples, `spells` counts episodes. `light` sums energy over 128 contacts and samples reserves and load at bin end. |
| [charges](charges.csv) | Vary A's initial work around a calibrated ratio to B. Depletions, gap and load times use transport units. Frequency uses positive crossings during lit, work-bearing readings with both parent stores empty. A zero frequency denotes insufficient evidence. |
| [circuit](circuit.csv) · [feedback](feedback.csv) | [One moving endpoint](../../research/aether-ember/src/circuit.rs). `spent_a/b` and `first_a/b` are in transport units. `woke`, `last`, `spent_witness` and bin ends are nominal contacts. `changes` and sustained stays count only the interval before either source exhausts. `returned` is an internal flow. `after_*` totals begin more than 1,024 nominal contacts after both sources empty. They are zero if that interval was never reached. |
| [services](services.csv) · [closed](closed.csv) · [evidence](evidence.csv) | Two actual children per scenario. `time` is nominal, `at` and first and last physical events are in transport units. Prefixes count consecutive exact standby records up to each offer. First and last events summarize the complete trial. Removed energy belongs to the killed child. `evidence` samples the open in-memory replay in hexadecimal IEEE 754 words. Native and local traces must agree at every exposure. |
| [second](second.csv) · [late](late.csv) | Paired histories with a late death, respectively without and with optical return. `equal_suffix` counts identical consecutive dark inputs up to this ticket. `incident_differences` compares incoming exchange fields cumulatively. `interval_max` resets after each ticket. |

The [service design](SERVICES.md) lists the intervention times and information available at each reader. A successful claim is an insertion in a process-local set. No project files, persistent services or real transactions participate in these failures.
