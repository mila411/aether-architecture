# Reunion and the second division

[Open the observatory](index.html) · [Research note](../notes/ETHER_FUSION.md) · [Constitutive law](../../research/aether-sea/src/continuity/inertia.rs) · [Laboratory](../../research/aether-sea/src/lab/fusion.rs)

Can an eye that forms where two others used to be read both pasts? Replay the measured trajectories by opening `index.html` locally. No network or service is required. On GitHub, an HTML link opens source. The hosted version is intended for Pages.

## Run two processes

Start at the **repository root**. The first executable writes three light measurements. The second knows the nine preparation codes and a finite calibration library. It receives no code, time, phase, material history, number of observers or partner reading. The two processes communicate only through the pipe.

```sh
cargo build --release --offline --locked -p aether-sea -j 1
s=target/release/sea
"$s" fusion measure +- fused
"$s" fusion measure +- fused | "$s" fusion read 5
"$s" fusion measure +- fused | "$s" fusion read 5 fold
"$s" fusion measure -+ fused | "$s" fusion read 5 fold
"$s" fusion measure +- return-a | "$s" fusion read 5 fold
"$s" fusion measure +- again | "$s" fusion read 5
```

Each character controls a different phase window. `+` pushes outward, then inward. `-` reverses those operations. `0` leaves that window off. Quote codes if your shell treats them specially. Keep `00`, `+0` and `-0` as **strings** when reading CSV. Numeric coercion silently merges distinct histories.

| Choice | Meaning |
| --- | --- |
| `old-a`, `old-b` | Separate apertures after the second pulse at 8.75 |
| `fused` | One aperture at 10.65 |
| `new-a`, `new-b` | First returned pair sampled at 11.5 |
| `return-a`, `return-b` | Returned pair at 12 |
| `again` | Second single aperture at 16 |
| `late-a`, `late-b` | Later pair at 18 |

`read` accepts a single header `early,crest,late` and one data row. Specify 0–7 decimal places, default 5. `fold` sorts the shoulders to remove handedness. The nearest calibrated triples vote only by unanimity, independently for each question. `order` uses the laboratory convention A then B. `content` ignores orientation. `same_side` and `other_side` refer to instantaneous phase order, with `na` during fusion. `unknown` means the matching rows disagree. `squared_bins` is the squared Euclidean distance after rounding. A nearest match outside this library can be wrong.

## Recompute without replacing the archive

```sh
set -eu
s=target/release/sea
out=$(mktemp -d)
mkdir "$out/fusion"
for table in course profiles scan check episodes grid traces effects cuts futures transport trials scores trigger control
do
    "$s" fusion "$table" > "$out/fusion/$table.csv"
done
# The final two cell sizes cost much more. Use a suitable CPU worker.
"$s" fusion control refine > "$out/fusion/refinement.csv"
"$s" fusion report "$out" > "$out/fusion/index.html"
printf 'Replay and CSVs in %s/fusion\n' "$out"
cargo test --release --offline --locked -j 1 -p aether-sea --test fusion --test fusion_cli
cargo test --release --offline --locked -j 1 -p aether-sea --test records fusion
```

For a single-table check, `"$s" fusion report docs` compiles the **archived** replay on standard output. The temporary copy above has working controls even without the linked notes. The first build and complete sweep use more resources than opening the replay. Keep runs serial. Compiler and elementary-function differences can affect faint extrema. Compare the controls and measured scales before interpreting a byte difference.

### Recheck the two independent readings

The following small replay takes the actual numbers from a 512-cell run. It submits each exposure alone to a separate copy of the original reader. Neither process receives a true side or code. The first row belongs to A, the second to B. At five decimals both identify `-` on their own side of the `+-` world.

```sh
s=target/release/sea
for side in a b
do
    awk -F, -v side="$side" '
      BEGIN { print "early,crest,late" }
      $2 == 512 && $3 == "+-" && $4 == "intact" && $5 == 12 && $13 == side {
        print $14 "," $15 "," $16
      }' docs/fusion/control.csv | "$s" fusion read 5
done
```

In both control files, `frames` counts all samples from the intervention through the current time, `singles` requires one bright interval with one maximum on the whole circle, and `pairs` requires two resolved apertures. The other samples include bridges. Counts repeat for the two apertures of one snapshot. Read them once per world. Both `stop` and `intact` use an instrument calibrated on the unmodified 48-mode trajectories. The [matched experiment](../notes/ETHER_FUSION.md#control) explains what is being changed.

## Records and units

All times are dimensionless. Intensities are relative to a mean of one. The plots use a rotating phase, with 129 samples from −π through +π including the repeated endpoint. An empty field means that a value is inapplicable or an event was absent inside the specified window.

| File | Rows | Question |
| --- | ---: | --- |
| [course](course.csv) | 2,005 | Five histories through 20 every 0.05. Count all gradient maxima, bright intervals and readable apertures separately. |
| [profiles](profiles.csv) | 575 | Inspect actual field values every 0.25 and every 0.05 around the first reunion. |
| [scan](scan.csv) | 48 | Change damping, response time, constitutive law, resolution and detection floor. Search after the first pair and the final stroke, through 20. |
| [check](check.csv) | 275 | Vary resolution, common rotation and phase. Record cumulative minima and largest retained tail. Beam samples are one integration step before each displacement. |
| [episodes](episodes.csv) | 84 | Count contiguous single-eye intervals through 64 after the first pair. Episode zero means none. `raw_one` counts frames with a single raw maximum. |
| [grid](grid.csv) | 2,529 | Independent flux solver for 128, 256 and 512 cells. `low` and `mass_error` are running extrema. |
| [control](control.csv) | 495 | Two branches from 8.75 at 48 and 64 modes and 128, 256 and 512 cells. Cumulative counts and optical classification under unchanged calibration. |
| [refinement](refinement.csv) | 198 | Repeat the branch experiment at 1,024 and 2,048 cells with the same nine inputs and classifier. |
| [traces](traces.csv) | 126 | Three-band calibration set for nine codes, eight times and one or two apertures. |
| [effects](effects.csv) | 42 | Conditional sign reversals in one window, interaction and swap. |
| [cuts](cuts.csv) | 630 | Replace parts of the state with the unlit control at 10.65, reflect the spectrum or keep its even part. `no_rate` substitutes the **unlit rate**. |
| [futures](futures.csv) | 4,320 | Hold the distribution fixed at 10.65. Substitute unlit strain and rate, stop or reverse the rate, or set strain to the instantaneous target with rate zero. Halve all continuation steps. |
| [transport](transport.csv) | 774 | Two ways to account for activity marked at 7.25 or 8.75. `share_*` and `ordered_*` are conditional on the receiving interval. `from_*` are fractions of the whole field. `dim` closes the budget. |
| [trials](trials.csv) | 2,268 | Calibration, finer run and matched families of perturbations. Variant index multiplies each perturbation. |
| [scores](scores.csv) | 1,008 | Correct, unknown and wrong per question at 3, 5 and 7 decimals, with or without a common orientation. |
| [trigger](trigger.csv) | 1,134 | First rising crossings and separate calibration at fixed brightness. The same exposure appears at three precisions. |

The [CLI tests](../../research/aether-sea/tests/fusion_cli.rs) check the process boundary and replay. [Field tests](../../research/aether-sea/tests/fusion.rs) integrate live controls. [Archive tests](../../research/aether-sea/tests/records/fusion.rs) independently inspect event order, masks, accounting, counters and the three possible continuations.
