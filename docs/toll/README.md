# Toll · What remembers a blow?

[Construction 29](../notes/ETHER_TOLL.md) · [Open the observatory](https://mila411.github.io/aether-architecture/toll/#twins) · [Offline room](index.html) · [Previous · Chime](../chime/README.md)

A mass strikes a die, comes to rest and strikes again. In another world it misses, comes to rest and strikes for the first time. The final blows occur at **4.012428585431**. They carry exactly the same energy. A listener recording **both directions on both guides from the beginning** gets identical light in all 16,384 strips.

The first impact fits inside a single optical strip. Double the optical resolution and the histories separate. [Change the aperture](index.html#twins) or [inspect the comparison](TWINS.md).

## Try it with three commands

From the repository root, using the default Cargo target directory. The research stack has only local Rust dependencies. The optional Ebb process below uses a pipe.

```sh
cargo build --release --offline --locked -j 1 -p aether-toll -p aether-ebb --bins
target/release/toll twin toward 128 blows
target/release/toll twin away 128 blows
```

Only the first stream contains the early stroke. Switch `blows` to `light` to inspect the identical streams. A [short comparison with cmp](TWINS.md#compare-the-pipes) checks every row.

## Take the counter away

Chime had an integral of work that could outlive the material doing it. Toll gives a striker only position and velocity. It transfers kinetic energy at an actual impact. Neither the number of strokes, nor a receipt, nor a timer survives in the body. The simulation can still carry motion on a road.

```sh
t=target/release/toll
"$t" run repeat 2048
"$t" run dump 2048
"$t" retry together 2048 4
"$t" retry opposed 2048 4
```

**Failure.** One exposure strikes at **0.193834**, the mass returns to its seat at **2.292328**, and the light drives it again at **4.204014**. Even the light emitted strictly before the first impact can do this. Draining the guide removes the second strike. In a separate open trial a late service receives the same light after success as after a miss. It pays for a retry in both worlds, leaving two useful strokes in one and one in the other.

**Construction.** A fixed guide keeps a travelling wave under the force required to move a seated mass. Send a question down a longer path. Its offset selects which of three equal-power pasts can produce a new stroke. Ask more gently and even a reading that never reaches the die moves the most sensitive time to ask. In an empty guide two individually unsuccessful questions can make a stroke together.

```sh
"$t" launch -+ 8.65625 2048 | "$t" field 2048 | "$t" arrest
"$t" touch ++ 2048 0 0.625 | "$t" feel
"$t" touch ++ 2048 32 0.625 | "$t" feel
```

The outputs are `edge`, silence and two lines of `motion`. One weak pulse can make the listener respond twice without a blow. A single local signature never establishes what a distant recipient used the energy for. A recipe that works for the three preparations loses seven of 29 true hits under a wider test.

## Notebook

| Question | Experiment | Detail |
|---|---|---|
| What was fixed before the trials? | [Protocol](PROTOCOL.md) | [Research note](../notes/ETHER_TOLL.md) |
| Can the same light strike again? | [Return](index.html#return) | [Derivation and accounts](MECHANICS.md) |
| Can an early witness distinguish a success? | [Witness](index.html#witness) | [Late retry and false evidence](WITNESS.md) |
| Can every optical sample agree? | [Twins](index.html#twins) | [The missing ordinal](TWINS.md) |
| How long does a past remain readable? | [Cavity](index.html#cavity) | [An idle orbit and its leakage](CAVITY.md#a-silent-orbit) |
| Can light choose a particular past? | [Readout](index.html#toll) | [Which queries work?](CAVITY.md#how-much-is-the-alphabet-doing) |
| What happens after many weak reads? | [Wear](index.html#wear) | [A change of sensitivity](CAVITY.md#a-weak-read-changes-the-best-time-to-read) |
| Can asking twice do the job? | [Questions](index.html#questions) | [A pair in an empty guide](CAVITY.md#a-question-can-write-its-own-evidence) |
| Can a missed signal cause physical work? | [Alarm](index.html#alarm) | [Inhibition](MECHANICS.md#a-use-for-the-missing-count) |
| How was this checked? | [Second integrator](CHECKS.md) | [27 tables](TABLES.md) · [Source](../../research/aether-toll/src/lib.rs) |

## Reproduction

The tables use 2,048 optical strips per unit unless a different resolution is indicated. The HTML room embeds extracts, displays them offline and runs no simulation. Rebuild the two binaries above before generating the process records. Run from the repository root with a fresh output directory. Adjust `build` for a custom Cargo target directory.

```sh
set -eu
cargo test --release --locked --offline -p aether-toll --all-targets -j 1 -- --test-threads=1
cargo build --release --locked --offline -p aether-toll --examples -j 1
build=target/release/examples
out="$(mktemp -d)"
for group in evidence returns memory weak search processes
do
    "$build/toll_measure" "$group" "$out"
done
"$build/toll_audit" > "$out/audit.csv"
"$build/toll_audit" weak > "$out/weak-audit.csv"
"$build/toll_audit" twins > "$out/twins.csv"
rustc --edition 2021 tools/check_toll.rs -o "$out/check"
"$out/check" "$out"
rustc --edition 2021 tools/toll_room.rs -o "$out/room"
"$out/room"
```

The checker compares **25,908** rows and tests the balances and comparisons. The second verifier reads the HTML and the committed CSVs. Only its explicit `--write` mode replaces the embedded records.
