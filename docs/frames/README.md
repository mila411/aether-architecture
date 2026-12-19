# Reproduce two rest frames

[Research note and derivation](../notes/ETHER_FRAMES.md) · [Observatory](index.html) · [Experiment entry point](../../research/aether-sea/src/lab/paradox/frames.rs) · [Moving grains](../../research/aether-sea/src/strand.rs) · [Detector](../../research/aether-sea/src/instruments.rs)

## Three places to start

[![Mutual choices among 32 grains. Ten pairs initially, four at contact 25,088 and zero at the end.](waiting.svg)](index.html#clocks)

Open **`index.html` alone** in a browser. It contains the data and code. No server, network, account or installation required. If GitHub shows the source, open a local copy.

1. In **[Grain clocks → circular wait](index.html#clocks)**, press Play. White dots mark grains. Arrows point to the next chosen neighbour. Once all 32 wait the same way there is no next move. Compare alternating reversals with a 0.002% bias on every edge in one direction. The slider follows record order. The side panel always shows the final result for that run.
2. In **[Grid and wind](index.html#grid)**, hold the medium still and move only the grid. Compare the directional difference on 16² and 64² grids. [Grid orientation](index.html#angle) also lets you vary the time step at 32².
3. In **[Drag and memory](index.html#memory)**, carry the memory and switch between the continuum and 64 grains. The interval between white circles changes. Check this comparison before inferring a faster clock hand.

Also explore [Light and motion](index.html#grains), [Pressure](index.html#pressure), [Heat and recoil](index.html#heat) and [Detection limits](index.html#observer). The browser selects, aggregates and draws stored measurements. Each view has independent trial settings.

## Read only light in a separate process

Run from the repository root. `aether-sea` uses only the standard library. If the workspace index is unavailable, try the [standalone `rustc` build](../phase3/README.md).

```sh
cargo build --offline --release -p aether-sea -j 1
s=target/release/sea
"$s" paradox periods < docs/frames/trace.csv
"$s" frames trace 0.4 | "$s" paradox periods
"$s" frames trace -0.4 | "$s" paradox periods
```

The first two measurements reproduce [periods.csv](periods.csv). Pass wind to `trace`, default 0.4, range −0.5 to +0.5. Output contains just the two clock-hand components, slope, light and A/B for forward and reverse. A and B represent separate emissions at the same window.

## Reproduce without changing the archive

Use the same executable below. Replace `experiment` with a table name for a single experiment. Only `periods` has its own read-only command.

```sh
lab=$(mktemp -d)
experiment=clocks
"$s" frames "$experiment" > "$lab/$experiment.csv"
cmp "$lab/$experiment.csv" "docs/frames/$experiment.csv"
"$s" paradox periods < docs/frames/trace.csv > "$lab/periods.csv"
cmp "$lab/periods.csv" docs/frames/periods.csv
```

All units are dimensionless. `n` counts sites per side or grains and `ticks` counts steps per unit. For grains, `1/ticks` bounds edge intervals. `plus_turns` and `minus_turns` measure the first two downward zero crossings of light in each direction by their separation. `asymmetry` is the normalised difference $D=(P_- - P_+)/(P_- + P_+)$. A blank means unmeasurable, undefined or inapplicable. Zero is a distinct value. Platform math and rounding may affect final digits and quantisation boundaries.

| Table | Data rows | Reading guide |
|---|---:|---|
| [grid](grid.csv) | 41 | `mx,my` are integer wave numbers. `parallel,normal` give parallel and normal wind. `time` varies only the time step. `matched=false` uses the continuum emission. `symbol` predicts from the spatial difference operator and `limit` from the elastic continuum. |
| [slide](slide.csv) | 24 | `along,observer,grid` give velocities of medium, window and grid along the beam. `relabel` holds relative velocities fixed and `riding` moves together. |
| [body](body.csv) | 57 | `wind` gives the reference value and `prediction` the fixed-template estimate. `opposite_changed` counts directional differences, `remote_changed` those at the receiver and `same_wind_changed` differences from the original apparatus at the same wind. `flash` gives the emission coefficient and `flash_energy` the initial optical energy summed over the grid. `_matched` adjusts the coefficient to match that energy in the original apparatus. `available=false` marks an unavailable comparison. Two-process `peers_211` has three Unix rows. |
| [free](free.csv) | 38 | Moving ring. `spacing,schedule` seed the partition and contact intervals. `elastic_limit` gives the elastic control even with relaxation or compression. Heat, maximum strain, momentum error, elapsed-time differences at contact and final spread refer to the forward run. |
| [ensemble](ensemble.csv) | 24 | Each row compares winds −0.4, 0 and +0.4 on the same ring. `odd,even` give half the difference and half the sum under wind reversal. |
| [order](order.csv) | 10 | `regressions` counts contact-time reversals in processing order. `raw_equal` tests equality of raw records across orders. `changed` counts changes across 224 points in the two directions. |
| [relays](relays.csv) | 12 | Eight threads with independent grain ownership. `spawn` gives startup order. Compare each row with its sequential calculation. |
| [clocks](clocks.csv) | 47 | `pattern,bias` give endpoint clock pattern and bias. `log_ratio` is the natural log of the conversion factor around the ring. `window` bounds hand turns. `stalled_plus,stalled_minus` report absence of a next event per run. `waiting_right,max_age_gap,max_age,age_bound` list the final right waiters, maximum age gap at contact, maximum age and derived bound for the forward run. |
| [waits](waits.csv) | 367 | Forward records for seven trials. `choices` lists waiting directions starting at grain 0. Count `RL` around the closed ring to recover `ready`. `final=true` marks a halt or end of observation. |
| [balance](balance.csv) | 32 | Balance at audit time 4. `residual` uses aligned times, `mixed_residual` mixes latest values. `heat` is positive heat lost to the exterior. |
| [continuous](continuous.csv) | 90 | Continuum solution for a uniform small wave. `per_turn` gives sampling frequency. `jitter=true` samples the two directions at different irregular intervals. `events_plus,events_minus` count crossings within four turns. |
| [recurrence](recurrence.csv) | 103 | Every downward crossing in order. `n=0` is the continuum solution. `interval` measures from the previous crossing. `delta_continuous` compares with the corresponding crossing of the same direction and ordinal. |
| [trace](trace.csv) | 2,034 | 32 grains, maximum interval 1/64, wind +0.4. Two emissions without coordinates or timestamps. |
| [periods](periods.csv) | 1 | Output of `"$s" paradox periods < docs/frames/trace.csv`. |
| [strips](strips.csv) | 4,644 | Space-time strips of light. 36 cases, 129 times each. `probe_cell` centres the origin for display. `reading` gives light at the window. |
| [surface](surface.csv) | 147 | Difference of transverse velocity under opposite impulses on a 32² sea. Three cases, 49 times each. `wing` reads one site off the receiver centre. |
| [grains](grains.csv) | 2,080 | 32 grains, initially compressive velocity. Read all latest values at the first contact after each 1/32 turn of the hand. Grains have different `age` even within each of the 65 frames. |
| [signals](signals.csv) | 2,565 | Forward and reverse light for four turns. Evaluate the continuum at clock phase. Interpolate grains after the initial value every 1/128 turn with quantum $10^{-14}$. 513 points each. |

## Rebuild the replay and figure

`report` and `figure` read archived CSVs without resimulation. Their argument is the directory containing `frames` and `paradox`, default `docs`. Both write to standard output and preserve the tables.

```sh
"$s" frames report docs > "$lab/index.html"
"$s" frames figure docs > "$lab/waiting.svg"
cmp "$lab/index.html" docs/frames/index.html
cmp "$lab/waiting.svg" docs/frames/waiting.svg
```

[Reader and figure generator](../../research/aether-sea/src/lab/paradox/frames/report.rs) · [Observatory template](../../research/aether-sea/src/lab/paradox/frames/observatory.html). The observatory embeds 15 of these tables, excluding `trace,periods,ensemble`, plus the earlier [pulse](../paradox/pulse.csv), [heat](../paradox/heat.csv), [contact](../paradox/contact.csv), [torque](../paradox/torque.csv), [classes](../paradox/classes.csv) and [identity](../paradox/identity.csv).

- Each `strip` row encodes one horizontal line. Each `velocity` row holds a full grid with x fastest. Each point uses two hexadecimal digits centred at `80`. For `strip` use $z=w/10^{-6}$. For `velocity` use $z=\operatorname{sgn}(\Delta v_x)\max(0,(\log_{10}|\Delta v_x|+12)/11)$, assigning $z=0$ at zero. Clamp both to $[-1,1]$ and round $128+127z$ to the nearest integer.
- `report` takes every other snapshot for these two tables alone. White circles on the strips use interpolation for display. Interval and balance calculations use full measurements. `waiting.svg` uses the first, penultimate and final samples of `waits.csv`.

## Verification

```sh
cargo test --offline -j 1 -p aether-sea -- --test-threads=1
```

Check [grain motion and arrest](../../research/aether-sea/tests/strand.rs), [executable and reader](../../research/aether-sea/tests/frames_cli.rs) and [archived tables](../../research/aether-sea/tests/records/frames.rs) separately. Other tests advance a small grid and compare the continuum solution with independent time integration of material elements.
