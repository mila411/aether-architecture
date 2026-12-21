# Accord · Two moving light paths

[Open the six experiments](index.html) · [Read the research note](../notes/ETHER_ACCORD.md) · [Rust and tests](../../research/aether-accord/) · [Previous instrument](../vigil/README.md)

A sample of a report used to come back intact. Now passing light changes
both the sample path and the world outside. A short optical return can
bring the paths together. The same return in the wrong place can keep a
receiver working long after its peer has stopped.

For the quickest comparison, open [Two causes](index.html#eye). Select the
other exit, then the internal path. Return to Difference and add the local
pulse. At contact 205, compare the signed fields. The body has no access
to the first two extra measurements.

## Run the apparatus

Use stable Rust from the workspace root. The only new dependency edge is
to the local Vigil crate, which already uses Wake. No network, services,
clock API or accelerator are needed. All three crates forbid unsafe code.

```sh
cargo build --release --offline --locked -j 1 -p aether-accord --bin accord --example sound
s="${CARGO_TARGET_DIR:-target}/release/accord"
m="${CARGO_TARGET_DIR:-target}/release/examples/sound"
printf '%s\n' '1 0 0 0 1 0 0 0' '1 0 0 0 -1 0 0 0' '0 0 0 0 0 0 0 0' | "$s" ports
printf '%s\n' '1 0 0 0 1 0 0 0' '1 0 0 0 -1 0 0 0' '0 0 0 0 0 0 0 0' | "$s" write
```

Each line pays for one local encounter. Put the signed real and imaginary
parts of H and then V on the first path, followed by the same four entries
for the second path. The CLI accepts finite components up to 64 in
magnitude. It prints the common exit first. The second group of four is
the difference in `ports` and the light escaping the third section in
`write`. A dark line advances the instrument. Waiting for input does
nothing. Closing the input terminates the process with no extra readout.
The continuously coupled device has no training or query command.

`"$s" processes` launches the two local children for each native trial.
It deliberately stops and reaps its own emitter child in exit cases.
`"$s" local` produces the same table inline. The comparison byte goes out
before the child sends any diagnostics. Only a signed optical field enters
each child. The laboratory owns the pipes and supplies the interventions.
See [the receiver](../../research/aether-accord/src/service.rs),
[bench](../../research/aether-accord/src/bench.rs) and
[process boundary](../../research/aether-accord/src/process.rs).

## Reproduce all 25 tables

The archive has **41,747 data rows**. A row can be an encounter, a block,
a fork or a whole trial. Do not interpret the total as independent samples.
This measurement source is [`8225aebbbeee`](https://github.com/mila411/aether-architecture/tree/8225aebbbeeee8d96a2a6e9aefe443c416093749/research/aether-accord).
The recorded run used Rust 1.89.0 targeting `aarch64-apple-darwin`, the
release profile, one build job and 64-bit floating point.

```sh
set -eu
cargo build --offline --locked --release -j 1 -p aether-accord --bin accord --example sound
s="${CARGO_TARGET_DIR:-target}/release/accord"
m="${CARGO_TARGET_DIR:-target}/release/examples/sound"
out="$(mktemp -d)"
for name in trace blocks domain probes aliases shocks \
    reservoir balance readback cadence twins aperture \
    asking marking reversal occupation antipodes failures \
    returns traffic repair boundary orientation transit
do
    "$m" "$name" > "$out/$name.csv"
done
"$s" processes > "$out/processes.csv"
"$s" local > "$out/inline.csv"
cmp "$out/processes.csv" "$out/inline.csv"
rustc --edition 2021 -O -D warnings tools/check_accord.rs -o "$out/check"
"$out/check" "$out"
rustc --edition 2021 -D warnings tools/accord_room.rs -o "$out/room"
"$out/room" --check
cargo test --offline --locked -j 1 -p aether-accord -p aether-vigil --all-targets -- --test-threads=1
```

[The independent check](../../tools/check_accord.rs) compares field text,
headings, row counts and order, including zero signs and missing values.
It then recovers the first run from optical powers and signed cavity
motion, checks energy, reconstructs selected decisions from the raw
outputs and cross-checks the paired and process controls. A second mode
`"$out/check" --relations "$out"` tests internal relations without requiring
the saved readings. It cannot certify exact reproduction. The two modes
share no code with the simulator. The [room builder](../../tools/accord_room.rs)
projects selected columns into one standalone page. Run it without an
argument to emit the complete regenerated HTML on standard output.

Exact reproduction matters here. A tiny change of arithmetic can grow into
a different action sequence. Another math library, CPU target or evaluation
order may change a late branch. Retain both records if that happens.
The relation check also contains symmetry and timing tests that can fail
on a genuinely different branch.

## Reading conventions

- Contacts start at one. `after=0` in a probe table means just after
  preparation. A block holds 64 contacts. A blank event number means no
  such event in the run. A blank fraction has zero denominator.
- H and V are orthogonal. `iH` is a positive quarter turn. Optical
  components and angles are signed. A light column without quadratures
  is usually integrated squared amplitude. `q` is an unwrapped displacement
  in radians. `p` is the momentum after damping. The unit of energy is the
  energy of a single H field.
- In a two-arm measurement `u` and `v` are the separate measured energies.
  `plus` and `minus` are the two exits of the balanced combiner. Their
  totals agree. A side tap is a different portion of the original light.
  The deviation fraction is `minus / (u + v)` with no lag or phase fit.
- `error` bounds the largest step imbalance charged by that row's audit,
  divided by the larger of one and all energy available at that step.
  In a trajectory it can be a running maximum. The archive maximum is
  below 1.3 × 10⁻¹⁵. That budget checks energy. It does not bound the
  error in a future displacement.
- The bench can fork an entire state, vary a source and count contacts.
  It never passes the score to a material update. A copied world has
  its own energy ledger. A probe in one fork does not fund a second fork.

## Path measurements

[First protocol](PROTOCOL.md) · [Remove continuing light](RESERVOIR.md)
· [Core optical circuit](../../research/aether-accord/src/circuit.rs)

| File | What a row measures |
|---|---|
| [trace](trace.csv) | One encounter of the first run, including side launches, arrivals, heat and energy remaining inside the device. |
| [blocks](blocks.csv) | One block under the chosen wiring, in place from the first preparation contact. `moving` uses the fixed three-part test. |
| [domain](domain.csv) | A complete 16-block run. `fraction` pools the last four blocks. `last_four` requires each block to pass separately. `first_block` is the first passing block. |
| [probes](probes.csv) | A single signed pulse on both arms against an unprobed continuation over 192 encounters. Both paths remain coupled. `vs_cold` is half the summed squared distance between the first incremental field and the same test on a cold circuit. |
| [aliases](aliases.csv) | One paid pulse and 2,048 dark encounters. Compare a weak impulse with the last 64 contacts of a 576-contact steady test on separate forks. |
| [shocks](shocks.csv) | One block after a single or permanent change of the first amplitude. `pump` is cumulative replacement energy from the undisturbed replay. |
| [reservoir](reservoir.csv) | A whole pair of springs and paths. `stored` is energy at withdrawal. `late_light` is integrated measured energy over the following 2,048 contacts. `recovered` includes both probe criteria and minimum exposure. |
| [balance](balance.csv) | One block after changing only the wiring at contact 145. The initial moving sections and both flights are identical across these forks. |
| [readback](readback.csv) | Incremental response with the original drive retained or withdrawn. `held` replaces both future taps by the undisturbed taps from a separately funded run. `spent` counts the replacements. |
| [transit](transit.csv) | A 13-cell input guide and an independently chosen second length. After 1,024 contacts with H, challenge both guides with a single V pulse. The two arrival columns count from that launch, including it. Compare the first residual with the shorter transit and the last four blocks of the preceding drive. |
| [cadence](cadence.csv) | A block of junction encounters. Each arm can move zero or more times before a meeting. The two counts are cumulative after preparation. |

`cross` is the quadrature hybrid. `reverse` interchanges its two outputs.
`local` returns the tap on the same arm. `one` absorbs the second hybrid
output. `cut` absorbs both. `equal` gives half the current combined tap
power to each actuator in distinct modes, represented by equal-energy
fields since only the power reaches the side actuator.

`tone` supplies H. `change` uses a deterministic 77-contact repeating
sequence of signed fields. `phase` turns only the second beam by
2 atan(1/8). `loss` multiplies that amplitude by 7/8. `late` delays the
second sequence by one encounter. `crossed` supplies H and V. `dark`
supplies no light. See [the drives](../../research/aether-accord/examples/sound.rs)
and [the independent junction](../../research/aether-accord/src/junction.rs).

## Two causes

[Paired-world protocol](APERTURE.md) · [Passive optics and active return](../../research/aether-accord/examples/sound/blind.rs)
· [Enlarged local boundary](../../research/aether-accord/examples/sound/origin.rs)

| File | What a row measures |
|---|---|
| [twins](twins.csv) | One encounter. The suffixes x,y,z,w are the two H and two V quadratures. Prefixes d,n are differences in D and N. Prefixes s,t are their sums. `peer_sent` is the equivalent peer term at launch, thirteen contacts before reception. |
| [aperture](aperture.csv) | One pair. `unequal` compares numeric fields. `bit_changes` compares four binary64 patterns, including signed zero. `body_changes` covers both motions and the whole output. `equal_power` counts equal sum energies. `other_late` integrates the equivalent peer term from launch 145 through 371. |
| [asking](asking.csv) | The eye can route its own report into the local lamp through a guide. `actions` counts differing action bits. `arm_changes` counts different report arms, including dark. `gap` sums squared field differences. |
| [boundary](boundary.csv) | An older return over a long guide versus newly emitted light over three cells. `offset` changes only the partner's timing. `local_changes` includes both paths, cavities, outgoing feedback, lamp, received light, body and output. |

The principal pair is `paired,both,12,1,0` in `aperture.csv`. Change only
`probe` to 4 for the external intervention. `old_only` withholds later
peer illumination. `smooth` removes the old local exposure in D.
`absent` darkens the partner in N. `replace` terminates the returning arm
in N. `keep` and `invert` add the two peer fields first. `paired` allows
the inverted original return to meet the clean peer field first. The latter
two orderings share a real-arithmetic transfer law.

## What the material writes

[Writer test](LOAD.md) · [Accord](../../research/aether-accord/src/register.rs) · [Interventions](../../research/aether-accord/examples/sound/mark.rs)

| File | What a row measures |
|---|---|
| [marking](marking.csv) | One contact. `passed` is surplus admitted to the third path. `emitted` leaves it. `mark` and `velocity` are its q and damped p. |
| [reversal](reversal.csv) | Original, changed and restored relations for 512 contacts each. `first` and `return` cover the first 32 of each intervention. `dq1` and `dq2` subtract the corresponding continuation. `admitted` and `escaped` cover the last two intervals. |
| [occupation](occupation.csv) | Change the duration of the intervening relation. Compare returning to the old one with continuing the new one. `after` is surplus over the last 128 of the return. |
| [antipodes](antipodes.csv) | Perturb an exact half-turn by the listed fraction of a turn once or continuously. `start_exact` requires identical full sections and flights. `first_tenth` is the first absolute displacement gap above 0.1 radians. |
| [orientation](orientation.csv) | Exchange the two arms and negate both inputs. `changes` counts unequal third-section states. Measure both resting gaps, then the combined exit energy on the first simultaneous or one-sided probe. `dq1` and `dq2` give each gap change after the latter and 256 dark contacts. |

## What the receiver does

[In-loop test](CIRCUIT.md) · [Separate processes](../../research/aether-accord/src/process.rs) · [Moving reference](../../research/aether-accord/src/service.rs)

| File | What a row measures |
|---|---|
| [failures](failures.csv) | A 256-contact trial. `gap` separates two input fronts. `history` is the amplitude of extra side illumination on the outer path at contact 1. `flight` is the home delay. |
| [returns](returns.csv) | One encounter in selected short trials. `direct` is the action the prompt and the actual foreign field alone could pay for at the original attenuation. |
| [traffic](traffic.csv) | A 64-contact block. Only A has prompts. `first_excess` is the first extra action in that block. `unsolicited` counts them. The final four blocks have no prompts. |
| [repair](repair.csv) | A tapped receiver over 1,280 contacts. `before` and `after` evaluate the common drive in the same arithmetic order. `factored` retains a literal split before combination. `changes` compares the two action streams with and without the peer. |
| [processes](processes.csv) | A complete native trial. `bytes` counts A's signed input and diagnostic frames, excluding action bytes. `first_vs_exit` is the first A encounter whose input or local state record differs from a peer stopped after 18 encounters. |

`dead` stops the partner after two encounters. `exit` stops it after
eighteen. `pause` leaves it waiting after the same prefix. `resume`
withholds 37 partner encounters and then continues. `live` lets it run.
A local load acts at energy 1/131072. `unsupported` requires both the
prompt and the arriving peer field to be zero. There can still be light
from A. `missed` counts nonprompt contacts where peer light alone would
have reached the threshold but the actual load did not. Death, optical
silence and absence of a cause are three different statements.
