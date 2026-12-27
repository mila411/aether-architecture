# Keel · A memory in recoil

[Open the observatory](index.html) · [Research note](../notes/ETHER_KEEL.md) · [Protocol before the runs](PROTOCOL.md) · [Rust](../../research/aether-keel/src/lib.rs) · [24 tables](TABLES.md)

A hammer fires a ray away from a die. Launch recoil delivers a blow. The hammer lands back on its seat. The seat keeps travelling.

Set the initial distance to **111/64**. The returning ray drives a second blow. Change it to **112/64**. The ray misses its opportunity by 0.00047737 length units. The three axial energies printed by both experiments are identical. A clock would reveal the difference.

```sh
cargo build --release --locked --offline -j 1 -p aether-keel -p aether-ebb
k=target/release/keel
"$k" stroke free 1.734375
"$k" stroke free 1.75
"$k" stroke free 1.734375 light
"$k" stroke free 1.75 light
```

The last two commands each print `0.72 0.6604487859203452 0.3790452263378852` on the reference build. Try `stroke ghost 1.734375` and `stroke scheduled 1.75`. Both causal controls change the outcome. The first impact can bring the next opportunity forward. Letting the supports move can also take it away.

Let the [outgoing light return once more](CIRCUIT.md). The energies separate on the second lap. On the fourth the hammer, seat and die would have to interact together. We keep that case open.

## Two ways to use a dark interval

**A receipt fails.** At 128 strips per unit a hit and a miss give the same four optical channels throughout a short exposure. After the light has gone, a weak ray gains energy from a moving hammer. A carefully prepared miss can do this too. A live Ebb client can leave the rig with zero, one or two completed blows.

**A balance works.** Put a free reader between two copies. Two equal returns arriving at different times leave it at rest in a new position. Different returns can keep it moving in the same direction even if their arrival order reverses. A pilot ray can read the motion and changes it. The construction compares physical states. It has no register of jobs.

**The order can leave on light.** Launch both questions and both readout rays together. The [second pair](RELAY.md) can put the earlier arrival order back into the outgoing energies. In the middle of a write, two reflections can turn the reader around twice and leave no difference in the two energies.

| Instrument | Try this | Read |
|---|---|---|
| [Flight](index.html#flight) | Select 111/64, then 112/64, at Return | [Four moving bodies](FLIGHT.md) |
| [Reach](index.html#reach) | Compare Free, Old time and No-hit time | [Where the second stroke ends](FLIGHT.md#the-last-possible-return) |
| [Mirror](index.html#mirror) | At 112/64 increase the mass from 1 to 1.5 | [Which ray is delayed?](FLIGHT.md#the-next-ray) |
| [Orbit](index.html#orbit) | Choose Swap gaps on lap two. Follow the remote die for 32 laps | [A changing period](CIRCUIT.md) |
| [Twins](index.html#twins) | Increase 128 to 256, then choose Aligned miss | [What the ports forgot](MEMORY.md) |
| [Pulse](index.html#pulse) | At 16 move the end from −1 to −1.018 | [Light with no new lamp](MEMORY.md#the-unlit-encounter) |
| [Probe](index.html#probe) | At wait 0.5 compare Toward with Drift, then Aligned | [A false history](MEMORY.md#an-inverse-preparation) |
| [Balance](index.html#balance) | Choose Away twice and move one arm | [An order retained in position](BALANCE.md) |
| [Relay](index.html#relay) | Select Overlap at 1/48, then Straddle | [Four rays leave together](RELAY.md) |
| [Retry](index.html#retry) | Compare Away with Strong on Away | [Three processes](BALANCE.md#the-client) |

## Reproduction

Commands run from the repository root with the default Cargo target. Adjust `build` if `CARGO_TARGET_DIR` is set. Keel uses the standard library. Its sole development dependency is the previous in-tree Toll crate. Build the two executables above before measuring the process cases.

```sh
set -eu
cargo test --locked --offline -p aether-keel --all-targets -j 1 -- --test-threads=1
cargo clippy --locked --offline -p aether-keel --all-targets -j 1 -- -D warnings
cargo build --release --locked --offline -p aether-keel --examples -j 1
build=target/release/examples
out="$(mktemp -d)"
for group in memory flight reader processes
do
    "$build/keel_measure" "$group" "$out"
done
"$build/keel_audit" > "$out/audit.csv"
rustc --edition=2021 tools/check_keel.rs -o "$out/check"
"$out/check" "$out"
rustc --edition=2021 tools/keel_room.rs -o "$out/room"
"$out/room"
```

The first checker compares 9,709 data rows, then tests the interpretation on both sets. The second checks eighteen embedded extracts. The [offline room](index.html) uses those Rust records without running a second simulation. [Checks and model boundary](CHECKS.md) cover the independent integration and the cases where contact remains undefined.

[Previous construction · Toll](../toll/README.md) · [Observatory index](../index.html) · [Roadmap](../../ROADMAP.md)
