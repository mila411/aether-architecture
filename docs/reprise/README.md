# Reprise · Whose past comes back?

Construction 36 · [Open the instrument](https://mila411.github.io/aether-architecture/reprise/#return) · [Offline](index.html) · [Stage note](../notes/ETHER_REPRISE.md) · [Rust](../../research/aether-reprise/) · [Previous · Witness](../witness/README.md)

Two observers have forgotten different things. Their pointers are seated. Their shafts and the hands that stopped them are still. Exchange the little masses they struck a moment ago.

**Each observer now recalls the other's past.**

The exchange is a laboratory control. On the ordinary road nobody touches either apparatus after the first strike. A spring simply brings a mass back to its starting point. It finds the observer there.

## Follow one pulse

1. [Watch the return](index.html#return). In one copy of the optical road an extra spring compressed early and was removed. In another it was fitted late. The lamp emits once in each. The returning light moves a pointer. The pointer hits a mass that never saw the light.
2. From 1956 through 1963 all eight local coordinates of the two observers are exactly zero. Both recipients are moving. By 1967 the pointers have opposite displacements beyond a clearance of $10^{-5}$. The next light reaches the lamps at 1974.
3. [Swap the masses](index.html#swap) at 1956 on copies of these worlds. The signs follow the transplanted motion. Reverse it without changing its energy and the signs reverse. Disconnect the return and neither pointer moves during the gap.
4. [Leave a mark](index.html#mark). A little dry friction can keep a trace on the mass that just gave the motion back. Change its mass from 0.999 to 1.001. The mark changes sign while the answer stays the same.
5. [Listen for repeats](index.html#events). Double the mass. Now every one of 320 paid histories produces the same three signs by time 48, even where the spring never existed.

“Recall” means that an observer which previously paid for a distinction, then lost it in a specified local state, receives work and recovers a readable sign. The bench identifies the early compression. The mechanism knows no dates or history labels. Lamp translation, heat and other parts of the world still differ.

## What survives each test

| Question | Finding | Evidence |
|---|---|---|
| Can a recipient keep a past it did not experience? | With sufficient friction all 320 paid recipients retain nonzero static deformation. They send nothing back. | [A fixed mark](RESIDUE.md#keep-the-first-blow) |
| Can it move a resting observer again? | A hardening spring returns two unequal blows inside one dark gap. A linear spring misses the joint window. | [Flight integral and controls](RETURN.md) · [Trace](trace.csv) |
| Can both retain a legible record? | At 64, 50 of 84 combinations give four fixed marks after four clean returns. None clears the old scale on all four. The weak copy is bounded even between trials. | [Why there is a limit](RESIDUE.md#a-limit-between-the-samples) |
| Does returning the observation establish its truth? | At unit mass all 320 paid reports come back with the expected reversal. This includes 97 mistaken reports. | [Atlas](index.html#atlas) · [Windows](windows.csv) |
| Is the first answer also the last? | At half mass there are nine successful four-history first readings and three replies per charged road. At double mass every sign sequence is − + −. | [Exchanges](RETURN.md#the-same-expense-can-erase-the-difference) · [Contacts](contacts.csv) |

## Run a fresh road

~~~sh
cargo build --release --offline --locked -p aether-reprise -j 1
r=target/release/reprise
"$r" run once recall 64 48
"$r" run late recall 64 48
"$r" run once keep 64 48
"$r" run once flip 64 48
"$r" run bare heavy 64 48
~~~

The first two motions come back at sections 1963.488 and 1964.123. The next two return with the same sign and leave opposite offsets. The last road has no extra spring. It drives the pointer first in the negative direction, then positive, then negative again. Each stroke transfers energy to the pointer.

### Read the construction

[Initial plan](PROTOCOL.md) · [The contacts and their cost](MECHANISM.md) · [Return and repetition](RETURN.md) · [Follow-up plan](RESIDUE_PLAN.md) · [Residue and bound](RESIDUE.md) · [All seven tables](TABLES.md) · [Reproduction](CHECKS.md)

The new recipient replaces the wire of [Witness](../witness/RETURN.md). It still relies on an ideal fork that joins two separated stops to one mass and brings it back to the right seat. The apparatus can lose its past locally. It has been given an excellent way home.
