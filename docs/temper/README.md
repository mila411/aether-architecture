# Temper · The work of letting go

Construction 42 · [Open the observatory](https://mila411.github.io/aether-architecture/temper/#unwind) · [Offline](index.html) · [Research note](../notes/ETHER_TEMPER.md) · [Rust](../../research/aether-temper/) · [Previous · Lamella](../lamella/README.md)

**At step 25,498 a hand recovers a mark. The wave arriving then left a different surface at 21,402. That surface lost its own offset mark at 22,566.**

When the negative hand mark came back at B, the positive offset at A had already gone blank. The wave left while A still held that mark.

## Take away the permanent grip

[Lamella](../lamella/README.md) lets a contact bend before gross sliding. Under a small force it can keep an offset forever. Let it rearrange under that force. Give its skin and backing finite heat capacities. Let a hot contact flow faster and yield sooner. Charge every wave to a moving pair.

Here a hand is a relative displacement. The contact offset subtracts the elastic stretch. A mark is a magnitude of at least one in either coordinate, scored separately. Recovery requires an intervening blank and the original sign. A head never reads this definition.

| Question | Observation |
|---|---|
| Can the load consume its own record? | [An initially balanced contact](SEARCH.md) loses both marks without gross sliding. Arresting sub-yield flow keeps the offset. With no restoring load an impression can remain after stress has relaxed. |
| Can another head recover without new light? | [Start with one velocity and empty arms](DEPARTURE.md). A's positive offset shrinks. Only the flowing history restores B's earlier **negative** hand and offset before time 28. |
| Can the same effect prevent a return? | [Match the split at time 4](index.html#returns) and change the centre spring and rate. In `stop` only the copy without further A flow restores both marks. |
| What does the heat remember? | [Keep only B's heat](index.html#heat). At flight 64 it makes a later write possible. Reversing the original sign gives precisely the same positive write. |
| Can a device use this? | [Load both ends](index.html#balance). After the end marks fade, a signed central displacement records whether the two inputs were opposed. |
| Does restoration imply permanence? | [Lengthen one empty path](BALANCE.md#identical-evidence-different-commitments). Through both returns every B state, incident sample and work increment agrees. One centre keeps the mark. The other must lose it. |

## Run it

~~~sh
cargo build --release --offline --locked -j 1 -p aether-temper
t=target/release/temper
"$t" case unwind 16
"$t" case unwind 16 96
"$t" case stop 16
"$t" demo
"$t" balance -1 1 0 16 128 near
"$t" balance -1 1 0 16 128 far
~~~

`case` runs two histories. The free experiment receives no change after preparation. In a full copy the laboratory suppresses sub-yield flow at A after the specified split. It retains the moving masses, every thermal coordinate and every wave already in flight. `demo` compares an initially loaded A with a stopped-flow copy before a self-echo can arrive. `balance` sets the two end positions in multiples of four and selects the initial centre kick. `trace 8 3 4 6 live` prints every step of the loaded test. Use `--help` for other preparations.

## What the band can change

A pulse at C, two empty paths and no preload give [the central example](index.html#unwind). At mesh 16 a free B reaches 1.050992 along its original sign after changed input can arrive. Its stopped-flow twin reaches 0.880564. The two returning components left A during negative creep, while A was still above +1. A copy arrested only after the loss is too late. Through time 96 the stopped copy has also written, in the **opposite** sign. The short comparison cannot stand for the entire future.

The [scale test](scale.csv) reclassifies one unchanged pair of trajectories per mesh at 81 thresholds from 0.800 to 1.200 in increments of 0.005. At **32 tested thresholds from 0.885 through 1.040** all seven meshes retain the ordered return. Both B coordinates must recover their original negative sign after a blank, both crossing samples must have left after the split and before A lost the chosen mark, and the twin must have no second entry. At level 1, the late copy preserves both return dates on all meshes. These discrete tests do not establish every intermediate value.

## What remains in the medium

The [integrated strain](BUDGET.md) ties the two delay lines to all three displacements. A single initial impulse has zero strain charge, so the two mechanical returns above are transient. A charged preparation can leave a permanent relation. The [two-ended prediction](PAIR.md) and its [test](BALANCE.md) spend the records at A and C to make this visible at B. Even a thermal reader cannot always reconstruct a [source](ORIGIN.md) from its own reaction.

This is a dimensionless hypothesis about a constructed light-bearing medium. The earlier optical preparation supplies the speed scale. The waves examined here are the mechanical consequences. No new light arrives. Topology, material, orientation, integration step, load preparation and the laboratory's reading bands are supplied. There is no claim about a physical aether, cognition or reliable message delivery.

[Protocol](PROTOCOL.md) · [Equations and sources](MECHANISM.md) · [Failures and controls](SEARCH.md) · [Future bounds](BUDGET.md) · [26 tables](TABLES.md) · [Reproduction](CHECKS.md)
