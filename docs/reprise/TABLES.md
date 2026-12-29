# Reprise measurement index

[Notebook](README.md) · [How to reproduce](CHECKS.md) · [Generator](../../research/aether-reprise/examples/reprise_measure.rs) · [Independent reader](../../tools/check_reprise.rs)

Seven tables contain 33,411 data rows. Each is plain UTF-8 CSV with one header. Dimensionless time is section divided by $n$. Event dates such as `at` are already in **fractional sections**. Integer dates are end-of-step samples. The cut is $48n$ sections. A zero event date means absent by the cut. A zero velocity, displacement or energy is a physical zero. An empty sequence is written `-`.

| File | Rows | Unit of observation |
|---|---:|---|
| [runs.csv](runs.csv) | 3,768 | One complete history |
| [contacts.csv](contacts.csv) | 19,309 | A strike, seating, return or pass |
| [windows.csv](windows.csv) | 942 | The four histories under one optical and mechanical setup |
| [trace.csv](trace.csv) | 4,988 | One recorded section, original mesh 64 |
| [cross.csv](cross.csv) | 20 | A continuation after section 1956 |
| [changes.csv](changes.csv) | 3,720 | One history in a one-parameter change |
| [residue.csv](residue.csv) | 664 | One history near equal mass |

## Shared keys

The first three tables join on `case,n,device,steps,edge`. Add `past` to identify an individual history. The histories in order are `live` (present throughout), `once` (lifted after the first compression), `late` (fitted later) and `bare` (absent throughout). The expected first return signs are `P P N N`. The bench uses positive and negative **velocity** on a paid centre crossing to write `P` and `N`. A visible reading also requires displacement.

Use [the Witness optical key](../witness/TABLES.md#optical-boundary). There are 32 base meshes, three narrow entrances, 18 changes of dose, 18 changes of tap, four finer meshes and eight imbalanced preparations. The four [input tables](../witness/TABLES.md) are shared with that experiment. There are 332 optical histories. The reserve was already known when Reprise was designed.

`steps` splits one optical step into 1, 2, 4 or 8 mechanical steps. `edge` chooses the start or end of each mechanical step to sample whether the pointer is in flight for friction on the two shafts. All 83 settings use ten devices at `1,start`. Four base meshes (32, 64, 128 and 256) also use seven additional timing conventions for `recall`, `hold`, `stiff` and `heavy`. Thus $830+4\times4\times7=942$ groups.

| Device | Change from the matched device |
|---|---|
| `recall` | $M=1$, $k=0.45$, $b=3200$, $F=0$, $e=1$, seat coupled |
| `linear` | $b=0$ |
| `stiff` | $b=4000$ |
| `light`, `heavy` | $M=0.5$, $M=2$ |
| `mixed`, `hold` | $F=0.0003$, $F=0.02$ |
| `soft` | $e=0.5$ |
| `open` | Exchange on the first strike only. Disconnected seat. |
| `absorber` | Fixed dissipative stop with no moving recipient. |

## Ledger and scores

In `runs`, `hit` is the integral section of the first strike. `at,speed,received` give its fractional date, incident pointer velocity and recipient energy. `seat` is the pointer's first seating. `first_pass` includes empty crossings. `back,work_back` describe only the first successful return. `signs` contains every paid return and `misses` counts empty passes. `quiet,until` and `read,last` bound the first uninterrupted qualifying runs of local rest and legible first stroke within the dark gap. The latter uses the expected sign on that road.

`held` gives the first sampled static nonzero mark. `y,u,strain` give final recipient position, velocity and elastic energy. `stored` includes all remaining mechanical energy of the lamp apparatus. `drag,impact,seat_heat,rub` separate dry friction, contact losses, seating and hand dissipation. `error,impulse` are the maximum absolute energy residual and common-coordinate collision residual. A cut with nonzero strain and nonzero speed is still in motion.

In `contacts`, `k` is the containing section. `at` is the event date. `event` specifies the contact. `speed` is the signed incident velocity of the pointer for a strike or of the recipient for a return or miss. `work` is what the other body receives. Seating records zero in both columns. The seat removes mechanical energy into `seat_heat`. An absent row cannot stand for a failed or pending job.

In `windows`, `end_burst,next` refer to the first optical burst distinguishing the removed and late preparations and the next absorption on any of the four roads. They are zero on the three narrow settings. `paid,oriented` count positive acquisitions and incident velocities with the expected sign. `first` requires both for all four. `matched` requires each first pass to pay with the opposite sign to the real strike, even on an incorrect road. `quiet,until,read,last` are intersections of the individual windows. `pair_` fields use only the removed and late roads. `pair,four` require correct paid inputs, a matched first return, common rest and a subsequent common clear reading in darkness for the indicated histories. `held,marks` count stationary offsets, then stationary offsets at clearance facing the expected incoming direction. `returns,misses` count all paid and empty crossings.

## Traces and interventions

* `trace` records input `light`, pointer `guide`, eight local coordinates `R,T,x,v,x_R,v_R,x_T,v_T`, recipient `y,u,strain`, current static flag `held`, cumulative lamp `heat` and axial momentum `axial`. All use one mechanical step and the start convention. Matched histories cover 1440–2032 and 2284, hold covers 1640–1960 and 3072. For `once` the four other devices shown use multiples of four from 1790 onward plus every section from 1950 to 1962.
* `cross` joins `observer` and `recipient` with `operation`. `ordinary` continues the host's optical history. `common` uses the removed road's later light for both. `dark` removes further input. `mirrored` reverses both recipient coordinates in the dark. `open` disconnects the return in the dark. The initial `axial,y,u,stored` describe the host axial momentum, the transplanted state and its **recipient** energy. `at,speed,delivered` describe the return. Suffixes on `x,v,R` give sample sections. `error` uses the post-intervention initial energy.
* `changes` varies just `parameter` to `value` at base 64. `loss` denotes the coefficient of restitution itself. `incoming` is energy received at the strike. `return,work` refer to the first payment back. `visible` is the first legible sample of the individual road. `pair,four` are group results repeated on the four rows. [Values and loops](../../research/aether-reprise/examples/book/changes.rs).
* `residue` uses `mass,drag` for $M,F$ and keeps the other matched settings. `margin` is $F-|U'(y)|$ at the cut. `recall` is the joint four-history score. `retained` also demands a static nonzero mark after one paid return each with zero misses. `resolved` further requires $|y|\ge10^{-5}$ for all four. The primary grid has 84 cells. There are 82 further timing and mesh combinations for the two nominated masses, omitting two duplicates. All group results repeat on the constituent histories.

The [offline room](index.html) selects 6,836 rows and shortens decimal spellings with binary64 round trips. It carries no remote script. [The packer](../../tools/reprise_room.rs) lists every selected column and checks the counts.
