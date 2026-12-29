# Drum · Two marks in the dark

Construction 32 · [Open the observatory](https://mila411.github.io/aether-architecture/drum/#dark) · [Offline](index.html) · [Field note](../notes/ETHER_DRUM.md) · [Rust](../../research/aether-drum/src/lib.rs) · [Plan before the sweeps](PROTOCOL.md)

On a ring of length 16 a reader received two positions, $+0.5$ and $-0.5$. It subtracted them and recovered the time between two illuminations. It averaged them and recovered the position of the pair.

We moved the pair half a unit to the right, lit both spots together and waited. For the first 816 steps at 64 sites per unit, **every measured value inside the receiving strip agreed** with the first run. The second position was $+0.5$.

Then a standby process asked for the original light again. It obtained the same two positions as the shifted pair. Neither source had moved.

In a separate experiment we lit the opposite side of the skin just as both elastic waves arrived. At a quarter dose the new light took back 99.97% of the energy the first light had left there. We had to examine the remaining motion to find out why the ring could not come completely to rest.

## Try it

Run at the repository root with Rust and Cargo. The binary uses the Rust standard library alone.

```sh
cargo build --release --offline --locked -p aether-drum -j 1
d=target/release/drum
"$d" marks 1 0
"$d" marks 1 0 | "$d" infer
"$d" marks 0 0.5 | "$d" infer
"$d" marks 1 1 | "$d" infer
"$d" inspect 1 0 19
```

The command starts the earliest spot at zero. The equal-history comparison above delays the simultaneous pair by half a unit as well, leaving the positions unchanged. The first two inferred pairs are $(1,0)$ and $(0,0.5)$. The third is approximately $(1.463826,-0.231913)$. Both numbers are wrong. The first meeting missed the strip. An unrelated later episode supplied a perfectly readable position.

```sh
for g in 0 1 2 4 14; do "$d" order "$g" | "$d" read; done
printf 'original\n' | "$d" exchange 6
printf 'copy\n' | "$d" exchange 6
```

The optical reader reports `tie tie L tie L`. The last two commands report the same two optical energies at time 2, then continue the existing ring through time 26. The first produces three marks. A copy produces five. The [live process experiment](RETURN.md#the-standby) lets Ebb make this choice.

## Which question?

| Question | Observation | Test |
| --- | --- | --- |
| How many waves did the lamp launch? | Three descriptions of a field give the same digital history. A sign can survive in the outgoing light while disappearing from pressure. | [The shared turn](MEDIUM.md) · [Fields](identity.csv) |
| Is the order visible? | The earlier spot returns more light inside a window set by elastic travel. The window returns after a circuit. An imbalance of 0.05% per spot can reverse a reading. | [Independent prediction](ORDER.md) · [Try a different detector](index.html#order) |
| Can a dark place measure light? | A passive strip writes the delay into two work positions. At each of three resolutions 57 preparations work, 44 give incorrect pairs and 52 leave just one position by the cut. | [The instrument](WRITING.md) · [All 153 settings](index.html#strip) |
| What if a retry becomes the second mark? | Two different circumferences and histories can agree through both deliveries, including the complete strip motion. Moving the copy one step breaks the agreement. | [The short ring](RETURN.md#the-short-ring) · [Compare](index.html#alias) |
| Can a new light find the work? | A weak paid probe can resolve a load. Another probe can change the work with no visible difference between the two loads. | [Two comparisons](RETURN.md#a-probe) · [Intervene](index.html#probe) |
| Can another push undo the first? | Equal opposed doses cancel the leading waves. The remaining energy scales close to the fourth power of the incident energy. Matching the returning energy alone still leaves motion. | [What survives](ANTIPODES.md) · [Turn the beam over](index.html#antipodes) |

The ring, the shape of the turn, the resistance and the initial optical section are supplied. A laboratory can segment work and hand the positions to a reader. This construction leaves the clock, spatial reference, preparation of the lamp and cost of reading the result outside the instrument. All claims concern this model and the stated cuts. The [older independent guides](../bellows/README.md) remain executable.

## Reproduction

[Table definitions](TABLES.md) · [Conservation and independent checks](CHECKS.md) · [Construction record](../notes/ETHER_DRUM.md)

The short suite includes the complete local time comparison, the native process exchange, the independent pressure calculations and the old Bellows control. The latter uses a local development dependency. Use a fresh output directory. Adjust `target/release` if Cargo writes elsewhere.

```sh
cargo build --release --offline --locked -j 1 -p aether-ebb --bin ebb
cargo build --release --offline --locked -j 1 -p aether-drum --bin drum --examples
cargo test --release --offline --locked -j 1 -p aether-drum --all-targets -- --test-threads=1
tmp=$(mktemp -d)
e=target/release/examples
"$e/drum_measure" "$tmp/run" core
"$e/drum_controls" "$tmp/run"
"$e/drum_acoustic" > "$tmp/run/weak.csv"
"$e/drum_characteristics" > "$tmp/run/characteristics.csv"
"$e/drum_normal" "$tmp/run" core
"$e/drum_quartic" > "$tmp/run/quartic.csv"
"$e/drum_quartic" --copies > "$tmp/run/correction.csv"
"$e/drum_precision" "$tmp/run" core
rustc --edition 2021 --test tools/check_drum.rs -o "$tmp/check-tests"
"$tmp/check-tests" --test-threads=1
rustc -O --edition 2021 tools/check_drum.rs -o "$tmp/check"
"$tmp/check" --core "$tmp/run"
rustc -O --edition 2021 tools/drum_room.rs -o "$tmp/room"
"$tmp/room"
```

The short check covers 10,196 rows. The eight additional tables below require more computation, including a mesh with 512 sites per unit. The reference sweeps ran on a CPU in a separate, offline environment. Continue in the same shell and directory to check all 12,272 rows.

```sh
"$e/drum_measure" "$tmp/run" extend
"$e/drum_normal" "$tmp/run" extend
"$e/drum_precision" "$tmp/run" extend
"$tmp/check" "$tmp/run"
```

Alternatively run `all` once in place of `core` and `extend`. The directory writers refuse to overwrite a table. Use a fresh directory for the four redirected streams as well. The room checker compares embedded data against the tracked files. Its explicit `--write` mode refreshes only the embedded block after the archive has been reviewed.

The 30 main tables have one [native companion](native/alias.csv). One control differs by a single sample in the first detectable bit difference. The verifier accepts either entire measured record and requires the central counterexample on both builds. [Details](CHECKS.md#the-one-step-disagreement).
