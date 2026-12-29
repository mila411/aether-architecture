# Reproducing Harp

[Construction 34](README.md) · [Data dictionary](TABLES.md) · [Contact law](MEDIUM.md) · [Standalone verifier](../../tools/check_harp.rs)

## Check a saved experiment

From the repository root, use a single shell. These commands work offline. There are no Rust package downloads. The runtime has no dependencies on other crates. Four shared propagation files are part of this checkout. The only test dependency is the previous [Coil](../../research/aether-coil/) crate in the same workspace.

~~~sh
set -eu
work=$(mktemp -d)
export CARGO_TARGET_DIR="$work/target"
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1
export CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true
cargo test --release --offline --locked -j 1 -p aether-harp --all-targets -- --test-threads=1
cargo test --release --offline --locked -j 1 -p aether-harp --doc
rustc --edition 2021 --test -D warnings tools/check_harp.rs -o "$work/check-tests"
"$work/check-tests" --test-threads=1
rustc --edition 2021 -O -D warnings -C overflow-checks=yes tools/check_harp.rs -o "$work/check"
"$work/check"
rustc --edition 2021 -D warnings tools/harp_room.rs -o "$work/room"
"$work/room"
~~~

The recorded run passed 40 Cargo tests and two verifier tests. The [room checker](../../tools/harp_room.rs) reconstructs 10,608 selected rows from 14 tables in memory. Its explicit `--write` mode replaces the embedded selection in [the observatory](index.html). The page displays recorded data. Moving a control never starts a simulation.

[The archive verifier](../../tools/check_harp.rs) checks the exact 40 CSV filenames, headers, representations, finite values, counts and byte checksums on 42,598 records. The FNV checksums detect accidental changes. The checker does not link the simulator. It also tests selected claims.

* [Harmonic motion](../../tools/harp/spectrum.rs) compares the independent contractions, three contributions to incomplete cancellation, causal supports, replacements and phase changes.
* [Confinement](../../tools/harp/wells.rs) checks energy in barrier units, signs, crossing dates, marks and their release. [The local map](../../tools/harp/rest.rs) streams the initial characteristics by indexing the two directions, reconstructs the 112 incident speeds, checks all endpoint labels, overlaps and the reported face inequalities. To rebuild the actual integer enclosures run `harp_rest` below.
* [The lamp](../../tools/harp/lamp.rs) checks observations, quantized prefixes, indistinguishable histories and first changes. [The rotor](../../tools/harp/rotor.rs) checks candidate selection, compression intervals and the cost of absorption.
* [The two springs](../../tools/harp/duet.rs) checks the four control operations and four lifetimes. [Sign controls](../../tools/harp/turn.rs) check the six free phases, work signs, local energy and the corresponding unguarded roads. The generator also compares the complete per-site energy vector at each intervention.
* [The two rotor pairs](../../tools/harp/split.rs) check the mechanical and optical prerequisites, all saved decisions and the first and best eligible samples. On three grids the checker reconstructs switching and acceptance from every illuminated sample for all four histories. Elsewhere it can check consistency of the retained values. It cannot recover omitted planes.

The physics checks include the old road with zero load, Coil's unidirectional payment, exact per-site sign controls, branches that take stored energy away with them, the [saddle](../../research/aether-harp/tests/cell.rs) and [free flight after contact](../../research/aether-harp/tests/duet.rs). [Process tests](../../research/aether-harp/tests/cli.rs) start native senders and fresh readers, including rejection of malformed streams and identical nonempty observations with and without a press.

## Small reruns

Continue in the shell above. Each experiment writes into a **new** directory. The sample options belong to the measurement programs. The main instrument takes the name and a time limit.

~~~sh
cargo build --release --offline --locked -j 1 -p aether-harp --bin harp --example harp_duet --example harp_turn --example harp_split
h="$CARGO_TARGET_DIR/release/harp"
e="$CARGO_TARGET_DIR/release/examples"
"$e/harp_duet" --sample "$work/two"
"$e/harp_turn" "$work/signs" --sample
"$e/harp_split" --sample "$work/read"
"$h" run duet 10 64 both
"$h" wheels duet 24 | "$h" compare
"$h" bench wheels once 24 | "$h" compare
"$h" bench wheels late 48 | "$h" compare
~~~

Expect a refund on the second drive and a compression on section 512 in the sign control. Expect `PRESS` with the extra springs in place, `PRESS` after removal and silence after late installation. [Both changes](SPLIT.md#one-road-at-a-time) are bench operations. The time limit ends the laboratory's observation. No sample signifies that there is no more light to come.

## Full recomputation

Use a CPU worker for the following sweeps. They can take many minutes. A compatible build can target Linux from the same sources. Keep the variables above and use a clean scratch directory. The first program reads the measured pressure map of Coil. Every coupled experiment starts its own optical field. Each call to `harp_port` without a mode launches its own native process tests.

~~~sh
cargo build --release --offline --locked -j 1 -p aether-harp --bins --examples
e="$CARGO_TARGET_DIR/release/examples"
mkdir "$work/fresh"
"$e/harp_frozen" docs/coil/pixels.csv > "$work/fresh/frozen.csv"
"$e/harp_frozen" --dense docs/coil/pixels.csv > "$work/fresh/dense.csv"
for name in spectrum cone phase search wells window rest port scale pad balance motion duet turn split
do
    "$e/harp_$name" "$work/$name"
    cp "$work/$name/"*.csv "$work/fresh/"
done
"$e/harp_rest" "$work/replayed" docs/harp/rest_seed.csv
cmp docs/harp/rest_seed.csv "$work/replayed/rest_seed.csv"
~~~

For a CPU-only replication, retain the four independent T4 tables as references. To repeat them separately, follow [the time-pair sum](GPU.md) using `pixels.csv` and [the local nonlinear calculation](WINDOW.md#optional-device-cell) using `seed.csv`. Put those four outputs into `fresh` in place of the copied references. The latter path uses the optional device software. The Rust build and replay need none of it.

~~~sh
for table in device minima accelerated blocks
do
    cp "docs/harp/$table.csv" "$work/fresh/"
done
"$work/check" "$work/fresh"
~~~

The last command compares every byte, including line endings, to the stored tables. `"$work/check" --claims "$work/fresh"` checks structure and selected claims without requiring byte equality from the new files. It can also fail on another platform. Preserve any differences. Even the order of summation or the trigonometric preparation of one plane can affect a late result. On a replay of [the local rest test](REST.md), only the front characteristics in the integer continuation come from the file. A full local launch still supplies the floating controls.

## Reference executions

The measurements used rustc 1.89.0, edition 2021, target `x86_64-unknown-linux-musl` with `-O -C linker=rust-lld -C panic=abort -C strip=symbols -C codegen-units=1 -C overflow-checks=yes` and remapped paths. Each example was built with `rustc` against `aether_harp` compiled from `src/lib.rs`, apart from the standalone `harp_frozen`. Executable digests identify these builds. Different paths and compilers can change them.

The first fourteen Rust programs ran twice each on Kaggle CPUs with networking disabled. Both outputs of each archived program agreed byte for byte. Of these executables, the frozen calculation stayed identical. Rebuilding after the guarded contact and sign controls changed the other thirteen. A fresh Colab CPU run of those thirteen matched the SHA-256 of all 31 corresponding Kaggle tables. The last two experiments, `harp_turn` and `harp_split`, each ran twice with identical output on Colab CPU. The full set of 36 Rust tables and four Colab T4 tables was assembled again from their outputs and compared byte for byte. No serial CPU solver or GPU run establishes a limit as the lattice spacing tends to zero.

~~~text
4f14d741eb78fc8a08bd759c0aea721543181a7e2726018b0a01d31f75429370  harp_balance
83a1ba58765fa9c911b31643c5476a5e8727b3e7546d0b9e7fe68a3e1b7cf334  harp_cone
d85a4ef68cccdf5c4ca796f033df66a242528d97419131a0bbcaff5750c32b87  harp_duet
19844669f8b5aa79cb42e6da320e2df67fb36c6132ec3e665273aca66f5a931b  harp_frozen
9a04ca3db1a06de8143c8e667c6a58530f93fc836f429e8bfdca684135781a3d  harp_motion
8de9c996e5fa5df8ea0584127a5ef4b20b782ed3cea17f8c593897123d76891d  harp_pad
5223fbf0392d8c439e0f52563efbed13219110b1eeaae71e624b906c25db685d  harp_phase
330345dc23344038ec10a9a734476f08ac6d632cb51077bb0842fce4bc8ecf02  harp_port
fb53033a7167980062b6a5fb7d123ade39a0fcc8c6646f20c2e557dec9b519c7  harp_rest
94af779fd3ef8eef682e9eddae7f257d84dc7e5f5ea7462fff664f5f3870d569  harp_scale
22f213704df2d7f04763fd530f04c36c97f81208b679f43f70e77b5982199824  harp_search
492966b10d1f0759ee8ba519119b7f2f621efacfa966d0a8c10386579dcf51c1  harp_spectrum
4261fd3458c7ecec75b9776a36aecd8c218f7316dfc191db30bea02b291654a7  harp_split
54961cebcbeb89f78bb48b9d679882900866159be417b81b031568b79485afa7  harp_turn
2ba33d66a95cc34f90a1600dc87b698ca423e1597f1f4f9502062dda80984d00  harp_wells
c73a90c15dd1bab7332bc9178343ad0d21cc6fbcad342010b503311df1ad7be0  harp_window
~~~

The signed experimental record separates the [original predictions](PROTOCOL.md), [pad test](PAD_PLAN.md), [two-spring design](DUET_PLAN.md), [pilot calibration](DUET_MARK.md), [equal-energy test](TURN_PLAN.md) and [split display](SPLIT_PLAN.md). See [the failed initial enclosure](REST.md#where-the-numbers-came-from) and the [first unsuccessful scaling test](SCALE.md#the-first-attempt-failed). The early one-rotor threshold was selected after inspection. Treat the calibrated measurements as tests of particular preparations.
