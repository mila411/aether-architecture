# The Reed records

[Replay](README.md#replay) · [Measurement code](../../research/aether-reed/examples/measure.rs) · [Second integration](../../research/aether-reed/examples/audit.rs) · [Archive checks](../../tools/check_reed.rs)

Read a row together with its preparation. Several tables observe the same trajectory. A smooth film contains many dependent rows. The laboratory assigns dates, gains, labels and budgets. Only specified measurements reach a local reader. `NA` can mean absent by the cut, inapplicable or declined. It never stands for a simultaneous pair or a measured zero.

The first bench uses n steps per time unit with additional splits. Its cut is 16. Δ is right stroke date minus left. The markers are S for the local stroke, R for closure on the selected receipt, T for a local guide pitch and W for a reciprocal payment. D denotes first-component travel up to the paid mark. E denotes the energy mark.

## Dynamic apparatus

| Table | Rows | How to use it |
| --- | ---: | --- |
| [setups](setups.csv) | 23 | Named preparations in [devices.rs](../../research/aether-reed/src/devices.rs). `share` feeds received power to the shaft. `reflect` spends report power on an echo. `extra` adds a third lamp. |
| [trials](trials.csv) | 92 | One row per setup and n. `left` and `right` are crossing dates. `stroke_l` and `stroke_r` are verdicts with a work margin. `charge_at_energy` is received first-component travel at E. `pitch_l` and `pitch_r` give the third local pitches. |
| [ends](ends.csv) | 184 | One receiving hand per row. `paid` is payment at the return load. `witness` also requires a local catch. `fold`, `there`, `back` and `extension` trace the stroke **sent by that hand**. `back` can locate a characteristic even if no echo was purchased. Fields ending in `_y` are local positions. |
| [balances](balances.csv) | 128 | One ledger per installation and guide. Shared guides appear once as `post`. The four signed exchanges are positive into the slide. Use the [two identities](FLIGHT.md#what-a-cut-must-contain) separately. |
| [bills](bills.csv) | 184 | One sender per row. `exchange` is signed. `area_flying` includes both legs. `area` is splitter-weighted displacement delivered to both receivers. |
| [film](film.csv) | 2,313 | Nine runs at n = 1,024 with contact samples every 1/16. The [room](index.html#return) replays these samples. Event times come from resolved crossings. |
| [path](path.csv) | 2,289 | Decimated slide trajectories for the same runs. The input powers and gain describe the incident strip ending at a knot. Use `t` for the physical encounter. `q` is an incident label. |
| [transfer](transfer.csv) | 80 | Change only the feedback fraction of `loop` at five resolutions. `stroke` and `travel` give recorded crossings by the cut, including marginal ones. |
| [medium](medium.csv) | 70 | Fourteen shared-guide cases on a uniform medium clock. `below`, `edge` and `above` mean λ = 0.00406, 0.00407 and 0.00408. Compare [the two solvers](REED.md#how-much-light). |

## What reaches a reader

| Table | Rows | How to use it |
| --- | ---: | --- |
| [optics](optics.csv) | 600 | Set `reflect` to 1/2. `echo_gap` is the signed interval at one receiver. `arrival_reading` estimates it from the mass. `incident` removes the gain. `legacy`, `corrected` and `thin` use the true U. No later lamp unless fitted in the named case. |
| [pressure](pressure.csv) | 240 | Same half split. Fit linear drag even for `mask`. `leverage` measures the change in the signed residual between the two bracket ends. `mismatch` integrates absolute error at the fitted value. |
| [copies](copies.csv) | 16 | Compare each hand with `glass` at 256 marks per unit through the fourth pitch. `peak` precedes rounding. `different` counts unequal ten-place strings. `heat_delta` is a separate left-divider check at 512 marks per radian, repeated for each row of the pair. |
| [heat](heat.csv) | 180 | Always fit a later left lamp and a half split. `still` sets `fixed` at rest. `probe` uses `shared` with fee 0.027487. `marks` controls the optical pitch per unit Y and thermal density per radian. The `wind` and `order` warnings are separate. |
| [probe](probe.csv) | 18 | Paired trials with and without that lamp under three mounts at the same fee. `pitch` is the trigger date even in the control. `prefix` counts identical pre-trigger snapshots per hand, including the initial entry. |
| [processes](processes.csv) | 144 | Two local pitches, both ends and four adapters on nine preparations. The [wire](../../research/aether-reed/src/wire.rs) sends an anonymous W or T per line. `decision` joins the actual standby's replies in order. |

## A different outlet

| Table | Rows | How to use it |
| --- | ---: | --- |
| [screen](screen.csv) | 220 | The [stationary aperture](WAVEFRONT.md) uses `bands` transverse strips and `angles` intervals. `front` is the largest extra leading delay. `mean` is the flux-weighted mean sine. `asymmetry` is positive-angle minus negative-angle flux divided by total flux. `power` is in relative units. `erased` is the mean sine after discarding phase. |
| [openings](openings.csv) | 1,625 | The 65 exit strips of five preparations at five gaps. `input` and `output` are integrated read energies per width. The real and imaginary fields are already integrated in time. Apply the transverse transform once. |

## Verification

The archive contains **8,406 data rows**. Each table has one header. The checker requires matching headers, dimensions, row order, labels, counts and missing fields. Its ordinary absolute comparison tolerance is 2×10⁻⁸. The heat columns `dark` and `thin_drift` allow 2×10⁻⁵, pressure `linear_fit` and `prediction` allow 2×10⁻⁶, and balance residual, exchange error and overshoot allow 10⁻⁹. These are reproduction tolerances. Numerical error in the inferred physical quantities can be much larger. Crossing counts and printed equality can depend on arithmetic. Report a discrepancy before replacing any record.
