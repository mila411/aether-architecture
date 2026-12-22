# Span · A distance to no one

**Construction 13** · [Observatory 21](index.html) · [The experiment](../notes/ETHER_SPAN.md) · [The springs](FIELD.md) · [The measurement](READING.md) · [Processes](PROCESS.md)

Let both points and the ruler disappear. A returning point estimates a greater separation and a smaller ruler. [Open the two worlds](index.html#reveal) and look for the other point. Then [let both points come back](index.html#pair). Moving the ends apart and shrinking the ruler can give both observers identical packets, even when all three structures press on the same medium.

## Two worlds

From the repository root with stable Rust, use one build job. The [new crate](../../research/aether-span/) uses only the standard library. The binary can run without the archive.

```sh
cargo build --release --offline --locked -j 1 -p aether-span --bin span --example trials
s=target/release/span
"$s" demo
"$s" alone 0 | "$s" diameter
"$s" alone 1 | "$s" diameter
cargo test --release --offline --locked -j 1 -p aether-span -- --test-threads=1
```

Both last lines are `7.271853 1.194963 +-`. The first number estimates separation, the second width. The first sign says the ends moved apart and the second says the ruler shrank. A change must exceed a factor of 1.10. With the second preparation, only one end has returned.

| Command after `span` | What it receives or emits |
| --- | --- |
| `demo` | The bench shows runs 3 and 71 with one reader and the ruler centre. |
| `marks 71` | Local records from one reader. Accepts run 0 through 71. |
| `read` | Read records on standard input, one per line, with no saved history. Estimate centre distance and width. |
| `ends 71` | One end's records from a mirrored pair sharing four recording fields. Same run range. |
| `diameter` | Apply the mirror hypothesis to each input independently. Double the estimated radius. |
| `alone 0`, `alone 1` | Moving pair through time 32, before and after imposing a reversal of the partner at step 957. |
| `fork 0`, `fork 1` | Six inputs from the right end in two other worlds. The two endpoints here have separate records. |
| `processes`, `inline` | Replay both directions of communication with 32 child processes in total or with ordinary calls. The `peer` subcommand serves the internal line protocol. |

Try `"$s" marks 71 | "$s" read` and `"$s" ends 71 | "$s" diameter`. The two experiments can give different recovered marks. The first leaves out the second observer entirely. The second lets it write. Compare [which impulses reached the sixth reading](index.html#last).

## Reproduce all 24 tables

[Source at recording](https://github.com/mila411/aether-architecture/tree/e259ca3a06cfa6a0a333446a154a9b149c8b3f0f/research/aether-span) · [Bench](../../research/aether-span/examples/trials.rs) · [Checker](../../tools/check_span.rs) · [Room projection](../../tools/span_room.rs)

The 13,986 data rows were recorded with rustc 1.89.0 on aarch64-apple-darwin. Use the build above. Each named experiment runs independently. For a small check use `target/release/examples/trials pair`. Reserve a suitable worker for a complete replay. There is no random seed, service, GPU or upload. Use a fresh directory outside the checkout.

```sh
set -eu
out="$(mktemp -d)"
for name in pilot screen standing skew friction cool holdout controls erase path \
    cone twins stretch pressure endpoints shared refine parts alone later scene pair reciprocal
do
    target/release/examples/trials "$name" > "$out/$name.csv"
done
target/release/span processes > "$out/processes.csv"
target/release/span inline > "$out/local"
cmp "$out/processes.csv" "$out/local"
rustc --edition 2021 -O -D warnings tools/check_span.rs -o "$out/check"
"$out/check" "$out"
rustc --edition 2021 -D warnings tools/span_room.rs -o "$out/room"
"$out/room" --check
```

The checker requires the same headers, ordering, number of rows, fields and bytes. It also rederives the two lengths, checks the visit scores, reconstructs four trajectories from positions and observed debits, checks the energy windows, verifies the two histories at the deadline and reassembles the eight local record components. It checks the two-point deformation decisions against the measured contacts and the foot bins against the unrounded samples. These checks cover selected relations. They are not a second independent simulation of every variant.

Different math libraries may alter the last digits, a bin or a threshold crossing. Keep any mismatch. `"$out/check" --relations "$out"` runs the selected checks without awarding byte reproduction. The room generator selects measured fields from the CSVs and inserts them into the template in [index.html](index.html). Inspect an updated copy with `"$out/room" > "$out/index.html"`. The browser recomputes display statistics and rounds archived stretch samples. It runs no field solver.

## Archive and order of experiments

Use the protocols below as records of the decisions made at each stage. The main survey, follow-ups and interventions were designed successively. The paired tests reused selected preparations. Rows within and across files are dependent.

| Preparation and observation | Evidence |
| --- | --- |
| [First protocol](PROTOCOL.md) and [pilot](pilot.csv) | Six compact drives. The [initial console example](../../research/aether-span/examples/first.rs) also prints unrounded readings for inspection. |
| [Screen plan](SCREEN.md) and [screen](screen.csv) | 168 shared-origin launches with odd twist in the sensor, including zero bias. Every visit is retained. |
| [Standing](standing.csv) | Analytic control with prescribed offsets. `wire` is nominal separation, `target` is ruler presence, `fresh_*` uses unrounded samples, `analytic_w` uses continuum phase. |
| [Follow-up](FOLLOWUP.md), [skew](skew.csv), [friction](friction.csv) | 60 asymmetric rate preparations. Eight selected earlier drives at eight losses. |
| [Transfer plan](TRANSFER.md), [cool](cool.csv), [holdout](holdout.csv) | Retest the 60 at loss 1.5. Then 36 disjoint preparations, even ID without loss and next odd ID with 1.5. |
| [Controls](controls.csv) and [erasure](erase.csv) | [Index of perturbations](READING.md#perturbations). `record` after intervention, `removed` external energy removal, `peak` maximum later reader magnitude. |
| [Path](path.csv) | Separate single-reader trajectories for 3, 39, 63 and 71, steps 0–1,024. `r_*` and `b_*` give ruler and reader edges, peaks and peak indices. `motion` is recording energy, `k_rule` and `k_eye` are full rotary energies. `hottest` is the best 49-contact fraction of their sum. |

On the survey tables `event` starts at one. Zero is a launch without a gate. `formations` and `births` count transitions from no excursion anywhere to at least one. `contacts` counts local gates. `intervals` and `longest` count certified gaps and maximum whole steps in one gap since the preceding gate. Sites and linearly interpolated edges are in contact indices. `d,w` are measured in material lengths. A −1 denotes an unavailable length or index. Inspect excursion counts before using edge fields. `on`, `off` and `lost` mean inferred presence, absence and unresolved. `close` refers to a fresh measurement. `exact` compares the recovered triple with the previous fresh triple. `retained` gives the oracle verdict.

`begin` and `finish` are mechanical energies. `debit` is signed transfer at a visit. `paid`, `stored` and `heat` are launch totals on the survey rows. `carried` and `energy` are the recording energy and full mechanical energy just after that visit. The survey `drift` is the maximum absolute balance error at visits and completion. Other tables give a signed residual at the recorded sample or stated end, including heat and external work. Energies are sums in contact units. Changing density also changes the work represented by a preparation.

| Two readers and their records | Evidence |
| --- | --- |
| [Search](cone.csv), [refinements](twins.csv), [processes](processes.csv) | Different geometries behind the same packets. `sub` refines time after the drive, `birth` is the number of later substeps. `local` and `star` are peak absolute differences at a gate and its three-site neighbourhood. [Protocol and costs](PROCESS.md). |
| [First diameter plan](ENDPOINTS.md) and [endpoints](endpoints.csv) | One sensing polarization, even and odd drives, all participating gates. Event zero preserves a silent launch. |
| [Shared plan](SHARED.md), [shared](shared.csv), [refine](refine.csv) | Two polarizations and one ruler. `event` counts steps with at least one gate. `end` identifies a polarization on the bench. `span` can include coincident sites. `d,w` require two distinct sites and a ruler. `read_*` and `past_*` are local diameter and width estimates. |
| [Partner test](OTHER_END.md) and [parts](parts.csv) | Controlled removal of the immediately preceding recording impulses, keeping the reader trajectories fixed. `q0,p0` through `q3,p3` are the recording components. |
| [Alone](alone.csv) and [later](later.csv) | Turn one polarization inside a gap. `partner` is a simultaneous gate index. `other_count` counts actual partner islands then. `other_first` gives the first such gate after the turn through time 32. `later` continues to time 40. |
| [Scene](scene.csv) | Four full shared trajectories through time 40, turns at 957 and 510 or their controls. Edges and magnitude peaks use seven decimals. `clear` tests the next drift. Only here are the two recording partners drawn. |

| When the contacts move | Evidence |
| --- | --- |
| [Strain plan](STRAIN_TEST.md), [stretch](stretch.csv), [pressure](pressure.csv) | One endpoint and the ruler centre. `k_axial` includes spring and kinetic energy. `scale` samples the right bond. `local` uses both bonds. `bare`, `corrected` and `material` compare the same traces with different rules. `est_*` uses local stretch. |
| [Pair plan](PAIR_STRAIN.md) and [pair](pair.csv) | Between actual endpoints. A passive axis with equal pointwise work. `x_a,x_b` are endpoint positions, `x_l,x_r` are ruler edges in M₀. `low` bounds spacing over each drift. |
| [Reciprocal plan](RECIPROCAL.md) and [reciprocal](reciprocal.csv) | All three motions load the axis. `low,high` are sampled extrema after intervention. `foot_*` gives mean local stretch, `bin_*` its nearest bin and `book_*` the five actual torsional packets. [Both feet](FIELD.md#both-feet). |

The [previous construction](../fathom/README.md) uses a different calibration contract. Its code and measurements remain available.
