# Selection and its failures

[Stylus](README.md) · [First protocol](PROTOCOL.md) · [Record dictionary](TABLES.md) · [Reproduce](CHECKS.md)

The grids and all points selected from them are exploratory. Counts describe deterministic rows. The apparatus, repeated optical histories and refinements share inputs. The counts apply to the listed grid points only.

## A detector for the original release

Run the following Cartesian product to time 16 at $q=4$. Fill later samples with the fixed extensions when all bodies stick within their force limits. All 5,832 settings are present for each of [the original release](fall.csv) and [2.5 times the original velocity](strong.csv).

| Quantity | Grid |
|---|---|
| Detector mass | 1/32, 1/16, 1/8, 1/4, 1/2, 3/4, 1, 2, 4 |
| Spring stiffness divided by mass | 1/8, 1/2, 2, 8, 16, 32 |
| Dry force divided by mass and mark | 1/16, 3/16, 5/16, 1/2 |
| Stop stiffness | 8, 128, 512 |
| Half clearance in marks | 0.15625, 0.25, 0.375, 0.625, 0.875, 1.125, 1.3125, 1.4375, 1.625 |

A `read` requires both attached copies and both free controls at rest, no free reader crossing, a first touch after A loses the hand mark, no subsequent entry of A's hand, B keeping its hand, a final negative reader on A alone, equal three-valued gap histories and the expected final free hand bands. **77** original settings pass, 64 with first contact after the gap also goes blank.

A `return` requires a lost and restored positive hand fixed at the end. First touch follows loss. A release and new contact precede the recovery. Both the free hand and the copy left open must end blank with just their initial entry. **172** original settings pass. In 121 both controls also reach rest. None of these returns passes through zero first. The [energy bound](RECOVERY.md#what-the-old-assembly-can-afford) gives a reason.

Both strict counts are zero on the stronger grid. Every free A hand has two entries. An opposite mark on a control can defeat a test even when the ordinary hand regains its original sign. Rows 5246 and 5247 retain both a positive hand and a negative detector. The second is `both`. The `give` case uses a separate intermediate drive and a clearance between grid points. It was chosen after inspection.

## Transmission to another mass

The [mounting sweep](mounting.csv) varies speed factor $24/32$ through $40/32$, play $16/32$ through $26/32$ and $Z=2^j/512$ for $j=0,\ldots,6$. Use a delay of 32 cells at $q=1$ and run at $q=4$. Of 1,309 settings, 187 fix a blank A hand, a positive B hand and opposite far marks of the intended signs. In 100 the A load enters once. Both gap traces remain equal throughout this entire sweep. Some rows have as many as 34 far entries.

Hold the chosen assembly fixed. Vary [one-way length](lengths.csv) from 4 to 384 by fours. The same criterion gives the following counts.

| Mesh | Lengths | Fixed comparisons | With just one entry |
|---:|---:|---:|---:|
| 2 | 96 | 11 | 9 |
| 4 | 96 | 16 | 11 |
| 8 | 96 | 18 | 12 |
| 16 | 96 | 19 | 12 |

A length of 32 passes on all seven meshes of the detailed [load trials](transmission.csv). At length 256 every mesh records multiple entries and a final blank. At nominal length 64 the receiver ends at −1.00202. At 68 it ends at −0.98790. No universal distance follows.

## Continuous roads

For each of [Level](level.csv) and [Round](round.csv) vary $256m$ over 1, 2, 4, 6, $k$ over 1/64, 1/8, 1/2, 2, $F_D/\theta$ over 1/16, 1/8, 1/4, 1/2, 3/4, 1, 3/2, 2, $K$ over 1/2, 2, 8, 32 and $c/\theta$ over 1/8, 1/4, 1/2, 7/8, 9/8, 11/8, 13/8 in that order. The last index runs fastest. One-based ids are local to a road. Time 48, mesh 4, `bare`.

* In 160 of 3,584 Level settings and 1,264 of 3,584 Round settings the reader ends marked while the free reader never marks.
* On Level, 360 hands regain their initial sign at least once and 220 end marked. In those 220 the early collector leaves the hand blank at time 48.
* In 2,739 Round settings the free gap ends marked while the attached one stays blank throughout.
* [Cross the two responses](exchange.csv) on every row. Compared with the ordinary endpoint, the hand changes band 43 times and the gap twice. No detector endpoint changes band. Continuous values can differ.

Test three choices on [332 inherited preparations](sources.csv), drawn from the `step` path and `q=4` of [Felt's archive](../felt/roads.csv). There are 321 distinct signed speed values. Run each to time 64. These comparisons use the archived first strike. The separate [support runs](support.csv) regenerate the four standard optical histories.

| Condition | Bare | Late | Once | Live | Total |
|---|---:|---:|---:|---:|---:|
| Level 78 reader marked at end, free reader never marked | 11 | 4 | 7 | 2 | 24 |
| Level 3327 hand recovers its initial sign at least once, early collector never recovers it | 23 | 16 | 14 | 9 | 62 |
| Round 99 attached gap always blank, free gap ends marked | 3 | 0 | 0 | 0 | 3 |

The second criterion allows a collector copy that never formed or never lost the initial mark. The selected `bare` trial specifically lost it on both copies. The stronger histories can have several passages. Inspect the actual event columns before attributing a cause.

## Resolution can change the story

* `edge` misses gap recovery at $q=2$ and recovers on the six finer meshes.
* `over` restores the hand on all seven meshes. Only the two coarsest retain it.
* On Level 2829 the nominal reader alone among the ordinary, free and collected copies retains a mark. The ordinary reader misses on the coarsest mesh. At $q\ge32$ the free reader also ends marked.
* In the [ring](RING.md) the common reader lies inside clearance on two meshes and beyond it on the other five. Its equality between stations and the split in the hand outcome survive all seven. The additional sweep spans all 224 choices of dry threshold, stop stiffness and clearance at fixed $m=6/256,k=1/2$.
