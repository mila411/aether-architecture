# Reading the 24 tables

[Cradle](README.md) · [Generate or verify the archive](CHECKS.md) · [Model and units](MODEL.md)

There are **32,452 data rows**. Headers are excluded. Tables are comma-separated ASCII, in generator order. Dates labelled `tick` use `tick / rate` chamber time, normally 32 ticks per unit. Population windows labelled `start,end` use chamber time directly. `swap=true` means probe first. A first tick of −1 means no qualifying sample through the stated end. Signed amounts are cumulative from the start of the measurement window. Gross payments in opposite directions are both reported as positive amounts.

### Preparations

- `blank` draws the whole instrument at energy 20. `control40` doubles that energy on the same direction. `exchange` swaps the two scaled receiver pairs in the unwritten preparation. `rest` and `rest_like` set the receiver pairs to zero and restore the other coordinates to energy 20. `cold` starts with no background.
- `like`, `opposite` and `left` deposit 20 into the normalized end velocities (A+C, A−C and A). `reverse` reverses the launch direction on the same moving background. `cold` with no suffix gets the like boost. `cold_half` launches 10 at A. `weak`, `small` and `medium` deposit 0.02, 0.2 and 2. `fixed` and `weak_fixed` specify the impulse for a nominal dose of 20 or 0.02.
- `late` ages an unwritten chamber by 32. `uncut` ages the fixed impulse together with it. `buried` keeps just the internal part of the fixed impulse on the same aged background. Dates for these three restart at that point. `price` includes the interaction with thermal motion. `removed` is the signed decrease in energy from projection. `kept` is the remaining excess.
- `common` and `difference` inject 20 into like and opposed receiver velocities. `both` adds the difference push to the like optical writing and compares with like light alone. `control40` has itself as its unwritten comparison. Other controls match the background, including its age and any intervention to leave the receiving pair cold.

The standard line has 72 internal masses at A, B and C. `short_c` changes C to 64. `shallow` and `long` use 8 or 144 at all three. `single` disconnects V from the port. `free` disconnects both while preserving their local springs. `mismatch` and `unequal` change the V link stiffness to 4.04. See [the warm preparation](EQUILIBRIUM.md) for what is held fixed.

## Paths · [generator](../../research/aether-cradle/examples/cradle_paths.rs)

| File | Rows | What to read |
|---|---:|---|
| [previous.csv](previous.csv) | 12 | Original Murmur contacts through time 256. First ticks on either side, final kinetic energies, clearance tests and final energy drift. |
| [path.csv](path.csv) | 5,136 | Seed 0, 16 preparations. B, its speed, X, absolute L speed, scaled U and V link strains and their speeds. `out − back = net = u_work + v_work`. `u_kin,v_kin` exclude springs. `inferred` uses just the four local readings at every tick. The film keeps quarter units through 64 and whole units afterwards. |
| [accounts.csv](accounts.csv) | 777 | Material, order, step and preparation at seven dates. `initial,received` are energies. `peak,when,trough` track net work including the start. `error` tracks sampled whole energy drift. `balance` checks the cut and local reconstruction. |
| [meter.csv](meter.csv) | 999 | First reconstruction over 128. `exact` uses the correct law at the stated rounding quantum. `order` assumes the other order. `spring` assumes strengths 4 and 4.04. `opposed,silent` count reversed and missing active signs. `max,mae` measure absolute tick error. |

## Matched copies · [generator](../../research/aether-cradle/examples/cradle_population.rs)

| File | Rows | What to read |
|---|---:|---|
| [population.csv](population.csv) | 232 | Each row uses 65,536 draws. `se` is the standard error of the mean work. `prediction` is the second-moment calculation. `sd_blank` is the predicted single-trial spread, −1 where inapplicable. `effect,se_effect` use within-draw differences. `kinetic` is the combined kinetic change. `above` means W ≥ 0.1. `u_only,v_only` require the other to pay. `turns_out,turns_in` count negative to positive and positive to negative changes from the control. Sign counts ignore magnitudes ≤ 10⁻¹⁰. |
| [distribution.csv](distribution.csv) | 5,104 | Same keys. Bin 0 holds W below −0.5, bins 1–20 are left-closed intervals of width 0.05 and bin 21 starts at +0.5. |
| [copies.csv](copies.csv) | 832 | Individual costs, control, work, effect and split for the first 32 draws of each standard preparation through 10 and 64. |

## Missing dates · [generator](../../research/aether-cradle/examples/cradle_blind.rs) · [partner construction](BLIND.md)

| File | Rows | What to read |
|---|---:|---|
| [initial.csv](initial.csv) | 468 | Two selected states at tick 0, one scaled coordinate per row. The [position solver](../../tools/cradle/replay.rs) starts from these values. |
| [blind.csv](blind.csv) | 513 | Both local records at every tick. `seen` selects five. `xv` is L speed. `w1,w2` are direct accounts. `i1,i2` are reconstructed from every interval. `gap` is the largest local coordinate difference at this tick. |
| [cadence.csv](cadence.csv) | 34 | Change stride, channels, integration order or grid. `held` reuses a pair. `refitted` searches again. `basis` is the number of accepted directions. `observed,between,all` are maximum gaps at the selected dates, outside them and across all four channels at all dates. `round_gaps` counts dates disagreeing at six decimals. `e1,e2` are initial receiver energies. `opposite` counts tick endpoints where the product of cumulative payments is below −10⁻¹². |
| [partners.csv](partners.csv) | 10 | Five strides with and without a writing. `flip` counts opposite signs. `clear` also protects rounding margins. The `effect_` columns test causal differences. `rms_gap` compares payments. `max_shift` bounds the estimated change in observations from the projection. `replays,error` refer to direct checks of selected pairs. |

## Rounded consecutive readings · [generator](../../research/aether-cradle/examples/cradle_gauge.rs) · [inversion](SIGHT.md)

[intervals.csv](intervals.csv) has **294** rows. Two histories, seven rates, seven quanta and three schedules. Mixed order is hand, probe, hand repeated. `raw,stable` sum the two point estimates. Active magnitudes exceed 10⁻⁹. `silent` counts drops of the second estimate. `forced,unknown` count determinate active signs with the order supplied or withheld. `identified` counts ticks excluding the wrong order. `lower,upper` and `either_low,either_high` are sums of bounds in the two cases. `miss` is the worst positive violation of the known-order interval, or zero.

## A third body · [generator](../../research/aether-cradle/examples/cradle_bridge.rs) · [selection](CRADLE.md)

Here `net` refers to **F and its spring**. `port` is the work on the entire receiving side including F. `forward,reverse` count transfers at F. `tuned` uses κ = 1/2. `unit` uses 1. `near` and `off` set the weight at U to 0.55 and 1. `single` also takes weight 1. `finer,fine` have rates 64 and 128. `chosen` selects the date 98.1875.

| File | Rows | What to read |
|---|---:|---|
| [tuning.csv](tuning.csv) | 11 | Cold mean over 32–128. Peak energy in that interval, its tick and components. The two gross accounts and end energy run through 128. |
| [follower.csv](follower.csv) | 3,084 | Six tuned histories sampled every eight ticks and at 3,142. `f,u,v` are scaled link extensions. `relative` is energy in the difference mode. `gap` compares F coordinates with their control at the shown tick. |
| [returns.csv](returns.csv) | 770 | Ten rigs, eleven preparations and seven dates. `peak,when,after` give the highest E_F, its date and the lowest subsequent value so far. `relative,f_gap,hand_gap` are running maxima. `first` uses the spring alone. |
| [selectivity.csv](selectivity.csv) | 176 | Each row uses 32,768 draws. `expected` is computed from optical and receiver responses, including the sampled mixed moment for `both`. `half` counts E_F ≥ 0.5. `spring` counts spring energy ≥ 0.5. `extra,lost` compare that mark at the appointed date. `pays` counts marked net payers. |

## Looking at every tick · [generator](../../research/aether-cradle/examples/cradle_window.rs)

| File | Rows | What to read |
|---|---:|---|
| [excursions.csv](excursions.csv) | 9 | 4,096 draws each. `hit` includes marks at release. `positive` concerns the side of first arrival. `repeated` requires a return. `last,gone` split all hits. `extra,missing` compare ever marked. `paid` counts payers at the first mark. `returned` means lower work at the end than at that mark. `ticks` counts marked samples across all draws. `hit_sum` sums W at first marks. `stopped` uses first mark or end. `close` always uses the end. |
| [waiting.csv](waiting.csv) | 153 | First visits at tick zero and then in successive intervals of 256 ticks, including the right endpoint. `cumulative` counts draws once. |

## Change of stiffness · [generator](../../research/aether-cradle/examples/cradle_joints.rs) · [joint law](MIXING.md)

| File | Rows | What to read |
|---|---:|---|
| [joints.csv](joints.csv) | 288 | Cold and seed 0, three laws, six configurations. `depth` locates the bond, `depth_c` the end of C. `peak` tracks E_F. `hand,f_gap` track differences against blank. `reversal` checks the return under speed reversal. |
| [mixing.csv](mixing.csv) | 3,120 | Base rig, cold and seed 0, at whole times and the chosen date. `a,c` are physical joint extensions. `hand,probe` are B and X. |
| [mixtures.csv](mixtures.csv) | 24 | 256 warm draws per row. `seen,noticed` count changes at F and the hand respectively. `mark` is present at the date. `hit` includes earlier visits. `extra,lost` compare ever marked. `a_plus,c_plus,a_end,c_end` count positive extensions initially and at the date. |

## Following a loss · [generator](../../research/aether-cradle/examples/cradle_missing.rs)

| File | Rows | What to read |
|---|---:|---|
| [search.csv](search.csv) | 512 | Unwritten and opposite peaks with their original signs. Two consecutive blocks of 256 seeds. `mark_blank,mark_old` give W_F at each first mark, zero as a placeholder if its tick is −1. |
| [refinement.csv](refinement.csv) | 96 | Seeds 0 and 159. Six rates, two orders and four launches. `peak` keeps the sign at the maximum magnitude. `at_first,at_peak` are net work at two potentially different dates. |
| [edge.csv](edge.csv) | 9,798 | Same two seeds, default rate and order. Every fourth tick, plus every endpoint whose scaled extension exceeds 0.95 in magnitude. Compare rows by tick, since the output spacing depends on the history. |
