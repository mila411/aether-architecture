# Toll · Table guide

[Reproduction](README.md#reproduction) · [Audit](CHECKS.md) · [Generator](../../research/aether-toll/examples/toll_measure/main.rs) · [Verifier](../../tools/check_toll.rs)

The 27 tables contain **25,908 data rows**. All quantities use the model units of the [contact law](MECHANICS.md). `n` is strips per time unit. Times refer to the launch unless a row is explicitly lap-relative. A dash in a numeric field marks an absent event or missing comparison. A dash in a transcript means silence. Signed histories are literal strings. In a spreadsheet import these as text.

## What an observer gets

| Table | Rows | Reading |
|---|---:|---|
| [observer](observer.csv) | 48 | Eight preparations, six spacings. `before` and `queues` are energies at time 4. Indices of the first difference from `together` and the exclusive end are zero based. `word` includes the later probe. |
| [light](light.csv) | 896 | Passive front samples from t = 0 through 7 exclusive at 2,048 strips per unit. Each row starts a block of 16. `low,high` bound A and `change` counts unequal pairs in the block. |
| [windows](windows.csv) | 456 | Six one-way flights. `start` is acquisition time, `first,after` are the full record's difference boundaries in time. `difference` integrates squared return difference over the suffix. |
| [precision](precision.csv) | 432 | Round to multiples of 1/scale, or leave unchanged at zero. `first,last` are inclusive strip indices after rounding. |
| [inquiry](inquiry.csv) | 194 | Shared late probe on three settled worlds. `extra,hit,peak,energy,rest` describe the fresh one. `unequal` counts strips where the three records disagree. |
| [alias](alias.csv) | 14 | Open, opposite initial velocities. `first` is the first outgoing amplitude. Compare against +4. `distance` integrates squared differences. |
| [standby](standby.csv) | 32 | `same_bytes` compares the passive stream to A at the same start. `passive` is a pipe to Ebb. `live` includes replies. `work` counts useful impacts in the coupled run. |
| [twins](twins.csv) | 56 | Closed, opposite initial velocities. `load` is matched (1), opposite (1/31), weak (15) or strong (31). `at_return` is energy in flight. `late` is the first impact from 4 onward. `unequal,return_diff` compare all four guide values with +4 over the full record and from 4. `light_distance` is the integrated squared difference. `rk_light` is the front error norm. |

## What hits the die

| Table | Rows | Reading |
|---|---:|---|
| [returns](returns.csv) | 102 | Seventeen controls through 32. `at_return,speed` are position and velocity just before twice the flight. `road` includes both legs. `base` is seat heat. `cold_hits,replay_error` use a fresh body on the suffix. |
| [motion](motion.csv) | 4,608 | Nine traces to 8. Every 32nd strip at 2,048. `t` is the right edge. `die,seat` give energy in the block. |
| [recovery](recovery.csv) | 552 | Two open drives to 22. State at the second leading edge, total impacts and control count for the second pulse alone. |
| [chime](chime.csv) | 90 | The old purchase and replacement impact counts. Both facings, both lines, increasing cuts up to the first sufficient energy bound. |
| [alarm](alarm.csv) | 858 | Signed second pulse with a variable launch time. `cost` includes the prime. `blow` identifies only the first strike. Cut at 20. |

## What the road retains

| Table | Rows | Reading |
|---|---:|---|
| [histories](histories.csv) | 280 | Four sign pairs, five couplings, seven writing gains, two grids. `written` counts early blows. `slack` tests the first reflected waveform. `difference` is maximum drift on later laps through 16. |
| [orbit](orbit.csv) | 1,280 | Samples every eighth strip during preparation. `incident` is the negative outgoing side mean that will return after one lap. |
| [leak](leak.csv) | 420 | Independent single questions on laps 1–15. `original` is clamped energy. `road,expected` compare incoming energy and geometric attenuation. `hit` is relative to the selected lap. |
| [selection](selection.csv) | 9,636 | The complete 256-strip query search. `rule` is the bit mask in order `++`, `-+`, `--` from least significant bit. `hit,miss,cold` are signed energy scores for the three histories. |
| [answers](answers.csv) | 216 | Eight selected masks and four fixed delays for three pasts on six grids. `old,query,out,loss,next` balance the query lap. `hit` is relative to its beginning. `again` refers to a repeated pulse. `edges` counts local arrest signatures. |
| [readout](readout.csv) | 2,688 | Twelve traces with time relative to t = 8. End of every 16th strip. `die` is energy in this block. |
| [challenge](challenge.csv) | 130 | Switch from negative to positive at `switch`. `hit` is the writing outcome. `phase_a,phase_b` count read strokes on separate copies at offsets 1/4 and 21/32. |
| [questions](questions.csv) | 256 | Here `phase_a,phase_b` are offsets. `alone_a,alone_b` are single-probe controls. `first,second` count contacts in `[8,12)` and `[12,16)`. `road` is the incident side energy on the second lap. `after` is peak travel in `[16,20)`. |
| [pipes](pipes.csv) | 24 | Separate launcher, field, strike and optical arrest processes. The streams cover writing and reading. `delay` is total launch flight. |

## What a read changes

| Table | Rows | Reading |
|---|---:|---|
| [touch](touch.csv) | 432 | One weak probe. `motion` is maximum displacement, `difference` is integrated squared mean velocity. `change` detects any signal and `detected` requires crossing 1/1024. |
| [wear](wear.csv) | 576 | A train of 32 probes. `paid` is one probe. `signal` is integrated squared mean velocity. `delta,contrast` measure squared waveform distances to the last and first orbits. `tail` is the maximum next amplitude. |
| [shift](shift.csv) | 1,188 | Alternative final probes after `prior` earlier reads. `cost` is for the final pulse. `visible` counts strips above threshold. `edges` counts their runs. `intervals` lists the half-open start-end index pairs separated by underscores. `contact` counts new impacts. |
| [audit](audit.csv) | 276 | Counts and matched optical spacing errors against independent integration. `fine_time,fine_die` compare against a finer guide. |
| [weak-audit](weak-audit.csv) | 168 | Peak speeds, threshold decisions and independent rising-edge counts. The 8,192-strip rows use only the independent solver. |
