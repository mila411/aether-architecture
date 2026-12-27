# Yoke data guide

[Replay](README.md#replay) · [Standalone checks](../../tools/check_yoke.rs) · [Offline instruments](index.html)

26 CSV files, 8,104 data rows. Rows include control settings, positions, events, different resolutions and other views of the same experiment. They are not independent replications. Times, angles, work and line velocities are in model units. Angles are in radians except for fractions of π and the bearing dial in the room. `NA` is an absent event by the cut or an inapplicable entry. Zero represents zero to the displayed precision.

## The guides

| File | Rows | How to read it |
| --- | ---: | --- |
| [setups](setups.csv) | 17 | Constructors for the shared apparatus. Read locked = 1 as a transparent clamp. Its inertia and drag entries are placeholders. |
| [trials](trials.csv) | 102 | Six spacings per setup. The first two closure dates follow the chosen shutter rule. `return_r` is the 1/128 spring crossing, independent of whether that power is available as a witness. |
| [hands](hands.csv) | 204 | One entry per contact. Drive is the raw outlet. Sent is bill energy. Caught and held distinguish cumulative spring charge from remaining energy. Travel can reverse after its first crossing. |
| [costs](costs.csv) | 102 | Simultaneous cut at 16. Sum upstream, in_spur, downstream, strain, slide_heat, spin, brake, clock, clock_heat, shaft, springs and absorbed. Extension and the signed work columns are diagnostics. The bridge reserve is an upper bound from the source, outside this account. |
| [fronts](fronts.csv) | 56 | Present only when a left stroke occurs. The four flux integrals end at the joint front received then. The stored spin column is inferred from the signed work balance on that front. |
| [film](film.csv) | 1,152 | Nine settings at n = 2,048. Each row follows one incident label q to the turning point and the bearing. Times differ along a row. Input and output fields are strip powers, work columns are cumulative. |
| [samples](samples.csv) | 2,313 | Nine runs sampled together each 1/16 of medium time. Includes zero. The observer never receives the laboratory time. |
| [prefix](prefix.csv) | 18 | Full-resolution comparison of right dial, mass position, shaft work, two displacements, dose and spring arrival. `common` counts equal binary64 rows from the beginning. |
| [mirror](mirror.csv) | 18 | Peak differences under physical exchange. `reverse` is a separate check for equality under reversal of both numerical visits. |
| [transfer](transfer.csv) | 108 | Vary the fraction sent into the left shaft alone. The right has a separate matched return load. The named `half-percent` run in trials instead connects both ends. |
| [processes](processes.csv) | 128 | Two pitches, two contacts and four adapters per preparation. The unchanged Ebb standby hears W and T at n = 128. Dates and source names never cross its pipe. |
| [medium](medium.csv) | 42 | Independent integration. The last column is the diagnostic from the initial coarse attempt retained only on the n = 128 rows. It is excluded from accepted event estimates. |
| [isolation](isolation.csv) | 96 | Twelve controls, four grids and two choices of left connection. `common` compares the two choices on the right, including the separate clock. `terminated` is the bill stopped at launch. `available` includes both springs. `bound` excludes them only if `first_blocked` proves that neither can discharge. `front_payment` integrates spring work at the joint through the front that finishes the left job. |
| [isolated check](isolated_check.csv) | 18 | Independent integration of three fixed-flight silent controls at both connections. The separate clock supplies only the first pitches. The fine bearing uses 24 angular substeps at n = 512 and eight at 2,048 and 4,096. |
| [Bearings](bearings.csv) | 54 | Three inertias by three resistances. Both left connections at three spacings. `caught` is cumulative surplus on both sides and `held` is their residual. Subtract `share` times `back_l` when summing the load energies. The [first closure test](BEARINGS.md#a-spring-cannot-issue-its-own-permission) can tighten the future bound. |
| [Bearing check](bearing_check.csv) | 18 | Independent integration with the left shaft connected. Two spacings and all nine pairs of constants. |

## A calibrated test signal

| File | Rows | How to read it |
| --- | ---: | --- |
| [optics](optics.csv) | 72 | `seed` sets the installed slider. `pump` names the preparation used to design the input. `sub` subdivides each frozen strip. `pilot=false` physically removes the pilot. `same` compares the blind printout with the locked baseline at that mesh. The bound, product and inferred columns use the printed file. The field error is the maximum deviation from 1/4 through the last tooth. The later error covers subsequent strips, including the pump shutoff. |
| [teeth](teeth.csv) | 132 | At n = 256 four forward trials stop on the same contact positions. The first two measurement columns are the blind record. The last two reveal the pilot. |
| [pump](pump.csv) | 788 | Four prescribed incident tapes for the finite-chord fit at n = 256. Widths are in q. Only the variable power is listed. Add the constant test and pilot powers. Zero pump marks the common unassisted tail. |

## A load on the bearing

| File | Rows | How to read it |
| --- | ---: | --- |
| [clamp](clamp.csv) | 10 | Single-arm unit incidence at five angles, both directions. Compare measured and analytic power. |
| [orders](orders.csv) | 64 | Sixteen preparations, four spacings. The line is the work formerly lost in the brake. Sum the two outgoing energies, final spin, line flight, caught and waste. The last dark columns account separately for the kinetic energy remaining when the drives cease. |
| [motion](motion.csv) | 2,048 | Each input and line velocity is the last strip of a displayed interval. Only the first transverse input component is shown. Energy is integrated at n = 1,024. |
| [lags](lags.csv) | 132 | Signed start of B relative to A. Positive means A first. Total dose 1/2. |
| [turn](turn.csv) | 132 | Orientation of B in the transverse plane, in fractions of π. The two ports have opposite signs during B. |
| [arms](arms.csv) | 264 | Delay the right incident pulse relative to the left. Same or opposite signs at total dose 1/4. |
| [outlet](outlet.csv) | 16 | At n = 256 send only width and velocity to a catch process and a separate summary reader. `none` denotes no emitted W. |

## Precision

The [checker](../../tools/check_yoke.rs) checks sizes, headers, order, discrete values, absent marks and numeric tolerance against every reference row. It then recomputes accounts and compares the two integrations using the new tables. Most ordinary numeric fields use 3×10⁻⁸ absolute tolerance. The printed racks match exactly. Pump entries and residual checks use tighter tolerances. Numerical agreement does not imply that a different platform will reproduce each printed digit. The archive records the unresolved boundary and both failed one-step residuals even when a replay succeeds.
