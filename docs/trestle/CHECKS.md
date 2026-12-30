# Reproduce Trestle

[Notebook](README.md) · [Protocol](PROTOCOL.md) · [Search](SEARCH.md) · [Table guide](TABLES.md) · [Source](../../research/aether-trestle/)

Run from the repository root. The measurements need only this checkout and a Rust toolchain. The reference builds used stable Rust 1.89.0, one code generation unit and overflow checks. The examples create their own directories and refuse to reuse them.

## Inspect the archive without rebuilding the simulator

~~~sh
work="$(mktemp -d)"
rustc --edition 2021 -D warnings -C opt-level=1 -C overflow-checks=on tools/check_trestle.rs -o "$work/check"
rustc --edition 2021 -D warnings tools/trestle_room.rs -o "$work/room"
"$work/check"
"$work/room"
~~~

Expect **42,567 rows across 23 tables** and an offline extract of **16,094 rows from nine tables**. The [room check](../../tools/trestle_room.rs) compares the embedded data to the archive. Use `--write` only to replace the extract intentionally.

The [reader](../../tools/check_trestle.rs) imports no circuit code. It checks file counts and FNV-1a fingerprints for accidental drift. It also makes the following independent comparisons.

* [Momentum](../../tools/trestle/reaction.rs) solves for three velocities on all nine contact faces by elimination. It replays ten circuits on the nominal mesh and checks all 50 prefixes of the isolated wave including silence.
* [Scales](../../tools/trestle/scale.rs) reduces a free pair to one sliding coordinate on seven meshes. It checks the broken symmetry and reconstructs 3,608 samples at the common receiver.
* [Motion](../../tools/trestle/motion.rs) checks the work and travel records, band radii, sign tests and the corners of the no-slip boxes. The two sets of terminal comparisons have 87 and 70 rows.
* [Range](../../tools/trestle/range.rs) checks selection counts, the previous apparatus, changes of dry limit and the four histories of 83 preparations each against [Felt](../felt/roads.csv).

These are checks on particular trajectories and sufficient conditions. They do not enclose floating-point roundoff or certify an error bound for the time discretisation.

## Run the tests and a local sample

Keep the shell from the first step.

~~~sh
export CARGO_TARGET_DIR="$work/target"
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1
export CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true
cargo build --offline --locked --release -j 1 -p aether-trestle --bins --examples
cargo test --offline --locked --release -j 1 -p aether-trestle --all-targets -- --test-threads=1
cargo test --offline --locked --release -j 1 -p aether-trestle --doc
t="$CARGO_TARGET_DIR/release/trestle"
ex="$CARGO_TARGET_DIR/release/examples"
"$t" run cut
"$t" run level_only
"$t" run round
"$t" scale fall 4 1 > "$work/gap.csv"
for name in sieve references motion edges common
do
  "$ex/trestle_$name" --sample "$work/$name"
done
"$work/check" --sample "$work/sieve" "$work/references" "$work/motion" "$work/edges" "$work/common"
~~~

The sample checks **31,383 rows**. Many are closely spaced readings from just a few trajectories. The expensive material search and long runs use a smaller grid here. The CLI recomputes the first impact from the light. The `edges` comparison over the older grid takes its launch velocities from the versioned [Felt strikes](../felt/roads.csv) embedded at compile time. Rebuilding after an intentional input change requires reviewing the comparison too.

## Full pass on an offline CPU worker

Use the same build. Each example is independent. The last command runs in the checkout with the five output directories available in this order.

~~~sh
for name in sieve references motion edges common
do
  "$ex/trestle_$name" "$work/full-$name"
done
"$work/check" --full "$work/full-sieve" "$work/full-references" "$work/full-motion" "$work/full-edges" "$work/full-common"
~~~

The [initial protocol](https://github.com/mila411/aether-architecture/commit/9b3b3afd9fe7b302d5e232aff2fd4a5734c9adc3) predates the material search. The five reference jobs used private Kaggle CPU sessions with internet and accelerators disabled. Each ran its stripped `x86_64-unknown-linux-musl` executable twice. Only the program, with its public inputs, was needed for each calculation. All paired files agreed byte for byte. The executable digests below identify the programs run. Compiler, linker and path remapping can affect binary identity.

| Program | Source revision | Executable SHA-256 |
|---|---|---|
| `trestle_sieve` | [3352fbc](https://github.com/mila411/aether-architecture/commit/3352fbc0b8e4121a599e7b76ca81dbef3e79e07d) | `71eaf299c8cf5ac4d6d0742e0117a2cef166fc45d560169df3bda46c0e3a646c` |
| `trestle_references` | [91e0925](https://github.com/mila411/aether-architecture/commit/91e092515d6d1e38968b0d998f3e59114c61edd7) | `91dc536bfcb84ad415564fb63d7738849700148d988a288ee818aabc971d2fe3` |
| `trestle_motion` | [683321f](https://github.com/mila411/aether-architecture/commit/683321f72cfe8ca44aaa39598aa43a374bed47bc) | `f59710e161c57b24599e734c34af5c439ea1664a8b2136f424891c68dead515c` |
| `trestle_edges` | [3543f60](https://github.com/mila411/aether-architecture/commit/3543f604939a7959eb0c58433f9a969e6095c5e4) | `0682cabcec120a3d477a59f4147ca8c5f97629a899efca036caeb8d7546d974d` |
| `trestle_common` | [70fb357](https://github.com/mila411/aether-architecture/commit/70fb357679c5c9428d4c218275694b23d78c7ef1) | `a5ad7b4eca9b167ad9f5b7387e4f9a8ae8e962e62305186936e3cd59758eb7ac` |

## A measured last-bit difference

Two repetitions of the native sample agreed with each other. They differed from the reference in the `live` launch in the fifth program. The nominal impact velocity was $-2.2206922266433365\times10^{-2}$ on the Linux worker and $-2.220692226643342\times10^{-2}$ on the other build. The difference propagates to two rows of `common`, 30 of `pairs` and 1,360 of `hidden`. The largest absolute field change was $8.605\times10^{-16}$ rounded up. No recorded event date or band changed in that comparison.

The sample reader recognises exactly the two recorded sets of file fingerprints for these three tables. For the second form it also checks the fields allowed to vary, the numerical differences and the signs against the reference. A new variation fails the check. The full comparison always requires byte equality. Platform agreement at this precision would say little about refinement. In particular, the number of [repeated entries](SCALES.md#leave-every-remaining-joint-attached) changes with the mechanical time step.
