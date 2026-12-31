# Murmur · What woke the hand?

**Construction 45** · [Open the observatory](https://mila411.github.io/aether-architecture/murmur/#twins) · [Offline room](index.html) · [Field note](../notes/ETHER_MURMUR.md) · [Rust](../../research/aether-murmur/) · [Reproduce](CHECKS.md) · [25 tables](TABLES.md)

One chamber has seen two lights. The other has never seen either. For 41 observations their two springs give the same pair of answers.

[Extend the record.](index.html#twins)

## Let heat push back

In [Kiln](../kiln/README.md) heat could travel and soften a contact. With every visible mass still, it took a new push to get the hand moving. Here the inside of each piece of road can move in the same transverse direction as the light. The spring by which a light disturbs the inside can also disturb the light.

~~~text
       72             72             72      internal masses
        |              |              |
        A───o───o───o──B──o───o───o───C      visible line
            |   |   |  |  |   |   |
            1   1   1  |  1   1   1          short branches
                       |
       bench ── hand ──B── load ── probe
                       ↑
                same central mass
~~~

There are 222 internal masses and ten visible ones. The hand reads B against the bench. The load reads a separate mass against B. A positive or negative mark requires an extension of at least one in magnitude and therefore half a unit of spring energy. The observer has no list of marks, counter or knowledge of the launch. The laboratory can record both springs, their speeds and the energy of every branch. All times below are in chamber units at 32 steps per unit unless stated otherwise.

[Original questions](PROTOCOL.md) · [Sources, equations and accounts](MODEL.md) · [Choice of a load after the first trace](SETTING.md)

## Can it start from rest?

**Yes.** We need two experiments because quiet and exactly still are different preparations.

- **Leave everything alone.** Release ten units at A and ten at C, both positive. The hand first marks at 2.9375. Its local energy falls to at most 0.005 at 25.84375. At 39.875 the same mark returns. The load follows its own sequence at 5.125, 35.6875 and 42.03125. The quiet pair can still be moving.
- **Remove every visible motion.** In a copy at age 32, export 0.311670533434 units. Zero every visible extension and speed, including the hand and its load. Leave 19.688329466566 units inside. No new light arrives. The hand makes a positive mark **8** units after release. The load does so at **10**. By then 6.628591 units have crossed out of the branches and 3.361643 have gone back. Their difference pays for the visible motion. The cut requires an outside operator.

[Follow the return](index.html#return) · [Local contributions](index.html#inside) · [Free histories](history.csv) · [Transfers](course.csv)

| Change the preparation at 32 | Energy left | Signed hand peak | Signed load peak |
|---|---:|---:|---:|
| Keep only the internal motion | 19.688329 | +1.656713 | −2.030006 |
| Also clear the first eight pairs in each long branch and all six short branches | 19.016734 | +1.690215 | −2.015998 |
| Keep only the visible motion | 0.311671 | +0.212054 | −0.387024 |
| Reverse the sign of every internal coordinate at A alone after clearing | 19.688329 | −0.472554 | −0.509664 |
| Replace the cleared interior with one random direction at the same energy, seed 0 | 19.688329 | −0.435759 | −0.650691 |
| Empty everything | 0 | 0 | 0 |

Peaks cover the next 128 units. The A reversal preserves **every** internal pair energy and every power between neighbours inside each branch at release. It changes what adds at the centre. [Reverse a branch](index.html#phase) and try the other writing, with C originally negative.

## Can a warm world invent the record?

**Sometimes.** When the springs in the whole chamber share a fixed energy uniformly in energy coordinates, the free dynamics preserve this distribution. It is an equilibrium of the model. Preparing only the internal branches this way leaves a cold apparatus. An old coherent pulse can also be inside a branch. These three conditions must be kept separate.

| No writing, 16,384 draws per row | Hand marks | Load marks | Load marks again after quiet |
|---|---:|---:|---:|
| Whole chamber at equilibrium | 396 | 700 | 109 |
| Hand and load initially at exact rest | 216 | 307 | 50 |
| Entire visible line initially at exact rest | 204 | 269 | 52 |

Each entry counts trials over 513 samples through 128. A return requires the original sign. Among the 915 initially quiet equilibrium loads, 18 later made a mark. Some of the 700 were already marked at release.

The 41-reading example is a **different experiment**. Select equilibrium states with both springs above the positive threshold at time 10, a joint event with probability about $6.59\times10^{-8}$. Of 512 such states, 11 also match the previous forty pairs of signs. More precise values already distinguish the first example. Its next pair of signs differs at 10.25. When we [read every tick](EQUILIBRIUM.md#read-between-the-marks), this example fails earlier but two others agree for all 321 pairs through time 10. [What the selection costs](EQUILIBRIUM.md) · [Change the test](index.html#odds)

## Can the memory do something?

Put two stationary masses just beyond the load's reach at rest. They are pushed by compression once the extension passes ±1.5. The intact like pair moves both without further input. The opposite pair moves neither. A lone ten-unit end moves neither. Shorten a single branch and the opposite pair can move a mass while the like pair misses both. [Let the masses leave](index.html#output) · [Change the depth](index.html#depth)

There is a narrow result that survives arbitrary waiting. For 1,024 specified preparations after the cut, first contact depends exactly on the **current relative sign** of the two end columns. An [integer bound](BOUND.md) excludes contact at any future turn for 512 of those preparations. It applies to the stated discrete apparatus. [Making another attempt](index.html#reset) requires more prepared masses. [Work and its limits](OPERATION.md)

Then keep the **same** unwritten preparation for observation and work. Across the three populations, 144 selected blanks matched the 41 pairs. Follow all 144 with the masses fitted. Two touched one mass each. None touched both. That would have been a useful second test in this sample.

We then deliberately arranged a second internal state, orthogonal to the written one, at the same energy. Through time 18 the four local coordinates agree to within $6.89\times10^{-15}$. Both masses have already taken their energy. **The first unequal pair of signs comes at 28.28125.** The preparation uses knowledge of the writing and the time grid. It says what a local test can miss at finite precision. It supplies no rate of spontaneous imitation. [Compare the two trajectories](index.html#double) · [Rebuild the pair on a finer grid](DOUBLE.md)

## Try it in Rust

~~~sh
cargo run --release --offline --locked -p aether-murmur -j 1 -- write like 32
cargo run --release --offline --locked -p aether-murmur -j 1 -- write like 32 1
cargo run --release --offline --locked -p aether-murmur -j 1 -- blank bath 12748
~~~

The last command replays a draw from the ordinary population. See [the check sheet](CHECKS.md) for the independent replay, the time-uniform bounds and short regeneration. Compare [the old Kiln readings](index.html#kiln) before inferring a microscopic state from a temperature.

This model retains a fixed bench, a discrete update, linear internal springs, finite reflecting ends, a supplied preparation and cold output masses. We do not infer that a single written history thermalizes or that a closed device at equilibrium delivers sustained work. The next question is [what happens to the receivers themselves](../../ROADMAP.md).
