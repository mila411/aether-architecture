# Reproducing distance and clocks

[Research and derivation](../notes/ETHER_ORIGIN.md) · [Observatory](index.html) · [Medium and contacts](../../research/aether-sea/src/origin.rs) · [Light and readers](../../research/aether-sea/src/origin/light.rs) · [Laboratory](../../research/aether-sea/src/lab/origin.rs)

## Where to begin

[![Both sides wrote after B resumed, while A still saw the crash record in interval 50](silence.svg)](index.html#silence)

Open `index.html` locally in a browser. It embeds the tables and runs without a server, network, account or external library. Each view replays a different experiment.

1. In **[Bonds](index.html#birth)** replay from the start. Follow remembered partners before first light. Rearranging the diagram leaves the record intact. The axis orders selected bond and first-light events. Playback speed and drawn lengths are arbitrary.
2. In **[My light](index.html#light)** choose grain 17, interval 1. Compare the received amount with its own probe disabled.
3. In **[Clocks and range](index.html#distance)** compare white and orange outlines. They exchange the emitting and reflecting roles. Vary the detection floor to change which pairs go undetected.
4. In **[Double world](index.html#cover)** have only one counterpart send an extra probe. The 24 and 48 grain records differ most at interval 8. With ordinary emission they overlay throughout.
5. In **[Silence](index.html#silence)** choose trial 02 and pause. Advance A from flash 50 to 52. The personal view hides B’s writes and the comparison with permanent failure. Use the process test below to isolate the actual input.

## A reader in another process

Run from the repository root. `aether-sea` uses the standard library alone. See also the [standalone build](../phase3/README.md).

```sh
cargo build --offline --locked --release -j 1 -p aether-sea
s=target/release/sea
"$s" origin trace dawn | "$s" origin hear
"$s" origin trace double | "$s" origin hear
"$s" origin trace bare | "$s" origin hear
"$s" origin beacon pause 2 | "$s" origin watch 0.001 3
```

`trace` and `beacon` output only `out_pilot,out_probe,out_red,in_pilot,in_probe,in_red`. Each row is one emission. The first three values are the requested strengths and the last three the preceding absorption, in single-flash energy units. No grain number, graph, time, randomness or process status appears.

- `trace` defaults to `dawn`, the first observer naturally emitting blue. `double` builds a connected double cover. `muted` suppresses the counterpart's blue. `sky` enables all reflectors after formation and `bare` disables them. Records cover emission 0 and 16 further intervals.
- `hear [floor]` requires a blue probe at emission 0 and reports first detection, the half round-trip interval and accumulated red. Default `0.00001`. An unavailable range is blank.
- `beacon CASE [SEED]` accepts `live pause crash shutter delay gone frozen` as cases. Default seed 1. The archive uses 1–8. A seed that fails to yield the necessary sources or duration gives an error.
- `watch [floor [count]]` defaults to `0.001 3`. It counts own emissions starting at 1 in input order. Only rows advance the wait. A suspended process never invents missing light. `watch` responds line by line without closing the connection. `watch` permits 65,536 bytes per row and `hear` 65,536 for the complete record.

Compare actual optical records. In trial 2 the pause and permanent failure agree for the first 51 rows after the header.

```sh
out=$(mktemp -d)
"$s" origin trace dawn > "$out/dawn"
"$s" origin trace double > "$out/double"
cmp "$out/dawn" "$out/double"
"$s" origin beacon pause 2 > "$out/pause"
"$s" origin beacon crash 2 > "$out/crash"
head -n 52 "$out/pause" > "$out/prefix"
head -n 52 "$out/crash" | cmp "$out/prefix" -
"$s" origin watch < "$out/pause" | sed -n '50,54p'
```

## Regenerate 15 tables

The 3,360 rows exclude headers. An empty field is unavailable or undefined. To replay without overwriting anything, use `s` from above and a fresh directory.

```sh
replay=$(mktemp -d)
mkdir -p "$replay/origin"
for trial in birth bonds scale leak causal release radar sky voices clocks cover twins silence service trace
do
    "$s" origin "$trial" > "$replay/origin/$trial.csv" || exit 1
done
"$s" origin report "$replay" > "$replay/origin/index.html"
"$s" origin figure "$replay" > "$replay/origin/silence.svg"
cargo test --offline --locked -p aether-sea -j 1 -- --test-threads=1
```

`report [DOCS]` and `figure [DOCS]` default to `docs` and read `origin/*.csv` beneath it. Floating-point final digits can vary. Archive arithmetic, short live checks and tests of separate reader processes are independent.

| Table | Rows | Interpretation |
|---|---:|---|
| [birth](birth.csv) | 64 | Four trajectories. `offers` is the laboratory stopping point. `contacts` counts actual interactions. `first_red` is the contact number of the first emission with positive absorbed red. |
| [bonds](bonds.csv) | 82 | Trial 1, 59 accumulations and first light of 23 grains. `weight` is updated multiplicity. `spin` is angular momentum at first emission. |
| [scale](scale.csv) | 256 | Four populations × eight settings × eight trials. `within1..3` count distinct unordered pairs within each shortest path length. `span` gives the largest finite distance. `shared/union` measures later recurrence. |
| [leak](leak.csv) | 48 | Three initial reserves × eight trials × two acceptance laws. `outside` counts reflectors unreachable along saved bonds. `outside_hits` counts returns detected from them. |
| [causal](causal.csv) | 16 | Eight trials for two settings. `height` is the longest chain, `widest` the largest set at one height and `unrelated` the incomparable pairs. Compare light and full states after reordering. |
| [release](release.csv) | 32 | Four ways of stopping the lottery. `remaining_pairs` counts executable pairs after the last layer. `red_readers` counts emitters detecting red. |
| [radar](radar.csv) | 506 | 23 emitters × 22 reflectors. `hops` counts shortest saved bonds. `earliest` is the earliest causally possible return interval. `first_low,first,first_high` use thresholds 1e−10, 1e−5 and 1e−3. `launch` is the contact of emission after formation. |
| [sky](sky.csv) | 799 | One natural emitter and all or no reflectors for each of 23 grains. Emissions 0 through 16. `red` is red absorbed per interval. |
| [voices](voices.csv) | 204 | 12 probe sources × 17 intervals. `cross` subtracts reception from self alone and others alone from the joint reception. |
| [clocks](clocks.csv) | 20 | Four encounter continuations × five measures on one sample. `low,normal,high` refer to the three thresholds above. `events,own` compare all contacts and own contacts to the first causal path. `lo,hi` are products in the strongest counterexample. |
| [cover](cover.csv) | 16 | Eight trials each for two isolated groups and a crossed cover. `reach` is the emitter's component size. `radius,larger_radius` give the farthest distance from each source. `first_change` marks the first difference after muting a counterpart, `first_request` after an extra probe by the observer. `_red` denotes the first red difference of at least 1e−5. |
| [twins](twins.csv) | 68 | Red absorption by grain 15 in trial 1. `extra_sent` is 1 only for its extra probe. `muted_48` is a distinct intervention suppressing the counterpart's initial probe. |
| [silence](silence.csv) | 1,008 | Seven conditions for trials 1 and 2. `held` counts queued proposals. `prefix` means all optical values match permanent failure so far. `unrelated` counts unordered write pairs within one interval. |
| [service](service.csv) | 224 | Eight trials × seven conditions × four decision rules. `matching_crash` counts initial rows matching a crash. `both` counts intervals with both writers. `after_resume` counts these from 49 onwards. `outside_b` counts B writes after A stops. |
| [trace](trace.csv) | 17 | Natural light without external metadata. Read directly with `"$s" origin hear < docs/origin/trace.csv`. |

Formation ends after at most $80Nq$ external proposals. Trial 1 uses 24 grains, $q=5$, reunion probability 0.45 and seed 1. Reuse [`prepare::draw`](../../research/aether-sea/src/prepare.rs) for draws. `clocks` compares the normal continuation with seeds 10001, 10002 and 10003. Detect differences before display rounding. The reader and runs bound input size and contact opportunities. Out-of-range or insufficient records return errors.

[Runtime invariants](../../research/aether-sea/tests/origin.rs) · [Process tests](../../research/aether-sea/tests/origin_cli.rs) · [Archive checks](../../research/aether-sea/tests/records/origin.rs) · [Previous room](../frames/README.md)
