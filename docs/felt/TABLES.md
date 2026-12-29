# Reading the Felt archive

[Notebook](README.md) · [Reproduction](CHECKS.md) · [Mechanism](MECHANISM.md) · [Selected examples and searches](SEARCH.md)

The 21 CSV tables contain 46,199 data rows. Each directory used by a measurement program must be new. The [checker](../../tools/check_felt.rs) reads an unmodified repository archive and can additionally compare the outputs of all three programs.

## Conventions

* All tick dates start at 1, with 0 for no event. A final coordinate, energy, force, count or sample index of zero has its ordinary meaning. A missing static certificate is never rounded into a stop. `fixed` is the first **checked** certificate date, sampled every 64 sections. `alone_fixed` and `copy_fixed` in replay, `holds` in marks and `local` in prefix are flags.
* `n` is the number of optical sections per unit time. `strike` is the ending optical tick of contact, at $4n$ ticks per unit time. `q` is the number of mechanical ticks per section. All mechanical runs have 64 sections per unit time, beginning after impact. The samples without a `q` column use 4. The horizon is 4096 sections.
* `case,n,past` identifies an optical input. On live the extra guarded spring is present. On once it is removed after an early load. On late it is fitted later. Bare has no such spring. [Optical controls](../witness/README.md)
* `device` identifies a material, `case_in` a preparation. In the tables without named roads, `case` is the preparation or intervention. These trials use the nominal bare preparation at `base,64`. See [material values](MECHANISM.md#material-values) and [copy definitions](TRANSFER.md#a-cut-with-an-energy-bill).
* Positions in the files are in simulation units. Divide by $10^{-5}$ for marks. The command-line `trace` already scales its six position columns. Scalars named for waves are transverse velocities unless labelled as flux or energy. No temperatures are inferred.

## Main program

[Program](../../research/aether-felt/examples/felt_measure.rs) · [Recording](../../research/aether-felt/examples/book/records.rs) · [Selections](../../research/aether-felt/examples/book/search.rs)

| File | Rows | Interpretation |
|---|---:|---|
| [roads](roads.csv) | 1,392 | 332 histories on four plain paths, plus four additional step counts on 16 nominal runs. `impact,stop` are the Witness reference section and side. `near,far` are first arrivals at A and B. `stop_A` requires zero velocity of both masses. `zero_A` also requires both positions at the origin before return. `rest_AB,blank_AB` require prior B motion. |
| [range](range.csv) | 1,992 | The six named alternatives per history in order are hold main, hold both, echo main, shed main, pair main and pair both. `first` and `blank` are first strike of either mark and first later sample inside the band. `B,pad,C` are final positions. |
| [marks](marks.csv) | 567 | Three sites per named run. `start,first` give first readable tick and signed position. `leave` gives first subsequent blank. `last` is last readable sample seen before termination. `entries` counts distinct readable excursions. `peak` dates the first positive maximum. `last_motion` is the last step with nonzero velocity of either mass. `x,y,v,u` are final hand and shoe positions and velocities. `limit` is the largest statically sustainable hand magnitude. |
| [budgets](budgets.csv) | 189 | 27 preparations at seven resolutions. `packet` is initial speed. `gap,width` count cells. `mechanical` includes the final `field`. Add dry, slip, numerical loss and removed energy to recover `initial`. `sent` sums outward energy past the copy filter. `support` includes the filter impulse. `p1 + support = p0` up to roundoff. |
| [traces](traces.csv) | 20,072 | Selected four-step histories through tick 3328 or earlier termination, sampled every section and on every tick in 668–940 and 2740–2960. Incoming velocities and outgoing `sent` refer to the step ending at `tick`. The positions are after the step. The companion markers and budgets cover the full run. |
| [contrast](contrast.csv) | 42 | Difference between the packet and no-packet worlds for two materials, three preparations and seven step counts. `first,last` cover incoming differences during the first flight. `max_delta_x` covers every step. `max_gain,max_error` use whole time unit checkpoints. `limit` bounds the absolute B hand difference. |
| [replay](replay.csv) | 7 | Measured return on echo, its first and last wave at B's pad, the force ratio and integrated energy, then comparisons with uniform, split-matched and separately prepared controls. `last_change` is the last comparison with distinct B states, including stationary differences. `matched_error,copy_error` are maximum absolute coordinate and velocity differences. |
| [return](return.csv) | 168 | Six positions `first` in sixteenths, fourteen distal impedances and two step counts. `r` is the velocity reflection fraction. `flux` includes every return from the branch, including C if it moved. |
| [retreat](retreat.csv) | 2,048 | The first branch flight. B at `tick`, C at `tick + 2048`. `primary,secondary` are incident at B. `back,sent` are emitted there. `link` is the work of the coupling spring on the shoe during that step. |
| [release](release.csv) | 7 | Sum over the intact retreat, from the sample after `peak` through `blank`. `B0,B1` include both masses and the link. `pad0,pad1` include the shoe mass and its own support spring only. `affected,changed_C,changed_B` are first differences when omitting that interval. `minimum` is the lower bound on shoe supply for the isolated write. |
| [neighbours](neighbours.csv) | 296 | Four instruments, 37 cases each, two time steps. `value` is a material factor or second length. Named path substitutions and reference use 1. For hold and pair the control adds a packet. For echo it matches both impedances. For shed it removes the retreat if available. `control=0` marks an unavailable copy. Columns ending in 2 refer to the control. `passes` is specific to each comparison. |
| [pulse](pulse.csv) | 942 | `gap,width` in sections, signed `fraction` of unloaded shoe limit. At four steps there are 24 positions by 17 strengths on two materials. At 32 steps only gaps for ±0.75 and the strength slice at gap 192 are populated. `energy` is extra initial work. |
| [search](search.csv) | 6,945 | All repeated material products. `series` identifies the base construction in the [search source](../../research/aether-felt/examples/book/search.rs). Friction columns give actual limits. `tested=1` means strict and omit copies were also measured. Zeros in those copy columns otherwise mean untested. |
| [route](route.csv) | 4,032 | `fx,fy` multiply $10^{-5}$. Choices 0, 1, 2 denote no packet, positive and negative. `margin` is the minimum of the B-only and C-only margins, requiring no earlier mark at C in the B-only run. Both certificates and strict positivity are required. |

The neighbour test for hold and echo asks for a positive B record with no blank after first reading and a settled blank after a mark on the control without the early wave. The shed test asks for a settled blank B, continuous retention at C and a settled omission with no C mark. The pair test asks for a settled impact-only run with no C reading and a settled combination that loses B and keeps C. These checks are separate from the broader outcome counts in [the range table](RETENTION.md#how-selective-is-the-result).

## Flight and prefix follow-up

[Program](../../research/aether-felt/examples/felt_limit.rs) · [Interpretation](TRANSFER.md)

| File | Rows | Interpretation |
|---|---:|---|
| [fork](fork.csv) | 7 | Unperturbed and weak packet worlds, with suffix 2 on the latter. `send,arrival` date the first different sample. `change_B,change_C` compare both masses at the named site. `disagreements` counts different three-sign readings through the later certificate. `max_error_C` is a physical position difference. |
| [fork_trace](fork_trace.csv) | 1,855 | Recorded every 16 ticks through 13312 and on every tick in 670–1250 and 2700–3210. All quantities in a row refer to the same tick. The room shifts C by one flight. |
| [fork_checks](fork_checks.csv) | 77 | Seven initial controls and four branch interventions on the packet world, at seven step counts. `B_last` is the last nonzero velocity tick of either mass. |
| [fork_search](fork_search.csv) | 2,441 | Candidate friction values in units of $10^{-5}$. Gap in sections. `short_B,short_C` are the early positions at 3328, or the last fixed state if earlier. The longer run can disagree. [Screen](SEARCH.md#follow-up-after-measuring-the-flight) |
| [prefix](prefix.csv) | 552 | For shed the absorber passes only `(from,to]`. `all` includes the approach, `front` starts after the peak, `back` ends at the first blank. `k` is the movable cut. `local` applies to C alone. All 142 dates at four steps, seven selected dates on each other mesh. |

## Future interval follow-up

[Program](../../research/aether-felt/examples/felt_future.rs) · [Bound](RETENTION.md#before-the-last-return)

| File | Rows | Interpretation |
|---|---:|---|
| [future](future.csv) | 1,992 | Exact match to the six endpoints per history in range. Also supplies each hand and shoe's `x,y,v,u`, static reference pair, energy of the difference `delta`, radii `rA,rB,rC` and hand classes. `open` means the interval cannot decide. `fixed` remains the original certificate. |
| [approach](approach.csv) | 576 | Same bound every 64 ticks on the six nominal bare demonstrations through each certificate. Each row chooses a new comparison state. |
