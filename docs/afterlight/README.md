# Afterlight

[Open the offline room](index.html) · [Read the research note and equations](../notes/ETHER_AFTERLIGHT.md) · [Previous experiment](../backaction/README.md) · [Paper](../paper/index.html#afterlight) · [Next experiment · Recall](../recall/README.md)

[Erase phase](index.html#phase) while holding every emitting site's energy fixed. In [the original sea](index.html#shared) try changing the source and aperture in either order. Look for [a shutter that reopens](index.html#gate), [a false history](index.html#age) and [the fate of one absorption](index.html#ledger). The room replays six embedded tables offline. It does no numerical integration.

## Make a record and read it in another process

Run from the repository root. The research workspace uses safe Rust with the standard library. We recorded the tables with Rust 1.89.0 on Apple silicon. The trials are deterministic and use no random seed. The ordinary run uses 240 phase cells and 240 steps per dimensionless unit. The [note](../notes/ETHER_AFTERLIGHT.md) specifies the other resolutions and material constants.

```sh
cargo build --offline --locked --release -j 1 -p aether-sea
s=target/release/sea
"$s" afterlight measure +- direct phase | "$s" afterlight read phase 8
"$s" afterlight measure +- direct level | "$s" afterlight read level 8
"$s" afterlight measure 0+ direct alias | "$s" afterlight read free 5
"$s" afterlight measure 0+ direct alias | "$s" afterlight read hold 5
"$s" afterlight measure 0+ direct alias | "$s" afterlight read hold 7
```

The first pair uses the common energy map with and without the original mechanical angles. The next three send the same delayed signal to different readers. The expected rows in order, after the header `code,incident,matches,status`, are

```text
+-,direct,1,unique
??,?,18,tie
++,direct,1,unique
??,?,4,tie
0+,direct,1,unique
```

The only information in the pipe is the header `b1,b2,b3,b4,b5,b6,b7,b8` and one line of eight deposits. Each is an absolute fraction of the original unit of light. The source label and whether the streams were reversed appear only at the sending end. The receiver is given a calibration family, a precision and a decision rule. It never receives the actual age or a copy of the old field.

```sh
"$s" afterlight measure +- direct | "$s" afterlight read
"$s" afterlight measure 00 direct host_0+ | "$s" afterlight read settled 7 guard
"$s" afterlight measure +- direct off | "$s" afterlight read
"$s" afterlight late +- lit on
"$s" afterlight late +- lit off
"$s" afterlight late +- dark on
"$s" afterlight late +- dark off
```

The second reader here assigns `+0` to an unwritten source. The third reports `missing`. The four late counters open in the original medium. Compare the totals to the laboratory attribution in [shared.csv](shared.csv). Only a laboratory can separate contributions in that table.

## Arguments

* `measure LR direct|reverse [CASE]` takes two signs in `0`, `+`, `-` and a choice of incoming stream order. Quote a code or keep it as text when importing. Plus and minus are strokes, each followed by a compensating stroke. `00` leaves both sides untouched.
* `settled` (the default) gives the receiver its own unwritten environment after half a unit of darkness. `erase` aligns the stored phases at their original energies. `off` sends the entire intake to heat. `phase` and `level` use the common map, preserving and resetting the angles respectively. `host_LR` gives the second world its own two-sign history.
* `eye`, `strain`, `rays` and `awake` test the receiver's activity, then add its own strain, its own travelling force signals or both, without a settling time. `free` uses a fixed detector on a cold background. `reset`, `quench`, `locked`, `half`, `eighth`, `alias` and `loss` are fixed-detector controls. The three fractional holds are 1/2, 1/8 and 9/32. `loss` waits four units with amplitude decay 1/8 and keeps that loss during radiation. `warm` and `warm_eye` retain the original active environment with its light removed, using a fixed and an activity gate respectively.
* `late LR lit|dark on|erase|off` preserves the original medium during the half-turn. `lit` keeps uncollected light. `dark` sends it to a sink. The last argument controls the witness independently. These experiments use ordinary stream order.
* `read [LIB [DIGITS [RULE]]]` defaults to `settled 7 exact`. Libraries are `free`, `eye`, `settled`, `phase`, `level` and `hold`. The last includes 17 possible delays with no age field. Digits run from 0 to 14. `exact` reports agreement of all matching records, including partial agreement on sign or direction. `guard` and `shape` try only the signs. `shape` divides by the unrounded total before rounding. See [the decision rule](TRANSFER.md). A zero tape is `missing`, a rejected one is `outside`. A malformed record is an error.

## What was decided when

Each design is preserved at its point in the [branch history](https://github.com/mila411/aether-architecture/commits/main/docs/afterlight/). Only the first precedes the initial observations. Each later design names the evidence that motivated it.

1. [Motion and the isolated eye](PROTOCOL.md) · [64f19ab](https://github.com/mila411/aether-architecture/commit/64f19ab881591403c51d70fb61a846a92998d574)
2. [Independent receiving histories and delays](FOLLOWUP.md) · [5b9f371](https://github.com/mila411/aether-architecture/commit/5b9f37156492c8a7a6190f4c51631a07fa963e3b)
3. [Transfer and shutter lifetime](TRANSFER.md) · [df75bbf](https://github.com/mila411/aether-architecture/commit/df75bbfed6c3e8d047371221eaa9bc5c1a4b0b21)
4. [Equal local energy](ENVELOPE.md) · [4c4f677](https://github.com/mila411/aether-architecture/commit/4c4f6770cb7b0456809cb0f6fb824eecd21e93c6)
5. [A late counter in the original field](SHARED.md) · [cc64c3b](https://github.com/mila411/aether-architecture/commit/cc64c3bd0466027488f572774a8eec02c1586d33)
6. [Exchange the two shutter schedules](GATES.md) · [d448018](https://github.com/mila411/aether-architecture/commit/d448018a3e92dd2e134b8c542773d0a0b63dba0d)

## Inventory

The 13 CSVs contain **14,065 rows excluding headers**. These include successive times, summaries, copied calibration cases and several decisions about the same receipt. They are not independent observations.

| File | Rows | Unit |
| --- | ---: | --- |
| [course](course.csv) | 2,592 | One sample every 0.05 for 16 settings and two directions of `+-`. Time zero is release. |
| [trials](trials.csv) | 306 | Fixed, cold, shared-background, timing, writer and grid controls. |
| [waits](waits.csv) | 468 | 17 free holds and nine loss experiments for each of 18 inputs. |
| [hosts](hosts.csv) | 738 | Eight environments on four grids, plus all nine-by-nine crossings in both directions on the primary grid. |
| [tails](tails.csv) | 16 | Direct and reversed `+-` through 20 units. `peak` is the largest final mode energy, `tail` is absorption after bin eight. |
| [transfer](transfer.csv) | 146 | Eight altered preparations and two outsider records. The two gain challenges are applied by the scorer. |
| [power](power.csv) | 168 | Seven retained energy fractions across 18 nominal and six additional cases. |
| [shutters](shutters.csv) | 6,727 | All 961 time samples per fraction for `+-` direct on the primary mesh. |
| [envelope](envelope.csv) | 288 | Two instruments, four meshes, nine histories, both incidences and both phase controls after equalization. |
| [calibration](calibration.csv) | 396 | Five libraries of 18 reference tapes and one of 306. |
| [scores](scores.csv) | 1,860 | Reader answers, abstentions and incorrect labels. The final scoring step alone uses ground truth. |
| [shared](shared.csv) | 216 | Lit and dark histories in one sea. `b1…b8` are ordinary receipts. `r1…r8` are the passive audit of the returned part only. |
| [gates](gates.csv) | 144 | Live and exchanged shutters. `source` controls radiation, `gate` gives the schedule's origin. `exposure` sums the spatial mean of the withdrawal fractions over the run. |

A blank `first`, `new_first`, `detectable` or `last_open` means the event never occurred. `gap` is a lower bound in solver steps. `detectable` uses cumulative charge at least 1e−12. `limited` counts clipped drift updates across sites. `err_budget` includes optical and activity residuals. `err_spring` audits the separate driven strain equation. A receipt of zero and a shutter that never opened are different events.

## Rebuild in a fresh directory

The single-record commands above are enough for a small check. For a complete rerun use a suitable CPU worker with the research workspace and the archived evidence. Begin in the repository root. Use a new output directory to avoid replacing calibration data.

```sh
set -eu
cargo build --release -p aether-sea --offline --locked -j 1
s=target/release/sea
out=$(mktemp -d)
mkdir "$out/afterlight"
for table in course trials waits hosts tails transfer power shutters envelope shared gates
do
  "$s" afterlight "$table" > "$out/afterlight/$table.csv"
done
"$s" afterlight calibrate "$out" > "$out/afterlight/calibration.csv"
"$s" afterlight scores "$out" > "$out/afterlight/scores.csv"
"$s" afterlight report "$out" > "$out/afterlight/index.html"
rustc --edition 2021 -D warnings tools/check_afterlight.rs -o "$out/check"
"$out/check" "$out/afterlight"
cmp docs/afterlight/scores.csv "$out/afterlight/scores.csv"
"$s" afterlight report docs | cmp - docs/afterlight/index.html
```

`calibrate` extracts the nominal tapes from the new trials, hosts, waits and envelope files. `scores` always uses the library embedded from the checked-in calibration **at compile time**. It reads test records from the selected directory. Generating new calibration files cannot silently train the reader on them. `report` embeds the selected directory's envelope, shutters, calibration, direct course, shared and gates tables. The last command tests the HTML generator against the original inputs. Open the new standalone room at `"$out/afterlight/index.html"` for the recomputed records.

The [small comparator](../../tools/check_afterlight.rs) expects plain numeric CSVs in the published order. It checks row counts, discrete fields, opening and charge presence, bins at five, seven and eight places, and a maximum absolute error of 1e−10 for measured numbers. A changed decision or event fails even within that tolerance. Use `cmp` on all tables as an additional check when repeating with the same toolchain and platform. A difference in printed digits alone can change the HTML of a fresh run.

An independent x86-64 Linux build of [the recorded solver](https://github.com/mila411/aether-architecture/commit/2cd74241e99bb94a463a1b7ebff7aecfe4267089) with Rust 1.89.0 regenerated all 14,065 rows. The largest absolute difference from the Apple silicon archive was 3.22e−15 in `gates.csv`. The run checked event counts, input labels, absent arrivals and answers separately. All 1,860 score rows and the HTML rebuilt from the original tables matched byte for byte. The other twelve tables differed in their least significant digits. A separate Linux process check confirmed all 54 nominal reads (the three families `settled`, `phase` and `level`), three interpretations of one delayed tape and all 54 late-counter records on the primary grid. The comparator above was added after this check to make future comparisons easier.

```sh
cargo test --offline --locked -p aether-sea -j 1 --test afterlight --test afterlight_cli -- --test-threads=1
cargo test --offline --locked -p aether-sea -j 1 --test records --bin sea -- afterlight --test-threads=1
rustc --edition 2021 -D warnings --test tools/check_afterlight.rs -o "$out/check_tests"
"$out/check_tests" --test-threads=1
rustc --edition 2021 -D warnings tools/plates.rs -o "$out/plates"
"$out/plates"
```

[Mode tests](../../research/aether-sea/tests/afterlight.rs) include a continuous solution, a symmetry and an independent partition of a known payment. [Process tests](../../research/aether-sea/tests/afterlight_cli.rs) exercise the live source and the input boundary. [Archive tests](../../research/aether-sea/tests/records/afterlight.rs) compare the frozen runs across resolutions and with the earlier experiment.
