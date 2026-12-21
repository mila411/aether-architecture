# Accord · Both paths move

[Observatory 15](../accord/index.html) · [Tables and commands](../accord/README.md) · [Construction 06](ETHER_VIGIL.md) · [First protocol](../accord/PROTOCOL.md)

The receiver acted 827 times when neither a prompt nor a peer's beam was present. The other process had died at its second encounter. It had never emitted.

We moved a splitter to the other end of a piece of material. All 827 actions disappeared.

## What was left out of the last instrument

Vigil sent part of a report away and kept a sample. After thirteen contacts the sample arrived exactly as sent. All the uncertainty was on the way home. A small piece of the world had been exempted from its own history.

This time a beam changes the optical thickness and the duration of the tail left by the next beam. Do this on the inside as well as on the outside. There are three different questions.

1. Can a pair that has lived through two different histories recover a common response?
2. Can a body tell that the comparison itself has changed?
3. If the comparison can change, what can that change record?

The laboratory sees both paths. A narrow observer receives their signed difference and has access to its own subsequent motion. We also move the boundary to include the whole instrument. Conclusions depend on this choice.

## A local law for an optical path

[Maxwell's Treatise, article 792](https://en.wikisource.org/wiki/A_Treatise_on_Electricity_and_Magnetism/Part_IV/Chapter_XX) associates a propagating wave with a pressure in its direction of travel. The modern [review of cavity optomechanics by Aspelmeyer, Kippenberg and Marquardt](https://arxiv.org/abs/1303.0733) describes the mutual coupling of optical and mechanical motion. [Zhang and colleagues](https://arxiv.org/abs/1112.3636) report two micromechanical oscillators coupled by light. These are motivations for allowing the light to move what compares it.

Everything quantitative below is a constitutive choice for this digital aether. In particular, no cited work supplies our collision, its constants, the hybrid wiring or the action threshold. We make no claim about a light-bearing substance in nature.

A [section](../../research/aether-accord/src/lib.rs) contains an unwrapped displacement $q$, momentum $p$ and a circulating field $h$. Light is a pair of complex amplitudes, one per polarization. Squared norm is energy. The mechanical energy is $p^2$ in these units. A displacement at rest costs no potential energy. There is no preferred $q$ to which an unused path must return.

For each incident field $x$ of energy $E$, define

$$
c=\frac{1-\lambda^2 E}{1+\lambda^2 E}, \qquad
k=\frac{2\lambda}{1+\lambda^2 E}.
$$

Use the incoming momentum on both right-hand sides.

$$
x'=(c-kp)x, \qquad p' = cp+kE .
$$

The identity $c^2+k^2 E=1$ gives $\lVert x'\rVert^2+(p')^2=E+p^2$. A weak beam hitting a stationary path contributes momentum approximately $2\lambda E$. A moving path can do work on light. Both signs of a field supply the same pressure. An empty input cannot radiate momentum away by this rule alone.

The returning side beam acts first with $\lambda=1/64$. Its remaining light leaves the apparatus. The signal acts second with $\lambda=1/256$. With the old position, let

$$
\kappa(q)=\frac14+\frac18\cos(q/2),\qquad
a=\sqrt{1-\kappa},\qquad b=\sqrt{\kappa}.
$$

The optical update is

$$
y=e^{iq}(a x'+b h), \qquad h'=a h-b x'.
$$

Advance $q$ by the momentum after both collisions. Retain three quarters of that momentum. The other $7/16$ of the kinetic energy goes to a heat sink. The sink never shines back in this model. We have borrowed a direction, an order for the two collisions, a fixed damping law and an opportunity for each local movement. Conservation here concerns energy. The supports and the sink are outside any momentum budget.

### Why a tone is a poor ruler

Hold the coefficients fixed and examine the weak-signal law before the phase turn. Its impulse response from $x'$ is $a$ at contact zero and $-\kappa a^{j-1}$ at every $j\ge1$. The sum is $-1$ for every permitted coupling. Even the first moment of the squared impulse response is always one. The tail's shape still changes. In particular, changing the decay of the tail need not move the first front.

[Give one arm a single paid pulse](../accord/aliases.csv). Initially at rest, with the side input cut, its limiting displacement in darkness is $8\lambda E/(1+\lambda^2 E)$. Choose the dose for one turn. The two couplings are now 1/8 and 3/8. The difference fraction under a weak sustained tone is about $1.95\times10^{-30}$. A weak impulse puts **4.027%** in that exit. A second turn restores both optical coefficients. In exact arithmetic $q$ and $q+4\pi$ with the same remaining state are optically equivalent under any further common input. One turn and two turns are different ambiguities.

## What moves the pair together

Split each output in half by power. Send the measured halves through a balanced combiner. Call the other two fields $u,v$. The [side circuit](../../research/aether-accord/src/circuit.rs) sends

$$
(v+i u)/\sqrt{2}\quad\hbox{and}\quad(u+i v)/\sqrt{2}
$$

back to sections one and two, respectively. Each travels two cells in the first run. In a scalar example with equal amplitudes and phase difference $\delta=\arg u-\arg v$, the second receives $2|u|^2\sin\delta$ more energy than the first. Near zero the phase-lagging arm can be pushed harder. This phase discriminator is built into the optics. We supplied its orientation. Neither material section sees the other position, computes a discrepancy or receives a demand to converge. Disabling one part of the circuit leaves the same local law.

In the [first run](../accord/trace.csv), the first path gets 48 unit fronts and the second gets 16. Then both go without incident signal for 96 contacts. The displacement difference is still 0.92397 radians. A common beam enters. Divide the energy in the difference by the combined measured energy, at zero lag with the original signs. Require a fraction below $10^{-5}$, at least 6.4 units per arm in 64 contacts and movement exceeding 0.05 radians on each. Require four passing blocks at the end.

| Contacts of common illumination | Displacements at the end | Difference share in the last block |
|---:|---:|---:|
| 64 | 6.92773 and 6.93068 | 0.03532 |
| 128 | 14.019295 and 14.019307 | 0.000001570 |
| 1,024 | 96.89475 and 96.89475 | 0 in this computation |

The first passing block ends at 128. There is useful agreement long before the floating-point states coincide. At the end the two arms still deliver 28.07 units each per block. Neither has regained its old position.

In the [first wiring sweep](../accord/blocks.csv) the preparation also used the chosen wiring. A stricter [fork](../accord/balance.csv) starts all five alternatives from identical sections and identical light already in flight. At the last block the difference fractions are approximately 0.199 with the side beams absorbed, 0.201 when the combined returning energy is divided equally, 0.978 with the two hybrid exits interchanged and zero with the chosen orientation. An actuator that sees power alone can receive half of each tap in distinguishable modes. This removes just the phase-sensitive cross term from the energy split.

In [signed challenges](../accord/probes.csv), clone everything in flight, withhold the continuing beam and compare a new impulse with its absence. Subtract the unprobed trajectory separately on each arm. At 128 contacts the worst incremental energy fraction among eight signed directions at two doses is below $3.1\times10^{-11}$. These probes include the response of the coupled apparatus. [Preserving the ongoing illumination and replaying the undisturbed side taps](../accord/readback.csv) for four of those directions (both signs of $iH$ and $V$) at both doses gives a worst fraction below $3\times10^{-11}$ at the same point. The paired response agrees much better than the first response agrees with an independent cold arm.

### Three ways to lose that result

**Time of flight.** In the [domain sweep](../accord/domain.csv), excluding equal histories, 98 of 252 crossed settings pass on the tone and 87 of 252 on the repeating changes. Neither the cut nor reversed connection passes any of those settings. The lowest amplitude can fail the brightness requirement. More drive can destabilize the longer returns. In a [symmetric preparation](../accord/shocks.csv), increase one amplitude by $10^{-8}$ once. Two cells of return let the discrepancy disappear at machine precision. With 34 cells the peak separation in the last block is about 0.197 radians. Replaying the undisturbed side light at the longer delay keeps that peak below $10^{-9}$. The intervention is amplified through the loop.

**Order of encounters.** Give each path and the meeting point [separate opportunities to move](../../research/aether-accord/src/junction.rs). A cavity mixes the latest field with whatever remains and exports the unused combination. A parked section stays parked. With one return cell, the [burst schedule](../accord/cadence.csv) gives both arms 1,024 contacts and still leaves a last-block fraction of 0.170 on steady H. A single pause of 37 contacts followed by equal progress permits the tone to recover. The sequence of changing fields, indexed separately at each source, leaves a fraction of 0.488 after that pause. A common count is insufficient. The meeting point and its schedule are still supplied.

**Different lengths.** Start with one guide of thirteen cells and one of nine, eleven, twelve, thirteen, fourteen, fifteen or seventeen. Both the earlier illumination and the later inputs traverse the guides. [Every unequal pair](../accord/transit.csv) passes under sustained H with the short cross connection. Challenge each with the first V it has ever seen. Against fourteen cells the two fronts arrive at encounters 14 and 15 including launch. About 49.989% of the measured V goes to the difference exit. The sign sequence passes on none of the unequal pairs. A four-contact repeating turn can hide an offset of four.

This last failure has a simple bound. Before the first V front the stored V is zero. The pressure law scales amplitudes, the optical rotation acts within each polarization and the hybrid returns pressure. None can create a missing V component. At the shorter guide's first arrival, with nonzero direct transmission, the opposite arm still has none. The earlier agreement could never certify equal transit.

## Can the remaining motion pay for agreement?

Stop supplying the common beam. Let the old exposure fill two leaking [Vigil springs](../../research/aether-vigil/src/optics.rs). Each light input splits between its local spring and its path. The springs move on every encounter. Return their previous leaks separately or add them optically, pay for the rejected port and divide the sum. The optical paths have the same short side circuit. There is no event that tells the springs to begin remembering.

The [finite-light protocol](../accord/RESERVOIR.md) tests a new V pulse on an isolated fork of the two paths at withdrawal and again 2,048 dark encounters later. External darkness can contain a great deal of internally emitted light.

| Return of spring light | Intact | Leak severed at withdrawal | New side taps cut at withdrawal |
|---|---:|---:|---:|
| Mix and divide | 20 / 126 | 1 / 126 | 0 / 126 |
| Two separate leaks | 1 / 126 | 0 / 126 | 1 / 126 |

These are settings in a finite [search](../accord/reservoir.csv). The starting fraction must exceed 0.001, the final one must be below 0.00001 and the two measured arms must deliver at least 12.8 units after withdrawal. A broken control can pass. A passing condition alone cannot establish its cause.

For example, give the second path the last 16 fronts, use amplitude 8, send 15/16 to each spring and exchange 1/256 internally. The original 4,096 units leave 2,057.58 stored at withdrawal. The two arms subsequently deliver 132.30 measured units. The test fraction falls from **0.10267 to 0.000000380**. Severing the leaks leaves 0.10344. Cutting the new side taps leaves 0.10428. Alignment survives as a changed response to later light after almost all the available motion is gone.

None of the 21 intact recoveries also has a passing 64-contact moving block during depletion. One can inherit a pair of agreeing paths without inheriting the means to use them continuously.

## Who supplied the difference?

A [body](../../research/aether-accord/src/eye.rs) receives one half by power of the difference exit. The other half operates a load. The sum leaves. Its two local motions respond to whatever passes through. The phase and origin of each pre-comparison beam are unavailable to it.

In [one construction](../accord/APERTURE.md), call the output of a normally illuminated section $C$ and that of a section altered by an earlier exposure $Q$. Each comes from an actual section in motion. In world D the reference was altered locally. In N the local paths have the same history and another lamp has a section with the extra exposure. Give the lamps the same fresh drive. They have separate springs and budgets.

| Signed field | D · internal exposure | N · fresh peer |
|---|---|---|
| Reference | $Q/2$ | $C/2$ |
| Mouth | $-C/2$ | $(-C+C-Q)/2$ |
| Difference | $(-C-Q)/(2\sqrt 2)$ | $(-Q-C)/(2\sqrt 2)$ |
| Sum | $(Q-C)/(2\sqrt 2)$ | $(C-Q)/(2\sqrt 2)$ |

The home line remains connected in the **paired** geometry. At the first junction, the peer's clean beam cancels the returning field in N. The energy in the rejected combination leaves elsewhere. The partner is a deliberately matched independent preparation. The input budgets are 1,080 and 2,016. Withhold only the partner's later illumination and its equivalent late contribution drops from 36.26 to below $2\times10^{-16}$. It mattered that the peer emitted again.

[From the very first contact](../accord/twins.csv), the four signed components at the difference exit agree in all 384 binary64 records. Both body motions and all reports agree. The load operates 258 times in both worlds. The **other signed exit** differs at 371 contacts, though its power agrees throughout. The local displacement differs at contact 1. A body that could sense this displacement would already have more information.

The [other order of combination](../accord/aperture.csv) gives the same algebra but different rounding. Under the same preparation the inverted geometry differs on 362 contacts, by at most $1.81\times10^{-16}$ in field norm. We keep this case separate from exact coincidence. Changing only the local drive at 192 breaks the exact pair at 205. The two body records then differ on 180 contacts. That intervention changes zero action bits.

### Let the body ask

A laboratory pulse gave away when to ask. Instead connect the body's own report to a separate flight into its lamp. The partner continues independently. A matched control absorbs the report and preserves the inlet attenuation. No logic chooses to probe.

Of [168 connected settings](../accord/asking.csv), 72 emit a report. In all 72 the first unequal field at the difference port follows the first report by exactly the local link length plus thirteen contacts. **Only 24 pairs ever differ in the load's action.** All 168 disconnected controls retain identical difference-port records and action bits. With the turning input at scale 6, a three-cell link and a half-power coupling, the first emission is at 182, the first unequal field at 198 and the first unequal action at 380. A stopped readout could have missed the distinction twice.

### Move the observer boundary

Let the observer inspect its entire local apparatus, including its two moving sections, returning side beams, lamp, body and feedback guide. Put the competing causes beyond that boundary. In D an old emission returns over a long guide. In N that beam is absorbed outside and an independent spring sends the same light later over three cells. Both enter the same aperture and move the same local material.

[All 36 matched passive pairs](../accord/boundary.csv) have identical local states and fields through 384 contacts. Displace the later source by one encounter and they all separate. Feed each local report back to its own lamp over three cells and the 22 pairs that can emit separate after those three cells and the long flight. Fourteen stay together. For identical initial conditions and identical inputs the update cannot reveal anything upstream. The active result relies on the distant lamp being independent of the local report. It supplies evidence against this particular alternative. It supplies no universal origin test.

## A receiver that hears its own age

Put the material into the [old thirteen-cell loop](../../research/aether-accord/src/service.rs). Each actual report pays one quarter of its energy into the home line. In **early** the reference travels with one eighth. In **late** it travels with one quarter and loses half at the far end. The same fractions arrive at the comparator for unchanged material. In early the paths receive different impulses even in the complete absence of outside light. In late they can remain exactly matched by exchange symmetry. This is passive prevention under equal conditions. Once the paths have had other experiences, a late split does not restore them.

A scale-one pair of prompts (source amplitude 4) four contacts apart with a dead peer produces no extra actions on cold matched lengths, even with early splitting. Add a side exposure of amplitude 4 on the outside at contact 1, alongside the first prompt and before the first return. The [same receiver](../accord/failures.csv) acts twenty extra times in both geometries. Under that exposure and a live peer, two otherwise sufficient arrivals miss the threshold.

Now withdraw the extra exposure. Give only A repeated pairs of fronts for 1,024 encounters, then none for 256. Count contacts at which its irreversible optical load crosses $1/131072$ with neither prompt nor foreign field present. A report from A may still be coming home.

| Cold, equal lengths, silent peer | Settings with extra actions among 72 | Extra actions across the grid |
|---|---:|---:|
| Original undeformed Vigil | 0 | 0 |
| Attenuate before traversal | 18 | 6,526 |
| Attenuate after traversal | 0 | 0 |

The [traffic](../accord/traffic.csv) response is nonmonotone. At spacing 4 and period 16 the six increasing drive scales give 0, 0, 294, 505, 0 and 0 extras in early. The amount available for transport depends on what the lamp itself releases.

In the [native run](../accord/processes.csv) at scale 8, spacing 1 and period 8, B exits after two encounters, before its first front. Of A's 1,083 actions, **827** occur without either external input, including [104 after the prompts stop](../accord/traffic.csv). Its first extra action is at 56. At the same settings B can instead send light and stop after eighteen encounters. Leave B alive waiting for input at the same point and A's complete local record agrees. Let B resume after 37 withheld encounters and the first divergence is at 59.

The 55 native runs use two children per trial. A receives 44,800 encounters and B receives 17,931 in total. The parent explicitly kills and reaps 22 of its own B children. It checks all diagnostic frames and comparison bytes against inline execution. The waiting case withholds input. No operating-system pause, clock timeout, failure oracle or external service participates. An action is energy absorbed past a threshold. Calling it a heartbeat or a failover would add a policy the medium never supplied.

### Repair can create the fault

[Tap half of both fields](../accord/CIRCUIT.md) and let the hybrid push the two sections. This changes the price of observing. Use separately tapped controls. Here both sections run on one bench. Keep the preceding burst setting and use a two-cell side return.

| Where the taps are taken | Attenuation | Taps cut | Equal pressure | Phase-sensitive return |
|---|---|---:|---:|---:|
| Before fresh light joins | Early | 576 | 484 | 345 |
| Include fresh light | Early | 576 | 139 | 663 |
| Before fresh light joins | Late | 0 | 0 | 0 |
| Include fresh light | Late | 0 | 0 | 740 |

All entries are [unprompted actions without peer light](../accord/repair.csv). At the earlier junction the material compares the sample with an isolated return. At the later junction the incoming drive can also exert pressure. Here the very circuit that made a quiet comparison possible produces 740 operations in an otherwise quiet late device. Access to an isolated return is a separate physical assumption.

The two junctions use the same arithmetic order to compute their common drive. With taps cut all 192 matched action streams agree. The archive also retains a mathematically equivalent order that multiplies each term before adding. In 30 of the 192 comparisons the count of unsupported actions changes. The short-term energy ledger still closes. It is possible to conserve energy accurately while losing a particular history.

## Construction 07 · Accord

Keep the apparatus that forgets a discrepancy. [Give the difference exit a third section](../../research/aether-accord/src/register.rs). A surface absorbs up to a quarter unit per contact. The excess retains its sign and pushes the third section. That path can shine again. Its resting displacement is a physical record. The two incoming beams simultaneously supply the comparison, the moving reference and the energy to write. The register takes no pilot, interval labels or indication of what ought to count as normal.

Give the old relation 512 contacts, change it for 512 and then put it back. Compare both transitions with continuing the corresponding previous relation. [The predeclared test](../accord/LOAD.md) demands two bright quiet intervals, at least one extra unit through the surface in each of the two 32-contact transitions and extra displacement on both occasions. There are [48 passes among 720 crossed cases](../accord/reversal.csv). Four of 720 equal-pressure controls pass too, all when both inputs turn together. A pulse at this exit cannot by itself identify a change in relative phase.

[Begin with the same two beams](../accord/index.html#write). Turn one by half a cycle less $10^{-8}$ cycles. The first 32 contacts pass 13.919 units to the writer. The last 128 of the changed relation pass zero. Put the original beams back and 11.220 units pass. Both continuations pass zero in those comparison windows. The material now spends light on a relation that once sent no surplus to the writer.

### A reversal too perfect to notice

With equal momenta, positions and returning powers, oppositely signed real inputs can leave both arms on the same mechanical trajectory. The emitted amplitudes are collinear after their common rotation. The imaginary cross term in the hybrid vanishes. Both sides therefore get the same impulse, even with a bright difference. The writer can go on moving because the mechanism that would quiet it has lost its directional signal.

The [antipode controls](../accord/antipodes.csv) distinguish initial symmetry from numerical coalescence. After different histories, 128 or 256 common inputs leave small discrepancies. A perfect reversal still grows these past 0.1 radians at contacts 152 or 340 of the changed drive. After 512 common inputs this machine gives equal section states and flights. Exact reversal leaves them equal. Perturb only the first changed front by $10^{-8}$ of a turn and the gap exceeds 0.1 at 234. Reverse that perturbation and the final separation reverses. In a separate preparation the sections begin identical. The symmetric solution exists in the real equations. The time at which two different trajectories become identical in floating point has no such interpretation.

### A record the writer cannot read

Start with opposed beams from rest for 128 contacts. Disturb just one beam at the next encounter. Keep the opposed illumination for a selected duration including that encounter, then leave the material in darkness for 1,024 more. In a second world exchange the two inputs and negate both. Symmetric wiring exchanges the mechanical states. The difference field and everything that it drives are invariant. The sum changes sign.

[At a dwell of 512](../accord/index.html#memory) with a $10^{-8}$-turn disturbance, the resting separations are approximately $+\pi$ and $-\pi$. The two writer positions both read 8.67221. In all [110 paired settings](../accord/orientation.csv) the signed difference, writer state and the writer's escaped field agree at every encounter. At that dwell the joint optical and kinetic energy left in both devices after darkness is below $10^{-70}$.

Give both arms a fresh unit pulse in independent forks. The combined energy of the two measurement arms at the first contact is 0.741285 in both. Illuminate only the first arm and the two readings become 0.326664 and 0.414621. After this read and 256 dark contacts, the gap has changed by about 0.03125 radians. At a dwell of 576 the brighter preparation is reversed. One cannot attach a portable orientation label to brightness by this procedure.

We lent the experiment a way to address one arm. We also lent it the quarter turn, a stable optical junction, a floor and a distinction between the two arms. The material could store an orientation that the instrument built to record its changes never saw.

The next question is whether the junction can acquire an orientation of its own and still ask again after the light has changed it.
