# Trestle records

[Notebook](README.md) · [Mechanics](MECHANISM.md) · [Selections](SEARCH.md) · [Reproduction](CHECKS.md)

**23 tables, 42,567 data rows.** Each table has a header. Fields are unquoted ASCII. A time in a data row is a mechanical tick after impact unless stated otherwise. Divide by $64q$ to get elapsed time. The seven meshes use $q=2,4,8,16,32,64,128$. The nominal $q=4$ gives 256 steps per time unit. An optical launch tick belongs to the earlier optical road.

Lengths, velocities, forces and energies use simulation units. Divide displacements by $10^{-5}$ for marks. The screening columns identified below are already in marks. In the circuit tables, a missing event has date 0. The calibrator starts at tick 0 and uses −1 for a missing entry or loss. `first` and `blank` give the first visit to a marked band and the first subsequent blank. `entries` counts visits from blank, `last` is the last sampled mark, and `moved` or `slip` in timing columns denotes the last step of relative movement. It need not coincide with a loss. A site can continue in bulk motion.

$x$ denotes the hand minus the foot, $y$ the ruler minus the foot, and `gap` their difference. A foot position or speed uses the laboratory frame. A hand record is for $x$ unless explicitly named as a gap. Band codes −1, 0 and +1 denote negative, blank and positive. Code 9 is undecided. Empty numeric fields indicate an unavailable comparison. Counts are for the saved horizon unless a separate bound applies.

## Instruments

Each name is a preset of the [same local law](../../research/aether-trestle/src/bench.rs). In the ordinary run there are two material operations. `release` detaches the far direct joint before that step. `lift` detaches the feed at B. The times are $172q$ and $180q$ in `cut`. A zero switch time keeps the starting topology. Controls involving a retreat use the dates of the corresponding positive launch. The time window excludes the peak and includes the first blank.

| Name | Material or intervention |
|---|---|
| `initial` | Felt's shed material with mobile feet, free direct terminal and continued feed |
| `cut` | Selected mobile instrument. Release and lift |
| `omit`, `only`, `flip` | Collect, isolate or reverse the retreat emitted by B's foot |
| `reverse`, `balanced` | Reverse the launch or add the equal opposite momentum on A's foot |
| `absent`, `split` | Remove the direct line altogether or split the support at its centre |
| `attached`, `direct` | Keep the direct line attached, with shared or separated support |
| `fed`, `silent` | Retain the feed with the free direct terminal, or use `attached` while removing the first $8(64q)$ direct emissions |
| `floating`, `joined` | Continued feed, C ruler drag $2\theta$, missing or connected direct line |
| `separated`, `detached` | Split the support in `joined` or `floating` |
| `damped`, `blocked` | Collect early direct emissions in `joined`, or release its direct terminal |
| `inverted`, `zero` | Reverse the launch in `floating`, or use zero launch velocity |
| `round`, `two_lines`, `line_alone`, `quiet_line`, `drop`, `opposite` | Correspond to `floating`, `joined`, `separated`, `damped`, `blocked` and `inverted` at C ruler drag $1.9375\theta$ |
| `no_return`, `negative_return` | Collect or invert the first $16(64q)$ emissions from C's foot on `round` |
| `bridge`, `no_retreat` | In `round` remove B's support emissions after $1192q$ through $1344q$, or remove its first retreat |
| `level` | Continuous feed, absent direct line, symmetric C. All C masses 1/32, both foot springs 1/16, each dry force $0.75\theta$ |
| `level_cut`, `level_omit`, `level_only`, `level_split` | Same C on `cut`, `omit`, `only` or `split` |
| `tilt`, `tilt_cut` | Increase only the C ruler mass by 5% on `level` or `level_cut` |

## Short selection

[Generator](../../research/aether-trestle/examples/trestle_sieve.rs) · nominal step · one preparation.

| CSV | Rows | Interpretation |
|---|---:|---|
| [screen](screen.csv) | 4,032 | Each B setting, trials and passes, best C. `lift` is the offset in units of 1/64 after the inlet flight, 0 for continued feed. `direct` is impedance or 0 for absence. `raw` and `only` are signed short endpoints in marks. `omit` and `coast` are absolute maxima in marks. `ratio` compares foot energy to minimum cost. Values after `tested=0` are placeholders. |
| [shortlist](shortlist.csv) | 1,995 | Three continuations for each passing source's best C. Strains and radii in marks. `C_margin` is a force margin, −1 if missing. The original static comparison is exploratory and has no prediction role under permanent interception. |

## Fixed and mobile references

[Generator](../../research/aether-trestle/examples/trestle_references.rs). The 64-unit mobile runs and fixed controls use Felt's packet geometry. For the two calibrations, `k` multiplies the ruler stiffness.

| CSV | Rows | Interpretation |
|---|---:|---|
| [previous](previous.csv) | 705 | Fixed and mobile pair or fork at the selected masses. `fixed` means the previous apparatus. `shared=0` on mobile trials retains two half spans. The lo and hi columns enclose a future hand strain. |
| [fork](fork.csv) | 134 | Compare strike alone (0) with strike and packet (1). `first_diff` is exact sampled displacement inequality. `earliest` is first threshold disagreement. `opposite_fates` requires decided bands with different B signs, both C positive and no C sign conflicts. |
| [twins](twins.csv) | 126 | Two preparations × nine stiffness factors × seven meshes. Subscripts 1 and 2 identify copies. `paid` is per copy. Maxima of discrepancies use absolute values, `stop` gives last relative movement. |
| [scale](scale.csv) | 6,148 | Every tick from 0 through 1,536 for both preparations at nominal resolution, factors 1 and 1.05. `relative_speed` is the gap rate and `dry` cumulative heat. |

## First flight and longer continuations

[Generator](../../research/aether-trestle/examples/trestle_motion.rs). The main 21 cases run through time 64 for each mesh.

| CSV | Rows | Interpretation |
|---|---:|---|
| [runs](runs.csv) | 147 | B and C timings and positions. `direct_sent` and `terminal` record first outgoing and arriving nonzero direct samples. `received` requires the terminal coupled into C. `sent` and `arrival` refer to the support. On split halves an arriving sample can be a local reflection. |
| [costs](costs.csv) | 147 | Mass, launch, final field energy, initial and final energy and momentum, physical losses, numerical loss, external collections, budget residuals and maximum local residuals. |
| [traces](traces.csv) | 11,131 | Dense nominal windows and spaced context. `Bp`, `Cp` are foot positions. `Cv,Cw,Cs` are absolute hand, ruler and foot velocities. `incident` is incoming at C's support. |
| [release](release.csv) | 7 | First retreat, position changes and work on B's foot, isolated and coasting results. `last_cause` is the ordinary C entry minus flight. `minimum` is the lower bound for a fresh hand. |
| [retreat](retreat.csv) | 49 | Nominal retreat samples. `spring` and `dry` are foot impulses, `loss` the numerical foot loss. `Cx,Cy,Cp` are ordinary C one flight later. `Cf,Ccf` are isolated and coasting hand extensions at that arrival. |
| [prefix](prefix.csv) | 134 | Prefix through `end` inclusive. All lengths on the nominal mesh, endpoints and every $q$-th length otherwise. Add three time units of zero input. `still` means relative rest, `margin` the remaining dry slack under continued silence. |
| [boost](boost.csv) | 21 | Uniform shifts, travel over the original retreat, maximum covariance errors, residuals of the energy and momentum transformation and disagreement counts. |
| [future](future.csv) | 994 | Sampled continuations for 87 case/mesh pairs. `D` is difference energy. `lo,hi` enclose velocities. Positive box margins or a positive C margin can fix a strain even with band code 9. `decided` requires C hand and gap and, except under permanent collection, B hand. |

## Return and range

[Generator](../../research/aether-trestle/examples/trestle_edges.rs). A third flight means the earliest wave affected by the first response of C.

| CSV | Rows | Interpretation |
|---|---:|---|
| [round](round.csv) | 70 | Ten cases × seven meshes through time 64. The five comparison dates from `return_C` to `sign_changes` compare `round` against `no_return` and appear only on `round`. Early extrema run through the last tick before that third flight. |
| [loop](loop.csv) | 4,845 | Nominal traces of the three flights. `back` is the raw outgoing wave at C and `from_C` the one admitted to the line. `to_B` and `to_C` are support inputs. |
| [bounds](bounds.csv) | 175 | Doubling horizons for C, starting at time 64. `z` and `center` are equilibrium hand and gap. A positive `margin_C` fixes both. |
| [friction](friction.csv) | 369 | C ruler drag in units of $10^{-5}$, timing relative to `third`, gap extrema and endpoints. |
| [survey](survey.csv) | 708 | 177 settings on each of four meshes. Factors are multipliers except `length` (entire span), `lift` (time after the inlet flight) and `release` (signed ticks from arrival). `during` counts B steps with incoming motion. No eligible interval leaves the intervention columns empty or at date zero. |
| [roads](roads.csv) | 1,328 | Four devices per inherited launch. `row` is the one-based data row in [the source](../felt/roads.csv). `launch` is its optical tick. `low,high,pre_min` refer to C gap. |

## A shared input to two indicators

[Generator](../../research/aether-trestle/examples/trestle_common.rs).

| CSV | Rows | Interpretation |
|---|---:|---|
| [pairs](pairs.csv) | 720 | Short equal-pair survey. `mass` for both sliders, `drag` in force units of $10^{-5}$, `x64` the hand at time 64. |
| [common](common.csv) | 76 | Each horizon in `end`. `x64` is earlier than `x` on long runs. `gap_max` and `rate_max` are maximum absolute differences. `proof` labels the first passing 64-unit sample at `at`. `apart` follows by isolation. `open` remains finite. `slack` is the corresponding minimum force margin. |
| [hidden](hidden.csv) | 8,506 | Nominal dense first arrival and sparse subsequent motion. `p` is the foot coordinate and `incident` the incoming component at that foot. |
