# Reading the 21 tables

[Stylus](README.md) · [Selection and grids](SEARCH.md) · [Reproduction](CHECKS.md) · [Seven writers](../../research/aether-stylus/examples/)

There are 55,773 rows excluding headers. A row can describe a material setting, a whole trial or a single time sample. In particular, the count of equal observations in the ring comes from comparisons made **during** the run. Only selected samples of those trajectories are stored here.

## Conventions

* Times are integer updates at $64q$ steps per unit of time, with $q=4$ unless specified. The initial state is step zero. Event dates of zero mean absent through the horizon or already present initially. Check the preparation and entry count. A `rest` of zero means that rest was not certified.
* $x=H-P$, $y=R-P$, $g=x-y$, $d=D-P$. One mark is $\theta=10^{-5}$. Tables generally report raw displacements, speeds, impulses, forces and energies. Divide displacements by $\theta$ and energies by $\theta^2$ for the units of the [observatory](index.html). Exceptions below concern material settings and the two survey tables.
* The three bands are negative at or below $-\theta$, positive at or above $\theta$ and blank in between. `first` on a coordinate records the first entry into a marked band, `loss` the first transition to blank and `again` the first subsequent entry of the original sign. `entries` counts all entries of either sign. `low` and `high` are signed extrema, `peak` an absolute magnitude.
* `touch`, `open`, `next` follow the first stop impulse, its release and the next encounter. `contacts` counts resolved episodes. `dry`, `slip` and `num` distinguish dry friction, interface dissipation and integration loss. `dE` and `dP` are ledger errors. `local` and `force` bound single-step balance errors. `flux` is net incoming wave work. `tip` and `heel` (or `foot`) count signed work toward the original triple relative to its centre speed.
* A flag is 0 or 1. `test` means a future rest bound was evaluated. `fixed` requires the margins to pass. Unavailable bound columns are placeholders. Always inspect `test` first. A failed test leaves the future open.

## Isolated preparations

| Writer | Table | Rows | Scope |
|---|---|---:|---|
| survey | [fall](fall.csv) | 5,832 | Original release to time 16 |
| survey | [strong](strong.csv) | 5,832 | Same rows at 2.5 times the velocity |
| twins | [fixtures](fixtures.csv) | 72 | Nine preparations and eight mounts |
| twins | [twins](twins.csv) | 1,008 | Both sides on seven meshes to time 40 or isolated rest |
| twins | [comparison](comparison.csv) | 504 | One comparison per pair |
| twins | [readings](readings.csv) | 5,314 | Six detailed nominal runs, steps 0 through the earlier of joint completion and 1,250 |
| twins | [work](work.csv) | 35 | Interval from immediately before the later encounter to a target |
| twins | [direction](direction.csv) | 455 | 65 changes of relative velocity on seven meshes |

In the surveys `H_` labels the moving-hand preparation A, `R_` the moving-ruler preparation B. `m,k,f,K,play` mean detector mass, stiffness, dry force divided by $\theta$, stop stiffness and half clearance divided by $\theta$. The two sets of endpoint `x,g,d`, `min_before`, `peak_d` and `cut_x` are **in marks**, printed to nine decimals. `cut_band`, `free_x`, `free_d`, `other_x` and `other_d` are bands. `cut` disables the stop at first release on A. `free` and `other` have no sensing stop from the start on A and B. `quiet` requires both free readers to stay blank. [Read and return](SEARCH.md#a-detector-for-the-original-release) are selection filters. `settled` adds rest of both A controls to `return`. `crossed` requires a return and a strictly negative minimum before recovery.

In `fixtures` the dry force, clearance and offset are **raw**. In `twins` side 0 is A, side 1 is B. `cut` gives the intervention step. `min_before` concerns the hand before its first recovery. `inflow` and `return` accumulate the two directions of the net tip and foot work separately. `peak_reader` starts at the first update. In `comparison`, `g_diff` counts unequal gap bands, `peak_gap` measures the largest raw gap difference and `d_distinct` dates the first unequal reader bands. `old_until` and `old_full` compare $x,y$ to the fused reference before first touch and over the run. `old_signs` counts changed gap bands against that reference across both sides.

In `readings` the four speeds `h,r,v,p` belong to H,R,D,P on A. `other_` gives B. `tip,foot` are cumulative. `impulse` is the current stop impulse. `store` includes the jaw. The [recovery ledger](RECOVERY.md) defines `core,reader,kinetic,need,paid,loss3`. In `work`, `before` precedes retouch and `t` is hand recovery if available, otherwise gap recovery or rest. `zero` is the first sampled $x\le0$ by that target. The direction intervention is at `step`. `rel` is the original relative velocity. `E0,P0` are post-intervention values. Later event times in this table are **relative to the intervention**.

## Transmission

| Writer | Table | Rows | Scope |
|---|---|---:|---|
| relay | [transmission](transmission.csv) | 154 | Eleven loads, both sides and seven meshes |
| relay | [mounting](mounting.csv) | 1,309 | Speed, clearance and impedance sweep |
| relay | [lengths](lengths.csv) | 384 | 96 flight lengths on four meshes |
| relay | [strand](strand.csv) | 2,048 | Every nominal short-line step through joint rest |

`length` counts one-way cells at $q=1$. Multiply by $q$ for ticks. `z` is impedance per strand. `play` and far dry limit `f` use units of $\theta$. `mu` is the reduced mass at the far end. `sent,arrived,moved,back` date the first outgoing component, arrival, remote motion and arrival back at the source. Unprefixed `first,loss,again,entries` refer to the **far** extension. `far` is that extension, while `remote` in the transmission summary is its terminal energy. The last five comparison columns measure gap difference, sums of the signed reader, receiver and outgoing components, and the residual of exchanging the old coordinates. See [both terminals](TRANSMISSION.md).

In `strand` the speeds have the same names as in `readings`. `in_` and `out_` are the positive strand at both ends. `remote` here is the extension, `speed` its rate. `impulse` is the near stop impulse. `slip,dry,numerical` are charges for the far end on that step.

## Light and finite supports

| Writer | Table | Rows | Scope |
|---|---|---:|---|
| waves | [level](level.csv) | 3,584 | Equal branches at C, time 48 |
| waves | [round](round.csv) | 3,584 | Unequal branches at C, time 48 |
| exchange | [exchange](exchange.csv) | 7,168 | Same rows with crossed responses, time 48 |
| light | [support](support.csv) | 390 | Six selected road and material pairs with controls |
| light | [flights](flights.csv) | 13,080 | Selected nominal `bare` samples for four wirings |
| light | [sources](sources.csv) | 2,988 | 332 earlier first strikes, three instruments and three modes, time 64 |
| ring | [ring](ring.csv) | 235 | Comparisons of stations 0 and 1, time 320 |
| ring | [seats](seats.csv) | 705 | Three station ledgers per ring |
| ring | [pairing](pairing.csv) | 1,092 | Nominal `mixed` and `opposite` windows on row 3327 |

Join by road and one-based `id`, adding `mode,q,history` where applicable. In the road grids `j` is stop stiffness and `c` is half clearance in marks. `f` is dry force divided by $\theta$. `pre_` samples the last step before C can receive a return. `free_` removes the sensing stop and `cut_` collects early waves. In `exchange` the free companion is the other end of the crossed pair. `sent` dates the first unequal outgoing components. Signed energy and impulse are net exports from the attached side. Errors sum the two budgets.

In `support`, `first` and `answer` date first arrivals at C and back at B. `g_motion` detects any nonzero gap. `out_diff` concerns crossed emissions. `last_slide` concerns relative motion at C. `other_` is populated on crossed runs. `until` gives the horizon. In `flights`, `vp` is foot velocity and tip and foot work are per step. In `sources`, `row` numbers the filtered [Felt records](../felt/roads.csv) with path `step` and mesh 4. `launch` belongs to the optical history. Mechanical time begins again at release.

In `ring` the nine fields from `B_in` through `sent` are **first unequal dates**. `n_` counts unequal bit patterns and `max_` measures absolute differences. `equal` concerns only the four displayed quantities. `touch0,1` and `move0,1` date last contact impulses and last reader slip. `space,margin` take minima from `after` through the end. [The bound](RING.md#what-prevents-a-late-disclosure) explains `u,diff,peak,acc`, static loads and slack in the ledgers. `export_E,export_P` include signed exchanges between stations. In `pairing` the suffix is the station number. `v,f,p` mean reader speed relative to P, required dry resistance and foot speed. `B,C` are arrivals at those points, `j` is stop impulse and `out` is C's outgoing component.

`flights` and `pairing` retain every nominal step at 2,720–2,960 and 6,816–6,960, plus every 32nd step through 8,192 starting at 2,720 and 2,688 respectively. Use the [trace commands](CHECKS.md) for intermediate samples.
