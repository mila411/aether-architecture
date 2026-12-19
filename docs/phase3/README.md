# Phase III reproduction and observation records

[Research note](../notes/ETHER_PHASE3.md) · [Sea](../../research/aether-sea/src/lib.rs) · [Experiments](../../research/aether-sea/src/lab) · [Verification](../../research/aether-sea/tests)

18 tables, 4,421 data rows excluding headers. Units are dimensionless. Internal clocks count turns. Leave blanks for missing bodies, markers or comparisons. A blank carries no zero value. The sea stores neither table order nor laboratory names.

## 1. Start

Run from the repository root. Records were collected on macOS arm64, Rust 1.92.0-nightly (a454fccb0). The new crate links only the standard library. Partition experiments use local Unix interprocess communication. No network service, credentials or GPU required.

```sh
cargo build --offline --release -p aether-sea -j 1
s=target/release/sea
"$s" help
"$s" align < docs/phase3/hands.csv
"$s" hands | "$s" align
```

If the local index lacks other workspace packages, the same experiments build with two calls to `rustc`.

```sh
bin=$(mktemp -d)
rustc --edition 2021 -Funsafe_code -Copt-level=2 -Ccodegen-units=1 \
  --crate-type lib --crate-name aether_sea research/aether-sea/src/lib.rs \
  -o "$bin/libaether_sea.rlib"
rustc --edition 2021 -Funsafe_code -Copt-level=2 -Ccodegen-units=1 \
  --extern aether_sea="$bin/libaether_sea.rlib" research/aether-sea/src/main.rs \
  -o "$bin/sea"
s="$bin/sea"
"$s" rise | "$s" align
```

## 2. Regenerate each table independently

Here is a one-table example preserving existing data. Substitute any entry below. Calculation works without the reference CSV. Platform and math library differences can affect final digits. See the [research note](../notes/ETHER_PHASE3.md#medium) for properties, initial data and thresholds.

```sh
record=$(mktemp -d)
"$s" genesis > "$record/genesis.csv"
cmp "$record/genesis.csv" docs/phase3/genesis.csv
```

| Archive | Command | Rows | Comparison |
|---|---|---:|---|
| [holes.csv](holes.csv) | `"$s" holes` | 193 | 25²–100², rotation, resistance, emission and time step |
| [recoil.csv](recoil.csv) | `"$s" recoil` | 221 | Recoil and incident wave sign, tilt symmetry |
| [scatter.csv](scatter.csv) | `"$s" scatter` | 91 | Formation without prescribed position and spurious partition bands |
| [genesis.csv](genesis.csv) | `"$s" genesis` | 19 | Growth of two clouds, round trips from light and tilt, absent-peer control |
| [newborn.csv](newborn.csv) | `"$s" rise` | 733 | Local optical record for `genesis` case `forward` |
| [hands.csv](hands.csv) | `"$s" hands` | 733 | Same two hands with tilt alone |
| [origins.csv](origins.csv) | `"$s" origins` | 24 | Peer initial phase, velocity and step seed |
| [handoff.csv](handoff.csv) | `"$s" handoff` | 7 | Mid-flight interruption, late and continuous listeners |
| [clocks.csv](clocks.csv) | `"$s" clocks` | 22 | Laboratory and optical alignment, parallel, perpendicular, reversal and absent peer |
| [dials.csv](dials.csv) | `"$s" listen` | 482 | Synchronous $k=0.30$ with parallel clocks |
| [independent.csv](independent.csv) | `"$s" separated` | 752 | Two-region clocks, arrangement rotated vertically |
| [front.csv](front.csv) | `"$s" front` | 128 | Wave troughs in 32 directions under four conditions and two simultaneous slices |
| [speeds.csv](speeds.csv) | `"$s" speeds` | 40 | Elastic and optical speed coefficients, recovery time and peaks without a peer |
| [async.csv](async.csv) | `"$s" async` | 12 | Children and serial audit, injected delay and step refinement |
| [white.csv](white.csv) | `"$s" white` | 40 | Irregular light, receiver tilt and spectral concentration |
| [memory.csv](memory.csv) | `"$s" memory` | 216 | Signs of two histories, sensitivity and sampling rate |
| [wake.csv](wake.csv) | `"$s" wake` | 648 | Four clocks in two regions, same and reversed histories on varied schedules |
| [remains.csv](remains.csv) | `"$s" remains` | 60 | Field and hand differences under broken reflection symmetry |

Pipe output from `rise`, `hands`, `listen` or `separated` to `"$s" align`. Accepted headers are `ear,hand_x,hand_y,light` or `ear,hand_x,hand_y,tilt`. Group rows by A and B and preserve order within each. `align` takes no expected arrival position or time. Missing markers give a nonzero exit status.

## 3. Pass only state to the next run

Always choose fresh output names. Supply settings at each launch. The next run knows only the vessel convention and directions and velocities at file sites.

### Width 15, spontaneously emitting sea

```sh
d=$(mktemp -d)
"$s" make "$d/cloud" 50 0.25
"$s" coast "$d/cloud" "$d/one" 20 3 211
"$s" coast "$d/one" "$d/two" 20 4 830
"$s" inspect "$d/two"
"$s" field "$d/two" > "$d/points.csv"

"$s" mist "$d/all" 50 0.003 101
"$s" coast "$d/all" "$d/islands" 60 3 211
```

Extra `make` arguments give sites per side and phase gradient. `mist` takes sites per side, initial fluctuation coefficient and fluctuation seed. `coast` takes the span to advance, process count and step seed. Initial state and integration seeds are independent. Maximum step is $\min(h/3,0.2)$. Each strip needs at least three rows. In `field`, `i,j` give column and row, `x,y,z,w,u` the direction components, `px,py,pz,pw,pu` tangent velocity, `depletion` the value $s$ and `spin` local spin.

### Width 64, sea growing two cavities

```sh
d=$(mktemp -d)
"$s" clouds "$d/start" 0.30 0
"$s" inspect "$d/start" pair
"$s" pass "$d/start" "$d/interrupted" 12 211 > "$d/before.csv"
"$s" pass "$d/interrupted" "$d/end" 24 830 > "$d/after.csv"
"$s" inspect "$d/end" pair
"$s" field "$d/end" pair > "$d/end.csv"
{ cat "$d/before.csv"; sed '1d' "$d/after.csv"; } | "$s" align
```

Extra `clouds` arguments specify gradient and B’s initial phase in turns. This uses 128² and `clear` material. `pass` uses two regions and maximum step 0.16. Arguments give input, output, span and step seed. Standard output has hands and tilt without raw light. Reading the second half alone with `"$s" align < "$d/after.csv"` fails for lack of an emission marker. Joining the halves lets two retained CSVs aid the reader. Neither CSV enters sea evolution.

For this vessel only append `pair` to `inspect` and `field`. Uncompressed state occupies 80 bytes per site. Equal grids give equal lengths in both vessels. Material is never inferred from filename or header. Opening in the wrong vessel changes material and physical width. The format provides no corruption detection, compatibility or confidentiality guarantee.

## 4. Column guide

- `n` counts sites per side, `h` is spacing and `t` laboratory time. `ticks` gives synchronous steps per unit time or the reciprocal of the maximum step in partitioned `scatter`. `steps` and `bulk_steps` count actual internal intervals. `step_a1` and related columns count each strip’s first- and second-half work. `error` is relative total energy residual including heat loss.
- In `holes`, `min_since_8,max_since_8` give extrema of counts over all steps since time 8. `x` unwraps position while a single cavity remains readable. Tracking resumes on return from several to one. `area,width_x,width_y,core_spin` refer to the largest component by area. `light` and `wave` sum optical kinetic and spring energy. `outside` uses radii at least 4.5 and `peak_outside` takes the maximum at integer times. Use the origin without a cavity.
- In `recoil`, `sign` gives incidence direction. The sign of `strength` sets displacement and velocity signs. `near_px` is the momentum indicator within radius 5 and `near_optical_px` its optical component. `rest` starts with a cavity and `birth` with a cloud. `skew` is coefficient $\eta$ contributing to spontaneous emission.
- In `genesis`, `initial_cores,initial_light` are checked zero for each sample. `samples_a,samples_b` count actual observations after formation. Losing track sets `lost` true and discards the clock fragment. Columns starting with `z_` are markers from tilt. `last_a,last_b` count turns at the respective final records. Final samples can be asynchronous.
- In `origins`, `adjusted` adds the initial phase difference externally to the estimated correction and wraps by one turn. `phase_residual` is the difference from zero initial offset with the same gradient, seed and reader. In `handoff`, `late_` denotes a listener arriving in the second half and `joined_` one with both halves. `b_same_mark` tests whether both select the same B peak within half a sample.
- In `clocks`, `lab_` marks laboratory time. `a_send,b_arrive,a_return` are markers in local turns. `radar_turns,add_to_b` give half the round trip and midpoint correction. `simultaneity_error` measures corrected B against A at equal laboratory time. `speeds` also varies recovery time before marker selection. `passes_absence` requires all three markers and no selected echo in the absent-peer control.
- In `front`, `lab_x,lab_y` give the trough relative to the launch origin and `moving_r` its distance to the current cavity. `local_lab_t` gives interpolated laboratory time at each point. Centre, semiaxes, residual and synchronisation estimates aggregate 32 directions. `diagonal_observed` is a 45° sample withheld from interpolation setup.
- In `async`, `max_gap` gives the largest internal step count gap to a neighbour and `encounters` sums meetings across seams. `serial_equal` compares with a serial audit and `delay_equal` with the same schedule without delay. `rms,seam_rms` measure direction differences from synchronous integration. `flight` indicates a local fourth-order integration of each site’s own force. In `scatter`, `grad_x,grad_y` are square roots of sums of squared neighbour differences of $s$. `light_gradient` is optical spring energy.
- In `white`, `ear` indexes lower left 0, lower right 1, upper left 2 and upper right 3. `omega` is the preparation angular velocity. `light_` and `tilt_` read light and tilt in one cavity. `modes` measures inverse participation in frequency and `share` the share of the largest bin and its neighbours. `memory` compares peak amplitude and sign per turn. `sparse_peak,peak_tilt,raw_peak` use 8 and 32 samples per turn and actual integration points respectively. `hand_diff` is the maximum difference in turns over a clock’s record. `remains` compares two worlds from outside and `identical` checks every saved byte.

In `wake`, `paired` compares opposite histories on the same schedule, `repeat` the same history on different schedules and `separate` different histories on different schedules. `seed,other_seed` seed integration. The initial irregular light seed is always 93. `samples,other_samples` give the two record lengths. `ticks` stays blank without a common step. Compute `hand_diff` only for `paired` with matching sample times. `opposed` is 1 if corresponding samples in the same turn have opposite tilts both of magnitude at least $10^{-6}$.

## 5. Verification

```sh
cargo test --offline -p aether-sea -j 1 -- --test-threads=1
cargo test --offline -j 1 -- --test-threads=1
cargo clippy --offline --workspace --all-features --all-targets -j 1 -- -D warnings
cargo fmt --all -- --check
```

Test [local equations](../../research/aether-sea/src/check.rs), [physical controls](../../research/aether-sea/tests/medium.rs), [child processes](../../research/aether-sea/tests/peers.rs), [independent reader](../../research/aether-sea/tests/readout.rs) and [relationships among tables](../../research/aether-sea/tests/records.rs) separately. Ordinary tests skip long regenerations. Use the individual commands above for complete data.

### Checks at the time of recording

In the environment above 405 workspace tests passed including 31 in `aether-sea`, with zero failures. The two previously `ignored` tests, a transport test requiring NATS Server and OpenSSL and a high-resolution slit test, were left out. The full run paused between executables to limit heat and used no test selection filters. Clippy across features and targets and formatting checks also passed.

Separately `target/release/sea` regenerated all 18 tables byte for byte. To compare integration schedules use rows with varying settings within a table. Repeatability and robustness to changed steps are separate checks.
