# One job, two histories

[Replay the effects](index.html#failure) · [Allocator](../../research/aether-vane/src/service.rs) · [Process trial](../../research/aether-vane/src/process.rs) · [Records](processes.csv)

A retry can fail to do the work and still take the next job away.

## The service we asked for

One triangle, three processes. A is the source. B and C are two interchangeable workers. A pulse from A should produce one action between them. A free exit of energy at least one pays for one action at that body. All light at a free exit leaves the world, including any surplus. The action is a recorded effect in this model. No database or external service is modified.

The same rule runs on every encounter, including preparation and darkness. A's own contacts at or above threshold are recorded in `client` and excluded from the worker counts. No worker receives a job number, a time, a direction bit or a signal to clear an old claim. The harness puts the free mouth first in each process frame. The physical junction treats all three mouths alike.

### A clean success is easy to miss

Use two-cell leads. Give B and C one preparation front each. Wait 128 empty contacts and offer one pulse at A. Count the effects in 64 contacts starting with the offer and count 128 further contacts separately. These are observation windows in the harness. They do not suppress any action in the service.

[The coarse grid](allocation.csv) includes three responses, six preparation amplitudes, five separations, nine positive offers and one blank per setting. Some preparations coincide when amplitude is zero. The following are counts of rows, not independent probabilities.

| Effects in the offer window | Positive offers |
| --- | ---: |
| None | 458 |
| Exactly one | 8 |
| More than one | 344 |

All eight isolated successes already had a paid effect during preparation. When preparation and flight are exactly symmetric, the two workers pay together or both abstain.

A closer [scan](margin.csv) changes the conclusion. Take gain +1, unit preparation flashes two contacts apart and steps of 0.001 in offered amplitude from 3.500 through 3.700. At the **18 samples from 3.567 through 3.584** exactly one worker pays once and neither paid during preparation. The same samples succeed after 1,024 empty contacts. Make the two fronts simultaneous and the window disappears. With gain −1, an interval of samples from 3.618 through 3.637 selects the other worker. The body supplies an asymmetry that can sometimes allocate work.

## The paired cut

Each [child process](../../research/aether-vane/src/worker.rs) owns three positions, momenta and held fields. It receives three signed rays per step, twelve little-endian binary64 components. It emits one action byte, the three emerging rays, heat and diagnostic state. The parent checks the entire reply against an independent instance of the same Rust contact function. It routes the **child's** light. All three input frames are prepared before advancing any link. Diagnostics never enter the next incident field.

Use the clean example at 3.575. The first two preparation flashes arrive at contacts 0 and 2. A shines at 131. With all three bodies active the only worker action in the initial window occurs at 133. In a fresh run the bench applies a fault to that worker at that contact. The baseline selection is external and repeated for the mirrored preparation.

| World | Last incident wave at the chosen worker | Outward light starting at 133 |
| --- | --- | --- |
| Open | Delivered normally | Travels normally |
| Exit | The parent closes the child's input and reaps it before delivery | Absent |
| Sealed | The living child accepts the last delivery and acts | Absorbed immediately |

Both cuts absorb later incident light. The sealed process keeps running with dark inputs. The exit transfers remaining stored energy to the boundary loss account. Already launched light continues through the other cells in both cases. `termination_loss` is included in `spent`. Do not add it a second time.

This is a controlled exit on EOF and a matched absorbing boundary. It tests what the survivors can infer under that termination. A reflecting break, a late escaping signal or access to process status might distinguish the histories. The parent controls the scheduling and knows which world it made.

## Two surviving processes

A retry, if present, arrives at A at 195. A new job, if present, arrives at 259. The run ends at 450 inclusive. A zero amplitude leaves the supply dark. Twelve combinations and two preparation orders give **24 pairs** of cut histories and 24 open controls. In 72 runs the local reference checked 89,784 child responses. For each pair the harness compared 451 consecutive records containing both survivors' signed inputs, outputs, heat, action bits and full material states. **All 10,824 paired records match byte for byte**. The two faulted workers' own histories are deliberately different.

| Retry | Fresh | Initial plus retry, exit | Initial plus retry, sealed | Fresh effects, either cut |
| ---: | ---: | ---: | ---: | ---: |
| 0 | 4 | 0 | 1 | 1 |
| 3.575 | 4 | 0 | 1 | 0 |
| 4 | 4 | 1 | 2 | 0 |
| 6 | 6 | 2 | 3 | 2 |

Both preparation orders give these counts. In the exit run a retry of amplitude 4 pays exactly once. After the sealed action it duplicates the work. The original amplitude 3.575 pays no further action. Comparing the first two rows shows what that unsuccessful attempt still does. The fresh pulse and its time are identical. Its effect disappears.

An unchanged active topology has its own surprises. With both later amplitudes 4 the open run pays six effects on the retry and six on the fresh job. The two histories of light that the bench calls a retry and a new job carry no semantic distinction in the medium.

The experiment establishes a failure of this particular service and the indistinguishability of this particular cut. It does not rule out an allocator with extra information, a durable receipt or a different boundary condition.
