# Fathom · A ruler between appearances

**Construction 12** · [Open Observatory 20](index.html) · [Read the experiment](../notes/ETHER_FATHOM.md) · [Local motion](FIELD.md) · [Reading a distance](READING.md) · [Process boundary](PROCESS.md)

A twist in the medium enters a neighbouring well. The two walls bounding that island can disappear from the entire line, leaving enough organized motion to form an island of the other sign farther along. Two stations can recover a range of distances after several such gaps. A different experiment finds the same worker requests after one excitation and after two.

## Run a line

From the repository root use stable Rust. The binary and library use the standard library. Only the experiment bench links [Spindrift](../../research/aether-spindrift/src/lib.rs) to replay the earlier source and collision controls.

```sh
cargo build --release --locked --offline -p aether-fathom -j 1 --bin fathom --example trials --example energy
target/release/fathom demo
target/release/fathom launch 3 -1 4
target/release/fathom launch 3 0 4
cargo test --locked --offline -p aether-fathom -j 1 -- --test-threads=1
```

`launch RATE TILT RADIUS` prepares the compact field in the [mechanical note](FIELD.md#a-stationary-check-and-a-moving-preparation). Each command runs to time 80 with h = 0.1 and τ = 0.025. The default is 3, 1, 4. Use a rate of magnitude at most 6, tilt of magnitude at most 2 and radius between 1 and 5. Each row gives the first sample of an episode, the first subsequent empty sample, the time, place and signed twist at its deepest observed point, the widest island on that sample and the maximum simultaneous count. `open` means recording ended before the next empty sample.

## Send only the marks

```sh
s=target/release/fathom
"$s" record 160 242 | "$s" read
printf '%s\n' 'n73 p66 p40 p80 n97 n81 p89 p60 p56 p47' | "$s" read 1
"$s" record 160 184 1 | "$s" read
"$s" record 160 161 1 | "$s" read
```

Give positions in tenths from 160 through 320, distinct and at most 120 tenths apart. The optional third argument is the fraction of local kinetic energy taken at the first named tap on first entry. A value of 1 drains that rate. `record` evolves five fields. `read` accepts a single line of five pairs. Optionally use only the first 1 or 3 pairs. No time or distance is sent. The first result is [8.003958, 8.335753]. The second uses one line and prints seven intervals. The third reports [2.436624, 2.553479], excluding the actual 2.4. The last reports `inconsistent`. Replace any required mark by `_` to see `pending`. Only the [declared grid](RULER.md) has the archived coverage claim.

## Reproduce all 29 tables

[First 28 tables](https://github.com/mila411/aether-architecture/tree/09d8c77ffddf7769c1c7c6a7a8a63a829cf3611c/research/aether-fathom) · [Moving windows](https://github.com/mila411/aether-architecture/blob/86d9d7c8b90e6d2aaf9ce334e2291c8e41955117/research/aether-fathom/examples/energy.rs) · [First protocol](PROTOCOL.md) · [Bench](../../research/aether-fathom/examples/trials.rs) · [Independent checker](../../tools/check_fathom.rs) · [Browser projection](../../tools/fathom_room.rs)

Build as above. The archive has 77,656 data rows recorded with rustc 1.89.0 on aarch64-apple-darwin. No randomness, network, GPU or other service is used. Run just one named table to inspect a short trial. Replaying every survey takes longer. Use a suitable worker for the complete set and a fresh output directory.

```sh
set -eu
out="$(mktemp -d)"
for name in grid episodes blanks profiles standing turns sources kicks twins taper \
    calibration fit far blind choices price changes resolution legacy scale aliases \
    crossings breaks depth shallow rivals levels
do
    target/release/examples/trials "$name" > "$out/$name.csv"
done
target/release/examples/energy > "$out/energy.csv"
target/release/fathom processes > "$out/processes.csv"
target/release/fathom inline > "$out/local"
cmp "$out/processes.csv" "$out/local"
rustc --edition 2021 -O -D warnings tools/check_fathom.rs -o "$out/check"
"$out/check" "$out"
rustc --edition 2021 -D warnings tools/fathom_room.rs -o "$out/room"
"$out/room" --check
```

The checker compares headers, order, every field and file bytes, then applies independent tests to the regenerated data. It reconstructs the deep trajectory with a position-only recurrence, checks its projected profiles and gap fluxes, tests the fit normal equations, joins the first marks to the blank audit, independently recovers the blind and paid intervals, and replays the weakest moving window from rest. `"$out/check" --relations "$out"` runs the selected relation checks without claiming byte reproduction. Different math libraries can change the last digits and some marginal decisions. Preserve a mismatch for review.

The room reads its own embedded measurements. The field panel uses every fourth rotor and every tenth step, and reports the full-line episode status. The ruler evaluates the live choice of marks and verifies all 1,080 five-line answers against Rust on opening. To inspect a refreshed projection, run `"$out/room" > "$out/index.html"`. Keep the HTML template intact during generation.

## How to read the record

Spatial positions, energy, rate and time use the units of the [line](FIELD.md). The sampling interval is h/4 unless a separate `dt` is given. A step is an integer, starting at zero. A missing event time or interval endpoint is −1. A missing conditional value, such as a peak position without a peak, is zero. Empty components and missing readings have different codes. The first two groups below use physical positions. The station tables use indices in tenths.

| Motion | Scope |
| --- | --- |
| [grid](grid.csv) | 90 compact disturbances. `closed` excludes unfinished episodes. `single` requires one island and a peak below 3π. `forward` and `reverse` count strict steps between successive completed peaks. `deep` requires at least 3π/2. |
| [episodes](episodes.csv) | Initial and final energies, heat, maximum absolute balance error, and episode steps. `end` is exclusive. `crown` is the step of greatest absolute excursion. A no-event case has a single row with event zero. |
| [profiles](profiles.csv) | Deep field slice from index −40 through 280 every two indices, step 0 through 3,200 every ten. Local energy includes shared bonds. Eight decimal places. |
| [blanks](blanks.csv) | Every sampled blank between successive appearances on three lines. `begin` and `end` inclusive. `quiet` minimizes the largest absolute twist. Side totals use the bond at `cut`. `min_fraction` and `max_fraction` use the best radius-three window at each instant. |
| [turns](turns.csv) | Intervention at step 1,158 on the deep line. `sub` divides only the later time step. `local_error` is the largest site energy change at intervention. `first_t` is the relative time of the first subsequent peak. `end_x` is the last observed peak position. `undo_error` compares to the starting field with reversed rates. |
| [standing](standing.csv) | Two continuum controls, four pitches and 80 sample times each. Maximum absolute twist and rate errors over the line. |
| [sources](sources.csv) | Two compact uniform sets of 60 payments. `late` delays the right set. `other` includes the optical and mechanical energy outside the new guide. The strongest early excursion is retained even when the contact count is zero. |
| [kicks](kicks.csv) · [twins](twins.csv) | Two added rate profiles. 288 preparations at h = 0.2, then three choices and controls at three resolutions. `track` joins completed episodes with a vertical bar. Each stores start, exclusive end, crown and signed site index, the first three in steps after the second drive. |
| [taper](taper.csv) | Smooth gains on optical work. `left` and `right` count payments in the first and second flash. `early` is the largest twist magnitude before the second injection. `advance` counts strict rightward advances of completed peaks. |
| [legacy](legacy.csv) | Half-distance from the first lamp positions to the midpoint. Old flight uses eight quarter hops per step, amplitude 4, one dose per source. `old_landing` is in old steps. New times use the rotor line, with two deposits of 7 per source, offset 2 inward and delay 1.5. Face zero omits the right source. |
| [processes](processes.csv) | [Real Rust workers](PROCESS.md). Times are steps including any previous source. Read requests, replies, extracted work and discarded field separately. |

| Local reading | Scope |
| --- | --- |
| [calibration](calibration.csv) · [fit](fit.csv) | 18 near lines. Raw first rates and gradients, second sign and step if present. `changes` counts first-sign changes in space. Linear and quadratic terms use unrounded angles. |
| [far](far.csv) | 161 distant taps on each selected lane. `difference` is the raw half-difference across neighbours. `bin` is the nearest integer to 64 times the angle. `count` includes entries after the first two. |
| [breaks](breaks.csv) · [crossings](crossings.csv) | Every whole-guide blank after first formation through the last needed tap. The acceleration bound and the tighter fallback margin are separate. `certified` counts complete positive-margin blanks. The first marks agree with `far`. |
| [energy](energy.csv) | [Moving windows](READING.md#could-the-vibration-itself-have-travelled) on the very same first entries. The minima use radii 3 and 1. `weakest_step` refers to the larger window. `empty_steps` counts samples, with `min_empty` set to −1 if there are none. `fixed_bound` uses only the two endpoint samples. |
| [blind](blind.csv) | A in tenths, actual separation in tenths. Bounds, width and absolute midpoint error in length units. `components` is −1 if pending and zero if inconsistent. Multiple intervals would be separated by a vertical bar. |
| [choices](choices.csv) | Variants on the same pairs. `full` covers the entire domain. `many_ok` is a subset of `many`. Mean width and error use all nontrivial single intervals, including wrong ones. `first_a` and `first_d` identify the first case without a correct single interval, or zero if none. |
| [price](price.csv) | 120 separations after each of four loads at A = 16. `work` sums the five local debits and `drift` takes the largest absolute energy residual. `marks_a` and `marks_b` contain five letters with signed bins. |
| [changes](changes.csv) · [resolution](resolution.csv) | Matched 200-pair comparisons on shorter lines. Use [the experimental settings](READING.md#checks-against-the-field) for input, friction and receiver gain. |
| [scale](scale.csv) | Lengths and energy doubled. Error columns compare every pair of corresponding sites up through the given step. `a_events` and `b_events` count the two taps on the native line. |
| [aliases](aliases.csv) | Necessary intervals for a difference between two signed solutions, clipped at 128, as each line is added. `component` starts at zero. |
| [depth](depth.csv) | Five thresholds on every original far tap. `peak` is the maximum absolute twist at that tap through time 210. |
| [shallow](shallow.csv) · [levels](levels.csv) · [rivals](rivals.csv) | Half and full drive with alternate thresholds in multiples of π. `power` is total supplied mechanical energy per line. `peak` covers the entire guide from the second deposit, `local_peak` only the tap. `old` reuses the original coefficients. `refit` uses available near marks at that level, keeping the same lanes and tolerance. |
