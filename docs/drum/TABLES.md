# The thirty measurement tables

[Drum](README.md#reproduction) · [Checks](CHECKS.md) · [Observatory](index.html) · [Rust writers](../../research/aether-drum/examples/)

The main archive has **12,272 rows** excluding headers. The short run covers 10,196. Eight tables marked **extended** supply the remaining 2,076. The [native companion](native/alias.csv) has 48 rows outside those counts. The browser reads a selection embedded in its HTML. No table in the browser drives a force calculation.

## Common units

Lengths and times are in model units. The elastic speed and mass per unit length are one. Optical speed is eight. In a dynamical run `n` is the number of sites and steps per unit, with the separate Bellows and quadrature conventions below. A step indexed by $j$ covers $[j/n,(j+1)/n)$. A step count of equal samples is the index of the first difference unless the record is exhausted. Positions are cell centres. The ring has length 16 unless specified. The usual load covers $|x|<1$.

`gap` is the right start minus the left start. `shift` translates both centres. `distance` is their full spacing and `half` is half that spacing. `bias` multiplies the nominal left and right doses by $1+b$ and $1-b$. `left` and `right` are integrated escaped energies on either side of zero. `light` is prepared field energy. `price` includes recoil of the source. `recoil` is signed source momentum. `front` and `back` are final skin energies except on the binned map. `de` and `dp` are absolute energy and axial momentum errors at the [audited cuts](CHECKS.md#payment-and-conservation). `none` marks a missing value.

## One field and an optical reader

| File | Rows | What a row contains |
| --- | ---: | --- |
| [identity](identity.csv) | 7 | Two preparations at 32 sites per unit. Field counts and unequal bit patterns at input, in the turn, in both moving skins, in pressure, local work and the signed reply. `opposed` here means the sum $2A-A$. |
| [matched](matched.csv) | 16 | Four exactly equal charge triples per mesh. Lit cells per plane, final energy and momentum and maximum absolute midpoint speed. |
| [overlap](overlap.csv) | 207 | At each distance, delay and relative amplitude sign, keep amplitude or rescale to a common energy. `peak_impulse` is the maximum accumulated local impulse per unit length. The dark cancellation has no rescaled counterpart. |
| [order](order.csv) | 95 | Sixty-five balanced signed gaps and thirty biased controls. `contrast` is the left excess divided by nominal dose squared. `first_loss` is the earlier spot's loss divided by the same quantity, taking the left at a tie. Compare bins $2^{-12},2^{-24},2^{-36}$ in `coarse`, `order` and `fine`. |
| [return](return.csv) | 36 | Same columns for late arrivals on three circumferences. |
| [refinement](refinement.csv) **extended** | 225 | Same columns for three doses and six meshes. The finest mesh uses five delays. |
| [routes](routes.csv) **extended** | 504 | Same columns for both turns, six geometries and perturbations around each path. |
| [weak](weak.csv) | 56 | Continuum projection for the first short path. `n` counts midpoint subintervals per quarter. `single` and `contrast` estimate $R(0)$ and $R(g-2)$. |
| [characteristics](characteristics.csv) | 132 | Sampled projection at fixed offsets. `points` counts overlapping samples. `weight` sums the drive and `coefficient` is its scaled autocorrelation. |
| [guides](guides.csv) | 9 | Original Bellows. One guide, two coincident guides, then one guide with twice the force. Compare release times and total light returned. `energy` is the same total illumination in each trial. |
| [bellows](bellows.csv) | 63 | Original opposed guides with left lead measured in reference periods. In both Bellows tables `n` is steps per reference period. `point`, `loose` and `bound` are the three mechanical readers. |

## A dark strip and its clients

A mark collects consecutive positive steps. The end time is exclusive. `work` is energy transferred to the load. `count` counts closed marks only. `open` flags an interval still active at the cut. `first_work` is the start of the first positive step and `last_light` the end of the last emitting step. A reported `width` is the work-weighted root mean square distance from the mark centre.

| File | Rows | What a row contains |
| --- | ---: | --- |
| [budget](budget.csv) | 40 | Eight preparations and five loads through time 6. `peak_free` is the maximum speed magnitude in the strip for the matching unloaded preparation. |
| [strip](strip.csv) | 34 | Selected exposures and cuts. `first` and `second` are positions, `w1` and `w2` their costs, `total` includes all paid work up to the cut. `gap_hat` and `shift_hat` use the two positions alone. |
| [survey](survey.csv) **extended** | 459 | Same columns for 17 delays by nine translations at three meshes, through time 18. |
| [limits](limits.csv) **extended** | 210 | Same columns for path length, load and mesh controls, including off-grid translations. |
| [marks](marks.csv) | 63 | One row per episode, with times, centre, width and work. Mark numbers start at one. |
| [bands](bands.csv) | 9,090 | Map of two runs at 32 sites per unit. Each bin spans one eighth in space and time. `front` and `back` are spatial mean velocities at the end of the bin. `pressure` and `work` accumulate impulse and delivered energy over the whole bin. Missing bins are zero. |
| [witness](witness.csv) | 28 | Compare with `base` at the same mesh through time 16. `emitted` counts nonzero outgoing samples. `equal_movie` compares all their dates, sites and signed values. `equal_ports` compares only the two totals. `prefix` counts identical local steps, each with `scalars_per_step` values. |
| [retry](retry.csv) | 124 | One row per closed mark in twenty continuations through 26. Flight zero denotes no copy. `extra` is the new source charge. `work` is the total for that continuation and `cost` the individual mark. |
| [standby](standby.csv) | 10 | One row per native process exchange. `flight` is the offered path even if unused. `display` compares the position wire or printed estimate with the simultaneous shifted pair. |
| [alias](alias.csv) | 48 | Compare a long ring A with one pair of lights on ring B through 18. `short` is B's circumference. `same_ports` covers only the initial light. `local_prefix` and `work_prefix` count whole matching steps. `second_end` is the later of the two exclusive closing indices. `delta_state` and `delta_work` are maximum absolute differences before that index. `same_two` compares the two complete mark summaries. `wa` and `wb` are totals through 18. |
| [probe](probe.csv) **extended** | 216 | `difference` is loaded minus free probe energy returned. `same_bin` and `equal_movie` compare those two replies. `same_pair` compares the entire closed mark list with the unprobed loaded record through 16. |

## Facing the other way

In these files `k` is residual skin energy $K$, `p` is axial skin momentum $P$, and `quartic` is $K/E^4$ or its weak prediction. For measurements $E$ is the nominal first dose. The first and second incident energies are `a` and `b`. The light preparer uses two source blocks in this experiment. All three matched preparations spend the same price at given mesh, dose and turn.

| File | Rows | What a row contains |
| --- | ---: | --- |
| [normal](normal.csv) | 42 | Quarter doses at distances 2 and 8. `same`, `opposed` and `matched` select common incidence, opposite incidence and an approximate match to the first reflected energy. `loss` and `gain` are first loss and second gain. `support` sums nonzero lengths across both characteristics. `floor` and `sharp` bound $K$ from below using total mass and measured support. `replay_error` compares the same-side solver pair. |
| [antipodes](antipodes.csv) **extended** | 414 | Same columns at distance 8 for five meshes, two turns, nine doses and selected offsets. |
| [wide](wide.csv) | 18 | Two-word equal-dose opposite illumination through 64 sites per unit. `input` is the prepared first energy, `loss` the resulting skin energy after one pass. |
| [precision](precision.csv) **extended** | 12 | Same measurements on meshes 128 and 256. |
| [relaunch](relaunch.csv) | 54 | Two-word matched energy, same three coarser meshes. `scaled`, `profile` and `backward` use a uniform reduction, the original outgoing order and its reversal. `mismatch` is first output minus second input before final rounding. `edge` is the outermost right-going characteristic value. |
| [shapes](shapes.csv) **extended** | 36 | Same matched trials on meshes 128 and 256. |
| [quartic](quartic.csv) | 12 | Direct integration at equal dose. `profile` names the turn. `single` is $R(0)$, `momentum` the weak coefficient of $P/E^2$, `bound` and `l1_bound` are bounds from signed and absolute integrals. |
| [correction](correction.csv) | 12 | Leading coefficients for each matched preparation, first loss coefficient, largest absolute leading momentum, maximum discrepancy under reversal and the signed cross term. In both integral tables `n` counts panels along the optical turn. |
