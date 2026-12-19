# Reproduce the four dilemmas

[Research note](../notes/ETHER_PARADOX.md) · [Rust dynamics](../../research/aether-sea/src/continuum.rs) · [Instruments](../../research/aether-sea/src/instruments.rs) · [Experiment settings](../../research/aether-sea/src/lab/paradox.rs)

Run from the repository root. `aether-sea` uses only the standard library. Start by rereading stored observations without regenerating every table. Blanks indicate unmeasurable or undefined quantities.

```sh
cargo build --offline --release -p aether-sea -j 1
s=target/release/sea
"$s" paradox periods < docs/paradox/ring.csv
"$s" paradox listen 1e-9 < docs/paradox/dials.csv
"$s" paradox compare docs/paradox/dials.csv docs/paradox/fixed.csv 1e-9
```

`periods` accepts two light records at one location, measured separately in opposite directions. It compares the intervals between the first two downward crossings. [intervals.csv](intervals.csv) tests stability across repetitions separately. `listen` and `compare` read two observers’ rotations independently, quantising tilt and light every 1/32 turn. Default resolution is `1e-8`. Main comparisons use `1e-9`. The latter take 257 samples per observer and return 44 points each. `different` counts points differing in either quantity, `first_local_turn` gives the earliest differing mark on either hand and `maximum_bins` the largest quantised difference.

## Separate the external experimenter and internal reader

```sh
lab=$(mktemp -d)
"$s" paradox
"$s" paradox voyage reference > "$lab/a.csv"
"$s" paradox voyage add_heat > "$lab/b.csv"
"$s" paradox voyage external_flash_energy > "$lab/c.csv"
cmp "$lab/a.csv" "$lab/b.csv"
"$s" paradox compare "$lab/a.csv" "$lab/b.csv" 1e-9
"$s" paradox compare "$lab/a.csv" "$lab/c.csv" 1e-9
```

The first comparison differs at 0 of 88 points, the second at 44. `cmp` checks every byte of raw output. `voyage` creates a fresh sea on each run and writes observations to standard output. Previous CSVs never seed it.

- In `voyage CASE [TRIAL [peers|audit]]` choose `CASE` from `reference`, `rigidity_density`, `add_gravity`, `add_charge`, `add_heat`, `external_flash_energy` or `triple`. Corrections accumulate across stages. See [identity.csv](identity.csv) for factors.
- `TRIAL` accepts `original`, `held_out`, `refined` or `carried`. Respectively these use original settings, different emission, geometry, flow and heat exchange, a halved step, or additional transport of optical deformation memory.
- `ring [WIND [LAW [SPAN]]]` yields a raw circulating-wave record. The grid is 32², step 1/32, wind −0.5 to 0.5 and span an integer from 1 to 32. Default `0.4 elastic 8`. `LAW` accepts `elastic`, `relaxing`, `joint` or `carried`. Use `"$s" paradox ring 0.4 carried 24 | "$s" paradox periods` for a long window. Too few crossings produce an error.

## Resume a saved sea

```sh
lab=$(mktemp -d)
"$s" paradox launch "$lab/sea" 0.25 6
"$s" paradox drift "$lab/sea" "$lab/next" 256 > "$lab/hands.csv"
"$s" paradox inspect "$lab/next"
"$s" paradox listen < "$lab/hands.csv"
```

`launch` takes a new output path, wind and transverse offset. The last two default to 0.25 and 0 with bounds ±0.8 and ±8. `drift` accepts 1 to 8192 steps at the same material settings and step 1/16. Existing outputs are protected. Laboratory balances go to standard error, internal hands alone to standard output. Here two observers rotate the same way and dissipated heat leaves the system. Intermediate `voyage` states including a calorimeter are outside this interface.

On macOS or Linux also try the following. Child processes use unnamed Unix sockets with no external service. `audit` is a single-process reference using the same event times. The uniform-step method orders operations differently.

```sh
"$s" paradox drift "$lab/sea" "$lab/split" 16 peers > "$lab/peers.csv"
"$s" paradox drift "$lab/sea" "$lab/audited" 16 audit > "$lab/audit.csv"
cmp "$lab/split" "$lab/audited"
cmp "$lab/peers.csv" "$lab/audit.csv"
```

## Index of 29 tables

Append each filename stem to `sea paradox` for individual regeneration. Try `"$s" paradox gravity > "$lab/gravity.csv"`. `schedule` requires macOS or Linux. These small experiments need no external libraries, though `atlas`, `witness` and `intervals` in particular advance multiple seas sequentially. For lightweight checks use the tests below or reread the CSVs.

| Record | Conditions and columns |
|---|---|
| [identity.csv](identity.csv) | Two seas with different properties. `state_equal` compares saved grid bytes, `raw_dials_equal` raw values and `different` quantised readings. With no further arguments `paradox` runs only `original`. |
| [modes.csv](modes.csv) | Longitudinal and transverse sinusoidal displacement. `omega_squared`, first displacement zero and amplitude ratio at time 4. |
| [gravity.csv](gravity.csv) | Equation solvability, removed mean and distance between two cavities. |
| [pressure.csv](pressure.csv) | Projection of a point or disc on a periodic plane. `core_slip`, `far_speed` and change on reprojection. |
| [exterior.csv](exterior.csv) | Four exterior flows around a disc. Normal and tangential slip and numerical derivatives. |
| [wind.csv](wind.csv) | Cavity speed, mean flow near it, slip and heat. |
| [orbit.csv](orbit.csv) | Uniform-wind control. Local angle in radians. `quarter_turn_delay` measures the change in difference on a 90° turn. |
| [colours.csv](colours.csv) | Complex wave number at each real angular frequency and comparison with Fresnel’s coefficient. `measured_slope` differences the analytic solution at opposite flows. |
| [transport.csv](transport.csv) | Phase velocity of a travelling wave with permanent springs. Grid bias. |
| [memory.csv](memory.csv) | Independent six-variable integration of a small-amplitude mode. `edge_error` and `carried_error` are maximum deviations normalised by peak amplitude. |
| [contact.csv](contact.csv) | Impulses to matter and plane, balances including and excluding external work. |
| [torque.csv](torque.csv) | Quasistatic electric and magnetic torque and rate of orbital angular momentum change from actual phase evolution. |
| [heat.csv](heat.csv) | Thermal contact on a fixed grid. `modes` counts accessible momentum components. |
| [recycle.csv](recycle.csv) | Return heat during motion. `changed_a` and `changed_b` compare with exhaust only at the same step. |
| [calibrate.csv](calibrate.csv) | Accumulate three corrections. Retest oblique arms, different wave speed and rotated wind. |
| [classes.csv](classes.csv) | Record classes among 17 candidates per calibration and size of the class containing rest. |
| [cycle.csv](cycle.csv) | First crossing intervals in opposite directions. `asymmetry` is apparent asymmetry and `grid_error` the deviation from the elastic prediction. |
| [intervals.csv](intervals.csv) | All downward crossings at one location and intervals since the preceding crossing. |
| [witness.csv](witness.csv) | Geometry, reversal and material controls. `lab_delta` compares at equal laboratory time, `different` at matched local rotations. |
| [atlas.csv](atlas.csv) | Five-candidate matching. `templates` counts distinct templates and `ties` counts unresolved cases. |
| [shadow.csv](shadow.csv) | Move only the distant region at fixed initial receiver state. Initial separation and longitudinal reference distance. |
| [pulse.csv](pulse.csv) | Apply a local impulse at 1/8 source turn. `before_bins` counts points already different before intervention. |
| [release.csv](release.csv) | Retain different canonical momenta under the same pressure constraint. Compare work and observations on release preserving either velocity or momentum. |
| [schedule.csv](schedule.csv) | Optical calculation in two child processes, same-event replay, another seed, uniform steps and rescaled material. |

The remaining five tables hold instrument inputs and outputs.

| File | Command |
|---|---|
| [dials.csv](dials.csv) | `"$s" paradox voyage reference` |
| [fixed.csv](fixed.csv) | `"$s" paradox voyage external_flash_energy` |
| [internal.csv](internal.csv) | `"$s" paradox listen 1e-9 < docs/paradox/dials.csv` |
| [ring.csv](ring.csv) | `"$s" paradox ring 0.4 elastic 8` |
| [periods.csv](periods.csv) | `"$s" paradox periods < docs/paradox/ring.csv` |

```sh
cargo test --offline -p aether-sea -j 1
cargo clippy --offline -p aether-sea --all-targets -j 1 -- -D warnings
```

Check [motion](../../research/aether-sea/tests/continuum.rs), [instruments](../../research/aether-sea/tests/instruments.rs), [files and processes](../../research/aether-sea/tests/paradox_cli.rs), [multiple children](../../research/aether-sea/tests/peers.rs) and [relationships among stored results](../../research/aether-sea/tests/records/paradox.rs) independently. Arithmetic and math libraries can change final digits near rounding and quantisation boundaries.
