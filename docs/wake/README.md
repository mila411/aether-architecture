# Wake · A past paid for in motion

[Open the observatory](index.html) · [Read the experiment](../notes/ETHER_WAKE.md) · [Motion law](../../research/aether-wake/src/lib.rs) · [Starting assumptions](PROTOCOL.md)

Give a line twelve units of light. It can keep only two moving components at each point. After the last arrival, will it shine again? Can the order in which two lights arrived survive the loss of every other record? Offer the line a job before it answers.

## First visit

Open `index.html` in a browser. The entire instrument runs offline. It projects measurements already made in Rust. To use the terminal, start at the workspace root. The new crate uses only the Rust standard library.

```sh
cargo build --release --locked --offline -j 1 -p aether-wake --bin wake --example observe
s="${CARGO_TARGET_DIR:-target}/release/wake"
m="${CARGO_TARGET_DIR:-target}/release/examples/observe"
"$s" motion
"$s" opposite 000001011111 000001101111
"$s" inherit 0
"$s" inherit 37
"$s" order 16
```

* `motion` starts with six signs opposing six. It then replays a second preparation where one local turn can release almost all of the remaining motion.
* `opposite` accepts twelve binary digits with six ones. Read the first paid common light and the first flash on a second ring before consulting the symmetry labels. Site zero is the rightmost digit.
* `inherit` takes a history from 0 to 47. Old replies in the mixed suffix and affordable new effects on a different fresh suffix are counted separately. The two twin plates were chosen on history zero. Try history 25 as well.
* `order` takes a gap from 1 to 48. First compare **separate copies**. Then use the same motion for both the optical test and job offers. The first flash must arrive within 16 contacts to count as evidence for the early uneven front. A later flash is still reported.

## Reproduce the evidence

The [measurement source at e9e984f9b0d9](https://github.com/mila411/aether-architecture/tree/e9e984f9b0d92200c06159798f5dd746c3919822/research/aether-wake) was built with rustc 1.89.0, `aarch64-apple-darwin`, in the release profile. Use the current checkout for the checker, room and notes. Keep the shell variables above. Each table is independent. Save new runs outside the repository, one at a time.

```sh
set -eu
out=$(mktemp -d)
printf '%s\n' "$out"
for name in paths field onset addition balanced modes rest wakes
do
    "$m" "$name" > "$out/$name.csv"
done
for name in words12 lengths optics larger horizon cascade guide
do
    "$m" "$name" > "$out/$name.csv"
done
for name in inherit exposure ordering withdrawals prices suffix
do
    "$m" "$name" > "$out/$name.csv"
done
for name in plates twins jitter residue norms joint
do
    "$m" "$name" > "$out/$name.csv"
done
```

The last table uses real child processes. Each trial kills and reaps **only its own sender**, then feeds a fixed schedule of signed fields to a new reader through a private pipe. The parent checks every receipt and both suffixes against an in-memory run. There are no network listeners, external stores or host deadlines in the decision. The replay models contact time and flight. The processes do not have to run concurrently.

```sh
"$s" processes > "$out/processes.csv"
"$s" local > "$out/local.csv"
cmp "$out/processes.csv" "$out/local.csv"

rustc --edition 2021 -D warnings tools/check_wake.rs -o "$out/check"
"$out/check" "$out"
rustc --edition 2021 -D warnings --test tools/check_wake.rs -o "$out/test"
"$out/test" --test-threads=1
rustc --edition 2021 -D warnings tools/wake_room.rs -o "$out/room"
"$out/room" --check
cargo test --locked --offline -j 1 -p aether-wake -- --test-threads=1
```

The [independent checker](../../tools/check_wake.rs) compares **28 tables and 64,137 data rows**. Labels, masks, settings and discrete outcomes are exact. For continuous readings in exponent notation it accepts an absolute difference up to 5 × 10⁻⁹ times the larger magnitude plus 10⁻²⁸. Energy residuals must be nonnegative and below 10⁻⁹, with a difference of at most 10⁻¹⁰. These are reproduction criteria. They do not imply accuracy to these tolerances in a perturbed trajectory.

The checker also uses trigonometric rotations to reconstruct single steps from rounded fields, checks both energy bounds, enumerates transformations, reassembles sign pairs, selects the correlation matches independently and compares grants, time windows and interrupted histories. A passing comparison against the archive alone cannot establish these relations. No experiment code is linked. A change of arithmetic, compiler or target can amplify roundoff over many contacts. Retain the first disagreement and name the target before interpreting a difference.

The [room generator](../../tools/wake_room.rs) reads these checked-in tables and the page surrounding the embedded data. Without `--check` it writes refreshed HTML to standard output. Use a separate destination. The page projects ten tables. It has no oscillator update or substitute results.

## Reading the archive

A contact comprises a local turn and two pair passes. Energy is squared length in model units. Indices of sites, histories and displayed masks start at zero. Contact zero denotes the supplied state. Offers, entry positions and flashes start at one. Zero for a missing event or ordinal means none was observed within the specified window. A zero-sized leak has a different meaning from an unobserved crossing. Preserve leading zeros, the case of labels, and missing cells. The `error` column records the largest absolute residual among the balances checked for that row. Histories, variants, forks and alternative readouts on equivalent inputs are paired trials.

### No work coordinate

| Evidence | Rows | Meaning |
| --- | ---: | --- |
| [paths](paths.csv) | 1,974 | Fourteen preparations or controls through contact 128, then every 32 through 512. Common plus contrast equals remaining motion. Add exported light to recover twelve. |
| [field](field.csv) | 10,152 | Signed site, bond and direct output vectors for six preparations at the same times. Bond i starts at site i. |
| [onset](onset.csv) | 98 | First single-contact export of at least 1% of the original dose. Offset is alternating amplitude before normalization. “Unrotated” still damps differences. |
| [addition](addition.csv) | 1,344 | Signed output tests for a sum, a difference and the two components. `difference` is the squared norm of the superposition residual. |
| [modes](modes.csv) | 588 | Local tangent prediction against two nearby motions. Gains are ratios of norms. The radius describes only the alternating perturbation. |
| [rest](rest.csv) | 224 | Quiet fork at 512, varying period, size, leak and turns. Angles are 2 atan(parameter). `first` uses bond light at 0.1% of motion at the fork. `light*` sums all exports. |
| [wakes](wakes.csv) | 1,288 | Eight trajectories from immediately after the fork through 160 more contacts. |
| [balanced](balanced.csv) | 1,848 | All balanced sign masks in both pass orders. Earliest common maximum above a numerical floor in 64 contacts, else fork at zero. `after` and alternatives sum 512 further contacts. |
| [residue](residue.csv) | 20,160 | Eight sites, two of each A = +x, B = −x, C = +y, D = −y. Site zero last. The 16-contact fork is fixed. `margin` is 128-contact bond light minus contrast at that fork. |
### Optical instrument

| Evidence | Rows | Meaning |
| --- | ---: | --- |
| [words12](words12.csv) | 924 | One optical verdict per balanced word. `first`, `reverse`, `linear` and `delayed` are first crossings under four instruments. `total` counts only the observed ray. |
| [lengths](lengths.csv) · [larger](larger.csv) | 14 + 4 | All balanced masks on even sizes 4 to 20. Order 1 starts on odd bonds. The faintest open peak is empty when there is no open word. |
| [optics](optics.csv) | 54 | One-factor variations of intensity, share, horizon, input error, lead delay, twist and link. `max_protected` and `min_other` are fractions of input energy. The first counterexample and weakest masks are decimal. |
| [horizon](horizon.csv) | 216 | Six lengths and two orders, with and without an exact sign symmetry. `peak` is the largest common optical fraction up to the displayed time. `disjoint` is the sufficient test 4t < base. |
| [cascade](cascade.csv) | 4,625 | Dark input plus 924 sources, five receiving geometries or laws. The all-zero code denotes an absent source here. `initial` excludes the receiver’s preparation losses. |
| [guide](guide.csv) | 4,000 | Signed incident light and energy after every contact on selected receiving lines. Incident power can be smaller than reflected power. |
| [jitter](jitter.csv) | 72 | Receiver turn on one point, every second point or all points. Counts reaching the gate by 40 and by 160, including the case with exactly zero incident light. |

### Transmission, effects and recovery

`b011025` is an ordered application ledger of (key, result) pairs (0, 1), (1, 0), (2, 5). A bare `b` is empty. In the process table `s4v2` means key 3 previously received result 2 at slot 4. Decimal phase masks in the process and price tables use the rightmost bit for site zero. `readings` and `symbols` count digitized signs. `eye`, `attempts` and `withdrawn` include power lost even when a gate fails. `coherent` is the part of the withdrawal in the common port. It is already included in the debit.

| Evidence | Rows | Meaning |
| --- | ---: | --- |
| [inherit](inherit.csv) | 672 | 48 ledgers × 14 treatments. `new` counts grants on 128 fresh offers. `slot4` is the position of the first offer on that suffix. `replies`, `duplicates`, `wrong` and `missing` concern a separate mixed suffix. `tx_future` measures the old worker on a copy. |
| [exposure](exposure.csv) | 2,352 | History zero, 40 receipt contacts then 128 fresh offers. `bonds` and `reflected` are per contact, detector, eye, delivery and effect expenditures cumulative. |
| [withdrawals](withdrawals.csv) | 384 | Eight interventions on notched input, with application memory removed before counting future permissions. `extra` is the laboratory withdrawal at the fork. |
| [prices](prices.csv) | 816 | Couplings, tap fractions, gates, job prices, cadence and geometry. `no_fee` sets both the reader fraction and price to zero. The detector and the field still load the recipient. |
| [suffix](suffix.csv) | 2,048 | Every future offer for histories 25 and 37 under all eight interventions. `fee` is the measured common output. |
| [plates](plates.csv) | 2,048 | All binary phase plates keeping pixel zero unchanged for history zero. `a1` through `a6` are signed cyclic sums over the whole plate. |
| [twins](twins.csv) | 960 | Two selected pairs, two plates each, five controls and 48 histories. `parity` also matches the sums independently on both sublattices. |
| [processes](processes.csv) | 168 | The sender is interrupted after a specified number of launches. `next` is the first fresh offer’s position. `wrong` counts a mismatch in ordinal or result. `reused` counts new effects occupying old positions. `equal_to_sealed` compares the entire optical input and reader transcript in the two unreported-effect cases. |

In the history treatments `dark` and `empty` both block the beam, respectively without and with reading. `no_write` leaves the sender uncharged for transmission. `blind` and `blind_notch` keep optical contact without the reader debit. `striped` reverses alternate signs. `severed` decouples the motion from the beam after diversion to the detector. `small` sets coupling to 2⁻³⁰. `linear` freezes the receiver rotation after preparation. `late` slips by one contact. A broken pair, reordered entries and changing the last value bit are different interventions. Only the process experiment includes the last one.

### Motion after the last receipt

| Evidence | Rows | Meaning |
| --- | ---: | --- |
| [ordering](ordering.csv) | 1,728 | Nine setups × 48 gaps × four sequences. `prior_first` is counted from the first launch including that contact. `first` starts **after** the second arrival. `weak` and `strong` use one tenth and ten times the gate. The grants use a separate copy. |
| [norms](norms.csv) | 480 | Two orders and five redistributions at every gap. `angles` sets identical intensities on all sites and retains directions. `sizes` retains magnitudes after matching energy. |
| [joint](joint.csv) | 4,896 | Six order and preparation combinations × 48 gaps × 17 waits. One trajectory for service and optical evidence. `through128` stops at contact 128, `grants` after 128 offers. The 16-contact optical window never moves. |

## Laboratory log

[Original protocol](PROTOCOL.md) · [Release and tangent test](RELEASE.md) · [Sign reversal](OPPOSITE.md) · [Finite propagation](REACH.md) · [Inheritance](INHERITANCE.md) · [Pricing controls](FUTURES.md) · [Wavefront selection](FRINGES.md) · [Opening the ports](RESIDUE.md) · [Concurrent observation](JOINT.md)

These are records of successive questions. The [research note](../notes/ETHER_WAKE.md) distinguishes the initial arrangements from choices made after looking. The [previous experiment](../kindling/README.md) retains its work coordinate and original data.
