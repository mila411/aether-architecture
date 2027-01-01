# Reproduce Notch

[Overview](README.md) · [Data guide](TABLES.md) · [Forces](MODEL.md) · [Protocol](PROTOCOL.md) · [Setting](SETTING.md)

Rust 2021, standard library and the local [Cradle](../../research/aether-cradle/) crate. No network access is needed for the builds. Commands start at the repository root. The runs below were checked with Rust 1.89.0. The time grid is part of the experiment.

## One chamber

~~~sh
cargo build --release --offline --locked -p aether-notch -j 1
c="${CARGO_TARGET_DIR:-target}/release/notch"
"$c" edge
"$c" edge 16 probe tip
"$c" bath 1978
"$c" ceiling 1978
"$c" twins
"$c" carry like 8230
"$c" carry blank 8487
"$c" carry free 8635
"$c" carry like 8635
"$c" stream like 8230
~~~

In `edge`, look for two first visits at 727, a ridge at 213 and one miss. In `twins` both local differences first exceed 10⁻⁶ at offset 247. In the first carry trial the purchase comes at 3581. The two 8635 cases disagree on whether F ever arrived. `stream` writes a CSV of raw coordinates to standard output. Only this last command drops the running comparison and uses `Machine::step` directly. None of these commands reads the archive.

## Local checks

~~~sh
cargo fmt --check -p aether-notch -p aether-cradle
cargo clippy --release --locked --offline -p aether-notch -p aether-cradle --all-targets -j 1 -- -D warnings
cargo test --release --locked --offline -p aether-notch -p aether-cradle --all-targets -j 1 -- --test-threads=1
d="$(mktemp -d)"
rustc --edition=2021 -O -D warnings tools/check_notch.rs -o "$d/check"
rustc --edition=2021 -O -D warnings --test tools/check_notch.rs -o "$d/tests"
rustc --edition=2021 -O -D warnings tools/notch_room.rs -o "$d/room"
"$d/tests" --test-threads=1
"$d/check"
"$d/room"
~~~

The [instrument tests](../../research/aether-notch/tests/) include reversal, full disconnection, exact agreement with and without an observer's ledger, a two-ridge turn, power-of-two scaling, a whole chamber below the price of an arrival and the selected output cases. The [earlier physical checker](../../tools/check_cradle.rs) can also be compiled and run unchanged.

The [archive checker](../../tools/check_notch.rs) fingerprints every committed byte in all 18 tables and [compares](../../tools/notch/audit.rs) their accounting, counts, masks, fits and exclusions. It also [replays](../../tools/notch/replay.rs) 30 load histories, the two compatible endpoints and three pairs of output paths in physical positions and velocities. It imports no runtime crate. This checks a second implementation of the same splitting. It cannot establish the law as a physical property of nature.

The [room tool](../../tools/notch_room.rs) reads 27,142 rows from 15 tables and compares the embedded extract. Only `"$d/room" --write` replaces the extract during an intentional update. Reopen [the room](index.html) directly from disk. All charts work offline. Separately hosted source links require a connection.

## A short regeneration

Use the same shell and a fresh scratch directory. Each generator requires an unused output directory. No previous measurement is an input.

~~~sh
cargo build --release --offline --locked -p aether-notch -j 1 --examples
bin="${CARGO_TARGET_DIR:-target}/release/examples"
for name in atlas bath fit echo paths pair loads ceiling relay
do
    "$bin/notch_$name" "$d/sample/$name" sample
done
"$d/check" --sample "$d/sample"
~~~

This compares 10,441 rows. The small `balance` and `fit` blocks use fewer draws. Their normalized fingerprints use eight decimal places and zero values below 5 × 10⁻¹⁰. Other samples compare against corresponding ordered subsets.

## Full reproduction

Run on a separate CPU runtime for the complete sweeps. Repeat the builds on that platform, keep the published files available for comparison and omit the final `sample` argument. Keep one build job and avoid a long run on a personal laptop.

~~~sh
for name in atlas bath fit echo paths pair loads ceiling relay
do
    "$bin/notch_$name" "$d/full/$name"
done
"$d/check" --full "$d/full"
~~~

Each group was run twice on a remote CPU with identical results within the pair. A final clean Linux x86-64 run regenerated the nine groups without the published data, checked both the sample and full outputs and matched the 18 archived files byte for byte, 37,076 data rows. The largest reported energy or cut discrepancy was 2.45 × 10⁻¹² over the combined archive.

The archive is fixed. Regenerations on different platforms can differ in the last digits of transcendental functions. The checker compares integer dates and counts exactly except for the deliberately bit-sensitive zero-tolerance offsets in [windows](windows.csv). Those offsets allow up to eight ticks of variation, with the preceding date checked too. Every positive tolerance still has an exact date. Ordinary floating quantities allow 2 × 10⁻¹⁰ times one plus the magnitude, and residual columns allow 2 × 10⁻⁹. Material grid values and tolerances stay exact. These are reproduction tolerances for the listed settings. They do not estimate continuum error.
