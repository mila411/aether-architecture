# Loom · A sign carried between two moving bends

[Construction 48](README.md) · [Watch the replay](index.html#flight) · [Selection protocol](SETTING.md) · [Remove the known middle](READER_RESULTS.md)

In the thermal pairs, the wave at the future destination could already differ when the old place vanished. Can the distinction be confined to two speeds **elsewhere** during a period without any place to hold it?

## Build the history from its middle

Choose a complete thermal background, including velocities. At an intermediate date add a total dose D in two orthogonal zero-sum velocity modes. Across sites −1, 0, 1, 2, the axial direction is (−1,+1,+1,−1)/2 and the transverse direction is (0,+1,−1,0)/√2. Replace each projection v by a signed √(v²+2Dₖ). The axial projection is positive. Give the transverse projection opposite signs in two copies of the same background. Only b₀ and b₁ differ. Their mean and total kinetic energy agree. Interchanging them maps the two middle states into each other in exact arithmetic.

We prescribe a middle without designating either end of the transmission. [Evolve](../../research/aether-loom/src/shuttle.rs) in both time directions for 24 units. Look for the first new record on each arm with its whole triple outside the four driven sites. Reject ties. Require the two copies to agree on sites, overlap for a full unit, hold opposite sides, and leave the old potential single at the new confirmation. An old place must also have been absent at an earlier physical date. Require the two triples to be disjoint. Test the half unit around zero for the absence of any double minimum, including the internal drifts.

We call a pair **direct** if both signs survive and **inverted** if both change. We call it **paid** if the future triple in each copy gains at least 0.5 energy units from the middle to the joint confirmation. This threshold is a laboratory convention. For a centre j the stock is

~~~text
Lⱼ = Kⱼ₋₁ + Kⱼ + Kⱼ₊₁ + Wⱼ₋₁ + Wⱼ .
~~~

Its internal forces cancel the two bond energy derivatives. Only forces at the two outside boundaries can change Lⱼ. We also sum their work independently at each kick. A gain is a transfer inside the line. It is neither an extracted output nor a guarantee of a particular symbol.

## Select once

We wrote the [selection rule](SETTING.md) before the [cold search](screen.csv). Of 2,240 settings, 130 produced paid direct pairs and 110 did so with both selected records first anywhere. Of the 130, 48 used twelve sites and 82 used sixteen. Cold reflection and time reversal make these trials unusually favourable.

Take the top 24 by the smallest of the four endpoint reserves. Use 16 fresh backgrounds at each of two temperatures. [Row 1103](train.csv) ranked third when cold and won on warm outcomes, with 16/16 at T = 1/4,096 and 4/16 at T = 1/256. We fixed this setting before opening seeds 8192–8703.

| Sites | Axial speed | Axial dose | Transverse dose |
|---:|---:|---:|---:|
| 12 | 1 | 45 | 3 |

Only one sixteenth of the dose carries the differing projection. The grid covers a finite family of possible launches. No global optimum is implied.

## Temperature removes the passage

[Reserved trials](reserved.csv). Failure classes follow the order in the program. An unresolved gap can hide another failure.

| Background T | Pairs | Gap fails | Earlier record fails | Later record fails | Paid direct |
|---|---:|---:|---:|---:|---:|
| Cold | 1 | 0 | 0 | 0 | 1 |
| 1/65,536 | 512 | 0 | 0 | 0 | 512 |
| 1/4,096 | 512 | 0 | 2 | 1 | 509 |
| 1/256 | 512 | 0 | 258 | 111 | 143 |
| 1/16 | 512 | 173 | 319 | 20 | 0 |
| 1/4 | 512 | 208 | 304 | 0 | 0 |
| 1 | 512 | 321 | 190 | 1 | 0 |

All 1,165 passing pairs use 5 → 8 and are also first anywhere on each arm. The weakest observed future gain exceeds 7.57. Reversing every velocity at zero interchanges the arms and gives the same pass counts. This is a symmetry check. It contributes no additional independent backgrounds. With the same total dose entirely transverse, no pair passes. With only the axial dose or no dose the two copies are identical by construction. They cannot transmit opposite signs.

## One forward run

To prepare the past, reverse all speeds at the middle, evolve 24 units and reverse them again. Start there, evolve forward 48 units, and do **nothing** at zero. Keep every intermediate state on the same trajectory. The preparation uses information about the desired middle and generally changes the entire starting line. We do not count its construction as spontaneous.

[Replay](replay.csv) keeps the original intervals fixed. At every integration endpoint it checks the old and new signs, and throughout the middle it checks the absence of two minima. At 64 ticks per unit all 2,330 individual replays pass. The largest component error against the target middle is below 4.8 × 10⁻¹¹, and against the independently propagated last date below 4.1 × 10⁻⁸. The gain and the two measured boundary works agree to within 1.4 × 10⁻⁸. All 76 paths selected by the cold case and successful seeds below 8208 pass also at 32, 128 and 256. Translating the cold and warm examples to [all twelve origins](translations.csv) changes no component after undoing the translation.

For seed 8192 at T = 1/4,096 the old interval spans −9.125 through −8.125. The new one spans 8.125 through 9.125. The two copies differ in their warm trajectories despite sharing the same thermal draw.

| Copy | Old → new | Work from left | Work from right | Gain | Gap bound |
|---|---|---:|---:|---:|---:|
| A | − → − | −8.195780 | 17.878921 | 9.683142 | 1.503666 |
| B | + → + | −9.069154 | 19.646301 | 10.577147 | 1.396969 |

[Motion](flight.csv) · [Six complete states per line](launch.csv) · [Reproduction in another integrator](CHECKS.md)

## What can actually be rewritten?

**Swap two velocities in the middle.** Fork the free replay at zero, interchange b₀ and b₁ and continue with no other change. The fixed later interval holds the opposite sign in all 2,330 cases. The swap conserves energy and both momenta. This is an external manipulation. Its success is expected from the imposed middle states. It locates a difference that is sufficient in these histories.

**Change the old height alone.** At the start, halfway through and at the end of the old holding window, try an equal-energy partner exactly as in the [thermal pairs](INHERITANCE.md). Test the same old interval in both time directions about the change and keep the original gap and destination dates. [All 6,990 attempts](writing.csv) include impossible alternative heights.

| Offset | Alternative exists | Opposite old hold, verified gap and old place absent at destination | Same later sign | Reversed later sign |
|---|---:|---:|---:|---:|
| 0 | 2,186 | 1,779 | 4 | 0 |
| ½ | 1,554 | 569 | 0 | 0 |
| 1 | 16 | 9 | 0 | 0 |

The last two columns count a full hold in the fixed new interval among all available alternatives. All four unchanged holds also pass the preceding conditions. There is no successful local inversion even among 2,357 alternatives retaining those conditions. These attempts share histories. A different destination or a different date is outside this test.

**Cancel pressure just after the old interval.** In [a separate comparison](replay.csv), remove the axial contribution for ¼ unit. At rate 64 the free structure disappears earlier in 214 cases, at the same tick in 2,116 and later in none. The controlled history retains the expected later sign over its fixed interval in only 264 of 2,330 paths. Just seven pairs retain both signs. The intervention both does work and changes wave propagation. These counts alone cannot assign the loss to any single time delay.

The construction carries a reproducible distinction. The old visible bend alone is a poor control for that distinction. Next we [hide the central date from the reader](READER_RESULTS.md).
