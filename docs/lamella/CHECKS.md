# Reproducing Lamella

[Results](README.md) · [Tables and units](TABLES.md) · [Protocol](PROTOCOL.md)

Run from the repository root. The experiment uses safe Rust, the standard library and local path crates. The archive reader and room builder are standalone Rust programs. Neither requires the numerical solver.

## Fast path

~~~sh
set -eu
d="$(mktemp -d)"
rustc --edition=2021 -O tools/check_lamella.rs -o "$d/check"
"$d/check"
rustc --edition=2021 -O tools/lamella_room.rs -o "$d/room"
"$d/room"
cargo test --release --offline --locked -p aether-lamella --all-targets -j 1 -- --test-threads=1
cargo run --release --offline --locked -p aether-lamella -j 1 -- demo
~~~

The [checker](../../tools/check_lamella.rs) checks record counts and FNV-1a fingerprints. Independently it [derives the flags and energy accounts](../../tools/lamella/outcomes.rs), [checks the counterfactuals](../../tools/lamella/contrasts.rs) and [reconstructs both ends of the traces](../../tools/lamella/passage.rs). In particular it evaluates the four absolute momentum equations on the saved states, while the solver eliminates the foot and works with relative velocities. It checks arm delay in each direction, both contact projections, per-step losses and the time of every crossing in the dense windows. The hashes only detect file drift.

Open [the room](index.html) offline. The [room builder](../../tools/lamella_room.rs) checks its numeric subset by default. Its explicit `--write` option replaces just the embedded data.

## Bounded reproduction

~~~sh
set -eu
d="$(mktemp -d)"
rustc --edition=2021 -O tools/check_lamella.rs -o "$d/check"
cargo build --release --offline --locked -j 1 -p aether-lamella --examples
exe="${CARGO_TARGET_DIR:-target}/release/examples"
set --
for name in atlas yield window skin trials after shear mirror passage
do
    "$exe/lamella_$name" --sample "$d/$name"
    set -- "$@" "$d/$name"
done
"$d/check" --sample "$@"
~~~

This selects 3,756 data rows and checks their exact order and contents against the archive, including the original IDs. For the **full** 22,748-row regeneration use the same block in a fresh directory on a compute worker, omit `--sample` from the writer command and change the checker argument to `--full`. It compares every byte. There are no stochastic inputs. The writers require new output directories.

## What ran

The archived full tables came from stripped, static Rust 1.89.0 x86-64 Linux musl release binaries. Each writer ran twice on offline CPU workers, with byte equality of all its files required before acceptance. Native release samples and both complete sets of dense traces were also compared. The initial four screens were regenerated again after tightening the criteria for mismatched arms and the opposite transition. They agreed byte for byte with the original screens. The source references below give the builds checked against the final tables. Hash prefixes refer to the worker binaries. The [independent reader](../../tools/check_lamella.rs) pins all output tables, so a different compiler or platform can be checked without relying on binary identity.

| Writer | Source | Binary SHA-256 prefix |
|---|---|---|
| `atlas` | [23a3f8c](https://github.com/mila411/aether-architecture/tree/23a3f8c0a9495ee38e1219048e2a8822de12edbd/research/aether-lamella) | `77a3f4f7a3cc9260` |
| `yield` | [23a3f8c](https://github.com/mila411/aether-architecture/tree/23a3f8c0a9495ee38e1219048e2a8822de12edbd/research/aether-lamella) | `9fb09734ae0f971d` |
| `window` | [18e0aa2](https://github.com/mila411/aether-architecture/tree/18e0aa25d4caa67161152830aa273e51fe688dc9/research/aether-lamella) | `a7a2edc831ff6374` |
| `skin` | [2e9dfcc](https://github.com/mila411/aether-architecture/tree/2e9dfcc9bd3810a0ee531dc28f9208881a23c05c/research/aether-lamella) | `6896907e078cc335` |
| `trials` | [dc11a50](https://github.com/mila411/aether-architecture/tree/dc11a509469f63a67dd8b51f28fe4c267ca56350/research/aether-lamella) | `c13a60ad4b868660` |
| `after` | [dc11a50](https://github.com/mila411/aether-architecture/tree/dc11a509469f63a67dd8b51f28fe4c267ca56350/research/aether-lamella) | `31c82e5f83b245b2` |
| `shear` | [8e15cec](https://github.com/mila411/aether-architecture/tree/8e15cece68887edadddd0fd113fb90bfee018633/research/aether-lamella) | `731fd756e5d91fbb` |
| `mirror` | [8e15cec](https://github.com/mila411/aether-architecture/tree/8e15cece68887edadddd0fd113fb90bfee018633/research/aether-lamella) | `9e1a80da41c86348` |
| `passage` | [8e15cec](https://github.com/mila411/aether-architecture/tree/8e15cece68887edadddd0fd113fb90bfee018633/research/aether-lamella) | `61348b5bd336486c` |

The largest global absolute residual on the live screen rows was below $2.30\times10^{-20}$ in raw energy and $6.30\times10^{-18}$ in raw momentum. Numerical dissipation is counted in the balance. Small residuals check the budget of the discrete model and cannot establish continuum accuracy. Refinement changes actual outcomes on some materials. See the [failed first example](SEARCH.md).
