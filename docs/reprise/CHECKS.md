# Reproducing Reprise

[Notebook](README.md) · [Source](../../research/aether-reprise/) · [Tables and units](TABLES.md) · [First plan](PROTOCOL.md) · [Follow-up](RESIDUE_PLAN.md)

Run these blocks from the repository root, in order. Keep the shell variables. Rust and Cargo suffice. All dependencies are in this workspace. Keep output in a fresh directory. The measurement programs reject an existing output directory.

## Short checks

~~~sh
work=$(mktemp -d)
export CARGO_TARGET_DIR="$work/target"
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1
export CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true
cargo build --release --offline --locked -j 1 -p aether-reprise --bins --examples
cargo test --release --offline --locked -j 1 -p aether-reprise --all-targets -- --test-threads=1
cargo test --release --offline --locked -j 1 -p aether-reprise --doc
r="$CARGO_TARGET_DIR/release/reprise"
x="$CARGO_TARGET_DIR/release/examples"
rustc --edition 2021 -D warnings --test tools/check_reprise.rs -o "$work/check-tests"
"$work/check-tests" --test-threads=1
rustc --edition 2021 -D warnings -O -C overflow-checks=yes tools/check_reprise.rs -o "$work/check"
"$work/check"
rustc --edition 2021 -D warnings tools/reprise_room.rs -o "$work/room"
"$work/room"
"$x/reprise_measure" --sample "$work/sample"
"$work/check" --sample "$work/sample"
~~~

The [standalone checker](../../tools/check_reprise.rs) links no solver. It checks the seven table names, sizes and FNV-1a fingerprints for accidental changes. It sums [the optical inputs](../witness/TABLES.md#optical-boundary), recovers the incident signs and contact energies, reconstructs the seat losses and checks the reported windows. It independently tests the exact zeros, crossed histories, continuous half-period and the [bound on the weak mark](RESIDUE.md#a-limit-between-the-samples). It predicts tiny residues from local work. The [room tool](../../tools/reprise_room.rs) verifies 6,836 embedded records in the HTML. Its `--write` option deliberately replaces the embedded data.

The short comparison uses 6,024 rows. It replays only the original 64-site preparation, including the full crossed and trace tables and a subset of the two parameter studies. The [dark continuation test](../../research/aether-reprise/tests/dark.rs) separately exercises the 320 charged histories at three masses. It compares each ordinary motion to a copy with no further lamp input after the first distinguishing burst.

## Fresh optical runs

~~~sh
"$r" run once recall 64 48
"$r" run late recall 64 48
"$r" run once absorber 64 48
"$r" run once open 64 48
"$r" run once heavy 64 48
"$r" run bare heavy 64 48
"$r" run once hold 64 48
"$r" run once keep 64 48
"$r" run once flip 64 48
"$r" trace late recall 64 48 > "$work/late.csv"
~~~

The first two return at about 1963.488 and 1964.123 sections. The absorbing stop has no paid transfer. The open seat has a paid first strike and empty passes. Each heavy run gives three paid strokes with signs − + −. The held mass stops away from the origin. The last two `run` commands drive the pointer in the positive direction and leave opposite static marks. In the trace compare `x` at 1966 and 1967, then `light` at 1974.

The argument order is `run|trace HISTORY DEVICE MESH CUT`. The last three arguments default to `recall 64 48`. Use `live once late bare` and the ten [device names](TABLES.md#shared-keys). Additional names are `keep` and `flip` for masses 0.999 and 1.001 at friction 0.000005, and `narrow` for the restricted entrance. Meshes run from 8 to 384 in steps of eight. The cut is an integer from 1 to 48. Output goes to the bench. No parsed word is returned to the apparatus.

## Full comparison

For the mechanics alone, `"$x/reprise_measure" "$work/replay"` uses the checked-in optical planes. Follow with `"$work/check" "$work/replay"`. The factorization depends on the tap remaining independent of the instrument load. Regenerate the optical inputs as well for the expensive test, ideally on a separate CPU worker.

~~~sh
cargo build --release --offline --locked -j 1 -p aether-witness --example witness_roads
"$x/witness_roads" "$work/base"
"$x/witness_roads" --reserve "$work/reserve"
"$x/reprise_measure" "$work/full" "$work/base" "$work/reserve"
"$work/check" "$work/full"
~~~

On the reference platform the four optical files also compare byte for byte.

~~~sh
for file in roads planes
do
    cmp "$work/base/$file.csv" "docs/witness/$file.csv"
    cmp "$work/reserve/$file.csv" "docs/witness/reserve/$file.csv"
done
~~~

### Recorded execution

Two single-thread CPU jobs on Kaggle regenerated the 71 primary and 12 additional optical settings. Each used Linux x86-64 musl binaries compiled with Rust 1.89.0, optimization, a single code generation unit and overflow checks. The first ran the [original six-table experiment](https://github.com/mila411/aether-architecture/tree/382a6177702bd0fa112d139feea252cc63660654/research/aether-reprise). After the [second plan](RESIDUE_PLAN.md) the second ran the [seven-table version](https://github.com/mila411/aether-architecture/tree/9eb032b172964a1e639d878dd53a744de71cb1d1/research/aether-reprise). Measured times for the jobs' experiment scripts were 118.85 and 117.85 seconds. Each repeated its mechanical replay with byte-identical outputs. All ten shared files matched between jobs. All four regenerated optical files matched the earlier Witness archive.

The short replay on macOS arm64 matched the 6,024 rows with floating-point differences on 58 rows. No discrete decision, integer section, sign or window changed. The comparison requires matching identities, integer dates, sequences and decisions. Fractional dates must stay within $10^{-8}$ of a section and keep their ceiling. Selected real fields allow relative error up to $2\times10^{-8}$ with no absolute floor. This matters for small signed displacements. Numerical residuals must stay below $10^{-12}$. Changes outside the listed fields fail.

The largest recorded lamp energy discrepancy was $8.33\times10^{-15}$ and the largest signed-contact momentum discrepancy was $3.47\times10^{-18}$, rounded up. The maximum absolute energy error of a swapped continuation was below $2.43\times10^{-17}$. Check the [local calculation](RESIDUE.md) before interpreting a residual strain smaller than the global error.

The observations are conditional on the finite mesh, the prepared inputs and the supplied contacts. The tests include substeps, friction order, a centre passage and turn inside a single step, a zero-speed grazing stop, the Witness absorbing control, transfers and sign reversal. No result here establishes convergence of the optical field.
