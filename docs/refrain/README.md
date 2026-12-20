# Refrain · Can light leave a way of answering?

[Open the offline room](index.html) · [What we found](../notes/ETHER_REFRAIN.md) · [Material](../../research/aether-refrain/src/lib.rs) · [Laboratory](../../research/aether-refrain/src/lab/mod.rs)

Teach one sample a pause of thirteen contacts. Teach two others six contacts each. Pass each response through 32 cold samples using light. Put the two short pauses in series, with one contact of flight between them. Ask for the same thirteen contacts back.

On separate copies both arrangements originally gave the same 256 answers. At the end of the journey **the single sample gives one correct answer, for the dark beam. The pair still gives all 256.** The two pieces cost twice as much material and twice the light to pass on. Both routes use the same eye. In [one continuous train](index.html#live) even the pair starts missing light.

## Play it in a shell

Start at the repository root with stable Rust and a POSIX shell. The project uses the standard library. Keep the same shell through these examples. On shells that support it, enable `set -o pipefail` to surface an error from any stage.

```sh
cargo build --release --locked --offline -j 1 -p aether-refrain
s=target/release/refrain
room=$(mktemp -d)
"$s" interval 13 | "$s" relay 32 | "$s" pass --save "$room/long" >/dev/null
"$s" interval 6 | "$s" relay 32 | "$s" pass --save "$room/left" >/dev/null
"$s" interval 6 | "$s" relay 32 | "$s" pass --save "$room/right" >/dev/null

"$s" beam 00111010 | "$s" pass --from "$room/long" --power | "$s" eye tandem
"$s" beam 00111010 | "$s" tandem "$room/left" "$room/right" | "$s" eye tandem
```

Each line below is the complete record from a separate apparatus with its own incident beam.

```text
0000000000000000000000000000000000000000000000000000000000000000
0000000000000001110100000000000000000000000000000000000000000000
```

Try another word. Removing `"$s" relay 32 |` from each preparation in a fresh directory recovers the originals. A saved sample contains material constants, displacement, momentum and heat in each frequency band. No proposed answer, interval, example or age is saved. A new invocation with `--from` reopens the same state. For continuous use, keep the process alive or specify `--save` with a fresh path and start the next invocation from that path. Saving never overwrites a file. A laboratory restart can replicate energy. No restart occurs inside a relay.

### Remove the reset

Keep the two samples from above and try a single uninterrupted beam. The first 2,048 contacts contain all 256 eight-bit words with no gaps. There is one 64-contact tail at the end. The first error comes at zero-based contact 178, or 182 when the word order reverses. Compare the [unbroken records](budget.csv) with the independently reopened cases. The previous command read working copies and left both files intact.

```sh
"$s" train | "$s" tandem "$room/left" "$room/right" | "$s" eye tandem > "$room/forward"
"$s" train reverse | "$s" tandem "$room/left" "$room/right" | "$s" eye tandem > "$room/reverse"
wc -c "$room/forward" "$room/reverse"
```

Each file has 2,112 decisions plus a newline. Choose a second pair of intervals summing to twelve and repeat in a fresh directory. The material cost and the energy of all exposures stay fixed.

## Four exposures, one material

```sh
for example in single opposed aligned faint; do
  "$s" expose "$example" | "$s" pass --save "$room/$example" >/dev/null
  "$s" beam 00111010 | "$s" pass --from "$room/$example" --power | "$s" eye
done
"$s" beam 00111010 | "$s" tandem "$room/aligned" "$room/opposed" | "$s" eye tandem
```

| Preparation | Flash contacts for this beam, counted from zero | Reading on the eight-bit alphabet |
| --- | --- | --- |
| `single` | 8, 9, 10, 12 | Copy the light from six contacts ago |
| `opposed` | 8, 11, 12, 13 | Change between six and seven contacts ago |
| `aligned` | 8, 9, 10, 11, 12, 13 | Either of those two was bright |
| `faint` | 9, 10 | Both were bright |
| `aligned` then `opposed` | 15, 16, 18, 21 | Difference between 13 and 15 contacts ago |

Only the terminal sees an energy. The first Y in a tandem arrives signed at the next X. Add `--field` after the two paths to see the final signed Y instead of Y squared. In an ordinary `pass` the default output contains both signed exits. This is enough to bring your own light.

```sh
printf '0.125 0\n-0.0625 0\n0 0\n0.03125 0\n' | "$s" pass --from "$room/single"
```

This last stream ends after four contacts, before the main return. Send `0 0` for each additional quiet contact. Ending a stream does not advance time in the material.

## Give a response to a cold sample

```sh
"$s" handoff "$room/opposed" 32 0.125 | "$s" pass --save "$room/child" >/dev/null
"$s" beam 00111010 | "$s" pass --from "$room/child" --power | "$s" eye student
```

Only the left process is given the parent's state. The pipe carries two signed fields per contact. The student gives flashes at 8, 11, 12 and 13. Repeat with `aligned` and a new file. The instantaneous incoming Y energies agree to numerical precision, yet the new medium gives a different answer.

### What crosses each boundary

* `expose` and `interval GAP [invert]` are laboratory light sources. The latter supplies one positive X pulse and one Y pulse at a gap of 1 through 326 within a fixed 328-contact exposure. The optional flag changes the Y sign. The interval survey tested 1 through 24.
* `beam BITS` converts each 1 to amplitude 1/8 at X, keeps Y dark and adds at least 56 empty contacts, at least 64 contacts in total. The receiver has no word boundary. Arbitrary streams are accepted as pairs of real numbers. One line supplies one contact. The implementation limits each input to a combined incident energy of at most one million per line.
* `handoff FROM ENERGY REFERENCE_SHARE` emits the incident pair for a cold sample, including a one-contact guide and the parent's entire Y trace within the 329-contact transfer. `relay HOPS` reads an optical exposure to prepare the first sample, then performs one or more such transfers with the fixed split. Its output is the incident light for the last sample. A new `pass` with no `--from` receives it. End of input is the experimenter's instruction to begin relaying.
* `eye` sees a stream of nonnegative finite numbers. Each number at or above `8.03182696315822e-5` gives a 1. The fixed `student` and `tandem` settings use `5.22945460734313e-5` and `2.04634497559503e-6` respectively. No peak picking, retiming, gain adjustment or history enters the comparison. `lab` is the separate experimental driver. Only its scorers know what should have happened.

## Reproduce the evidence

Solver revision [bd05f9c](https://github.com/mila411/aether-architecture/commit/bd05f9c041efa3d4bbb84e026cba72145bee00ba), `rustc 1.89.0`, `aarch64-apple-darwin`, release, one build job. The first twelve tables agree byte for byte with [8edbc9d](https://github.com/mila411/aether-architecture/commit/8edbc9d32a901a82037d133dafecd5bde69f8318), before the equal-cost comparison. The archived runs use no random source, wall clock, network or accelerator. The calibration sheets were saved in advance and matched the final run byte for byte here. For another platform, compare the discrete events and numerical tolerance separately.

```sh
cargo test --locked --offline -j 1 -p aether-refrain -- --test-threads=1
cargo build --release --locked --offline -j 1 -p aether-refrain
s=target/release/refrain
fresh=$(mktemp -d)
for table in scan words controls wear echoes splits transfer lineage phase arrivals ledger intervals budget; do
  "$s" lab "$table" > "$fresh/$table.csv" || exit 1
done
rustc --edition 2021 -D warnings tools/check_refrain.rs -o "$fresh/check"
"$fresh/check" "$fresh"
rustc --edition 2021 -D warnings --test tools/check_refrain.rs -o "$fresh/test"
"$fresh/test" --test-threads=1
rustc --edition 2021 -D warnings tools/refrain_room.rs -o "$fresh/room"
"$fresh/room" --check
```

[The independent checker](../../tools/check_refrain.rs) expects 9,084 rows. It compares column order, identifiers, parameters, counts, decisions, masks and missing values exactly. Numeric results allow `2e-12 + 2e-10 × max(|a|, |b|)` and energy residuals must be in `[0, 2e-12]`. This tolerance alone cannot establish the symmetry at roundoff. The separate tests also check the sign relation, the failure of that relation in two controls, the masks by independent integer operations, the repeated response and the raw energy ledgers.

The [room builder](../../tools/refrain_room.rs) reads the text of [index.html](index.html) as a template and embeds selected rows from the archive. Without `--check` it writes the complete file to stdout. Redirect to a fresh file and compare it before replacing a room. No code in the browser integrates the medium. The controls select recorded experiments and switch views of measured amplitudes. The page works from a local file. The adjacent files are needed for links to evidence.

## Table guide

Read the [first question](PROTOCOL.md), the [pilot and calibration plan](FOLLOWUP.md) and the [transfer log](TRANSFER.md) in that order. Each appendix records which answers were already known. Data use dimensionless energy and contacts. Unless a column explicitly measures a field, an optical receipt is amplitude squared. All binary strings retain leading zeros. A blank denotes an unmeasured or undefined quantity, including a missing first failure.

| Table | Rows | Interpretation |
| --- | ---: | --- |
| [scan](scan.csv) | 648 | Original grid. `dark` is the largest undesired receipt and `bright` is the smallest desired one. `gap = bright − dark`. Positive means one threshold can separate the short examples. |
| [words](words.csv) | 2,560 | A new copy per probe. Pilot, selected and both tandem orders. `wanted` and `seen` are 64-bit hexadecimal masks with contact 0 in the least significant bit. `bright` is empty if no light is expected. `energy` sums Y over the entire record. |
| [controls](controls.csv) | 188 | One row per preparation and intervention. `count_ok` ignores locations. `exact` checks them. `missed` and `extra` count individual contacts across all words. `removed` is energy discarded at intervention. `y_energy` sums over separate replays. |
| [wear](wear.csv) | 1,536 | Three beams repeated 128 times on four samples. `motion` and `heat` precede the round. The twin ages in darkness. Only an audit copy of it is read. |
| [echoes](echoes.csv) | 24 | Single flash, signed challenge or no input at four taught gaps and two signs. Peak by absolute field. `off_target` counts energy where the ideal trace is zero. The last 320 contacts of the exposure are dark. |
| [splits](splits.csv) | 36 | Transfer energy and fraction to the reference. The shared student threshold comes from short examples only. |
| [transfer](transfer.csv) | 156 | First generation at all splits, ten-bit words, second transfer and balanced parent heat. `original` and `adjusted` are complete answers under the two eyes. `initial` includes the parent and split flash. `delivered_y` is an internal transfer. Sum escaped, cooled, parent, flight, motion and heat to close the account. |
| [lineage](lineage.csv) | 128 | Four original preparations, 32 successive transfers. Each of four score columns tests all 256 words. `dark` and `bright` refer to the original task. `y6`, `y7` and `peak` come from a separate pulse. |
| [arrivals](arrivals.csv) | 1,316 | All 329 incoming pairs for both preparations under four conditions. `background` is an amplitude fraction. Both receive the same X. The two Y columns are signed. |
| [phase](phase.csv) | 24 | Direct, alternating and rectified transfers. Maximum defects compare the two original arrivals before intervention. `seen` is the child record on `00111010`. |
| [ledger](ledger.csv) | 1,568 | Continuous traces from cold. Preparation at 0–327, then `00111010` with its tail at 328–391. Stocks are after the contact. Error is cumulative. |
| [intervals](intervals.csv) | 856 | Fixed-length exposures. `peak` is measured even below threshold. `exact` uses the specified stage eye. The exploratory `common_exact` uses the tandem eye for both routes. Cosine and energy use a signed challenge. `error` refers to the last handoff for a single and the largest handoff residual in either line for a pair. |
| [budget](budget.csv) | 44 | Eleven divisions of thirteen, two transfer counts and both continuous orders. `distance` is the worst signed distance to the fixed eye on short beams. `fresh` counts independent answers. `record` is 2,112 binary digits in chronological order, including leading zeros. Charge `initial` is at the start of the continuous probe, after preparation and travel. |

The original exposure and transfer epochs are supplied. There is no claim of a common clock emerging here. “Generation” counts transfers to cold material. It excludes the independent copies that allow destructive testing.
