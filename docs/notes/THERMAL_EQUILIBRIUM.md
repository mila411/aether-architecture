# Cooling and thermal equilibrium in the aether

**Where heat can escape determines how much of a communication history persists.** Two receivers observe independently at a common fixed sensitivity. With eight band groups and reference cooling, exactly one site receives each of 256 requests. A and B alternate for 128 each. Insulation with the same eight groups gives a duplicate at request 14. Quadrupling cooling stops reception from request 2. Input and heat loss can balance even after reception stops.

**The shortest tested interval giving equal shares without a miss or duplicate on both grids was 24.** Calibrate sensitivity on each cold grid. Verify 144 requests on the standard grid and 40 on the finer one. Results diverge at interval 20. After shutdown material properties recover more slowly with edge-only cooling than with surface cooling. In one case even near the initial temperature, request light alone cannot restart the system.

The [arguments and summaries for 115 conditions](../records/thermal_equilibrium.csv) cover 6,515 requests under drive, aggregated from 75,198 time-series rows including pauses and restarts.

- The [cooling implementation](../../research/aether-optics/src/elastic/bath.rs) adds environmental exchange to [viscous heating](DISSIPATION.md) and [temperature-dependent properties](THERMAL_FEEDBACK.md). Every cooling coefficient defaults to zero in the library.
- A [short communication experiment](../../prototype/aether-core/examples/thermal_routing.rs) sends synthetic `Wave` frames and decodes IDs and values. The [long experiment](../../prototype/aether-core/examples/thermal_equilibrium.rs) measures local received levels directly under the same material laws and waveforms. The [aggregator](../../prototype/aether-core/examples/thermal_summary.rs) needs only computed CSVs.
- Heat here is a computational state of an imagined classical luminiferous aether. Dissipation in waves and matter supplies it. Time 1 is the travel time of reference light over length 1. No conversion to seconds or real service throughput is assumed.

## 1. A small reproduction

Run from the repository root. The long experiment and aggregator build with just the standard library and `aether-optics`. The two requests below are a smoke test. Stable heat balance needs a longer record.

```sh
out=$(mktemp -d)
rustc --edition=2021 -Funsafe_code -Ccodegen-units=1 -Copt-level=3 --crate-type lib \
  --crate-name aether_optics research/aether-optics/src/lib.rs -o "$out/libaether_optics.rlib"
rustc --edition=2021 -Funsafe_code -Ccodegen-units=1 -Copt-level=3 \
  --extern aether_optics="$out/libaether_optics.rlib" \
  prototype/aether-core/examples/thermal_equilibrium.rs -o "$out/train"
rustc --edition=2021 -Funsafe_code -Ccodegen-units=1 -Copt-level=2 \
  prototype/aether-core/examples/thermal_summary.rs -o "$out/summary"
"$out/train" --rounds 2 --idle 16 --restart 1 > "$out/small.csv"
"$out/summary" "$out/small.csv"
```

The following settings are for long simulations. Use external CPUs for large runs. Only this continuous experiment defaults `--surface` to 0.002. `--edge` and `--radiation` default to zero. Add `--surface 0` for edge-only or radiation-only runs.

```sh
lab="$out/train"
"$lab" --rounds 64 --surface 0.002 --idle 720 --sample 2 --restart 4 > central.csv
"$lab" --rounds 64 --surface 0 --idle 720 --sample 2 --restart 4 > insulated.csv
"$lab" --rounds 64 --surface 0.008 > surface008.csv
"$lab" --rounds 256 > long.csv
"$lab" --rounds 48 --period 18 > period_18.csv
"$lab" --rounds 32 --drive B --idle 720 --sample 2 --restart 4 > hotspot.csv
"$lab" --rounds 64 --drive B --switch 32 --idle 720 --sample 2 > shift.csv
"$lab" --rounds 32 --drive B --last-burst --idle 720 --sample 0.08 > cut.csv
"$out/summary" central.csv insulated.csv surface008.csv long.csv period_18.csv \
  hotspot.csv shift.csv cut.csv > summary.csv
```

To compare against message decoding, use the following commands where the existing dependencies are available.

```sh
cargo rustc --offline --locked -j 1 --manifest-path prototype/Cargo.toml -p aether-core \
  --config profile.dev.package.aether-optics.opt-level=3 \
  --example thermal_routing -- -Copt-level=3
prototype/target/debug/examples/thermal_routing --local 0.18 --conductivity 0.05 \
  --surface 0.002 --rounds 16 > frames.csv
```

`frames.csv` has a separate format for decoding checks. For the first 16 requests at `--slots 16` every left and right response and reception agrees with the long experiment. Including the first eight at `--slots 8`, insulation, strong cooling and runs with and without priming, decisions agree across 60 requests in seven conditions. The largest difference in displayed peaks is approximately $4.9\times10^{-9}$. Decoding individual messages on reused bands remains unguaranteed.

## 2. Giving heat an exit

Assume a large heat bath at the initial dimensionless absolute temperature $T_0=1$. Each material point has temperature $T_i=1+\theta_i$ with $\theta_i=Q_i/C_i$. Here $Q_i$ is thermal energy relative to the initial state and $C_i$ heat capacity from mass and specific heat. Specify external exchange by

$$
C_i \left.\frac{d\theta_i}{dt}\right|_{\mathrm{bath}} =
- (h_s A_i + h_e L_i)\theta_i - r A_i\big[(1+\theta_i)^4-1\big].
$$

| `HeatBath` | Assumption and source |
|---|---|
| `surface`, $h_s$ | Linear transfer through both faces combined per unit reference area. The temperature-difference approximation and exponential cooling in the uniform case follow [MIT's transient heat transfer lecture](https://web.mit.edu/course/16/16.unified/www/FALL/thermodynamics/notes/node129.html). Compute each point's temperature separately. |
| `edge`, $h_e$ | Transfer per reference length at the perimeter alone. See [Mielke & Roubíček, equation (2.14d)](https://arxiv.org/pdf/1903.11094#page=6) for relating heat flux to the difference from ambient temperature. This term leaves interior points without direct cooling. |
| `radiation`, $r$ | Net radiative flux from the difference of fourth powers of absolute temperatures, including incoming ambient radiation. Combine and nondimensionalize coefficients from [Idaho National Laboratory's MOOSE radiation boundary condition](https://mooseframework.inl.gov/source/components/HSBoundaryRadiation.html). Energy goes to the bath without generating new communication light. |

$A_i$ sums one third of each incident triangle's area. $L_i$ sums half the length of each incident outer edge. On the reference grid each triangle contributes $1/6$. Along the perimeter $L_i=1$ even at corners, and zero in the interior. Use reference areas and lengths even under strain. These coefficients, the bath and the planar reduction are our hypotheses. There is no historical basis for attributing this law to a luminiferous aether.

### Integration and balance

Set heat capacity with `ElasticSheet::with_dissipation` or `with_dissipation_fn` before calling `with_heat_bath`. Use `with_thermal_feedback` to make material properties respond to temperature. Conduction moves heat between points. The bath exchanges heat across the sheet boundary.

1. Exchange with the bath for half a step on either side of the [symmetric dissipative integrator](../../research/aether-optics/src/elastic/dissipation.rs). In the linear case, for each half step $\delta=\Delta t/2$ apply $\theta'=\theta\exp[-\delta(h_s A+h_e L)/C]$. Compute the released amount with `exp_m1` to reduce roundoff.
2. For radiation factor $T^4-1=(T-1)(T+1)(T^2+1)$. With decay rate $k(T)=[h_s A+h_e L+rA(T+1)(T^2+1)]/C$ use the approximation $T_m=1+\theta\exp[-\delta k(T)/2]$, $\theta'=\theta\exp[-\delta k(T_m)]$. Bath action alone never crosses the reference temperature. Points at $T<1$ after adiabatic expansion or similar processes receive heat.
3. Absorption of residual light, internal friction, conduction, expansion and contraction continue after shutoff. Local temperature can thus rise and fall. A failed material or triangle check leaves the entire step uncommitted, including heat transfers.

Read instantaneous heat flow per material point with `sheet.bath_power(x, y)`. Outward flow is positive, incoming negative. Units are energy per point per unit time, excluding internal conduction and heating. An insulated point with thermal properties returns `Some(0.)`. Reading leaves the sheet unchanged.

In `balance()` save cumulative `exchange.to_bath` and `exchange.from_bath` separately. Let $Q_{\rm out}$ be their difference `exchange.net()`.

$$
E_{\rm accounted}=E_{\rm sheet}+Q_{\rm out},\qquad
\Delta S_{\rm total}=\Delta S_{\rm sheet}+Q_{\rm out}/T_0 .
$$

`energy()` returns energy currently inside the sheet. Compare `accounted_energy()` to external work. `total_entropy_change()` includes entropy change of the bath. `generated.total()` accumulates dissipative heating already counted in energy. Heat absorbed by the bath is excluded from work that might return to light. `reclaim_if_quiet()` still requires an explicit call.

## 3. Linking communication and material state

Use the following [shared experimental settings](../../prototype/aether-core/examples/thermal/medium.rs).

| Quantity | Reference value |
|---|---|
| Dimensions, grid and step | $24\times14$, 25×15 nodes, $\Delta t=0.08$ |
| Initial density, shear modulus, first Lamé parameter and specific heat | $\rho_0=G_0=\lambda_0=1$, $c=0.1$, total heat capacity 33.6 |
| Conduction and cooling | $\kappa=0.05$, $h_s=0.002$, $h_e=r=0$. Uniform linear cooling alone has time constant 50 |
| Thermal response | Expansion coefficient 0.03, $G/G_0=1+2\theta$, viscosity multiplied by $\exp(\theta)$. Density follows from deformation |
| Viscosity and absorption | In-plane shear and bulk 0.16 each, optical 0.10, relaxation time zero, absorbing strip at $19\le X\le24$ on the right |
| Local communication | Wave packets centered on A at $(10,4)$ and B at $(10,10)$. Each local emission uses work $W=0.24$ |
| Request light | Emitted near $x=3$, uniform along $y$, work 0.00017. The source reads neither destinations nor temperature |
| Receivers and sensitivity | A at $(19,4)$ and B at $(19,10)$. Divide the maximum absolute transverse velocity in each window by 0.005. A site receives if this exceeds $L=0.18$ |

### From emission to response

A receiver takes a request. Physical work $W$ refers to the energy put into the local emission associated with processing it.

`--drive local` is the default. At $t_k=(k-1)P$ each active site emits locally. Send request light at $t_k+4$ and observe in $(t_k+4,t_k+36]$. A site emits at the next available time only after local detection. Two recipients produce two subsequent heat sources. If neither receives, only the next request light goes out. The model never compares temperatures or assignment counts to pick a winner.

- `--period P` defaults to 36. Use 6 through 360 and integer multiples of the step for period, idle time and sampling interval. Responses affect emission after $d=\lceil36/P\rceil$ requests. The first $d$ local emissions use `--start B` by default. Alternatives are `A`, `both` and `cold`. Thereafter detection at request $k$ governs request $k+d$. Keep the observation window intact even at $P<36$.
- `--drive B` continuously drives B regardless of reception. `--switch 32` reverses the active side after 32 requests. `--disturb 33 0.12` sets local work to 0.12 only at request 33. A value of zero suppresses that emission. The request light is sent throughout.
- `--slots K` groups two directions of local light with one request and rotates among $K$ groups. The default is eight groups, maximum 16, with $KP\ge36$ required. Physical modes distinguish emissions. Reuse preserves residual light, deformation, viscosity and temperature. Examine residual effects with `residual_A/B` and controls varying group count.
- `--idle T` advances without input for $T$ after both the final observation and its period end. `--sample` defaults to 4. In fixed-emission runs `--last-burst` adds one final local flash and sets shutoff time zero immediately afterward. `--restart N` starts again on the same sheet with request light alone. `--restart-with B` supplies initial activity at B for just the first $d$ requests. Local detection governs the rest.
- `--passive` turns off only the thermal response. `--refine` halves the step. `--grid` doubles the divisions on each axis with conversions preserving comparison of physical coordinates, injected work and heat transfer. With $s$ divisions per unit length, multiply work by $s^2$ in grid units, time, viscosity and conductivity by $s$, absorption rate and $h_s,r$ by $1/s$ and leave $h_e$ unchanged.

### Matching work with residual light present

[`kick_with_work`](../../research/aether-optics/src/elastic.rs) takes masses $m_i$, current velocities $v_i$ in the target mode and emission profile $f_i$. Use the positive multiplier $a$ satisfying the following equation to set $v_i\leftarrow v_i+af_i$.

$$
W = a\sum_i m_iv_if_i + \frac{a^2}{2}\sum_i m_if_i^2 .
$$

At equal emission amplitude, interference with residual light changes the work injected. Here work is held fixed. When comparing light and heat with input also count in-plane motion, strain, the thermoelastic correction and net heat exported.

### What counts as stable?

1. Distinguish **heat balance** from uniform static equilibrium. Under sustained excitation seek a periodic state in which temperature repeats at the same phase and input balances outward heat. With $m=2d$ examine the trailing $n=m\max(2,\lceil8/m\rceil)$ requests, excluding the last $d-1$ as new emissions taper off. For $P=36$ compare every second request over eight requests.
2. `thermal_settled` is true if terminal $\sum Q_{\rm out}/\sum W_{\rm in}$ is within $1\pm0.01$ and the largest differences from $m$ requests earlier in mean temperature and both site temperatures are at most $10^{-4}$. $W_{\rm in}$ includes request light. Leave blank with fewer than $n+m$ requests or zero input. This criterion allows temperatures to vary elsewhere.
3. For **sharing**, count A only, B only, duplicates and misses across all requests. `max_lead` is the largest absolute gap between cumulative single counts. `alternating_prefix` is the initial length of uninterrupted alternating singles. `unique_per_time` divides singles by final observation time over this finite interval. Even a system with reception stalled can pass the heat balance test.
4. `shared_since` is the first ending index from which all subsequent complete observation windows satisfy both heat balance and equal numbers of single receptions at A and B without duplicates or misses in the latest $n$ requests. Leave blank unless the condition persists through the end.
5. For **material recovery** use samples after shutdown. A first crossing followed by a later departure is insufficient. Record the first time from which the condition holds to the last sample. This offers no mathematical proof of persistence beyond observation.

## 4. Sharing during sustained communication

### Comparing slow and fast heat loss

Vary only surface cooling at $P=36,\ W=0.24,\ L=0.18$, starting at B with eight groups. Count only the driven interval. Temperature is the sheet's mean rise at final observation. A pass refers to the heat balance criterion in section 3.

| $h_s$ | Requests | A only | B only | Duplicate | Miss | First duplicate or miss | Mean rise | Heat balance |
|---:|---:|---:|---:|---:|---:|---:|---:|---|
| 0 | 64 | 9 | 8 | 18 | 29 | 14 | 0.372232 | Fail |
| 0.00005 | 144 | 43 | 40 | 28 | 33 | 24 | 0.280486 | Fail |
| 0.0001 | 144 | 72 | 72 | 0 | 0 | None | 0.193766 | Fail |
| 0.00015 | 64 | 32 | 32 | 0 | 0 | None | 0.124120 | Fail |
| 0.00015 | 144 | 72 | 72 | 0 | 0 | None | 0.128813 | Pass |
| 0.00025 | 64 | 32 | 32 | 0 | 0 | None | 0.075648 | Fail |
| 0.0005 | 64 | 32 | 32 | 0 | 0 | None | 0.036274 | Pass |
| 0.001 | 64 | 32 | 32 | 0 | 0 | None | 0.016508 | Pass |
| **0.002** | **256** | **128** | **128** | **0** | **0** | **None** | **0.006759** | **Pass** |
| 0.004 | 64 | 32 | 32 | 0 | 0 | None | 0.002137 | Pass |
| 0.005 | 64 | 32 | 32 | 0 | 0 | None | 0.001306 | Pass |
| 0.006 | 64 | 32 | 32 | 0 | 0 | None | 0.000799 | Pass |
| 0.007 | 64 | 1 | 0 | 0 | 63 | 2 | $6.7\times10^{-7}$ | Pass |
| 0.008 | 64 | 1 | 0 | 0 | 63 | 2 | $4.8\times10^{-7}$ | Pass |
| 0.016 | 64 | 0 | 0 | 0 | 64 | 1 | $-1.7\times10^{-8}$ | Pass |

In the reference run of 256, every complete window from the end of request 17 onward maintains heat balance and equal shares of single receptions. With $h_s=0.00015$ this starts at request 103. Over the final eight reference requests, heat released divided by work is 0.99973468. Temperatures differ from two requests earlier by at most $6.93\times10^{-11}$. At request 255, temperature rises at A and B are 0.007530 and 0.010009. At 256 they are 0.009934 and 0.007496. The warmer side switches. The sheet almost repeats every two requests. Starting at A gives 64 alternating receptions in the reverse order.

Insulation with eight rotating groups gives 13 alternating requests, followed by 18 consecutive duplicates, four singles and 29 final misses. With 16 groups covering the first 16 requests in fresh bands, the first duplicate shifts to request 16. Decoding `Wave` confirms it. A peaks at 0.1800015570 on request 16, barely over threshold.

Strong cooling at $h_s=0.008$ quickly erases the effect of the first local emission and leaves only request light from request 2 onward. Over 64 driven requests total work is 15.37088 at reference, 12.97088 insulated and 0.49088 with strong cooling. Responses change the number of local flashes. **Use forced emissions in section 5 to compare cooling at constant work.**

Detection thresholds also measure the margin. An identical sequence gives identical subsequent inputs. The sequence persists for thresholds at least as high as the largest undetected level and below the smallest detected level. Over 256 requests the range at displayed precision is $[0.1774479083,\ 0.1808609129)$. At $h_s=0.006$ the smallest detected level is about 0.1800012, a very small margin.

With slow cooling $h_s=0.0001$ extended to 256 requests the criterion holds from request 150 while preserving 128 per site. Final mean temperature rise is 0.195059. Failure to balance by 64 or 144 requests leaves open a later plateau. At half step over 40 requests each with $h_s=0.005,0.006,0.007$, the first two settings alternate throughout and 0.007 detects only request 1. These are discrete observations with threshold, conductivity and grid fixed.

### When work overlaps in one field

Each case has 48 requests, surface cooling 0.002, eight groups and initial local emission at B. The update observes the delay $d$ without reading future results.

| Interval $P$ | Requests before effect $d$ | A only | B only | Duplicate | Miss | Heat balance |
|---:|---:|---:|---:|---:|---:|---|
| 6 | 6 | 6 | 0 | 42 | 0 | Fail |
| 8 | 5 | 20 | 20 | 7 | 1 | Fail |
| 10 | 4 | 4 | 3 | 41 | 0 | Fail |
| 12 | 3 | 3 | 1 | 44 | 0 | Fail |
| 15.04 | 3 | 3 | 0 | 44 | 1 | Pass |
| 16 | 3 | 19 | 18 | 11 | 0 | Fail |
| 18 | 2 | 22 | 20 | 0 | 6 | Fail |
| 20, 24, 28, 32, 34, 35.92 | 2 | 24 each | 24 each | 0 | 0 | Pass |
| 40, 48, 72 | 1 | 24 each | 24 each | 0 | 0 | Pass |

At interval 24 the pattern repeats `A A B B` or, with initial emission reversed, `B B A A`. At interval 36 it repeats `A B`. At 15.04 heat balances despite 44 duplicates. These results cannot cover a continuous real interval. Response delay in requests also changes in discrete steps with $P$.

At interval 18 increasing from eight to 16 groups divides 48 requests equally at 24 each. At the first divergence on request 23, B's levels are 0.1799968951 for eight groups and 0.1803430953 for 16. Group count alone crosses threshold. Pre-emission residual maxima are 0.000446 and 0.0000900 respectively. At interval 12 even 16 groups yield 43 duplicates. Short intervals require attention to both band reuse and overlapping emissions and temperature changes.

Test closer to the boundary on the standard grid with eight groups and step 0.08.

| Interval $P$ | Requests | A only | B only | Duplicate | Miss | First failure |
|---:|---:|---:|---:|---:|---:|---:|
| 17.92 | 64 | 28 | 27 | 1 | 8 | 4 |
| 18.08 | 64 | 28 | 26 | 0 | 10 | 19 |
| 18.40, 18.80 | 64 each | 26 each | 26 each | 0 | 12 each | 9 |
| 19.04 | 64 | 27 | 26 | 0 | 11 | 11 |
| 19.20, 19.60 | 64 each | 32 each | 32 each | 0 | 0 | None |
| 20 | 192 | 96 | 96 | 0 | 0 | None |
| 24 | 144 | 72 | 72 | 0 | 0 | None |

At interval 20, `A A B B` repeats from the start. Heat balance and sharing persist from the window ending at 23. Dividing 192 single receptions by final observation time 3856 gives about 0.04979 per model time unit. Sharing survives starting from A for 64 requests, halving the step for 64 and switching to 16 groups for 48.

At interval 18 with 16 groups, 144 requests split 72 each. Even eight groups with half the step give 32 each over 64 requests, failing to reproduce the standard-step misses. Minimum detected level is about 0.1800008. **The interval at which reception breaks down depends on numerical resolution too.** On the fine grid in section 7 even interval 20 produces misses.

Calibrate receiver sensitivity against cold peaks and compare equal intervals across the two grids. Numerators count requests received by just one site, excluding duplicates and misses. Denominators count requests sent.

| Interval | 25×15 nodes, sensitivity 0.18 | 49×29 nodes, sensitivity 0.16815162 |
|---:|---:|---:|
| 20 | 192/192 | 22/24 |
| 24 | 144/144 | 40/40 |
| 28 | 48/48 | 40/40 |
| 32 | 48/48 | 40/40 |
| 36 | 256/256 | 40/40 |

Among these five points 24 is the shortest interval with complete equal sharing on both grids. The 144-request standard-grid run gives about 0.04152 per unit time, versus about 0.02778 at interval 36. **The evidence for 24 extends to this set of tested values. A universal critical point remains open.**

### Emission work and a single disturbance

Use 40 requests per case at interval 36 and surface cooling 0.002. Change only local work per emission.

| $W$ | Single | Duplicate | Miss |
|---|---:|---:|---:|
| 0.06, 0.10 | 0 each | 0 | 40 each |
| 0.12 | 1 | 0 | 39 |
| 0.15, 0.36, 0.48, 0.72, 0.96, 1.2, 1.5 | 40 each | 0 | 0 |

Final mean temperature rise is 0.004222 at $W=0.15$ and 0.042558 at $W=1.5$. Even the latter alternates with 20 requests each. Increasing work and shortening intervals need not represent the same load.

Next keep temperatures and field identical to reference through request 32. Change only B's work on request 33. Restore $W=0.24$ from request 34. Reproduce a case with `--disturb 33 0.48`.

| $W$ at 33 | Singles in 64 | First miss | First window of sustained heat balance and equal sharing |
|---|---:|---:|---|
| 0, 0.12 | 32 each | Request 33 | None |
| 0.18, 0.21 | 64 each | None | Requests 46, 45 |
| Unchanged at 0.24 | 64 | None | Request 17 |
| 0.27, 0.30, 0.36, 0.48 | 64 each | None | Requests 44, 46, 47, 51 |
| 0.96 | 33 | Request 34 | None |

There are zero duplicates throughout. **A steady 0.96 gives 40 alternating receptions. A single 0.96 interrupts reception on the following request.** A detects request 33 at 0.187153. At 34 both A at 0.178818 and B at 0.179848 miss. Local emission never resumes through 64. Omitting only the response at 33 also prevents recovery under the same rule. The medium's state before a change matters alongside the size of a steady input.

## 5. Stopping communication concentrated on one side

Use `--drive B` to inject equal work at B 32 times regardless of detection, totaling 7.68544 in each setting. For surface $h_s=0.002$ use perimeter $h_e=0.002\times336/76$ and radiation $r=0.002/4$. These match total conductance for small uniform heating near the initial temperature. Times run from **completion of observation 32**, with sample interval 2.

| Cooling | Final mean rise | Final B rise | Time to 90% drop at B | To 99% drop | B rise after 720 idle |
|---|---:|---:|---:|---:|---:|
| Insulated | 0.218546 | 0.229396 | Unreached | Unreached | 0.218511 |
| Surface | 0.006772 | 0.010434 | 108 | 346 | 0.0000197 |
| Perimeter | 0.013552 | 0.021877 | 178 | 386 | 0.0000239 |
| Radiation | 0.006571 | 0.010107 | 108 | 348 | 0.0000196 |

Surface cooling gives interior points a direct exit for heat. Perimeter cooling also requires transport to the edge. At the same initial conductance, B near the center warms more and cools more slowly. Even with insulation B cools locally, yet the mean sheet temperature rise stays near 0.21857 after the pause. Local cooling alone gives no evidence of heat exported.

### When B stops and A takes over

Compare `--drive B --switch 32 --rounds 64` with shutting off all emissions after 32 requests. Both share identical inputs and temperature fields through request 32. Switching to A keeps request light active too.

| Elapsed since switch | B rise, all stopped | B rise, A active | A rise, A active |
|---:|---:|---:|---:|
| 0 | 0.010434 | 0.010434 | 0.007031 |
| 36 | 0.003990 | 0.007506 | 0.009920 |
| 72 | 0.001933 | 0.006985 | 0.010522 |
| 144 | 0.000470 | 0.007032 | 0.010474 |
| 288 | 0.000041 | 0.007100 | 0.010409 |

The hotter location reverses at the first observation after switching. With A active, B's modulus at request 64 is 1.01472. Light elsewhere and conduction still affect B after it stops emitting. Detection counts alone give 32 requests per side. In fact A gets 32 in succession then B gets 32. `max_lead` is 32 compared with 1 for reference alternation.

## 6. Following the last emission from the instant of shutoff

The previous section allows 36 units between the final local flash and the end of observation. To see inside that interval, append one more flash at B with `--last-burst` after the same 32 requests. Stop even request light and observe at steps of 0.08 through 720. Time zero is just after this added flash.

| Elapsed | Temperature rise B | Density B | Shear modulus B | Optical viscosity B | Optical energy in sheet |
|---:|---:|---:|---:|---:|---:|
| 0 | 0.010434 | 0.999098 | 1.020025 | 0.101006 | 0.240005 |
| 0.64 | 0.180800 | 0.998690 | 1.270351 | 0.114474 | 0.164634 |
| 1.12 | 0.045657 | 0.997890 | 1.108362 | 0.105568 | 0.159596 |
| 2 | 0.089627 | 0.996910 | 1.157470 | 0.108191 | 0.094010 |
| 36 | 0.010435 | 0.999098 | 1.020026 | 0.101006 | 0.0000016 |
| 72 | 0.003982 | 0.999505 | 1.007822 | 0.100392 | $<10^{-6}$ |
| 179.52 | 0.000497 | 1.000026 | 1.000996 | 0.100050 | $<10^{-6}$ |
| 360 | $-0.000061$ | 0.999961 | 0.999905 | 0.099995 | $<10^{-6}$ |
| 720 | 0.000011 | 1.000024 | 1.000025 | 0.100001 | $<10^{-6}$ |

Local temperature peaks at 0.64 and mean sheet temperature at 0.72. From zero to 0.64 whole-sheet `thermal` increases by about 0.38768, dissipative heating is 0.06052 and net heat out is 0.00544. The remaining approximately 0.33261 is reversible temperature change from deformation and optical strain. Changes in `thermoelastic` belong in the balance. Local temperature rises again from 1.12 to 2. Negative offsets during cooling mean some points are colder than reference.

In the `--passive` control with all temperature response off, peak rise at B changes to 0.054849 at time 1.92. Since shutdown, dissipation has generated 0.135464 heat and 0.011819 has left. Their difference matches the `thermal` increment 0.123645. We checked this balance over 9,000 idle samples. Disabling feedback changes viscosity and deformation histories themselves, so subtracting the peak temperatures cannot isolate the thermoelastic contribution.

### Time to recover the original properties

Temperature columns give time to 90% and 99% decline from the maximum $|\theta_B|$ after shutdown. Each property column gives the first time it stays within 0.1% relative error of cold density 1, modulus 1 or viscosity 0.1 through the end of observation. Evaluate temperature at the point and properties on the containing element. Density also reflects deformation history.

| Cooling | Peak rise | Time of peak | 90% drop | 99% drop | Density | Modulus | Viscosity |
|---|---:|---:|---:|---:|---:|---:|---:|
| Surface | 0.180800 | 0.64 | 19.60 | 113.84 | 22.32 | 179.52 | 144.16 |
| Surface, half step | 0.179990 | 0.64 | 19.76 | 114.16 | 22.32 | 179.52 | 144.16 |
| Surface, 49×29 nodes | 0.139464 | 0.64 | 27.60 | 127.36 | 22.72 | 179.68 | 144.16 |
| Perimeter | 0.192277 | 0.56 | 44.72 | 220.16 | 70.00 | 337.44 | 272.00 |
| Radiation | 0.180253 | 0.64 | 19.04 | 111.76 | 22.16 | 179.20 | 143.52 |
| Insulated | 0.384363 | 0.56 | Unreached | Unreached | Unreached | Unreached | Unreached |

B's properties remain displaced well after most light is gone. All three enter tolerance at 179.52 with surface cooling and 337.44 with perimeter cooling. With insulation, B's temperature rise is still 0.22551 after 720. Doubling divisions in each direction lowers peak temperature by about 23% and changes early density fluctuations. Yet joint recovery times differ by only 0.16. Two grids cannot establish convergence of local peaks. This section and the previous one use different time origins and peak magnitudes. Take care comparing 90% decay times.

### Have all points returned to reference temperature?

Fixed receivers can miss heat and motion elsewhere. At each time compute $\max_i |\theta_i|$ over all 375 nodes. Find the first time within tolerance for the rest of observation. For surface cooling this is 149.52 at 0.001 and 609.12 at 0.0001. Perimeter alone gives 278.88 and 590.08 respectively. Radiation alone gives 148.88 and 609.12. The ordering itself changes with the tolerance for recovery. After 720 with insulation all nodes remain about 0.22545–0.22557 above reference, almost uniform but still warm.

`time_all_within_0.001` and `time_all_within_0.0001` test only temperatures across all computational nodes. Material properties are still assessed at B.

Another long run `--drive B --rounds 32 --idle 3600 --sample 4 --restart 4` follows section 5, measuring idle time from the end of observation without an extra flash. After 3600 the maximum absolute nodal temperature difference falls below $2.12\times10^{-7}$, in-plane kinetic and strain energy to about $1.00\times10^{-11}$ and optical energy to about $7.51\times10^{-23}$. Even then, restarting request emission alone misses all four requests.

## 7. Startup, restart and limits of numerical precision

### Can the cooled system get moving again?

With thermal response disabled in `--passive` all 16 requests go unread. Even with response enabled, `--start cold` gives first peaks of 0.178722 at A and 0.178712 at B, with all 16 missed. At `--start both` the peaks are 0.179624 and 0.179348 and again all 16 miss. In the [earlier insulated experiment](THERMAL_FEEDBACK.md) starting from both sides gave eight duplicates. Changing heat removal changes reception from the same bilateral start.

After 64 reference requests and 720 of rest, restarting request emission alone misses all four. In a system relying on local emission, material recovery and the ability to take a request again require separate checks.

From this state vary only the input on restart. Records of all 64 driven requests and 720 of rest agree in every trial.

| First local emission | Requests after restart | A only | B only | Miss |
|---|---:|---:|---:|---:|
| None | 4 | 0 | 0 | 4 |
| A only | 16 | 8 | 8 | 0 |
| B only | 16 | 8 | 8 | 0 |
| Both | 16 | 0 | 0 | 16 |

At `--rounds 64 --idle 720 --sample 2 --restart 16 --restart-with B`, B emits once on restart, then detection alternates from A. The experimenter supplies this first one-sided emission. The system leaves first assignment unresolved. Even after forcing only B for 32 periods and idling for 720, priming B once splits 16 requests eight each.

Up to here the tests are deterministic. Thermal motion subsides as temperature returns to reference. [Thermal fluctuations and the first communication](THERMAL_FLUCTUATIONS.md) draws small motions from heat still present at reference temperature to study startup without selecting the first site and recovery after a pause.

### Step, mesh and sensitivity restrictions

- Reducing the step from 0.08 to 0.04 drops peak relative energy error at reference sample times from about $2.68\times10^{-4}$ to $6.62\times10^{-5}$. The sites alternate for all 40 requests. At interval 24 with half steps 40 requests still divide 20 each.
- Refining to 49×29 nodes with the old threshold 0.18 gives initial peaks of 0.169215 and 0.164783 and misses all three requests tried. Using [calibration without prior communication](THERMAL_FEEDBACK.md), set $0.18\times0.16695419/0.178718195\simeq0.16815162$ independently of the present sharing outcomes. At interval 36 after calibration, 40 requests divide 20 each. At 20 among 24 requests, 12 reach A only, 10 B only and two neither. The miss on request 3 precedes band reuse. At intervals 24, 28 and 32 all 40 requests divide equally in each case. At 24 another 32 on the finer grid with the step halved again to 0.02 and 32 with initial emission reversed also split equally.
- Long experiments measure relative error only at CSV sample times. The largest recorded value across runs is 0.001872 at $W=1.5$. At $W=1.5$ halving the step gives error 0.000462 with 32 alternating receptions. Short `Wave` tests measure every step and reach 0.004950 over the 16 reference requests. Sampling only at record times can understate errors just after a flash.
- `--slots 1 --rounds 1 --work 2.4` failed the material and wave-speed checks at standard step. Adding `--refine` allowed one request to complete. Failed integrations stay outside communication failure counts. High temperatures require rechecking the constitutive law and step choice.

These observations use two sites on one sheet and a synchronized request sequence. Activity needs an asymmetric start. Local decisions allow both misses and duplicates. This setup omits delays between real nodes, queues, faults, retries and exclusion. Model responses alone cannot establish real service rates or indefinite stability.

## 8. Numerical checks and reading the data

### Analytical checks

The [bath tests](../../research/aether-optics/tests/bath.rs) verify these cases independently of the two-dimensional communication experiment.

| Condition | Check |
|---|---|
| Uniform stationary sheet cooled by the bath alone | Match $\theta(t)=\theta(0)\exp[-h_s t/(\rho c)]$ at each point to absolute error within $10^{-13}$. Check edge-only exchange, different densities and specific heats and heat gain from negative offsets too |
| Radiation only, $\rho c=1$ | For $F(T)=\tfrac14\ln[(T-1)/(T+1)]-\tfrac12\arctan T$ we have $F(T(t))-F(T(0))=-rt$. At $r=0.17$ and time 2, residuals for steps 0.1, 0.05 and 0.025 are $1.39\times10^{-5}$, $3.44\times10^{-6}$ and $8.58\times10^{-7}$ |
| Periodic light injection | Inject work 0.02 per unit area every 1 time unit. Dampen uniform transverse motion at absorption rate 1 with heat capacity 1 and surface cooling 0.4. Just before the next emission after 64 periods, steps 0.1, 0.05 and 0.025 give 0.04694632, 0.04692522 and 0.04691994, approaching analytical 0.04691818 |

In the last system optical kinetic energy decays at $b=2$ and heat at $a=0.4$. For period $P$ and work per unit area $w$, the periodic temperature rise just before excitation is

$$
\theta_*=\frac{w}{1-e^{-bP}}\frac{b}{b-a}
\frac{e^{-aP}-e^{-bP}}{1-e^{-aP}} .
$$

This includes the time required to convert light to heat. A simpler uniform control with instantaneous conversion gives pre-emission temperatures $\theta_{k+1}=(\theta_k+W/C)\exp(-h_s P/(\rho c))$. At $W=0.24,C=33.6,P=36$ compare direct iteration with closed-form temperatures over 128 periods, six cooling coefficients and two time steps. Neither formula directly predicts temperatures on a sheet with local emission.

The [communication test](../../prototype/aether-core/tests/thermal.rs) gives two sheets the same flash. At time 48 residual energy in both is below $10^{-12}$. Insulation leaves recoverable thermal work and `reclaim_if_quiet()` keeps the slot. Cooling allows explicit reclamation and decoding of the next `Wave` ID and value. A [separate check](../../prototype/aether-core/src/spatial.rs) compares direct solution in six directions with reduction to two, including heat inflow and outflow.

### CSV

- `phase` takes `drive` and, if needed, `cut`, `idle` and `restart`. `step` starts at one in each segment except zero for the extra `cut` emission. `time` is absolute time and `quiet_time` time since shutoff. `cut` adds work at the same time as the final `drive`.
- `prior_A/B` marks sites emitting locally in this round, `level_A/B` peak request light and `accepted_A/B` local reception. `residual_A/B` gives levels measured in the same mode just before adding request light. These levels give no measure of total residual energy. Reception fields are blank during rest.
- `mean_rise` is the heat-capacity-weighted mean. `min_rise` and `max_rise` are nodal extrema. `rise_A/B` interpolates temperature rise at fixed laboratory coordinates of emission centers. `element_A/B` averages the three nodes of the containing triangle. `density`, `modulus` and `viscosity` give its current density, shear modulus and optical viscosity. `thermal_routing` measures temperature just before sending a request, `thermal_equilibrium` after the window and period finish.
- `input`, `generated` and `export` are work input, dissipative heating and net outgoing heat since the last record. With overlapping windows several emissions can enter the first interval and final rows may have no new input. `total_input`, `to_bath` and `from_bath` are cumulative. `stored` is `thermal + thermoelastic + optical + motion`. `energy_error` is `(stored + to_bath - from_bath) / total_input - 1`.
- In the [full table of conditions and summaries](../records/thermal_equilibrium.csv), `arguments` gives the arguments passed to `thermal_equilibrium`. `final_mean_rise` and `final_rise_B` refer to the last driven row and `final_quiet_rise_B` to the last idle row. Shutoff and restart stay out of main request counts. Blank means inapplicable, insufficient records or a criterion unreached in the observation window.

### Rechecking

```sh
cargo test --locked --offline -j 1 -p aether-optics --test bath -- --nocapture --test-threads=1
cargo test --locked --offline -j 1 --manifest-path prototype/Cargo.toml -p aether-core --lib --test thermal -- --test-threads=1
cargo test --locked --offline -j 1 --manifest-path prototype/Cargo.toml -p aether-core --example thermal_routing -- --test-threads=1
cargo test --locked --offline -j 1 --manifest-path prototype/Cargo.toml -p aether-core --example thermal_summary -- --test-threads=1
rustc --edition=2021 -Funsafe_code -Ccodegen-units=1 -Copt-level=3 --test \
  --extern aether_optics="$out/libaether_optics.rlib" \
  prototype/aether-core/examples/thermal_equilibrium.rs -o "$out/check"
"$out/check" --test-threads=1
```
