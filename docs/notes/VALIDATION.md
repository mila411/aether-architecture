# Testing boundaries and comparative performance of the Aether transport

Proposed experiments for the [transport roadmap](../../prototype/ROADMAP.md). Labels identify test cases. **Checked** marks a small behavioral check, **predicted** an inference from code or configuration and **proposed** a condition to fix before testing. **No sustained rate, latency or comparative advantage has yet been measured by this protocol.**

## 1. Late arrival <a id="join"></a>

### Defining a join

Record process start, subscription registration and readiness to receive separately. Use distinct publisher and receiver names. Start with one valid wave of sufficient amplitude, no expiry during the run and no competition.

```text
Same process        A accept ── outbound hold ── D local delivery ── R read
Separate processes  A accept ── outbound hold ── P broker decision
                                                 ↓
                    I receiving medium accepts ←─┘
                    └────────── inbound hold ─── D local delivery ── R read
```

`S` marks readiness of the subscription under test. At the public API use successful `try_subscribe`. Test races between internal registration and API return separately. Establish order relative to `P` by publishing after confirmed subscription or opening a new connection after the publisher's `flush` completes. Clock readings on separate connections alone are insufficient. `flush` gives no evidence that a receiver has finished reading.

| ID | Observer and join order | Expected result and basis | Evidence to date |
| --- | --- | --- | --- |
| J0 | Local and NATS, `S < A` | One observation of the valid matching wave per subscription | Examples in [local tests](../../prototype/aether-core/tests/medium.rs) and [real NATS tests](../../prototype/aether-core/tests/nats_mtls.rs) |
| J1 | Local, zero subscribers at emission, `A < S < D` | Subscribe 10 ms into the 20 ms hold. Observe the original ID once after release | **Checked** |
| J2 | Local, earlier subscriber still has the wave unread, `D < S` | No old wave for the newcomer. The earlier subscriber can read it. The new one can read the next wave | **Checked** |
| J3 | A new NATS process becomes ready after `A` and before `P` | One old wave. Control the outbound hold and release after subscription completes | Predicted |
| J4 | Another process opens a NATS connection after `P` | No old wave regardless of unread or pending copies elsewhere | Predicted |
| J5 | Add a local subscriber to an existing NATS medium with `I < S < D` | One old wave if another match existed at `I`. With zero matches `ingest` already discarded it | Predicted from [inbound logic](../../prototype/aether-core/src/aether.rs). Keep the connection open with an unrelated subscription in the unmatched case |
| J6 | Resubscribe after leaving, emit while disconnected or restart a receiver | No automatic backfill of delivered history. One new wave after confirmed resubscription. Identify separately waves already pending at disconnection | Proposed. Record loss of replay memory separately |
| J7 | Just before, simultaneous with and just after joining. Include exact and wildcard overlap, expiry, cancellation and later capture | Defined order follows contract. Ties admit any permitted order. Zero duplicate reads via `Vibrator::receive` and zero new reads after confirmed revocation | Proposed |

J1 and J2 began as checks in a temporary copy. The [permanent tests](../../prototype/aether-core/tests/medium.rs) use default `Aether`, `room.temp` and `room.*` and a paused Tokio clock. Run `cargo test --locked -p aether-core --test medium join_` from `prototype/`. The second check sends a later probe with a new ID to both subscribers. Treat [new subscriptions in Tokio](https://docs.rs/tokio/latest/tokio/sync/broadcast/struct.Sender.html#method.subscribe) and [connected delivery in Core NATS](https://docs.nats.io/learn/core-nats/) as distinct boundaries. `Aether::clone` does not create a new NATS node.

**Decision procedure.** Place synchronization points at entry to and exit from the hold to control ordering. Pausing Tokio leaves UTC age running. Use clocks advancing from a common reference in expiry tests. To verify zero old receptions, receive a distinguishable later probe and check absence of the old ID. A timeout alone cannot pass. Repeat races at least 100 times per order. Record misdelivery, duplicates, unexplained losses, time to first valid observation and change in existing receivers' p99 latency after joining.

### Research experiment J8. A wave that travels after its sender leaves

Experiment 02 in the [light laboratory](LIGHT.md) reproduces two locations joining simultaneously after emission ends, using local field values. An in-process virtual clock also supports a [point-input test](../../research/aether-optics/tests/light.rs) at the times below. Transport history, keys, distributed clocks and process shutdown remain untested for this protocol.

Emit at 0 ms with zero subscribers. An independent medium takes the wave and the sender stops at 10 ms. Set arrival to `t_emit + d/v`, fixing distance and speed first under a virtual clock. Arrange arrival at X at 100 ms and Y at 200 ms. If arrival and join coincide, require completed registration before arrival processing for reception.

| Observer | Join | Live delivery completed at 0 ms | Current valid state synchronized | Wavefront prediction |
| --- | ---: | --- | --- | --- |
| B at X | 50 ms | None | At join | Once at 100 ms |
| C at X | 150 ms | None | At join | None |
| D at Y | 150 ms | None | At join | Once at 200 ms |

Assume the wave and comparison state remain valid beyond 200 ms. Expire the wave at 150 ms in another trial and only B at X sees it under the wavefront model. Expiry before 100 ms gives zero for everyone. For synchronization define a version per object and a reference instant. Test against rollback from concurrent updates, expiry or receipt of the same version twice. Under wavefront propagation withhold any list of registered destinations from the sender. Verify the table with and without previous subscribers and verify release of retained data and temporary keys after expiry. **Different outcomes at different sites with the same join time** distinguish this model from plain history replay.

A distributed version remains open. First decide who retains data, allowable clock error, duplicate handling, key generations, progress during disconnection and caps on pre-arrival count and bytes. Until behavior at those caps is specified, exclude the feature from initial delivery guarantees.

## 2. Limits predicted from defaults

Capacity arithmetic based on [configuration](../../prototype/config/default.toml) and [delivery logic](../../prototype/aether-core/src/aether.rs). This section contains no CPU or scheduling measurements.

| Candidate limit | Prediction | What to verify |
| --- | --- | --- |
| Duplicate record capacity | 65,536 entries per receiving medium. With uniformly arriving fresh unique `(ID, hop)` pairs retained about 300 seconds, an average of about 218.45/s fills the store | Count valid new IDs matching on reception. Later inbound suppression still consumes slots. Local delivery omits this store |
| Interference hold | 1,000 entries per direction, 16 MiB total ciphertext. For uniform waves of mean ciphertext length `B`, capacity is `min(1000, floor(16 MiB / B))` | At 20 ms hold, 50,000/s is a count-only idealization. It excludes backlog, bursts, verification, scans and storage |
| Delivery latency | Default local hold about 20 ms, NATS about 40 ms across both ends | Add network, cryptographic processing, queue and receiver costs. Keep zero-hold benchmarks separate |
| Reception cost | With `N` connected receiving media, one publication to a fixed subject may make up to `N` media decrypt and verify signatures | Measure CPU and traffic even at low logical match rates. Vary this independently of pattern count in one process |
| Memory and disk | 16 MiB caps only held ciphertext. Unread queues, IDs, in-process plaintext and logs have other costs | Separate shared ciphertext, read-time copies, slow subscribers, bulk recovery on restart and disk use |

### Why begin with L1?

Use one sender and one receiver over loopback Core NATS with mTLS, signatures and encryption, no persistence, default hold, 1 KiB, exact match, equal amplitude and phase and fresh keys for interference and fresh IDs per wave. Prepare connections and run for 600 seconds from an empty receiving store. Replace any receiving medium used for warmup.

| Proposed input | Unique IDs in 300 seconds | Predicted first capacity rejection |
| ---: | ---: | --- |
| 200/s | 60,000 | Headroom with uniform arrivals |
| 250/s | 75,000 | After about 262.14 seconds |
| 1,000/s | 300,000 | After about 65.54 seconds. A 60-second test may miss it |

Use the rate of valid unique IDs reaching inbound checks as the denominator. Recompute predictions if generation and arrival rates differ. Record occupancy and expiry counts each second, time of first refusal and recovery after 300 seconds. Then double only `replay_capacity` and check whether refusals at 250/s disappear. Preserve authentication and expiry. Record any other bottleneck that prevents reaching the prediction.

## 3. Load and fault matrix

Start with one publisher, one receiver, 1 KiB and persistence off. Vary one axis at a time and combine only around changes in behavior. Report multiple processes on one host separately from multiple hosts.

| ID | Conditions to vary | What to measure |
| --- | --- | --- |
| L0 | Local, hold 0 / 20 ms, 0 / 1 / 8 subscribers, 64 B / 1 KiB / 64 KiB, low frequency near maximum length | Basic cost of encryption, delivery and scanning. Measure actual ciphertext lengths for JSON and byte payloads |
| L1 | Previous section, then change record capacity alone with signatures and hold unchanged | Capacity failures emerging over time and recovery |
| L2 | 1 / 4 publishers, 1 / 4 / 16 independent receiving processes, 1 / 32 / 256 patterns per process, logical match 100 / 10 / 1% | Amplification on the fixed subject, decryption CPU, overlapping subscriptions and unrelated waves |
| L3 | Same-target concentration 0 / 50 / 95%, strength ratio 1.99 / 2.00 / 2.01, phase difference 0 / π, hold 0 / 5 / 20 / 100 ms | Capture threshold, pair cancellation, simultaneous arrival and disagreement between nodes from arrival order. Use a common evaluation time at boundaries |
| L4 | Limit a subset to 10 reads/s, pause for 1 second, inject 5 times the usual rate for 1 second and repeat joins and departures | Unread invalidations, queue delay, spillover to fast readers, memory after release and recovery time |
| L5 | Logging off / on, `flush` per publication / batch / exit, 30 minutes at 70% of the boundary first, then 2 hours if resources allow | Serialized writes, latency, RSS slope, disk growth and restart time. Tabulate each sync frequency separately |
| F1 | Stop and restart the local broker, reestablish subscriptions | Inputs and losses during disconnection, time to recover, first observation after rejoining and readiness indication |
| F2 | Virtual clock just before, at and just after the 2 second tolerance and 300 second lifetime, with reordered deliveries | Future timestamps, backwards time, late waves and any double attenuation |
| F3 | Simulate failed storage in a temporary directory, stop after publication, append or checkpoint | Published but unrecorded waves, duplicates and recovery position. Inject errors without filling a real disk |
| F4 | Rotate test certificates and signing keys, exchange between versions and restart | Accepted versions, rejection reasons, resumption steps and readability of older records |

Drive an open schedule independent of send completions. Cap concurrent sends and count inputs the generator could not produce. Report latency from both scheduled and actual emission. Exclude generator saturation from capacity estimates.

## 4. Comparing observation quality

| ID | Comparison | Effect to isolate |
| --- | --- | --- |
| C0 | Same Aether path, 0 ms hold and no unread invalidation. Keep attenuation over time and lifetime | Shared cost of encryption, signatures, forwarding and expiry |
| C1 | Same path keeping only the latest unread value per target. Also test sending the last value in a matching outbound window | Gain from simple replacement or windowing alone |
| C2 | Aether capture and cancellation, no unread invalidation | Suppression before publication and during receiver hold. Also test each direction alone |
| C3 | Aether defaults including unread invalidation | Additional value for slow observers relative to C2 |
| C4 | Plain Tokio broadcast and Core NATS with mTLS using the logical channel as the subject | Processing overhead and selective delivery efficiency. Report separately as message protection differs |

Use the same schedule, payloads, key and signature processing, receivers, service rates and resource limits for C0–C3. For C1 order by creation time and sequence number. Report unread replacement and outbound windowing separately. Count pre-emission suppression and post-reception drops separately. Only the first can save wire bytes.

For a further H2 control, have C2 scan just its backlog at read time and apply capture to waves with the same key. Match C3 queue capacity and service interval. Compare stale values processed, CPU time scanning, peak memory and p99 for fast observers. C1 and this extra control still need test implementations.

- **Tracking.** Generate a reference series in advance with steady values, slow change, abrupt steps and brief peaks. Feed 100 Hz to simultaneous 100 Hz and 10 Hz observers. Compare the last observable value at each evaluation time to the reference. Test positive, absent and negative correlations between amplitude and measurement quality.
- **Missing observations.** Evaluate every 10 ms per observer. Count intervals before first reception or after expiry as missing and keep them in the denominator. Report mean absolute error during observed intervals, fraction of steps detected on time and fraction of time missing. Fix step definitions and tolerances at generation.
- **Freshness.** At time `t` subtract the generation time of the freshest information received so far. Report this as [Age of Information](https://arxiv.org/abs/2007.08564). Count rollbacks due to late stale arrivals. Sampling only on arrival hides the cost of silence.
- **Where the result can reverse.** Include fixed amplitude, low load, low subscription match rate and workloads requiring every event. Exclude applications in which cancellation or capture removes a necessary peak.

## 5. Decision criteria and evidence to publish

### Measurement ledger

Link scheduled input, acceptance, start and end of hold, publication, reception, delivery and read with test-only sequence numbers. Count distinct waves at the sender, waves per medium at reception and waves per observer at readout. A wave delivered to several subscriptions changes the denominator.

Reconcile `inflow + opening backlog = onward transfers + exits by reason + closing backlog` at each stage. Separate capture, cancellation, invalidation, expiry, sensitivity threshold, out of scope, duplicate, capacity refusal, lag loss, validation rejection and I/O failure. A cancelled pair counts as 2 waves. Track logging failure after publication separately from delivery failure. The existing counters require G3 to support this ledger. Keep payloads, keys and tokens out of it.

### Finding the sustainable range

1. **Search.** For one configuration, start at 50/s, double the rate until the first failure and bisect around it. Short runs give provisional estimates. Test L1 separately at fixed rates. Declare local CPU, RSS and disk limits before running. If one stops the run, report only the verified range.
2. **Confirmation.** Start with empty reception slots. Run the last passing and first failing rates independently 5 times each for at least 600 seconds, alternating their order. Separate startup from operation after the record window has turned over. Drain pending holds on shutdown and reconcile outstanding work.
3. **Provisional pass line.** For a 1 KiB run under normal conditions without interference, generate ≥99.9% of scheduled inputs. Require 0 capacity refusals, unintended losses, duplicates and ledger discrepancies. Limit scheduled-to-observed p99 to 50 ms locally and 100 ms on loopback NATS. Keep the backlog from growing continuously in the second half, reach 0 after draining and stay within budget. Report the interval between the highest rate passing all 5 trials and the next failing rate. For faults and slow readers report loss and recovery time separately.
4. **Provisional comparative criterion.** Pair C3 with C0 and C1 on identical input. Allow at most 5% deterioration each in p95 information age and mean absolute error, and 1 percentage point each in missing time and missed step detection. Seek at least 20% savings in transferred bytes or downstream CPU time. A baseline of 0 permits no deterioration. Preselect one primary resource measure and report the remaining costs. Support the claim only for the tested configuration if all 5 paired runs agree on the direction and the median meets the criteria. Leave a split decision open.

These numbers are proposed thresholds. Fix them for the use case before measurement and treat changes as new experiments. No published SLO or benchmark follows from this plan.

### Minimum reporting unit

- Record the commit, presence of uncommitted changes, resolved dependencies, Rust, NATS and OS versions, CPU, memory, host count, connection topology, configuration, random seed and reproduction commands.
- Record per-second counts, p50 / p95 / p99, peak queue depth, bytes on hold, ID occupancy, bytes sent and received, process and broker CPU and RSS, and storage use. Report clock uncertainty for cross-host one-way delays. Skip comparisons beyond that precision.
- Keep raw data, aggregation method, passing and failing ranges, failure causes and quality comparisons together for each trial. Latency of readable waves alone and the single fastest run both give incomplete accounts.

| Result slot | Configuration | Highest pass / lowest fail (waves/s) | p99 | Intentional omissions / losses | First constraint |
| --- | --- | --- | --- | --- | --- |
| L0 | Local, defaults | Unmeasured | — | — | Unknown |
| L1 | Loopback NATS, defaults | Unmeasured | — | — | Possible ID capacity |
| L2 | Loopback NATS, multiple receivers | Unmeasured | — | — | Possible fixed-subject forwarding and validation |
