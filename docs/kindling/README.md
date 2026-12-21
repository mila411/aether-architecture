# Kindling · Light with no assigned lamp

[Open the instrument](index.html) · [Read the experiment](../notes/ETHER_KINDLING.md) · [Local equations](../../research/aether-kindling/src/lib.rs) · [Original question](PROTOCOL.md)

Begin with a uniform line at rest. Its work balances are all zero. Light enters as heat. A difference between neighbours can pay for motion, and that motion can radiate. The same law drives an optical counter and a set of workers that can lose a job even while the light remains visible.

## Try the apparatus

Use the repository root, Rust and Cargo. The crate uses only the standard library. The binary and the measurement example write to standard output. The instrument can also open directly from an extracted copy of the repository. It embeds measured rows and runs without a network or a live solver.

```sh
cargo build --release --locked --offline -j 1 -p aether-kindling --bin kindling --example measure
s="${CARGO_TARGET_DIR:-target}/release/kindling"
m="${CARGO_TARGET_DIR:-target}/release/examples/measure"

"$s" rest
"$s" first
"$s" relay
"$s" fork 416
"$s" balanced
"$s" loss 256
"$s" both 256
"$s" seams 000000111111 001001110110 101010101010
```

* `rest` checks for emission without any input. `first` and `relay` give the two materials the same one-cell pulse. Compare blocks 6–23. The star marks a single bright block.
* `fork` copies line 1 at the end of the given contact. Compare its later radiation when cut off, when discharged and cut off, and when connected.
* `balanced` sends two complementary contributions. `loss` closes one route after the specified contact. `both` closes both. Try 304 and 308 as well. The three contact arguments default to 416, 256 and 256 respectively and accept 0 through 4,096.
* `seams` sends a succession of 12-bit masks to one line, 4,096 contacts apart. Set six bits per mask. Cell 0 is the low bit at the right. The output count includes a region crossing the join. Only the first paid optical sum and an external record of past optical losses enter the corrected estimate. The last column comes from the laboratory.

## Reproduce the archive

Reference solver and runners at [`c04a9eea6e68`](https://github.com/mila411/aether-architecture/tree/c04a9eea6e686e93529b7b9e78d6ddfcc5d2f9dd/research/aether-kindling) with rustc 1.89.0 on Apple silicon. Use the current checkout for the complete guide and instrument. Run the build above first. Keep the same shell and save new readings separately. The example generates 21 tables. Each command below is serial and can be run separately.

```sh
set -eu
out=$(mktemp -d)
printf '%s\n' "$out"
for name in thermal seams repeat calibrate reuse profile turns waveform
do
    "$m" "$name" > "$out/$name.csv"
done
for name in grid paths isolate change scale cadence
do
    "$m" "$name" > "$out/$name.csv"
done
for name in balance breaks cutoffs unequal
do
    "$m" "$name" > "$out/$name.csv"
done
for name in endings halfway field
do
    "$m" "$name" > "$out/$name.csv"
done
```

The remaining four come from the binary. `services`, `load` and `crossings` each run three copies of the binary over private pipes, one trial at a time. The exit trials terminate and reap their own designated child. The parent checks each native history against a model in memory. `survey` runs in memory. No network ports or external services are involved.

```sh
for name in services load survey crossings
do
    "$s" "$name" > "$out/$name.csv"
done
"$s" local | cmp - "$out/services.csv"
"$s" load_local | cmp - "$out/load.csv"
"$s" crossings_local | cmp - "$out/crossings.csv"
```

Check all **25 tables and 50,387 data rows** with the supplied [independent reader](../../tools/check_kindling.rs), then the HTML projection and the crate tests.

```sh
rustc --edition=2021 -Dwarnings tools/check_kindling.rs -o "$out/check"
"$out/check" "$out"
rustc --edition=2021 -Dwarnings --test tools/check_kindling.rs -o "$out/check_tests"
"$out/check_tests"
rustc --edition=2021 -Dwarnings tools/kindling_room.rs -o "$out/room"
"$out/room" --check
cargo test --locked --offline -p aether-kindling -j 1 -- --test-threads=1
```

The reader links no code from the simulation. It checks table order, shapes, exact settings, labels and decisions. Physical readings stored in exponent notation have a tolerance of 5 × 10⁻⁹ times the larger magnitude plus 10⁻²⁸. The error and roundoff columns use an absolute difference of 10⁻¹⁰ with a 10⁻⁹ ceiling for the ledger residuals. The temperature estimate's error has no such ceiling. The checker recomputes selected balances, sign returns, counts, powers, interventions, ledger effects and all 16 transition selections. Its unit test challenges it with missing digits, a changed gate, a false balance, a changed power, a non-finite value and an extra row.

The [room generator](../../tools/kindling_room.rs) reads the checked-in CSV files and the surrounding markup in `index.html`. Without `--check` it prints the updated HTML. Redirect to a different file first. Its check covers the data projection. Review any changes to interpretation before replacing the archived evidence.

## Read the measurements

Cells, bonds and lines are numbered from zero. Contacts, offers, and completed 32-contact blocks start at one. A cut at 256 allows 256 launches. New launch power is then diverted. Earlier light remains in flight for the balance of its eight contacts. Inlet isolation discards all later receipts on a copy, including those earlier launches.

The scalar field is signed. Its square measures energy. The ordinary tap removes 1/8 of outgoing energy. A bright block needs at least 10⁻⁵ at this tap. An episode requires two or more consecutive bright blocks. `first` and `last` include both qualifying endpoints. Zero for a missing endpoint means no episode. `lit` counts blocks in episodes, `runs` counts episodes in optical tables and hot regions in the mask experiment. `censored` flags a bright final block. A quiet final sample does not prove that a later return is impossible. All time, temperature, energy and price units belong to the model.

Keep binary masks and worker states as strings. Empty fields are inapplicable measurements. Names ending in 0, 1 and 2 refer to the three lines. Rows from repeated thresholds, shifts, interventions or tap reads can share the same underlying history.

### Heat and propagation

| Archive | How to read it |
| --- | --- |
| [thermal](thermal.csv) · [profile](profile.csv) | Closed single-line trials over 4,096 contacts and selected snapshots. A peak is an instantaneous store. Debits and refunds are cumulative. Each bond begins at the cell with the same index. |
| [field](field.csv) | [All cells illuminated](FIELD.md). `interior` is tap energy from initially equal pairs. Divide sums by summed `total` for an energy share. `lead` is −1 if absent and −2 for tied starts. `mismatch` counts amplitudes with unequal bit patterns under translation. |
| [grid](grid.csv) · [change](change.csv) · [scale](scale.csv) | [Exploration and selection](SUCCESSION.md). Distinguish one later light from strict, ordered, single uncensored episodes. The scale test multiplies the floor by both the relative factor and width/32. |
| [paths](paths.csv) | Three lines per block. Incident light, tap, charge and expenditure are block sums. Work, movement and heat are final stocks. Flight, cumulative exports, the availability bound and the residual describe the entire instrument and repeat on each line. |
| [turns](turns.csv) · [waveform](waveform.csv) | [Signed test](TURNS.md). `selected` fixes one retrospective measuring bond per line. `maximum` preserves ties. The full signed trace at that bond spans 1,024 contacts. A bright release can make zero turns. |
| [isolate](isolate.csv) · [cutoffs](cutoffs.csv) | Compare isolating a receiver with cutting off launches upstream. Isolation starts a fresh 1,024-contact observation at the fork, with its own block origin. `pre_` columns precede discharge. `final` is the receiver's total remaining energy. |

### Loss and optical reading

| Archive | How to read it |
| --- | --- |
| [balance](balance.csv) · [breaks](breaks.csv) | [Complementary inputs](LOSS.md). Compare changing the dose, timing, location or sign with closing one or both outlets. A temporary shutter blocks launches after `from` through `until`. The flat replay spreads the same received energy equally on each contact. |
| [unequal](unequal.csv) · [endings](endings.csv) | Unforced 720-setting grid. The initial criterion selected 50. The [broader study](ENDINGS.md) retains 85 at three relative times. These forks keep the original clock and prefix. `early_enough` means the fork precedes every contact of the first visible block. |
| [halfway](halfway.csv) | [After one end](HALFWAY.md). Same setting order. Each `permit` string begins with m and contains 128 successive decisions, with 1 for a paid request. Peak is the largest collector balance at an offer before that debit. The 149 receiver forks include 64 arrivals between ends and all 85 later ones. Quenched copies also receive no further input. |
| [seams](seams.csv) | [Boundary counter](SEAMS.md). The 924 distinct arrangements include mirror images and rotations. `estimate` is a count. Reverse sweep, stronger springs, low and high dose columns hold first tap energies. Early and total integrate 32 and 2,048 contacts. |
| [repeat](repeat.csv) · [calibrate](calibrate.csv) · [reuse](reuse.csv) | [Second and subsequent readings](CALORIMETER.md). The first two tables aggregate 924 cases at each delay and pattern. The last tracks eight readings on each of 24 lines. `limited` applies a 10⁻¹⁰ threshold to the first tap only. The external meter integrates all exported light. |

### The two boundaries of a service

| Archive | How to read it |
| --- | --- |
| [services](services.csv) | [Native workers](PROCESS.md). Each of 23 trials offers 32 keys. State characters in line order mean new entry (1), insufficient funds (0), previous reply (c) or absent offer (`-`). Charge is measured before the debit. Prefix lengths count consecutive matching exposure records from the start of the paired trial. |
| [cadence](cadence.csv) | [Schedule replay](LOAD.md) for a sink. Each row is a period, offset and price. First and last refer to accepted contacts. Overlap counts offers with multiple handlers. Continuous also requires ordered service without an interior gap. |
| [survey](survey.csv) · [load](load.csv) | [Return the unused tap](LOAD.md). The survey uses in-memory totals. The second table gives 32 blocks for each of 40 native trials with one row per line per block. `forward` includes any returned power. The collector is the store after accepted work. Paid, lost and removed are cumulative for the whole world. |
| [crossings](crossings.csv) | [All sixteen transitions](CROSSINGS.md) in processes. Setting is the one-based data row in [halfway](halfway.csv). Each of 128 keys has block-integrated taps, instantaneous collector balances, local ordinals and results. `duplicate` counts extra executions of a key. `conflict` counts insertions into a slot first occupied by a different key elsewhere. |

[Worker state](../../research/aether-kindling/src/service/worker.rs) · [Process boundary](../../research/aether-kindling/src/service/native.rs) · [Optical guides](../../research/aether-kindling/src/optics.rs) · [Counter](../../research/aether-kindling/src/seams.rs) · [Table generators](../../research/aether-kindling/examples/measure)
