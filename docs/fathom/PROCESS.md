# Two signs through a pipe

[Research note](../notes/ETHER_FATHOM.md) · [Replay](index.html#worker) · [Worker code](../../research/aether-fathom/src/worker.rs) · [Recorded trials](processes.csv)

## Contract

A parent owns one physical line. It measures a tap at 16 in lanes 0, 1 and 11 in separate trials. A fresh line has clamped ends at ±132, h = 0.1, step 0.025 and a horizon of 112. One excitation is the complete two-deposit preparation of that line. The first two eligible outward entries are enough for the test.

At entry into |q| ≥ π, use the current sampled kinetic energy K = hp²/2. If K ≥ J = 1/256, send exactly one ASCII byte, `+` or `-`, according to the sign of q. A local crossing with insufficient kinetic energy is counted as weak and sends nothing. None occurred before termination in these records. The parent waits for the response before it advances the field.

The child has one bit, initially clear. It grants its first request by writing `!` and setting the bit. It writes `.` thereafter. On a connected grant, the parent extracts J by replacing p with sign(p) √(2(K − J)/h). The extracted work leaves this particular measurement apparatus. No other load on the line receives it. At a row marked `open` the wire is disconnected and no work leaves. The response in this control still records what the worker would have granted.

Each actual load is a new invocation of the same Rust executable with anonymous pipes. No position, time, count, energy, identifier, lane number or gap report is sent to the child. The experimenter keeps them. The parent closes the old pipe and waits for termination before replacing a process. The comparison uses the specified byte stream. A participant measuring host timing, inspecting the medium directly or reading rates would have a richer observation.

## What the experimenter changes

After the first request the laboratory waits for a full step with positive clearance across the whole line. The end of that step is `blank`. Detecting this condition is a global power of the laboratory. An individual worker has no such detector.

| Case | During the blank | Load |
| --- | --- | --- |
| `held` | Leave all motion alone | Keep the first child |
| `replace` | Leave all motion alone | Replace it |
| `open` | No work extracted on either grant | Replace it |
| `dark` | Transfer the entire residual mechanical field to the external sink | Replace it |
| `twice` | Drain the old field and start a new preparation of the opposite face | Replace it |
| `two_held` | Same fresh preparation | Keep the first child |

The opposite drive uses the odd symmetry of the equation and a simultaneous sign change of q and p after the two preparation steps. It starts with a new energy budget. The report adds the time already spent in the previous field to this new source clock. The horizon applies separately to each preparation. A trial stops at the second eligible request or at the horizon.

## A repeat with no surviving worker

On lane 0 the first request is negative at step 3,616. With the load connected, a full empty step ends at 3,701. If the field survives, the second request is positive at 3,810. Drain the entire field and the second opportunity is absent through step 4,480. Removing the process alone cannot reproduce this loss.

| Source history | Second step | Request stream | Persistent replies | Replies after replacement |
| --- | ---: | --- | --- | --- |
| One excitation costing 14 | 3,810 | `-+` | `!.` | `!!` |
| Two excitations costing 28 | 7,317 | `-+` | `!.` | `!!` |

Across both source histories the persistent load spends 0.00390625. The replaced loads together spend 0.0078125. Keeping a receipt suppresses an independent job. Losing the receipt allows a second execution from one excitation. The same conflict occurs with `+-` on the other two tested lanes.

The two histories give a deterministic sign-only worker the same inputs up to the second decision under a fixed replacement schedule. A rule that must pay for that second call only in the two-source history cannot satisfy both requirements. This is a statement about that information boundary. The parent itself can distinguish the worlds. There is no general result about the reliability of distributed protocols.

## Replay

After the [build](README.md#run-a-line), compare a real pipe and an in-process implementation of the same one-bit rule.

```sh
out="$(mktemp -d)"
target/release/fathom processes > "$out/workers"
target/release/fathom inline > "$out/local"
cmp "$out/workers" "$out/local"
cmp docs/fathom/processes.csv "$out/workers"
```

All 18 rows agree byte for byte on the recording platform. The ledger checks remaining energy + paid cost + discarded field − supplied energy. The residual is recorded as `drift`. In `dark` the discarded amount includes all remaining motion. No physical wall or external worker can act again on that field.
