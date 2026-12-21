# Shoal · What passed while every opening was closed?

[Open the observatory](index.html) · [Research note](../notes/ETHER_SHOAL.md) · [Material law](FIELD.md) · [A continuous lamp](OPERATION.md) · [Three processes](PROCESS.md)

**Try this first.** In [Dark interval](index.html#sheet) watch site −32 of the ring at contacts 28 and 29. Two components of motion, each too small to let light through alone, reach a combined speed of 0.53275. The yield is 0.5. The three amber sites at the two edges form one opening across the seam. Change the preparation to **One origin · line**. The opening never comes back.

[Two pasts](index.html#order) changes the question. Raise the early yield to 2. Now the original sites have *never* admitted light. Later, exactly the same openings form. In [Blank strip](index.html#blank) the later region can be left out of the world until contact 14. [One job](index.html#job) asks whether this newcomer can know who acted in its absence.

Shoal is Construction 09. Only two signed mechanical amplitudes survive at each site. A front crosses the sheet or returns to the face it came from. The mechanical disturbance has time to travel, spread and dissipate. Light itself does not wait in a buffer. The [protocol](PROTOCOL.md) was committed before the first trial. We chose a pulse count after seeing the unloaded records, wrote the [operation](OPERATION.md) before applying the load and fixed the [process question](PROCESS.md) separately. Sweeps, interventions and detector comparisons are exploratory.

## Run the sheet

Use stable Rust at the repository root. The research workspace builds offline. The new crate has one direct local dependency on [Vane](../../research/aether-vane/src/lib.rs) for optical values and the long-rest control.

```sh
cargo build --release --locked --offline -p aether-shoal -j 1 --bin shoal --example shallows
target/release/shoal demo
cargo test --offline --locked -p aether-shoal -j 1 -- --test-threads=1
```

The first two columns give the order of the faces at each source. F means front and B means back. With a continuous vertical pilot and horizontal writing flashes, a single receiver on the far face sees these pulse starts.

| Left | Right | Contacts | Count | Decision |
| --- | --- | --- | ---: | --- |
| FB | FB | 1, 9, 29, 39 | 4 | equal |
| FB | BF | 1, 9, 34 | 3 | opposite |
| BF | FB | 1, 9, 34 | 3 | opposite |
| BF | BF | 1, 9, 29, 39 | 4 | equal |

The detector gets one power value per contact. It cannot tell how many sources supplied a record. Try [a six-contact delay](index.html#light) with opposite orders for a wrong answer. The protocol originally counted all transmitted light. See [the receiver audit](OPERATION.md#which-light-reaches-the-detector) for the difference.

## Send your own front

Run `target/release/shoal ring 64` or `target/release/shoal line 321`. Choose 3 to 4,096 sites. Each line of standard input supplies one incident horizontal front. Start with a default amplitude. Add any number of `site radius amplitude` triples. Each patch includes both endpoints and the first matching patch wins. Indices start at zero. Radius and site must be smaller than the sheet. Positive amplitudes arrive from the front and negative from the back. Magnitudes may not exceed 64. A line containing just `0` advances in darkness.

```sh
awk 'BEGIN {
  for (t=0; t<=29; ++t) {
    if (t==0) print "0 32 3 2"
    else if (t==8) print "0 32 3 -2"
    else if (t==29) print "1"
    else print "0"
  }
}' | target/release/shoal ring 64 | tail -1
```

The last row reports 64 units incident and about 0.297995 transmitted at sites 0, 1 and 63. Columns are incident, transmitted, reflected, heat, edge loss, remaining mechanical energy and cumulative pulse starts. Positive site outputs follow as `site=power`. This stream reports the simulation's total through channel. The last front acts on this sheet. Reading a second time is another intervention.

## Reproduce all 23 tables

[Recorded driver](https://github.com/mila411/aether-architecture/tree/67add94d6f11c3f8c72ec80b223a4523a3433203/research/aether-shoal) · [Trial source](../../research/aether-shoal/examples/shallows.rs) · [Independent checks](../../tools/check_shoal.rs) · [Room projection](../../tools/shoal_room.rs)

The recorded build used rustc 1.89.0 on aarch64-apple-darwin. After the build above, write to a new scratch directory. Each table is a separate short command. The last test starts local processes and exchanges data through anonymous pipes.

```sh
set -eu
out="$(mktemp -d)"
for name in pulse births \
    atlas cuts returns bound \
    loaded challenge pilot impostors \
    interiors serial second crossing reflection bridge \
    buckets sealed \
    stagger virgin paths \
    residue
do
    target/release/examples/shallows "$name" > "$out/$name.csv"
done
target/release/shoal processes > "$out/processes.csv"
target/release/shoal local > "$out/inline"
cmp "$out/processes.csv" "$out/inline"
rustc --edition 2021 -O -D warnings tools/check_shoal.rs -o "$out/check"
"$out/check" "$out"
rustc --edition 2021 -D warnings tools/shoal_room.rs -o "$out/room"
"$out/room" --check
```

The default checker requires exact bytes for 23,897 data rows and reconstructs selected relationships without importing the simulator. `"$out/check" --relations "$out"` checks dimensions, finite numeric fields and selected relationships when investigating a different build. A pass in that mode cannot certify a reproduction. The room tool embeds selected columns from the archive. Without `--check` it writes the rebuilt HTML to standard output. Redirect to a new file before comparing.

## Read the records

All tables have headers, no quoted fields and dimensionless values. A contact labelled `t` sees the state **before** light t. The standard flashes arrive at 0 and 8. Motion and heat then advance once. Signed order +1 means FB and −1 means BF. In the following tables `birth` is the first candidate after at least two wholly closed contacts following preparation. Zero means no candidate in the window. Require `distance > 0` separately for a new location. Distances are in lattice steps. A capacity sums the local transmitted fractions under a hypothetical unit front. A dose and a ledger count actual light. A sum over copies does not supply work to the continuing field.

| Record | What to audit |
| --- | --- |
| [pulse](pulse.csv) | Four preparations through 52. `closed` is the current run of completely closed contacts after 8. `probed` sends a front into a fresh copy at each step. `right`, `left` and `center` refer to the antipode on the ring or the line midpoint. |
| [atlas](atlas.csv) | Motion and power fraction by time and offset. The line view clips to ±48, with a check that no outside site opens. Whole-line energy can extend beyond the view. |
| [births](births.csv) | Crossed signs, no drift, no spreading, or one component removed at 20. Cut +1 removes right motion, −1 left. `sum` and `duration` include every late active episode through 52. `support` is maximum participation after the second flash. |
| [cuts](cuts.csv) | Branches at 20. `old_energy` is the energy at all formerly open sites, `removed` is charged separately. `initial` counts sites open immediately after the edit. |
| [returns](returns.csv) · [bound](bound.csv) | Completed late episodes and lifetime checks through 512 on the ring and 200 on the line. Distances use the union preceding the **first** candidate. `censored` flags an unfinished episode. `certain` is the first sufficient extinction certificate, zero if absent. |
| [paths](paths.csv) | Circumference, dose, yield and grid controls. `min_distance`, `peak`, `sum` and `duration` cover the first late episode only. `pulses` counts all starts. `longest_gap` can include the final quiet tail. |
| [crossing](crossing.csv) | Joint evolution and sum of two separately written lines. `strip_gap` checks the greatest energy difference at any site strictly between the footprints. |
| [interiors](interiors.csv) | Balanced four-flash words. `written` and `local` are mechanical energy just after writing across the sheet and in both writing patches. `center` sums late capacity at the midpoint. `none` omits one source. |
| [sealed](sealed.csv) | Change the yield through 19, keep the pressure law. `divergence` is the largest later capacity change from a continuously normal yield. |
| [reflection](reflection.csv) | Fixed-face probes on copies of one ring and its full reversal. Far means the antipode. `after` is energy on the probed copy after propagation. |
| [serial](serial.csv) · [second](second.csv) | Send a second pair at the original site after `pause` contacts. `birth` and trace time here are relative to that pair. `sum` starts at the first candidate. `full` always covers 12 through 52. `alone` omits the next pair. The old mask includes every earlier return. |
| [residue](residue.csv) | Compare another FB with BF after a variable wait. `predicted` uses the launch mean, which only the ring conserves. `leftover` is energy above the uniform mode. Heat and escape start at 9. |
| [bridge](bridge.csv) | Vane and Shoal after the old rest. `vane_read` sums the common return across 512 contacts. `sheet_read` and `sheet_reflection` use a single unit front per sample. Their inputs and read channels differ. |
| [loaded](loaded.csv) | A pilot from the start. `sites`, `pieces`, `support` and `peak` precede exposure. `stored_after` follows transport. Output, heat and losses are per contact. |
| [challenge](challenge.csv) · [buckets](buckets.csv) | Aligned by row. The baseline decision, deviations and alternative receiver counts. `raw_first` and related dates use 53 for no hit. `value` specifies the single changed parameter. |
| [pilot](pilot.csv) · [impostors](impostors.csv) | Long runs at transitions and checkpoints through 2,304, plus unrelated one-patch flashes. `onsets` preserves ordered contact numbers as a string. |
| [stagger](stagger.csv) · [virgin](virgin.csv) | Separation is twice `range`. The right start is delayed. At `reveal`, six steps after the last flash, the optional pilot starts. `untouched` counts sites between centres with exactly zero motion throughout the prefix. `positions` lists offsets of the first opening from reveal onward. `all_clean` requires every active site from reveal onward to have been untouched. `core_energy` uses offsets −8 to +8. |
| [processes](processes.csv) | Sixteen arrival controls and 98 pairs with a changed terminal connection. [Accounting and column meanings](PROCESS.md#read-the-ledger). |

A numerical limit on motion can certify closure. A missing recorded event by itself only describes the observation window. The research note distinguishes decisions available to a receiver from quantities known only to the laboratory.
