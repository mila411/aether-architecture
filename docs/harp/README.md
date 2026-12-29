# Harp · Who received the work?

Construction 34 · [Observe](https://mila411.github.io/aether-architecture/harp/#duet) · [Offline](index.html#duet) · [Field note](../notes/ETHER_HARP.md) · [Rust](../../research/aether-harp/) · [Previous · Coil](../coil/README.md)

The lamp fired once. A spring compressed at section 600. The last of the extra springs relaxed at 686. We took the extra springs away. At 1458 the returning light first differed from the light of a road with no extra springs. At 1495 the lamp reported the earlier press.

On a narrower road the spring still compressed at 600. The entire `beam` record at the lamp, all 1,156 bytes of it, was also available in a world that had never had the spring.

## Start here

Build from the repository root. Use the default Cargo target directory for these commands.

~~~sh
cargo build --release --offline --locked -p aether-harp -j 1
h=target/release/harp
"$h" run duet 10
"$h" run duet 10 64 both
"$h" run duet 10 64 q
"$h" bench wheels once 24 | "$h" compare
"$h" bench wheels late 48 | "$h" compare
"$h" wheels unguarded 48 16 | "$h" compare
~~~

The first run gains energy and presses a second spring. In the next run the strip **returns** energy and still presses it. In the third the press is missing at the cut. Let it run to 17. It was late. The [bench](SPLIT.md#one-road-at-a-time) lifts the slack springs in `once` and fits them after the opportunity in `late`. The three pipes give `PRESS`, silence and a false `PRESS`. No message travels back to the lamp except a fraction of the light it once launched.

`both` and `q` are laboratory changes to the signs of both coordinates or just the displacement at time 6. Every pair keeps exactly the same energy. The ordinary `duet` and `unguarded` runs use no intervention. Only the bench changes the springs in `once` and `late`. The lamp reader receives neither a date nor a record of the change.

## Replace the work outlet

[Coil](../coil/DARK.md) removed energy at a work port on two elastic skins. Here every site of that port holds a pair of finite masses. The pair can turn a first stroke into velocity or strain. It can also pay the skins back. The signed change of kinetic and potential energy follows from [the local contact law](MEDIUM.md). No stored count of deliveries, stop flag or work total appears in [the next step](../../research/aether-harp/src/lib.rs).

Keep four measurements separate.

| What was measured? | What the experiment allows |
|---|---|
| **Energy of the recipient** | On the same narrow road a period-eight spring holds 3.982 times the first payment after two strokes. A period-sixteen spring returns 99.983% of the first payment. [Compare the two](index.html#pair). |
| **State of the recipient** | A pair can settle in a different well by giving energy back. In a controlled real continuation one pair can give back all of it and rest in either well for different material settings. Its neighbour still holds energy. [Read the conditions](REST.md). |
| **Action in the recipient** | Two individually insufficient drives can press an extra spring. Changing the signs of the stored motion gives [all four combinations](TURN.md) of a net gain or loss and a press or no press by time 10. |
| **Evidence at the source** | The original display can report a spring fitted too late for the operation. [Two pairs of rotors](SPLIT.md) recover the early press on 29 of 32 nominal grids. All 18 changes of intercepted fraction defeat that calibration. |

## Seven views of a single emission

| In the observatory | Try this |
|---|---|
| [Work](index.html#pair) | Change the period, keep the optical road. Turn over the same extension at unchanged energy. [Prediction](FROZEN.md) · [Spectrum](SPECTRUM.md) · [Which path carried the difference?](CONE.md) · [Phase](PHASE.md) |
| [Memory](index.html#wells) | Follow the catch through a later release. [One bit with a lifetime](WELLS.md) |
| [Atlas](index.html#map) | Pick a spring in the 210,881-point map. [Eight-site reduction](WINDOW.md) · [Local rest](REST.md) |
| [Two springs](index.html#duet) | Watch the first selected pair coast for 37 sections before touching its stop. [Four interventions](DUET.md) |
| [Signs](index.html#turn) | Reverse both coordinates, then just the extension at 7. [A local gain inside a refund](TURN.md) |
| [Lamp](index.html#lamp) | Remove the spring after one engagement or install it later. [Inference](PORT.md) · [Scale](SCALE.md) · [A real optical consequence](PAD.md) · [A spin threshold](BALANCE.md) |
| [Rotors](index.html#wheels) | Try the first-only history at 64, then change just the tap by 0.01%. [How to keep an internal reference](SPLIT.md) |

The masses, elastic law, initial illumination, optical geometry, numerical step and detector mechanics are supplied. A rotor can coast indefinitely and the display costs nothing. There is no proof of perfect delivery, complete erasure of the medium or an aether in nature.

[Initial plan](PROTOCOL.md) · [All 40 tables](TABLES.md) · [Reproduction and GPU cross-checks](CHECKS.md) · [Open questions](../../ROADMAP.md)
