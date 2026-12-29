# Reproduce Felt

[Notebook](README.md) · [Protocol](PROTOCOL.md) · [Selections](SEARCH.md) · [Tables](TABLES.md)

Run from the repository root. The Rust workspace uses local source and the standard library. Each measurement program creates a new output directory. Use a separate directory for each.

## Inspect the evidence without simulating the apparatus

~~~sh
work=$(mktemp -d)
rustc --edition 2021 -D warnings -C opt-level=1 -C overflow-checks=on tools/check_felt.rs -o "$work/check"
rustc --edition 2021 -D warnings tools/felt_room.rs -o "$work/room"
"$work/check"
"$work/room"
~~~

Expect **21 tables with 46,199 rows** and an offline extract of **9,934 rows from 13 tables**. The [reader](../../tools/check_felt.rs) links no simulator. It checks FNV-1a fingerprints for unintended edits. It compares the optical strikes with Tether and reconstructs the energy and impulse balances, support limits, B's release, the passive reflection, the different reading times and the future intervals. For all 426 nominal cutoff trials it advances a single hand at C and checks that its shoe can stay still. The stale-room check is read-only. Use `--write` with the [room builder](../../tools/felt_room.rs) only when intentionally changing the extract.

## Regenerate a sample

Keep the same shell. The reference compiler was stable Rust 1.89.0 with overflow checking and a single code generation unit.

~~~sh
export CARGO_TARGET_DIR="$work/target"
export CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1
cargo build --release --offline --locked -j 1 -p aether-felt --bins --examples
cargo test --release --offline --locked -j 1 -p aether-felt --all-targets -- --test-threads=1
cargo test --release --offline --locked -j 1 -p aether-felt --doc
f="$CARGO_TARGET_DIR/release/felt"
x="$CARGO_TARGET_DIR/release/examples"
"$f" run bare echo main
"$f" run bare shed strict
"$f" trace bare fork both > "$work/fork-motion.csv"
"$x/felt_measure" --sample "$work/sample"
"$x/felt_limit" --sample "$work/copies"
"$x/felt_future" --sample "$work/bound"
"$work/check" --sample "$work/sample" "$work/copies" "$work/bound"
~~~

This compares **24,764 data rows** exactly. The first example uses the archived Witness wave planes for the nominal setting, the second regenerates the first optical impact, and the third uses the checked `roads.csv` embedded at compile time. The CLI also regenerates the light. `felt --help` gives the valid preparations. The step count after the preparation changes the mechanics only.

## Full pass on a CPU worker

The long part is the propagation of 332 optical histories. Build from the same checkout. The input paths below are optional as a pair. To run the mechanical repetition alone omit both optical commands and the last two arguments to `felt_measure`.

~~~sh
cargo build --release --offline --locked -j 1 -p aether-witness --example witness_roads
"$x/witness_roads" "$work/original"
"$x/witness_roads" --reserve "$work/reserve"
"$x/felt_measure" "$work/full" "$work/original" "$work/reserve"
"$x/felt_limit" "$work/full-copies"
"$x/felt_future" "$work/full-bound"
"$work/check" --full "$work/full" "$work/full-copies" "$work/full-bound"
~~~

The future program reads the versioned strikes. The reader requires the newly generated strikes to match that archive. To investigate new parameters keep a separate record and change the embedded input deliberately.

## Provenance

The [initial protocol](https://github.com/mila411/aether-architecture/commit/43afdc079a34ec64ce8f3c9426f8768665ec1e9c) precedes the search. The three reference passes used private, offline Kaggle CPU workers with one sequential process, no accelerator and stripped `x86_64-unknown-linux-musl` programs built from public Rust. The third also embeds the public strike table. Each measurement program ran twice and the corresponding CSV files matched byte for byte. The main pass regenerated both sets of Witness optical inputs once. The two roads and two planes files matched the previously archived bytes.

| Program | Source revision | Output |
|---|---|---|
| `felt_measure` | [ea11283](https://github.com/mila411/aether-architecture/commit/ea11283a71ab50c890c4b43851b83e73504d3b15) | Original histories, selected apparatus, counterfactual trials and material sweeps |
| `felt_limit` | [fe0d288](https://github.com/mila411/aether-architecture/commit/fe0d288414d3a5a4df20f60bfa0719d053ba1d45) | Two possible futures and the prefix controls |
| `felt_future` | [6223894](https://github.com/mila411/aether-architecture/commit/62238941e6676ba1c7168b4b4a6f464c9110812a) | Comparison to supported reference states |

No random inputs occur in these programs. The largest absolute total energy residual in the 189 selected ledgers was $1.64\times10^{-20}$ rounded up. The corresponding signed impulse mismatch was below $4.0\times10^{-17}$. The impact comparison and repeated runs check reproducibility on these builds. They do not control the time-discretisation error. The [weaker reflection](RETENTION.md#let-the-shoe-supply-its-own-wave) is a measured example where the classification changes under refinement.
