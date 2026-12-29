# Reading the thirteen tables

[Tether](README.md) · [Checks](CHECKS.md) · [Search](SEARCH.md) · [Materials](../../research/aether-tether/src/setups.rs)

All times refer to the old optical preparation. `n` sections make one time unit, `q` mechanical ticks make one section. Tick $j$ labels the interval ending at $j/(nq)$. Divide tick dates by `q` for the dates in the notebook. The horizon is time 48. A zero event date means the event was absent through the horizon. Signed velocities, impulses, work and extrema may also be exactly zero.

The nominal case is `base,64`. A main group uses four mechanical steps and the `start` convention for the rubbing hands. The `end` convention samples the flight flag at the other edge of each mechanical step. The complete input and the reserve are the [same preparations](../witness/TABLES.md) used in Witness. Each group runs `live,once,late,bare` in that order.

## Main comparison

The common key is `case,n,device,q,edge`. Adding `past` identifies one history. There are 83 settings on 15 devices and 140 further groups on meshes 32, 64, 128 and 256. The further groups use `echo,short,pure,phantom,duet`, each at 2, 4, 8 and 16 steps with both conventions, omitting the repeated main row.

| Table | Rows | Content |
|---|---:|---|
| [runs](runs.csv) | 5,540 | First tick of each event, the actual impact `time` in time units, signed incoming `speed`, string energy `stored` at joint rest, displacement `x` and retained pointer energy `work` at the first clear reading. `low,high` include zero and only return excursions. |
| [ledger](ledger.csv) | 5,540 | Initial energy, absorbed light, terminal mechanical energy including the line, seven heat contributions, final line energy and signed momentum, net work `back` from string to pointer, final residual, line drift in energy and impulse, peak local energy and force-impulse residuals. |
| [windows](windows.csv) | 1,385 | **Whole sections** for the last section of the distinguishing burst, next light, common quiet, simultaneous rest of both ends and common first reading. The groups count paid histories, correctly oriented strikes, correct first signs, `stayed` and `isolated`. `four` and `pair` test the old joint condition on all four histories or just `once,late`. |
| [rest](rest.csv) | 104 | Four dark continuations of 26 base states. `removed,impulse` measure motion taken out by the lab. `max_delta` compares pointer displacement with the ordinary illuminated continuation. `first_change` compares displacement **or velocity**. |
| [trace](trace.csv) | 5,448 | Whole sections 1630–2310. Eight runs show the guide, eight observer coordinates, striker velocity, far displacement, velocity and energy, line energy and lamp momentum. |
| [waves](waves.csv) | 16,134 | Sparse velocity samples at every mechanical tick from the strike through section 2310 on those runs. Missing entries in this interval are zero. `launch,left,right,return` enter the first span at the near end, the first span at the join, the second span at the join and the second span at the far end. |

In `runs`, `strike` is the containing tick. `halt` is the spent striker. `join,far,near` are the first incident waves at each location. `moved` is the first nonzero terminal state and `seat` the first free arrest. `quiet` is local rest before any return. `both` additionally requires an actual arrest and a still mass. `wake` is its first renewed motion after that cut. `pull` is the first positive work on the returning guide. `clear` is the first of `positive,negative`.

`stayed` requires a joint rest before positive work and a clear reading without any intervening restart of the far mass. It does not require the right sign. `isolated` further requires correct incoming and outgoing signs and the joint rest and reading inside the gap. `four` instead requires a common **local** quiet sample before any return and a later common section on the first uninterrupted correct excursion before further light. It does not require the far end to stop.

## Material controls

All speeds are one except `slow`. The first impedance is 8, the dry brake is 0.0015. The mass and stiffness below are those of the reporting load. The switch to a different material takes place before launch. No device changes material while it runs.

| Name | Lengths | Second impedance | Mass, stiffness | Grip or end |
|---|---|---:|---|---|
| `echo` | 21/16, 1/2 | 24 | 1, 512 | 1/2 |
| `uniform` | same | 8 | 1, 512 | 1/2 |
| `reverse` | same | 8/3 | 1, 512 | 1/2 |
| `sink, fixed, free` | same | 24 | inactive | matched, fixed, free |
| `ring` | same | 24 | 1, 512 | 1/2 without the catch |
| `slow` | same | 24 | 1, 512 | 1/2 with both speeds halved |
| `drag` | same | 8 | 1, 512 | 3/4 |
| `short` | 13/16, 1/2 | 8 | 1, 512 | 3/4 |
| `short-sink, short-pin` | 13/16, 1/2 | 8 | inactive | matched, pinned with grip 3/4 |
| `pure` | 13/16, 1/2 | 8 | 1, 512 | 1/2 |
| `phantom` | 11/8, 5/8 | 8 | 16, 24 | 1/2 |
| `duet` | 21/16, 11/8 | 6.75 | 48, 24 | 1/2 |
| `cross`, separate follow-up | 1, 5/16 | 8 | 48, 8 | 0.51 |
| `phase`, staggered exchange | 1, 5/16 | 8 | 24, 24 | 0.525 |

## Copies, pilot grids and exchange

The next four tables use the bare road, mesh 64. The first eleven columns identify the experiment. `split=line` means path and mass, `split=ends` means pointer and mass with a common intervening wave. `shift` delays the laboratory cut in whole optical sections. The [protocol](PROTOCOL.md) fixes the sign convention and the [search record](SEARCH.md) defines all grids.

| Table | Rows | Content |
|---|---:|---|
| [search](search.csv) | 960 | First three complete grids. `prior` means the return arrived too soon for the path cut, or the pointer already cleared before the endpoint cut. `spent` means the mass no longer holds energy. Quantities after the status are placeholders in rejected rows. |
| [cuts](cuts.csv) | 312 | Two selected examples, refinement, grip, material and delayed cuts. `late` means the cut is outside the dark window. `one,two,background,full` are maximum positive displacements including zero. `at_one,at_two,at_base` are simultaneous values at the first clearance. `nonadd` is the signed residual there and `peak_nonadd` its largest absolute magnitude during the continuation. `road_delta` compares displacement against the ordinary uncut road. |
| [branches](branches.csv) | 2,232 | Eight arms per eligible cut. `f1,f2` scale the two motions. `removed,impulse` are signed withdrawals. `flip1,flip2` reverse one motion. `scale1,scale2` give that motion the pair’s original energy. `peak` dates a positive maximum, with zero for no positive excursion. |
| [mix](mix.csv) | 2,479 | Displacements from the two chosen cuts through time 48 at whole sections plus the cut and the first clear tick of the intact case. `ordinary` follows the original light. Other columns follow dark copies. |
| [calibration](calibration.csv) | 540 | Additional uniform-string search. `offset` here is in **time units** after the start of the returning interval. `margin` is in marks. The five `strong` rows pass the bare-road test. Genuine early histories are checked separately on the chosen apparatus. |
| [exchange](exchange.csv) | 1,740 | 87 groups of 20. Four uncut histories, then each of two hosts with either recipient and four endpoint controls. `offset` here is in **optical sections** from the start of the first returning interval on the bare road. Each direction keeps its own line throughout the swap. |

In `exchange` the cut state columns describe the pair before the endpoint controls. `exchange,impulse` are signed withdrawals in the swap. `balance` is the joint energy difference. `removed,taken` are the additional energy and momentum withdrawn for an endpoint control. `changed,max_delta,nonadd` refer to the full comparison for that host and donor and repeat on the four rows. `changed` compares both pointer coordinates, `max_delta` only displacement. `high,low` include zero and the post-cut motion. The control copies start below the clearance. The `road` rows have zero placeholders for intervention fields. The second refinement series takes the two exchange times over five clocks and two rubbing conventions, sharing the two main rows with the 69-date sweep.

## Two launch ages

[Phase](phase.csv) contains 1,084 rows. The first 1,024 pair eight materials and eight offsets on each side in both directions. The remaining 60 compare three exchange schedules at five step sizes and two friction conventions, again on both sides. The [additional bench](../../research/aether-tether/examples/bench/phase.rs) uses exactly the same transport as the previous exchange.

* `bare_tick,late_tick` are ages since launch in the two laboratory copies at the exchange. `shift` uses distinct ages. `younger,older` align both preparations at the smaller or larger of those ages. `host` names the pointer being followed. Dates after the exchange are on that host’s clock in the laboratory.
* `live,once,late,bare` are the signed first displacements of the four untouched histories, zero for a blank. `bare_high,late_high` are the unaltered positive maxima. All 512 pairs had two eligible cuts. Both had motion at both ends and no previous reading.
* `energy,impulse` are the signed withdrawals from the host. `balance` is the combined energy change of the two copies. `changed` is the first difference in either pointer coordinate compared with the unchanged host. `first,x,positive,negative,low,high` describe the intact mixed case after the cut.
* `pointer,recipient,line` give the positive maxima in the three controls. Each keeps all travelling waves. The last three columns date their first positive marks. `at_*` gives simultaneous displacements at the first full mark or zero placeholders if absent. `nonadd` is the largest absolute discrepancy after subtracting the common line once. `error` is the largest absolute energy residual of the seven continuations. [Independent phase checks](../../tools/tether/phase.rs)
