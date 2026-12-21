# Vigil · An aperture with no appointment

[Open the room](index.html) · [Read the argument](../notes/ETHER_VIGIL.md) · [First protocol](PROTOCOL.md) · [Continuing streams](CONTINUATIONS.md) · [The two-body test](DUET.md) · [Rust](../../research/aether-vigil)

The instrument accepts one signed field. It can pay for a report, keep some of it, and compare that sample with whatever comes back. It receives no observation window, shared clock, origin tag or end marker. The **bench** knows the paths and the order of encounters. The **body** has local phase and a permanent inlet. A dark encounter advances local motion. Withholding an encounter leaves the motion untouched.

## Start here

Open `index.html` directly, with JavaScript enabled. The six projected tables are local. Choose *Silence or cancellation* and hide the outside paths. Then compare exit with resumption at contact 59. At the bottom, A’s contacts 85 and 88 depend on light that returned from B.

From the workspace root, use a recent stable Rust with `f64::next_up` and `next_down`. The only crate dependency is the existing local [Wake](../../research/aether-wake). Both forbid unsafe code. No package download, service, GPU or network is required.

```sh
cargo build --release --locked --offline -j 1 -p aether-vigil --bin vigil --example watch
s="${CARGO_TARGET_DIR:-target}/release/vigil"
m="${CARGO_TARGET_DIR:-target}/release/examples/watch"
"$s" listen 16
"$s" flow pause
"$s" return replacement 4
"$s" return eclipse 25
```

The short `listen` command launches at contact 1. In `orders.csv` and `motion.csv` the first launch is at 23. The 22 dark encounters leave the resting state unchanged. `flow` accepts even, slow, fast, bursts, pause, irregular or rush. `return` accepts the cases below, with spacings 1–96. It prints both public readings and private bench measurements.

## Make the next encounter

`vigil duet` gives two equal instruments a permanent path to each other. There is no trial length. One line moves one body. An input line has the site `a` or `b` followed by a dot for darkness, H or V with an optional signed amplitude, or four finite components in the order H-real, H-imaginary, V-real, V-imaginary. Coordinates are normalized at the inner inlet. The bench supplies four times this amplitude to the outside splitter. The actuator sees only its mixed field.

```sh
"$s" duet
```

Type one contact per line, or drive the *trigger* history from the room. A line arrives as soon as a contact has happened. EOF returns no further light.

```sh
{
    printf '%s\n' 'b H 8' 'a V 2' 'a H 2'
    i=1
    while [ "$i" -lt 40 ]; do
        printf '%s\n' 'b .' 'a .' 'a .'
        i=$((i + 1))
    done
} | "$s" duet
```

Watch B at its fourteenth contact. Replace the first line of input with `b .` to remove its old motion. Keep the same encounters. Here `arrival` measures the beam from the other body, `mouth` the mixed inlet, `load` the absorbing detector, `effect` its threshold action, `plus` and `minus` the routed powers and `held` the total energy still in the two bodies and guides. A run of empty lines does nothing. There is no implicit action at end of input.

## Compare two processes

Each native trial launches exactly two children of the current binary with empty environments and private pipes. One receives A’s mixed inlet, the other receives the local field at B. The host writes 32 bytes per contact. It routes the signed **child** responses and verifies every field against the inline kernel. On a stop intervention the host kills and reaps only its own B child, verifying signal 9 on Unix. Neither the exit nor B's pipe closure reaches A. Waiting for input models a pause. This is a controlled experiment in contact order, with no wall-clock latency inference.

Use a new directory. These examples run just the indicated pairs. The last comparison should report a difference on line 59.

```sh
out=$(mktemp -d)
"$s" transcript dead 4 > "$out/home"
"$s" transcript replacement 4 > "$out/later"
cmp "$out/home" "$out/later"
"$s" transcript absent 25 > "$out/empty"
"$s" transcript eclipse 25 > "$out/cancelled"
cmp "$out/empty" "$out/cancelled"
"$s" transcript relic 4 > "$out/exited"
"$s" transcript held 4 > "$out/waiting"
cmp "$out/exited" "$out/waiting"
"$s" transcript resume 4 > "$out/awake"
cmp "$out/exited" "$out/awake"
```

Each of 192 rows starts with the actuator’s one-byte decision printed as 0 or 1, followed by 28 groups of hex. A group is four IEEE binary64 components in little-endian byte order, including signs of zero. The groups are mouth, sent, routed, load, reference, sum, received, reflection, tap, report, waste, two unused beams, near, far, then thirteen guide cells. **172,032** counts the optical bytes alone, before hex conversion. There are 192 more decisions. No laboratory truth is included.

An optional last argument gives the schedule. Try `stagger` or `irregular` on both sides. With stagger the independent drive reaches B five B contacts later than on the even schedule. The first staggered pair still matches. Under irregular progress it shares 18 contacts.

| Case | Intervention behind the aperture |
| --- | --- |
| dead, paused, idle | Kill B after two dark contacts, leave it waiting at two, or keep stepping an unilluminated body. |
| replacement, absent | Absorb A’s return. Supply the independent twin’s output or stop B. |
| overlap, eclipse, other | Keep the return. Superpose the twin, reverse its field sign or exchange its input axes. |
| relic, held, resume | After lag + 8 B contacts, kill B, withhold all further encounters, or resume after 37 withheld A intervals. With gap 4 three B reports have already left on the even schedule. |
| short, long, turned | In a dead-peer run change the home path by −1 or +1 cell, or apply a quarter turn. Keep the local reference intact. |
| mirror, strong_mirror | Feed the routed arm from A to B. Return B’s reflected field. The stronger drive triples both incident amplitudes. |

A contact after a peer exits can contain light already in flight. The flags for light from B describe **coincidence**, including a reflection where specified. A true causal response requires an intervention on the path. Use the Duet controls for that comparison.

## Reproduce the evidence

The [measurement source at d046f031f850](https://github.com/mila411/aether-architecture/tree/d046f031f8502413d7dfa93a421d6c1f048e93fb/research/aether-vigil) ran with rustc 1.89.0 on `aarch64-apple-darwin` in the release profile. Use the current checkout for the room and tools. Keep `s` and `m` from the build above. Each table can be regenerated independently. The native table launches 64 pairs sequentially, terminating 24 B processes during the exercise.

```sh
set -eu
out=$(mktemp -d)
printf '%s\n' "$out"
for name in wake orders motion beats mechanics phase_scan cost prefixes words background jitter strings cover edges
do
    "$m" "$name" > "$out/$name.csv"
done
for name in spring orbit returns paths aperture pairs duet dialogue
do
    "$m" "$name" > "$out/$name.csv"
done
"$s" processes > "$out/processes.csv"
"$s" local > "$out/inline.csv"
cmp "$out/processes.csv" "$out/inline.csv"
rustc --edition 2021 -D warnings -O tools/check_vigil.rs -o "$out/check"
"$out/check" "$out"
rustc --edition 2021 -D warnings -O tools/vigil_bounds.rs -o "$out/bounds"
"$out/bounds"
rustc --edition 2021 -D warnings tools/vigil_room.rs -o "$out/room"
"$out/room" --check
cargo test --locked --offline -j 1 -p aether-vigil -- --test-threads=1
```

[The checker](../../tools/check_vigil.rs) compares all 23 headers, row order and 60,084 rows. Labels, counts, outcomes and settings are exact. Scientific readings use 5 × 10⁻⁹ relative plus 10⁻¹⁴ absolute tolerance. Numerical residuals other than the deliberate path mismatch use 10⁻¹⁰ absolute tolerance and must be below 10⁻⁹. A second pass reconstructs the signed motion using trigonometric functions, checks optical budgets and compares controls. The native transcripts compare exactly inside a run. Aggregate tolerances never decide that two witnesses agree.

[The enclosure](../../tools/vigil_bounds.rs) reads no tables. It expects correctly rounded binary64 arithmetic for addition, subtraction, multiplication, division and square root, with gradual underflow. It tests the specified **real** recurrence by outward rounding, beginning from rest, with equal-phase unit fronts and 35–38 contacts between arrival indices. It should report 9,362 tests and 37,448 transitions including startup. Read [the argument](../notes/ETHER_VIGIL.md#an-interval-we-could-check) for what is enclosed.

[The projector](../../tools/vigil_room.rs) checks the six embedded table extracts against the repository CSVs. To review a fresh projection, omit `--check` and redirect stdout to a new HTML file. The room has no network dependency for replay.

## Reading the tables

Energy is squared field norm in model units. Arm names `hv` and `vh` in a verdict mean positive-only and negative-only. They name the candidate interpretation of a report, even when the interpretation is wrong. `first` and `last` are one-based contacts, with zero for a missing event. Episodes are maximal contiguous lit runs of one sign. The working body never receives these indices. The horizon censors the audit.

| Table | Rows | Reading |
| --- | ---: | --- |
| [Wake control](wake.csv) | 384 | Copied terminal motion against a permanently live inlet. Old-only fields are marked `na` when there is no old two-front test. |
| [Orders](orders.csv) | 3,395 | Five laws, 97 spacings including simultaneous input and seven front controls. Energy includes reflection and discarded light. |
| [Motion](motion.csv) | 9,568 | Raw near and far quadratures, circular powers and the first 184 contacts of selected histories. |
| [Beats](beats.csv) | 485 | Linear impulse recurrence at five relative phases. The discrepancy is a maximum over 320 contacts. |
| [Mechanics](mechanics.csv) | 264 | Basal turn parameter as a percentage and floor multiplier as a power of two. Each row includes all 96 positive gaps. |
| [Phase](phase_scan.csv) | 6,144 | Joint and second-only rotations in sixteenths of a turn. |
| [Cost](cost.csv) | 1,440 | Second dose, admitted fraction, earlier motion and later light. `after2` excludes the second encounter itself. |
| [Continuation](prefixes.csv) | 1,344 | A stop and an unannounced third front. Compare every preceding signed component. `different_after` counts different report fields. |
| [Words](words.csv) | 2,048 | All eight-letter words under eight spacings. Zero selects the irregular sequence 3,19,7,55,1,11,8. The auditor partitions the reports. |
| [Moving background](background.csv) | 1,456 | Include the earlier preparation and the whole continuous bias. Before, between and after refer to the two added fronts. |
| [Jitter](jitter.csv) | 216 | One deterministic 1,024-letter stream per setting. `phase_band` bounds the signed half-angle tangent. Zero first bad letter means none. |
| [Strings](strings.csv) | 6,144 | The same short words scored without input brackets. Exact sign reversal and common real-axis rotation are separate controls. |
| [Cover](cover.csv) | 12 | Exploratory numerical balls. A failed cover alone is inconclusive. `first_bad` gives a direct failing centre when available. |
| [Boundary histories](edges.csv) | 1,600 | Five cases, including the failure inside 34–38. Margin is absolute pressure minus yield. |
| [Spring](spring.csv) | 4,704 | Circulation after the second excitation, light, arm loads and overflow. Right and left are the quarter-power routed arms. |
| [Orbit](orbit.csv) | 3,584 | The first 256 receiver contacts for both directions and seven interleavings, with local indices on both sides. |
| [Home paths](returns.csv) | 1,344 | Sixteen interventions, seven schedules and twelve spacings. `field_error` measures deviation from the matched null. |
| [Path perturbations](paths.csv) | 308 | Vary delay, phase and absorption at seven doses, with and without a peer. |
| [Aperture](aperture.csv) | 3,456 | Every local sample for sixteen gap-4 trials and both worlds of the gap-25 cancellation. `spare` is outside the eye. |
| [Two worlds](pairs.csv) | 336 | Two kinds of substitution under three schedules. Exclude zero foreign energy when counting successful substitutions. |
| [Duet](duet.csv) | 1,568 | Two coupled bodies with independent interventions on both paths and B’s initial disturbance. `first_echo` is the first difference in A’s routed field. |
| [Dialogue](dialogue.csv) | 10,220 | Four selected trials and four variants, in host order. Only `n` counts the indicated body’s own contacts. |
| [Processes](processes.csv) | 64 | Real children. Optical equality and action equality use the corresponding dead case. Eclipse also compares against absent. The prefix compares held or resumed with relic. |

The 320-contact pair trials, 384-contact spring runs, 192-contact aperture trials and 288 B contacts in Duet have different horizons. No observer is promised a final encounter. The spring and aperture schedules are listed in [circulation.rs](../../research/aether-vigil/src/circulation.rs). The [return bench](../../research/aether-vigil/src/returning.rs) advances the source first. Duet tests both orders. All steps are local and deterministic.
