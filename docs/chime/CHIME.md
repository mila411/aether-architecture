# Chime · Two lengths, two catches

[Operate the instrument](index.html#chime) · [Rust](../../research/aether-chime/src/duet.rs) · [Notebook](README.md)

On a single returning line we could make a second purchase or prevent it. Build a comparison out of that asymmetry. Let both lines answer. We want an actual second stroke for either input relation, so a listener never has to declare an answer from silence.

## Construction

Mount two copies of the [one-slider apparatus](RETURN.md). Both have bearing inertia 1/100, coupling g = 1/10, load mass 1/8, stiffness 1/4 and resistance 2. The only difference is the one-way flight from the bearing to the moving load. Make it **9/8** on one and **3/8** on the other. There is no intervention on either line. The two bearings start from rest at π/4. Neither knows when the other turns.

A prepared input has two pairs separated by 2.25 units between their starts. Each pair consists of simultaneous equal light on the two ports for half a unit, a quarter-unit pause and opposed light for half a unit. Denote the sign of the opposed light on port zero by + or −. The powers on both ports are identical for all four possible words. **Two copies of the source are paid for.** Each bearing gets one unit of energy. Synchronised preparation and known polarity at the sources remain assumptions.

A load earns `2 h u²` on a strip of mean velocity u. The catch fires when the accumulated work reaches **2/128**. One price has already been used. Neither the first crossing nor the second input clears the state. The process boundary carries only the strip duration and the two local velocities. Each listener uses its own column. A firing is flushed immediately. End of stream, a timeout and a missing partner all produce no additional event.

```sh
bin=target/release/chime
for word in ++ +- -+ --
do
    "$bin" line "$word" 2.25 1 2048 | "$bin" catch
done
"$bin" duet +- 2.25 1 2048
```

## Where the second purchase happens

| Signs | Long work | Long reversible | Short work | Short reversible | Second event |
|---|---:|---:|---:|---:|---|
| ++ or −− | 0.01964850 | 0.00094133 | 0.01330589 | 0.00072204 | Long at 5.370473 |
| +− or −+ | 0.01342480 | 0.00007108 | 0.01768208 | 0.00002399 | Short at 4.778762 |

For every row, even crediting the losing load all its remaining motion, strain and travelling light cannot buy a second stroke. Neither winning load can buy a third. The inequalities include a 10⁻⁵ guard. The live device never gets these bounds. They justify the laboratory reading of its one event.

The first payments occur at 3.246189 on the long line and 2.496189 on the short line. The earliest returns arrive at 4 and 2.5. Thus both first payments precede the earliest feedback and the next input at 3.25. The short line can start pushing back before the second pair begins. The long line first pushes back as that pair’s opposed part begins.

**Divert both returns.** At the same gap and gain both loads now pay only once on ++. On +− both pay twice, narrowly clearing the second threshold with 0.01566636 and 0.01566659. The two lengths alone no longer separate the second events. See the `dump` rows in [jobs.csv](jobs.csv). A single AB exposure on each functioning line buys exactly one stroke.

## Break it

| Signs | Gap | Amplitude | Observed events |
|---|---:|---:|---|
| +− | 1.5 | 1 | Long alone, wrong |
| +− | 2.5 | 1 | Short then long |
| ++ | 3 | 1 | Neither |
| ++ | 2.25 | 0.5 | Long alone |
| +− | 2.25 | 0.5 | Short alone |
| ++ | 2.25 | 0.25 | Neither |

Removing the second equal pulse in +− lets **both** loads pay twice. The device cannot authenticate its alphabet. No voter, shared stop rule or retry reconciles the outcomes. A new trial starts with fresh hardware. We have no reset or bound on the cost of restoring it.

## How narrow?

In an exploratory search, 65 of [600 material and gap groups](selection.csv) supplied both kinds of line with the same material. We kept the pair with the strongest weaker margin. In the [timing sweep](scan.csv) we tried 45 intervals and six gains. At 1,024 strips per unit, 35 of those 270 combinations had both intended single outputs certified by the remaining-energy check. At unit gain they occupied the sampled gaps from 1.9375 through 2.3125 in steps of 1/16. The map uses ++ and +−. The four sign choices were run separately for the nominal instrument and process controls. No interpolation between successful points is implied.

This construction computes one relation within a prepared alphabet. The interesting resource is the signed return from a load that has already earned its first stroke. [It can just as easily lose the second](RETURN.md).

[Actual process rows](catch.csv) · [Cumulative work](flow.csv) · [Selection and numerical checks](CHECKS.md)
