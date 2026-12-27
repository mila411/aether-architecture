# Chime · Can the sender hear the work?

Construction 28 · [Open the observatory](https://mila411.github.io/aether-architecture/chime/) · [Offline](index.html) · [Field note](../notes/ETHER_CHIME.md) · [Previous · Yoke](../yoke/README.md)

The sender heard a sound before any reply could get back. It waited. The reply arrived. The sender reconstructed the motion of the far mass. It was still possible to be wrong about the job.

We replaced two perfect absorbers with masses on springs. A third line carries the reaction of a load back to a moving optical divider. Light in this construction is a signed field on a line of unit impedance. The model asks what a digital light-bearing medium can do under those laws. All quantities are in simulation units.

## Try the two experiments

Build from the repository root with a stable Rust toolchain. The workspace forbids unsafe code and uses local crates only. No broker or network service participates.

```sh
cargo build --release --locked --offline -j 1 -p aether-chime -p aether-ebb --bins
bin=target/release/chime
ebb=target/release/ebb
"$bin" arm tuned shaft 2048
"$bin" arm tuned idle 2048
"$bin" expose tuned shaft 2048 | "$bin" read tuned 2048 budget 5 | "$ebb" standby 1
"$bin" expose tuned idle 2048 | "$bin" read tuned 2048 budget 5 | "$ebb" standby 1
"$bin" line ++ 2.25 1 2048 | "$bin" catch
"$bin" line +- 2.25 1 2048 | "$bin" catch
```

**A service fails.** The two pipes to Ebb both say `original` then `wait`. In one the left stroke happened at **12.134770**. In the other it costs more than the shaft can ever afford. All **32,768** right strips match bit for bit, including light from a moving absorber. The load paid the same report fee in both worlds. It spent the rest differently. [Try changing the use of the resistance](index.html#receipt).

**An instrument works.** One line says `long`, the other `short`. The catches know only local velocity. An identical material on two different lengths pays for a second turn on a different line according to the relative signs of the two exposures. A gap of 1.5 gives a wrong answer. At 2.5 both can fire. [Find the working intervals](index.html#chime).

## What came back?

We stopped incoming light at the far mass just after its first purchase. We let only the light from that dark interval reach the bearing. It carried **0.00094268**. One stroke costs **0.0078125**. The following results use a second drive of amplitude 1.28125 relative to the first, selected after the original amplitude failed.

| Sign on the last pulse | Divert the glow to heat | Return it to the bearing |
|---|---:|---:|
| Same | 1 stroke | 2 strokes |
| Reversed | 2 strokes | 1 stroke |

The two rows share the same glow. It changes the use of the incoming power. The first purchase stays paid. [Isolate that contribution](index.html#return) or [remove the screens](index.html#jobs). The two-length device above has **no screens**.

## Notebook

| Question | Evidence |
|---|---|
| What was decided before measuring? | [Protocol and historical starting points](PROTOCOL.md) |
| Which parts can store energy? | [End equation, bearing and accounts](CONTACT.md) · [Change the material](index.html#material) |
| How far can a sender see? | [Receipts, inverse and counterexample](OBSERVER.md) · [Calibration](index.html#reader) |
| Was a reflection enough? | [Admit only the free motion](RETURN.md) |
| Can anything use this dependence? | [Chime and its failures](CHIME.md) |
| What survives a different numerical scheme? | [Independent integration and lost resolution](CHECKS.md) |
| Where are the rejected trials? | [All 21 tables](TABLES.md) · [Rust library](../../research/aether-chime/src/lib.rs) |

## Replay

The room embeds selected Rust records and needs no connection. For a full reproduction use a fresh directory. Run these commands at the root after building both binaries above. The process group looks for those two executables next to the examples directory. A custom Cargo target directory requires the corresponding path in `build`.

```sh
set -eu
cargo test --release --offline --locked -j 1 -p aether-chime --all-targets -- --test-threads=1
cargo build --release --offline --locked -j 1 -p aether-chime --examples
build=target/release/examples
out="$(mktemp -d)"
for group in posts materials loads scan search dark processes
do
    "$build/chime_measure" "$group" "$out"
done
"$build/chime_audit" > "$out/audit.csv"
"$build/chime_audit" replay > "$out/replay.csv"
"$build/chime_audit" stress > "$out/stress.csv"
rustc --edition 2021 tools/check_chime.rs -o "$out/check"
"$out/check" "$out"
rustc --edition 2021 tools/chime_room.rs -o "$out/room"
"$out/room"
```

The checker compares 15,657 data rows, then recomputes balances, bounds and key comparisons without linking a simulator. The room tool checks the embedded extracts. Its explicit `--write` option refreshes the HTML after the tables have been checked. Results here use 2,048 strips per unit unless a different spacing is stated. A dash in an event column means no event during the visible interval.
