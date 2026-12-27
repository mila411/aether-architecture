# Data guide

[Reproduction commands](README.md#replay) · [Standalone checker](../../tools/check_chime.rs) · [Browser extracts](../../tools/chime_room.rs)

Twenty-one CSV files hold 15,657 data rows. All quantities are dimensionless. The laboratory uses n strips per time unit. `t` labels the **end** of a plotted bin. An optical strip index in a detector column counts strips consumed, starting at one. The exceptional `stress.strip` is zero-based. The prefix length counts matching strips, including quiet ones. No initial sample is counted. `-` indicates an absent event, unavailable estimate, excluded candidate or unresolved bound as appropriate. In `replay` only the event **indices** use 0 for no event.

## Hands and observer

| Group | File | Rows | Meaning |
|---|---|---:|---|
| posts | [limit](limit.csv) | 6 | Source pitches, Yoke baseline, new matched runs, lamp upper bound and error |
| posts | [posts](posts.csv) | 150 | Whole ledgers, actual events, agreement with the same setting on `shaft`, future ceilings |
| posts | [motion](motion.csv) | 1,280 | Five tuned runs at 2,048, sampled 16 times per unit. `light` is the instantaneous right spring channel, `received` its cumulative energy. `loss` and `bill` are retarded estimates |
| posts | [visible](visible.csv) | 120 | Inverse prefix, stopping reason, maximum errors against visible history, meter evidence and event indices |
| posts | [perturb](perturb.csv) | 285 | Same inverse under rounding, right round-trip shifts in strips, bearing inertia and load mass errors. Zero digits means full precision |
| materials | [materials](materials.csv) | 800 | Five masses × five stiffnesses × eight resistances on two report preparations and two meshes |
| materials | [projection](projection.csv) | 1,420 | Two visibility searches at 128. `minimum` and `clutch` are the smallest absolute projections, `score` the lesser when both runs were tried |
| processes | [ebb](ebb.csv) | 50 | Actual three-process runs through Ebb. `identical` compares the exported right bytes with `shaft`. A plus between output tokens separates lines |

In `posts`, `shaft`, `bill`, `stroke` and `upper` concern Left. `closure` concerns Right. `held` names both a control mode and a column of stored right energy. `fixed` and `free` are the clamped and undamped spring terminations. `mirror` changes the report end to (1/16,1,1). That preparation cannot release its trapped spring under the remaining supply. `incident`, `reflected` and `removed` refer to the left spring load. `seen` is the whole spring energy taken at Right, including direct returns. `answer` and `read_start` label the start of the first nonzero strips. See [the ledger](CONTACT.md#accounts-and-limits).

In `visible` and `perturb`, `read` counts processed strips. `loss` estimates net extracted energy at the latest accessible contact. `base`, `estimate`, `truth` and `control` refer to the first budget decision, aligned with the older bill. The first two come from the right record. The last two use the actual shaft and a lamp-only recalculation at the same left date. There is no comparison with a future shaft value.

## Work after release

| Group | File | Rows | Meaning |
|---|---|---:|---|
| loads | [jobs](jobs.csv) | 504 | Six meshes, prices, first three and last payments, directions in flight, screens, preparation controls and bounds |
| loads | [flow](flow.csv) | 3,840 | Work through each bin and incident, emitted, returning, launched and squared-speed integrals **in** each 1/16 bin |
| search | [reversal](reversal.csv) | 1,728 | One row per candidate for the unscreened reversal |
| search | [selection](selection.csv) | 600 | Groups of 14 candidate flights, number of each qualifying direction, best flights and clearances |
| scan | [scan](scan.csv) | 1,080 | Two meshes, 45 gaps, six gains and two representative sign relations. `settled` rules out an additional silent catch firing |
| processes | [catch](catch.csv) | 24 | Separate velocity source and catches at 2,048. `short+long` records actual order |
| dark | [dark](dark.csv) | 192 | Unforced interval, free radiation, screened heat, payments and bounds across all four sign words |
| dark | [afterglow](afterglow.csv) | 1,536 | Original reversal apparatus with second amplitude 1.28125. Cumulative work and energy per 1/32 bin. `admitted` counts only what reaches the bearing |
| dark | [dark-grid](dark-grid.csv) | 1,728 | Dark repetition of the grid. Positive clearance adds a second stroke, negative removes it, zero means no qualifying reversal |
| dark | [dark-gain](dark-gain.csv) | 130 | Two second-amplitude sweeps at 512. Joint score requires a gain on equal signs and a loss on opposed signs |

In `jobs` the label `dark` means the last source has switched off, even if waves are still arriving. `dark.csv` uses darkness **at the load**. `back` as a mode reconnects a return. `back` as an energy column counts everything arriving from the load before any diversion. `dump` as an energy column measures what is intercepted. `bound` is the unique eventual total allowed by the conservative energy interval if it can be fixed. The general bound can stay open even for an undamped load that is unable to make useful work.

For preparations, `AB` and `BA` denote single pairs in the indicated order. `noA1`, `noB1`, `noA2` and `noB2` omit the named pulse in +−. For the long and short lines `inverted` reverses every velocity in +−. For the separate `cascade` preparation it reverses only the second pair. [Timing and controls](RETURN.md).

## Independent integration

| Command | File | Rows | Meaning |
|---|---|---:|---|
| `chime_audit` | [audit](audit.csv) | 155 | Times of right closure and left stroke for hands, first two payments for benches. `total` is left shaft or resistance work, `returned` the energy emitted by the spring load. `dark` uses the first apparatus and gain 1.28125 |
| `chime_audit replay` | [replay](replay.csv) | 25 | Calibrated reader on independently integrated light. `base` is frozen at the budget event, `discrepancy` continues to the cut |
| `chime_audit stress` | [stress](stress.csv) | 4 | Early rejection of the original coarse mechanical step at a summed defect above 0.05 |

The [checker](../../tools/check_chime.rs) expects the same headers, order, row counts, labels and event indices. It compares decimal values with explicit absolute tolerances and checks the physical balances, future bounds, intervening screens, selection results and central counterexamples again from both archives. This is a regression check. See [independent integration](CHECKS.md) for a different numerical method.
