# Shoal · What can a late worker inherit?

[Protocol](PROTOCOL.md) · [Comparison](OPERATION.md)

## Before the process trials

Let three processes own successive pieces of a 321-sample line. Write opposite-face pairs eight contacts apart at offsets −40 and +40, each with radius three. Start the second pair two contacts later in the single-action experiment so that only the first has opened when the original request arrives. Keep simultaneous writes as a comparison. Every site obeys the same law.

The middle 17 samples (offsets −8 through +8) can be physically absent at first. Without a job front the first possible disturbance from either write is at least 29 samples away. No update can move it more than two. Start the middle process at rest immediately before contact 14. Compare with material present throughout. A wide job front is itself a source of motion. Compare the two histories again with an early job. Treat absent material as an absorbing edge. Never deliver light retroactively.

A job is one broad V flash, incident amplitude 1/32 per present site. Each worker can absorb one quantum of transmitted V energy, 1/1024, for one irreversible effect if that much reaches its receiver on that contact. Unspent light leaves. A disconnected receiver exports the entire output. A process never hears an effect count, direction to retry, ownership transfer, job name or global position. The bench supplies drive frames, partition and communication rounds.

Try an early request at contact 1 and one later flash. Change its date across the whole encounter. Compare the old actuator coupled versus disconnected on that first contact. Also stop serving the original region while preserving its material, or remove it altogether. Examine an intact line, divided receivers, and interruptions before and during the encounter. Keep all omissions and duplicate actions. Check equality of the physical records independently of the external account of what was done. An effect leaves no optical acknowledgement in this contract. Any resulting ambiguity belongs to that assumption too.

These are finite deterministic interventions. A worker stop in this experiment is a controlled process exit at a contact boundary. There is no distributed clock protocol and no attempt to simulate scheduler failures.

## What happened to the late worker

[Worker code](../../research/aether-shoal/src/strip.rs) · [Parent and reference sheet](../../research/aether-shoal/src/process.rs) · [212 native trials](processes.csv) · [Replay](index.html#job)

Only the left and right strips exist at launch in the delayed trial. The middle process is created at 14 with 17 pairs of zero amplitudes. In the control, all three processes start together. A worker receives a local array of incident fields, a connection bit for its actuator, and two neighbour messages. Each neighbour supplies either absence or two signed travelling amplitudes. The closest two samples suffice for a shift followed by a three-point average. No neighbouring worker sends a job record.

Sixteen arrival controls cross two launch delays, two relative orders, presence or absence of an early job and two creation times. With no early job, every later motion and signed optical output agrees with the intact sheet. Blank locations are treated as zero in the comparison. With an early broad job the field histories differ, even with matched launch delays. The first job reaches the intact middle as a mechanical kick despite zero transmission there. The absent middle cannot receive that kick.

## What the retry cannot tell

The remaining 196 rows form 98 pairs. In one branch the left worker has its actuator connected at contact 1. In the other branch it is disconnected for exactly that contact. The worker itself can tell the difference at that instant. The second source starts at 2, so only the left worker can act at 1. All recurring input frames after the intervention agree within a pair.

The worker checks whether the emerging vertical light can pay for a single effect. The lab books one quantum from that outgoing light when the worker reports payment. The remainder goes to the environment. The effect is a simulated irreversible expenditure with no emitted acknowledgement and no mechanical recoil on the sheet. Both dispositions remove the same energy from the material. This contract explains the identical physical histories. It is also what makes the following cost visible.

| Original strip exits before | Relative order | Retry | Energy at the middle, in quanta | Total actions if the first was missed / paid |
| ---: | --- | ---: | ---: | ---: |
| 32 | equal | 41 | 0.3582 | 0 / 1 |
| 34 | equal | 41 | 1.0513 | 1 / 2 |
| 32 | opposite | 45 | 0.5682 | 0 / 1 |
| 34 | opposite | 45 | 1.1352 | 1 / 2 |

At 34 the original process exits before either new opening exists. What has crossed its boundary suffices. At 32 an opening still forms in these trials, yet too little gets through to pay. The label “retry” is external. Give the same front a fresh meaning and the charge is unchanged. Across the two 21-date sweeps with the default delayed strip, an initially missed effect is recovered once at 39–41 for equal orders or 44–46 for opposite orders. Those same six dates duplicate an initially paid effect.

Move just the boundary of a receiver on an intact sheet. In the equal case the middle begins at 160 and receives 1.0854 units at 41. Start it at 161. Now the two receiving strips get 0.36355 and 0.76609 and neither can pay. With opposite orders at 45 they receive 1.1784 and 1.1911. Both can pay. A [separate test](../../research/aether-shoal/src/process.rs) compares the entire motion at this partition with the ordinary intact partition. It agrees. The per-receiver threshold produces the difference.

## Read the ledger

A nonzero `remove` terminates the left child before that contact, counts its stored energy as removed and makes the exposed end absorbing. A nonzero `disconnect` leaves the material and worker alive and disconnects the left actuator from then on. The connected neighbour can observe an absent seam. This is a planned successful EOF and wait for exit. Arbitrary crashes, stalled children and asynchronous timing remain outside this trial.

- `left_end` and `right_start` are zero-based, exclusive and inclusive respectively. The middle owns the half-open range between them. `join` gives its first contact. `delay` shifts the second writing pair. `retry = 0` omits the later job.
- `coupled` states whether the left actuator is connected on the early contact. `old_charge` sums vertical through power in quanta at 1. The three later powers are `left`, `middle` and `right`. `old` and `renewed` count actual effects on each front. `actions` sums them. The retry contract regards zero as an omission when there was a request, and more than one as duplication.
- `fresh` tests whether the nonempty opening at retry is disjoint from every open site recorded before the first post-gap candidate. This does not require mechanically untouched sites. `passed = consumed + exported` and `dose = reflected + passed + heat + escaped + removed + stored`.
- In arrival rows, `motion_gap` and `output_gap` compare the two start times. In paired rows they compare the two actuator histories at the same partition. They measure the greatest absolute component difference and greatest difference in per-strip vertical through power over the run.

Each process uses anonymous pipes with an empty environment. The parent compares native replies byte for byte with local strips, routes the actual returned edge values, and uses the child effect bits. An unsplit calculation over each connected interval starts from the preceding field and independently checks the optical contact and the full field after transport with the same material equations. Within a pair we also check bit patterns of all signed optical exits, mechanical amplitudes, boundary samples and vertical powers, plus equality of every later effect decision. No diagnostic enters the medium. The external parent supplies the time steps and waits for each round.
