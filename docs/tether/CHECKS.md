# Reproduce Tether

[Notebook](README.md) · [What is counted](TABLES.md) · [Original plan](PROTOCOL.md) · [Follow-ups](SEARCH.md)

Use a shell at the repository root. The research workspace has no external crate dependencies. The original messaging prototype is a separate workspace. All targets below forbid unsafe code. The reference build used stable Rust 1.89.0 with overflow checks and one code generation unit.

## Light checks

The first two programs read the existing tables and the room. They need no new simulation.

~~~sh
work=$(mktemp -d)
rustc --edition 2021 -D warnings tools/check_tether.rs -o "$work/check"
rustc --edition 2021 -D warnings tools/tether_room.rs -o "$work/room"
"$work/check"
"$work/room"
~~~

Expect **43,498 data rows in thirteen tables** and 33,230 records from nine tables in the offline observatory. The [standalone reader](../../tools/check_tether.rs) checks table names, row counts and FNV-1a fingerprints for accidental edits. It links no solver. It checks the original [Witness](../witness/TABLES.md) strikes, mechanical energy ledger, travel bounds, motion recovered by integrating the waves, maximum displacements, cuts, delay conflict and both directions of the exchange. Its [field reconstruction](../../tools/tether/fields.rs) uses all cells when checking string energy. Run the [room builder](../../tools/tether_room.rs) with `--write` only when intentionally refreshing the offline extract.

## A small fresh run

Use the same shell. No checked-in table is overwritten. Each measurement program requires a new output directory.

~~~sh
export CARGO_TARGET_DIR="$work/target"
export CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1
cargo build --release --offline --locked -j 1 -p aether-tether --bins --examples
cargo test --release --offline --locked -j 1 -p aether-tether --all-targets -- --test-threads=1
cargo test --release --offline --locked -j 1 -p aether-tether --doc
t="$CARGO_TARGET_DIR/release/tether"
x="$CARGO_TARGET_DIR/release/examples"
"$t" run once echo 64 4
"$t" run once pure 64 4
"$t" run bare cross 64 4
"$t" trace late echo 64 4 > "$work/late.csv"
"$x/tether_measure" --sample "$work/sample"
"$x/tether_cross" --sample "$work/pair"
cp "$work/pair/"*.csv "$work/sample/"
"$work/check" --sample "$work/sample"
~~~

The CLI and [integration tests](../../research/aether-tether/tests/flight.rs) regenerate optical histories. The small measurement run uses the archived planes at `base,64`. It compares 24,679 rows including the 50 groups at that mesh, selected interventions, both original exchange dates, six rows of the staggered test and the sparse wave records. The two grid files are header-only in sample mode.

For the late discrepancy run the following control. Compare the tick of the first arrest in any branch to the arrival of the failure of addition. The second number in each length pair is also in sixteenths.

~~~sh
cargo test --release --offline --locked -j 1 -p aether-tether --test equal_spans -- --nocapture --test-threads=1
~~~

## Full reproduction on a CPU worker

The long part propagates all 332 optical roads. Use a separate worker for this pass. The two phases are separable because the incoming tap is independent of mechanical loading. To run the mechanics alone, omit the optical commands and both input directories on `tether_measure` and omit the input directory on `tether_cross`.

~~~sh
cargo build --release --offline --locked -j 1 -p aether-witness --example witness_roads
"$x/witness_roads" "$work/base"
"$x/witness_roads" --reserve "$work/reserve"
"$x/tether_measure" "$work/full" "$work/base" "$work/reserve"
"$x/tether_cross" "$work/exchange" "$work/base"
cp "$work/exchange/"*.csv "$work/full/"
"$work/check" "$work/full"
~~~

For the reference archive three offline single-worker Kaggle CPU jobs used stripped `x86_64-unknown-linux-musl` binaries from the public [main measurement source](https://github.com/mila411/aether-architecture/tree/ea7dbd58527a6751d0d8d62b355cb18f38119857/research/aether-tether), [exchange source](https://github.com/mila411/aether-architecture/tree/8ee318fd77e2b84a9299f7fce0e45cac6c518281/research/aether-tether) and [staggered exchange source](https://github.com/mila411/aether-architecture/tree/751dfafc860d1978090a478b81d87330c6294e1e/research/aether-tether). The first regenerated both optical sets. The second and third needed only `witness_roads --sample`. Each ran its mechanical measurement twice. Repeated outputs were byte-identical. Reconstructed optical inputs agreed byte for byte with the corresponding Witness records. No external input data, network access in the worker, GPU or notebook service is necessary for reproduction.

The independent native Apple silicon sample had 507 rows with final-digit differences. These were limited to free-flight pointer position, velocity and guide loss. The largest observed absolute difference was $3.47\times10^{-18}$. The comparison accepts at most $10^{-16}$ in those three fields and preserves zero versus nonzero. Other fields, including event dates, signs and blanks, must agree. The 3,364 calibration and exchange rows also matched byte for byte across both targets. No portability claim is made for other toolchains.

The largest absolute final ledger residual across 5,540 histories was $1.54\times10^{-14}$ rounded up. The peak local energy residual was below $5.87\times10^{-17}$ and the peak local impulse residual below $1.44\times10^{-17}$. Small residuals do not settle the near-threshold problem. At a single exchange date a change in the step size changes the first reading. [Keep both outcomes](INTERFERENCE.md#the-near-miss-is-part-of-the-result).
