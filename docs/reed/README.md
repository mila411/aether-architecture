# Reed

**Can a receipt cause the work?** · Construction 26 · [Open the observatory](https://mila411.github.io/aether-architecture/reed/) · [Offline](index.html) · [Field note](../notes/ETHER_REED.md) · [Rust](../../research/aether-reed/)

The right contact gets a receipt at **8.712453**. The left job has yet to finish. With the reply going to a separate load it never will, given the remaining work. Feed that reply into the left shaft and it finishes at **9.717696**. The evidence arrives at **11.350002**.

These are three dates in the constructed medium at n = 2,048. Neither contact is given a date. The room uses the n = 1,024 film for playback, so the last digits can differ. One return spring is enough to make the receipt come true. The [two controls](REED.md#an-unearned-receipt) that seem most likely to help a careful observer, separating the guides and waiting for a better receipt, each prevent this particular job from finishing by the cut.

| Instrument | Change one thing | What to look for |
| --- | --- | --- |
| [Receipt](index.html#return) | Choose a separate absorber, a shaft or a travel trigger. | [Which event supplied the work?](REED.md) |
| [In flight](index.html#flight) | Hold the spring. Release it after the left mark has left. | [The later reply delays the mark.](FLIGHT.md) |
| [Two worlds](index.html#worlds) | Compare A and B, then admit heat. | [Opposite orders with 20,500 matching printed values.](READING.md#two-materials) |
| [Wavefront](index.html#screen) | Mirror a spot or remove its phase. | [A direction in one spring discharge.](WAVEFRONT.md) |
| [Standby](index.html#standby) | Give one process an energy receipt or a travel mark. | [A copy can precede its evidence.](REED.md#let-a-process-decide) |
| [Limits](index.html#limits) | Refine the medium, thin the marks or disconnect a third lamp. | [A test which helps create the measured pair.](READING.md#when-the-test-supplies-the-answer) |

[Shuttle](../shuttle/README.md) gave the report the same fixed flight as the clock. Here light works on a slide and the slide works on later light. The solver still has a time. We give the apparatus its translating supports, ports, materials, two-component transducers, prepared sources, thresholds and one-use springs. The results are conditional on this apparatus. They establish no spacetime symmetry, gravitational dynamics or claim about a physical universe being simulated.

## Which questions came first?

The records below locate the proposals in the commit history. The [original question](PROTOCOL.md) contains the historical and technical references. Later designs respond to earlier results. Stiffness, resistance, fees, geometry and examples include choices made after exploration.

| Question | Proposal before its test | First implementation |
| --- | --- | --- |
| Can a report move its own path? | [Flight](PROTOCOL.md) · [5594a00](https://github.com/mila411/aether-architecture/commit/5594a00d14d25dd98389691a3b596c3056114f57) | [Fold](../../research/aether-reed/src/fold.rs) · [4ffba0b](https://github.com/mila411/aether-architecture/commit/4ffba0bcc6b392ba8018f93d1ca8ea4db77caff6) |
| Can a premature receipt supply the stroke? | [Return](RETURN.md) · [507739c](https://github.com/mila411/aether-architecture/commit/507739c2b6c80c35c787f1e3c24332379a4d492d) | [Shaft](../../research/aether-reed/src/contact.rs) · [346d2f7](https://github.com/mila411/aether-architecture/commit/346d2f75933ed4433460c13fe6c96ca80210cb86) |
| Can a change of resistance hide motion? | [Material](MATERIAL.md) · [97f8c7f](https://github.com/mila411/aether-architecture/commit/97f8c7f61dac288403f55652eb29ea7fa5675cef) | [Pressure](../../research/aether-reed/src/pressure.rs) · [d068aaa](https://github.com/mila411/aether-architecture/commit/d068aaaa37827286d315ae85fa97806835ec0646) |
| Can one paid discharge tilt a front? | [Aperture](APERTURE.md) · [bd6a2f8](https://github.com/mila411/aether-architecture/commit/bd6a2f869514ac5032350cce5f21de37e7542d5b) | [Transverse field](../../research/aether-reed/src/aperture.rs) · [f36eee4](https://github.com/mila411/aether-architecture/commit/f36eee49981cfe753f31d97172bbf389b63fef29) |

## Replay

Use the repository root with an installed stable Rust toolchain. The retained calculation used Rust 1.89.0 on arm64. All code in this construction forbids unsafe Rust. Its library dependencies are local paths. The offline room embeds the records it needs and reconstructs the spectrum in the browser. The dynamics run in Rust.

~~~sh
set -e
export CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1
cargo build --release --offline --locked -j 1 -p aether-ebb --bin ebb
cargo build --release --offline --locked -j 1 -p aether-reed --bin reed --example reed_measure --example reed_audit
bindir="${CARGO_TARGET_DIR:-target}/release"
bin="$bindir/reed"
out=$(mktemp -d)
~~~

Start with the two failures and the feedback machine. The lab view includes dates. The hand view reports guide positions. On the anonymous wire compare `closure` with `proof`.

~~~sh
for trial in empty loop quiet separate
do
  "$bin" lab "$trial" 2048
  "$bin" hand "$trial" right 3 128
  "$bin" wire "$trial" right closure 3 128 | "$bindir/ebb" standby 1
  "$bin" wire "$trial" right proof 3 128 | "$bindir/ebb" standby 1
done
"$bin" connect 0.00407 1024
~~~

Compare like hands at equal local positions. The final pipe spends half the report on an echo. The receiving process knows the hand and sees four readings per row between the marks. It gets no dates or drift. Its `incident` field still needs the upstream asymmetry to give a lag in the medium.

~~~sh
for hand in left right
do
  "$bin" window glass "$hand" 256 2048 > "$out/$hand.a"
  "$bin" window mask "$hand" 256 2048 > "$out/$hand.b"
  cmp "$out/$hand.a" "$out/$hand.b"
  "$bin" pressure motion "$hand" 8192 2048
  "$bin" pressure mask "$hand" 8192 2048
  "$bin" expose wrong "$hand" 8192 2048 | "$bin" read "$hand"
done
~~~

Generate the [17 tables](TABLES.md) in a fresh scratch directory. Each group is a separate run. The process group uses both binaries in the directory next to `examples`. The characteristic calculation and the second integration share the old bridge.

~~~sh
cargo test --release --offline --locked -j 1 -p aether-reed -p aether-shuttle -- --test-threads=1
for group in bench transfer optics heat probe processes aperture
do
  "$bindir/examples/reed_measure" "$group" "$out"
done
"$bindir/examples/reed_audit" > "$out/medium.csv"
for tool in check_reed reed_room
do
  rustc --edition 2021 -O -D warnings -C codegen-units=1 -C overflow-checks=yes "tools/$tool.rs" -o "$out/$tool"
done
"$out/check_reed" "$out"
"$out/reed_room"
~~~

The [checker](../../tools/check_reed.rs) compares **8,406 rows**, tests the energy and displacement accounts, checks the retained disagreements and projects the main angular moment again. The [room tool](../../tools/reed_room.rs) verifies the selections embedded from 14 of those tables. The optional `--write` mode refreshes the copy in the room from the checked-in CSVs.

[Experiment book](../../research/README.md) · [Evidence index](../README.md) · [Open questions](../../ROADMAP.md)
