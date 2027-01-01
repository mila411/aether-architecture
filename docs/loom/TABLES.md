# Loom data dictionary

[Overview](README.md) · [Reproduce](CHECKS.md) · [Exact columns and checks](../../tools/check_loom.rs)

The **25 CSV files contain 70,997 rows**. Multiple dates, copies, interventions and step sizes share initial conditions. Row counts are not numbers of independent experiments. Each group below names a Rust example with the prefix `loom_`. Each CSV has a header. Sites and seeds start at zero. With no claim to physical units, speeds and dates use the dimensionless law in [MODEL](MODEL.md).

## From release to first loss

| Group | Table | Rows | One row |
|---|---|---:|---|
| survey | [survey](survey.csv) | 3,584 | One thermal line, or one signed dose on a matched background |
| survey | [material](material.csv) | 2,816 | One of eleven variations of size, temperature, speed or rate for each of 256 seeds |
| survey | [threshold](threshold.csv) | 30 | One of ten compression levels and three preparations at the same energy |
| reaction | [reaction](reaction.csv) | 4,116 | A free, half, off or one-unit brief response for one first record |
| motion | [duration](duration.csv) | 3,087 | Free, off or quarter-unit early intervention with returns distinguished |
| refine | [collapse](collapse.csv) | 800 | Four rates and four interventions for 46 meetings plus four other seeds |
| refine | [pressure](pressure.csv) | 8,208 | One tick of one intervention in four illustrative histories |

* Survey dates count 1/16 units through 64. `frames` sums place counts over observations, `empty` counts readings with none, `touches` counts held-site readings and `starts` counts fresh runs. `quarter` through `eight` count runs reaching the indicated span once. `longest` counts intervals. `born` precedes the first one-unit confirmation. `loss` and `gone` are absolute dates of first loss of side and first loss of shape after that confirmation. `partner` tests the equal-energy alternative. The threshold table uses `seed` as a level index.
* In reaction, duration, collapse and pressure, elapsed ticks are measured from the first confirmation at `rate` per unit (64 unless given). The launch date `t` or `old` still counts sixteenths. `loose` or `lose` measures loss of side. `collapse` or `first` measures loss of a minimum. `flat` is the first nonnegative A. `fold` estimates the disappearing side from B. In duration, zero means unresolved or unseen, `opposed` compares the estimate with the original sign, `long` dates the first full absence to its beginning, `return` dates the first new double minimum, `missing` counts absent ticks and `changes` counts toggles.
* `free` means natural reaction. `off` cancels the excess pressure for eight units. `half` cancels half that component. `brief` lasts one unit and `early` lasts a quarter unit. `work` or `labour` is signed laboratory input. `given` sums positive net inputs per integration tick. Event work fields are zero if unseen. In pressure, `a,b` are conditional A,B and `v` is ż. `disc` is Δ. A missing reserve is printed as zero in this series. Elsewhere `a,b` may also denote sign labels or mass-scaled velocities, as specified below.

## Through the disappearance

| Group | Table | Rows | One row |
|---|---|---:|---|
| history | [elsewhere](elsewhere.csv) | 1,029 | One free history after a unique first confirmation |
| history | [partners](partners.csv) | 504 | One successful equal-energy construction, including every failed meeting |
| refine | [refine](refine.csv) | 184 | One of 46 one-unit meetings re-examined at one of four rates |
| motion | [passage](passage.csv) | 3,246 | A dated pair, sampled densely near transitions and throughout 1624 |
| motion | [snapshots](snapshots.csv) | 384 | Two full states, one site at a time, on four dates in each of six pairs |
| local | [nearby](nearby.csv) | 792 | One of the six pairs, one copy and one disturbance or pressure control |

* `old` counts sixteenths from thermal release. Later dates count sixteenths from the fork, including `quiet` (the **end** of the first half-unit gap). `next` allows shared supports and `far` excludes them. `past` counts consecutive intervals for the alternative before the fork. `inception` records an earlier single minimum. `short`, `one` and `two` are the first joint disjoint confirmations at each duration. `a` and `b` on meetings are output signs in the two copies. Count ties before using any place.
* In partners, `bound` is the minimum sampled curvature coefficient A in the first gap. In refine and later tests, `bound` is a **different quantity**, the lower bound on −Δ across integrator drifts. `prior` and `after` are minimum reserves at step endpoints. A failed fixed side has margin −1. `receiver` is the absolute height difference at the future site at gap end. `distinct` is the largest state component difference there over the full line.
* Signed dates in passage and snapshots reconstruct the past by reversing velocities and then restore the forward velocity convention. Sort by `t` before plotting. `difference` is half the squared distance in (a,b,e,y) summed over sites. `near_old` and `near_new` restrict that sum to three entries centred on each point, including each entry's outgoing bond. The energy columns instead include three kinetic terms and the two **internal** bonds.
* Nearby reports angle in radians. Bond −1 marks the reference or a counterforce. `off` is its duration in ticks at 64. `lost` counts those same ticks. `gain` compares the later triple to its energy at the fork.

## The constructed history

| Group | Table | Rows | One row |
|---|---|---:|---|
| screen | [screen](screen.csv) | 2,240 | One cold parameter setting |
| train | [train](train.csv) | 768 | One shortlisted setting, seed and temperature |
| reserved | [reserved](reserved.csv) | 15,365 | One independent background condition and one of five launch choices |
| forward | [replay](replay.csv) | 2,558 | A paid copy and rate, its free replay and two separate interventions |
| forward | [flight](flight.csv) | 3,076 | A reading in either polarity of the cold or first T = 1/4,096 example |
| forward | [launch](launch.csv) | 288 | A site at one of six dates on each of those four paths |
| forward | [translations](translations.csv) | 48 | One of twelve rotations of a complete path |
| local | [writing](writing.csv) | 6,990 | One of three dates for an attempted alternative old height |

* `id` indexes the [parameter grid](SETTING.md). `p1,p2,f1,f2` give the first remote site per arm and sign, with −2 for a tie. `back` and `next` are positive magnitudes in sixteenths about the middle. `pa,pb,fa,fb` are the two earlier and two later signs. `first` requires both arms of both signs to be first anywhere in the search from zero. `result` gives the first failed stage or the direction. `paid` adds the work test. Filter by the stage before interpreting zero placeholders.
* In replay `loose,lost` and `off_loose,off_lost` count ticks at the specified rate after the old interval ends, up to the middle. `swapped` measures the opposite sign after exchanging two speeds. `off_min` tests the original sign after quarter-unit relief. `left,right` are signed work on the new triple. `middle_error,final_error` are maximum component errors. In translations `first_gap` is the first disappearance **at the old site**, in ticks from the old confirmation. `error` there measures deviation from the translated motion.
* In writing `offset` counts 64ths into the old interval. `exists` is required before using any later columns. `same` and `flipped` are margins in the original new window, with −1 for failure. `cost` is the energy difference at the fork. `error` is the final signed energy residual.

## The reader with no middle date

| Group | Table | Rows | One row |
|---|---|---:|---|
| blind | [blind](blind.csv) | 6,150 | One line, two candidate events and the later pairing decision |
| orbits | [pulses](pulses.csv) | 72 | One initial site in one of six single-pulse histories |
| orbits | [orbits](orbits.csv) | 4,614 | One observation through time 48 in those six histories |
| orbits | [receivers](receivers.csv) | 48 | Original holding intervals and reaction controls at four rates |

In blind, `first,second,gap` count sixteenths from release. `n1,n2` count simultaneous confirmations, `i,j` give sites, `a,b` give signs. `result` scores the individual. Count `pair` only once, for example at `copy=0`. In receivers, `off=true` cancels excess pressure for a quarter unit from the first confirmation. `longest` is a number of **samples**, so a positive run spans (longest−1)/rate. `signed` counts held samples of either sign at the destination from the original gap end onward.

Across the tables, −1 in a date or location indicates unavailable within the observation horizon. Copy 0 is A. Copy 1 is B. Full state files use (x,y,a,b) in the [model convention](MODEL.md). In the spatial strings `o` means one minimum, `u` two without a hold, `p` held above the saddle and `m` held below. These labels exist only in the laboratory. Numerical checks apply to the original tables. The [browser extract](index.html) shortens some display values.
