# Wake · What did the last light cost?

**Construction 05 · Failure experiment** · [Open the room](../wake/index.html) · [Run the Rust](../wake/README.md) · [Original question](../wake/PROTOCOL.md) · [Local motion](../../research/aether-wake/src/lib.rs)

We offered a piece of aether a job. It answered 68 times. We offered the very same piece seven contacts of peace before the first job. It answered 32 times.

In the second experiment it had time to tell us something about its predecessor.

## What we took away

[Kindling](ETHER_KINDLING.md) made its own lamps. We had kept a small account on every bond. It started at zero, increased when neighbouring temperatures drew closer, and could pay for a later motion. In one sense we had answered the question of storage in the type declaration.

We discarded that world for this experiment. Out went the heat engine, the work balance, the strain and the rule for spending the balance. The entire isolated state of a line is now an array of pairs of real numbers. A point has a motion in two signed components. Its neighbours have motions of the same kind. A point cannot learn the age of the experiment, how its motion was prepared or whether an observer needs an answer.

In [*Ether* (1878), p. 570](https://ether-wind.narod.ru/Maxwell_Britannica_Ether_1878/Maxwell_Britannica_Ether_1878.pdf#page=4), James Clerk Maxwell discusses both the motion and the distortion of the hypothetical carrier of radiation. His earlier [*On Physical Lines of Force*](https://en.wikisource.org/wiki/On_Physical_Lines_of_Force) gives a mechanical use to local rotation. Wake keeps the question about a moving carrier. We deliberately give up an independently stored elastic distortion. The two numbers are transverse components of motion, with neither an elastic partner nor an additional internal angle.

The use of local nonlinear rotations owes more to modern lattice experiments. See Kivshar and Peyrard on [modulational instability in discrete lattices](https://journals.aps.org/pra/abstract/10.1103/PhysRevA.46.3198) and Malishava and Flach on [nonlinear unitary maps](https://arxiv.org/abs/2203.10461). We supply our own rotations, open boundaries, instruments, prices and applications. The construction has no claim to historical uniqueness, a natural aether, a thermodynamic limit on information or a reliable failover protocol.

## What can a point keep?

The laboratory supplies an even ring, a common sequence of contacts, a direction reference and a partition of the bonds into two passes. Light has the same two components as motion. A complete write swaps the arriving light for the previous motion. It would export the old motion, even if it were useful. The first line is still before the write.

Let zᵢ = (xᵢ, yᵢ), with energy |zᵢ|². Define R(h) as a rotation by 2 atan(h). The [update](../../research/aether-wake/src/lib.rs) uses the rational form with cosine (1 − h²)/(1 + h²) and sine 2h/(1 + h²).

1. Turn each point by R(c + g|zᵢ|²).
2. Visit the even bonds in parallel, then the odd bonds. For a pair of motions u and v, compute a = (u + v)/2 and d = R(−t)(u − v)/2.
3. Leave a + √(1 − r)d and a − √(1 − r)d. Send √(2r)d out as light on this bond.
4. At an open site port, couple the remaining motion to a dark input. Export a fraction ℓ of its energy. Count every outgoing field even if the observer discards it.

Default values are c = 0, g = 1, t = 0.2, r = 0.04 and ℓ = 0. Each pair begins with 2|a|² + 2|d|². It loses exactly the energy of its outgoing light. After an unforced contact

    E(before) = E(after) + Σ bond light + Σ site light .

A laboratory retaining all signed fields can invert the contact in reverse pass order. The line has no such collection. A two-site translation preserves the schedule. A one-site translation exchanges the two passes. The apparatus has therefore retained part of a preferred frame.

An external observer can compute two quantities the line never stores.

    C = |Σ zᵢ|² / N
    D = Σ |zᵢ − mean(z)|² = E − C

C measures the common motion. D measures differences. For a fixed rotation, the two subspaces evolve separately. Without site leakage C is constant. With uniform leakage it loses the same fraction at every site. In either case **all later bond light together is bounded by the current D**. Locally different rotations can break that bound while respecting the total energy account.

This gives a test more demanding than a delayed bright peak. Copy a motion. Continue one copy under the live law and one at g = 0. Ask whether the first radiates more through the bonds than its entire difference energy at the fork. The cut in time is for the comparison only. The live copy proceeds as it would without inspection.

## Motion organizes, then spends itself

Begin with all 924 placements of six +x and six −x pulses on twelve points. Every point has unit energy. C is exactly zero. The first pass can create intensity differences. Subsequent turns can then differ. Save each earliest maximum C in the first 64 contacts. If none exceeds 10⁻²⁰ of the dose, save the starting line. This choice favours finding a large common component.

Of the 924 lines, **552** formed a common component and radiated more than D in the following 512 contacts. No linear continuation crossed. Both pass orders gave the same counts. In the remaining 372 a symmetry keeps C zero. They still emit light at their bonds. The [full paired table](../wake/balanced.csv) includes the results of shifting the sites by one and of reversing alternate signs.

We chose mask `000111100011` after looking at the first runs. At contact 13 its motion had fallen to 7.422522, of which 2.852966 was common. Its difference budget was 4.569557. The live line sent 7.256358 through its bonds. Its linear twin sent 4.537855. Neither received any further light. The amount radiated in excess of D has to come from the motion counted as common at the fork.

The [signed addition test](../wake/addition.csv) gives a separate result. Compare every output of a joint preparation with the sum of the outputs of its parts. The largest single-component disagreement in the live trials was 0.959. At fixed rotation it stayed below 4 × 10⁻¹⁶. This rejects a fixed linear scattering explanation for those outputs. It leaves open how much of any given delayed signal a linear device could imitate.

### Could the aperture itself be the work store?

There is a genuine privilege in the base experiment. A perfectly uniform field never pays the difference port. The [follow-up](../wake/RESIDUE.md) opens every site on **every** contact, uses four starting directions and fixes the fork at contact 16 before examining a line. For ℓ > 0 we have E(t + k) ≤ (1 − ℓ)ᵏ E(t). No nonzero state can keep its energy indefinitely.

Give an eight-site line two copies each of +x, −x, +y and −y. Test all 2,520 placements. Count only light on the bonds over the next 128 contacts. Require a margin over D of more than 8 × 10⁻⁸. Direct leakage can never help meet the criterion.

| Site loss per contact | Lines with bond light above D | Fraction of 2,520 |
| --- | ---: | ---: |
| 0 | 1,072 | 42.54% |
| 1/1,024 | 816 | 32.38% |
| 1/128 | 160 | 6.35% |
| 1/16 | 0 | 0% |

The two orders agree in count, as expected when all placements are included. For example, in `ACADCBBD` at 1/128 the fork held 2.932735. D was 2.047709. The bonds released 2.365364 and the open ports took 0.495146. Only 0.072225 remained. With fixed rotation the same bonds released 1.769312. [Every placement and paired loss](../wake/residue.csv) is recorded.

Thus a perfectly safe store is unnecessary for this finite result. The law still specifies *how differences radiate*. It does not specify where common motion will gather or when it will again become visible. At the largest leak no trial met this sufficient test. We cannot conclude that all conversion stopped.

## A quiet line that can still shine

For a second preparation on twelve points we supply considerable order.

    zᵢ = (1 + (−1)ⁱ ε, 0) / √(1 + ε²)       ε = 10⁻⁴

The first export reaching 1% of the dose in a single contact is at 10. At 512 there is still 2.619945 of the original 12 in motion. The motion is almost uniform. On an untouched copy only 1.86 × 10⁻¹⁰ leaves in the next 2,048 contacts.

Turn one point by 2 atan(10⁻⁶) without changing its energy. For this comparison a flash requires at least 0.1% of the motion at the fork through all bond ports in **one** contact. A flash first occurs 37 contacts later. Output peaks at 42. The next 2,048 contacts release **95.13%** of that remaining motion. Giving every site the same turn, or turning every second site, fails to reach the gate. So does freezing the intensity dependence at the fork. The laboratory supplies a direction change, even when the net energy change is zero. This is a susceptibility measurement. The copy left alone did not spontaneously make this second flash.

Why can a disturbance so small matter? In a frame rotating with a uniform state of intensity I, the derivative of the local turn adds 4gI/(1 + (c + gI)²) times the radial perturbation to its tangential component. For an alternating perturbation both bond passes act only on differences. The derivative of one contact in that subspace is

    (1 − r) R(−t) R(−t) [[1, 0], [4gI/(1 + (c + gI)²), 1]] .

At the quiet mean intensity 0.218329 its spectral radius is 0.97280. This says very little about a disturbance localized on one point. The alternating cosine grows in norm by a factor 2.95 over the first twelve steps in the tangent experiment. A cosine with three cycles around the ring grows by 84.63. We checked the vector predictions against the difference of two nearby live trajectories, with relative errors below 2 × 10⁻⁵ in this panel. Finite growth over twelve contacts cannot establish asymptotic stability or instability of the full line.

[Mode readings](../wake/modes.csv) · [Release trajectories](../wake/wakes.csv) · [Sizes, earlier damage and leakage](../wake/rest.csv) · [First onset](../wake/onset.csv)

With a uniform leak of 0.001 from the beginning the local-turn flash moves to 54. At 0.005 it never reaches the gate in the measured interval, even though nearly all the motion eventually leaves. Near machine precision the nominal turn and the actual change of a stored vector can differ. The exact two-site repetition in the preparation is a strong assumption.

## Construction 05 · Wake

Kindling could count illuminated regions. Wake uses a property suggested by the missing 372.

Let G be an even translation or the reflection j ↦ h − j modulo the ring, for odd h. Both operations preserve each bond pass. If Gz = −z, oddness of the update and its equivariance under G preserve the relation. The sum over all points is therefore zero at every contact. The proof includes a uniform fractional tap. Of the 372 protected words, 24 have only the translation, 308 only the reflection and 40 both.

A laboratory could enumerate transformations. Our [instrument](../../research/aether-wake/src/opposite.rs) instead takes 1/128 of the energy at every site after each contact. Identical optical paths add the signed taps and divide by √N. This single port is a projection of the outgoing field. The energy orthogonal to it goes to a dump. The receiver has no access to the original word or to the position of an axis.

A common ray reaching 10⁻⁵ of the original dose in one contact reports that no such sign reversal exists. After 64 contacts of silence the instrument provisionally reports one. The positive claim based on silence needs a clock. The shift and reflection test is applied separately by the auditor.

| Twelve-site input | Sign boundaries | First common light | First second-ring flash |
| --- | ---: | ---: | ---: |
| `000001011111` | 4 | None | None |
| `000001101111` | 4 | 3 | 38 |

At input both common sums are zero. The [twelve-site room](../wake/index.html#port) lets the reader exchange individual signs. In [all 924 cases](../wake/words12.csv) the common port agreed with the independent classification. The last required crossing was at six. A fixed linear rotation leaves every balanced preparation dark in this port. Delaying one optical lead by one contact makes all 372 protected words bright. A turn with parameter 10⁻¹² on one source site gives twelve false crossings.

We then kept the apparatus fixed on every even size from 4 to 20. The [first sweep](../wake/lengths.csv) and [two larger sizes](../wake/larger.csv) covered 250,950 words per pass order. Neither order had a wrong verdict. On four and six sites every tested input is protected, so those two sizes have no positive control. All the finite successes leave the converse of the symmetry argument unproved.

### A false silence that more time cannot repair

Start with a positive run. Alternate signs at the ends of six runs of lengths 260, 262, 268, 264, 270 and 272. They balance. Every length is distinct. A permutation reversing the sign of each site by a shift or mirror would have to match equal runs of opposite signs. It cannot.

Each point depends on sites at most two places away per contact. During the first 64 contacts the boundaries have disjoint regions of influence. Each boundary is on the same sublattice. The three rising fronts cancel the three falling ones. The uniform interiors balance too. The device concludes that a sign reversal exists.

We can say more about the specified detector. On the 1,596-site line, through contact 512 the largest fraction in the common port is 6.4743 × 10⁻⁷ or less in both orders. The remaining energies are below 1.435. Even if every site were perfectly aligned, the next tap could supply at most 1.435/128, less than the required 0.01596. Total motion can only decrease. **The detector has already lost the possibility of correction.** This bound uses the measured trajectory and the future energy inequality. It permits later light below the floor.

[Propagation argument](../wake/REACH.md) · [Lengths and both orders](../wake/horizon.csv) · [Sensitivity to a bad lead or a bad sign](../wake/optics.csv)

### A false arrival with nothing in flight

Take the actual two components of the common ray for 64 contacts. Send them down a guide with flight time eight. The second line is the quiet preparation above. At site zero mix the incoming field b with motion a by a reciprocal plate of power fraction f = 2⁻²⁰.

    a′ = √(1 − f) a + √f b
    b′ = √(1 − f) b − √f a

The second output is reflected and counted. At every other site supply a matched empty port. The ports operate even in darkness. The source threshold never triggers the receiver. The flash criterion uses the same absolute reference for cold and warm controls.

All 552 unprotected inputs made a flash between 34 and 40 in the warm ring. None of the 372 protected ones did. The warm ring radiated between 7.74 and 45.84 times the incident energy over 160 contacts on the bright trials. It had already cost twelve units to prepare. Its own residual motion pays the difference. Distribute the incident beam equally, use a cold line, or freeze the nonlinearity and none of those flashes cross the gate. [Cascades](../wake/cascade.csv) · [Selected signed flights](../wake/guide.csv)

Now leave the guide dark and disconnect the eleven unused ports. The remaining empty aperture alone wakes the receiver at 36. Restore the matched loads and turn a single site by 2 atan(10⁻⁶). It wakes at 37. In the original 160-contact window even a local turn with parameter 10⁻¹² makes all 372 protected inputs look bright at 73. Shortening the window to 40 after observing the ideal results helps with the smaller error. At 10⁻⁶ it gives 372 false arrivals and misses 24 genuine ones. [Perturbed receivers](../wake/jitter.csv)

There was also a mundane false positive in the first analysis. At zero dose a detector accepting equality with a relative floor reported light of exactly zero energy at contact one. We now require positive power too. The correction changes only the source report in five dark controls. The flashes at 36 and 37 remain.

## How much future buys a past?

Now give two quiet lines an [ordinary application](../../research/aether-wake/src/history/mod.rs). Its memory, frame clock, modulator, sign reference and gate are supplied. The only material state in each worker remains the ring. A fresh recipient has paid exactly the same preparation cost as the sender. Without that motion the incoming history cannot by itself pay for the service described here.

On a request the worker sends 1/32 of the energy at every site to a plate. An effect or cached reply requires at least 1/256 in the common output on that contact. The entire withdrawal leaves even on a rejection. There is no carried credit. A job is an application append or a reply authorized by this instrument. The host cost of doing arithmetic, storing results and operating the plate is outside the model.

The predecessor commits three distinct keys in order. The result for a new key is the low three bits of the sum of the proposal, key and previous result. A repeated key returns its old position and value. A lab witness keeps the effects independently. We use all 24 ordered triples of three distinct keys among four, each under two choices of old proposals. No successor knows the choice.

Each record has one framing bit and three entries of two key bits and three value bits. The sender transmits opposite signs for the two halves of each bit, yielding 32 wavefronts. Each front has magnitude 1/64 at each point. To launch one the sender taps 1/128 of its motion across the line. The common port must cover the 12/4,096 units in the front. Any excess escapes. The sender launches 0.09375 units in total in the full trials. It can subsequently grant 85 fresh requests. An otherwise identical sender allowed to remain quiet for those contacts grants 93.

The successor gets forty scheduled fronts including eight contacts of flight. It diverts one quarter of the incident energy to a detector. The remainder encounters the same reciprocal plates as before, one per site. In each of the 32 expected positions the reader also takes 1/256 of the motion. Reading a sign at pixel zero requires a common output of 1/4,096 or more and a detector signal above its own floor. The receiver pays on missing and malformed symbols too. A complete record with valid pairs, framing bit and distinct keys can populate the application ledger. There is no other inter-worker message.

We offer 128 fresh keys once each, even after rejections. A separate copy gets the same number of requests beginning with keys 3, 0, 1 and 2. Thus an old reply cannot be mistaken for a newly available unit of future service. The [protocol](../wake/INHERITANCE.md), [paired results](../wake/inherit.csv) and [contact traces](../wake/exposure.csv) specify the exposure.

| Recipient treatment | Exact records out of 48 | Fresh grants out of 128 | Loss against darkness |
| --- | ---: | ---: | ---: |
| Dark, reader off | 0 | 96 | 0 |
| Dark, reader attempting | 0 | 92 | 4 |
| Same sign across the front | 48 | 92 | 4 |
| Reversed at every other site | 48 | 92 | 4 |
| Last site reversed, reader off | 0 | 19–41 | 55–77 |
| Last site reversed, reading | 48 | 24–49 | 47–72 |

The three full, readable geometries reproduce every previous reply in its old position. Each lets the first fresh offer take position four. The aperture, incident energy, proposal sequence and digitized signs agree. The recipient’s actual debit depends on its current motion. Turning one site of the optical plate can consume most of the available future. Reading an evenly illuminated plate costs exactly as many fresh answers in these trials as trying to read the dark.

### The reader sometimes saves its own future

Against the same notched light received without digitization or reader debit, reading left fewer grants in 24 cases, the same in 10, and **more in 14**. We selected histories 25 and 37 after seeing the table. In the first, reading took the count from 29 to 24. In the second it took the count from 21 to 45. Counting only until the first rejection would miss later recoveries.

In history 37, the reader withdrew 0.308409 units. At the fork it had 2.311377 against the unread 2.619299. During the next 128 offers its bonds radiated 0.575766 against 0.808860. The paid trajectory sent 1.073089 in total to the common part of the job port against 0.729720. There is no refund for knowledge. Changing the trajectory changes what later work can reach the aperture.

We tried four ways to make that last statement fail.

* **Discard the reading.** Leave the withdrawals unchanged, with a sign price no trial can pay. No entry is installed. The motion at every receipt, every subsequent signed bond field, and every fresh permission agree exactly with those of the paid reader. Removing all application and audit state has the same mechanical effect.
* **Debit once at the end.** Remove the same product of fractional losses in a single withdrawal after reception. This need not remove the same absolute amount. The continuously loaded line has more later grants in 46 cases and fewer in two.
* **Match actual energy.** Attenuate the stronger line uniformly to the smaller final energy. This leaves the directions intact. The continuously loaded line again wins 46 comparisons and loses two. In history 37 it grants 45 against 23. A different ideal rearrangement into equal parallel motion at the paid final energy gives 92 in every case. The laboratory supplies these interventions.
* **Change the prices.** Removing the reader fraction and setting its gate to zero admits all records with the unread counts. A small positive 1/65,536 withdrawal at the ordinary gate admits none. Taking four times the ordinary reader fraction gives 35–70 grants. Spacing job offers eight contacts apart gives 2–17 on the notched path, still 92 on the two periodic ones.

[Interventions](../wake/withdrawals.csv) · [Every offer in the two selected histories](../wake/suffix.csv) · [Sensitivity](../wake/prices.csv)

### The price escapes a measurement of all pairs

Fix history zero. Vary all 2,048 binary phase plates that keep the read pixel unchanged. The entire ledger survives in every case. Later grants range from 10 to 92. Only the flat and alternating plates retain 92. They preserve the two-site pattern of the prepared line.

For signs sᵢ on a plate, match the number of inverted signs and every cyclic sum A(k) = Σ sᵢ sᵢ₊ₖ. Since the plate simply multiplies every wavefront, the corresponding spatial averages between different emission times also agree. Exclude all rotations, reflections and overall sign reversals of the same pattern. The widest gap on history zero is **20 against 53**. That selection is exploratory.

One could object that the motion distinguishes the two sets of alternating sites. We repeated the selection matching the means and every displacement sum for each parity independently. Two plates survived the stronger comparison with the following results.

| Plate, site zero last | Energy left | Common part | Grants |
| --- | ---: | ---: | ---: |
| `000011010110` | 2.280545 | 1.906137 | 51 |
| `001001011100` | 2.280330 | 1.904933 | 24 |

In the other 47 histories the first plate leaves more in 28, fewer in 12 and the same in seven. Reversing the passes reduces the first gap from 27 to one. Freezing the later rotation makes all 48 pairs give 92 on each side. These are matches on the incident fields. Equal final energy was a separate experiment. The material encounters local values that the two-point averages have discarded.

[Choice rule](../wake/FRINGES.md) · [Plate census](../wake/plates.csv) · [Selected pairs, other histories and controls](../wake/twins.csv)

## One bit with no application ledger

The previous worker kept its answers in a vector. Could any fact remain after we destroy that vector too?

Give the predecessor just two accepted proposals. It pays for one front per proposal, flat for key zero and notched for key one. Switch their order on a second run. The gap, energy at each populated contact and two shapes are identical across the pair. The reader leaves the quarter-power optical dump in place but never digitizes it, never pays the sign fee and keeps no symbol history. At the second arrival discard all remaining state except the **24 components of recipient motion**. No old light remains in flight.

A late observer knows the instant of the second receipt and the two candidate sequences. Report “uneven first” if a bond flash of at least 0.1% of the original quiet energy occurs in the next 16 contacts. The threshold is fixed before receipt. In the undisturbed preparation the test works for gaps **15 through 48**. At gaps 1 through 14 both orders give silence in the window. Of the 34 successful gaps, 18 had already permitted an earlier flash invisible to this observer. At gaps 15 through 30 there was no previous crossing.

The cold and fixed-rotation controls never give a positive verdict. Repeating the uneven front twice gives exactly the same positive gaps as sending it first. The observer identifies an early uneven arrival **only under the promise of one front of each kind**. A one-contact change of preparation age moves the lower edge from 15 to 11. The common clock and the start of observation are important parts of this result. [Every gap and control](../wake/ordering.csv)

Matching the two final energies leaves the interval unchanged. If the lab then gives every site the same intensity and preserves only the local directions, the interval becomes 18 through 48. Keeping the magnitudes and aligning the directions gives 16 through 48. Equalizing both removes every positive verdict. Both kinds of order can matter. [Redistributions](../wake/norms.csv)

At gap 24 the direction-only lines have 2.619706 units each. Before any jobs their first flashes are at 10 and 28. No earlier flash escaped. Even a device measuring the total energy at every individual site at the fork would have the same answer on both lines, to the precision of the redistribution. A device waiting for their light can distinguish them.

### The job changes the testimony

So far we let a copy wait in darkness and a different copy serve. Now [let the same piece do both](../wake/index.html#order). The observer watches ordinary bond radiation that was escaping anyway. The worker takes its own separate share on every offer. We fix a waiting time before the first offer. No observation changes the schedule.

At gap 16, for the actual motion at arrival, the two passive copies would first flash at 15 and 26. With work on the same trajectory the results change.

| Wait before service | First later flash, uneven first | Uneven last | Distinguishable by 16 | Grants, uneven first | Uneven last |
| ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 22 | None | No | 68 | 96 |
| 7 | 16 | 48 | Yes | 32 | 84 |
| 16 | 15 | 29 | Yes | 36 | 43 |

There are 128 offers at every delay. In this panel the count by contact 128 also agrees with the count at the end of all offers. Immediately serving the next request removes four of the originally successful gaps, 15 through 18. Waiting eleven contacts restores all four at the chosen gate. At gap 24 with only the directions retained, **immediate** service still leaves a visible flash at 12 for the early front and none in 128 for the late one. The same two pieces grant **33 and 96** offers. That difference of 63 survives matching every local initial intensity.

The [joint experiment](../wake/joint.csv) measures one possible price of keeping a past visible. At gap 16 waiting seven costs the early line 36 grants relative to immediate service. Waiting sixteen costs it 32. At a different gap the worker can answer more after a short wait. There is no single exchange rate between a remembered bit and an affordable effect.

## An old worker dies twice

Finally put [the sender and reader in different Rust processes](../../research/aether-wake/src/process/mod.rs). The parent records each paid application effect as a separate witness. It interrupts and reaps the sender. Only the 40 × 12 ternary pixels, including darkness at the appointed contacts, enter a fresh receiver. The [pipes](../../research/aether-wake/src/process/wire.rs) convey no result, identifier, position count, termination code or time of death to the reader. The experiment replays a schedule. There is no test of concurrent host timing or of external transaction durability.

For each geometry the interruption controls use history zero. Two geometries and 48 histories give 96 complete transmissions. Every one recovers the ordered book and previous replies even when the last eight wavefronts are still on their way at death. On history zero each interruption after 0 through 31 launches rejects the import. Starting from an empty book, the successor proceeds to execute the three old keys again. Rejecting a damaged record protects the book from partial installation. It cannot protect the effects from repetition.

A repeated sign breaks a pair. Swapping two entire entries leaves a valid book with two wrong ordinals. Swapping just the signs of the final pair leaves a valid book with an incorrect last result. That changes the next fresh result from 6 to 5. The application code checks shape. It has no independent witness of truth.

Consider the two deaths of the same sender in history zero.

| What the auditor saw | In flight | What the worker read | First effect on key 3 |
| --- | ---: | --- | --- |
| Three effects, all sent | 8 | (0,1), (1,0), (2,5) | Slot 4, result 6 |
| Also (3,2), never sent | 7 | (0,1), (1,0), (2,5) | Slot 4, result 6 |

The second sender spent motion on a fourth effect while the last fronts travelled. It never put the effect in light. The input and **entire successor transcript**, including recorded motions, readings, permissions and both suffixes, are byte-identical across the two deaths in each geometry. The second execution uses an occupied slot and disagrees with the old answer. The witness can say which history occurred. The recipient cannot.

The distinction between a delivered message and the effect that the application must account for also appears in Saltzer, Reed and Clark, [*End-to-End Arguments in System Design*, §3.3](https://pages.cs.wisc.edu/~pb/740/end-to-end.pdf#page=7). Here even the price of keeping a complete past has failed to buy news of an unsent event. [All 168 native trials](../wake/processes.csv)

## What is still supplied?

The alternating schedule, phase reference, optical plates, a clock with which to declare silence, the prepared quiet line, the key-to-light convention and the price of an effect all remain external. Some trials require a second copy to set a matched energy. The phase plate and the old ledger are ordinary devices. The local update knows nothing of them.

The next privilege is particularly conspicuous. We handed the late observer the very instant at which the past ended. If the observer must learn when to start watching from the same motion it hopes to read, how many of the 34 gaps can it still recognize?
