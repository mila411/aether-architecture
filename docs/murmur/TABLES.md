# The 25 tables

[Murmur](README.md) · [Offline room](index.html) · [Generators](../../research/aether-murmur/examples/) · [Checks](CHECKS.md)

There are 52,729 data rows. Many are intermediate observations of the **same** trajectory. Each file has a header, unquoted comma-separated ASCII fields, decimal points and LF endings. The first column alone is rarely a key. The generator for group `paths` is `murmur_paths.rs`, and similarly for the rest.

## Coordinates and dates

- Read `tick` and event dates in ticks unless a column is explicitly called `time`, `age`, `units`, `period`, `cut`, `until` or `dt`. Divide ticks by `rate`, default 32. `swapped` or `swap` means B takes a single full turn between two half turns of its neighbours. The selected histories in `matches` use a separate quarter-unit sample index.
- `-1` in an event field means unseen by the end of the stated window. Negative spring values, signed work and powers are real data. `hand` and `tip` are extensions, `p_b` and `p_tip` mass-scaled velocities. `l_` and `load` refer to the probe suspended from B. A reported peak retains the sign at the first largest magnitude unless labelled absolute. Output `peak` and `free_peak` are absolute.
- `like` means positive at A and C. `reverse` negates both. `unlike` reverses C only. `mirror` reverses A only. `alone` and `right` retain one ten-unit launch. `twice` puts twenty at A once. `dark` has zero energy. For a cut, `tick=0` is the new release. `export` and `import` describe the preparation, separate from subsequent internal exchange.
- The energy of a pair includes its spring to its parent. `internal` and `heat` sum the 222 branch pairs in standard geometry. `road` excludes hand and load. `contact` is energy in the two unilateral springs. Receiver distances and speeds increase outwards on both sides. See [model](MODEL.md) and [mechanism](OPERATION.md).

## The measurements

| Group | File | Rows | How to read it |
|---|---|---:|---|
| paths | [history](history.csv) | 105 | One free run per case, rate and order. `h_first`, `h_quiet` and `h_return` are lab dates. `h_tick` dates the signed peak. Likewise for `l_`. Includes uncut, projected, erased, sign-reversed and warm controls. |
| paths | [course](course.csv) | 14,872 | Free case and tick. Individual banks, combined small sections, gross transfers both ways and net transfer to the load. |
| gate | [output](output.csv) | 353 | Loaded run by case, source, rate, order, cut and hardware. First compression and sufficient escape dates for both sides. `remaining` excludes contacts and receivers. |
| gate | [flight](flight.csv) | 7,051 | Loaded frames. Every eighth of a unit to 64, whole units thereafter. `depth0` keeps the six small branches, `bare` removes those too. |
| gate | [phases](phases.csv) | 1,024 | Source and mask at cut 32. Bit zero corresponds to A, four to B, eight to C. Peaks from a free copy, work and first touches from the loaded one. |
| limit | [ceiling](ceiling.csv) | 192 | Numerical upper estimate by rate, order, window length and corner of the three-dimensional cube. `pad` covers the half pass. |
| limit | [spectrum](spectrum.csv) | 1,032 | Length 256, default order. Load and remainder squared norms by corner and bin, including conjugate copies. See the separate [integer enclosure](BOUND.md). |
| shell | [bounds](bounds.csv) | 384 | Whole, two energies. Marginal tail, row angle, expected entries including launch, clipped bound and untruncated substep sum for a load. `press_bound=-1` for a hand. |
| shell | [chances](chances.csv) | 843 | Projected row lengths and correlation, two-sided single tails, positive joint probability and unopposed writing at each listed time. Zero correlation is a placeholder for a missing direction when either gain vanishes. |
| shell | [survey](survey.csv) | 48 | Ensemble, energy, level and sensor. `now` at 10, `any` through 128, `entries` total signed entries, `again` same sign after quiet. `quiet_start` and `then` count initial quiet and subsequent hit. `both` and `l8` through `l128` repeat on both sensor rows. |
| shell | [matches](matches.csv) | 1,536 | Ensemble and conditional seed, selected for ++ at 10. First marked indices start at zero. `history_end` counts matching pairs from the beginning, 41 for a complete match. |
| shell | [episodes](episodes.csv) | 7,625 | Direct replay of the writing and selected blanks, quarter units through 24 then half units. `_both` is the first conditional draw, `_longest` the first longest match. `_first`, `_repeat` and `_rest` come from ordinary sampling. |
| catches | [screen](screen.csv) | 3 | One row per law. Counts for unselected draws followed by a **different** selection on two future free load readings. The latter tests are cumulative. |
| catches | [strokes](strokes.csv) | 772 | Writing, three ordinary candidates and 768 selected trials. `_plain` is an ordinary seed. `_selected` uses the future pair. `clear_minus` and `clear_plus` here are final booleans. |
| catches | [copies](copies.csv) | 1,206 | Six loaded replays with `free` giving the unloaded counterpart's extension at the same instant. `remaining` includes the attached probe. |
| lift | [bins](bins.csv) | 63 | Kiln origin, control and site. Skin and backing at 0, 4 and 8, integrated directional shares at the other sites. |
| lift | [lift](lift.csv) | 35 | Five phase choices per transfer. `old_hand` is the unforced old response. `old_dry` and `old_repeat` are the old paid dry works. `hand` and `tip` are signed peaks in the new chamber. |
| reset | [reset](reset.csv) | 1,172 | Source, rate, inspection period, age. Receiver energies before the decision. `price` exported now and `escaped` exported to date. Period zero leaves both installed. |
| reset | [cost](cost.csv) | 54 | One row per reuse policy. `paid` includes both retired and installed kinetic energies. `residual` includes any contact energy. |
| focus | [focus](focus.csv) | 2,570 | Free response by case, tick and spring. Contributions from the initial branches, two mean squares under randomization, gain, signed alignment and instantaneous forces on B. |
| focus | [sites](sites.csv) | 9,990 | Five preparations, nine dates, 222 pairs. `position` starts at zero next to the road. Energy and incoming power are current. `hand` and `load` are signed contributions of this pair at release. |
| double | [initial](initial.csv) | 232 | The two complete [initial states](DOUBLE.md) in normalized coordinates. Row index is the mass index, including the ten still pairs. |
| double | [double](double.csv) | 1,409 | Loaded trajectories at every tick through 32, every quarter unit thereafter. `difference` and `work` are maximum coordinate and kinetic differences computed before decimal formatting. |
| double | [precision](precision.csv) | 14 | Fixed, swapped, rebuilt and perturbed states. `err_10` and `err_18` are prefix maxima. `fine`, `mid`, `coarse` and `sign` are first disagreements above the three tolerances or in the ternary pair. |
| double | [sequence](sequence.csv) | 144 | Join on ensemble and seed with `matches` where `history_end=41`. Verify the record again with actual receivers and follow their work through 128. |

## Three different ways of choosing a blank

Never join tables on a seed alone. `Whole 42` in a selected word, in a future pair and in an ordinary draw describes three different preparations. The same initial energy and the same law do not make these samples interchangeable. The [equilibrium calculation](EQUILIBRIUM.md) gives the events and the [joint replay](DOUBLE.md) specifies which seeds carry across.

The [room builder](../../tools/murmur_room.rs) selects 28,808 rows from 21 tables. Ordinary decimals in the display are shortened to eight places. The embedded data are a projection for inspection. Recompute differences, equality tests and energy budgets from the original tables or the generators.
