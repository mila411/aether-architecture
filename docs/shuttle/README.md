# Shuttle

**Who finished first?** · Construction 25 · [Open the observatory](https://mila411.github.io/aether-architecture/shuttle/) · [Offline](index.html) · [Field note](../notes/ETHER_SHUTTLE.md) · [Rust](../../research/aether-shuttle/)

The left operator remembers a stroke, a report, a tick and a return. So does the right operator. We changed which one finished first. Each operator received exactly the same file as before.

[Selvage](../selvage/README.md) had two bearings at a point. We have separated them. On each end a clock starts moving through a local impulse or an arrival. Bearings and shafts exchange real movements of the model. Light on the way to a receipt is already missing from a job. A single picture of both ends belongs to the laboratory.

| Experiment | What to try | Record |
| --- | --- | --- |
| [The two operators](index.html#race) | Keep both local records. Reveal the order in the medium. | [Separated mechanism](BRIDGE.md) |
| [Which clock?](index.html#clock) | Put the marks on the guide, then let the optical taps take more light. | [A missing fourth pitch](CLOCK.md) |
| [The price of a reply](index.html#work) | Give the receipt a larger share. Two completions can leave just one witness. | [A spring and two processes](SHUTTLE.md) |
| [The moving mirror](index.html#mirror) | Let the far end pay a different shaft with the same near light. | [Material imitations](ECHO.md) |
| [Place a stroke](index.html#order) | Give each end an extra position. Let one feel its own slide heat. | [Local reconstruction](HEAT.md) |
| [Ask for a tie](index.html#null) | Change the resolution of the medium independently of the reader's marks. | [One confident error](HEAT.md#too-close-to-call) |

This is a mechanical hypothesis for a medium with a preferred time. The clocks can agree on a conditional speed while remaining ignorant of their actual motion. Extra access to local dissipation can change the conclusion. The construction leaves a laboratory clock, constant support separation within each run, identical directional flights for several modes, calibrated transverse positions and ideal registers. It establishes no general Lorentz symmetry or theorem about nature.

## What we knew before each question

| Question | Committed proposal | Following calculation |
| --- | --- | --- |
| Split the contacts. Can they agree? | [First protocol](PROTOCOL.md) · [record](https://github.com/mila411/aether-architecture/commit/f3f69f40091e51a707248a4759ed984e0910bcbf) | [Clock](https://github.com/mila411/aether-architecture/commit/36bbbd85f75ed4d7ac6126abdcd723b2afbeadc5) · [Mirror](https://github.com/mila411/aether-architecture/commit/7309a397580225660cc745b91667f38b8d293786) · [Far tip](https://github.com/mila411/aether-architecture/commit/d4c7b68e148b716974392afec71a876608beb711) |
| Can two illuminated bearings imitate another platform? | [Optical brakes](BRAKES.md) · [record](https://github.com/mila411/aether-architecture/commit/3e21b5dff82900e910507657b6048e5e4cb82304) | [Bridge](https://github.com/mila411/aether-architecture/commit/a32b18bec5f8996887ee3ccdbcd3ec607e3d1321) · [Receipts](https://github.com/mila411/aether-architecture/commit/d260f8b3b6a98442f719e5ee1ac17dc814e03c53) |
| Can slide heat distinguish them? | [Local reader](LOCAL.md) · [record](https://github.com/mila411/aether-architecture/commit/449f701a8bf48a858cf1ecd8bf118f405ce62a56) | [Calorimetry](https://github.com/mila411/aether-architecture/commit/429bf0e84dd117ea3099d4a6e3d7b20008489e1f) · [First tables](https://github.com/mila411/aether-architecture/commit/7131ee7461e88dbf5293208ec7b99d81fe8fdd6f) |
| Can either end find a coincidence condition? | [One receipt](PAIR.md) · [record](https://github.com/mila411/aether-architecture/commit/7ddd1a1059b1610998f10e80a84019bb815b3eca) | [Reconstruction](https://github.com/mila411/aether-architecture/commit/e4d9b909ef53bb17cab1a964087a81e90f029754) · [Checks](https://github.com/mila411/aether-architecture/commit/fd62c26b2060295753b4fd26050efe00ca41e4a1) |
| What happens near the crossing? | [Selected challenge](NULL.md) · [record](https://github.com/mila411/aether-architecture/commit/926e8d3c277d2f80e7207fa00026891d3dd2e210) | [Retained error](https://github.com/mila411/aether-architecture/commit/98eaf083a2a866b08d867674c651e722e2b30d87) |

The initial proposal lists historical and technical references. Later proposals say which previous results prompted them. Prices, examples and screens are experimental choices. These are deterministic controls. Rows describe runs with related preparations.

## Run the experiment

Use the repository root and default Cargo target directory. All new Rust targets forbid unsafe code. The library reaches other research crates through local paths. The process check uses the existing Ebb standby. No registry package, account or network is required to run the locked experiment with an installed Rust toolchain.

~~~sh
export CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1
cargo build --release --offline --locked -j 1 -p aether-ebb --bin ebb
cargo build --release --offline --locked -j 1 -p aether-shuttle --bin shuttle --example shuttle_measure
cargo test --release --offline --locked -j 1 -p aether-shuttle -- --test-threads=1
bin=target/release/shuttle
sample=target/release/examples/shuttle_measure
out=$(mktemp -d)
~~~

Start with two local records. Compare **the same hand** between runs. Only `race` prints the laboratory launch and stroke dates. Keep the distinction between the commands that make a world and those that read its output.

~~~sh
for hand in left right
do
  "$bin" end "$hand" 0 3 > "$out/$hand.a"
  "$bin" end "$hand" .25 3 > "$out/$hand.b"
  cmp "$out/$hand.a" "$out/$hand.b"
  cat "$out/$hand.a"
  "$bin" marks "$hand" .25 .999 | "$bin" read .999
  "$bin" card "$hand" .15625 | "$bin" judge "$hand"
done
"$bin" race 0
"$bin" race .25
"$bin" stream return left .25 3 | target/release/ebb standby 1
"$bin" stream return left .25 4 | target/release/ebb standby 1
~~~

A divider uses either heat alone with its local positions, or heat and the clock together. `history` accepts platform speed, heat capture, ruler curvature and optionally report fee, angular marks per radian and solver cells per time unit. `judge` knows the local report split. It gets no platform speed, calibration answer, solver rate or time stamps. Compare the raw conditional estimate and the additional warning on thinning. The final command below reproduces the **wrong** stable sign.

~~~sh
"$bin" meter 0 two 4096 .9 0 | "$bin" weigh
tail -n +2 docs/shuttle/positions.csv | tr ',' ' ' | "$bin" weigh
"$bin" history .15625 .9 0 | "$bin" judge left
"$bin" history .15625 .9 0 .015625 8192 2048 | "$bin" judge left
"$bin" history 0 1 .005 | "$bin" judge left
"$bin" history .25 1 0 .027487 8192 1024 | "$bin" judge left .027487
~~~

Try the inherited sources, a restart from a dark slice and the separate retreating mirrors. Only one termination is installed per run.

~~~sh
"$bin" span free reversed 1 joined .75 .03125 128
"$bin" span free reversed 1 joined .75 .015625 128
"$bin" clock .25 .78
for action in keep reverse relight
do
  "$bin" dark "$action"
done
"$bin" probe layer .0078125 | "$bin" infer .0078125
for mirror in moving twin soft brake
do
  "$bin" ring "$mirror" | "$bin" infer .5
  "$bin" balance "$mirror" .5
  "$bin" tip "$mirror" | "$bin" far .5
  "$bin" joint "$mirror" ring 8
done
~~~

## Reproduce the archive

Run after the build above. The archive was generated with stable Rust 1.89.0 on arm64. The example emits one CSV at a time. `NA` is an absent reading or an inapplicable column. A timing column is for the auditor unless the experiment explicitly uses it. The two process modes compare actual native output with the library calls while running. No wall clock is used as a physical clock.

~~~sh
set -e
for table in rhythm marks glass echoes circuits adaptive pairing delivery tipping \
             races film boundaries decisions spans collapse dark copies thermal \
             positions thresholds order nulls
do
  "$sample" "$table" > "$out/$table.csv"
done
"$sample" native > "$out/native.csv"
"$sample" processes > "$out/processes.csv"
cmp "$out/native.csv" "$out/delivery.csv"
cmp "$out/processes.csv" "$out/decisions.csv"

for tool in check_shuttle shuttle_audit shuttle_room
do
  rustc --edition 2021 -O -C codegen-units=1 -C overflow-checks=yes \
    -D warnings "tools/$tool.rs" -o "$out/$tool"
done
"$out/check_shuttle" "$out"
"$out/shuttle_audit" "$out"
"$out/shuttle_room"
~~~

* [Archive checker](../../tools/check_shuttle.rs) compares 7,971 rows in 22 files with exact headers, dimensions, categorical and missing fields, plus absolute tolerances for floating-point values. It also checks energy, delay, local order and the retained errors. Thresholds and counts can expose arithmetic differences across platforms.
* [Independent numerical check](../../tools/shuttle_audit.rs) computes 240 clock marks through a positive series for cascaded exponential responses with explicit flight delays. The maximum position residual was 3.91 × 10⁻⁷. A separate fourth-order integrator interpolates the incoming field, resolves edges and compares twelve event and position quantities for seven velocities. The largest difference at n = 1,024 was 4.22 × 10⁻⁷ or less. It also checks eight near-tie fees at n = 4,096. It uses neither the workspace solver nor forcing read from CSV. These are numerical cross-checks of selected cases.
* [Room builder](../../tools/shuttle_room.rs) compares the offline room with the selected tables embedded in it. Call `"$out/shuttle_room" --write` only when intentionally refreshing the room from the repository archive. The room reads the records directly. The Rust code defines the dynamics.

[Roadmap](../../ROADMAP.md) · [All studies](../README.md) · [Experiment book](../../research/README.md)
