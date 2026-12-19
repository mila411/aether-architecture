# Recall

[Open the observatory](index.html) · [Read the equations and results](../notes/ETHER_RECALL.md) · [Afterlight](../afterlight/README.md) · [Synthesis](../paper/index.html#recall)

Start with [the unscheduled chain](index.html#chain). Change the path length, then the receiving frequency. [Two old impacts](index.html#dark) can produce a first flash in darkness. [A weak train](index.html#cue) can draw energy from an earlier impact. Try a [clock that runs out](index.html#clock), a [clock that starts on faint leakage](index.html#leak) and a [convincing wrong answer](index.html#read). The HTML replays ten embedded tables, including the first four time units of six mechanical traces. It uses no network or live simulation. The complete traces and an additional receiver timeline are linked below.

## Reproduce one exchange

Start at the repository root with Rust 1.89.0 or a compatible stable toolchain. The research workspace uses the standard library and forbids unsafe code. All runs are deterministic. The archive was recorded on Apple silicon. The [solver](https://github.com/mila411/aether-architecture/commit/3dd60eab09a9ad4e0b11892ede01fa3b7a652f58) uses dimensionless quantities. The [study](../notes/ETHER_RECALL.md) gives the precise initial conditions, law and control interventions.

```sh
cargo build --offline --locked --release -p aether-sea -j 1
s=target/release/sea
"$s" recall measure dark
"$s" recall measure opposite | "$s" recall read
"$s" recall past +- -+ | "$s" recall read 8
"$s" recall past +- -+ | "$s" recall read 6
"$s" recall past +- -+ shift | "$s" recall read 8
"$s" recall past +- -+ clock | "$s" recall read 8
"$s" recall past +- -+ clock | "$s" recall read 8 near
```

The first command after the build shows eight deposits. Each pipe carries only a CSV header `b1,b2,b3,b4,b5,b6,b7,b8` and at most one complete row. A completed observation can round to eight zeroes. A header without a row means that no reading was available. The [reader](../../research/aether-sea/src/lab/backaction/afterlight/recall/reader.rs) receives neither the source nor the start time. It reports `old,next,matches,status`.

| Input | Output after the header |
| --- | --- |
| Opposite-phase modulation | `?,?,0,missing` |
| Ordered pair at eight places | `+-,-+,1,unique` |
| Same pair at six places | `?,?,34,tie` |
| Extra 180 steps of initial darkness | `+-,-+,1,unique` |
| A clock running 1% faster | `?,?,0,outside` |
| Same fast clock, forced nearest answer | `-0,+-,1,unique` |

`measure` takes `cue`, `opposite`, `steady`, `alone`, `weak`, `detuned`, `dark`, `one`, `equal`, `separate`, `early`, `damped` or `empty`. It uses balanced packets. `past` instead takes an earlier stroke code followed by another code or `cue`. Choose each code from `00 +0 -0 0+ 0- ++ +- -+ --`. Its optional last argument is a [preparation](../../research/aether-sea/src/lab/backaction/afterlight/recall/histories.rs) from `base shift delay settled clock mesh erase phase`. In the recorded challenge `phase` applies only to trains. `read` rounds eight absolute amounts to the requested number of decimal places, eight by default. The optional rule `near` minimizes the sum of absolute integer differences. The default `exact` requires a zero difference. Both retain ties.

## Inventory

The 11 CSVs contain **18,739 data rows**. These include consecutive samples, repeated preparations, copied calibration entries and decisions on the same traces. They do not represent 18,739 independent trials.

| File | Rows | Contents |
| --- | ---: | --- |
| [source](source.csv) | 394 | Standalone contact, power, heat, phase, frequency, gap, loss, yield and resolution tests |
| [course](course.csv) | 14,400 | Six mechanical trajectories, every step through time ten |
| [world](world.csv) | 97 | Full propagation, local clocks, failed starts and four grids |
| [timeline](timeline.csv) | 2,410 | Every fourth receiver step plus first emission, payment, wake and finish when present |
| [spectra](spectra.csv) | 150 | Incident Fourier content, free projection, yield smoothing and radiation |
| [twins](twins.csv) | 16 | Opposite inputs with matched and mismatched age |
| [histories](histories.csv) | 639 | Seven sets of 90 histories and nine shifted trains |
| [library](library.csv) | 90 | Base records used by the two readers |
| [scores](scores.csv) | 120 | Exact and nearest answers at four precisions by family and intervention |
| [chain](chain.csv) | 198 | 104 primary settings, 78 refinements and 16 controls with a live upstream body |
| [leak](leak.csv) | 225 | Common projection and pilot onsets with the yielding port rounded by five widths |

**Time.** Steps begin at one. In `source` the step of the last nonempty incident packet is `tail`. In `world` and `leak`, `source` marks first radiation. `front` is the first strictly positive withdrawal, `wake` the first local activation, `finish` the eighth closed bin. `bins` counts sealed bins. Blank events never occurred within the run. Only a `full` eye releases `b1` through `b8`. The laboratory's `stored` can include an unfinished bin. `waiting`, `recording` and `spent` are different censored states. In `leak` the bound `earliest` counts the emitting step as the first possible hop. The label `unresolved` leaves the role of leakage open.

**Energy.** One source unit is 0.05 whole-sea units. `source`, `course` and `spectra` use local units. `world` and `timeline` use whole-sea energy, except for the separate local `err_source`. In `chain` the columns from `c_bound` through `excess` are local, `travelling` is light still on the inter-body path, and `flying` is light in the sea. `emitted` in `histories`, `twins` and `leak` is local. B's withdrawals and tape always use whole-sea units. A difference between returned energy and later input is a lower bound on the old contribution when positive. The audit separates heat at capture, intrinsic loss and light retained by the pilot. Work on driven strain has its own balance.

## Rebuild all records

The full sweep needs a CPU worker. Use a fresh directory to preserve the original evidence. The [design](PROTOCOL.md), [follow-up](FOLLOWUP.md), [chain](CHAIN.md) and [leakage test](LEAK.md) document the order of the investigations.

```sh
set -eu
cargo build --release --offline --locked -p aether-sea -j 1
s=target/release/sea
out=$(mktemp -d)
mkdir "$out/recall"
for table in source course world timeline spectra twins histories chain leak
do
  "$s" recall "$table" > "$out/recall/$table.csv"
done
"$s" recall calibrate "$out/recall/histories.csv" > "$out/recall/library.csv"
"$s" recall scores "$out/recall" > "$out/recall/scores.csv"
"$s" recall report "$out" > "$out/recall/index.html"
rustc --edition 2021 -D warnings tools/check_recall.rs -o "$out/check"
"$out/check" "$out/recall"
cmp docs/recall/scores.csv "$out/recall/scores.csv"
"$s" recall report docs | cmp - docs/recall/index.html
```

`calibrate` selects the 90 base cases in its input file. `scores` loads **both** the library and challenges from the chosen directory. The independent `read` command always uses the library embedded at compile time. Rebuilding a new library on disk does not retrain that process. The [comparator](../../tools/check_recall.rs) checks schemas and row counts, rejects missing or changed events and decisions, and checks measured values to 1e−10 absolute. It also checks light presence and rounded bins at 6, 8, 10 and 12 places. A replay built from new floating-point values can differ in bytes. The final command checks the generator using the archived values.

```sh
cargo test --offline --locked -p aether-sea -j 1 --test recall --test recall_cli -- --test-threads=1
cargo test --offline --locked -p aether-sea -j 1 --test records --bin sea -- recall --test-threads=1
rustc --edition 2021 -D warnings --test tools/check_recall.rs -o "$out/check_tests"
"$out/check_tests" --test-threads=1
rustc --edition 2021 -D warnings tools/plates.rs -o "$out/plates"
"$out/plates"
```

[Local tests](../../research/aether-sea/tests/recall.rs) compare free analytic motion to the first release and check the path, receiver and ledger. [Process tests](../../research/aether-sea/tests/recall_cli.rs) exercise the restricted input and archive generation. [Record tests](../../research/aether-sea/tests/records/recall.rs) rederive the main comparisons. The [figure](chain.svg) is generated from `chain.csv` by the same program that checks the other paper exhibits.

## Independent replay

An x86-64 Linux worker using Rust 1.89.0 first ran the workspace at [6bbe02e](https://github.com/mila411/aether-architecture/commit/6bbe02ecf089222d381e4ec86efb60d454a1ec29). All 640 ordinary tests and 30 documentation tests passed. The one ignored screen refinement also passed when run separately. That worker regenerated the first ten tables. After adding the weak-light test, a clean Linux build at [3dd60ea](https://github.com/mila411/aether-architecture/commit/3dd60eab09a9ad4e0b11892ede01fa3b7a652f58) repeated **all eleven tables** and the affected tests. Fourteen live and process tests, 105 record and binary tests and the standalone comparator test passed on the second run.

The comparator accepted 18,739 rows. The largest absolute numerical difference from the Apple silicon archive was 9.998e−14 in `course.csv`. All discrete events, missing values and quantized deposits agreed. `scores.csv` matched byte for byte. The other ten tables differ in printed floating-point digits. Rebuilding the room with the published inputs gave the same HTML bytes. The five independent process reads tested the calibrated, coarse, fast-clock, forced-nearest and missing outcomes in the table above.
