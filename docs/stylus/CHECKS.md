# Reproduce Stylus

[Notebook](README.md) · [Protocol](PROTOCOL.md) · [Table guide](TABLES.md) · [Rust](../../research/aether-stylus/)

Start in the repository root. Keep one shell for these blocks. The reference used Rust 1.89.0, one code generation unit and overflow checks. Every crate comes from the checkout. The examples write new directories and reject existing ones.

## Inspect the records on their own

~~~sh
work="$(mktemp -d)"
rustc --edition 2021 -C opt-level=1 -C overflow-checks=on -D warnings tools/check_stylus.rs -o "$work/check"
rustc --edition 2021 -D warnings tools/stylus_room.rs -o "$work/room"
"$work/check"
"$work/room"
~~~

Expect 55,773 rows in 21 tables. The [room check](../../tools/stylus_room.rs) compares its 7,189-row extract from eight tables against the offline HTML. Use `--write` only when intentionally replacing that extract.

The [independent reader](../../tools/check_stylus.rs) imports no simulator code. Counts and FNV-1a fingerprints detect drift in the files. Separate checks use the numbers themselves.

* [Motion](../../tools/stylus/motion.rs) reconstructs the free and sticking impulses, stop work and stored energies from the nominal twins. It follows both terminals and the two flight delays through all 2,048 steps of the short transmission. Together the two traces have 7,362 rows including initial states.
* [Evidence](../../tools/stylus/evidence.rs) checks the isolated screens, direction interventions, recovery thresholds, signs at rest, load failures and mesh comparisons.
* [Medium](../../tools/stylus/medium.rs) checks the road comparisons, exports, station budgets, common speed, static margins and recorded samples around the unequal return. The full bitwise observation counts come from [the live comparison](../../research/aether-stylus/src/ring.rs). Only the windows in [pairing.csv](pairing.csv) permit a direct check of those samples from the archive alone.

## Rebuild the apparatus

~~~sh
export CARGO_TARGET_DIR="$work/target"
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1
export CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true
cargo build --release --offline --locked -j 1 -p aether-stylus --bin stylus --examples
cargo test --release --offline --locked -j 1 -p aether-stylus --all-targets -- --test-threads=1
cargo test --release --offline --locked -j 1 -p aether-stylus --doc
s="$CARGO_TARGET_DIR/release/stylus"
ex="$CARGO_TARGET_DIR/release/examples"
"$s" demo
"$s" twins listen normal 4
"$s" wire stiff 4
"$s" light round 99 free 4 bare
"$s" light round 99 normal 4 bare
"$s" ring 3327 opposite 4
~~~

The short demo runs the signed transmission, the later contact and its control, the loaded optical road and its early collector, and the three-station ring. For one row per update, add `trace` before the subcommand. Summary displacements use marks. Traces retain raw units.

~~~sh
"$s" trace twins give normal 4 > "$work/give.csv"
"$s" trace twins give open 4 > "$work/open.csv"
"$s" trace wire short 4 > "$work/wire.csv"
"$s" trace light level 3327 normal 4 bare > "$work/light.csv"
"$s" trace ring 3327 mixed 4 > "$work/ring.csv"
~~~

## Replay the sample

~~~sh
out="$work/sample"
mkdir "$out"
for job in survey twins waves relay exchange light ring
do
  "$ex/stylus_$job" --sample "$out/$job"
done
"$work/check" --sample "$out/survey" "$out/twins" "$out/waves" "$out/relay" \
    "$out/exchange" "$out/light" "$out/ring"
~~~

Expect 18,719 rows. The sample includes dense traces and selected grid rows. It exercises every writer. The checker verifies the ordered subset for each table, its length, header and fingerprint.

## Regenerate all 21 tables

The full search includes millions of steps on fine meshes. Use a CPU batch environment for this block. The seven single-process jobs are independent. They take no input beyond what was compiled from the checkout, including [the earlier strike table](../felt/roads.csv). To run them elsewhere, build for the destination and transfer just the seven examples. Return the resulting CSV directories to the checker in the order below.

~~~sh
out="$work/full"
mkdir "$out"
for job in survey twins waves relay exchange light ring
do
  "$ex/stylus_$job" "$out/$job"
done
"$work/check" --full "$out/survey" "$out/twins" "$out/waves" "$out/relay" \
    "$out/exchange" "$out/light" "$out/ring"
~~~

The first [question and controls](https://github.com/mila411/aether-architecture/commit/3a3091e306c95f6e6ed8aa1daef548fc16f6b927) preceded the searches. The rows and instruments used for detailed study were selected after looking. An early comparison of ARM and Linux output exposed different signs of zero at tied extrema. [This change](https://github.com/mila411/aether-architecture/commit/786329f212c322d914d23e13f57e286a2659fc3b) keeps the first representation on a tie. The complete CPU replay used [this source tree](https://github.com/mila411/aether-architecture/commit/57a279e5970ced902aaa938109f70617677c6c36) for the seven writers on `x86_64-unknown-linux-musl`. All 21 regenerated files agreed byte for byte with this archive.

These checks establish repeatability for the recorded builds and test specific balances and sufficient conditions. See [mesh failures](SEARCH.md#resolution-can-change-the-story) before interpreting a marginal crossing. Continuum convergence, arbitrary floating-point targets and a new instrument that can feel the holding force remain open questions.
