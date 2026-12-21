# Vane · A junction that remembers the order of light

[Open the observatory](index.html) · [Research note](../notes/ETHER_VANE.md) · [Return map](RETURN.md) · [One job](PROCESS.md) · [Rust](../../research/aether-vane/src/lib.rs)

**Try this first.** In [Four flashes](index.html#orders) leave the gap at 8. Choose **Reverse second**. The next unit of light returns 88.11% through the common mouth instead of 36.28%. Choose **Mirror both**. The tilt changes sign and the return stays put. In [Ask again](index.html#read), compare the first and 52nd readings. A change to the hidden interior can be nearly invisible on the first reading and redirect most of the light later.

Construction 08 starts from [Accord's two resting histories](../accord/orientation.csv). Its [initial protocol](PROTOCOL.md) precedes the numerical trials. We selected a material after the first sweep, then specified [two majority tests](OPERATION.md). A count or a timing interval in an experiment is a laboratory observation unless the source explicitly places it in the body.

## Run the junction

From the repository root, with stable Rust and Cargo, no third-party library or network service is needed.

```sh
cargo build --release --locked --offline -p aether-vane -j 1 --bin vane --example testbed
target/release/vane demo
cargo test --locked --offline -p aether-vane -j 1 -- --test-threads=1
```

The four demo rows show which side receives the first pulse of each pair, the second pair's common output, the first and last common returns in 512 inquiries and the final side displacement difference. The two mirrored rows in each class agree at the common mouth.

To send your own light, run `target/release/vane ports`. Each line contains three signed fields, A, B and C. Each field is four finite components, the real and imaginary parts in each of two polarizations. Supply components in [−64,64]. The reply gives the twelve emerging components in the same order followed by the heat released. The response is −1. The body persists to the next line. A dark line is a physical encounter. End of file performs no extra observation.

```sh
printf '%s\n' \
 '0 0 0 0 8 0 0 0 0 0 0 0' \
 '0 0 0 0 0 0 0 0 0 0 0 0' \
 '0 0 0 0 0 0 0 0 8 0 0 0' \
 '1 0 0 0 0 0 0 0 0 0 0 0' | target/release/vane ports
```

## Reproduce all 17 tables

[Source of the final trials](https://github.com/mila411/aether-architecture/tree/9578ef82b35a72e6bd2a58039c959b5eecf1818d/research/aether-vane) · [Experiment driver](../../research/aether-vane/examples/testbed.rs) · [Independent checks](../../tools/check_vane.rs) · [Browser data projection](../../tools/vane_room.rs)

The recorded build used rustc 1.89.0 on aarch64-apple-darwin. Run the build above, then generate each table in a new scratch directory. Each table is also a separate short command. The last experiment launches three local child processes per run and uses anonymous pipes. It opens no sockets.

```sh
set -eu
out="$(mktemp -d)"
for table in choices lean triangles legacy drift orders alone range wear orbit basins paired allocation margin saturation darkness
do
  target/release/examples/testbed "$table" > "$out/$table.csv"
done
target/release/vane processes > "$out/processes.csv"
target/release/vane local > "$out/local.csv"
cmp "$out/local.csv" "$out/processes.csv"
rustc -O --edition 2021 -D warnings tools/check_vane.rs -o "$out/check_vane"
"$out/check_vane" "$out"
rustc --edition 2021 -D warnings tools/vane_room.rs -o "$out/vane_room"
"$out/vane_room" --check
```

The default checker requires every archived field, header and row in the same order. It also recovers single-body positions by summing geometric decay between impulses, checks energy accounts and revisits the principal controls without linking the simulator. If the strict comparison fails, `"$out/check_vane" --relations "$out"` runs selected numerical and structural checks only. A pass in that mode cannot certify reproduction of the archive. Compare the actual files. Small floating-point changes can be amplified.

`vane_room` with no argument writes the HTML with a fresh data block to standard output. It reads the existing template and the saved tables. Direct its output to a new file. The room is a projection of measured records and contains no second optical solver.

## Read the archive

The 17 CSV files contain 26,664 data rows. These include time samples, copied preparations and counterfactuals. They are not independent replications. There are no dimensional units. Stage names, sample IDs and contact indices are harness data. Within each table a sign of +1 is written `1`.

A `dose` is supplied energy. `escaped` includes all exterior light over the run, `heat` the section losses and `stored` the remaining kinetic and optical energy. Add `dump` when present unless `spent` already includes it. In the triangle sweep `residue` is final storage. In the darkness experiment the dose is 4,096. `error` is the largest sampled absolute one-contact energy discrepancy in that trial. Independent control forks have their own accounts. Never add the energy of the same initial state once per fork to the cost of an individual history.

### Where a side comes from

- [choices](choices.csv) and [lean](lean.csv) use [the open junction](../../research/aether-vane/examples/testbed/choice.rs). `single` lights B at contact zero. `together`, `opposed` and `other_mode` include A at that contact with the side light aligned, negated or orthogonally polarized. `stagger` gives B and C the same amplitude a contact apart. `balanced` illuminates both together. Later fronts are at A. `share4096` and `share_b` are B's fraction of the **next** B plus C scattered power for A alone, before the moving sections. `first90` is the first positive index reaching 90% for either side, zero if absent. `out_b64` and `out_c64` sum actual exits over the last 64 illuminated contacts. `next_b` uses the actual next front after 1,024 empty contacts. The ledger includes that probe.
- [triangles](triangles.csv) uses [two orders](../../research/aether-vane/examples/testbed/ring.rs) and exchanges the two leads as well. `ab`, `ac` and `bc` are flight lengths. The opening two contacts carry one equal supply at each neighbour in turn. `first90` concerns the local weights, including during the tail. Light actually leaving B and C travels through other junctions. The mirror, eye and matched-input columns count numerical disagreements under the exchange.
- [legacy](legacy.csv) and [drift](drift.csv) [mount old paths](../../research/aether-vane/examples/testbed/past.rs). `common` places both old paths beside the old writer in one junction. `bridge` places the old paths at the two other ends of two leads. `order` controls earlier light at the bridge, with zero for simultaneous. `pump` counts additional unit fronts. `drain` removes optical and kinetic residue before the inquiry. `probe` is energy. The signed components, power and momentum at contact 4 include the local tail. `observed` sums the common output from contact 0 through 256. `spent` includes all transfers out, including the dump.

### Does an old position participate in another encounter?

- [orders](orders.csv) gives two equal-dose episodes to a [continuous triangle](../../research/aether-vane/examples/testbed/encounters.rs). `first` and `second` specify B before C for 1 and the reverse for −1. `lag` is the front separation and `rest` the number of empty contacts after the first pair. `live` runs without intervention. `rest` as a control value drains momentum, held and flying light. `inside`, `peers` and `even` additionally retain the odd part of the positions only inside A, only in B and C, or nowhere. `flip_eye` exchanges A's two side positions after drainage. `out2` and `travel` include 512 empty contacts after the second pair. `later` and `inquiry` cover a new unit input at A and 256 empty contacts. Energy left from the second exposure can still be present.
- [alone](alone.csv) gives both pairs directly to [one Vane](../../research/aether-vane/examples/testbed/alone.rs). Each pair has 1,024 empty contacts afterwards. The final test again has 256. Compare the four orders at fixed amplitude, gain and lag.
- [range](range.csv) uses [the selected operation](../../research/aether-vane/examples/testbed/reader.rs). `relation` is 1 for repetition and −1 for reversal. Each row also checks the other starting order. `one_even` and `two_even` make one pair simultaneous with identical carriers. In the carrier trial each front has its own two phases and polarization weights. Timing varies the two lags from 6 to 12 and both waits from 256 to 1,024. `near` also varies both pair amplitudes and gain by up to 5%. `broad` uses lags from 1 to 24, waits from 0 to 128 and variations up to 25%. Sequence seed 805 restarts in each group. The `during` score compares with half the second dose. The `home` score compares with `sides`. Count one paired success only if repetition is below and reversal is above, strictly.
- [wear](wear.csv) uses the same reader without reinitialization for 256 inquiries. `period` includes the input contact. At period 1 there is no intervening darkness. `home` and `sides` sum the entire interval. `gap`, `eye` and `held` are measured before an inquiry. Here `held` includes momentum as well as optical storage.
- [orbit](orbit.csv) and [basins](basins.csv) follow [the relaxed map](RETURN.md). In [the full run](../../research/aether-vane/examples/testbed/orbit.rs), `live` is uninterrupted, `rest` drains the residual, `mirror` exchanges the two resting sides, `matched` preserves total side admittance when equalizing and `mean` preserves mean displacement. `side_effect` probes each individual side on discarded copies. No such light enters the common inquiry. `field_error` is the largest norm difference from `rest` over the 512 contacts of that read. `law_error` checks one relaxed step. The fully relaxed scan uses supplied weights and no waves in flight.
- [paired](paired.csv) attaches a [second body](../../research/aether-vane/examples/testbed/load.rs) from the outset. `gain` belongs to the far body. The near response is −1. `bare` and `bare_travel` are measurements on the unattached control. `forward` and `backward` count passages during the second episode. `remote` is the combined output at the far exterior. `far_travel` records one of the two equal outer positions. `far_link` is the final position at the far end of the internal connection.
- [saturation](saturation.csv) and [darkness](darkness.csv) replace log weights by [a bounded response](../../research/aether-vane/examples/testbed/limits.rs). Width zero selects the original unbounded law. The first table uses one body with response −1, a unit front every 128 contacts and selected reads through 512. The second gives A 4,096 unit fronts in a triangle with equal two-cell leads, then samples kinetic energy, held fields and travelling light up to 16,384 dark contacts later. `lost` is energy removed since illumination stopped.

### What fails when the light carries a job?

- [allocation](allocation.csv) and [margin](margin.csv) run [two workers and one source](../../research/aether-vane/examples/testbed/allocation.rs). The first action is one-based within the 64-contact offer window, zero if absent. All actions before that window and throughout another 128 contacts are counted separately.
- [processes](processes.csv) uses the [cut experiment](PROCESS.md). `swap` reverses the two preparation flashes. `worker` is 1 for B and 2 for C. `cut` is a zero-based contact. `comparisons` is repeated on both members of a pair. Count it once. `frames` counts checked worker replies including the source. `spent` includes all escaping light, heat and terminal absorption. An effect is counted from the same free-exit light and incurs no separate debit.
