# Yoke

**Can a hand receive its own light as evidence of somebody else’s work?** · Construction 27 · [Observatory](https://mila411.github.io/aether-architecture/yoke/) · [Open offline](index.html) · [Field note](../notes/ETHER_YOKE.md) · [Rust](../../research/aether-yoke/)

We stopped every left report at its source. The right hand received a report anyway. At **8.429100** it released a spring. At **9.239207** the left job was done. With the spring light going to a separate absorber on the left, the job was beyond the remaining budget. All **32,769** samples at the right hand agreed.

[That experiment](SILENCE.md) uses a separate clock, fixed post flight and a light bearing at n = 2,048. The two worlds differ in one connection. Both use the same laws and input. Neither gives the hand a date.

## Six windows

| Instrument | What to change | What to look for |
| --- | --- | --- |
| [Receipt](index.html#receipt) | Reveal the shafts, change the waiting pitch | [Three possible histories](RECEIPT.md) behind the same payment on the common moving guide |
| [Bearing](index.html#bearing) | Follow one front, hold the right spring | [Work through the joint](JOINT.md) can move from one field into another |
| [Blind test](index.html#blind) | Uncover the pilot | [Two flights](BLIND.md) give exactly the same test wave for a finite interval |
| [Order](index.html#order) | Exchange A and B, then try a used slider | A [matched line](ORDER.md) runs a catch on the work of turning |
| [Boundary](index.html#edge) | Change the spacing or delay one arm | A [numerical crossing](RECEIPT.md#resolution) can go away with a finer step |
| [Silent arm](index.html#isolation) | Cross the [resistance and inertia](BEARINGS.md) | A [local echo](SILENCE.md) can buy the remote stroke or divert too much light to pay for it |

[Before the first runs](PROTOCOL.md) · [8e9f163](https://github.com/mila411/aether-architecture/commit/8e9f163a3fa880cf548920eeba44294f21024fa7). [Questions after connecting the springs](TESTS.md) · [7a89af4](https://github.com/mila411/aether-architecture/commit/7a89af4f43e84cb87d381fb13e0db1da6477515d). The [silent-arm controls](SILENCE.md) · [c3282da](https://github.com/mila411/aether-architecture/commit/c3282da344fcc604d7d4e835b92a815bbc1c55e3) followed the first archive. The free-joint equation, the input histories and the use of a payment as evidence are choices for this experiment. The claim is about a constructed medium. No physical theory of gravity, universal non-observability or safe delivery protocol follows.

## Try it

From the repository root, use a stable Rust installation. The retained calculations used Rust 1.89.0 on arm64. Workspace dependencies are local paths. The clock includes a matched source from [Shuttle](../shuttle/README.md) and uses [Reed's fold](../reed/README.md). All crate roots forbid unsafe Rust.

~~~sh
export CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1
cargo build --release --offline --locked -j 1 -p aether-yoke -p aether-ebb --bins
bin=target/release/yoke
"$bin" cases
"$bin" isolate light 0 2048
"$bin" isolate light 1 2048
"$bin" isolate lighter 1 2048
"$bin" lab one-percent 2048
"$bin" wire empty right reply 4 128 | target/release/ebb standby 1
"$bin" expose plus blind 256 | "$bin" read
"$bin" expose minus blind 256 | "$bin" read
"$bin" expose plus pilot 256 | "$bin" read
"$bin" expose minus pilot 256 | "$bin" read
"$bin" line AB 256 | "$bin" trip
"$bin" line BA 256 | "$bin" trip
~~~

The two blind files agree. Revealing the pilot recovers different excess flights. The penultimate pipe emits W. The last has no output. `catch` in place of `trip` gives a numerical summary. The [CLI](../../research/aether-yoke/src/main.rs) also accepts `unlit` to turn off pilot pressure. With a custom Cargo target directory use the corresponding release directory for both binaries and the examples.

## Replay

The [data guide](TABLES.md) describes **26 tables and 8,104 rows**. Run the bounded groups independently or in order. No package downloads, external services or acceleration are required. The offline room is a replay of archived numbers. The two equations of motion are integrated in Rust.

~~~sh
set -e
export CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1
cargo test --release --locked --offline -p aether-yoke -j 1 -- --test-threads=1
cargo build --release --locked --offline -j 1 -p aether-ebb --bin ebb
cargo build --release --locked --offline -j 1 -p aether-yoke --bin yoke --example yoke_measure --example yoke_audit
out="$(mktemp -d)"
measure=target/release/examples/yoke_measure
audit=target/release/examples/yoke_audit
"$measure" loops "$out"
"$measure" controls "$out"
"$measure" optics "$out"
"$measure" loads "$out"
"$measure" processes "$out"
"$measure" isolation "$out"
"$measure" bearings "$out"
"$audit" > "$out/medium.csv"
"$audit" --isolated > "$out/isolated_check.csv"
"$audit" --bearings > "$out/bearing_check.csv"
rustc --edition 2021 tools/check_yoke.rs -o "$out/check_yoke"
"$out/check_yoke" "$out"
rustc --edition 2021 tools/yoke_room.rs -o "$out/yoke_room"
"$out/yoke_room"
~~~

The examples expect the release binaries beside the `examples` directory. The [standalone verifier](../../tools/check_yoke.rs) compares every cell, checks the energy accounts and independently asks which events the rows support. The [room tool](../../tools/yoke_room.rs) checks 15 embedded tables. Only its explicit `--write` option replaces the embedded selection, using `docs/yoke` as the source.

[Previous construction](../reed/README.md) · [Open questions](../../ROADMAP.md) · [Archive index](../README.md)
