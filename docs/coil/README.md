# Coil · One light, two strokes

Construction 33 · [Interactive experiment](https://mila411.github.io/aether-architecture/coil/#ring) · [Offline copy](index.html) · [Field note](../notes/ETHER_COIL.md) · [Rust](../../research/aether-coil/) · [Drum](../drum/README.md)

The last of the light leaves at $10.015625$. At $12.25$ a strip in the dark does work. At $20.25$ it does exactly the same amount of work, in the same direction. This time the left half of the strip does what the right half did before.

Give the light to a waiting client. All 18,564 bytes are also available from a machine with its load removed.

## Try the instrument

From the repository root, with the default Cargo target directory, run

```sh
cargo build --release --offline --locked -j 1 -p aether-coil
c=target/release/coil
"$c" run pair 24
"$c" run pair 24 64 bare
"$c" light pair 24 | "$c" wait
"$c" light pair 24 64 bare | "$c" wait
"$c" strip loop 19 | "$c" dial
```

The first two reports give two completed strokes and none. Both pipes carrying light give `WAKE`. The last pipe carries only mechanical transfers and pauses. It reads `4.001533611` for a resting optical interval of four. Change `loop` to `pair` and the cut to 24. Both impulses have the same sign, so the dial prints `UNREADABLE`.

The cut is a stop for the laboratory. Nothing in the [medium's next step](../../research/aether-coil/src/lib.rs) takes a date, a record of work, a new light or even a count of visits. A branch that collects an in-flight field is an explicit control. It never supplies a replacement.

## Follow the same initial light

A sheet with optical energy $1/4$ fills the entrance of one reflecting face. It takes time to turn. On departure the light can pull two guides apart as it travels from one face to the other. Elastic motion takes the two arcs of a ring. Only that motion can operate the strip. [The equations](MEDIUM.md) specify what gets to move and which distances the model still prescribes.

| Command after `coil` | Question | At 64 sites per unit |
|---|---|---|
| `run first 11 64 bare` | What did the first face lose? | $0.00384655$ stays on the skins. |
| `run far 11 64 bare` | Can that light take it back? | 99.998863% comes back at the opposite face. The two bends keep $0.000118286$. |
| `run loop 35` | Who asks for another try? | Nine optical visits and six work episodes at the same strip. The impulses alternate. |
| `run pair 40` | Can the return shut itself off? | The third reflection misses the entrance. Two equal strokes follow. The subsequent free orbit is quiet at the load. |
| `run edge 40` | What if the load takes less? | Four strokes by the cut. The same amount of light has escaped. |
| `run tap-0.14 19` | Does a receipt cost a stroke? | Two remain at this cut. At 32 sites per unit only one remains. |

The road, opening and resistance differ between preparations. There is one initial optical field in **each**. The aperture was introduced after an experiment with a collector. The stronger load was selected after looking at the first measurements. The [original prediction](PROTOCOL.md) and the [follow-up plan](APERTURE.md) are separate records.

## What can fail?

* **Erasure.** The steering impulse puts a positive lower bound on the motion left in the skins on the first full return from rest. [Miss by one cell](RETURN.md) and the remaining energy can grow more than five hundredfold. Allowing the ends to move changes the predicted sign of one weak correction. A coarse grid can get the sign wrong.
* **A receipt.** The strip can do its work after the last possible report has gone. [Two native readers](READERS.md) get different rights to the same experiment. Diverting enough light for an earlier report can suppress later work.
* **Counting.** The [two-stroke machine](DARK.md) depends on a real pause and the symmetry of the pressure. The weak load permits an [exact continuation](TAIL.md) from a saved section with infinitely many shrinking transfers. The same saved numbers can fall silent in binary64. On another grid a repeated state can even report work that never changed a stored bit.

The ring, the source profile, the orientation of the turns, the common integration step and the non-radiating extraction of work remain part of the construction. An episode is a laboratory reading of mechanical power. Equating two such readings with execution of the same request is an interpretation an application might make. The medium has no request to compare.

## Reproduction

The [verification guide](CHECKS.md) separates a quick archive check from a full numerical run. The [index of 30 tables](TABLES.md) gives units and conventions for 16,552 records. The [observatory](index.html#pair) embeds measured sections, including a full map of both payments. It runs without a network connection.

[Earlier experiment](../drum/README.md) · [Research index](../../research/README.md) · [Open questions](../../ROADMAP.md)
