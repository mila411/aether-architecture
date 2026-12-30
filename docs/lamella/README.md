# Lamella · What moves before a slip?

Construction 41 · [Open the observatory](https://mila411.github.io/aether-architecture/lamella/#return) · [Offline](index.html) · [Research note](../notes/ETHER_LAMELLA.md) · [Rust](../../research/aether-lamella/) · [Previous · Stylus](../stylus/README.md)

**A hand returns for nineteen steps. Let a pair of distant masses move, and all nineteen disappear. Soften the contact and the act of looking can bring a hand back.**

Both hands end blank. The receiver keeps an impression. In both examples its final sign is the opposite of the sign it wrote first.

## Start at the support

In [Stylus](../stylus/RING.md), a weaker third strike broke the equality of two hands. Both readers stayed still under different forces. The laboratory could inspect the forces for free. Nothing inside that experiment had spent them.

Now give the surface itself inertia. Cut a layer S out of the reader D. Tie it back with a spring and a viscous bond. Let it bend against a moving foot P. Below a force cap, the elastic strain changes while the plastic offset stays fixed. Connect each of two such surfaces to travelling strands. At the other end let a pair of masses move under the difference. Any reading has to take work and send back a wave.

| Question | What the experiment found |
|---|---|
| Can a force difference leave a record before sliding? | [Yes on matched arms](index.html#skin). In `clear`, neither observed surface slides, yet the remote pad yields at step 6,852. |
| Does the act change a recovery? | [In both directions](REACTION.md). An elastic receiver with no permanent imprint can still prevent or induce a return. |
| Can changing only the shear stiffness reverse the effect? | [Yes on the four finest meshes](SEARCH.md). The locked and movable comparisons agree on every earlier hand entry and loss within each pair. |
| Does the record identify its owner? | [Two different owners can leave the same record](MIRROR.md). Exchanging the stations and reversing the strikes preserves the whole receiver motion. |
| Can the instrument invent the difference? | [All 30 mismatched controls do](index.html#mirror). Even three equal strikes can write before a different return could arrive. |
| What survives? | [The budget can protect the last sign](BOUND.md). On the two selected materials a sign outlasts the hand that supplied it. |

## Run the experiment

~~~sh
cargo build --release --offline --locked -p aether-lamella -j 1
l=target/release/lamella
"$l" demo
"$l" run clear 4
"$l" run firm 16
"$l" run soft 16
"$l" run soft 16 reverse swap
"$l" run soft 16 equal skew
"$l" run firm 16 mixed elastic
~~~

`run` compares two independent worlds with identical initial data. The locked pair reflects fully. The live pair takes work and returns a changed wave. Dates count updates from one. Zero means an event was absent through the end. Use `trace live firm 16` or `trace fixed firm 16` for every step in raw units. The [reproduction guide](CHECKS.md) explains how to compare the two copies against the archive.

## What was supplied

The old optical preparations supply the initial velocities. Only the mechanical consequences travel after that. The chamber gives the stations their topology, matched arms, orientation, constitutive laws and common integration step. A “memory” is entry into an externally defined displacement band of magnitude at least $\theta=10^{-5}$. A paid record is an actual plastic displacement of the receiving pad, however small. The cost of a further instrument to read that displacement is still open.

This is a computational model of a hypothetical medium. It makes no claim about a physical aether, quantum measurement or a protocol guarantee.

[Protocol](PROTOCOL.md) · [Layer mechanics](MECHANISM.md) · [Receiver and delay](BRIDGE.md) · [Crossings](REACTION.md) · [Symmetry](MIRROR.md) · [Search](SEARCH.md) · [Future travel](BOUND.md) · [Data dictionary](TABLES.md) · [Checks](CHECKS.md)
