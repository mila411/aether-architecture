# Reproduce Cradle

[Walkthrough](README.md) · [Tables](TABLES.md) · [Experimental plan](PROTOCOL.md) · [Rust source](../../research/aether-cradle/)

Run from the repository root. This is Rust 2021 with the standard library. The examples also use the in-tree [Murmur](../../research/aether-murmur/) for a direct comparison. Cargo needs no registry packages for Cradle. Use one build job and one test thread. The room is a local HTML file with its own data.

## Start with a single draw

~~~sh
cargo build --release --offline --locked -p aether-cradle -j 1
c="${CARGO_TARGET_DIR:-target}/release/cradle"
"$c" run blank 0
"$c" run like 0
"$c" run buried 0
"$c" exchange 0
"$c" gauge 0 512 0.01
"$c" bridge like 0
"$c" unit like 0
"$c" edge 159
"$c" edge 159 16 probe
"$c" edge 402
~~~

The first three commands after the build compare the ordinary, written and interior-only lines. `run` uses U and V alone. `bridge` and `unit` add F. The optional last argument on these three commands sets the dose. The `Local sum` uses only B, X and the two local speeds. `Other W` and `Max gap` require the other chamber. `gauge` tests both orders with rounded readings. In `edge 159` look for tick 727, payments +0.442137431 and +0.438472804 and a missing crossing in the second case. At 16 ticks per unit with the probe first, both miss.

## Light checks

~~~sh
cargo fmt --check -p aether-cradle
cargo test --release --offline --locked -j 1 -p aether-cradle --all-targets -- --test-threads=1
cargo clippy --release --offline --locked -j 1 -p aether-cradle --all-targets -- -D warnings
d="$(mktemp -d)"
rustc --edition=2021 -O -D warnings tools/check_cradle.rs -o "$d/check"
rustc --edition=2021 -O -D warnings --test tools/check_cradle.rs -o "$d/tests"
rustc --edition=2021 -O -D warnings tools/cradle_room.rs -o "$d/room"
"$d/tests" --test-threads=1
"$d/check"
"$d/room"
~~~

- The [library tests](../../research/aether-cradle/tests/contracts.rs) exercise work at both cuts, time reversal, disconnection, orthogonal evolution, reconstruction, rounding and interchange. The [joint tests](../../research/aether-cradle/tests/joints.rs) cover the two stiffnesses and thermal signs. The [command tests](../../research/aether-cradle/tests/commands.rs) replay the lost marks and other short cases.
- [check_cradle.rs](../../tools/check_cradle.rs) checks 32,452 records in 24 committed files. Its byte fingerprints flag archive changes. [Audit](../../tools/cradle/audit.rs) checks the earlier Murmur outputs, the two energy boundaries, sign counts, intervals, bins and first visits. [Theory](../../tools/cradle/theory.rs) propagates launch directions and receiver basis vectors forward to calculate the cold tuning grid, standard means and thermal spreads. The population generators work backwards from the readout.
- [Physical](../../tools/cradle/physical.rs) and [replay](../../tools/cradle/replay.rs) compile without the Cradle library. They use positions, physical velocities and forces, reverse the traversal within each independent colour and bisect changes of stiffness. The default-order checks cover the two linear films, the initial states of the five-date pair, the nonlinear film, the threshold traces and both selected losses. The second implementation shares the discrete law. It does not validate that law as a model of nature.
- [cradle_room.rs](../../tools/cradle_room.rs) checks the embedded extract, 14,465 rows from 18 files. Only `"$d/room" --write` replaces that data block, for an intentional update. The ordinary check is read-only. The browser connects recorded points. Counts and first visits come from tests on the full grid.

## Regenerate a short sample

Keep the same shell and scratch directory. Each program requires an unused output directory. The following checks **17,977** rows, including reduced ensembles with 64, 16 or 3 draws and a four-seed search.

~~~sh
cargo build --release --offline --locked -p aether-cradle -j 1 --examples
examples="${CARGO_TARGET_DIR:-target}/release/examples"
for name in paths population blind bridge window gauge joints missing
do
    "$examples/cradle_$name" "$d/sample/$name" sample
done
"$d/check" --sample "$d/sample"
~~~

The checker compares rows with the corresponding subset of the archive. Seven reports use a different number of draws. For those it checks fingerprints of normalized samples, retaining exact integer counts and formatting decimal values to eight significant digits after zeroing magnitudes below `5 × 10⁻¹¹`.

## Full reproduction

Use a separate CPU runtime for the complete sweeps. Run the following with the same compiled programs on that runtime. Keep the exact filenames. No input from a previous run is required to generate a group.

~~~sh
for name in paths population blind bridge window gauge joints missing
do
    "$examples/cradle_$name" "$d/full/$name"
done
"$d/check" --full "$d/full"
~~~

The complete comparison requires the same headers, row order, cases, counts and tick indices. Printed floating results allow an absolute difference of `10⁻¹¹ (1 + |reference|)`, or `2 × 10⁻¹¹` for designated error and gap fields. Material and preparation parameters must agree exactly. Six-place local records and the scaled F extension must also agree at that precision. A different crossing date is a discrepancy even on another platform. Investigate a discrepancy before replacing a trace.

## Recorded verification

The first seven groups were generated on Colab CPU and the last on Kaggle CPU. A separate Kaggle CPU run rebuilt the complete set of generators at [4a56e7d](https://github.com/mila411/aether-architecture/commit/4a56e7d2f79f185f0720a97e722ed5987d4e2811). Both regeneration checks passed and all 24 full table digests matched the archived bytes. The short sample and the position-coordinate checks also ran locally. The observation room was checked offline at viewport widths of 320, 375, 768, 1,024 and 1,350 pixels.

The [protocol](PROTOCOL.md), [midpoint setting](SETTING.md) and [joint experiment](JOINTS.md) record the order in which choices were made. The follow-up on seed 159 is selected from the first block of 256. Seed 402 belongs to the next block. Repeating either deterministic trajectory does not add another independent draw.
