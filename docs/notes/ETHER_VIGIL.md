# Vigil · Whose light was it?

**Construction 06 · Failure experiment** · [Open the two worlds](../vigil/index.html) · [Reproduce the records](../vigil/README.md) · [Original question](../vigil/PROTOCOL.md) · [Rust](../../research/aether-vigil/src/lib.rs)

We stopped the second body. We also tried leaving it alive and absorbing every returning ray of the first. On the second occasion the other body supplied the missing light.

The first body kept a physical sample of everything it sent. We examined that sample too. All 172,032 bytes agreed.

## An appointment we had made

In [Wake](ETHER_WAKE.md) a line of aether could say which of two disturbances had come first. The laboratory knew which light was the last. It made a copy at that instant and allowed sixteen more contacts for a reply. A dark interval could therefore carry a bit. Someone outside the line had agreed to finish counting.

We reproduced the old experiment before changing the material. On gaps 15 through 48 an early uneven front crossed the threshold inside that allowance and a late one missed it. Leaving the inlet connected and retrospectively drawing the same brackets on the live record gives the same 34 successes.

Now erase the brackets. In all 48 live early trials the first crossing occurs at contact 40. A single uneven front on its own also crosses at 40. At 18 spacings the first crossing occurs at or before the supposed end of the pair. Every late trial eventually shines too. The answer depended on the appointment. The [Wake control](../vigil/wake.csv) does not rule out a different instrument on the old motion.

## What we kept from the ether

Maxwell’s [*Ether*, p. 570](https://ether-wind.narod.ru/Maxwell_Britannica_Ether_1878/Maxwell_Britannica_Ether_1878.pdf#page=4) gives motion and distortion of the carrier a share in the energy of an undulation. [Dove](https://en.wikisource.org/wiki/Scientific_Memoirs/1/Experiments_on_the_Circular_Polarization_of_Light) describes the orbit resulting from two perpendicular vibrations with a quarter-period difference. [Stokes](https://www.cambridge.org/core/books/abs/mathematical-and-physical-papers/on-the-composition-and-resolution-of-streams-of-polarized-light-from-different-sources/A021426E1F3E9BD366E8E1F967FBE3CE) asks what survives the separation, alteration and reunion of streams of polarized light.

We borrowed the carrier, transverse motion and the experiment of separating and bringing light together. We supply a discrete law, dimensions, two sites, four components per site, an oriented analyser, a yield pressure and the exact geometry of every path. In particular the historical arguments do not supply our nonlinear rate or a mechanism that knows when a recollection would be appropriate. This experiment gives the word *recall* a small operational meaning. A motion is disturbed. It can later pay for a new directed light. Removing its earlier disturbance can remove that light.

Neither body knows a coordinate time. There is still a clock in the material. Motion advances on a local encounter even if the incident field vanishes. A body denied encounters cannot measure the length of the deprivation. The lab orders the encounters and numbers the resulting records. The kernels take no ordinals, endpoint tests, source names or start instructions. The distinction between an ordering supplied by the experiment and what a participant can infer is also important in [Lamport’s account of distributed time](https://lamport.azurewebsites.net/pubs/time-clocks.pdf#page=1).

## A body that is already listening

Write a field as two complex numbers H and V, each represented by two real quadratures. A unit horizontal front has H = 1, V = 0. Squared norm is energy. Two sites, near and far, begin at rest. An encounter uses a passive mix of fraction f.

    (x, y) → (√(1−f) x + √f y,  √(1−f) y − √f x)

1. Mix the near motion and the incident field with fraction 1/8. Export the reflection.
2. At each site rotate both complex components by 2 atan(1/20 + E/16), where E is that site’s energy now.
3. Mix near and far with fraction 1/64. Mix far with darkness at 1/32. Examine the exported tap.
4. Resolve the tap into (H + iV)/√2 and (H − iV)/√2. Call their power difference P. If H = a + ib and V = c + id, then P = 2(bc − ad). This is a signed circular-polarization measurement, up to the choice of convention for [Stokes V](https://phys.libretexts.org/Bookshelves/Optics/Physical_Optics_%28Tatum%29/04%3A_Stokes_Parameters_for_Describing_Polarized_Light/4.01%3A_Polarized_Light_and_the_Stokes_Parameters).
5. Release max(0, |P| − 1/4096) on the stronger arm, keeping its phase. Divert the remainder to the waste ports.

There is no test for the arrival of a second front. A pressure difference can act at once, late or repeatedly. The formal energy account is initial motion plus incident light equals remaining motion plus reflection, released light and waste. The tap has already paid for both outputs. The [full motion](../vigil/motion.csv) records it only once in the account. We make no claim about the engineering cost of a mechanical threshold with this exact response.

At equal phase, with unit inputs and the stipulated orientation, the positive arm is our candidate report of H followed by V. We charge the entire record against the guess. A delayed negative reply still counts. The finite [scan](../vigil/orders.csv) uses 320 encounters with the first front at 23. Its final motion in the live pair trials already contains less than the yield energy. Passive darkness cannot produce another reply.

| Reply to H then V | Spacings | Count |
| --- | --- | ---: |
| Positive only | 1–9 and 33–41 | 18 |
| Negative only | 21–28 and 43–54 | 20 |
| Both | 10–20 and 42 | 12 |
| Neither | 29–32 and 55–96 | 46 |

Exchanging the axes exchanges the arms. At spacing 16 the body spends eight contacts reporting one order and twelve reporting the other. At spacing 4 the first reply is one contact after the second front. A single axis, repeated identical axes, simultaneous in-phase H and V, and a body without site exchange stay silent in the controls.

### Where the second answer comes from

Remove the nonlinear part. Put a = √(7/8), b = √(31/32), c = √(63/64), s = 1/8 and θ = 2 atan(1/20). Apart from a common rotation the unforced site map is

    M = [ a·c      s  ]
        [−a·b·s   b·c ]

The real tap response has u₀ = 0, u₁ = s√(1/8 · 1/32) and uₙ = (a + b)c uₙ₋₁ − ab uₙ₋₂. At the nth encounter counting the second front as one, the predicted pressure for a gap g and second phase φ is

    Pₙ = 2 uₙ₊g uₙ sin(gθ − φ).

The first factor can change sign while the second front is already far in the past. The sine can also reverse the answer across spacings. The [linear control](../vigil/beats.csv) compares 485 histories, including phase errors, at every encounter. The largest pressure discrepancy was below 5.5 × 10⁻¹⁷. The full nonlinear rule changes which spacings work. The beats already suffice for a contradiction.

Rotating both fronts by the same phase changes no arm in the [phase scan](../vigil/phase_scan.csv). At sixteen equally spaced relative phases, both arrival orders together give 588 expected-only and 588 opposite-only records. More strongly, negating every V front commutes with the two-site dynamics and exchanges the circular arms. A reader that retains only times and powers inherits that ambiguity. Signed phases remain available in the full instrument.

### A past can pay

With a first amplitude of 4 and a second of 1/16 four contacts later, the second light carries 0.00390625. The first report is at contact 7, two contacts after that light arrived. The later reports carry 0.0043262170 in total. Either front by itself leaves the report ports dark. This exceeds even the entire second input. Only this setting and its axis exchange did so in the [1,440-row cost scan](../vigil/cost.csv). The first input carried 16 units.

There is a separate limit on timing. In 1,344 [paired histories](../vigil/prefixes.csv) we continued one member with a third front. We compared 113,760 contacts before that continuation, including both sites and all exported fields. In 576 pairs light was already paid out. In 148 of those, extending the history changed the final set of arms seen by the lab. For any finite local record, appending a future input leaves that record unchanged. No encounter can certify that a past is complete without a restriction on its possible continuations.

## The operation that survived

The two arms can serve a narrower purpose. Send a train of equal-phase unit H and V fronts. On a change of axis, route a single excursion to one side. On a repeat, spend nothing at either report port. An excursion is a maximal uninterrupted run on one arm. An external auditor reads the sequence of runs without knowing where letters fall. No decoding window is wired back into the instrument.

[All 256 eight-letter words](../vigil/strings.csv) worked at spacing 36. Their 896 changes produced 896 oriented excursions. Both constant words yielded the empty string. Multiplicity within a run of identical letters disappears. At spacing 24 all 896 changes gave the opposite arm under an auditor’s [letter boundaries](../vigil/words.csv), but 4,698 lit contacts also fell in repeated-letter intervals. Once the brackets were gone there were 1,304 excursions. Turning the labels around would not repair this.

A single [1,024-letter trial](../vigil/jitter.csv) with successive gaps drawn from 34–38 returned every one of its 491 changes. That apparent range is false. Send the history below, with each number measuring the separation of successive arrivals.

    H    34    H    34    H    38    H    34    V

The maximum pressure misses by 6.1362 × 10⁻⁷. The last pair alone gives seven bright contacts. At the other edge, H 35 H 39 V opens both arms. These [counterexamples](../vigil/edges.csv) cost five fronts and three fronts respectively. No failure label has to be supplied to either observer.

### An interval we could check

For the ideal real-valued rule at the stated settings, a body initially at rest accepts *any* succession of spacings from 35 through 38. The spacings are local index differences, hence 34–37 dark encounters between arrivals. The two possible fronts have a common fixed phase and unit amplitude. In this restricted experiment each change yields exactly one correctly oriented excursion, complete before another front can arrive. Repetitions give none. A final front needs no stop signal. This conclusion rests on a [computer-assisted enclosure](../../tools/vigil_bounds.rs), conditional on the arithmetic assumptions in that file.

The [first sweep](../vigil/cover.csv) used floating-point estimates. A failed enclosure can mean only that a chosen ball is inadequate. We then made a separate calculation with outward-rounded intervals using the rational turn law directly. It covers **motion**, including older inputs that are no longer among the four most recent letters.

* Begin just before an arrival. Label a ball by up to four preceding pairs of axis and spacing. Simulating that suffix from rest gives its centre, with a new rounding defect enclosed at every step. Use the same Euclidean radius 0.00085 at every centre. All eight possible transitions leave the oldest motion inside the new bound even when its label falls away.
* For a site norm bounded by A, write h = A²/16. The derivative of its turn differs from the local rotation by at most 4h. The latter differs from the zero-intensity rotation by at most 2h. For a current radius d, the nonlinear remainder in the difference map is at most 6hd. Propagate these remainders and the rounding defects by bounds on ‖Mᵏ‖. Also take the direct bound ‖M‖(1 + 4h)d plus defect. The inlet attenuation is a scalar on each site and commutes with each local derivative block. The common zero-intensity turn commutes with real site mixing.
* The tap equals −far/√31 after the split. Its pressure interval widens by at most (2‖far‖ + d)d/31 about the centre. Exclude the wrong arm everywhere. Require one contiguous interval of forced emission for a change, with at most one uncertain contact immediately on either edge. Require darkness from the earliest separator onward. Once even 1/32 of the remaining energy cannot pay the shutter, the rest of the unforced future is covered.
* Across 9,362 tests and 37,448 transitions including startup, the shifted radius stays below 0.000780. The distance to a forbidden threshold exceeds 0.0000145. This closes the induction. It gives no lower bound on the energy of every possible edge contact. It makes no promise about arbitrarily long binary64 trajectories, another background, drift of the source phase, or a change in the local contact rate relative to the arrivals.

There is still an externally restricted rhythm in the successful use of this body. A steady oblique field exposes the cost. At spacing 36 all 42 [steady-background trials](../vigil/background.csv) illuminated both arms after the second front. We kept the earlier light as well.

## Light with no spaces between letters

A second piece of aether is a spring with motions u and v. Start both at zero. Couple incoming light to u at 1/16, mix u and v and leak 1/32 from u. Two real perpendicular disturbances set the spring turning. No optical rhythm is prescribed after the launches. At each unforced encounter the signed area of the two real vectors is multiplied by √(15/16 · 31/32). Its sign is internal to the source and is never relayed to the receiver as a label.

The receiving body is the single aperture described below. At the reference setting, two amplitude-32 fronts separated by four source encounters, spring exchange 1/64, all seven schedules route only to the arm corresponding to the turn. With one source step per receiver step the incoming field is nonzero at all 384 contacts. The positive arm lights at contacts 8 through 48. With a pause in the source after encounter 8 there are two excursions. [See the orbits](../vigil/index.html#flow).

Across [1,960 trials](../vigil/spring.csv) with nonzero spring coupling and perpendicular H,V or V,H inputs, 772 light only the arm matching the measured area, 66 only the opposite, 144 both and 978 neither. A zero coupling can still give an answer to the initial change in illumination. All 1,176 same-axis controls remain silent. Calling this an absolute sense of rotation would confuse the spring with its image in the receiving material.

## Spending a piece of one’s own light

The [single-aperture body](../../research/aether-vigil/src/optics.rs) has to pay for comparison. The question has a relative in [Crapse and Sommer’s review of corollary discharge](https://pubmed.ncbi.nlm.nih.gov/18641666/). Our specimen actually divides a field. The subtraction is an optical null, as in the principle of [nulling interferometry](https://www.esa.int/ESA_Multimedia/Images/2002/03/How_nulling_interferometry_works). Nothing in the apparatus is assigned an identity for an arriving ray.

Each outward report S pays 1/4 of its power to a route home, 1/4 to an oriented load or another body, 1/8 to a reference and 3/8 to unused ports. A reference moves through thirteen cells inside A. It stores thirteen signed fields in flight, in addition to the eight real components of the moving sites. Remove this physical memory and we lose the comparison. The home path lies outside A. Let e be the arriving home field, r the local reference, x the external illumination and f the field delivered from B. All four symbols denote signed vectors. Only m crosses A’s inlet.

    m = (e + (x + f)/√2)/√2
    l = (m − r)/2 = (x + f)/4 + (e/√2 − r)/2

The sum leaves through a separate port. One half of the difference power feeds the original moving body. The other is absorbed by a load, with the same field l. A load action occurs at energy ≥ 1/131072. Nothing grants an exemption to the first two illuminations.

When the return and reference have the same delay and phase and the intended transfer ratio, r = e/√2. Even during overlap we recover (x + f)/4. This eliminates the contribution of the local return. It cannot split x from f or name a cause for either. On the [matched paths](../vigil/returns.csv) the largest error in that field for the five overlap and mirror families was below 4.5 × 10⁻¹⁶. A single missing cell already gives a measurable error without necessarily operating the load. A quarter turn of the otherwise intact home path with no peer gives sixteen extra actions at the reference dose. See the [path controls](../vigil/paths.csv).

### Two ways to leave no evidence

We drove A at encounters 1 and 5. Its first report was at 6. In one world B exited after two empty contacts. In another B received its own pair at 11 and 15, produced its first report at 16 and sent it over three cells. We absorbed A’s beam after its thirteen-cell journey. A’s first returning light and B’s first substitute reach the aperture at 19. The latter was generated independently. The property of the two preparations that makes this possible is their exact match in motion, orientation and attenuation.

With equal progress this replacement worked at all 50 tested spacings with nonzero foreign light out of 56. At a staggered pace we offset B’s launch by five more local encounters. The optical match still needs the arriving fields to line up during the relevant part of the run. It worked in 32 of the 50 active cases. Under the irregular schedule it worked in none. The paired outcome is an existence result. The bench deliberately supplies the match.

There is a second way to make A’s record agree. At spacing 25, compare a stopped B and an absorbed return with a living B whose light cancels the return at the mouth. For thirteen contacts two nonzero fields give zero at the inlet. Their energy goes to the complementary junction port. The kept reference alone powers six further load actions. In the other world no light reaches the junction from either path at these contacts. The reference pays for exactly the same six actions.

In both experiments we compare the full signed record at A, including reference cells, body, waste, load and exports. Even an auditor allowed to inspect all those channels agrees. The outside spare port, the connecting paths, and B’s body tell a different story. [Look from both sides](../vigil/index.html#aperture).

## What a process can be wrong about

We started [two children](../../research/aether-vigil/src/process.rs) before the first light in each of 64 trials. The host writes exactly four little-endian binary64 components on each encounter. A emits one action byte before the audit fields. We routed the actual replies, checked against an in-memory calculation. We killed and reaped 24 of the B children during the trials. A continued with the same open pipe. Nobody told it that a file had closed. All sixty-four [process records](../vigil/processes.csv) reproduced the in-memory table.

A host can watch its children exit. The instrument cannot. The lab serializes a chosen order of encounters and never uses elapsed wall time as evidence. A sender can run ahead of a receiver. Each new beam mixes equally with the preceding occupant of a single-mode cavity. The other combination is lost. A receiving encounter empties the cavity into a three-cell path. This is a particular finite channel, with no reliable queue.

At spacing 4, B’s first three reports are in flight when B exits after encounter 18. Two actions occur at A after the exit. If B is instead left waiting for input at precisely that point, A’s record agrees throughout. Withholding 37 encounters and then allowing B to proceed gives the first difference at A’s encounter 59. The travel time is part of the failure.

Loss of the return alone produces fourteen additional actions from a dead-peer preparation. Replacing that lost return with real light from B hides fourteen otherwise sufficient inputs. A separate mirror experiment sends A’s routed arm to B and returns the reflection from B’s inlet. At triple drive the reference schedule gives nineteen actions coinciding with that return. The causal path now runs from A through B. Independent light of the same shape need not have answered a question.

Neither silence, a bright load nor a cancelled inlet supplies a failure detector here. Identical local inputs and identical local motion entail identical next records by the update itself. Any rule using only such a prefix must make the same decision in the two worlds. A person who sees the private cables can distinguish the worlds. That person would be extra apparatus.

## Two observers in the same material

Finally [give B the entire instrument](../../research/aether-vigil/src/duet.rs). Connect each oriented load to the other’s cavity. Start B with just one horizontal disturbance. A receives V then H. No role or schedule survives inside the receivers. The open command accepts one contact on either side at a time. Stopping the input does nothing to the remaining motion.

For each of [1,568 settings](../vigil/duet.csv), absorb A’s route to B, omit B’s earlier light, do both, and independently absorb B’s route back to A. Preserve the schedule. Compare the whole run of 288 B contacts with its controls.

| Question asked by the laboratory | Settings |
| --- | ---: |
| Did B radiate when both histories were present while each single-input control stayed dark? | 283 |
| Did the energy B routed exceed the new light admitted to B’s inner body? | 19 |
| Did it exceed the entire new arrival before the aperture losses? | 0 |
| Did a return from B change the signed light sent by A? | 262 |
| Did it change which arm was illuminated at any A contact, counting darkness? | 39 |

For example, let B go first and give A two encounters per B encounter. Use spacing 1, A scale 2 and B scale 8. B’s only external front is at its first contact. B first reports at its fourteenth. The beam from A delivers 0.00363558. Of this, 0.000227224 reaches the moving sites’ inlet after the external and comparison splits. B sends 0.000541209 back. Its old motion has contributed. Counting the full arrival instead of the internal drive reverses the energy comparison.

In a different trial A moves first, the bodies progress equally, the spacing is 24 and the scales are 4 and 8. Light from B changes A’s signed report at contact 43. The open path gives A two additional negative-arm contacts at 85 and 88. [Close it again](../vigil/index.html#exchange) and both disappear.

A was listening to what came back. It was also composing the next thing to be heard.

## The next assumption

A’s reference survived every intervention inside a path of exactly thirteen cells. The world outside was allowed to change its length. The body was spared that inconvenience.

Let both paths be made of moving material. Can the two stay matched through their own interaction, and can an observer discover that a match has failed without another reference? The present evidence ends at that question.
