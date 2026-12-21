# Foam · Who saw the first flash?

Construction 10 · [Observatory 18](../foam/index.html) · [Previous construction](ETHER_SHOAL.md) · [Material law and sources](../foam/FIELD.md) · [Rust](../../research/aether-foam/src/lib.rs) · [Reproduce](../foam/README.md)

On the open line the first receiver lasted one contact. The next receiver was born sixteen sites away. In the interval there were seven occasions on which nobody could have seen the sheet, according to the sheet's own definition of a receiver.

The second receiver did something the first could not. It expelled a mass. It would have done the same thing if there had never been a first receiver.

## Remove the witness

[Shoal](ETHER_SHOAL.md) let its openings vanish. A counter stayed outside, remembered whether the last sample was dark and counted transitions into light. We took that memory away. The experimenter still possesses the records. An action on the sheet has no access to them.

We retained two travelling mechanical amplitudes per site and discarded the transmission aperture. A flash imparts pressure and exits. An overlap of the two motions can radiate. That brief conversion is what we call a receiver. Its even output measures a common motion and its odd output a difference, both weighted by overlap. One half of the radiation leaves. A load on the other half can use the available energy to eject a unit mass. Only mechanical motion continues to the next encounter. There is no particle or process whose survival defines the survival of this receiver.

This leaves considerable structure in place. A material law is available at every site even during darkness. The laboratory supplies two directions, a grid, a step, sources, a load and a threshold. [Field and ledger](../foam/FIELD.md) separates the historical motivation from those inventions. The [first protocol](../foam/PROTOCOL.md) preceded the runs. We wrote a second [prediction about two payments](../foam/OPERATION.md) after inspecting a single ring, and a [worker protocol](../foam/PROCESS.md) after the probe sweep. The fitted histories, fragment masks, grid study and final background controls are exploratory. The results below are deterministic calculations in this material.

## Seven contacts with no receiver

Put a flash of amplitude 4 at the origin of a 321-site open line. The two components travel two sites in opposite directions, then spread to their immediate neighbours. Each moves at least one site on every step. Neither can sit where it was produced. At contacts 1 through 7 their supports are disjoint. There is no radiating site anywhere, even at arbitrarily fine sensitivity. The mechanical energy at the end of contact 7 is still about 1.03124.

[Move a second identical flash](../foam/index.html#arrival) to +16 at contact 8. The arriving right component is 0.32752498. The left one is zero. This site has never been a receiver. Pressure now supplies both directions. The odd output is 0.16074500. Its square, 0.02583895, exceeds the cost 1/64. A unit mass leaves along the odd axis. The [first flash](../foam/pulses.csv) had an odd output of exactly zero.

| Change to the preparation | Odd energy at the test | Ejections there |
| --- | ---: | ---: |
| Omit either flash | 0 | 0 |
| Send both to the original site | 0 | 0 |
| Remove the old site at 4 | 0.025839 | 1 |
| Remove the future site's motion at every step through 7 | 0.025839 | 1 |
| Remove its arriving motion at 8 | 0 | 0 |
| Put only the right packet in a blank sheet at 4 | 0.025839 | 1 |
| Turn that packet around at 4 | 0 | 0 |

The first removal is a weak control. The old site is already empty. The second removes 0.021956 units of actual motion. What matters arrives **at** the encounter. The [timing sweep](../foam/timing.csv) moves the flash with the centre of the packet. It pays at separations 1 through 13. Only 3 through 13 meet our two-step extinction rule. At 13 and 14 the offers are 0.015710 and 0.014577. With no spreading the centre still pays at 32. At stride one the release can still happen, but the supports need never part. An effect alone cannot establish that every witness disappeared.

An off-centre flash presents another problem. Move it to +20 at 8. The immediate offer misses by three orders of magnitude. **A mass leaves +18 at 9**, in the dark. A laboratory looking only at the lamp would report a failed experiment. The [spatial record](../foam/atlas.csv) preserves the extra action.

### Was there really nobody there?

The baseline starts at exact rest. In a late [background control](../foam/background.csv) keep the same two flashes and add an initial uniform right-moving motion, two like or opposed components of equal magnitude, or a continuing optical leak. In the first three preparations no external light enters during the interval.

Across all **56 nonzero backgrounds**, no step from 1 to 7 has zero radiating support. Yet the mass at the test site still leaves in **54** cases. With a rightward bias of 2⁻⁴⁰ there are at least three radiating sites throughout, though the test site itself has never radiated. With a leak of amplitude 2⁻⁴⁰ all 321 sites radiate throughout that interval. The test's printed even and odd outputs still equal the cold-start record. A first visit to a site, global extinction and a job bought there are three different facts.

There is no noise floor in the definition. A very small residue changes a statement about existence discontinuously. It need hardly change the local output. [Compare the same flashes](../foam/index.html#histories) by choosing *Add a light leak*.

## Partition the past

At contact 4 the right packet spans nine sites, +4 through +12. Try each of the 512 subsets. Remove the others, book the removed energy and let the sheet continue. Then repeat all 512 trials with a sign reversal at each omitted site. The second experiment preserves the energy at every single site at the instant of intervention. [Turn individual sites over](../foam/index.html#remnants).

| Intervention | At least one later payment | Exact condition in this sweep |
| --- | ---: | --- |
| Delete | 192 / 512 | Keep +8 and at least one of +7 and +9 |
| Reverse | 128 / 512 | The signs at +7, +8 and +9 agree |

The centre alone offers 0.010126. Everything except the centre offers 0.003869. Keeping the centre and just one immediate neighbour offers 0.016728, enough to pay. The object of the experiment is the medium between those sites.

There is a simple calculation behind the [measured masks](../foam/fragments.csv). Let h be the nine coefficients of the fourth power of the three-point averaging kernel. Before the first return there is no conversion on the right packet. Its signed contribution at the new site is therefore

```text
r(16,8) = 1.6 √(1/2) Σⱼ hⱼ h₈₋ⱼ σⱼ
```

Here σ chooses 0 or +1 for removal and −1 or +1 for reversal. The predicted amplitude differs from the recorded one by at most 1.12 × 10⁻¹⁶. Adding these signed amplitudes precedes squaring. It matters how the surviving motion is arranged. The central three sites have no special role in the algorithm.

## Is this the second?

In a world that offers only a cold test or the prepared return, a local load can distinguish the two. Enlarge the set of possible pasts. Use the [four-flash series](../foam/histories.csv) at times 0, 8, 16 and 30 along the same path. The last three encounters follow 7, 3 and 5 contacts of global extinction. All three pay. A continuous moving exposure can pay four times within a single pulse. A mechanical preparation with no earlier light also suffices. It starts with 2.56 units in one right-moving component. The second flash has become the first.

[Compare the histories](../foam/index.html#histories) at the same site and time. In both columns below the test flash is +4 at +16 at contact 8. Each earlier lamp sits at twice its contact number. The sign chooses the incident face.

| Earlier illumination | Earlier radiating receptions at the lamps | Total optical input including test | Arriving r | Odd output |
| --- | ---: | ---: | ---: | ---: |
| +4 at 0 | 1 | 32 | 0.32752498052201323 | 0.16074499561704697 |
| +2 at 0, +2.929385121849431 at 3 | 2 | 28.581297 | 0.32752498052201323 | 0.16074499561704697 |
| −1.5602181968167164 at 0, +3.683167003859857 at 3 | 2 | 32 | 0.3275249805220133 | 0.16074499561704697 |
| +3.2468142626756604 at 0 with conversion disabled | 0 | 26.541803 | 0.32752498052201323 | 0.16074499561704697 |

In the first two rows both incoming components and the signed output coincide exactly on the recorded build. The equal-dose row agrees in light, with a last-digit difference in incoming motion. The fourth row changes the law during preparation. No lamp outside the causal region is needed.

### An equal-dose ambiguity in exact arithmetic

Set the first two amplitudes to −u and √(16 − u²) at 0 and 3, with 0 ≤ u ≤ 4. The incoming right component at the test varies continuously. At vanishing overlap the converted energy tends to zero, and recoil is disabled, so the payment threshold never changes that motion. At u = 0 the single packet spreads for just five steps. Its central coefficient is larger than after eight steps. At u = 4 the surviving right component has the opposite sign. Some interior u therefore matches the one-flash target. The second earlier drive must have produced a positive right component to reach that target. Its left component is positive too. Both earlier encounters radiated.

By step 5 the left wave from +6 is at most at +4 while the original right wave is at least at +5. The later right wave is farther ahead. The test follows three contacts of global extinction and sees zero incoming left motion. This gives an ambiguity in the **instantaneous local state**, including for a receiver granted both mechanical components. The rest of the sheet may distinguish the histories. The [driver](../../research/aether-foam/examples/breakers/arrival.rs) brackets a matching drive and records both endpoints.

### What became of Shoal?

Feed the [original four preparations](../foam/shoal.csv) through Shoal's vertical pilot. The external audit still counts 4, 3, 3, 4 starts. Image the transmitted vertical light onto the new sheet, concentrate its power at one site, or move the concentrated spot two sites per step. None of the twelve trials ejects a mass at Foam’s standard odd load cost. Even the largest moving-spot offer is below 8 × 10⁻⁸. Focusing on a fixed site gives zero odd offer. This is a failure of this coupling and price. The analogue optical records remain different.

## A receipt that works

Join 32 sites into a ring. Take both optical modes at a load costing 1/8. A single flash now pays for a mass at launch. Its load receives 2.56. Of that, 0.125 leaves as work and 2.435 returns as motion. The first receiver vanishes. During contacts 1 through 5 the ring has none. At 6 two mechanical tails meet at the far side, and receivers form there in the absence of light from outside. The first new **payment** occurs at 8. It would be a mistake to date the birth of this receiver by the payment.

| Original load | Jobs at 0 | Energy returned | Peak offer at 8 | Later jobs |
| --- | ---: | ---: | ---: | ---: |
| Disconnected at launch | 0 | 0 | 0.107032 | 0 |
| Connected, surplus dumped | 1 | 0 | 0.107032 | 0 |
| Connected, surplus returned | 1 | 2.435 | 0.157935 | 1 |

The [ring trace](../foam/ring.csv) also keeps the fully disconnected control and an open line. The [engine sweep](../foam/engines.csv) reconnects every subsequent load. For a fixed launch and known termination the later disturbance carries evidence of payment. Coupling it to the same kind of load turns that evidence into **another payment**. The apparatus lacks an operation meaning “take notice and do nothing”.

Until the next payment the unforced transport and radiative loss scale linearly with the amplitudes. The launch would leave 5.12 units before spreading without a return. For return fraction η the peak scales as

```text
P(η) = 0.10703175981127559 × (1 + 2.435 η / 5.12)
```

The predicted crossing is η ≈ 0.352991. The last failed setting in the [257-point sweep](../foam/gain.csv) is 90/256. The first successful one is 91/256. No light is injected a second time in this sweep. The second ejection returns about 0.032935. Energy losses eventually forbid a third in the standard ring. Across the larger geometry and load sweep some trials produce as many as 18 jobs from one drive by contact 96. In 92 of 552 rows the energy bound still permits later work. Every such row has spreading turned off.

### Ask the ring

Send in a probe at the antipode at 8. [An inquiry](../foam/index.html#recoil) compares independent runs. Each column below gives the energy offered to that load. One eighth buys a job.

| Earlier launch | No probe | Front +0.5 | Back −1 |
| --- | ---: | ---: | ---: |
| Disconnected | 0.107032 | **0.12655** | 0.037641 |
| Paid with return | **0.157935** | **0.18100** | 0.068699 |

A question can buy the first job after an unpaid launch. It can prevent the second after a paid one. The readout itself is an intervention. On an open line with −2.25 the load pays after an unpaid launch but stays below cost after a paid one. Stronger motion does not imply a stronger reply.

There is a more direct objection to calling this a receipt. At rest the initial kick has magnitude K(E) = 2pE/(1 + p²E). A paid launch of amplitude 4 retains 7.555 units before spreading. An unloaded drive retains K²/2. Choose K = √(2 × 7.555) and invert the pressure law. The result is an amplitude of about **4.53192885**. Both resting components receive the same signed kick. Matching the retained energy in this special case matches their values in real arithmetic.

The launches differ in energy, outgoing light and actual work. The [probe records](../foam/inquiry.csv) nevertheless agree at the test site for both signs, on the line and on the ring, at all 322 sampled settings. This includes both incoming components, the two signed optical modes, reflected energy and payment. See below for a difference outside the test site on the floating-point ring. A larger signal alone cannot certify who did what.

## Build something that needs the recoil

[Two lamps](../foam/index.html#meeting) flash once, 32 sites apart. Each can be connected to a load or left unconnected. All other sites have identical loads. No lamp receives a reply. No observer is assigned to the midpoint. When the motions meet, a third mass can leave from a place with no earlier job. It is useful here precisely because the earlier action could not keep its consequences local.

| Cost everywhere | Neither paid | Exactly one paid | Both paid | New job |
| ---: | ---: | ---: | ---: | --- |
| 1/8 | 0.107032 | **0.127551** | **0.157935** | Either payment suffices |
| 9/64 | 0.107032 | 0.127444 | **0.157608** | Both payments required |

Entries are measured peak offers outside the lamps. The [prediction](../foam/OPERATION.md) treated one unmatched return approximately. The largest discrepancy in that column was below 0.000044. The first weak collisions also change the arriving amplitudes. All [32 trials](../foam/meeting.csv) across four load combinations, four choices of incident faces and two prices produced the predicted number of jobs. No original lamp repeated an action. By contact 71 the remaining energy bounds forbid additional work in all 32. With both initial loads paid, like faces eject the central mass along the even axis and unlike faces along the odd axis. The one-payment case can mix axes.

Nothing in the material branches on a truth table. Both lamps **must still flash** even when their loads are disconnected. This is an OR or AND of completed launch effects only under that calibration. In the [margin trials](../foam/margins.csv), disabling recoil preserves the launch jobs and removes the extra one. Bringing the lamps to distance 20 can produce new work with both initial loads disconnected. Raising both amplitudes to 4.375 at distance 32 does the same at the higher price.

### The lattice participates

Let D be the distance and Δ the delay of the right flash. The centres meet at t = (D + 2Δ)/4. Without spreading, integer contacts can miss that intersection completely. In the [crossed trial](../foam/lattice.csv), D runs from 28 through 36 and Δ from 0 through 6. When both launches have paid, the zero-spread sheet produces a further job on the 18 integer intersections and none on the other 45. At those intersections even two unpaid drives can trigger it.

At standard spreading the higher-cost AND survives at **8 of 63** distance and delay pairs across all four load combinations. Delay one of the two sources by one step. At distance 32 the peak falls to 0.092378. Move the sources *closer* to 30 or *farther apart* to 34 and a third mass leaves again. At spreading 1/16 six pairs implement this AND, some away from integer centre intersections. At 1/4 none do. The host's sampling convention helps decide which past can act.

## A survivor without a predecessor's log

The [process experiment](../foam/index.html#survivor) runs 95 schedules with 222 child processes. A child receives its local illumination and connections, then only three mechanical samples from each live neighbour. The parent closes and reaps the old workers at a contact boundary. It records and charges for the discarded energy. The parent can audit every reply. The children cannot read that audit.

- **First light on a late worker.** On the open line, start the successor at 6. Only one exchange can cross the seam before the old worker exits at 7. At 8 the first light the new strip has ever received offers 0.016269, just enough to eject a mass. Start at 7 instead and it offers zero. The [records](../foam/processes.csv) contain no handoff when the two regions never coexist.
- **Two actors gone.** Start an empty middle strip at 2. Both original processes exit before 8. The central action still happens at 8 with no new light. The shorter overlap from 3 until just before 5 also suffices. Unlike the single-line flash, the middle was already radiating before the action.
- **A past without either job.** Substitute two calibrated stronger unpaid flashes at cost 9/64. The entire surviving mechanical state matches the two-paid history after each step. At all 48 live middle-strip contacts across the intact and interrupted schedules, the incoming seams, every signed optical output, mass velocities and local state match bit for bit. The first launches and their optical records are different.
- **A limit on equality.** For the one-eighth ring, differences survive the calibration in floating point. Maximum absolute differences over the recorded stronger-drive comparisons are 2.78 × 10⁻¹⁷ in the full state, 4.34 × 10⁻¹⁹ in the receiving state and 3.39 × 10⁻²¹ in the surrounding signed light. The ejection vectors still agree. Keeping the whole strip prevents us from reporting a false exact match.

These are barrier-driven local processes and clean exits. There is no experiment here with network partitions, failure detection, durable commits or a guarantee of executing a request exactly once. An ejected mass is an energy-accounted effect. A record showing it left belongs to the laboratory. We have so far let that mass leave the world.

## The next assumption

The material can make a witness for the present encounter. It can also bring a past job to bear on a new one. The hardest assumption to see is now the exit. We made work irreversible by letting its product depart forever, then asked the remaining movement to tell us whether the work happened.

What if the mass has to stay?
