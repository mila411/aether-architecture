# Reproducing Skein

[Stage record](../notes/ETHER_SKEIN.md) · [Plan](PROTOCOL.md) · [Columns](TABLES.md) · [Local chamber](../../research/aether-skein/)

## Two ways to check one chamber

Use the repository root and a POSIX shell with Rust and Cargo available. The first two tools use the standard library alone and import no simulation crate. Neither makes a network request. Use a fresh directory for each generation. All commands below are offline.

~~~sh
set -eu
d="$(mktemp -d)"
rustc --edition=2021 -O tools/check_skein.rs -o "$d/check"
rustc --edition=2021 -O tools/skein_room.rs -o "$d/room"
"$d/check"
"$d/room"
cargo test --release --offline --locked -j 1 -p aether-skein -p aether-temper --all-targets -- --test-threads=1
cargo run --release --offline --locked -j 1 -p aether-skein -- press
cargo run --release --offline --locked -j 1 -p aether-skein -- sight 4
~~~

The [reader](../../tools/check_skein.rs) checks **120,949 records in 21 tables**. Counts, order and FNV-1a fingerprints detect changes to local data. They do not authenticate a source. The numerical tests go further.

* The [independent replay](../../tools/skein/replay.rs) starts with the initial displacements, velocities, heat and the two archived incident fields. It solves momentum by bracketing the new velocity, conducts heat by solving simultaneous balances and advances a second copy of the road out of place. It charges each local rearrangement by the difference of two elastic energies. No recorded velocity or desired trajectory is fed into the calculation. It checks every step of two releases and four probes, 21,024 spatial groups and the five motions for each of 1,152 observer records. It checks the printed mechanical readings to an absolute tolerance of 10⁻¹⁰ and the eight-decimal spatial averages to 5.1 × 10⁻⁹.
* [Budget checks](../../tools/skein/budget.rs) reconstruct the signed charge from terminal sections and positions, verify receipts of heat and the displacement bound, and check the work needed to breach the retention interval from a reported checkpoint. They also check the loss of agreement under refinement and the observed visibility of the two causal interventions.
* [Readout checks](../../tools/skein/reading.rs) test impulse work, heat-only preparations, flat profiles, the cooperative threshold, earlier and later probes, donor budgets, dry sliding and negative outcomes.
* [Threshold checks](../../tools/skein/margin.rs) reconstruct first-slip limits using the cost of the impulse, the available force after the horizon and the four meshes. They compare with the eight corresponding low-cap trials. The independent solver also makes 12 paid reads at $q=2$, including waited twins, and measures 28 thresholds from new trajectories. It tests three caps per trajectory, including two only $10^{-5}$ either side of the prediction.
* The [room builder](../../tools/skein_room.rs) checks 42,790 projected rows from 14 tables. It compares the exact numeric block in the [offline room](index.html) with the CSV selection. Only the explicit `--write` option replaces that block after the inputs pass its layout and count checks. Check the complete archive separately first.

## Bounded sample

Build only this construction’s examples. The reduced writers preserve the full-run IDs. Their rows must match an ordered subsequence of the corresponding full records. In particular, a sparse trace must retain the original step numbers.

~~~sh
set -eu
d="$(mktemp -d)"
rustc --edition=2021 -O tools/check_skein.rs -o "$d/check"
cargo build --release --offline --locked -j 1 -p aether-skein --examples
exe="${CARGO_TARGET_DIR:-target}/release/examples"
set --
for name in fall touch reach joint shape tune sight stock press waves hold again margin
do
    "$exe/skein_$name" --sample "$d/$name"
    set -- "$@" "$d/$name"
done
"$d/check" --sample "$@"
~~~

This compares **18,145 data rows**. Exact regeneration depends on floating-point operations and number formatting. A mismatch needs investigation. Keep the old output until the difference has an explanation.

## Full regeneration

Run on a suitable CPU worker. The long release and high-resolution scans can be expensive. Run the preceding shell block with a fresh directory and omit `--sample` on the writer line. On the last line use `"$d/check" --full "$@"`. The checker requires the directories in the order shown and compares every byte. It also reruns the independent tests on the checked-in archive. The ordinary tests and the observatory do not need a full sweep.

## An arithmetic discrepancy

The [first work sweep](https://github.com/mila411/aether-architecture/blob/5f6dc118a38ac683b1250f66a70e56ab8507eaf4/docs/skein/margin.csv) was repeatable on Linux. Replaying its small sample on arm64 macOS changed one printed field. At ID 61 the maximum absolute budget residual was 1.705303 × 10⁻¹³ on macOS and 1.669775 × 10⁻¹³ on Linux. Neither the displacement nor the cause of a slide was inferred from that residual.

The old impulse used a library hypotenuse after taking a square root of the squared speed increment. The [revised calculation](https://github.com/mila411/aether-architecture/commit/677237097713c0c6130cec1c46b6182e54e999ad) rounds $v^2+2W/m$ with one fused multiply-add, takes the square root, then uses the positive-speed branch with cancellation protection. Both writers using this control were run again twice on Linux. Their final samples agree byte for byte with native macOS. The archive still requires exact comparisons. The [original repeated reads](https://github.com/mila411/aether-architecture/blob/a5dad23a2ea5de1ed8eefe1c5e2f38689f87bd28/docs/skein/again.csv) and first work sweep remain in the history. In the complete comparison the only changed columns were `error`, `speed` and `probe` in the work sweep and `error`, `hot` and `exported` in the repeated reads. The largest absolute printed change was below 1.1 × 10⁻¹². Every first-slip threshold, slide date and dry work value was unchanged.

## Provenance

Each complete writer used a stripped x86-64 Linux musl release binary built with Rust 1.89.0, one code generation unit and overflow checks enabled. The first eleven writers ran on private Kaggle CPU workers with networking disabled. The final two ran in an ephemeral standard CPU session on Colab. The Rust computations had no network inputs. Two runs of each writer had to agree byte for byte before collection. Only the public research binary and a small execution wrapper were sent. The revisions below identify the source at the time of each measurement. Integrated native examples were checked again on the sample. Repeated execution checks determinism. The independent implementation checks the discrete equations. Neither establishes a continuum model.

| Writer | Source | Tables | Full | Sample |
|---|---|---|---:|---:|
| [fall](../../research/aether-skein/examples/skein_fall.rs) | [98d21bb](https://github.com/mila411/aether-architecture/commit/98d21bb3f596531abfd13605bd10d83b226abd03) | [fall](fall.csv) · [fall_trace](fall_trace.csv) · [profiles](profiles.csv) | 15,739 | 1,806 |
| [touch](../../research/aether-skein/examples/skein_touch.rs) | [0d5b018](https://github.com/mila411/aether-architecture/commit/0d5b018f2284eb96da4ad2ba1fd5133db1d2c846) | [touch](touch.csv) | 19,360 | 26 |
| [reach](../../research/aether-skein/examples/skein_reach.rs) | [af08044](https://github.com/mila411/aether-architecture/commit/af080442d3a92f34e00b222e958e1f1a4544a194) | [reach](reach.csv) · [reach_trace](reach_trace.csv) | 11,512 | 2,352 |
| [joint](../../research/aether-skein/examples/skein_joint.rs) | [c70464e](https://github.com/mila411/aether-architecture/commit/c70464e2cb4fa02fb3316fb34f06803283b3e5f0) | [joint](joint.csv) | 1,088 | 80 |
| [shape](../../research/aether-skein/examples/skein_shape.rs) | [15094d9](https://github.com/mila411/aether-architecture/commit/15094d9dbc0bce3d27419a0321db0f15ce3a5f18) | [ripple](ripple.csv) · [shape](shape.csv) | 14,911 | 519 |
| [tune](../../research/aether-skein/examples/skein_tune.rs) | [e5d57a9](https://github.com/mila411/aether-architecture/commit/e5d57a992aba02093fe94e62ab99955a43bad29e) | [tune](tune.csv) | 900 | 100 |
| [sight](../../research/aether-skein/examples/skein_sight.rs) | [cc6b386](https://github.com/mila411/aether-architecture/commit/cc6b386779d6fba5bf3c55de0da45abfd828acb2) | [hands](hands.csv) · [packet](packet.csv) · [sight](sight.csv) | 1,836 | 585 |
| [stock](../../research/aether-skein/examples/skein_stock.rs) | [0687ddd](https://github.com/mila411/aether-architecture/commit/0687ddd6b26f4bb604f55f44e96b602b5cbe3df6) | [stock](stock.csv) | 450 | 150 |
| [press](../../research/aether-skein/examples/skein_press.rs) | [43ac718](https://github.com/mila411/aether-architecture/commit/43ac718ea263311e37599bd2dbc1470304346ac5) | [press](press.csv) | 848 | 216 |
| [waves](../../research/aether-skein/examples/skein_waves.rs) | [7d10443](https://github.com/mila411/aether-architecture/commit/7d10443e73282422232aec63b0f5c812f0a9bea2) | [answer](answer.csv) · [carpet](carpet.csv) · [release](release.csv) | 53,792 | 12,256 |
| [hold](../../research/aether-skein/examples/skein_hold.rs) | [e56983a](https://github.com/mila411/aether-architecture/commit/e56983adb1f5acd26b1ff56306887203a1211dd9) | [hold](hold.csv) | 57 | 7 |
| [again](../../research/aether-skein/examples/skein_again.rs) | [6772370](https://github.com/mila411/aether-architecture/commit/677237097713c0c6130cec1c46b6182e54e999ad) | [again](again.csv) | 168 | 28 |
| [margin](../../research/aether-skein/examples/skein_margin.rs) | [6772370](https://github.com/mila411/aether-architecture/commit/677237097713c0c6130cec1c46b6182e54e999ad) | [margin](margin.csv) | 288 | 20 |
