# A receipt delivered to a stranger

[Operating program](../../research/aether-landfall/src/main.rs) · [Fresh-process harness](../../research/aether-landfall/examples/witness.rs) · [Local observations](processes.csv) · [Interactive comparison](index.html#return)

## One line of light

Build `landfall` from the [repository root](../../README.md). Each command uses the same medium. The first printout below contains four outgoing amplitudes and then one positive stroke. The second contains a different set of velocities and the same stroke.

```sh
cargo build --release --offline --locked -j 1 -p aether-landfall --bin landfall
bin=target/release/landfall
printf '%s\n' '-1.5 1 1 1' | "$bin" meet
printf '%s\n' '0 1 1 1' | "$bin" meet
printf '%s\n' '+' | "$bin" serve
```

The first caller turns. The second has no question and never finishes a turn. Both can trigger `settle`. The deliberately fragile service gets one sign per invocation. A negative sign produces `decline`. Silence invokes nobody. No identity, time, request ID, counter, label or expected answer crosses that boundary. Each fresh program has ordinary operating-system resources. We measure the optical contract of the code, with no claim about hiding the existence or timing of a process.

## Replay an unappointed return

```sh
for past in born apart
do
    ("$bin" spray "$past" && echo -1.5) | "$bin" drift 327661 4
done
```

Both lines read `+`. The first preparation has a complete old turn. In the second, seven independent inputs have never shared that event. Each releases the 28 values described in [the physical comparison](GAS.md#the-motion-that-never-turned). The flash joins them. The opportunity law in `drift` discards empty channels.

Seed 327661 was selected after the probability calculation. Of 327,662 consecutive seeds beginning at zero, 28,687 passed the first contact of the prescribed prefix, 756 passed two, one passed three and that one passed four. We stopped there. These [search counts](selection.csv) are subject to this stopping rule. [The path weights](chances.csv) were computed separately. For this particular draw, 29 moving fronts become 26, 23 and 20. Then the old quartet reappears. The number remains 20 after the turn.

Continue to 32 encounters and the same field has now paid three positive and two negative strokes. Only encounter 4 completed a turn. The adjacent seeds 327660 and 327662 each paid twice positively and three times negatively without a turn in that window. [Trajectories](trace.csv)

## Ask for more evidence

```sh
printf '%s\n' '0 1 1 1' | "$bin" report 0.015625
printf '%s\n' '-1.5 1 1 1' | "$bin" report 0.015625
```

The `report` port releases a sign only when the second load takes energy at a whole turn. It still prints all outgoing light on the first line. All first loads still cost their price. To change the observer it is essential to give the **earlier** turns the same second load. The harness does this at both ends.

For [each prepared history and each of three prices](processes.csv), the parent receives one optical preparation from a child. The parent has the active multiset and the opportunity draws. It removes four actual fronts, writes only those numbers to a new process and admits exactly the optical output of that child. It starts a separate `serve` process on each sign delivered to the selected client. The child sees whether it is attached to the first or second load. The parent compares the result with a separate inline run. Compare the `born` and `apart` rows after removing only the laboratory's first column.

| Readout | Four inputs at encounter 4 | Work there | Settlement |
| --- | --- | ---: | --- |
| First crest, no completion draw | −1.5 and three 1s | 1.0625 | Yes |
| Completion at 1/64 | −1.5 and three 0.998045 | 1.078125 | Yes |
| Completion at 18/64 | −0.991051, 0.125, 0.964203, 0.991051 | 1.0625 | No |

These are 30 rows, including one-contact controls. The unfiltered inline and separate-process files match byte for byte. The two pasts are identical to the reader under each of these interventions.

## The first failure depends on what was fixed

Vary the second price in units of 1/64. Keep every load attached. The [scan of 65 settings](prices.csv) distinguishes four events.

| First price on this grid | What changed |
| ---: | --- |
| 1/64 | Exact recurrence is gone. Both arrangements still have a complete turn. |
| 14/64 | With seed 327661, the **third** active quartet first departs from the rescaled convergence. The fourth encounter loses its turn. |
| 18/64 | Even holding the convergence fixed, the body falls short on its first return. The first stroke survives. |
| 29/64 | The separate [optical collector](INHERIT.md) first fails to respond at the first opposed opportunity. |

On the fixed path the returning question stays at −1.5. The three other inputs scale to `a = √(4−F)/2`. The speed on the question port is `(3a+1.5)/2`. This supplies a direct check on the transition between 17/64 and 18/64. The first difference at 14/64 in free mixing depends on the selected seed and the sampler's coupling. It is no universal critical price. At 18/64 on the fixed path, a missed first return is followed by a completed second return. [All 32 renewals per price](report.csv)

A better receipt can distinguish the lost request from the completed rotation in this trial. It cannot distinguish the two histories that made the entire field equal. Even the extra payment that enabled this comparison has become a cause of what there is to compare next.
