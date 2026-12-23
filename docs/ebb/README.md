# Ebb · Four ticks, then silence

Construction 17 · [Observatory 25](index.html) · [Stage note](../notes/ETHER_EBB.md) · [Rust](../../research/aether-ebb/) · [Previous experiment](../landfall/README.md)

Give the aether one continuous motion. Give it neither a count of the lights nor a schedule of opportunities to meet. What could a clock made of that motion tell us about the next meeting?

1. [Take the standby’s seat](index.html#wait). The same four ticks precede two futures. [The field](FIELD.md) · [Who gets to know the time?](CLOCKS.md)
2. [Keep one window open](index.html#window). Hold the entire velocity distribution fixed. A tiny rearrangement decides between permanent local rest and a late shock. [Derivation](WINDOW.md)
3. [Reduce the assumption of a first event](index.html#first). Find a continuous field with no earliest shock. A working load can have a first payment all the same. [Four limits](SCALES.md)
4. [Turn pressure into work](index.html#mill). Read phase with a local load. Let the spring [lose what it was holding](index.html#contact) and try again with the gradients alone. [Mill](MILL.md) · [Late work](LOAD.md)
5. [Pay once and lose the optical record](index.html#press). Offer the same input again to two real processes. [Where the evidence went](STAMP.md) · [How rounding changed our answers](ACCURACY.md)

The common phase order, the entropy law, a laboratory parameter t, a power law for each load and a heat sink are supplied. This scalar experiment has no transverse polarization. Waves can consume one another. [Historical requirements and the liberties taken here](FIELD.md#a-debt-to-optics)

## Try it locally

From the repository root with stable Rust. The crate uses the standard library alone.

```sh
cargo build --release --offline --locked -j 1 -p aether-ebb --bin ebb
bin=target/release/ebb
"$bin" fork 0    | "$bin" standby 4
"$bin" fork 0.25 | "$bin" standby 4
"$bin" fork 0.25 | "$bin" standby never
"$bin" press 5.75 0.0625 10 0 1 3 2 1 0 -1 -2 -3 -1
"$bin" cascade after 0.03125
"$bin" rough 0.01
```

The first standby acts on tick four. The next one does too, then receives the original job. The patient one waits for the original. The press emits one `W`. The last two examples give a positive amount of analogue work and seven separate strokes respectively. These are event sequences. The simulation passes over quiet durations without waiting in wall time.

### Other launches

The [command line](../../research/aether-ebb/src/main.rs) accepts equally spaced velocity samples `U...` on a circle of the requested period. It closes the last segment. The [library](../../research/aether-ebb/src/field.rs) also accepts unequal widths and existing downward shocks.

| Command after `ebb` | Output |
| --- | --- |
| `listen PERIOD U...` | Default paid clock and job port, one `T` or `W` per line |
| `fork BIAS [SHARE TICK WORK pool\|spill]` | Two rises and two falls, `−3 < BIAS < 3`. Defaults are 0.5, 0.25, 0.75 and pooling. |
| `standby N` or `standby never` | One response per paid line on standard input |
| `pair GAP G` | Mill work for two triangular disturbances separated by a gap from zero to six |
| `wave SIGN AGE` | Mill at 3.25 with a second harmonic of sign ±1 aged in [0,½), 256 knots |
| `mill G PERIOD U...` | Work in excess of the local yield threshold |
| `gauge SPAN PERIOD U...` or `sense BIAS SPAN` | Analogue work with a threshold set by expansion, on a drawing or the two-clock launch |
| `press G PRICE PERIOD U...` | One `W` per stamp under continuous pressure |
| `cascade PROFILE G` | Work from all scales of `slow`, `together`, `before` or `after` |
| `rough PRICE` | Separate paid strokes from the bounded launch with no first productive shock |

An analogue command prints the extensive total only if positive. A device in the world cannot use this final sum as a signal. No command emits a silence marker. Check the exit status before treating the data as valid. An error can invalidate an already printed prefix. No client receives the end of the calculation as a tick.

## Reproduce all 35 tables

The [frozen source, data, checker and observatory](https://github.com/mila411/aether-architecture/tree/13e1c0235d1f04f39895661a004e6c591d5ef614) use rustc 1.89.0 on aarch64-apple-darwin. Build the binary alongside the example for the real pipe comparisons. Use a fresh directory. All launches are generated locally.

```sh
set -eu
fresh="$(mktemp -d)"
cargo fmt --all -- --check
cargo clippy -p aether-ebb --all-targets --offline --locked -j 1 -- -D warnings
cargo test --release --offline --locked -p aether-ebb -j 1 -- --test-threads=1
cargo build --release --offline --locked -j 1 -p aether-ebb --bin ebb --example ebb_measure
rustc --edition 2021 -D warnings tools/check_ebb.rs -o "$fresh/check"
rustc --edition 2021 -D warnings tools/ebb_room.rs -o "$fresh/room"
"$fresh/room" --check
measure=target/release/examples/ebb_measure
for name in \
    visits shapes controls ripple action budgets stillness \
    forks contact critical prefix price questions processes edge \
    scales tails fray exposure strokes separation spectrum smooth \
    memory phase corners stress order gauge slip span \
    window union stamps receipts
do
    "$measure" "$name" > "$fresh/$name.csv"
done
"$measure" inline > "$fresh/inline.txt"
"$measure" replay > "$fresh/replay.txt"
cmp "$fresh/inline.txt" "$fresh/processes.csv"
cmp "$fresh/replay.txt" "$fresh/receipts.csv"
"$fresh/check" "$fresh"
```

The [independent checker](../../tools/check_ebb.rs) by itself checks the archive. With a directory it also requires the same set of CSV files and exact byte agreement. The [room verifier](../../tools/ebb_room.rs) compares 16 inline projections with the reviewed archive. Its `--write` option deliberately refreshes the room. Math library or compiler differences can affect the binary64 output. Investigate any difference before replacing data, especially near a threshold. [Revisit a failed trial](ACCURACY.md#revisit-a-failed-trial)

## Data guide

The archive has **5,288 data rows**. Counts below exclude headers. A row can be a single measurement, a family of shapes or the combined result of thousands of payments. The [dispatcher](../../research/aether-ebb/examples/measure.rs) accepts each file stem.

| Tables and row counts | Interpretation |
| --- | --- |
| [visits](visits.csv) (7) · [shapes](shapes.csv) (44) · [controls](controls.csv) (192) · [ripple](ripple.csv) (6) | [Successive changes, full ternary census, descriptions of the same light and weak ripples](FIELD.md) |
| [action](action.csv) (143) · [budgets](budgets.csv) (143) | [Pointwise comparison and remaining energy bounds](ACCURACY.md) |
| [stillness](stillness.csv) (17) · [window](window.csv) (450) | [A direct probe of a late arrival, then an aperture at fixed launch energy](WINDOW.md) |
| [forks](forks.csv) (113) · [prefix](prefix.csv) (15) · [processes](processes.csv) (40) | [Signed biases, longer identical clocks and the real standby](CLOCKS.md) |
| [critical](critical.csv) (109) · [contact](contact.csv) (153) · [edge](edge.csv) (3) | [First reachable price, the deficit at merger and adjacent representable prices](ACCURACY.md) |
| [price](price.csv) (1,542) · [questions](questions.csv) (49) | [Cost of observation and interference with light used as a question](CLOCKS.md) |
| [scales](scales.csv) (208) · [tails](tails.csv) (76) · [fray](fray.csv) (84) | [Drawing depth, output from all scales and broken symmetry at a seam](SCALES.md) |
| [exposure](exposure.csv) (328) · [strokes](strokes.csv) (12) | [A bounded field with no first productive shock and a load with a first payment](SCALES.md) |
| [separation](separation.csv) (50) · [spectrum](spectrum.csv) (28) · [smooth](smooth.csv) (1) | [Distance between initial supports, harmonic resolution and a continuous solution](MILL.md) |
| [memory](memory.csv) (100) · [phase](phase.csv) (65) · [corners](corners.csv) (128) · [stress](stress.csv) (64) | [Earlier motion, relative phase, sampling precision and changing material](MILL.md) |
| [order](order.csv) (84) | [What survives cutting and rearranging the incident field](MILL.md) |
| [slip](slip.csv) (816) · [gauge](gauge.csv) (56) · [span](span.csv) (96) | [Working credit lost as heat, a material without storage and a false sign of reunion](LOAD.md) |
| [union](union.csv) (18) · [stamps](stamps.csv) (40) · [receipts](receipts.csv) (8) | [Two motions become one, local presses unload and a job is replayed](STAMP.md) |

`none` in a date column indicates an absent event in that experiment. `na` marks a comparison that does not apply. A lone `-` in a process record denotes the empty sequence. A stopped run in `processes` is labelled `cut`. In `forks` use the realised bias for interpretation. Exponent zero in `gauge` is the tie. The last four requested biases there round to the same launch. In `corners` zero bits means no extra rounding. `work` can be an integer job count in the clock experiments or a continuous transfer at the analogue loads. `released` in `stamps` is included in heat. `exact` in `union` compares the affine arrays, while the two probe columns restore a common phase cut. All dates are external diagnostics.

## Design record

[First question](PROTOCOL.md) · [A false end of time](FORK.md) · [Yield](YIELD.md) · [No first entry](ACCUMULATION.md) · [Forget the order](ORDER.md) · [Remove the ratchet](DILATION.md) · [A stronger listener](EMPTY.md) · [Price the last stroke](PRESS.md)

The record distinguishes predictions, selected examples, mathematical limits and finite machine runs. A laboratory that reads the whole launch can answer questions the holder of four ticks cannot.
