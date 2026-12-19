# Reproduce the nameless grains

[Research and equations](../notes/ETHER_RESONANCE.md) · [Observatory](index.html#light) · [Contact law](../../research/aether-sea/src/origin/resonance.rs) · [Experiments](../../research/aether-sea/src/lab/resonance.rs)

## Comparing records by light alone

`aether-sea` uses only the Rust standard library. Run at the repository root with the checked-in lockfile. Neither a broker nor a certificate is required.

```sh
cargo build --locked --offline --release -j 1 -p aether-sea
s=target/release/sea
{
  "$s" resonance trace a remnant
  "$s" resonance trace b remnant
} | "$s" resonance compare
```

```csv
intervals,second_a,second_b,same_records,first_out_difference,first_in_difference,same_input_at_split
64,2,,2,2,3,true
```

Columns give intervals after the first emission, extra emission intervals for A and B, matching prefix length, first different output, first different absorption and whether inputs matched through the emission decision. Count the first emission as 0. A blank for B means no extra emission during the window. If reception already differs at the first output difference the last column reads `false`. If emissions never differ it stays empty.

Each `trace` call starts an independent world. Each row contains just emitted and absorbed amounts for three colours. A repeated header separates traces. `compare` never calls the simulator and rejects extra columns such as identity, time or internal motion. An external reader aligns the two records by local emission order. Neither observer receives the other record. Alignment establishes no external simultaneity.

```sh
{
  "$s" resonance trace a
  "$s" resonance trace b
} | "$s" resonance compare

"$s" resonance witness 33
"$s" resonance remnant 113
"$s" resonance trace a remnant 114
```

Without `remnant` use `g=1.08`, `θ=0.30`, trial 33 and 8 cycles. With it use `g=1.25`, `θ=0.72`, trial 113 and 64 cycles. The `witness` and `remnant` tables include laboratory vibration measurements. The probe column is blank on contact-only rows and zero for periodic emission alone. Absorption accumulated during an interval is read at its crest.

## Explore offline

Open [`index.html`](index.html) locally. All 13 tables are embedded. The controls change the displayed records. Rust computes the motion and emission.

1. In **[Two lights](index.html#light)**, select B crosses and Next crest in trial 113. Switch to Show sent and received light only. Compare intervals 2 and 3. Try trial 33 for a different emission order.
2. In **[Remembering](index.html#memory)** compare Shared · 4, Fast decay and the control using only each grain's own vibration. The horizontal axis shows contact stages at unequal times.
3. In **[Light range](index.html#space)** switch to the branch where vibrations become heat with the original map and light intact. The lower neighbour criterion explores a separate map trial.
4. In **[Symmetry](index.html#symmetry)** compare the pilot gains and thresholds, follow-ups with actual emissions, and unmatched encounters.

## Record index

The 13,907 rows exclude headers. Each stem is a `sea resonance` subcommand.

| File | Rows | Experiment and columns |
|---|---:|---|
| [memory.csv](memory.csv) | 189 | Seven conditions before contact and at eight stages, three scoring rules. `gap=-1` before contact. `paired=(wins+ties/2)/trials`. |
| [stream.csv](stream.csv) | 640 | Uniform contact. `age` totals the two grains' contacts since their last meeting. `new` means a first meeting. Candidate preference is `Σhalf_points/(2Σchoices)`. |
| [space.csv](space.csv) | 1,620 | Five conditions, three populations, 12 trials, three criteria, three times. Multiply `start,end` by population to get contacts. `t_near,t_far` sum interval transmissions. |
| [pulse.csv](pulse.csv) | 1,440 | Three continuations after spontaneous emission. `absorbed` is cumulative group absorption. `field` is the surviving fraction in the whole world. Add `field` only once per five groups. |
| [indirect.csv](indirect.csv) | 6,144 | Two groups with no direct source contact. `two,far` count eligible grains. Compare `heat_two/two` and `heat_far/far` where both counts are positive. |
| [twins.csv](twins.csv) | 1,024 | 16 conditions. `blue_a,blue_b` indicate extra flashes at the next crest. `second_a,second_b` give the actual extra flash interval, blank if absent. |
| [gain.csv](gain.csv) | 240 | Exploration only. Two histories, 10 gains, 12 thresholds. `one_k` counts one-sided pairs through cycle k. The first four count columns concern the next crest. |
| [duration.csv](duration.csv) | 512 | Eight conditions through 64 cycles. `peak` is the largest absolute amplitude at a crest, `last` the signed final amplitude, `cross` the first crossing contact. |
| [runout.csv](runout.csv) | 56 | Trial 113 extended to 8,192 cycles. Two rules, two observers, 14 powers of two. `energy_error` is absolute world energy error. |
| [witness.csv](witness.csv) | 300 | Trial 33. Both sides of every contact from immediately before first light through eight cycles. |
| [remnant.csv](remnant.csv) | 206 | Trial 113. First flash is contact 0. Keep all contacts through 40 and each crest thereafter. |
| [double.csv](double.csv) | 384 | A world of 48 with modified four-grain encounters. `crossed` counts proposals between groups. `one_same_input` counts pairs with equal input and just one extra emission at the next crest. |
| [free.csv](free.csv) | 1,152 | Random encounters from birth. `born` counts first probes and `complete` grains that also reach the next crest. `bin=0` disables rounding. `one_same` counts one-sided pairs with matching input. |

## Boundaries of independent replication

- The [reunion controls](../../research/aether-sea/src/lab/resonance/memory.rs) use seeds 1–256 with matched contact counts. `stream` uses 1–32. Only laboratory records identify a partner. Multiple candidate comparisons can arise from one contact.
- For [maps](../../research/aether-sea/src/lab/resonance/space.rs) prepare $N$ grains over $64N$ contacts. `space` uses seeds 1–12, `pulse` 1–32. Explore `indirect` with 201–456 and check the same settings with 457–2248. Branches receive identical post-emission contacts.
- [Two-observer experiments](../../research/aether-sea/src/lab/resonance/twins.rs) use seeds 1–32 for exploration, 33–96 for the next crest and 97–160 for long follow-ups. `same_body` and `same_partners` compare all contacts to the first flash. `same_fields` checks optical states at both ends immediately before each contact. `same_input` compares the observed six columns excluding the current emission. The last two checks extend to the next crest in `twins` and to the first extra emission in `duration`, or to the last crest if neither emits.
- [Double worlds](../../research/aether-sea/src/lab/resonance/double.rs) use seeds 301–364. [Unpaired follow-ups](../../research/aether-sea/src/lab/resonance/free.rs) use 3001–3032. Their two checkpoints share one run. Rounding leaves inputs to the law unchanged.

Seeds reproduce contacts and recur across conditions. Grains, pairs in one world and repeated times are correlated observations.

## Rebuild in fresh files

```sh
set -eu
s=target/release/sea
out=$(mktemp -d)
mkdir -p "$out/resonance"
for t in memory stream space pulse indirect twins gain duration runout witness remnant double free
do
    "$s" resonance "$t" > "$out/resonance/$t.csv"
    cmp "$out/resonance/$t.csv" "docs/resonance/$t.csv"
done
"$s" resonance report "$out" > "$out/resonance/index.html"
cmp "$out/resonance/index.html" docs/resonance/index.html
```

Byte comparisons assume the same build environment. Trigonometric functions, near-threshold decisions and final digits may vary. To rebuild only the replay, `"$s" resonance report docs` writes the bundled data to standard output as HTML. For a standalone build see [the `rustc` instructions](../phase3/README.md).

```sh
cargo test --locked --offline -p aether-sea -j 1 -- --test-threads=1
```

[Two-grain invariants](../../research/aether-sea/tests/resonance.rs) · [Optical process boundary](../../research/aether-sea/tests/resonance_cli.rs) · [Recount the tables](../../research/aether-sea/tests/records/resonance.rs) · [Previous study](../origin/README.md)
