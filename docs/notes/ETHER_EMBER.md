# Ember · The light that remembered a loss

**Construction 03 · Failure experiment** · [Run the apparatus](../ember/README.md) · [Replay the measured light](../ember/index.html) · [Original questions](../ember/PROTOCOL.md) · [Rust](../../research/aether-ember/src/circuit.rs)

The first light reached A at contact 50. It could reach B only through A. A sufficiently insensitive instrument saw B first.

Both sources eventually ran out of work. The three pieces of aether they had illuminated stopped taking turns. In another part of the apparatus a body which had been still for most of their lives was shining. It had been placed where the two lights nearly cancelled.

We used that body to decide when a second process should take over a job.

## Take the lamp away

[Undertone](ETHER_UNDERTONE.md) left a question about a clock with two very different hands. An external sine wave came round every 30 contacts. The bright exit of a ring of three heated lines came back to a similar part of a much slower pattern in about 138,400. How much of this time belonged to the aether?

In Chapter I of his [Treatise on Light](https://www.gutenberg.org/files/14725/14725-h/14725-h.htm), Huygens imagined motion at luminous matter being communicated through another material. We allow a moving region of our aether itself to play both parts. A related experimental question comes from [Bennett, Schatz, Rockwood and Wiesenfeld's two clocks](https://schatzlab.gatech.edu/Library/Bennett2002.pdf). Which part of a coupling apparatus can let two oscillators acquire a common rhythm? [Measurements with delay-coupled lasers](https://www.sciencedirect.com/science/article/abs/pii/S003040180500564X) suggest examining detuning and the optical path separately.

The local rotation, active strain, finite work, plates, thresholds and service experiments below are our hypotheses and constructions. None of those sources supplies our numbers. There is no electromagnetic vacuum, claim about cognition or claim of a luminiferous medium in nature in this experiment.

### A source with no phase register

Keep Undertone's nearest-neighbour rotations of velocity and strain, local heat, thermal softening, diffusion, dissipation and cooling. Optical amplitude squared pays energy. In the passive material heat can soften a link but cannot restart it at rest. A pulse can ring a passive body for a while. A long-lived source has to pay for its losses.

Attach a finite store F of available work to the first link. Before its ordinary step allow existing strain e to draw

```text
W = min(F, g e² / (1 + e²/S))
F ← F − W
e ← sign(e) √(e² + W)
```

At exact rest the link takes nothing. The sign comes from the motion already there. The [work law](../../research/aether-ember/src/lib.rs) receives a single signed exposure. It has no period, phase, elapsed time, emission instruction or success criterion. We supply an active link and its initial budget. We have yet to derive the reservoir, its location or its ability to do work from passive aether.

Start with two sites, the shortest line that can carry strain. Set the cold link parameter to 0.078125, both face exchanges to 0.04, mechanical loss to 0.01, cooling to 1/64, thermal response to 12, diffusion to 1/8, g to 0.10 and S to 0.02. We deliberately chose the link near the old lamp's range. For the first calibration alone in darkness use one endpoint velocity of 0.01 and F = 64.

The [single-body record](../ember/solo.csv) gives 0.032668 cycles per contact in the third 4,096-contact window. Changing the link to 0.07 or 0.09 gives 0.029227 or 0.037678. Disabling thermal softening gives 0.034841. A third site gives 0.040190. At the original link the last debit is at 123,494, the last far-face reading above 10⁻⁷ at 123,754. A passive copy clears the same floor for the last time at 76. A severed link never lights the other face. Reversing the initial velocity reverses the field while preserving the energy record.

A single kick still supplies an orientation and a beginning. We will take it away from both emitters.

## Can two lights put one another out of time?

Give two [separate lines](../../research/aether-ember/src/duet.rs) a path from the near face of each to the near face of the other. Read only their far faces. There is a prompt reflection in the exchange path. A detector at the other end of a line has to wait for motion through the material. The far faces are open to darkness and feed no signal into the pair in this test.

Use 1,024 laboratory units per nominal contact. The local widths are 1,024 and 1,031. B begins 353 units late. Its link is 2% stronger. The laboratory orders events and carries light. Each site advances on completion of its own exposure. Light emitted at that boundary occupies the next local interval delayed by its path. A packet of amplitude a and width h contributes a field a/√h. The receiving site integrates its own interval of width k and takes the area divided by √k. The remaining energy in the exposure leaves the experiment. The squared projection cannot exceed the incident energy. A [guide](../../research/aether-ember/src/transport.rs) consumes each part of a pulse once.

No shared tick or time value reaches either source. The transport still has a common chronology, chosen distances and a local rate law. This is a removal of shared **oscillator phase and sampling ticks**. The construction cannot establish the emergence of time itself.

### Credit the optical contact only after removing it

At each positive A crossing interpolate the unwrapped number of B turns between adjacent B crossings. Subtract the A index. A full lost turn must stay lost. Over the last half of 32,768 nominal contacts require a range of at most 1/8 turn, at least 100 complete turns and power above 10⁻⁷ in **each** of the two final quarters. Require at least two turns of drift in a disconnected twin. Implementing 100 complete turns takes 101 crossings. Tightening that boundary left the recorded classifications unchanged.

Of [378 settings](../ember/pairs.csv), 128 had bounded visible differences and 100 earned credit against their disconnected controls. These are deterministic points on a chosen grid, including repetitions at zero transmission. They are not estimates of a probability.

| Path in the [selected pair](../ember/controls.csv) | A cycles/contact | B cycles/contact | Span of B − A in turns |
|---|---:|---:|---:|
| No light exchanged | 0.032668 | 0.033102 | 7.09720 |
| Field transmission 1/2, flight 12 | 0.031637 | 0.031637 | 0.0000843 |
| One way from A | 0.032668 | 0.032668 | 0.000104 |
| Same flight, transmission 0.9 | 0.030184 | 0.030850 | 11.9256 |
| Independent local jitter up to 12 units | 0.031637 | 0.031637 | 0.01746 |
| Independent local jitter up to 120 units | 0.031650 | 0.031650 | 0.15014 |

Both members of the selected pair slowed below their separate frequencies. Their difference stayed between 0.514825 and 0.514910 turns. Reversing **both** path signs moved the difference near 0.0148. Scrambling the signs destroyed the lock. The rough-jitter pair would have looked remarkably good on mean frequency alone.

[Cut the paths](../ember/trajectory.csv) at 8,192 and reopen them at 16,384. The difference settles near 4.515 turns. There is a recovery of relative orientation and a loss of the count. The full final-half test correctly fails during this return. Its final quarter alone spans 0.0000857 turn. An alternative scheduler advanced a source for up to 28 contacts whenever no unknown input could yet arrive. Reversing the first site and rescaling the fixed time unit by four gave [no differing far-face samples](../ember/schedules.csv) across the 16 comparisons. This tests causal ordering, with finite flight and the same calendars.

### Let the medium start the pair

Give neither source a kick. Put velocity 0.25 at one end of a passive line of 2, 12 or 29 sites. It spends its own motion. Split its escaping light, with one branch delayed by three nominal contacts and the other by 1 to 90. A balanced inlet mixes the two arriving fields at each source. We compensate for its attenuation on the exchange path to retain a net field transmission of 1/2. The rejected port carries away the difference. The patch is never switched off.

All [48 two-inlet cases with motion](../ember/birth.csv) earned credit, including both signs. These include sign mirrors. The energy from the patch during the final half was below 2 × 10⁻¹²¹. With only A exposed, contact still gave two visible, relatively bounded far faces in all six moving cases. With the path removed B stayed still. A two-bright drift test would be meaningless there. With no initial motion anywhere, even 128 units of available work bought no light.

## The older clock

Repeat the old two-flash histories with gaps (1, 2, 2), then 65,536 contacts of illumination before closure. The passive lines have 12 sites, mechanical loss 1/64, thermal retention 4095/4096 and face exchange 1/4. The three guides have flight 12 and field transmission 1/4. Each rejected beam leads to a separate outlet. At width 240 the [control](../ember/orbits.csv) reproduced the three powers and the leader in all 4,096 [old windows](../undertone/orbit.csv). The old periodic lamp appears only in the labeled historical controls.

Use three autonomous sources first, one illuminating each line. Their near faces send half the field around a directed circuit of their own. Their local widths are 1,024, 1,031 and 1,013. In the long mixed run, **the leader never changed** before the first source spent its last work. Starting cold gave 413 changes in 240-contact bins and none in 721-contact bins. The longest run of the same visible leader at width 240 lasted 480 contacts.

The near-opposition of the pair suggested another way to build a lamp. Mix the two far outputs a and b once, on a lossless plate.

```text
difference u = (a − b) / √2       sum v = (a + b) / √2
u² + v² = a² + b²
```

In the original pair the two mean powers were 0.00060356 and 0.0000015614. Send u through an equal three-way splitter. Set v aside. The single shared field and the symmetric splitter are deliberate engineering choices.

We tried to fit an existing resonator. Among [101 link multipliers](../ember/tuning.csv) the closest measured difference frequency to 1/30 was 0.03332534 at 1.056. Send a fraction 0.8201444611715 of the field into the splitter to match the old input power. Retain the other fraction in the export account. This is a one-time selection using a laboratory target. No oscillator is given the old period or any part of its waveform. The choice is frozen through the run.

| Preparation and supply | Contacts from closure to first loss | Changes at widths 240 / 479 / 721 |
|---|---:|---:|
| Supplied historical wave | 983,040 | 43 / 43 / 43 |
| Three sources, long mixed test | 1,376,871 | 0 / 0 / 0 |
| Three sources, cold short test | 140,082 | 413 / 170 / 0 |
| Two sources, matched, mixed | 1,145,824 | 49 / 49 / 49 |
| Matched, all gaps equal | 1,145,824 | 0 / 0 / 0 |
| Matched links, full difference field | 1,145,824 | 0 / 0 / 0 |
| Original links, full difference field | 1,150,681 | 9 / 9 / 9 |
| Matched, field reduced by 1% | 1,145,824 | 43 / 43 / 43 |
| Matched, field increased by 1% | 1,145,824 | 55 / 55 / 55 |

The [three-source](../ember/stays.csv) and [two-source](../ember/joint_stays.csv) intervals have different lengths. Compare their patterns with care. In the [matched record](../ember/joint_orbits.csv) the last sixteen intervals between starts of leads six changes apart were 140,160 or 140,400 contacts at width 240. A short stay and a long one alternated. A mere count of returns to the same outlet can treat short and long stays as equivalent. The observed regularity has a finite horizon.

### A little light after death

In that matched run B spent its last work during nominal contact 1,211,360 and A at 1,291,107. We advanced both bodies, every queued pulse and every line throughout. The last combined illumination above 10⁻⁷ arrived 267 contacts after A's last debit. The last ring output above it was at **+310**. By **+485** even the energy of *all* moving coordinates and *all* light in flight together was below that floor. See the [debit record](../ember/joint_triples.csv) and [late probes](../ember/joint_tail.csv). No run of either ring series completed a sustained three-leader return after the last debit. The supplied-wave control also died when the lamp was withdrawn with all guides intact.

There is a reason to stop looking for a bright perpetual clock under these rules. The paired sources here feed only the passive ring. Once their work runs out, all remaining motional and optical energy can only be conserved, dissipated or exported. Heat changes angles of rotations that preserve squared length. Heat has no path back to motion. A bound on total future escaping light can therefore be much stronger than a long string of dark samples. It excludes a bright return at the stated threshold. It does not assign a last nonzero real amplitude.

For an isolated passive ring a stronger estimate is possible. Let M and G be mechanical and travelling energy, A the energy arriving from guides and O the energy launched into them. Let δ = 1/64 be the loss and t = 1/4 the field transmission. With darkness at the external ports,

```text
M' = (1 − δ)(M + t² A − O)
G' = G − A + O
E − E' = δ M'/(1 − δ) + (1 − t²) A,        E = M + G .
```

Over thirteen contacts the first loss includes M₁ with coefficient 1/63. All light in G₁ arrives during the next twelve contacts, paying at least 15/16. The total loss is therefore at least E₁/63 and hence at least E₁₃/63. It follows that E₁₃ ≤ (63/64) E₀. This bound belongs to the isolated dark ring. It cannot be used to discard residual illumination from a spent emitter, a probe or a charged witness. The general ledger above includes those tails where applicable.

### A position without a ticking clock

At +4,096 the matched passive lines still held 0.028872 heat units. An equal flash altered their far record relative to a cold twin. That could tell us as little as the fact that the ring had once been hot. We asked it which exit had been brightest at the **first** exhaustion.

We measured each source's independent work consumption during a calibration of the coupled pair. We allocated work to bring their lifetimes together, using only the open-interval mean rates. The last two debits fell 1 to 11 nominal contacts apart. With the same initial work on the two links the separation was 20,717 to 39,742. All 24 design lifetimes and the six possible decoding rules were fixed [before this trial](../ember/DIAL.md).

On a discarded copy, apply one amplitude of 0.1 to each passive inlet after both sources expire. Read only the three integrated outlet energies over 512 contacts. Twelve close-lifetime cases at +4,096 selected the next outlet in cyclic order after the brightest probe return, with 9 correct. We froze that rule. All remaining mobile stock before any question was below 4.3 × 10⁻²².

| Delay after last debit | Close lifetimes, correct of 12 | Same work, correct of 12 | Abstentions, close / same |
|---|---:|---:|---:|
| 2,048 | 8 | 2 | 0 / 6 |
| 4,096 | 8 | 1 | 0 / 9 |
| 8,192 | 10 | 0 | 0 / 12 |
| 16,384 | 8 | 0 | 0 / 12 |
| 32,768 | 3 | 0 | 6 / 12 |

The remaining twelve previous positions were evenly split among three exits in each series. A constant answer gets four. The [complete table](../ember/dial.csv) includes symmetric preparations with no old winner. The delays reuse copies of the same trajectories. The twelve later lifetimes are a deterministic test, with no claim of statistical independence or a universal decoding rate. The probe supplies new energy. A thermal imprint can survive the end of the light that was turning the hand.

## Build with the other half of the plate

The sum v had gone unused. Put a still line there with sixteen units of work. Keep it connected from the beginning. There is no instruction to arm it when the sources settle. A body with the original gain can light up on the approach to cancellation. It may finish spending before either parent dies.

We added a smooth material hypothesis to that body. Multiply the requested work, before capping it by F, by e²/(e² + b). Leave the old formula intact for b = 0. Small fluctuations now draw much less work. A collecting load takes the far-face light, retaining 255/256 of its old energy at each contact. It feeds nothing back. An operational reader calls it lit at 0.01. We kept the detector outside the evolution law.

Close both exchange paths during [4096, 6144), then restore them. Leave v available to the receiver until 12,288. Finally give it darkness for 4,096 contacts. Eight of [120 material settings](../ember/barrier.csv) passed the [selection test](../ember/DEVICE.md). At the selected link multiplier 1.056, g = 0.1 and b = 0.001 the unperturbed receiver radiated 0.00000877 from the far face in this last interval. Its interrupted twin radiated 0.419875, spending 1.24906 of its own work.

One of our tests expected a single donor to start the receiver. It failed. The donor supplied 0.649864 energy and the load was lit just before withdrawal. The far output in the last 2,048 contacts of darkness was only 2.67 × 10⁻³⁰. Raising the donor link by 5.6% and sending **half** the field supplied only 0.162389. The corresponding late output was 0.208983. The distinction held across [32 successive withdrawal times](../ember/donor.csv) per setting. A lamp can look lit by borrowed light, and more incident energy need not buy a longer memory.

With the two original active bodies connected permanently to the tuned apparatus, a third body can begin shining when one of the pair expires. In [99 variations](../ember/charges.csv) we altered the starting work to move their deaths together. In each of three groups the central seven of 33 offsets left no lit load. The longest of those separations was about 146 nominal contacts. The shortest among the lit group was about 194. The grid does not resolve the boundary between them. Too little time alone meant too little light to light the witness. The new bright body ran near 0.03544 turns per contact after depletion. It had acquired its own rhythm.

## The circuit that can start itself

Remove the distant patch. Let passive outlet zero feed a delayed path back to the first emitter. Inside the [final Rust apparatus](../../research/aether-ember/src/circuit.rs) **only one site starts in motion**, the first site of passive line zero, with velocity 0.25. Both source bodies and the witness are still. They carry 64, 64 and 16 work units. All initial heat and strain are zero. All paths are present from birth. There are no gap flashes, release of a shutter, threshold to start emission or open preparation in this run.

```text
                   ←──── signed exchange, flight 12 ────→
                A                                          B
                ↑       free face ↘       ↙ free face
                │                    plate
        return  │                   ↙     ↘
         h=1/32 │           difference     sum
                │               ↓           ↓
                │       equal splitter    witness → absorbing load
                │             ↙ ↓ ↘
                └─────── 0  →  1  →  2
                         ↑___________|
```

At A mix a field fraction h of the delayed return with √(1 − h²) times the incoming exchange field. The orthogonal field escapes. A transit of 12 nominal contacts, finite local exposure and the other delays still apply. The returned port can be inspected in the ledger. Its energy is charged once. An independent user cannot also take it out.

| Measured event in the [base circuit](../ember/circuit.csv) | A | B |
|---|---:|---:|
| First nonzero incident field | 50 | 62.7686 |
| First nonzero escaping field at far face | 51 | 63.7754 |
| First far energy greater than 10⁻⁷ | 513 | 498.7285 |
| Last work debit | 92,321 | 86,971.8398 |

At 10⁻⁹ the first detectable A still precedes B. At 10⁻⁸ through 10⁻⁴ the [order reverses](../ember/onset.csv). The near port can relay a reflection long before the corresponding far port looks bright. The optical path from A to B remains causal.

In the early test interval the unwrapped difference spans 0.005838 turn. Of 49 return settings 39 show bounded visible differences. With no return, neither source starts. Without exchange there is no source B to time. We cannot give the closed circuit the same disconnected-twin credit as the earlier pair. Reducing the initial velocity ten thousand times still starts both sources. The count of leading outlet changes before the first loss drops from five to zero. With larger timing jitter the difference spans 0.148 turn and misses the test.

The witness first lights at 87,246, just after B spends its last work. A spends its last at 92,321. The load is last lit at 136,483. For the interval beginning 1,024 contacts after A's last debit, the sum port delivers only 1.11 × 10⁻¹⁵. The witness spends 13.0007 units and radiates 4.37287 at its far face. The energy to do that was already there at birth.

[Repeat with an early cut](../ember/feedback.csv). The witness lights at 4,537. It has used up all its work by 57,759. It is last lit at 58,012. Neither parent has died yet. After the later of their deaths plus 1,024 contacts it radiates 8.47 × 10⁻¹⁵. **Remembering the first loss spent the capacity to record the second.**

## Put the failure back

A service may treat an absence of light as a reason to take over. [Chandra and Toueg](https://ecommons.cornell.edu/entities/publication/7948ff49-7263-49f8-a29b-d062e7cbb240) distinguish accuracy from completeness in failure detection. In this experiment even the ability to continue taking observations depends on the material.

We gave a primary A and a standby B one logical ticket at a time. Each runs in its own [Rust child process](../../research/aether-ember/src/service/worker.rs), with a local set of already spent tickets for each policy. An immediate retry has to be idempotent in each process. An independent lab command can offer a ticket. It cannot set either optical decision. There is no external fencing or consensus. OS pipes carry exact signed fields. The parent schedules contact completions in simulated time. It kills and reaps A in the crash tests. It never converts A's EOF into a signal to B. During a pause it withholds contacts and service requests from the live A, then resumes the same child. A paused application with a live emitter is a separate intervention.

The **turn reader** arms on the first incoming exchange energy above 10⁻⁷, resets on fresh light and counts three upward crossings of its own far face with sufficient motion during silence. The **glow reader** trusts its load at or above 0.01. It has two additional tap paths. In these runs the plate is clocked with B. In the [open series](../ember/services.csv) the two sources start with small kicks and the difference beam escapes. In the [closed series](../ember/closed.csv) the ring returns light to A and contains the sole initial motion. No one sends the children a number representing laboratory time.

Here are fresh tickets at 2,048, 4,160, 5,632 and 8,192 in the closed series. Each digit gives the number of processes that committed that ticket. A normal response is 1.

| Intervention at 4,096 unless specified | Three quiet turns | Lit load |
|---|---:|---:|
| Healthy | 1111 | 1111 |
| Kill A | 1011 | 1011 |
| Block all outgoing A light, leave both services alive | 1122 | 1122 |
| Pause A until 6,144 | 1011 | 1012 |
| Stop A's application only until 6,144 | 1001 | 1001 |
| Close A's tap only until 6,144 | 1111 | 1122 |
| Kill A before any emission | 0000 | 0000 |

All **8,136** standby exposures agree bit for bit between death and the live primary behind a shutter. This includes in-flight light arriving after death, both inputs, local outputs, counters, remaining work and decisions. The ticket at 5,632 is spent once after death and twice behind the shutter. An identical record constrains any deterministic rule with these same observations and initial state. It says nothing about protocols allowed an independent witness of actual work. With the application alone paused, the evidence instead agrees with health for the entire run and two requests are lost.

Before the first emission there is another distinction. In the open series B has a kick. The witness accepts all four requests when A never shines. In the closed series B has no kick and A was the only way for the ring to reach it. There is nobody left to start the observer that would discover the failure.

### The cost of having asked before

In two new histories kill A at 70,000. In one history close only A's tap from 4,096 to 6,144. At the ticket offered at 71,024, [without return](../ember/second.csv), every exchange exposure matches. Even the last **64,438** dark inputs agree exactly. The fresh witness has 15.500 work units left and accepts the ticket. The other has zero and declines it. Both turn readers accept.

Now [return the difference light](../ember/late.csv). The first differing exchange input arrives at 4,122.331. Through the same ticket 65,444 exchange readings differ, with a maximum absolute field difference of 0.01517. The resulting claims are the same as in the open comparison. Closing a tap has changed which past the sources themselves lived through. The two histories no longer have identical optical inputs. The previous argument from equal inputs cannot simply be carried across.

## Return to the job the lamp used to do

After building the circuit we returned to [Undertone's original transfer](../undertone/RETURN.md). Let the former parent with gap 1 or 2 drive a child. Keep the old external intervals of 65,536 contacts for illumination, connection and independent reading. Keep field transmission 1/4, a 12-contact parent path for one line and 13 for the two-arm experiment. Here each upstream source spends from 192 work units. During the two-body test its partner supplies the child's lamp. A laboratory switch still decides when to remove the parent.

The [old controls](../ember/handoff.csv) reproduce both late child fractions, 0.780738 and 0.043135, and both two-arm contrasts, +0.895287 and −0.895287. In the original untuned pair both one-line parents instead reflect about 0.862. The old distinction has already been lost before transfer. In the matched pair the parents reflect about 0.061 and 0.766. With no extra flight both children reflect about 0.741. Reversing the second tap alone brings the second child down to 0.096. No work in the two sources has changed.

Add [0 to 29 contacts](../ember/tap_delay.csv) to the second tap's path. The single-line inversion passes for 9 through 21. In the two-arm trial the original contrast margin of 0.5 gives twelve inversions (11 through 22), twelve preservations (0 through 7 and 26 through 29), and six unresolved cases. The much stricter 0.8 margin we chose for [the follow-up](../ember/HANDOFF.md) accepts none of the thirty. The strong child readings cluster near magnitude 0.772. We kept both decision rules. Losing a threshold can be a property of an instrument. Losing the original transfer would be a different claim.

The pair can acquire a rhythm. It cannot choose the optical length that gives an old machine the meaning we wanted. This was a single transfer. Its outcome does not certify a chain of 32.

## What is left

The slow clock needs power. A glimpse of its former position can outlast it. A new emitter can spend its own stored energy to sustain a record of the loss. These are three different answers to the question of whether time survived.

The remaining gifts include the topology, finite flights, local update rates, prescribed reservoirs and their constitutive law. The split is tuned. The optical fields are scalar. The constitutive model and the experimenter's finite windows restrict every numerical conclusion here. The strongest next challenge is to let one region charge another through those same ports, including the price of that charging. How many observations can a world afford if nobody is born with a full store?
