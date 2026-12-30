# Reproducing Temper

[Results](README.md) · [Protocol](PROTOCOL.md) · [Prediction](PAIR.md) · [Columns](TABLES.md)

Run in the repository root. The solver uses safe Rust, the standard library and local path crates. Neither standalone checker links to the solver. These commands assume a POSIX shell.

## Check the archive and try the central comparison

~~~sh
set -eu
d="$(mktemp -d)"
rustc --edition=2021 -O tools/check_temper.rs -o "$d/check"
"$d/check"
rustc --edition=2021 -O tools/temper_room.rs -o "$d/room"
"$d/room"
cargo test --release --offline --locked -j 1 -p aether-temper --all-targets -- --test-threads=1
cargo run --release --offline --locked -j 1 -p aether-temper -- case unwind 16
~~~

The [reader](../../tools/check_temper.rs) verifies the order, counts and FNV-1a fingerprints of **80,767 records in 26 tables**. Those hashes detect drift. The numerical checks have separate obligations.

* [Return classifications](../../tools/temper/outcomes.rs) recompute verdicts from event dates, separate insufficient evidence from prevention and test the late budgets against mechanical work, heat, line energy and charge.
* [Control checks](../../tools/temper/contrasts.rs) compare mirror totals, the two sources of force, heat exports, opposite signs, departure times, event frames and the older three-road measurements.
* [Independent reconstruction](../../tools/temper/passage.rs) takes only the measured head states and the stated preparations. Two queues initially contain zero waves. The observed velocities determine departures. Check both delays, the balance of each impulse, contact projection, signed travel, exchange of heat, port work and numerical losses on 19,456 updates in eight runs, or 58,368 pair balances. This uses residual equations and no solver call.
* [Two ends and late tests](../../tools/temper/balance.rs) check every signed prediction, recompute future margins and closure counts, compare the two lengths and test the shift in the outside threshold.

The [room builder](../../tools/temper_room.rs) checks 8,867 records selected from 11 tables. Open [index.html](index.html) directly offline. The explicit `--write` option replaces only the embedded numeric block, after source and size checks. Run the archive checker before refreshing.

## Bounded regeneration

~~~sh
set -eu
d="$(mktemp -d)"
rustc --edition=2021 -O tools/check_temper.rs -o "$d/check"
cargo build --release --offline --locked -j 1 -p aether-temper --examples
exe="${CARGO_TARGET_DIR:-target}/release/examples"
set --
for name in screen pulse quiet reserve warmth lamella focus record unwind balance distance
do
    "$exe/temper_$name" --sample "$d/$name"
    set -- "$@" "$d/$name"
done
"$d/check" --sample "$@"
~~~

The sample checks **25,939** rows. It retains full IDs, dates and decimal spellings. Many are adjacent samples of one motion. They are not independent runs. Writers require new directories. Keep the argument order shown above. For **full regeneration on a compute worker**, start with a new directory, omit `--sample` on each writer, then pass `--full` to the checker. This compares every archived byte. No seeds, downloads or service credentials are needed.

## What ran

The full measurements used stripped static x86-64 Linux musl release binaries built with Rust 1.89.0, one code generation unit and overflow checks enabled. Each archived writer ran twice on a Kaggle CPU worker with networking disabled. Outputs had to match byte for byte before collection. Source revisions below record the executable inputs. The final native sample also checks the later integrated sources. Repeating the same binary detects nondeterminism. The independent reader checks the stated mechanical identities. Neither constitutes a proof of convergence to a continuum.

| Writer | Source revision | Tables | Full | Sample |
|---|---|---|---:|---:|
| [screen](../../research/aether-temper/examples/temper_screen.rs) | [d125ae0](https://github.com/mila411/aether-architecture/commit/d125ae041cd8578b3c9592028fde9222e080d502) | [screen](screen.csv) · [soften](soften.csv) | 9,600 | 71 |
| [pulse](../../research/aether-temper/examples/temper_pulse.rs) | [777049a](https://github.com/mila411/aether-architecture/commit/777049a697eb20290ced895135d957e68a77470d) | [centre](centre.csv) · [source](source.csv) | 12,800 | 61 |
| [quiet](../../research/aether-temper/examples/temper_quiet.rs) | [34a3cb4](https://github.com/mila411/aether-architecture/commit/34a3cb4e9b406b6147ba43d10d8bbdf9a362a051) | [light](light.csv) · [slow](slow.csv) | 6,048 | 32 |
| [reserve](../../research/aether-temper/examples/temper_reserve.rs) | [6d6f325](https://github.com/mila411/aether-architecture/commit/6d6f3258ed8d4a2c4c1e8767ae9bca384c01838f) | [reserve](reserve.csv) | 2,172 | 132 |
| [warmth](../../research/aether-temper/examples/temper_warmth.rs) | [46152f0](https://github.com/mila411/aether-architecture/commit/46152f0b1188b5051c70a73481d2ea418fb2b1f9) | [origins](origins.csv) · [paths](paths.csv) · [warmth](warmth.csv) | 1,218 | 838 |
| [lamella](../../research/aether-temper/examples/temper_lamella.rs) | [ea11851](https://github.com/mila411/aether-architecture/commit/ea118515c9dedecb506035eeb0de9b41b83cb17b) | [lamella](lamella.csv) | 160 | 8 |
| [focus](../../research/aether-temper/examples/temper_focus.rs) | [a9f09b3](https://github.com/mila411/aether-architecture/commit/a9f09b38566e471fbc8df46edd6069781a711f88) | [cuts](cuts.csv) · [focus](focus.csv) · [mirror](mirror.csv) | 1,455 | 93 |
| [record](../../research/aether-temper/examples/temper_record.rs) | [f08ebe0](https://github.com/mila411/aether-architecture/commit/f08ebe0d7877918f183d7f4f4ae724268fe6bf43) | [events](events.csv) · [frames](frames.csv) · [held](held.csv) · [live](live.csv) | 27,999 | 17,247 |
| [unwind](../../research/aether-temper/examples/temper_unwind.rs) | [4a4d608](https://github.com/mila411/aether-architecture/commit/4a4d6083d00a766af49a674b3a2af78fc3028a03) | [complete](complete.csv) · [neighbours](neighbours.csv) · [release](release.csv) · [unwind](unwind.csv) | 15,787 | 7,258 |
| [balance](../../research/aether-temper/examples/temper_balance.rs) | [bf09b73](https://github.com/mila411/aether-architecture/commit/bf09b73d2e192f3ff14fae8dca8c140742f58c54) | [balance](balance.csv) · [scale](scale.csv) | 3,483 | 189 |
| [distance](../../research/aether-temper/examples/temper_distance.rs) | [e8cc690](https://github.com/mila411/aether-architecture/commit/e8cc6909093a7e3f20e95df73bd17707e9b6502b) | [beyond](beyond.csv) · [horizon](horizon.csv) | 45 | 10 |
| **Total** | | **26** | **80,767** | **25,939** |

Two earlier runs are superseded. The first long sweep preceded the fixed-mesh limit columns. The initial unloading sweep preceded the departure and late-arrest filters. The three unchanged tables of that second sweep reproduced byte for byte. The archived neighbourhood file retains the broad and narrow tests separately.

To check that the original road and receiver remain reproducible, run the [Lamella checks](../lamella/CHECKS.md). A regression compares every dry receiver update and a second starts its ledger with a charged path.

## Limits of the check

The apparatus uses a common integration step. A successful mesh comparison tests the listed choices only. Dates are sample indices. A sign at exactly the edge counts as a mark. A later opposite entry can invalidate an earlier clean contrast. The late proof is about real arithmetic at a fixed mesh. Diagnostics add a stated numerical margin and track the accumulated residuals separately.
