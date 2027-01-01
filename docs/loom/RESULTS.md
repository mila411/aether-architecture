# The pressure of keeping a sign

[Construction 48](README.md) · [Equations](MODEL.md) · [Play the collapse](index.html#fold) · [After the last place goes](INHERITANCE.md)

## Start without choosing a recorder

The [protocol](PROTOCOL.md) came before the survey. Use 16 sites, axial speed 1/4, transverse speed 1, T = 1, and seeds 0–2047. Inspect from time zero through 64 at 16 readings per unit. Use 64 integration ticks per unit. Count lines with at least one occurrence in each row. Durations count intervals between observations.

| What appeared in the 2,048 unforced lines | Lines |
|---|---:|
| At least one place already present at release | 413 |
| At least one side already held at release | 112 |
| A new double minimum somewhere | 2,044 |
| A new place with at least one held reading | 1,955 |
| A sign held for ¼ unit in a new place | 1,778 |
| One unit | 1,029 |
| Two units | 458 |
| Four units | 89 |
| Eight units | 5 |

The longest observed run occupied 159 intervals, or 9.9375 units. Among the **1,635 lines with no place at all at release**, 1,631 developed a place and **765** made a one-unit record. In 1,013 of the 1,029 lines with such a record the first place lost its double minimum before the survey closed. Late births have less time to disappear. [Full survey](survey.csv)

These records need no light added after release. A thermal draw already contains transverse motion. In the [cold controls](threshold.csv), pure axial compression can create double minima, but neither a static compression nor an axial impulse alone ever chooses a side. Starting from y = b = 0 the transverse equations preserve zero exactly.

## Equal energy gives different opportunities

Use the same first 512 backgrounds. Add eight units along the relative velocity of two neighbours. Adjust just the projection to pay exactly eight, including its cross term with the warm motion. The sign of the final projection is prescribed. The last two columns compare the existence of any one-unit record with the matched background.

| Extra motion | At least one record | Appears only with dose | Disappears with dose |
|---|---:|---:|---:|
| None | 274 | — | — |
| Transverse + | 240 | 71 | 105 |
| Transverse − | 244 | 81 | 111 |
| Longitudinal + | 362 | 146 | 58 |

Increasing the energy of the light can remove a recording opportunity. Axial motion can supply compression while existing thermal motion supplies a sign. These comparisons do not identify which wave caused an individual sign.

[Other lines](material.csv) use 256 seeds per condition. At T = ¼, ½, 2 and 4 the one-unit counts are 2, 42, 206 and 242. At T = 1, changing ρ to ⅛, ½ and 1 gives 129, 146 and 123. Eight points give 56 lines with a record and 32 points give 209. A longer line also offers more chances. At 32 and 128 integration ticks per unit the counts are 146 and 147. These counts describe finite populations and a fixed observation schedule.

## Ask the occupied bend to stop pushing back

Take the first one-unit record in every qualifying thermal line. From its confirmation date, follow a further eight units at **64 ticks per unit**, even for a late confirmation. The [counterforce](MODEL.md#where-the-reaction-enters) can run for eight units, one unit or the first quarter unit. A half-strength control also runs for eight. The laboratory pays or recovers the work. Comparisons start with identical motion. The counterforce can continue after the first loss.

A loss means the double minimum disappears. A sustained absence requires 65 consecutive missing readings and is dated to the first. For ordering only, a missing observation by tick 512 ranks after every observation. The last column includes ties at this resolution and joint censoring.

| Free line compared with the relieved copy | Earlier in free | Later in free | Same tick or both unseen |
|---|---:|---:|---:|
| First loss, eight-unit control | 104 | 454 | 471 |
| First sustained absence, eight-unit control | 114 | 496 | 419 |
| First loss, quarter-unit control | 107 | 336 | 586 |
| First sustained absence, quarter-unit control | 125 | 349 | 555 |

Of 1,027 first losses on the free line, 520 follow a prior loss of confinement and 507 coincide with it at tick resolution. **420 places return** at least once. Two survive the whole follow-up. Nine never show a full unit of absence. [Four forces](reaction.csv) · [Returns and sustained losses](duration.csv)

A fold can destroy the shallower minimum while the occupied one survives as the only minimum. At a regular fold the sign of B selects the disappearing side. We record that sign only when the last double and first single samples agree on it. This is a diagnostic of the local geometry. The actual point can already have left. In only two free histories did the first detected loss of confinement and a fold on the originally occupied side occur in the same tick. Both shapes returned.

## Four cases worth stepping through

| Seed | Free | With the eight-unit counterforce |
|---|---|---|
| 1846 | First loss at 45, return at 58, sustained absence from 222 | First loss at 183 and no return |
| 1589 | First loss at 101 | First loss at 115, after removing 0.308701 units of energy |
| 674 | Two minima remain through 512. The sign comes loose at 497 | First loss at 137, return at 172 |
| 1624 | Sign loosens at 28, two minima lost at 130 | Same first loose tick, two minima lost at 131 |

Case 1846 reverses the ordering when one asks for a full unit of absence. Case 1624 is more interesting for [what happens across the ring](INHERITANCE.md#the-cost-of-a-delay). There, the fold is on the original side, yet the point was loose long before the fold. We cannot attribute its loss of confinement to the removal of a minimum on that date.

[Time series](pressure.csv) · [Four integration rates for 50 selections](collapse.csv) · [Independent replay](CHECKS.md)
