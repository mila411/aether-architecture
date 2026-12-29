# Witness · Can a lamp afford to know?

Construction 35 · [Open the instrument](https://mila411.github.io/aether-architecture/witness/#flight) · [Offline](index.html) · [Stage note](../notes/ETHER_WITNESS.md) · [Rust](../../research/aether-witness/) · [Previous · Harp](../harp/README.md)

An extra spring compressed at section 600. We took it away at 686. Its effects first reached the lamp at 1458. The lamp spent some of its rotation moving a pointer. The pointer hit the lower stop at 1797.

In a second world the spring arrived too late. The pointer hit the upper stop at 1665.

At 1956 the shafts, the returning pointers and both friction contacts were at rest in both worlds. The two different answers had already left.

## What the observer can reach

Each world starts with one flash. The returning light turns two pairs of rotors in the original lamp. A pointer with mass and a restoring spring bears on both. If the throw clears a lip, the pointer flies free. It can hit a roof or fall back onto the lip. The two impacts spend different amounts of energy. Only the lip sends a positive report of early compression.

The first instrument catches the pointer. A second moves its own roof. In a third the pointer falls back behind the lip, pressing two friction contacts into service during flight. Keep these three experiments separate.

| Question | Observation | Follow the evidence |
|---|---|---|
| Can motion pay for an answer? | At 64 sites per unit the four preparations reach the intended stops. On the first-only road the throw carries 0.000266822661. | [The differential](POINTER.md) · [Throw energies](throws.csv) |
| Does independent agreement survive a shared source? | Attach two identical pointers to an empty road. Each reports an earlier compression. Halve each load and both return to the correct stop. | [Share the lamp](index.html#load) · [Vary the load](sharing.csv) |
| Can the instrument move its own reference? | On the original 32 meshes an equally loaded parked roof passes 3. Coupling it to the carriage passes 27. Changes of emission or tap defeat the moving roof in all 36 tests. | [The carriage](CARRIAGE.md) · [All 83 settings](standards.csv) |
| Does erasure require interrupting the original signal? | The flight can engage the brake **after** the light has brought evidence back. At 64 the first two distinct contacts survive. The local difference then disappears for 18 sections. | [Follow the motion](index.html#flight) · [Check each section](guide.csv) |
| Does the past survive anywhere else? | Even with identical light at 1974, the bodies turn at different speeds. They still carry different axial recoil. Neither can lift the pointer again. | [Cross the returning light](RETURN.md#one-light-two-recoils) · [Four combinations](cross.csv) |
| Does a second report require a second job? | With free return and no brake, all 272 histories on the wide roads send one identical positive word each. At 64 the bare road sends it at 2138. | [Listen again](index.html#wire) · [What the pipe loses](RETURN.md#the-same-word-from-every-past) |

## One minute at the terminal

~~~sh
cargo build --release --offline --locked -p aether-witness -j 1
w=target/release/witness
"$w" wire once 48 64 rub
"$w" wire late 48 64 rub
"$w" wire bare 48 64 return
"$w" wire bare 48 64 twin | "$w" read
"$w" wire bare 48 64 halves | "$w" read
~~~

Expect a single `LIP`, a single `ROOF`, then `ROOF LIP ROOF ROOF ROOF` on separate lines. The last two pipes print two false `PRESS` words and none, respectively. The pipe receives no section numbers. The bench's cut at 48 bounds the run. Silence cannot identify a missing spring.

## How far the claim goes

The matching state includes the shafts, both rubbing hands, the pointer and its guide. It excludes the lamp's translation, heat, waves, the bench and any message already delivered. The apparatus has a moving part that can distinguish a past in specific preparations. Awareness here means an available mechanical distinction. No conclusion about consciousness, natural aether or quantum measurement follows.

[First protocol](PROTOCOL.md) · [First calibration](CALIBRATION.md) · [Carriage plan](CARRIAGE_PLAN.md) · [Second calibration](CARRIAGE_MARK.md) · [Flight test](FLIGHT_PLAN.md) · [19 tables](TABLES.md) · [Reproduce and audit](CHECKS.md)
