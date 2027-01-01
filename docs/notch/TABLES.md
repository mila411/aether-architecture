# Notch data guide

[Study](README.md) · [Reproduce](CHECKS.md) · [Generators](../../research/aether-notch/examples/)

18 CSV files, 37,076 data rows. Some are snapshots of a single history. Others share seeds, controls, even their entire trajectories. A row count is never a trial count by itself. The top of each table gives its field names. All measurements are dimensionless.

## Common conventions

- Time is tick divided by rate. Default rate 32, final tick 4096. Time zero is release. A negative date means absent through the specified window. Side −1 means left, 0 middle, +1 right. Signed velocities and work can also be negative.
- `peak` is the maximum |f| at endpoints. `when` is its first tick. `swept` includes all interior turns. `first`, `last` and `visits` use endpoints. A visit is a contiguous run with |f| ≥ 1. `last_swept` names a tick containing a visit anywhere on its split path. A threshold can be gained and lost in one tick.
- `work` is E_F at the row's date minus E_F at release. `max_work` is its largest value anywhere on the split path to date. A clean negative requires `swept < 1` and `max_work < 0.5`. A negative history can include considerable energy exchange.
- `ink` is E_M. `ridge_tick` or `first_ridge` records the first transmitted ridge on any turn. `outside` or `outer` records the first endpoint outside. `held` in a trial summary is the first confined outside tick. In a film it is the current test. `locked`, `captured` and `stored` are the same final test. There is no mechanical lock.
- `tail` counts consecutive endpoints on the final outside side. `stable` requires confinement too. An endpoint run of length k spans (k−1)/rate for k > 0. Zero means no run. `crossings` also sees changes that cancel before an endpoint. Only the dedicated survival test disallows any such crossing between dates.
- `pen` and `load` name the recorder cut and its output cut respectively. `in` and `back` are nonnegative sums across a cut. `tip` includes the descendants of F. `error` is the largest absolute discrepancy among the four net transfers at each tick and the total energy at integer times. See [the accounts](MODEL.md#who-paid).

## First comparison

| Table | Rows | Question and keys |
|---|---:|---|
| [atlas](atlas.csv) | 5,440 | Seed 159 without a pulse. Key by lever g, ω, phase j/16, ridge b. Phase −1 means an attachment at rest. Detached and single-well peaks repeat across settings. |
| [resolution](resolution.csv) | 453 | Scene, source, end joints, rate, probe first, inner order and load. `inside=true` puts F outside the recorder in the symmetric step. Includes opposite light at dose 20 for 159 and 402. |
| [passage](passage.csv) | 15,507 | Ten scenes, three loads. Every eighth tick, 213, 217, 727 and each load's first arrival, first ridge and first confined outside endpoint when present. x is relative, y absolute. |
| [fork](fork.csv) | 9 | First separation from a single well. `before` is the largest coordinate gap through the previous tick. `difference` is the maximum coordinate difference on this tick. The cold blank never separates. |

[Scenes](../../research/aether-notch/src/scenes.rs) gives all parameters. *Edge*, *deep*, *late* and *born* reuse the old energy shell of seed 159. *Other* uses 402. *Dust* and *past* are unconditioned thermal draws 1978 and 1206. *Ink* is a like writing on ready seed 470. *Cold* and *lit* begin from rest before any writing.

## Thermal records

| Table | Rows | Question and keys |
|---|---:|---|
| [bath](bath.csv) | 2,048 | Seeds 0–2047. Whole-system Gibbs draw, no clearing. `initial` is the first side, `q,p` the initial pair. The 649 ready starts satisfy `initial == 0` and `e0 < 0.28125`. |
| [balance](balance.csv) | 17 | Same cohort every eight units. Up and down compare side now with release. Entered and returned compare middle/outside at two endpoints. Mark is current, hit cumulative. Means include every seed and `se` is the sample standard error. `new_false` counts initially ready, currently stored, clean negatives to date. |
| [paired](paired.csv) | 3,072 | 512 deliberately ready preparations with [six treatments](EQUILIBRIUM.md#what-changes-with-light) each. Same line at each seed before intervention. `price` is the energy increment. Bare and plain use no pulse. |
| [aging](aging.csv) | 736 | Continue all 92 ready starts from the unrestricted cohort stored at 128. Eight dates each. `same` means confined on the same side as at 128. `continuous` means no ridge crossing since 128. `confined` also requires uninterrupted endpoint confinement. Exit, loss and next arrival (`after`) are absolute ticks since release. |
| [ceiling](ceiling.csv) | 1,426 | 649 rescaled ready starts each at two spacings. 64 two-speed preparations attached and detached. Here `seed` in the last two groups is a phase index out of 64. `ceiling` is √(2H). |

## Two possible pasts

| Table | Rows | Question and keys |
|---|---:|---|
| [twins](twins.csv) | 512 | Four protected depths and 128 masks each. A guard of −1 releases road speeds except B. `delta` measures the largest error on replay against the constructed terminal state. `clean` includes the forward checks and the 10⁻⁸ residual limit. |
| [states](states.csv) | 236 | Scaled spring and speed pairs for each start and the two specified endpoints. Sites 0–8 are the road, 9 the probe, 10–12 the receivers and F, 13–234 the interiors and 235 the recorder. Both terminal spring columns are identical, stored once. |
| [witness](witness.csv) | 518 | Forward replay for the selected pair. A is original, B recovered. Every eighth tick and the initial event dates. `local_gap` includes all twelve local coordinates. |
| [distance](distance.csv) | 633 | From the constructed endpoints, signed offsets 0 down to −4096 followed by positive offsets. All offsets below 64 in magnitude, then every 16. Sort by offset before drawing. |
| [windows](windows.csv) | 56 | Two directions, four sets of coordinates, seven tolerances. `first_above` is the first absolute offset exceeding the tolerance. `through` is the last preceding offset, −1 for failure at the starting date. |

## Output

| Table | Rows | Question and keys |
|---|---:|---|
| [fit](fit.csv) | 192 | [Full design grid](SETTING.md). All 16 training seeds under like and blank for each row. `like` and `blank` count carriers, `strict` concerns like light. ID 120 wins. |
| [loads](loads.csv) | 3,590 | 512 new seeds × 7 treatments plus six cold controls. `gained` is the first output gain ≥ T. `blind` checks signed output and gain alone. `purchase` also requires the record and quiet F. `strict` adds chronology. `loss` is the first failure of the carrier condition afterwards. `end` tests the condition at 128. |
| [after](after.csv) | 1,081 | Like and blank pairs from all 512 reserved seeds, plus 19 extra clock settings for each of three selected cases. At purchase, `after` measures output gain since the first ridge endpoint and `extra` the excess over the simultaneous centre-only control. `quiet` measures time since the last swept visit up to purchase, or since release if none. Purchase-only quantities are zero when absent. `later` compares the first ridge against the final swept visit in the whole window. `clear` is the [stronger comparison](CARRY.md#after-the-last-visit). |
| [relay](relay.csv) | 1,550 | The three selected paths with and without outer wells. `z` is the position of the extra mass, `s` its spring extension, `v` its scaled speed, `gain` its energy change including that spring. Every eighth endpoint plus selected dates. |

The [offline room](index.html) extracts selected columns and dates from 15 tables. It does not run the solver. Raw data retain more digits than the screen.
