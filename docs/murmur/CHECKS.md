# Repeat or challenge Murmur

[Overview](README.md) · [Data dictionary](TABLES.md) · [Rust](../../research/aether-murmur/) · [Replay](index.html)

Run from the repository root. Use a recent stable Rust compiler with the 2021 edition. The reference build used Rust 1.89.0. The crate has no runtime dependency outside the standard library. Only the transfer example needs [the earlier local crate](../../research/aether-kiln/). The workspace forbids unsafe Rust. The prototype is a separate workspace.

## Read the evidence

~~~sh
set -eu
out="$(mktemp -d)"
rustc --edition=2021 -O -D warnings tools/check_murmur.rs -o "$out/check"
rustc --edition=2021 -D warnings --test tools/check_murmur.rs -o "$out/test-check"
rustc --edition=2021 -O -D warnings -C overflow-checks=yes tools/murmur/forever.rs -o "$out/forever"
rustc --edition=2021 -O -D warnings tools/murmur_room.rs -o "$out/room"
"$out/test-check" --test-threads=1
"$out/check"
"$out/forever"
"$out/room"
~~~

- [The checker](../../tools/check_murmur.rs) verifies exact lengths and FNV-1a fingerprints of all 25 archived tables including order and line endings. These detect drift. They give no independent argument for the observations.
- [The accounts](../../tools/murmur/audit.rs) recompute the two directions of transfer, the full energy budget, the sign classes and the frequency sums. They compare the two transfers with [Kiln's original rows](../kiln/prior.csv), follow every reset and sum individual contributions to a reading.
- [The probability check](../../tools/murmur/probability.rs) integrates a marginal density and independently sums angular sectors. It checks all 41 sign pairs, both selected populations and the ordinary counts.
- [The second apparatus](../../tools/murmur/replay.rs) uses physical elongations and speeds, reverses the order within a colour and iterates on the force instead of bisecting the displacement. It reconstructs 1,220 readings from the written and selected preparations, checks 2,692 frames of loaded motion and runs all three ordinary contact candidates. It also checks all 144 matching continuations at four sampling intervals and replays the 1,409 frames of the [constructed pair](DOUBLE.md) from [published initial values](initial.csv). Its first disagreements must land at ticks 715, 750, 816 and 905. No Murmur crate is linked.
- [The integer calculation](../../tools/murmur/forever.rs) reads no CSV or simulation code. With overflow checks enabled it gives upper bounds of 1.461832 and 0.665467 on the silent classes and finite lower bounds of 1.572757 and 1.863290 on the other two. [Scope and error budget](BOUND.md)
- [The room builder](../../tools/murmur_room.rs) checks 28,810 displayed records from 21 tables. With `--write` it replaces just the data between the two script markers. Its ordinary invocation is read-only.

## Test and run individual preparations

~~~sh
cargo test --offline --locked -p aether-murmur -j 1 --all-targets -- --test-threads=1
cargo clippy --offline --locked -p aether-murmur -j 1 --all-targets -- -D warnings
cargo build --release --offline --locked -p aether-murmur -j 1
m="${CARGO_TARGET_DIR:-target}/release/murmur"
"$m" marks
"$m" write like 0
"$m" write like 32
"$m" write like 32 1
"$m" write unlike 32 1
"$m" blank whole 6699
"$m" blank bath 12748
"$m" odds
cargo run --release --offline --locked -p aether-murmur -j 1 --example murmur_twins
~~~

[The twins example](EQUILIBRIUM.md#read-between-the-marks) regenerates the conditional matches without reading the tables. It changes the observation interval while keeping the calculation step fixed. It writes only to the terminal.

The CLI's `blank` accepts **ordinary** seeds. A `_longest` or `_selected` seed belongs to a different conditional law. Use the `shell` or `catches` generator below for those. The `double` generator builds the arranged counterpart independently of either set of seeds.

## Regenerate a short sample

Continue in the same shell with the fresh `out` directory from the first block. Each generator creates its own directory and refuses to overwrite previous results. Run them one at a time.

~~~sh
cargo build --release --offline --locked -p aether-murmur -j 1 --examples
examples="${CARGO_TARGET_DIR:-target}/release/examples"
for group in paths gate limit shell catches lift reset focus double
do
    "$examples/murmur_$group" "$out/sample/$group" sample
done
"$out/check" --sample "$out/sample"
~~~

The short run has **31,724 data rows**. Some groups retain complete trajectories while reducing the number of initial states. Aggregate counts, first examples and longest matching prefixes can change with that number. Four complete tables (`spectrum`, `chances`, `initial` and `double`) are compared numerically. For the remaining short fixtures the checker uses a fingerprint with floating values rounded to eight significant digits, replacing absolute values below $5\times10^{-11}$ by zero. It preserves integer fields and words. Sample matches supplement the independent checks of the full archive.

## Full regeneration

Run this sweep on a suitable CPU worker. The expensive parts are the bank-depth and sign changes, the blank populations and the repeated output trials. There is no requirement for a GPU or an account in the code. Only public source, the workspace lockfile and the local research crates are needed to build. Use the same build commands and a fresh output directory on the worker.

~~~sh
for group in paths gate limit shell catches lift reset focus double
do
    "$examples/murmur_$group" "$out/full/$group"
done
"$out/check" --full "$out/full"
~~~

The full run has **52,729 rows**. Each regenerated file must retain its header, row count and order. Integer events, codes, dates and gaps are exact. Selected spring columns must keep their threshold class at 1 and 1.5. For floating fields the default tolerance is $10^{-11}(1+|x|)$, with $10^{-13}$ absolute for spectral bins and $10^{-8}$ relative for probability tails, joint probabilities and entry bounds. In a reference run a few bins near zero changed enough in the eighth significant digit to defeat a rounded fingerprint, even though the largest absolute change was about $10^{-14}$. The archived bytes must always match.

## Recorded checks and limits

We ran each full generator twice on a single CPU in Colab. Each repeat within its pair was byte-identical. We compared native Apple silicon and Linux x86-64 short runs across all nine groups. Six sample tables differed in the last digits. The largest scaled sample difference was under $10^{-12}$. For the additional double experiment, the two complete initial arrays, the paired trajectories and all 14 precision controls were byte-identical across the two platforms. The selected continuations agreed within tolerance. The final Linux regeneration passed the complete ordered comparison. No generated binary, cloud client, credentials or notebook state is part of the repository.

| Check in the recorded tables | Largest absolute discrepancy |
|---|---:|
| Free branch, load and total accounts, including gross exchanges | 1.60 × 10⁻¹¹ or less |
| Reverse free runs, any coordinate | 2.16 × 10⁻¹³ or less |
| Output grid energy | 9.95 × 10⁻¹³ or less |
| Sum of signed contributions against forward motion | 4.67 × 10⁻¹⁵ or less |
| Inspection and replacement ledger | 1.88 × 10⁻¹² or less |

A small error in a conservation law does not guarantee the same threshold decision. Compare the [eight-step contact](OPERATION.md#change-the-time-grid), the [fixed and rebuilt pairs](DOUBLE.md#keep-the-states-or-rebuild-the-states) and the [long reuse records](cost.csv). The integer bound applies to the stipulated finite geometry, launch and discrete evolution. The other figures are computations at the listed parameters.
