# Phase II observation records

[Research note](../notes/ETHER.md) · [Apparatus](../../research/aether-optics/src/bin/ether/main.rs) · [Controls](../../research/aether-optics/examples/ether_world.rs) · [Archive checks](../../research/aether-optics/tests/ether_records.rs)

16 files and 1,244 data rows. Values are dimensionless deterministic results under the stated conditions. Time series and copies of one specimen are correlated. The experimenter may copy and change states for controls. The reader receives its own local displacement alone. Active amplifiers use their own internal displacement and velocity.

<a id="build"></a>
## Build and reproduce

Run from the repository root. With Cargo use

```sh
cargo build --offline --release -j 1 -p aether-optics --bin ether --example ether_world
target/release/ether demo
target/release/examples/ether_world controls
```

If dependency information for other packages is missing, use the standard library alone below. Put outputs in a fresh temporary directory.

```sh
out=$(mktemp -d)
rustc --edition=2021 -F unsafe_code -C opt-level=2 -C codegen-units=1 \
  --crate-name aether_optics --crate-type lib research/aether-optics/src/lib.rs \
  -o "$out/libaether_optics.rlib"
rustc --edition=2021 -F unsafe_code -C opt-level=2 -C codegen-units=1 \
  --extern aether_optics="$out/libaether_optics.rlib" \
  research/aether-optics/src/bin/ether/main.rs -o "$out/ether"
rustc --edition=2021 -F unsafe_code -C opt-level=2 -C codegen-units=1 \
  --extern aether_optics="$out/libaether_optics.rlib" \
  research/aether-optics/examples/ether_world.rs -o "$out/ether_world"
"$out/ether" demo
"$out/ether_world" cross > "$out/cross.csv"
```

The records used `rustc 1.92.0-nightly (a454fccb0 2025-09-15)` with the optimisation settings above. Pass a CSV filename stem to `ether_world`. Try `"$out/ether_world" dark`. Each invocation prints one table. Compiler and hardware differences may affect rounding and tiny residuals. `include_str!` includes Phase I reference tables. Grid updates read no CSV.

### Reinterpret stored waveforms

```sh
awk -F, 'NR==1 || $1=="full" {print $2 "," $3 "," $4}' docs/ether/traces.csv \
  | target/release/ether decode
```

Replace `full` with `phase_only`, `no_phase` and `no_probe` to compare. Outputs in order are `101.0`, `101.0`, `?????` and `?????`. Templates and inputs share a file. Preserve leading zeros when opening it in a spreadsheet. `decode` receives no original symbols, condition names or grid state.

```sh
cargo test --offline --release -j 1 -p aether-optics \
  --test ether --test ether_system --test ether_records -- --test-threads=1
cargo test --offline --release -j 1 -p aether-optics --lib ether:: -- --test-threads=1
```

In [`ether_system`](../../research/aether-optics/tests/ether_system.rs), `archived_local_traces_reproduce_the_decisions_without_a_world` decodes the four cases in separate processes. Checking old data and running a new simulation are separate tests.

## Column guide

`t`, `age` and `hold` use laboratory time. `ticks` counts steps per unit time and `dt` gives one step’s length. `turn` counts turns at the observing site. `n` and `side` give sites per side, `h` reference spacing. Angles are radians. Spatial integrals include `light` for transverse motion and mixed springs, `motion` or `mechanical` for material translation and elastic energy including reference strain, and `heat` for heat in excess of the bath. `entropy` includes the bath. `energy_error` gives signed relative change from the start, adding heat returned to the bath.

### Repeat earlier world tests

| File | Rows | Reading guide |
|---|---:|---|
| [growth.csv](growth.csv) | 9 | [Earlier record](../exchange/growth.csv), `rotating`. 193² sites with four peaks of initial rotation. `old_` marks previous values. Linearly interpolate spin density at A and B. `max_abs_error` is the largest absolute difference among both readings and light. |
| [birth.csv](birth.csv) | 11 | [Earlier record](../exchange/birth.csv), `free`. Two peaks. Give every site identical internal axial velocity. Same columns as `growth`. |
| [cycle.csv](cycle.csv) | 6 | [Earlier trials](../records/phase_spinodals.csv) at zero mixing. Cycle 1.020–1.140 by 0.002. Set temperature externally before each step. `up` and `down` mark first transitions above and below phase fraction 1/2. `up_m` and `down_m` measure that fraction at 1.080. |
| [free.csv](free.csv) | 66 | 97² sites, same launch. `isolated`, `mobile`, `friction` and `viscosity` select legacy internal springs, material response alone, axial friction alone and optical viscosity alone respectively. `full` enables all. `bath` gives net heat released. |
| [interface.csv](interface.csv) | 15 | Gaussian displacement packet of width 7 with rightward initial velocity. Length 256 with softer right half. Divide left and right energies after 96 units by initial energy. `speed` gives medium velocity and `lab_speed` the velocity of the optical energy centroid on a uniform sample. `continuum` is continuum reflectance, `old_scatter` the Phase I monochromatic calculation. |
| [drift.csv](drift.csv) | 3 | Move a ring exposed to `101.0` uniformly. `displacement` measures material label 0 at time 240. `largest_tilt_change` gives maximum absolute difference from rest over 96 samples. |

[Comparison code](../../research/aether-optics/examples/ether_world/archive.rs) · [Light and translation](../../research/aether-optics/examples/ether_world/light.rs)

### Two-dimensional re-emission

| File | Rows | Reading guide |
|---|---:|---|
| [dark.csv](dark.csv) | 69 | `peak_` gives maximum magnitudes since writing for central transverse displacement, transverse velocity, internal axial displacement and optical strain towards the right neighbour. `peak_curl` is the space-time maximum centred curl of material velocity and `rest` the corresponding reference strain maximum. `m_centre`, `m_x2`, `m_y2` and `temp` give current phase readings and centre temperature. |
| [cross.csv](cross.csv) | 160 | 20 conditions with outer detector distance `r` from 3 to 10. Read the four characters of `fired` in $+X,-X,+Y,-Y$ order. `x_plus` and peers give signed tilt at 2/3 turn, `peak_xp` and peers the outer absolute peak from 1.2 to 2 turns. `net_x` and `net_y` give net work through opposite sides of a square of half-width `r`. `out_x` and `out_y` accumulate outward contributions only per link, side and step. |
| [timing.csv](timing.csv) | 72 | Nine cases. Replay standard local response steps at left and right emitters. Hold central illumination fixed. `one` and `opposite` apply a single or opposite-sign operation to a fresh uniform specimen. `inner_only` and `outer_only` transfer only phase inside or outside the central 5×5. |

Default `cross` illumination and response angles are 0.055 and 0.44. `passive` suppresses response and `no_probe` suppresses illumination. `phase_only` transfers phase alone and `no_phase` erases phase alone. `near_phase` transfers only central 5×5 phase. `no_afterglow` restores $w,\dot w$ and `no_rotation_history` restores $\mathbf q,\mathbf p$ to unused values. Both power integrals stop at laboratory time 16, which the reader never uses.

[Crossing and emission timing controls](../../research/aether-optics/examples/ether_world/cross.rs)

### Re-emission using rotation at every site

[glow.csv](glow.csv) has 24 conditions at 11 times each, 264 rows. See [measurement code](../../research/aether-optics/examples/ether_world/glow.rs) and [apparatus equations](../notes/ETHER.md#glow). `t` is time since attachment. `gain` gives gain, `kinetic_integral` integrated transverse kinetic energy over time, `axial` internal axial kinetic energy, `spin_lost` net spin decrease since attachment and `bath` net heat passed to the bath in that span. `soft_area` measures area with $m>0.5$ and `min_phase` the minimum phase fraction. `odd_x` and `odd_y` integrate the squared half-difference of axial displacements at opposing sites 5 from centre since attachment. `central_z` gives central internal axial displacement.

| Condition | Operation before attachment |
|---|---|
| `x`, `coast`, `balance`, `weak` | Opposite exposure across the horizontal axis and a wait of 180. Gains 1.4, 0, 0.72 and 1 respectively. |
| `blank`, `phase_only`, `no_phase` | Fresh uniform rotation, only phase transferred to it, or only phase removed from the exposed sheet. |
| `no_light`, `no_axial`, `neither` | Zero transverse displacement and velocity, internal axial displacement and velocity, or both pairs. |
| `light_only`, `axial_only` | Transfer just one of those pairs to uniform rotation. |
| `uncoupled` | Zero only light–internal motion coupling just before attachment. |
| `y`, `equal`, `unequal` | Opposite vertical, same-sign horizontal and opposite horizontal exposure with a 2% smaller angle magnitude on the right. |
| `fine`, `mesh_1`–`mesh_3` | Halve the time step from writing onwards. The last three also halve spatial spacing with the `sheet` profiles below. |
| `accident`, `faint`, `small`, `strong` | Just before attachment tilt one site 5 units along the positive vertical axis. Use 1e−6 radians on a fresh sheet and 1e−6, 1e−4 and 1e−2 on horizontally exposed sheets. |

### One-dimensional interference recorder

| File | Rows | Reading guide |
|---|---:|---|
| [controls.csv](controls.csv) | 31 | Normally restart each case from `101.0` at time 240. `heard` gives decoded output, `separation` minimum separation among three templates, `phase_sum` and `max_phase` readings just before illumination, `after_light` immediately after and `phase_l1_change` total absolute change across illumination. |
| [assumptions.csv](assumptions.csv) | 26 | 13 constitutive laws and two `bath` temperatures. `no_` zeros the relevant coefficient. `passive` decodes a separate copy without near-centre illumination. `gap` and `passive_gap` are minimum template distances. `bath_heat` measures net heat released. |
| [series.csv](series.csv) | 100 | Read left and right separately from the same instant per case. `bath` is bath temperature and `write` writing angle. Count incorrect symbols `wrong` separately from abstentions `unresolved`. `word` and `heard` are strings with leading zeros. |
| [traces.csv](traces.csv) | 384 | Four conditions × eight sites × 12 samples. Templates 0–2 represent blank, same and opposite directions. Read five sites with `station` at least 3. `turn` counts local turns and `tilt` gives signed tilt. |

[Specimen preparation](../../research/aether-optics/examples/ether_world/ring.rs)

### Spatial resolution

| File | Rows | Reading guide |
|---|---:|---|
| [mesh.csv](mesh.csv) | 24 | Use one pair on the ring. `profile` gives the exponent below, `sign` the right-hand sign and `subdivisions` subdivisions per original interval. `m_two` reads phase 2 from centre. `switched_length` is total length with $m>1/2$. `rest` is peak absolute reference strain at time 240. |
| [sheet.csv](sheet.csv) | 4 | Sheet of physical width 25. `scale` gives subdivisions and `area` the area with $m>1/2$. `xp,xm,yp,ym` are tilts after 2/3 local turn. `would_fire` tests the threshold with actual re-emission disabled. |

The [emission profile between sites](../../research/aether-optics/examples/ether_world/mesh.rs) is $f(d)=[\max(0,1-d^2)]^p$. Distance is physical length with reference spacing 1. Use this profile horizontally. Vertically hold the central width 2 flat and taper with the same profile on both sides. Normalise the sine of launch angle to match initial internal axial kinetic energy `axial` across grids. All profiles agree on the original grid. Give subsequent central illumination a width with the same exponent. The tables test sensitivity to both discretisation and continuous interpolation of the apparatus.
