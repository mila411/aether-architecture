# When can a reading disappear?

A sensor names a channel and a quantity. The medium decides which readings are still available to each listener. This was the original software interpretation of a common aether. It gave us a way to ask what a late observer can recover. The [subsequent experiments](../ARCHITECTURE.md) change the state that travels between emission and observation.

## One emission

1. Check the concrete channel, source, bounds and time. Advance one hop.
2. Compare the wave with candidates in the local outgoing window. Each candidate has its own monotonic deadline. Arrivals never postpone it.
3. Release into the local medium or sign and seal for the configured NATS medium. At network ingress the recipient opens and checks the envelope, source, constraints and replay history, then runs a separate window.
4. Match subscriptions, update locally unread candidates and recheck visibility on receipt. A `Vibrator` can reject its own source or a wave below its sensitivity.

Clones share the local medium. Separate processes can disagree. A publisher needs a connection and a trust configuration. It never needs a directory of listeners. The pattern `room.*` accepts `room.temperature` and excludes `room` and `room.temperature.raw`. The single token `*` opts into all channels. Interference requires equality of both the concrete channel and the optional interference key, even across overlapping subscription patterns.

## A clock for attenuation and a clock for release

With fixed coefficients and nondecreasing time the [wave](aether-core/src/wave.rs) has amplitude and phase

$$
A(t,h)=A_0\alpha^h\exp[-\max(0,t-t_0)/\tau],\qquad
\phi(h)=(\phi_0+h\pi/4)\bmod 2\pi.
$$

The hop count increases once per emission regardless of listener count. Only the elapsed time since the previous decay enters the next update. Going backwards cannot increase the amplitude. The policy assumes bounded UTC skew across processes. A monotonic process clock governs the holdback window. The default path accepts hops 1–10, age below 300 s and amplitude above 0.01. Turning off the physics option retains validation, age, size, authorization, amplitude and hop limits.

## Three boundaries

**Pending.** A newer wave can suppress an older one when both qualify in the same window and $t_n\ge t_o$, $A_n\ge R A_o$. Both amplitudes are evaluated at a common time. The default ratio $R=2$ compares amplitudes. An earlier weak wave arriving out of order also loses to a pending strong successor. An older strong reading alone cannot prevent the arrival of a weaker new value.

For opposing phases the [field](aether-core/src/field.rs) also tests the magnitude of the pairwise vector sum against the floor, bounded below by machine epsilon. A cancellation removes the matching pair. This discrete operation depends on arrival order. The transported optical field in [the sheet](../research/aether-optics/) obeys a different evolution law.

**Queued.** With `capture_unread` enabled, a stronger successor can revoke access to an unopened local record. There is no operation to withdraw a value already read. Dropping a key does not establish whole-process erasure. See the [separate transport and spatial experiment boundaries](README.md#security-boundaries).

**Recovered.** Optional journal append follows publication. A crash between the two can leave a published wave absent from the journal. With snapshots enabled, recovery considers valid records after the latest checkpoint. With interval zero it begins at the start. Direct authorized `WaveStore::read_from` reads history without this visibility filter. Subscriber catch-up, automatic pruning and rollback detection remain outside the contract.

## A small falsifiable prediction

Run `cargo run --locked -p aether-core --example capture_sweep` from `prototype/`. The [experiment](aether-core/examples/capture_sweep.rs) backdates a 0.60 reading, pauses the holdback clock, and checks the delivered values and the suppression count. Both have the same channel, phase and hop count. With $\tau=60$ s, $\alpha=0.95$ and $R=2$, the second amplitude must reach $1.2\exp(-t/60)$.

| Age (s) | Boundary | 0.40 | 0.60 | 0.80 | 1.00 |
| ---: | ---: | --- | --- | --- | --- |
| 0 | 1.200 | both | both | both | both |
| 15 | 0.935 | both | both | both | new |
| 30 | 0.728 | both | both | new | new |
| 60 | 0.441 | both | new | new | new |

This check tests a policy implementation. A comparison of delivered quality and resource use remains [open](ROADMAP.md).

## Failure envelope

A default cross-process route has two 20 ms holdbacks before queue and network effects. The medium serializes its outgoing work. `flush` can report a deferred publication error. It cannot confirm a consumer action. Each directional field bounds pending entries and ciphertext bytes separately. The default limits are 1,000 and 16 MiB. Queues already released are outside that byte budget. Scans of pending and unread candidates depend on occupancy. A full field can return `CapacityExceeded`. A successful emission can still expire or be suppressed.

See [processing](aether-core/src/aether.rs), [input policy](aether-core/src/policy.rs), [envelopes](aether-core/src/envelope.rs), [persistence](aether-core/src/persistence.rs), [integration tests](aether-core/tests/) and [local setup](README.md).
