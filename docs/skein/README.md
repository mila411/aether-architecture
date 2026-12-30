# Skein · What stays between two blank contacts?

**Construction 43** · [Open the observatory](https://mila411.github.io/aether-architecture/skein/#press) · [Offline room](index.html) · [Stage note](../notes/ETHER_SKEIN.md) · [Rust](../../research/aether-skein/) · [Reproduce](CHECKS.md)

Prepare two ends of the same medium. Give each the same amount of energy. Let both forget. A third contact in the middle receives one push. In one history it slides, in the other it holds. Exchange the material of the third contact and the verdict reverses. Ask twice and either both slide or both hold.

The old [Temper](../temper/README.md) comparison needed both arms to keep their elastic strain. Here each piece of the arm can creep, relax its stress and warm up. The experiment separates **the life of a mechanical mark**, **the life of a relation between two preparations** and **the evidence available at one hand**.

## Make the comparison

~~~
 A       3 units       B       3 units       C
 o ═══════════════════ o ═══════════════════ o
 input               reader                input
 −4                    0                   −4 or +4
~~~

The two inputs cost 20 together. A contact is marked when the magnitude of either the hand displacement $y$ or the internal offset $p=y-e$ reaches 1. We record both separately. A bound from the remaining mechanical energy can exclude both marks at all three contacts for **every** later step without a new input. This leaves room for a temperature pattern or small motion. The medium carries no flags for marks or answers, no past label and no running integral of creep.

* **Let one arm go.** With ordinary springs, positive drag and fixed transit, even a single arm that relaxes throughout is enough for eventual loss of the old mechanical comparison on a finite mesh. In the release screen, all 864 trials with two relaxing arms passed the future-blank test by time 64. At a much slower rate, a separate experiment supports more than 2.6 million additional units of retention from one checkpoint. That number comes from a bound. [Read the argument and its limits.](BOUND.md)
* **Keep the shape of the heat.** At 64 remove all motion, contact heat and elastic strain. Reduce the heat of each arm to 1.375 without flattening the profile. At mesh 32 the same impulse gives peak offsets of **0.984347** for aligned ends and **1.030168** for opposed ends. Spread the heat evenly and both give **1.022990**. Resetting a world is a laboratory control. [Inspect the thermal interventions.](THERMAL.md)
* **Give the output a price.** In a separate intact chamber the centre has mass 8 and can slide. In all 224 intact reads, the slide follows the polarity set by the material. In 112 of those cases the same material is present throughout. An untouched twin can still tell the histories apart at time 128. A twin read at 64 loses this distinction by its second read at 128. The dry work can still differ. The empty preparation can imitate an aligned pair. [Try the press, its failed designs and its adjustment window.](PRESS.md)
* **Keep only what the observer sees.** A softening contact and a changing transit time can give indistinguishable hand records to numerical precision for a finite window when the incoming wave is unknown. At mesh 4 the hands agree through 512 steps even though one offset crosses its mark and the other stays below. They separate on step 513. The incoming field was deliberately prepared and its cost matched. Access to elastic strain supplies a second measurement. [Compare the two causes.](OBSERVER.md)

## Eight ways into the same records

| View | Try this |
|---|---|
| [Read](index.html#press) | Switch between Mild and Strong on copies of the same warmed world. |
| [Repeat](index.html#twice) | Compare an earlier read with waiting. Exchange the temperatures of the paths and heads. |
| [Heat](index.html#heat) | Keep the same total heat and replace Level with Flat. Raise the impulse. |
| [Forgetting](index.html#forget) | Start with ideal arms and add a fixed rate, then thermal acceleration. |
| [Lifetime](index.html#life) | Reduce the rate on just one arm. Separate a guaranteed interval from a measured departure. |
| [Observer](index.html#sight) | Follow the hand to the end of the match. Open the elastic coordinate. |
| [Mesh](index.html#grain) | Compare immediate and delayed changes in transit as resolution increases. |
| [Margin](index.html#margin) | Change the cold cap and the work of a probe. Look for agreement across four grids. |

The room replays selected records from the [tables](TABLES.md). For a fresh run, use the repository root with the standard Rust toolchain. The experiment has only local crate dependencies. Each line below is a separate command.

~~~sh
cargo build --release --offline --locked -j 1 -p aether-skein
s="${CARGO_TARGET_DIR:-target}/release/skein"
"$s" fall
"$s" trace warm -1 1 2
"$s" hold 4096
"$s" heat
"$s" press
"$s" press 2 950
"$s" sight 4
"$s" sight 4 -0.375 2
~~~

## Where this world ends

The [protocol](PROTOCOL.md) preceded the parameter search. The [local law](MECHANISM.md) combines a dissipative waveguide with a normalized delay. Length here is the low-frequency transit of a frozen section. The simulation still has fixed material sections, an update clock and externally timed preparations. Heat changes mobility and delay. It cannot launch a wave from rest. A rule that lets transit respond immediately to compression fails a mesh check while balancing energy. We retain that result alongside the delayed version.

The model borrows a launch scale from an earlier optical experiment. It makes no claim about an aether in nature or about dependable storage. Its surviving resource has a new condition. **Every piece of this road keeps its own heat.**

[Next question](../../ROADMAP.md#next-construction--who-keeps-the-heat-in-place) · [Architecture](../../ARCHITECTURE.md) · [All observations](../index.html)
