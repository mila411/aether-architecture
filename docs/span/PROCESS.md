# Who can know at the deadline?

[Span](README.md) · [Measurements](READING.md) · [Two peers](index.html#twins) · [Three moving structures](index.html#pair)

A local input is a single line. It contains a reconstructed trace and a fresh mark, separated by `~`. A mark is three canonical decimal unsigned 16-bit integers separated by `|`, or `_` for no mark. No time, address, distance, event number, branch name, axial command or laboratory label is sent. The [wire parser](../../research/aether-span/src/wire.rs) rejects noncanonical bins, extra fields and lines of 1,024 bytes or more. All channels here are local. Neither process timing nor OS metadata is part of the observer's evidence.

## The missing end

Build the binary as in the [guide](README.md#two-worlds). Run these in the same shell from the repository root.

```sh
s=target/release/span
out="$(mktemp -d)"
"$s" alone 0 > "$out/first"
"$s" alone 1 > "$out/second"
cmp "$out/first" "$out/second"
tail -n 1 "$out/second" | "$s" diameter
```

The last command starts a process with just `4562|516|2756~1505|649|931`. It prints `7.271853 1.194963 +-`. In one world the simultaneous diameter is 7.25 M. In the other, the partner has no island. The line available to the first reader is identical at each of six births.

[Reverse the partner's rates](alone.csv) during a blank of the shared experiment. All its local kinetic energies are unchanged. This is an imposed impulse. At step 957 there is no further write until the first end returns at 966. The two sensing motions have independent springs on the fixed chain. They interact only through writing. In the reversed case the ordinary second gate at 966 does not fire. Its absence cannot change the first reading taken before writing. A different reader limited to the same transcript cannot certify the presence of a fresh partner at that visit in both histories.

| Preparation | Turn | First reader | Other gate after turn | What the first reader can tell |
| --- | ---: | ---: | ---: | --- |
| 71 | 957 | 966 | 1,032 | No change in packet even on its next visit, 1,150 |
| 71 | 949 | 966 | 1,016 | Same outcome |
| 3 | 500 | 549 | 537 | Partner already visible at 549. The packet first differs from the control at 722 |
| 3 | 510 | 549 | 557 | Partner absent at 549. The packet first differs from the control at 722 |

The [initial horizon](alone.csv) ended at 1,024. The [extension](later.csv) keeps all visits through 1,280 and adds turns 949 and 510. At each of four resolutions the first packet survives these turns. At the next arrival, run 3 differs from the unturned control only in its trace. Its two turned packets need not distinguish an early partner from a late one. At doubled contact density, turn 957 falls on a sample inside the ridges but the following full step is uncertified. Earlier turn 949 retains the certificate. The archived `clear` field keeps the failure.

### Separate the writers

In the unturned shared trial, copy the recording modes just after two distinct writers act. Keep both reader velocities as paid. For one or both sites restore the recording velocity to its value just before the write. Propagate the altered modes until the next gate. This is an external removal of the signed energy listed in [parts.csv](parts.csv). All other previous waves remain. The code verifies the difference against the associated debit. The independent checker adds the eight local components with the older background counted only once.

| Fifth writes retained in 71 | Trace at sixth gate | Report |
| --- | --- | --- |
| Both | `4562\|516\|2756` | Greater distance, shorter span |
| Near only | `4562\|516\|2756` | Greater distance, shorter span |
| Across only | Missing | Unresolved |
| Neither | `8488\|693\|4260` | Greater distance, shorter span |

The actual fifth mark was `4563|516|2756`. The raw components differ even when the bins agree. The previous opposite gate lies 6.5 M from this reader, with only 5.8125 units of elapsed time. The same-side gate lies 0.75 M away. A correct answer can survive the removal of both immediately preceding writes.

## A different pair of histories

[Two peers](../../research/aether-span/src/exchange.rs) test a separate ambiguity. Here the target of each is the distance from its own point to the **ruler centre** and the width of that ruler. Use the opposite biases of run 71. Each eye has its own four recording fields. At ρ = 0 both copies of the ruler follow the same autonomous law. The host checks the copies and uses the same intervention on each.

After step 957 change rates on the 37 sites at offsets −18 through 18. Each gets magnitude √(p² + A²). In an inner window choose the sign of the central twist. Outside it choose the opposite sign. The [search](cone.csv) tried ten strengths, six offsets and eleven radii. Strength zero still changes signs. The examples below were selected after this search. They use A = 5, with windows centred at zero and eight and radii 13 and eight respectively. At every site the two preparations have equal energy. Each adds 462.5 units, more than the initial drive. Neither change arises spontaneously.

| Target at step 966 | Preparation 0 | Preparation 1 |
| --- | ---: | ---: |
| Prior right D and W | 2.875 and 2.835 | 2.875 and 2.835 |
| Right D and W now | 3.625 and 2.837 | 2.873 and 1.562 |
| Right answer required | += | =− |
| Left answer required | += | +− |
| Replies from the two readers | +− and +− | +− and +− |

The nearest modified site is eleven bonds from either gate and ten from the closest sampled neighbour. There are nine subsequent steps. Each half kick uses nearest-neighbour positions. Starting from a velocity change only, the step-n position depends on initial velocities out to n−1 bonds and the rate out to n. The observed neighbourhood agrees exactly at this step. On [subdividing the post-intervention step](twins.csv) by 2 through 64 the raw neighbourhood difference can reach 3.33 × 10⁻¹⁶. Within each refinement both input packets still agree across the two histories. The right branch-zero balance error falls from 1.358745 to 0.0002345. The sampled width changes. The required signs survive all seven settings. This is a stencil argument at one resolution and a numerical check at the others.

```sh
"$s" fork 0 > "$out/left"
"$s" fork 1 > "$out/right"
cmp "$out/left" "$out/right"
"$s" processes > "$out/pipes"
"$s" inline > "$out/calls"
cmp "$out/pipes" "$out/calls"
```

The `fork` commands print the right reader's six inputs from the two histories. At the sixth it gets `4569|516|2758~1505|649|931`. This differs from the shared record in the first experiment.

## What the transport supplies

The host evolves the fields and replays local arrivals to child processes over standard input and output. It pairs by ordinal arrival. It supplies isolation, endpoint identity, ordering, connection, flushing, reliable transfer and a deadline after one exchange. The children receive the records. They do not run the solver. Embedded channel addresses, liveness detection, authentication and recovery are outside this test.

Each child sees a local line, sends its available lines joined by `/`, then receives the other child's corresponding message. A retained child prefers the actual previous mark when it has one. A new child has only the trace. If the two judgments differ it returns `??`. The host runs two persistent children and fourteen fresh children per history, 32 total. The [28 exchange rows](processes.csv) include both inputs, both messages and both replies. The inline control runs the same protocol without subprocesses.

Within each lifetime policy all data crossing both pipes match between histories for six exchanges. A deterministic rule on this evidence must return the same result in both histories. The correct answers differ. A randomized rule with the same private randomness also cannot guarantee correctness in both. At visit seven both fresh marks differ across histories. Neither peer supplies a decision. No seventh target was scored.

The [direct separation experiment](FIELD.md#both-feet) changes the geometry **between** the two readers. It has a shared recording motion and a separate five-visit evidence comparison. It is not the child-process run.
