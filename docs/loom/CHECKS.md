# Reproduce Loom

[Construction 48](README.md) · [Data dictionary](TABLES.md) · [Model](MODEL.md) · [Recorded motion](index.html)

Rust 1.89.0, edition 2021, standard library only. Run from the repository root. The solver, diagnostics, command line and independent Rust tools forbid unsafe code. All work below uses the research workspace. There is no broker, simulator service, system clock input, notebook dependency or network call in the experiment.

## A minute at the bench

~~~sh
cargo build --release --offline --locked -p aether-loom -j 1
loom="${CARGO_TARGET_DIR:-target}/release/loom"
"$loom" thermal 1624
"$loom" recoil 1846
"$loom" twins 1624
"$loom" carry 8192 4096
"$loom" prepare 8192 0 + | "$loom" run
"$loom" emit 12331 256 + | "$loom" run
"$loom" emit 12331 256 - | "$loom" run
~~~

`carry` compares two signs from a known middle. `prepare` prints only a prepared past. `emit` prints a local launch, cyclically shifted by the seed modulo twelve. The denominator 256 means T = 1/256. Zero selects the cold control. `run` takes 12 rows of x, y, a, b separated by spaces. It checks the geometry and momenta, then reports from a single forward pass. It accepts no extra label. See [the exact reading rule](READER.md). Both emitted 12331 histories should report `repeat`. The cold prepared history should report `work`, a failure.

## Independent checks

~~~sh
cargo fmt --check -p aether-loom
cargo clippy --release --all-targets --offline --locked -p aether-loom -j 1 -- -D warnings
cargo test --release --offline --locked -p aether-loom -p aether-notch -j 1 --all-targets -- --test-threads=1
lab=$(mktemp -d)
rustc --edition 2021 -D warnings -O tools/check_loom.rs -o "$lab/check"
rustc --edition 2021 -D warnings -O --test tools/check_loom.rs -o "$lab/tests"
"$lab/tests" --test-threads=1
"$lab/check"
rustc --edition 2021 -D warnings -O tools/loom_room.rs -o "$lab/room"
"$lab/room"
~~~

* [The checker](../../tools/check_loom.rs) verifies exact archive lengths and fixed byte fingerprints. [The audit](../../tools/loom/audit.rs) reconstructs populations, censoring, the thermal meetings, design ranking, pressure controls, blind classifications and failed local rewrites.
* [The independent solver](../../tools/loom/rk.rs) imports no model code. It reconstructs absolute displacements, ordinary velocities and masses. It applies forces bond by bond and uses classical fourth-order Runge–Kutta with 512 steps per unit. The saddle is bracketed by stationary points of the cubic and located by bisection. These checks start from archived states, so they test the evolution and interpretation independently of the main integrator. They do not independently certify the random generator or the physical hypothesis.
* For the twelve thermal histories it integrates one unit backwards and through the later confirmation forwards. The largest component discrepancy at the gap end or later arrival was 7.08 × 10⁻⁷ or less. For 1624 A it repeats the three reaction choices at 512, 1,024 and 2,048 steps per unit through time 48 after the fork, accounting for applied work.
* Four constructed paths start at −24. The largest component difference in the independent calculation was below 6.3 × 10⁻⁶ at the second confirmation and 3.15 × 10⁻⁴ at +24. It repeats the velocity exchange separately. For six single launches it re-detects both events and the gap from the initial states. All signs, sites and sampled dates match. The gain discrepancy stays below 0.0002. Numerical refinement and agreement of finite trajectories do not establish long-time stability.
* [The room tool](../../tools/loom_room.rs) checks the 19,195 rows embedded from eight tables. `"$lab/room" --write` regenerates the embedded text. The room can be opened directly from disk. Decisions about holds come from the original trajectories.

## Regenerate the data

Use the scratch directory above. The first block is a short check. The second repeats the full populations. The examples require a new destination for each run. The code reads no archived result to move a line. Fixed parameter choices and selected diagnostic seeds are in the examples and the audit checks the selections.

~~~sh
cargo build --examples --release --offline --locked -p aether-loom -j 1
bin="${CARGO_TARGET_DIR:-target}/release/examples"
for g in survey reaction history refine motion screen train reserved forward local blind orbits
do
  "$bin/loom_$g" "$lab/sample/$g" sample || exit 1
done
"$lab/check" --sample "$lab/sample"
~~~

Use a suitable CPU runner for the full block. The 12 examples write about 11 MB of plain text. No GPU, paid service or credentials are needed.

~~~sh
for g in survey reaction history refine motion screen train reserved forward local blind orbits
do
  "$bin/loom_$g" "$lab/full/$g" || exit 1
done
"$lab/check" --full "$lab/full"
~~~

The archive used x86-64 Linux executables built for musl. The individual full runs were repeated on CPU in Colab or Kaggle. We ran all twelve groups together again on a fresh Kaggle CPU allocation from [the checked revision](https://github.com/mila411/aether-architecture/tree/9d6bcd810bb67e55d035e9fe9f6e41b587170bcd). The 25 regenerated files matched the archive byte for byte by SHA-256. Both regeneration checks passed. No personal notebook or hidden input is needed to repeat the calculation.

The short native Apple Silicon check compared 10,956 rows. Elementary functions can differ between libraries. The checker requires exact discrete events, signs, strings and control parameters. For continuous columns its ordinary tolerance is 5 × 10⁻⁹ (1 + |reference|). For the cubic discriminant and its negated minimum it uses 5 × 10⁻⁸ (1 + |reference|) and checks the side of zero separately. The full numerical comparison on other platforms can fail on sensitive long histories. Preserve the first discrepancy and rerun that seed with finer steps. Do not replace an archived trajectory just to obtain agreement.

## What was known when

1. [Initial protocol](https://github.com/mila411/aether-architecture/commit/650f9e83d7266e824801955dad292cd32332bfa7) preceded the thermal survey.
2. The thermal alternatives motivated the [construction and ranking](https://github.com/mila411/aether-architecture/commit/c1eb0a15937547e7c80f631fadd7eb17ba1ed9a7). [Setting 1103](https://github.com/mila411/aether-architecture/commit/9668888e451c263399e6f43ece48480879a339c8) was fixed before its reserved results. Local rewrites and detailed disturbances are follow-up tests.
3. A pipe trial on 8192 led to [the separate first-two rule](https://github.com/mila411/aether-architecture/commit/44b4b88ce1f62cc3fdf254b0c6a71dcccddbc548) before the new seed block. The three local exceptions were then selected for dense analysis. They do not provide an independent estimate of a success rate for a new design.
