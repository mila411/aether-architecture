# Kindling · The first debt of a light

**Construction 04 · Failure experiment** · [Open the instrument](../kindling/index.html) · [Run the Rust](../kindling/README.md) · [Initial protocol](../kindling/PROTOCOL.md) · [Local law](../../research/aether-kindling/src/lib.rs)

At contact 416 we took the second line out of the world. We discarded every ray still on its way there. It had 0.00000505 units of motion. In the following 1,024 contacts it gave off 0.09055 units of light.

In another copy we left the motion, the amount of energy and the darkness alone. We changed the form in which the line held its savings. It gave off 0.00109.

The second line had already earned the difference by the last visible block of the first.

## What did we give the first lamp?

In [Ember](ETHER_EMBER.md) one moving endpoint was enough to start a circuit. Three bodies in that circuit were already special. We had put 64, 64 and 16 units of usable work in particular places and told the material there what to do with it. Had we made a lamp, or only arranged for one to come on?

We removed all three bodies. On the new periodic line every cell has the same heat capacity, every bond has the same equations and every work balance starts at exactly zero. There is no class of emitter, assigned primary, initial motion, phase or timed release. The laboratory still supplies a material capable of conversion everywhere. It also pays for a disturbance. At rest, equal temperatures on every cell give no motion under this law.

James Clerk Maxwell's [*Ether* (1878), under “Elasticity, tenacity, and density”](https://ether-wind.narod.ru/Maxwell_Britannica_Ether_1878/Maxwell_Britannica_Ether_1878.pdf#page=4) connects the work done at absorption with the energy carried between bodies. This is our historical starting point. The reversible equal-temperature limit for finite reservoirs provides a later mathematical constraint. See [Carl E. Mungan on finite heat reservoirs](https://www.usna.edu/Users/physics/mungan/_files/documents/Publications/LAJPE2.pdf) and [the finite-reservoir derivation at Rhode Island](https://www.phys.uri.edu/~gerhard/PHY525/wtex10.pdf).

The heat engine on every bond, its stress law, the apertures and the process experiments are our inventions. This scalar model makes no claim about an aether in nature. Its entropy account covers the modeled thermal coordinates. It does not derive microscopic reversibility, a radiation entropy or a cost of host computation.

## A line with no privileged bond

A line contains twelve cells with cyclic indexing. The cell at i has temperature Tᵢ and velocity vᵢ. The bond from i to i + 1 has signed strain eᵢ and usable work Fᵢ. Heat capacities are one. Energy is measured in model units.

    energy = Σ (Tᵢ + vᵢ² + eᵢ² + Fᵢ)
    Tᵢ initially = 1/1024
    vᵢ = eᵢ = Fᵢ = 0

At the beginning of a contact, absorb the entire arriving amplitude xᵢ into the cell as xᵢ² units of heat. This choice immediately loses the sign of the light. Two opposite fields applied separately to copies leave exactly the same state. The phase comparison that made Ember work is no longer available downstream.

### Work from a pair of finite temperatures

Let H and L be the two positive temperatures on a bond. The labels carry no assumption about which is warmer. Write A for their arithmetic mean and G for their geometric mean.

If the two cells alone equilibrate at a common temperature M, the change of their thermal entropy is log(M²/HL). For this quantity to be nonnegative, M must be at least G. Accordingly the greatest amount of work that can be removed on full equalization is

    H + L − 2G = (√H − √L)² .

Set M = (1 − η)A + ηG with 0 ≤ η ≤ 1. Apply a fraction λ of the change toward M to both endpoints. Credit the bond with

    q = λ η (√H − √L)²
    ΔH = −λ(H − L)/2 − q/2
    ΔL =  λ(H − L)/2 − q/2
    F ← F + q .

These are explicit local conversion assumptions. No energy is credited directly from the incoming ray. All bonds use the same old temperatures. Since 0 ≤ λ ≤ 1/2, a cell's next temperature before refunds is a convex mixture of its own old value with the two neighbouring values of M, with weights 1 − 2λ, λ and λ. Concavity of log and M ≥ G give a nondecreasing sum of log temperatures. Even at η = 1, the simultaneous step on a whole line need not be reversible.

### What moves first?

Ember’s gain multiplied an existing strain. At rest that mechanism would leave a full store untouched. Introduce an oriented thermal stress, and propose a new strain locally.

    trial = e + p(√H − √L) + g e / (1 + e²/S)
    cost  = trial² − e²

If cost is positive the bond can pay at most F. Cap the magnitude by √(e² + F) and debit what was used. If cost is negative, return the difference to heat. The stress supplies an orientation. Its energy must come from the same balance as the amplification. A fraction of unspent work leaks back to adjacent cells.

Each bond exchanges strain with the velocities of its two endpoints through the three disjoint rotation passes used in [Undertone](ETHER_UNDERTONE.md), now closed around the line. For a half angle with tangent z = link / (1 + softening × local mean temperature), use c = 1/√(1 + z²), s = zc. Rotate one endpoint with c and s, the other with the opposite orientation and doubled angle, then the first again. Afterward radiate a signed amplitude √r e and retain √(1 − r) e. Mechanical loss becomes heat. Bond refunds are split equally between endpoints. A receiving line sees the signed optical packet only through absorption.

| Supplied quantity | First trial | Selected relay |
| --- | ---: | ---: |
| λ, η | 1/16, 0.875 | 1/4, 0.875 |
| p, g, S | 0.0003, 0.25, 0.002 | 0.000001, 0.18, 0.2 |
| Work leakage per contact | 0.0001 | 0.0001 |
| Link, softening | 0.078125, 1 | 0.078125, 1 |
| Radiated fraction of strain energy r | 1/8 | 1/8 |
| Mechanical loss | 0.004 | 0.004 |

### Where did the heat go?

A one-unit flash at cell zero credits only bonds 11 and 0 on the first contact. Together they receive 0.102749. Total stored work reaches 0.711142 at contact 62. The isolated line radiates 0.737700 units in 4,096 contacts. At that point it still holds 0.274019 units of heat, including its initial 12/1024. The peak store and the integrated emission are measured at different times. Their sum is no energy account.

| [Isolated line](../kindling/thermal.csv) | Peak work | Total radiation |
| --- | ---: | ---: |
| Uniform heating of one unit | 0 | 0 |
| A one-unit thermal patch | 0.711142 | 0.737700 |
| Positive or negative unit flash | 0.711142 | 0.737700 |
| No recovery, or no exchange | 0 | 0 |
| No thermal stress | 0.783210 | 0 |
| No gain | 0.783204 | 0.00000391 |
| No spring coupling | 0.661153 | 0.772837 |

The last line was bright enough to mislead us. At the most energetic bond it never changed sign. In the ordinary isolated line this bond made 37 complete sign returns. We added a [signed-field check](../kindling/TURNS.md) after seeing the energy measurements. A return requires crossing both +10⁻⁴ and −10⁻⁴ and coming back within a sustained bright interval. The brightest bond is chosen retrospectively over the first 1,024 contacts. Every [other bond](../kindling/turns.csv) and the [selected waveforms](../kindling/waveform.csv) are available for inspection.

### A bound on the light still possible

Let Gₙ be the geometric mean temperature of one line of n cells. The thermal availability in this experiment is

    B = Σ Tᵢ − n Gₙ .

No heat passes directly between lines. For the closed apparatus add the B of each line, all work and mechanical energy, and every bit of light in flight. The resulting U bounds future exports, since each line's Gₙ cannot decrease and its total heat is at least n Gₙ. In particular U plus cumulative exports cannot increase. Whenever a collector retains optical energy, include it in the system or count the whole tapped beam as an export once. A new input must be booked separately. Absolute temperature matters here. A zero-temperature sink or an unrecorded bath would change the argument.

At contact 768 in the selected relay, the remaining U for **the whole system** was 7.68 × 10⁻⁶. All the energy still available could not buy even one more complete block above our tap floor of 10⁻⁵. This rules out a visible return under the stated conditions, while permitting much weaker motion.

## Who chose the place?

A pulse in one cell still gives the world an address. [Illuminate all 36 cells](../kindling/FIELD.md) in three identical lines at once. Give every line the same six high and six low doses, (1 + c)/36 and (1 − c)/36. Only the order varies. The total energy, temperature histogram and initial thermal availability agree between the lines. At c = 0.9 even the dimmer cells receive positive input.

With the selected relay material at that contrast, 20 of 96 arrangements had a unique first visible line. In 76 there was a tie at the time resolution of the reader. All 96 had at least one block with all three lit. Of all tapped energy in these runs, **39.4%** came from bonds whose endpoints had equal initial doses. Removing spring coupling reduced that share to **8.5%**. Heat and returning light can still move.

A simultaneous permutation by one line and five cells gave exactly the same permutation of every outgoing field in all 1,056 [field trials](../kindling/field.csv). At exact uniformity nothing moved. At c = 0.0001 the small initial differences gave measurable numerical fields, with only 4.83 × 10⁻⁹ of initial thermal availability for the whole world. There could be no visible episode. The material has no chosen address. The preparations still contain differences. We have no evidence that a perfectly uniform state spontaneously chooses a side.

## A dark interval between three lives

The [first apparatus](../kindling/PROTOCOL.md) sends seven eighths of the light from each bond toward the cell of the same index in the next line. The rest goes to a measuring tap. Flight takes eight contacts. After the third line the path returns to the first. A single optical preparation costs one. The guides have no further external input.

Number the 32-contact blocks from one. Count a visible episode only after two consecutive blocks with total tap energy of at least 10⁻⁵ in each. Both count. The end is the last block belonging to an episode when viewed from the laboratory at the end of the run. A lone bright sample, zero remaining work, loss of a process and this optical end are four different events.

| [Recorded condition](../kindling/paths.csv) | Line 0 | Line 1 | Line 2 |
| --- | ---: | ---: | ---: |
| Initial law, visible blocks | 1–26 | 4–29 | 10–12 |
| Selected relay, visible blocks | 6–13 | 14–18 | 22–23 |
| Selected relay, complete sign returns | 12 | 4 | 1 |
| Same fields, sign thresholds ±10⁻³ | 8 | 1 | 0 |

In the initial material the second light was already waning before the first went out. We searched [192 material settings](../kindling/grid.csv). Sixteen showed the first episode of the second line after the last episode of the first. Twelve had one non-overlapping episode per line in order. At the end of observation 57 settings still had at least one above-floor last block. Retain those incomplete histories. The [chosen example](../kindling/SUCCESSION.md) is a construction selected from that search. The counts measure this grid and this detector.

Changing [the floor](../kindling/scale.csv) by a factor of one half makes the first two lights overlap at block 14. At ten times the original floor line 2 disappears. Reversing the [guide direction](../kindling/change.csv) interchanges the order of lines 1 and 2. The instrument in the last line saw a short signed excursion. A stable third clock would be a stronger result.

### The debt at contact 416

Close line 1 to **all** later light, including packets already travelling. Keep its motion, temperatures and stored work. Alternatively discharge every bond equally into its two adjacent cells at that instant. The discharge itself can create new temperature differences. Follow both copies and their connected original for 1,024 more contacts.

| [Line 1 copy](../kindling/isolate.csv) | Further light admitted | Total radiation |
| --- | ---: | ---: |
| Isolated | 0 | 0.09055142 |
| Discharged to heat and isolated | 0 | 0.00109424 |
| Connected | 0.00010371 | 0.09055150 |

Starting motion and remaining thermal availability together were 0.00009525. The isolated line had 0.094621 stored work. Even crediting every other available coordinate, the output required at least 0.09045 from that store. Discharging it reduced the radiation about 83-fold. The weaker copy still passed the episode test.

A later isolation at contact 584, one flight after the second line's last visible block, left line 2 with 0.00358545 work and 9.73 × 10⁻¹⁰ motion. It radiated 0.00343715 in darkness. Discharge left only 0.00002272 and no visible episode. These particular radiations belong to the whole line. Only one eighth would reach the standard measuring tap.

## Did the death cause the birth?

Try another geometry with the same three lines. Each sends half its untapped power to each neighbour. Distribute one contribution over the even cells of the receiver and the other over the odd cells. Separate absorptive channels add powers. We implement the resulting heat input as one equivalent amplitude per cell. The complementary arrangement is engineered. It applies at all three receivers.

Start two lines with equal pulses offset by one cell to match the two apertures. The third receives 0.685089 energy units. Nothing happens there except uniform heating. The light can be reversed in sign. Its phase is lost on the first absorption.

Block one source's outgoing path after 256 contacts. The first unequal receipt charges a bond at 265. The third line now gets only 0.396556 units, yet it shines during blocks 17–19 and makes four complete sign returns. Distribute the **identical incoming power** evenly at every contact on a fresh copy. Its total radiation is zero.

At [113 shutter times](../kindling/breaks.csv), spaced four contacts apart, a one-sided loss gave 77 visible episodes and closing both paths gave none. At 304 a single cut still worked. At 308 one block cleared the floor. At 320 even the maximum block stayed below it. A gap of twelve contacts starting at 256 was sufficient. A gap of eight was insufficient. Delay alone can expose this device. With the same energy in both initial preparations, delaying the second by three contacts sufficed in the [timing test](../kindling/balance.csv). It reads an imbalance. It cannot name its cause.

### Leave the shutters open

Use the [unequal preparation study](../kindling/LOSS.md). Supply one line with 0.1 to 0.9 units and its partner with one. Change the constitutive parameters on the whole apparatus together. No worker or guide is removed.

Of [720 settings](../kindling/unequal.csv), 50 met our original strict criterion. Each line showed one episode. Line 0 ended before line 1, and only then did line 2 first light. In the [broader audit](../kindling/ENDINGS.md), allowing tied ends, reversed order and repeated appearances adds 35 cases, giving **85** where line 2 began after both earlier episodes had ended. This second count was added after reviewing the first. The times are properties of the chosen reader and horizon.

For each of those 85 worlds, take the receiver out at three instants. Replace everything it would have seen after that instant. Keep the original block boundaries in the [new records](../kindling/endings.csv).

| Intervention relative to the earlier visible end | Lights with no further input | Same first block in darkness | Same first block after flattening the remaining input | Lights after discharge and isolation |
| --- | ---: | ---: | ---: | ---: |
| 32 contacts before | 85 | 84 | 85 | 0 |
| At the end | 85 | 85 | 85 | 0 |
| Eight contacts later | 85 | 85 | 85 | 0 |

Four of the last forks occur within the first bright block. The earlier two rows precede that block throughout. In every dark suffix, the receiver radiated more than its starting motion and thermal availability together. When work was turned into heat on the same copy, none met the sustained criterion. A one-block advance in one run is worth preserving. Cutting at 800 moved the onset from block 37 to block 36. Its first pulse cost 0.1 and its material had λ = 0.5, g = 0.12, p = 10⁻⁶ and S = 0.2.

A physically different fork returned all three lines to uniform illumination for later launches, preserving each launch's total power while allowing subsequent emitted powers to change. The original 50 retained their first arrival block [in this closed comparison](../kindling/unequal.csv) too.

The earlier donor was necessary for a direct one-way payment in the selected relay. [Remove its path from the start](../kindling/cutoffs.csv) and nothing reaches the next body. At 216 contacts it has not supplied enough for a sustained reply. At 224 it has. The complementary instrument can light when a contribution is lost. The unforced late appearances supply a different fact. They were already affordable before either visible end. In those trials the order in which the lights were seen is insufficient evidence that death triggered birth.

### One contributor still shines

There is a hole in a test that waits for **both** earlier episodes to end. The question concerned the loss of **one** contributor. In [64 more settings](../kindling/HALFWAY.md) line 2 first lit after one end but no later than the other. Four had a right-censored history. All three lines showed just one episode within the stated horizon in each of these 64 settings.

Fork the receiver eight contacts after the earlier end. The last light launched within that block has just arrived. All 64 retained their original first visible block both in darkness and under uniform replay at the same instantaneous power. The fork preceded the whole first bright block in 40 and fell inside it in 24. After discharge to heat, one copy still completed an episode. That fork lay inside its first bright block. None of the 40 early copies passed after discharge.

The detector in this test has not yet tried to do a job. Give it the same optical collector as the workers below. In the original runs 45 of these 64 third lines could pay for at least one operation. Closing the inlet left 43. Keeping every receipt's power but spreading it evenly left 42. The 85 later arrivals kept all their grant histories on both replays, including 18 histories without a single grant.

Case 586 makes a useful instrument. The first source went dark at the end of block 21. Copy line 2 after contact 680. The second source was still bright. All three copies of the receiver begin a visible episode in block 29.

| Subsequent input to line 2 | Highest collector balance at an offer | Jobs paid |
| --- | ---: | ---: |
| Optical paths left in place | 1.09377 × 10⁻⁵ | 1 |
| No more light | 1.04927 × 10⁻⁵ | 1 |
| Same power, spread evenly | 9.41195 × 10⁻⁶ | 0 |

At our price the dark copy can afford a request the uniformly illuminated one cannot. The three-way comparison reproduces **one receiver**. Its answers did not alter the input replay. It cannot settle what would happen if a longer-lived source changed its whole neighbourhood. Compare [the exact balances](../kindling/halfway.csv) with [the three replays](../kindling/index.html#crossing). The other two cases where flattening lost all work were 406 and 407. Darkness also lost the job in both.

## Construction 04 · Count the boundaries without seeing the cells

We can use the part of this aether that defeated the phase detector. Give a cold ring six warm cells and six cool cells. The histogram, total heat, entropy and total thermal availability cannot tell us how many separate warm regions there are. One early optical sum can.

A warm region on a periodic binary line has two boundaries. With k regions, before the springs move, the first charge summed over all bonds is exactly

    2 k λ η (√high − √low)² .

The [reader](../../research/aether-kindling/src/seams.rs) cannot inspect that sum. It sees the paid tap P on the first contact. Before mechanical mixing a resting boundary with enough work would acquire strain of magnitude p times the difference of square roots. Try the nearest integer to

    P / [2 × tap share × r × p² × (√high − √low)²] .

We ignore the first rotations in this approximation. With the initial material, low = 1/1024 and high = low + 1/6, it recovers the correct count for [all 924 arrangements](../kindling/seams.csv), rotations included. The alternating mask reads only 5.51009 before rounding to six. Its margin is narrow. The reverse sweep also gets all 924. Increasing link strength to 0.25 leaves 12 correct. Giving the reader the wrong dose, three quarters of a unit in the material with one assumed by the reader, also leaves 12. The long integration has overlapping ranges for different counts. No unique shape or location was recovered.

### The cost of reading again

Send a second copy of exactly the same pulse after 4,096 contacts. The same initial reader gets [zero of 924](../kindling/repeat.csv). There is no bath in this world. Diffusion can take a pattern away while leaving the entire instrument warmer.

A new [external meter](../kindling/CALORIMETER.md) keeps one scalar from known unit inputs and the integral of the same exported light. Infer the next background temperature from

    B₀ = 1/1024 + (number of earlier pulses − accumulated tap / tap share) / 12 .

Use low = B₀ and high = B₀ + 1/6 on the next query. This presumes that the remaining energy has become uniform heat. The reader sees no temperature or work register. It still knows when a question was put to the apparatus.

| Delay | Same mask | Rotated by three cells | Complement |
| --- | ---: | ---: | ---: |
| 1,024 | 756 | 792 | 696 |
| 2,048 | 924 | 924 | 924 |
| 4,096 | 924 | 924 | 924 |

Each column in this [calibration test](../kindling/calibrate.csv) uses copies of the same first trajectories. In a further [eight-pulse run](../kindling/reuse.csv) on 24 lines, the cold reader got 24 of 192 and the corrected reader got 192. A 10⁻¹⁰ detection floor on just the queried first tap reduces the latter to 162. The integral still has ideal sensitivity and the laboratory keeps it between questions. As the background rises, the difference of the two square roots shrinks. Nothing here promises unlimited reuse.

## The worker has no job at birth

Give three identical [Rust processes](../../research/aether-kindling/src/service/worker.rs) the three physical lines. Every process starts with the same empty ledger and an empty optical collector. There is no primary flag. In the first version a collector retains 3/4 of its previous light and takes the paid tap each contact. Unused light leaving it goes to a sink. A new request costs 10⁻⁵. The host supplies computation. Model energy determines permission and pays for the simulated effect.

Every 32 contacts the laboratory offers the same integer key to all functioning applications. A successful worker computes the sum from one through the key and appends it to its own ledger. It returns the result and its local ordinal. Immediate retries of the same key return a cached result with no second debit. This separates correct arithmetic, availability, at-most-once work and continuity of an ordered history.

The parent sends optical fields and separate offers through anonymous pipes, steps each child in simulation order, and kills and reaps the designated process in exit trials. It never forwards an exit notification. The finite guides keep earlier light. Every native observation and result is checked against the same material running in memory. This verifies the process boundary under this scheduler. It gives no evidence about wall clock timing, asynchronous progress or host power. See [the protocol](../kindling/PROCESS.md) and [all 736 offers](../kindling/services.csv).

| Case | New local entries in processes 0 / 1 / 2 | Observation |
| --- | --- | --- |
| Selected relay | 7 / 3 / 1 | At 192, 480 and 704 a different worker makes its first entry. |
| Same preparation shifted by one line | 1 / 7 / 3 | The order moves with the light. |
| Reversed guides | 7 / 1 / 3 | The first job stays put. The later ones exchange places. |
| Three equal flashes | 8 / 8 / 8 | All three make the same eight entries. |
| Actual exit after 128 | 0 / 0 / 0 | The early emitter never supplied enough. |
| Actual exit after 256 | 3 / 3 / 0 | A worker takes the request at 448. |
| Repeat a single key | 1 / 1 / 1 | The same key has three independent first uses. |

In the relay 11 of 32 fresh requests are accepted once and 21 go unanswered, including times before birth and after extinction. Keys 6, 15 and 22 all become **entry one**. Four later entries occupy slots used for other keys elsewhere. New computation moves. The order of the ledger does not.

Moving the request stream changes what it can observe and when collectors are spent. At the stated price the three handlers appeared in the same order at all 32 offsets of a 32-contact offer interval, at 38 of 64 offsets for interval 64 and at 12 of 128 for interval 128. The [cadence replays](../kindling/cadence.csv) contain no gapless three-way relay at this price. Asking every contact leaves 710 of 1,024 requests unanswered. That is a different workload on the same optical fields.

### An uninterrupted change of hands

In [all 720 settings](../kindling/halfway.csv), offer 128 successive fresh keys to the original isolated collectors. In this in-memory replay line 2 had a visible episode in 395 settings. It could accept a job in 263. A previous worker had already made an entry in all 263. In 166 a previous worker took that same key. In 97 the newcomer handled its first key alone. In 96 neither earlier worker handled another key.

Sixteen of these 96 included a particularly clean instant. Exactly one previous worker took a key and the third worker took the very next one. We selected those sixteen [after inspecting the replays](../kindling/CROSSINGS.md) and repeated their complete 4,096 contacts in three real processes. No process died, no illumination was interrupted and no key was redirected to obtain the change of hands.

At [setting 316](../kindling/index.html#crossing), process 1 gave key 8 its seventh slot. Process 2 gave key 9 its first slot. Look at the previous worker's optical tap over that ninth block. It had received 1.10831 × 10⁻⁴, over eleven times the price of a job. At the moment the key arrived, its collector held 3.93872 × 10⁻⁶. Process 2 could still answer key 10. Nobody answered key 11.

The previous worker was still in a visible episode at **all sixteen** transitions. Every switch followed earlier duplicate work. Each new ledger reused a slot already occupied by a different key elsewhere. Eight successors accepted a second request. The other eight took just one. Of [2,048 offers](../kindling/crossings.csv), 1,897 were unanswered, 62 were answered once and 89 twice. These counts include the time before the first and after the last job.

No setting among the 720 had an interval from the first response through the last with exactly one answer to every offer and an exclusive third worker taking over from the others. We obtained the next answer in time at a boundary. Both ledgers kept their own histories. Neither recorded the transition.

### Live and hidden

After a process exit at 256, both survivors have the same 1,024 exposure records as in a matched trial with the process still alive behind a shutter. This includes the common prefix before intervention. Both directed histories let process 1 start at 448. During the wait the hidden process still makes four entries. In the complementary apparatus, the hidden worker and its illuminated partner continue duplicating four requests at 288 through 384. With an actual exit only the partner handles them. In both worlds process 2 starts work at 544.

An application pause with its emitter still running has the same optical effect on its neighbours as normal service in the original apparatus. The local evidence under these particular conditions cannot identify which fault happened. [Chandra and Toueg](https://ecommons.cornell.edu/entities/publication/7948ff49-7263-49f8-a29b-d062e7cbb240) give a vocabulary for distinguishing accuracy from completeness. We supplied no agreement, fencing or durable state transfer.

## Return the unused light

We changed the apparatus again. Retain energy at each individual tap. Take each accepted job's price from these stores in proportion to their balances. At the next contact the unused quarter of the previous balance joins the continuing light at that position. Independent powers add, and one equivalent amplitude travels the eight-contact guide to a cell that absorbs it completely. This operation cannot be used to study phase. Keep the no-return control.

In the [survey](../kindling/survey.csv) we selected a case with half the light collected, a price of 0.005 and a fresh proposal every contact. We repeated it with [live workers](../kindling/load.csv). With the directed path, process 0 does 55 jobs and process 1 does none. Withhold the application offers to process 0 while its line continues to shine. Process 1 can now do four jobs. Killing process 0 after contact 256 leaves its successor unable to do any. The unused light needs a living source.

In the complementary geometry, two equally busy workers each perform 54 jobs. Their third neighbour emits exactly zero. Stop making offers to one worker and the third radiates 0.0006516, enough to see for two blocks, too little to pay for even one operation. Sending unused light to the sink restores silence. Only three of 72 combinations of price, tap and period in the return survey produced a visible third episode in this idle-application comparison. No third worker in that comparison could afford a job.

The two experimental directions now meet. A job can change the light available to a later material. Failure to perform a job can become visible without the disappearance of the body that could have done it. A visible response can still fail to produce a successor.

## What we are still carrying

No bond begins with work. Every bond inherits the capacity to make it. The material rests on an imposed lattice, ordered contacts, heat capacities, a stress law, gain, optical geometry, a price and a distinction between heat and work. Movement in this model is a way for the medium to be measured. We have not derived these constitutive choices from historical ether theory.

The counter has a further debt. An observer outside the medium knows how much light has been lost since the beginning. The next question is whether the same aether can keep that integral, pay to read it and still know how to interpret its own next flash.
