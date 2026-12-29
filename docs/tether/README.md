# Tether · Can the path remember?

Construction 37 · [Open the observatory](https://mila411.github.io/aether-architecture/tether/#path) · [Offline](index.html) · [Stage note](../notes/ETHER_TETHER.md) · [Rust](../../research/aether-tether/) · [Previous · Reprise](../reprise/README.md)

At 1956 the observer has stopped. The mass it moved has stopped too. At 1965.75 the observer recalls an early compression of a spring that is long gone.

**The answer is right. The pointer clears the mark 63.5 sections before any signal from the recipient could reach it.**

## Follow the answer

1. [Wait at 1956](index.html#path). The two shafts, pointer, rubbing hands, striker and far mass are at rest. The string is moving. Erase its motion on a copy and the pointer stays still. Reverse the motion at equal energy and the reading reverses.
2. Choose **Pure**. Remove the reflecting join and let only the motion of the mass generate a return. This time the mass did send the answer. The pointer gives the wrong first sign.
3. [Separate two memories](index.html#mix). On a road that never contained the extra spring, preserve the wave everywhere. Neither end alone can bring the pointer to the upper mark. Together they do.
4. [Exchange recipients](index.html#exchange) between that bare road and a road fitted too late for early compression. Neither experienced the event. Change only the time of the exchange. A blank becomes a positive reading. Try a smaller time step at the boundary.
5. [Change both ages](index.html#ages). Neither unaltered pointer reaches the upper mark in the new experiment. Exchange the two recipients at matching dates and the bare pointer stays blank. Take the two copies at different dates and it reports early compression. [What the lab supplied](INTERFERENCE.md#a-mark-that-neither-original-made)
6. [Look for a common rest](index.html#atlas). The design gets the four signs right on six of 83 optical settings. None can first give the observers a shared rest before anyone hears back, then a correct reading together before the next light.

“Recall” here is work done on a previously seated pointer that recovers a distinguishable reading. The laboratory can check the optical past, observe both ends and make copies. The apparatus has access to none of those records. A false past is a false report on a calibrated scale. The full trajectories can differ.

## What survived

| Test | Result | Evidence |
|---|---|---|
| Motion with nowhere left to live in the two bodies | In 288 of 320 paid histories on the design string a mark clears while the recipient remains at rest after joint rest. Of those, 196 also satisfy the input, sign and dark interval requirements. | [Follow the energy](PATH.md) |
| Origin of a return | A reflection at the join and a shorter string with a restrained end can give identical motion at the pointer. | [Two indistinguishable loads](PATH.md#two-indistinguishable-loads) |
| The old construction | With the prescribed fixed delay the earliest strike needs more time than the latest strike can afford. | [Bound](PATH.md#the-delay-that-cannot-fit) |
| A false first mark | In one instrument genuine early compression and the complete absence of the spring give the same first sign. In a second test the two bodies have different histories. | [Interference](INTERFERENCE.md) |
| A later failure of addition | Equal transit times expose a change at a seat. It takes one further transit for the pointer to reveal the change. | [Timing control](INTERFERENCE.md#when-addition-really-fails) |

## Make a fresh road

Run at the repository root. Each command emits once. The experiments use Rust, local source and the standard library.

~~~sh
cargo build --release --offline --locked -p aether-tether -j 1
t=target/release/tether
"$t" run once echo
"$t" run once sink
"$t" run once short
"$t" run once pure
"$t" run bare duet
"$t" run once cross
"$t" run bare cross
"$t" run bare phase
"$t" run late phase
~~~

The CLI prints the **first** occurrence of each named event. The last two commands show the originals before any exchange. Run `cargo test --release --offline --locked -j 1 -p aether-tether --test phase` for the exchange and its controls. Use `trace` in place of `run` for every whole section. For example, `"$t" trace late echo 64 4` uses 64 optical sections per unit time and four mechanical steps per section. To reproduce the interventions and inspect the evidence without a fresh simulation, see [Checks](CHECKS.md).

[Original plan](PROTOCOL.md) · [Selection and follow-ups](SEARCH.md) · [Mechanism](MECHANISM.md) · [Table guide](TABLES.md) · [Where to go next](../../ROADMAP.md)
