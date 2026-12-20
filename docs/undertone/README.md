# Undertone · Read the light, lose the pause

[Research note](../notes/ETHER_UNDERTONE.md) · [Offline observatory](index.html) · [Law in Rust](../../research/aether-undertone/src/lib.rs) · [Apparatus](../../research/aether-undertone/src/apparatus.rs) · [Original protocol](PROTOCOL.md) · [Local model](LOCAL.md) · [Follow-up decisions](RETURN.md)

The first machine in this directory fails to delay a new beam. The last one can turn the slightest asymmetry into slow changes in which outlet is brightest. Both use velocity, strain and diffusing heat in a line of identical sites.

## Try it in a shell

Use the repository root and a shell with pipes. The runtime uses the Rust standard library. The survey adds a development dependency on the existing Refrain crate. No service, account, GPU or download is required. Use the same shell throughout. Enable `set -o pipefail` if your shell supports it.

```sh
cargo build --release --offline --locked -p aether-undertone -j 1
s=target/release/undertone
"$s" flash 1 | "$s" series 2
"$s" flash 2 | "$s" series 2
```

Read the `fraction` column. Expect about 0.0431 → 0.7807 → 0.0431 in the first run and 0.7804 → 0.0431 → 0.7807 in the second. Try `flash 3`. The first and third gaps give the same sequence of brightness classes. Try `flash 0` to omit the second flash altogether.

### Put each line in a different process

```sh
"$s" flash 1 | "$s" send | "$s" receive 1
"$s" flash 1 | "$s" send | "$s" via 1 | "$s" receive 2
"$s" flash 2 | "$s" send | "$s" receive 1 12 1
printf '0.5\n0\n-0.1\n0\n' | "$s" pass
```

Only one signed amplitude per contact crosses a pipe. The third example removes the receiving lamp during transfer. The child emits a bright response once its lamp comes on after separation. Repeat with gap 1. That setting loses the distinction. `pass` accepts arbitrary field streams, including darkness. It gives the raw reflection at each contact. `send` and `series` also accept arbitrary incident beams. A malformed, empty, oversized or nonfinite field is an error. A transfer stream must have exactly 65,536 contacts.

| Command | Supplied from outside |
| --- | --- |
| `flash GAP [AMPLITUDE]` | 328 contacts. Two equal flashes at 0 and GAP, or just one for gap 0. Default field `(15/8)/√2`. |
| `pass` | A cold 12-site line, with one open face. Stop at the end of input. |
| `series HOPS [DELAY [T]]` | Run all the stages in one process. HOPS 0 reports the original. The CLI caps a run at 64 transfers. |
| `send` | After the input, power the original for one interval and emit its reflection during the next. |
| `via HOP [DELAY [T]]` | Receive, disconnect, run alone for one interval and send the next reflection to another process. |
| `receive HOP [DELAY [T]]` | Receive, disconnect, observe for one interval, then stop. |
| `ring GAPS [WINDOWS [DELAY [T]]]` | Supply 1 to 16 gaps separated by commas. Use a fresh line per gap. Close the paths after warm-up. Record up to 4,096 windows of 240 contacts. |

An interval is 65,536 contacts. The lamp period is 30, peak `3/(128√2)`. All lamp phases start together when the first preparation ends. Hop j receives at lamp contact `(2j−1) × 65536`. The hop number is a laboratory phase setting. Altering it alters the experiment. Default guide delay is 12 contacts and T = 0.25 is **field** transmission. It passes 1/16 of the incident energy when the other port is dark. The guide and the local lamp mix at a passive junction. A transfer ends with real light still in flight. Count it among the exports. No process reads a checkpoint from an earlier one.

`previous` and `fraction` are reflected fractions in two 64-cycle windows ending 256 cycles apart. A bright response exceeds 0.6 in both. A dim response falls below 0.2 in both. `incident` and `reflected` are energies for the last window. `error` is the largest absolute energy discrepancy of the reported transfer and observation, or of the observation alone for stage 0. A single-process transfer includes the old line. A receiving process begins its ledger at incoming light.

### Listen to all three outlets

```sh
room=$(mktemp -d)
"$s" ring 1,2,2 > "$room/ring.csv"
"$s" ring 2,2,2 > "$room/tied.csv"
cut -d, -f3-6 docs/undertone/orbit.csv > "$room/recorded.csv"
cmp "$room/ring.csv" "$room/recorded.csv"
```

The first command replays a closed ring without using the archive as input. Each port reports only light rejected at that junction. Read the same records in the [offline room](index.html). A tie remains a tie in the equal control on the recorded build. The smallest perturbations in [the controls](perturb.csv) make the question of numerical precision particularly important. `cmp` is deliberately strict.

## Reproduce the evidence

These 33 tables contain **31,775 data rows**. The release solver at [d51d6d0](https://github.com/mila411/aether-architecture/commit/d51d6d0e770898890b57bf1f7134785910685166) reproduced the full archive byte for byte with `rustc 1.89.0` for `aarch64-apple-darwin`, one build job and one simulation thread. No wall clock or random seed enters a reading. The standalone [checker](../../tools/check_undertone.rs) links neither solver. Use a temporary directory and preserve the archive.

```sh
fresh=$(mktemp -d)
cargo test --locked --offline -j 1 -p aether-refrain -p aether-undertone -- --test-threads=1
cargo build --release --offline --locked -j 1 -p aether-undertone --example survey
v=target/release/examples/survey
rustc --edition 2021 -D warnings tools/check_undertone.rs -o "$fresh/check"
rustc --edition 2021 -D warnings --test tools/check_undertone.rs -o "$fresh/test"
"$fresh/test" --test-threads=1
rustc --edition 2021 -D warnings tools/undertone_room.rs -o "$fresh/room"
"$fresh/room" --check
"$v" modes > "$fresh/modes.csv"
cmp docs/undertone/modes.csv "$fresh/modes.csv"
```

Each table is a separate deterministic command. `"$fresh/check" --names` lists the names. The full sweep takes longer than the examples. On a constrained machine run individual tables or use a suitable worker for the loop.

```sh
for name in $("$fresh/check" --names)
do
  "$v" "$name" > "$fresh/$name.csv" || exit 1
done
"$fresh/check" "$fresh"
```

The comparison checks labels, parameters, events, counts, blanks and order exactly. Absolute tolerance is 2 × 10⁻¹² plus a relative allowance of 2 × 10⁻¹⁰. The absolute term tightens to 3 × 10⁻¹⁵ for the weak returns, power limits and distances listed in the checker. Residuals are bounded separately at 2 × 10⁻¹⁰ absolute or 10⁻¹¹ for the long budget comparison's scaled error. A change to the compiler, trigonometric library or floating point evaluation can move a transition. Investigate a mismatch before replacing any record. The [room builder](../../tools/undertone_room.rs) reads the existing HTML as a template. Without `--check` it writes a candidate to stdout. The browser runs no physical solver.

## How to read the records

A contact is one update. Time in an exposure starts at zero. An `end` is the number of completed contacts. All fields use energy-normalized units. A blank denotes an unscored or undefined quantity. A peak index of zero on a record with zero amplitude marks the first equal maximum and supplies no evidence of light. The comparison of eight-bit inputs uses freshly prepared copies. The operational relay and the ring do not reset during a run.

### Control and local material

| Files | Rows | Observable |
| --- | ---: | --- |
| [fixed](fixed.csv) | 432 | Cosine component before and after pure heat exchange across 48, 96 and 192 bands. Motion stopped once. |
| [bands](bands.csv) · [local](local.csv) | 1,008 + 504 | Same optical test under the two laws. `peak` counts from the probe. `at_peak` and `at_gap` are signed. `weak` uses 1/64 instead of 1/8. `unprompted` is energy over a dark trial. `cosine` uses the requested lag on a separate signed challenge. |
| [tasks](tasks.csv) · [local tasks](local_tasks.csv) | 48 + 24 | The four Refrain exposures at generations 0 and 1. `missed` and `extra` count individual contacts over all words. `exact` counts complete matching records. `common_exact` uses the same alternative sensitivity on every specimen. |
| [ablate](ablate.csv) | 288 | Lab interventions, half and short chains, reversed order, disabled feedback, changes in coupling. `removed` includes motion or heat withdrawn by the laboratory. |
| [traces](traces.csv) · [modes](modes.csv) · [profiles](profiles.csv) | 4,608 + 9 + 138 | Near, middle and far velocities. Peak search on the first site after subtracting its mean and applying a Hann window. Keep local maxima above 0.002, starting at bin 2. `measured` is a Fourier bin centre. `estimate` is the replay estimate. `second_error` uses the original kick as a control. |
| [cross](cross.csv) | 16 | Deposit either measured pattern and probe with either one. `overlap` is the dot product of the two unit velocity vectors. `max_departure` compares projections over the next 128 contacts. |
| [distances](distances.csv) | 528 | Maximum difference per pair of records, then minimum or maximum over the 300 pairs. `unique` excludes the single-flash reference. `closest_a` and `closest_b` index a closest pair, with zero for the reference. |

The eye threshold is 8.03182696315822 × 10⁻⁵ at generation zero and 5.22945460734313 × 10⁻⁵ thereafter. The common eye uses 2.04634497559503 × 10⁻⁶. In the transfer ledger, `parent + source` pays for `escaped + cooled + flight + retired + motion + heat`. `delivered_y` stays internal. `worst_error` includes unreported intermediate generations. A blank score in the survey means the 256 words were not run at that generation.

### Choosing an apparatus

| Files | Rows | Observable |
| --- | ---: | --- |
| [return](return.csv) · [longer](longer.csv) | 216 + 3,456 | Integrated left and right energies and their difference divided by their sum. `return` gives the field sent back. `sign` zero omits the second flash. In the longer test, a dark window with zero total has no contrast. |
| [tuning](tuning.csv) · [candidates](candidates.csv) | 729 + 192 | Optical selection under a sinusoidal lamp, then extended records for three candidates. `peak` is a lamp amplitude in these tables. |
| [calibration](calibration.csv) · [optical](optical.csv) | 243 + 432 | A thermal calibration and a fresh optical challenge. `handoff` uses 12 sites upstream. `long_source` uses the original 96-site source. Both try the old single-flash handoff. |
| [controls](controls.csv) · [bridge](bridge.csv) | 144 + 56 | Interventions and thermal coupling between corresponding sites. `early` moves both flashes one contact later in the fixed exposure, leaving one fewer dark contact. `age_matched` puts the last flash at contact 24. `extended` ends at 262,144. `dark_then_light` and `light_then_dark` describe a second interval. In these rows `peak` lists the nominal active lamp, `incident` gives the actual measured window. |

### Two arms and a guide

| Files | Rows | Observable |
| --- | ---: | --- |
| [guide](guide.csv) | 360 | Gap, transmitted field fraction and delay. Connection ledger includes both lamps. `delivered` is internal. `flight` is removed at disconnection. The contrasts and two terminal energies concern the isolated child. |
| [partition](partition.csv) · [parallel](parallel.csv) · [serial](serial.csv) | 100 + 144 + 128 | One recipient at all gaps, eight connected simultaneously, or one at a time for 32 links. Stage zero is the original. `start` is the external lamp clock at separation. The two-arm reference at gap zero omits Y. |
| [budget](budget.csv) | 104 | A serial row is cumulative to its stage. Simultaneous rows share a single total. `relative_error` scales the largest checked interval discrepancy by one plus the supplied energy during connection. |
| [phase](phase.csv) · [drift](drift.csv) | 240 + 120 | Shift of the receiver lamp in contacts, or relative frequency error in parts per million from connection onwards. Integration windows use the original clock. |

### Single lines and closed paths

| Files | Rows | Observable |
| --- | ---: | --- |
| [single](single.csv) · [lineage](lineage.csv) | 360 + 112 | Independent sources and receivers. `initial` is the parent's late reflected fraction. `delivered` is the energy of the mixed beam entering the receiver during contact with the parent. |
| [ring](ring.csv) | 10,240 | 64 windows of 128 lamp cycles. Only `emerged` varies by port within a window. `stored` includes light in flight. Count the shared bath once per window. |
| [orbit](orbit.csv) · [turns](turns.csv) · [starts](starts.csv) | 4,096 + 413 + 1,037 | All eight-cycle readings for [1,2,2], changes under controls, then changes for [d,2,2]. Change tables include the first and last windows even if no change occurs. A blank leader means no unique margin. |
| [perturb](perturb.csv) | 1,250 | Give all three lines gap 1 or all gap 2. On one line change the first flash or the first lamp contact by the indicated fraction. `extra_in_window` corrects the common lamp input for the latter intervention. |

See the [survey source](../../research/aether-undertone/examples/survey/main.rs) for the scoring code and the [chronological record](RETURN.md) for exploratory selections. Comparisons between models also change their boundary laws and state dimensions. Claims about removing a single effect require the controls within each model.
