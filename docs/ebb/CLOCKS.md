# Four ticks, then silence

[Try the standby](index.html#wait) · [What light costs](FIELD.md) · [Opening prediction](FORK.md) · [What happens if the weight slips](LOAD.md)

## First separate four silences

| World | What the laboratory sees | What silence tells a recipient |
| --- | --- | --- |
| Uniform zero | An equilibrium for all time | No receipt |
| Moving just below a price | A positive loss rate at every finite age after a focus | No receipt |
| A delayed signal | A finite crossing, possibly later than any proposed deadline | No receipt yet |
| A stopped experiment | Only a finite prefix was observed | No observation of what follows |

Even with a much stronger instrument than a stroke counter there is a problem. On a period of six put a triangular positive bump through `(0,0), (1,A), (2,0)` and zero elsewhere. Allow a probe to persist at phase four and to read the unrounded velocity continuously. This gives back a place and a clock just for this test.

The tip folds onto the leading edge at `1/A`. The rising part then has slope `A/(1+At)` and area A. The front is at `√(2(1+At))` until it wraps around. The probe reads exactly the value of the zero field for every time strictly before **7/A**. The trace just behind the front at arrival is A/2. Given a finite deadline T, choose A small enough that 7/A exceeds T. This proves a statement about a family of launches. A direct measurement of the whole initial field would settle which launch was used.

[Seventeen trials](stillness.csv) reach an arrival near 1.237 × 10⁷³ in the laboratory units. Both the moving boundaries and a direct minimization from launch are checked. In the unit-speed translation control the leading edge reaches four at two. Translation makes no new shock.

## A price can put infinity inside a finite account

Launch `−A, A` halfway around the same period and join the ends. A shock forms at `1.5/A`. The entire available energy is A². For positive A and a unit load without a clock, a first stroke occurs at

```text
T = 3 / √(A²−1) − 1.5/A         if A > 1.
```

At A = 1 the funds approach one from below forever. A detector with an inclusive comparison against a lifetime sum would manufacture a stroke. At the next binary64 amplitude above one the first payment is at about 142,359,397. This limit is different from taking A towards zero to delay the first overlap. In that limit the field loses the capacity to pay a fixed price at all. [Critical prices](critical.csv)

## Two local instruments with identical pasts

For a controlled pair of shocks use [four continuous ramps](../../research/aether-ebb/src/preparation.rs). Set `a=(3+δ)/2` and `b=(3−δ)/2`. In cyclic order let the velocity run

```text
−a →  a       over a
 a → −b       over 1.5
−b →  b       over b
 b → −a       over 1.5
```

Use `|δ| ≤ 1/2` for the common-prefix test. The mean velocity vanishes and K is `2.25 + 0.75δ²`. At t = 1/2 both downward slopes focus. Write `y=t+1/2`. The two remaining parts have widths `3±δy` and equal slopes `1/y`. Up to contact each jump is `3/y` and each shock has lost `9(1−1/y²)/8`. Their average incident velocities are opposite, of magnitude `|δ|/2`.

At δ = 0 both shocks survive for every finite time. Otherwise one interval closes at

```text
T = 3/|δ| − 1/2.
```

In the frame of either shock its two incident velocities are `±3/(2y)`. The two slopes also agree between worlds. A small probe confined to one shock can have the same **continuous** history, before quantization. For any fixed observation duration the neighbouring shock can be kept outside a small fixed aperture by choosing |δ| sufficiently small. A meter that knows an absolute velocity, the distance to the other shock, the total initial energy or a positive lower bound on |δ| has a stronger experiment. In particular the absolute velocity column of [forks.csv](forks.csv) breaks the tie as soon as there is a shock.

## A clock made of the loss

Attach two loads **at a shock**. One takes a fraction β of power and spends a price q on each tick. The other takes the rest and spends w per job. A pocket retains only its current unfinished stroke. At a merger, pool the unfinished strokes in corresponding pockets. A comparison run spills them into heat. Corners of the drawing and passing time never deliver messages. The [meter](../../research/aether-ebb/src/meter.rs) serializes simultaneous receipts with work first. This convention matters in the early control, outside the common-prefix family.

Set β = 1/2, q = 1/4 and w = 3/4. On its own each arm approaches 9/16. Both clocks tick at `3/√5 − 1/2` and again at 2.5. The four ticks are everything either clock will ever finance for these biases. Each working pocket already holds 1/2 on the last tick. The two pockets can pay only if they meet.

| | Ticks | Work | When |
| --- | --- | --- | --- |
| δ = 0 | TTTT | none | Pockets stay separate |
| δ = 1/4 | TTTT | W | 11.5 |
| δ = 1/4, spill | TTTT | none | 1.234375 lost as heat at contact |
| δ = 2⁻⁵¹ | TTTT | W | about 6.7554 × 10¹⁵ |

The long time is computed analytically between changes. Nobody waited that long on a computer. In real arithmetic there is no maximum in this family. In the binary64 recipe `3±2⁻⁵²` rounds to three. The last four positive and negative requests in [the sweep](forks.csv) actually instantiate the tie. A finite library of known, exactly represented launches could provide its own upper bound to a laboratory with a clock.

This construction does not depend on hearing four strokes. Choose `q=(9/16)/(N+1/4)` with N positive. In the separated world each local clock can pay N ticks. The two remainders together approach half a tick. Choose δ small enough that contact comes later than the Nth tick and the post-contact energy cannot pay another. The [longest tested common prefix](prefix.csv) has 8,192 ticks. No extra time can be measured by that clock after its last one.

## A process with a one-letter input

```sh
bin=target/release/ebb
"$bin" fork 0    | "$bin" standby 4
"$bin" fork 0.25 | "$bin" standby 4
"$bin" fork 0.25 | "$bin" standby never
```

The process consumes `T` or `W`, one per line. Its only policy is a tick threshold, or a refusal to take over. Each input earns one immediate reply. In [the harness](../../research/aether-ebb/examples/clients.rs) the parent reads that reply while the pipe remains open. Closing the pipe merely permits cleanup. The laboratory compares the [40 fresh processes](processes.csv) with the in-process implementation. Wall time, process exit, simulation diagnostics, the number of remaining messages and the outcome of the test never enter [the decision function](../../research/aether-ebb/src/client.rs).

On tick four the copy is the only act in the tie. Under the tiny bias the same decision is followed by a duplicate. Waiting for tick five avoids this duplicate, and leaves the tie unserved. Stopping the laboratory at time three in the quarter-bias world gives exactly the recorded prefix of the tie. It proves nothing about its continuation. In true equilibrium even a policy that needs only one tick is never invoked. A backup act is a conventional external job. Its energy is outside the experiment.

For any proposed finite deadline there is a delayed world agreeing through that deadline. A deterministic decision based on that record must agree as well. This concerns this observation interface, absence of a delay bound and an original that can still act. It says nothing against protocols that grant fencing, an external failure detector, coordination or an independent clock with a known bound.

## Two ways to change the answer by asking

* Charge for watching. At δ = 1/4 the entire energy is 147/64. Pooling can fund a first job only if `(1−β)147/64 > 3/4`, or `β < 33/49`. The [share sweep](price.csv) gives a first job at 27.89718 for 172/256 and none at 173/256. Both readings have six ticks. Changing the observer spends the work. The wave propagation stays the same.
* Supply a question. Add a signed triangular motion of amplitude b to one of amplitude a. The source cost is `b² + 2ab`. The same probe +1/8 turns a dormant +1 into a payer and suppresses payment in a −9/8 launch. A probe of +9/8 can pay from rest. A negative source cost means that preparation removed energy. These [49 interventions](questions.csv) are external counterfactuals. They are excluded from autonomous runs.

A fixed price can turn a history into a job. It can also require a memory that never slips. [Remove that assumption](LOAD.md).
