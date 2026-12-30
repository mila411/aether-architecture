# A return that costs nineteen steps

[Lamella](README.md) · [Replay the crossing](index.html#return) · [Receiver](BRIDGE.md) · [Trials](trials.csv) · [Events](events.csv) · [Costs](costs.csv) · [Later motion](after.csv)

## A control that can answer the question

The old mark belongs to the hand against the foot, $x=X-P$. A hand acquires a mark at $|x|\ge\theta$, loses it at $|x|<\theta$ and recovers it on a subsequent entry of its **original sign**. The pair starts in a single world with two equal first strikes and a weaker third strike. Make a second copy of the complete world before launch. On one copy lock the relative motion of the two remote masses. On the other let both masses move. Leave all six travelling strands in place. Compare the same two hands in each world.

A valid prevention requires both original entries and losses on both copies, on matching dates, before unequal returns can arrive. The control must recover on only one hand after that point. The two live hands must have **no** further entry of either sign. Reverse these requirements for induction. The [code](../../research/aether-lamella/src/bench.rs) also requires matched measuring flights and a changed wave that has travelled back. Inspect the dates of the first hand difference and the recovery directly in the detailed trials.

Simply removing the arms fails as a control. For example, without the arms on `firm` at $q=16$, hand 1 loses its first mark at 27,773, **after** the two waves have diverged. With the arms attached the loss is at 11,267 on both copies. The unloaded runs measure the cost of attaching an instrument.

## Two copies, followed through the crossing

All supporting shoes here are elastic up to yield. One time unit has 1,024 updates. A blank result in the table means no corresponding event through time 32. Both stations have negative first marks. Only hand 1 ever returns in these examples.

| Update or measurement | Firm | Soft |
|---|---:|---:|
| First hand entry on both copies | 11,198 | 11,139 |
| First loss | 11,267 | 11,736 |
| Last early slip of both input surfaces | 11,434 | none |
| Unequal inputs, surface strains and outgoing components | 27,265 | 27,265 |
| First work on the receiver and first changed reply | 27,281 | 27,281 |
| First changed input and hand difference between copies | 27,297 | 27,297 |
| First plastic motion at the receiver | 27,408 | 27,394 |
| First renewed input slip on the live copy | 27,578 | none |
| Hand 1 inside original band on the locked copy | 27,587–27,605 | none |
| Hand 1 inside original band on the live copy | none | 27,549–27,676 |
| Locked later peak, magnitude in marks | 1.00175342 | 0.97162401 |
| Live later peak | 0.99859285 | 1.04789033 |

For the standard pair, see rows 255 and 331 in [trials](trials.csv), the same IDs in [events](events.csv) and the unrounded intervals in [live](live.csv) and [fixed](fixed.csv). The two observed input surfaces in `soft` never slide through this run. In `firm` the read precedes **renewed** sliding. On the live copy surface 1 slides again nine updates before the counterfactual recovery. The experiment does not place the whole suppression before that slip.

There is a separate example without that complication. In [firm.csv](firm.csv) row 85, $q=8$ and shear stiffness 11, both contacts had slipped on preparation. Neither observed contact yields again on either copy through time 32. The receiver writes at 13,697, the locked hand returns at 13,785 and the two peaks are 1.002579 and 0.997143. This is a mesh-specific example.

## What it takes to change a past

| Remote pair at $q=16$ | Firm live peak | Soft live peak | Pad ever slips? |
|---|---:|---:|---|
| Locked | 1.001753 | 0.971624 | No |
| Standard | 0.998593 | 1.047890 | Yes |
| Same elasticity, high yield limit | 0.998602 | 1.047581 | No |
| Reduced mass raised from 1/1024 to 1 | 1.001812 | 0.976839 | Yes |

The [independent checker](../../tools/lamella/contrasts.rs) also reads the four rows above against trial IDs 255, 276, 277, 331, 352 and 353.

Across 686 [detailed comparisons](trials.csv), 72 meet the prevention test and 102 meet the induction test. In 23 and 21 of these respectively the pad never slides. In three more inductions the first pad slip comes **after** recovery. For example in row 629, hand 1 returns at 27,549 and the pad first slides at 27,585. In all 174 comparisons, the first changed wave and the first changed hand position precede the crossing. The hand that returned has lost its mark again by the end in every case. The settings overlap and are deliberately selected. These counts estimate no population frequency.

The heavy termination on `firm` has taken $0.00143777\,\theta^2$ net work by time 32, against $0.000591386\,\theta^2$ on the standard termination. The heavier instrument lets the recovery through. A final energy bill misses the timing and direction of the reply. This is a comparison of loads. The experiment has no pure one-way read, and the pad is only one contributor to the load.

## Does a return merely come later?

[Continue both copies](changes.csv) with no further input. At time 192 on both `firm` and `soft`, on all seven meshes, the [remaining budget](bounds.csv) suffices to fix all four current hand bands. All four are blank. The historical distinction survives only in the paths to this common reading. At $q=16$ live hand 1 is at −0.890001 marks on `firm` and −0.626948 on `soft`. Its future displacement is bounded by 0.03219 and 0.03615 marks respectively. Both are smaller than the distance to the nearest threshold.

Across all five named settings, the [bound](BOUND.md) fixes the four hand bands in 26 of 29 comparisons at time 192 and 24 of 25 at time 800. The second group has fewer meshes. On `edge` at $q=32$ even 800 units leave the locked hand too close to threshold to decide its future with this test.

The bound on the receiver's plastic offset has a different timescale. It fixes **no** signs at 192 and **all 25 final signs** at 800. At $q=16$ the firm offset is −0.00324928 with at most 0.00027848 marks of future plastic travel. The soft offset is −0.0269700 with at most 0.00003103. Both first wrote positive. There is now a stable trace of comparison in a world whose original hands have both forgotten. Its sign alone cannot say whether the comparison prevented or induced a recovery.

[Change only the shear stiffness](SEARCH.md) · [Ask which hand returned](MIRROR.md)
