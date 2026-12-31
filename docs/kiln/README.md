# Kiln · Can a question bring back a memory?

**Construction 44** · [Open the observatory](https://mila411.github.io/aether-architecture/kiln/#ask) · [Offline room](index.html) · [Field note](../notes/ETHER_KILN.md) · [Rust](../../research/aether-kiln/) · [Reproduce](CHECKS.md) · [Data](TABLES.md)

Two ends release the same amount of energy. Sometimes they face the same way. Sometimes they face opposite ways. Let the last mechanical marks go. Press the contact in the middle. It holds in both worlds. Wait and try for the first time later. It still holds in both.

**Ask twice. Only the opposed pair slides.**

There is one other way to make the contact slide. Leave out both people, warm the empty apparatus to the equilibrium temperature of their past, and ask twice.

## Let the heat leave home

~~~
       A                         B                         C
   moving end              moving reader               moving end
   backing 64               backing 64                 backing 64
       ↕                        ↕                          ↕
     skin 8   ⇄   road 3   ⇄   skin 8   ⇄   road 3   ⇄   skin 8
       ↑                        ↑                          ↑
    10 units                 paid read                  10 units
~~~

Numbers beside the skins, backings and roads give heat capacities. The same two arms carry elastic signals and heat. At each step the observer, the paths and their contacts can all change. The whole chamber holds 222 units of heat per unit temperature. The default boundary is insulated. The mass, delay, contact shear and pressure from [Skein](../skein/README.md) remain. Its heat could stay where the signal had died. Here heat moves between adjacent sections and across both faces of each arm. The temperature of each piece affects the next mechanical solve.

The new hypothesis is a **pair of directions for heat** in every section. A thermometer reads half their sum. Half their difference can still be moving. The direction law is a choice in this model of a luminiferous aether. It is possible to test what that choice buys us and what it costs. [Model and sources](MODEL.md) · [Original questions](PROTOCOL.md)

## What fails, what works and what disappears

| Question | Observation | Evidence |
|---|---|---|
| Can the old press still tell the two histories apart by sliding? | No early or waited single read slides in 40 closed trials. On the repeat the Mild material slides for both signs and the Strong holds for both. | [Keep the original device](BREAK.md) |
| Can a read prepare a later decision? | At the chosen dose and gap, 22 paired-input settings give a slide only for opposed ends and only on the second push. Ten missing-input controls hold. | [Choice of material](SETTING.md) · [Decision and failures](READER.md) |
| Where is the relation just before that push? | Even after removing every mechanical coordinate, the primed heat distribution can preserve the decision. The same total distributed differently gives both slides or neither. | [Change the heat](MEMORY.md) · [Change the input](INPUT.md) |
| Can a distant remnant be hidden from every thermometer? | Start with identical readings, leaving some currents. Even in darkness the readings separate. The detectable date depends on precision, the grid and the instrument. | [Arrival](FRONT.md) |
| Does the relation survive full equilibrium? | In this finite connected chamber equal energies reach a common limiting state. The same new pushes write the same new temperature field and produce identical work. | [Argument and assumptions](LIMIT.md) · [Prepared controls](prior.csv) |

These are separate branches of the experiment. In particular, **the 22 successes begin before equilibrium**. Fixing the time of the read, preparing another world or checking a trajectory are privileges of the laboratory. The reader has a local yield force. It has no counter, sign label, stopped-wave test or memory of having been asked before.

## A short visit

1. [Ask twice](index.html#ask). Compare the heated contact to the two older materials. Switch between a repeated read and its waited twin. Change the cost by a percent.
2. [Move heat](index.html#field). At 64 select **Reveal currents at 64**. Switch from heat bias to temperature at the same instant. Advance to 66. [Equalise](index.html#flux) follows the corresponding dark copies without any push.
3. [Intervene](index.html#edit). Try the four distributions with 23.250970 units apiece. [Repay](index.html#balance) puts the energy displaced by the skin exchange at different backings. On the two finest meshes the reversal fails. No single final yield force can restore it on all five meshes with the payment fixed at either end of the scale. [Compare the bounds.](INPUT.md#could-a-different-cap-save-the-reversal)
4. [Wait](index.html#delay). Move the time of the second question until both responses agree. Compare a [distant arrival](index.html#front), [undisturbed ageing](index.html#age) and a [single warm section](index.html#packet).

Each control selects recorded Rust runs. The [15 tables](TABLES.md) and the observatory work offline. Short commands from the repository root run the apparatus directly.

~~~sh
cargo build --release --offline --locked -j 1 -p aether-kiln
kiln="${CARGO_TARGET_DIR:-target}/release/kiln"
"$kiln" skein
"$kiln" ask 2 64
"$kiln" ask 2 8 kick
"$kiln" ask 2 8 impact
"$kiln" level 2
~~~

In `ask`, the columns report the first push, the last push in the twin which waited, and the last push in the twin which paid twice. In `level`, use `j kept = 0` for exact equilibrium. Each row contains separate dark and paid copies. The mesh parameter multiplies the temporal and spatial resolutions together. [Full verification](CHECKS.md) includes independent contact solves and the experiment that broke the first prediction.

## What becomes of a distributed receipt?

Imagine a recipient allowed to act on slip and a sender that tries again after silence. The second attempt can enable precisely the work the first did not do. A longer wait can make that same signal common to incompatible histories. An equally warm blank can supply it too. A recipient with a single threshold has no proof of a unique writer, failed first delivery or even a pair of writers. Adding a log would change the experiment.

The construction uses the medium as the record of a previous inquiry. It takes external work to question it again. Heat can change a force limit or a travel time here. Can it move an idle hand by itself? [Next experiment](../../ROADMAP.md)
