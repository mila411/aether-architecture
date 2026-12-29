# Felt · Can forgetting leave a mark?

Construction 38 · [Open the observatory](https://mila411.github.io/aether-architecture/felt/#echo) · [Offline](index.html) · [Stage note](../notes/ETHER_FELT.md) · [Rust](../../research/aether-felt/) · [Previous · Tether](../tether/README.md)

At tick 891 the hand at B falls below its mark. At 2834 another hand, eight units of elastic line away, clears a mark of its own. The line takes 2,048 ticks to cross.

**The last wave that could have helped C read left while B still showed 3.2705 marks.**

One flash pays for a local impact at A. Two elastic spans carry it to B. There a hand moves against a sprung brake shoe. Only the shoe drives the line to C. All three instruments have mass, elasticity and friction. There is no event for the end of a wave.

## Six ways to look

| Experiment | What to change | What survives |
|---|---|---|
| [Self-return](index.html#echo) | Replace the distal material beyond the first 1/16 of the branch. Keep its total length. | B's own reflection turns a final 0.8594 marks into 1.0477. Replay just that reflection on an empty apparatus. No mass moves. |
| [Transfer](index.html#retreat) | Remove the wave sent while B loses its mark. Then isolate that wave instead. | The intact C stops at 1.1759. Removal leaves 0.0681. The isolated part alone leaves 1.0613 at a locally stationary C. |
| [Two worlds](index.html#fork) | Allow a weak packet to reach B after enough motion for C's first reading has already left. | B forgets in one world. C's entire sequence of three signs is identical. C's measured displacement distinguishes the worlds later. |
| [Two inputs](index.html#pair) | Move a packet along a rail before the stroke. Change its sign. | Neither input alone marks C. One combination leaves 1.1147 marks at rest. A later placement leaves 0.8677. |
| [In flight](index.html#future) | Bound future motion from the remaining energy in the apparatus. | The laboratory can sometimes bound a hand forever inside its blank band while the lines still carry a wave. |
| [Limits](index.html#limits) | Try 83 optical settings and four histories. | Seven of 332 comparisons certify retention by self-return. In 194 comparisons at least one static certificate is missing. |

These are different instruments using the same equations. The examples were chosen after exploration. [Search history](SEARCH.md) · [All measurements](TABLES.md)

## What broke

Tether used a precise distinction between a missing wave and an arbitrarily small one. On four paths and 320 actual strikes per path the new local mechanism never returned to its unstrained origin before the first wave came back. In 17 cases the two hands and their shoes could already be still together. Their strains remained.

A blank means the hand lies strictly between −1 and +1 marks. It might still be moving. At rest a blank can retain strain. A hand can even trace the same motion throughout two histories in which its shoe ends in different places. The experiments use this particular scale to define a memory.

## What works

Felt can leave a **signed joint record** at C. Its two inputs are a single stroke and motion already in flight. The body, the brake and the line do the comparison. There is no external reset, timer for admission, stored work counter or message announcing an erase. A routing attempt that requires the same device to direct a mark exclusively to either B or C failed across the tested choices. [Retention and limits](RETENTION.md) · [Transfer and false receipts](TRANSFER.md) · [Equations and bounds](MECHANISM.md)

## Start at the light source

Run from the repository root. Each command regenerates the original optical road. A mechanical tick is 1/256 time unit in these examples. Tick zero is the first paid impact.

~~~sh
cargo build --release --offline --locked -j 1 -p aether-felt
f=target/release/felt
"$f" run bare hold main
"$f" run bare echo main
"$f" run bare shed main
"$f" run bare shed omit
"$f" run bare shed strict
"$f" run bare fork main
"$f" run bare fork both
"$f" run bare pair both 32
~~~

Use `trace` in place of `run` for tick samples. `bare` means the old extra spring never existed on the optical road. The mechanical catches are present. [Small replay, full regeneration and independent checks](CHECKS.md)
