# Reproducing Witness

[Experiment](README.md) · [Source](../../research/aether-witness/) · [Data dictionary](TABLES.md)

Use the repository root. The only crate dependency is the previous [Harp](../../research/aether-harp/) package in this workspace. We reuse its optical clutch source directly and leave the old program runnable. No third-party crates or unsafe Rust are needed. The observation room works offline.

## Small checks

Run in a single shell. Choose a new directory for each output. The default audit checks archived rows without generating any light.

~~~sh
set -eu
work=$(mktemp -d)
export CARGO_TARGET_DIR="$work/target"
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1
export CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true
cargo fmt -p aether-witness -- --check
cargo clippy --release --locked --offline -j 1 -p aether-witness --all-targets --no-deps -- -D warnings
cargo test --release --locked --offline -j 1 -p aether-witness --all-targets -- --test-threads=1
cargo test --release --locked --offline -j 1 -p aether-witness --doc
rustc --edition 2021 --test -D warnings tools/check_witness.rs -o "$work/check-tests"
"$work/check-tests" --test-threads=1
rustc --edition 2021 -O -D warnings -C overflow-checks=yes tools/check_witness.rs -o "$work/check"
"$work/check"
rustc --edition 2021 -D warnings tools/witness_room.rs -o "$work/room"
"$work/room"
~~~

The [independent reader](../../tools/check_witness.rs) checks the names, row counts and byte fingerprints of all 19 tables. It sums the incident planes, recovers the rotational budget from translation, checks the pre-existing measurements and predicts a free flight from its energy. It recomputes verdicts from stops, the common quiet interval from the full local state, and the recoil term with matched light. It groups contacts by setting, checks the order of all stops through the cut and counts what passes through the positive reader at each pressure. It links no simulator. Its FNV-1a checks are for accidental file edits. The separate [room tool](../../tools/witness_room.rs) checks 3,146 embedded rows from seven tables. Pass `--write` only when deliberately refreshing the embedded data after changing a measurement.

## Fresh roads and processes

~~~sh
cargo build --release --locked --offline -j 1 -p aether-witness --bins --examples
w="$CARGO_TARGET_DIR/release/witness"
x="$CARGO_TARGET_DIR/release/examples"
"$x/witness_calibrate"
"$x/witness_roof"
"$x/witness_roads" --sample "$work/small"
"$x/witness_measure" "$work/small" "$work/meters"
"$w" wire once 28 64 solo
"$w" wire once 29 64 solo
"$w" wire late 48 96 parked
"$w" wire late 48 96 slide
"$w" wire bare 48 64 twin | "$w" read
"$w" wire bare 48 64 halves | "$w" read
"$w" wire once 48 64 rub | "$w" read
for past in live once late bare
do
    "$w" wire "$past" 48 64 return | "$w" read
done
"$w" bench once 48 64 1 > "$work/continuous.csv"
~~~

On the first four wires expect silence, `LIP`, `LIP`, `ROOF`. The next three pipes emit two, zero and one `PRESS` words. The loop emits exactly one per history. Change `return` to `rub` in the loop and only the first two histories speak. The final bench trace is for continuous pressure from birth. The `rub` wire engages pressure only during flight. Use `return` to keep the free return guide with pressure zero. Try `off` for a disconnected pointer and `narrow` for a missing optical report.

A process sees only newline-terminated `LIP` and `ROOF` contacts. The reader receives no command arguments from the bench, experiment time, energy, light level or intervention. The terminal read translates an already paid contact into a word. Keeping or forwarding that word has no additional physical model here. A new process can start on any complete word. A malformed or partial word is an error.

## Full computation

The following commands regenerate 332 independent road histories. Budget for the full solver. The second stage alone is inexpensive and accepts the archived directories in place of `$work/base` and `$work/reserve`. It uses the exact same incoming energy on each interval, including zero in all omitted dark sections. This factorization relies on Harp's tap being insensitive to the loaded motion of the lamp.

~~~sh
"$x/witness_roads" "$work/base"
"$x/witness_roads" --reserve "$work/reserve"
"$x/witness_measure" "$work/base" "$work/full" "$work/reserve"
"$work/check" "$work/base" "$work/reserve" "$work/full"
~~~

The reference build used Rust 1.89.0 with overflow checks, one code generation unit and a single measurement thread. The two complete optical series were generated on a Kaggle CPU using the Linux x86-64 musl target. Each was generated twice with byte-identical outputs within that series. The first boundary replays used macOS on arm64. Neither a cloud account nor a GPU is required for reproduction.

We then rebuilt both measurement programs from [the checked solver revision](https://github.com/mila411/aether-architecture/tree/935cdb6f991646673a3c12a4efeebaf18f1a9f56/research/aether-witness). One further Kaggle CPU run generated both series and two identical replays. All 19 tables were compared. The four optical tables and 13 replay tables matched the archive byte for byte. Three rows of `flight.csv` differed in local transfer error by at most $3.73\times10^{-20}$. Five rows of `words.csv` differed in final energy or heat by at most $2.78\times10^{-17}$. No event, ordering, verdict or equality window changed. The comparison command permits an absolute difference of at most $10^{-15}$ in just those three columns. Any other changed field fails. A new platform can require investigation even if its qualitative answers agree.

The largest recorded loaded-road balance error was below $1.37\times10^{-14}$, and linear momentum error below $7.78\times10^{-16}$. The mechanical reruns check the boundary on each interval. The largest combined continuous-contact discrepancy was below $3.75\times10^{-13}$ including substeps. The deliberately unpaid control keeps its deficit. These numerical checks neither assign a probability of success nor establish a continuum limit.
