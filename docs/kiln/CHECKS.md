# Reproducing Kiln

[Construction 44](README.md) · [Field note](../notes/ETHER_KILN.md) · [Table guide](TABLES.md) · [Source](../../research/aether-kiln/) · [Observatory](index.html)

Everything below runs from the repository root. The new crate uses the local `aether-skein` library and its local predecessors. No registry, service, notebook, GPU, time source or seed is needed by any solver. The worksheet uses POSIX shell commands and Rust 2021. A short run can use an ordinary native installation. The full sweep costs substantially more.

## Read the data without simulating all the meshes

~~~sh
set -eu
out="$(mktemp -d)"
rustc --edition=2021 -O -D warnings tools/check_kiln.rs -o "$out/check"
rustc --edition=2021 -O -D warnings tools/kiln_room.rs -o "$out/room"
"$out/check"
"$out/check" --exception
"$out/room"
~~~

* [check_kiln.rs](../../tools/check_kiln.rs) rejects drift in row counts and FNV-1a fingerprints. Fingerprints check the bytes, including order, decimal rendering and line endings. They do not establish that the model is correct.
* [audit.rs](../../tools/kiln/audit.rs) compares 48 shared reads to [Skein](../skein/again.csv), reconstructs the eight regional heat balances and global work budgets, and checks the energy and cap bounds. It independently sums the finite-step covariance for a free thermal pulse and reconstructs the first possible signal from the surviving boundary populations. It checks the empty, directional, swapped and paid-source controls, including the failed local prediction and the high-cap force at onset.
* [replay.rs](../../tools/kiln/replay.rs) imports no simulation crate. It stores the two population temperatures, solves the contact equations by bisection, solves the coupled skin and backing temperatures directly and uses a separate bank for the road updates. It starts from the two original displacements and runs both appointments in four preparations on mesh 2. It compares 2,760 contact records and 11,136 binned path records. It also advances the **difference** between two dark heat fields from zero mean, testing the analytic first arrival even when the ordinary temperatures round to the same value.
* `--exception` adds a mesh-8 replay. It generates both original histories, removes motion from the opposed copy, computes its heat deficit, takes the other skin and moves the repayment. The first step, paid dry work and peak are compared to two [swap rows](swap.csv). The replay uses no intermediate records from the archive as inputs.
* [kiln_room.rs](../../tools/kiln_room.rs) reconstructs the data block of [index.html](index.html) in memory and compares it byte for byte. It reads selected columns from 14 tables. The full ledger [books.csv](books.csv) is linked separately. Use `--write` only to update the block after intentional changes to the evidence.

The default absolute tolerance for independent state comparisons is $2\times10^{-10}$ in chamber units. The independent energy ceiling for recorded errors is $2\times10^{-9}$. Historical decimal tables use $5.1\times10^{-13}$. Dates of first slip are compared as integers. The signed front on mesh 2 uses relative tolerance $10^{-9}$ at its leading nonzero step. Tiny tails are sensitive to floating point. A numerical zero on one mesh is not a proof about the infinite apparatus.

## Run the device

~~~sh
cargo build --release --offline --locked -p aether-kiln -j 1
kiln="${CARGO_TARGET_DIR:-target}/release/kiln"
"$kiln" --help
"$kiln" skein
"$kiln" ask 2 64
"$kiln" ask 2 8 kick
"$kiln" ask 2 8 impact
"$kiln" level 2
~~~

`skein` runs the old contacts with moving heat. `ask` uses the selected material. The first argument after the verb is the mesh, the next the waiting interval in chamber units. The optional input defaults to `dose`. For `level` the date of levelling is 64. The dark and paid trials are separate copies. The CLI watches the final response for 32 units. The [gate](gate.csv) and [prior](prior.csv) archives follow it for 64. First-slip and dry work comparisons are meaningful for the matched windows with the stated future bounds.

## Regenerate a sample

Run this block in the same shell as the first one. Examples require **fresh** output directories. Each sample is an ordered subset of the same generator's full output, including its original header.

~~~sh
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1
export CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true
cargo build --release --locked --offline -j 1 -p aether-kiln --examples
examples="${CARGO_TARGET_DIR:-target}/release/examples"
for group in bench gate memory trace paths front input balance
do
    "$examples/kiln_$group" "$out/sample_$group" --sample
done
"$out/check" --sample "$out/sample_bench" "$out/sample_gate" \
    "$out/sample_memory" "$out/sample_trace" "$out/sample_paths" \
    "$out/sample_front" "$out/sample_input" "$out/sample_balance"
~~~

Expect **2,508** regenerated records across 15 tables. The verifier compares both the sample fingerprints and the ordered matching lines of the archive. The solver never opens an archive to generate a row.

## Full study

Use a suitable CPU worker for this block. Elapsed work at fixed arm length grows approximately as the square of the mesh factor. The examples are single-process and sequential. For a remote worker use only the public source or a self-contained public experiment binary. The research workspace has no external library dependencies.

~~~sh
for group in bench gate memory trace paths front input balance
do
    "$examples/kiln_$group" "$out/full_$group"
done
"$out/check" --full "$out/full_bench" "$out/full_gate" \
    "$out/full_memory" "$out/full_trace" "$out/full_paths" \
    "$out/full_front" "$out/full_input" "$out/full_balance"
~~~

The full mode compares every output byte. The experiments were built with Rust 1.89.0, locked offline release, one code generation unit and overflow checks. Two CPU runs per group used a stripped `x86_64-unknown-linux-musl` executable in an existing Colab environment. Each started with new output directories and neither used prior CSVs. The two runs agreed byte for byte in each group. A third invocation made the sample for comparison with native `aarch64-apple-darwin`. The entire small `paths` archive was also compared natively. The times below exclude setup, transport and teardown. They are provenance for this run, with no promise of performance on another machine.

| Generator | Signed source | Rows | First run, s | Second run, s |
|---|---|---:|---:|---:|
| [bench](../../research/aether-kiln/examples/kiln_bench.rs) | [`16f90e5bc`](https://github.com/mila411/aether-architecture/commit/16f90e5bcbc30dea5458a3ec30372ab6057de54a) | 1,584 | 465.308 | 461.488 |
| [gate](../../research/aether-kiln/examples/kiln_gate.rs) | [`ae4d56185`](https://github.com/mila411/aether-architecture/commit/ae4d56185fd694bc0b7021f9a0ae7b7e08c8fb34) | 174 | 370.502 | 368.660 |
| [memory](../../research/aether-kiln/examples/kiln_memory.rs) | [`ae4d56185`](https://github.com/mila411/aether-architecture/commit/ae4d56185fd694bc0b7021f9a0ae7b7e08c8fb34) | 190 | 165.493 | 164.111 |
| [trace](../../research/aether-kiln/examples/kiln_trace.rs) | [`ae4d56185`](https://github.com/mila411/aether-architecture/commit/ae4d56185fd694bc0b7021f9a0ae7b7e08c8fb34) | 788 | 123.982 | 122.436 |
| [paths](../../research/aether-kiln/examples/kiln_paths.rs) | [`ae4d56185`](https://github.com/mila411/aether-architecture/commit/ae4d56185fd694bc0b7021f9a0ae7b7e08c8fb34) | 13,896 | 2.528 | 1.925 |
| [front](../../research/aether-kiln/examples/kiln_front.rs) | [`8247516bf`](https://github.com/mila411/aether-architecture/commit/8247516bf9cde1b03ecd405717c3c0b7cf0c2731) | 39 | 76.263 | 76.583 |
| [input](../../research/aether-kiln/examples/kiln_input.rs) | [`2e5d30802`](https://github.com/mila411/aether-architecture/commit/2e5d308024a6f29a85a7fc05bebcfe73dc1a445b) | 170 | 110.478 | 110.793 |
| [balance](../../research/aether-kiln/examples/kiln_balance.rs) | [`01639f3ba`](https://github.com/mila411/aether-architecture/commit/01639f3ba37dbc5095a9b12b0a660e8e1ed150dc) | 54 | 448.897 | 450.791 |

The full tables contain **16,895 rows** excluding headers. Some records describe the same trajectory at different dates or in spatial bins.

<details>
<summary>SHA-256 of the exact Linux executables used for the two runs</summary>

The releases were stripped of symbols with paths remapped at build time. These hashes identify the submitted executables. A fresh build at a later commit or under a different toolchain need not give the same executable. Verify the regenerated evidence separately.

~~~
99ad41b8717e97f5c8209198ee3930274ccf78f3135d9f585e7403e19b2b2f71  kiln_bench
f61bba9a6cc072763be670e9f818ec964de8b6bb3d658a087a56287cccb41d60  kiln_gate
8988cf92b349e64d0c315bcda26252fba285d6c98566cb6bd052ec97e0a8c360  kiln_memory
88bc8b5025ec14307f24974ae7f6bfa39c43eaa5e22fd723fe92fbb29074d3b8  kiln_trace
7863044c5836aef17321b8b2a2881f0f7b792ff1f8b94195acb92038b1f61042  kiln_paths
8f96711b8ed98c5e4b2f4e0cbaf5df89056568cf63dae30299e62b6299d7f91c  kiln_front
35503a79b0fddb4185d1b32a33f0d061e9e8c0cd9f5581417829cf72d353cf62  kiln_input
40ec427caff46ce0bdb374d4142ad5c936bca802cc68d2137758b3e02eef6fdc  kiln_balance
~~~

</details>

<details>
<summary>SHA-256 of the returned tables</summary>

~~~
498a2f2da1b2e1965cc3a8ea94bd91796638ac42f386ecdf586abb4a87dfa251  docs/kiln/age.csv
9b825695b45a0cccd726693ab840a4d656dbcb8b815be4db182ef0291c077cfd  docs/kiln/balance.csv
58d8fedd7b99bbff44caebf2e5db7d9a06210600979aa07615e54bded0a0b4f2  docs/kiln/books.csv
c682162a3de4470805f48415f373f5dc95bcca895fddb3271302daa257b67134  docs/kiln/delay.csv
7bafe1a53227fff7dbc559ad475390d26958ac574eb4f879b5336dfc62553b83  docs/kiln/edits.csv
8b14e1b600a3906032499a3890631d9afde08ca014c2ba8f060c44c74ad31270  docs/kiln/flux.csv
8f06f0479ac6f2ecef47fc68677ae3de82243841a0f1dbb0ebc454ca9964b83f  docs/kiln/front.csv
dcf80069af2e74be5e02e67825ea4cb4e5ca8c9d462568abaf28483acdcfe402  docs/kiln/gate.csv
dafcb715f537253cc2c8e059edc048c3fcebcca63aa3698156ceec69447a1d4e  docs/kiln/input.csv
fb391c86c6e58eb5f88cc25553bc1ce03c5951feaf2000bb8b14856a24cb95f7  docs/kiln/packet.csv
a2524e4a07ee5d80c85efe758ab312bfd5a5e4aae43ebd76520002dad5b8529d  docs/kiln/prior.csv
07016333d024d47f9007e4878ae93e510f15e225275b482a35a5a8dfbf8fa06c  docs/kiln/profiles.csv
85398d9c03d7b2d758b3885092f36750d16ad6ddb4ec72a17b88d0beb65bf743  docs/kiln/reads.csv
a4a4d413d03c529ea4f275fe0d4737fca4152fd46d1498d4d514f77b47210586  docs/kiln/swap.csv
bf563e6d2c43ebd443187fb99d72ead87f80b92447371368d09b9378a5784ba9  docs/kiln/trace.csv
~~~

</details>

Source references are successive snapshots on the research branch. The [initial comparison](PROTOCOL.md), [coarse-mesh choice](SETTING.md) and [exception follow-up](REFINEMENT.md) were recorded separately. The additional source and backing controls came after the first intervention results. The independent solver is a check on the same specified equations. Repeating an executable checks determinism on this platform. Neither establishes a physical aether or a continuum result.

## Local checks

~~~sh
cargo fmt --all --check
cargo clippy --release --offline --locked -j 1 --no-deps \
    -p aether-kiln -p aether-skein -p aether-temper --all-targets -- -D warnings
cargo test --release --offline --locked -j 1 \
    -p aether-kiln -p aether-skein -p aether-temper -- --test-threads=1
~~~

The [transport tests](../../research/aether-kiln/tests/transport.rs) cover positivity, energy, exchange at a shared centre, invalid preparations, the disconnected limit, finite propagation, mirroring, a complete equilibrium twin, paid sources and the delayed decision. The shared libraries expose checked setters for thermal energy. Their earlier evolutions and archived rooms have separate tests in [Skein](../skein/CHECKS.md) and [Temper](../temper/CHECKS.md).
