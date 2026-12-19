# Reproducing motion without persistent grains

[Research note](../notes/ETHER_CONTINUITY.md) · [Replay](index.html) · [Equation of motion](../../research/aether-sea/src/continuity.rs) · [Experiments](../../research/aether-sea/src/lab/continuity.rs)

## Compare the two possible pasts

Run from the repository root. Only the Rust standard library is needed. The build and data generation can run serially, without a broker, GPU or certificates.

```sh
cargo build --offline --release -p aether-sea -j 1
s=target/release/sea
"$s" continuity record fork a 8
"$s" continuity record pair a 8
"$s" continuity record fork a 16
"$s" continuity record pair a 16
```

In `fork` a small disturbance concentrates into one eye and divides into two. The `pair` control starts with two bright intervals. Replace `a` with `b` for the other eye. Both worlds use the same equation and detector. `record` rounds to five decimal places. At time 16 both A records read

```csv
early,crest,late
1.85931,3.68325,2.59796
```

The columns are simultaneous relative intensities on the early shoulder, crest and late shoulder. Early and late designate phases, not sample times. The laboratory selects the role and instant. `record` uses the instantaneous law. The later `trace` experiment uses delayed response.

### Read the original light without external illumination

```sh
for port in parent a b a-late b-late
do
    printf '%s\n' "$port"
    "$s" continuity emit 102 "$port" | "$s" continuity recall
done
```

Pass `emit` an initial condition number and the requested exposure. `parent` is the single peak rising through 2.7. `a` and `b` are each crest rising through 3.2. `a-late` and `b-late` use 3.6. Search to time 10. An unresolved crossing returns an error. The archive covers runs 101 to 132.

`recall` receives one triple at a time. Its calibration depends on brightness. `early` indicates a stronger early shoulder, `late` a stronger late shoulder, and `unresolved` an abstention. Trial 102 gives `late`, `early`, `late`, `unresolved` and `unresolved` in sequence. In trial 103 the first three are all `early`. Compare the pre-division light and the answers independently. The laboratory pairs the records by trial.

### Compare two readings

```sh
"$s" continuity trace parent forward | "$s" continuity listen
{
  "$s" continuity trace a forward 12
  "$s" continuity trace b forward 12
} | "$s" continuity listen
```

```csv
contrast_1,reading_1,contrast_2,reading_2,joint,reading_joint
0.1595423009630928,forward,-0.15961571115315176,reverse,0.00003670509502948227,forward
```

Run the two measurements separately. Pipe only light into a new process. `listen` accepts one or two copies of a header and one row. It rejects time, identifiers, extra columns and negative or non-finite intensities. Repeat the header between triples. `listen 0.00001` gives the standard floor. `forward` means forward, `reverse` reverse and `unresolved` unresolved. Empty cells indicate missing values, distinct from zero or an abstention.

Try `quiet` in both worlds for no illumination. Shift A alone to 12.025 to see what happens to the joint answer. `trace` accepts `quiet`, `forward`, `reverse`, `focus` and `spread`. Defaults are `forward`, 8.75 for the parent and 12 for A and B. Times range from 0 through 160 in multiples of 0.005. An unresolved requested peak is an error.

## Rebuild the records

`index.html` is a static Rust-generated page containing 13 tables. Open it locally without replaying the solver. After the build above, regenerate all 20 tables in fresh files. The workspace includes a lockfile so you can add `--locked` to the build.

```sh
set -eu
s=target/release/sea
out=$(mktemp -d)
mkdir -p "$out/continuity"
for table in bare mist shape lineage inherit profiles life conditions flow exchange \
    sight timing radiation cuts location local_grid blind scores limits volume
do
    "$s" continuity "$table" > "$out/continuity/$table.csv"
done
"$s" continuity report "$out" > "$out/continuity/index.html"
printf '%s\n' "$out/continuity/index.html"
```

Compare files with `cmp` in the same build environment. Platform math and compiler differences can move final digits or near-zero residuals. Compare signs, thresholds, intensities, totals and dependence on resolution before updating a record.

```sh
cargo test -p aether-sea --locked --offline -j 1 -- --test-threads=1
cargo clippy -p aether-sea --locked --offline -j 1 --all-targets -- -D warnings
```

The root workspace needs no registry index. To isolate `aether-sea` and its records still further, make a temporary workspace with the same relative paths.

```sh
root=$(mktemp -d)
mkdir -p "$root/research"
cp -R research/aether-sea "$root/research/"
cp -R docs "$root/"
printf '[workspace]\nmembers = ["research/aether-sea"]\nresolver = "2"\n' > "$root/Cargo.toml"
(
    cd "$root"
    cargo generate-lockfile --offline
    cargo test --locked --offline -j 1 -- --test-threads=1
)
```

## Record index

Counts exclude headers. The 20 tables contain 6,999 data rows. Each stem names a `sea continuity` subcommand. The default is `bare`.

| Table | Rows | Reading the columns |
|---|---:|---|
| [bare](bare.csv) | 1,809 | Instantaneous law, 3 histories × 201 times × 3 sensitivities. `max` is the maximum of 512 samples. `from_old` begins at 5.05 with a gate of 2.5 for all sensitivities. The immediate projection is omitted. |
| [mist](mist.csv) | 64 | Disturb the first 6 components in 16 ways, with and without the first component and under two laws. `dark` counts dark samples between first light and division. |
| [shape](shape.csv) | 147 | Symmetric profiles without a brightness test. `slope` and `curvature` give central velocity gradient and intensity curvature. `current` is the largest absolute flux after removing rigid spin. `stationary_offset` gives the predicted peak offset of a bimodal stationary profile using measured coefficients. `wash` and `flat` reduce the asymmetry at 12 to 1% and 0%. |
| [lineage](lineage.csv) | 853 | Change the initial state under the same law. Compare separate intensities every 0.05. One row per instant before division. `delta` is the largest absolute difference among the three bands. |
| [inherit](inherit.csv) | 384 | Instant response without illumination. 32 initial states × 6 settings × 2 stages. `target` is the parent asymmetry at 2.7. `signal_a,b` estimate it from light at `level`. `even` removes the initial bias. `varied` changes diffusion. `read_joint` compares the two readings. |
| [profiles](profiles.csv) | 380 | `p0` to `p128` span −π to π relative to the first harmonic with coincident endpoints. `old_` denotes the old bright region's contribution under mixing. Sampling is denser around division. |
| [life](life.csv) | 257 | Delayed law, no illumination, times 0–32. `arcs` counts bright regions, `peaks` their peaks and `eyes` separately readable maxima. |
| [conditions](conditions.csv) | 33 | Vary the initial condition, coupling, diffusion, spin and sensitivity separately. `birth`, `double` and `split` give first detection of a single eye, two peaks and separate eyes. |
| [flow](flow.csv) | 60 | Follow the delayed bright region from 8.75. `old_*` is a fraction of all motion. `fate_*` and `origin_*` normalize by parent and current peak respectively. `ordered_*` assumes preserved order. |
| [exchange](exchange.csv) | 84 | Mark A, B and the outside region afresh at time 12. The three rows at each time sum to the current total under either convention. |
| [sight](sight.csv) | 215 | Five histories. `unresolved` marks an inability to separate the bright regions. `a,b` use the current relative phase order. |
| [timing](timing.csv) | 180 | Offset one delayed sample by 0–0.5. A control moves both together. |
| [radiation](radiation.csv) | 444 | Integrate the two bands across entire bright regions. `ambient` is the combined asymmetry. `panels` counts Simpson subdivisions per interval. |
| [cuts](cuts.csv) | 245 | Replace parts of the delayed state at 8.75. `spectrum` and `strain` retain only the indicated part of the illuminated solution. `reseed` keeps strain. `restart` resets both. |
| [location](location.csv) | 630 | Retain a local asymmetry at 5.05 with instant response. `odd_share` weights the squared odd component. `projection_max` and `leak_max` are the largest immediate projection error and leakage where the weight vanishes. |
| [local_grid](local_grid.csv) | 63 | Independent finite volumes at three resolutions. Compare half the absolute difference between each erased point and its reflection to `leak_max`. |
| [blind](blind.csv) | 960 | 40 initial states × with or without later illumination × 3 histories × 4 time windows. `cal` covers the first 8 sets, `test` the remaining 32. Settings and answers are for scoring. |
| [scores](scores.csv) | 104 | `test` only. `n` counts illuminated trials and `quiet` unlit controls. Separate abstentions, errors and missing readings. `template` compares three intensities rounded to 10⁻⁵. |
| [limits](limits.csv) | 15 | Forward history with delay. `tail` is the largest magnitude among the highest three moments. `min` is the minimum sampled intensity through time 12. |
| [volume](volume.csv) | 72 | Independent finite volumes. `fork,pair` are two unlit preparations. `wing_*` are the shoulders of the first maximum in the phase scan. `crest_low,crest_high` are ordered by increasing intensity. |

[Archive tests](../../research/aether-sea/tests/records/continuity.rs) recompute signals from the stored light, exclude the 8 calibration sets and recount correct, wrong, unresolved and false unlit readings. Votes for `template` are rebuilt from individual outputs. In `inherit`, early is −1, late +1 and unresolved 0. In the illumination test `quiet` has label 0, `forward` +1 and `reverse` −1. The focusing variants `focus` and `spread` fall outside this three-way test.
