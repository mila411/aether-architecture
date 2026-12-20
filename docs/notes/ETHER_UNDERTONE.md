# Undertone · The pause that became a light

**Construction 02** · [Run the apparatus](../undertone/README.md) · [Open the observatory](../undertone/index.html) · [First plan](../undertone/PROTOCOL.md) · [Local law](../undertone/LOCAL.md) · [Design decisions in order](../undertone/RETURN.md)

We sent a pause into a piece of aether. We gave a second piece a chance to see what the first had learned. On the new local line, every pause came back at contact two.

A rather good instrument could still tell all twenty-four preparations apart. We built a different instrument. It could tell two of them apart after thirty-two transfers, at the cost of reversing its answer every time.

Then we connected three instruments in a ring and left the lamps on.

## What the old machine was allowed to remember

[Refrain](ETHER_REFRAIN.md) could delay a beam it had never encountered. We gave each frequency two moving coordinates and a private store of heat. Interference during the exposure could leave a pattern of temperatures across the list of frequencies. Reading it required neither a stored timestamp nor a counter inside the medium. We had, however, supplied a remarkably good filing system.

We removed it in two steps. The first kept the list and let heat spread along it. The second removed the list entirely. In both cases the original test came first. Only then did we design a machine around what remained. The failed attempts, the searches and the choices they informed are [recorded in sequence](../undertone/RETURN.md). These are deterministic experiments in one family of invented media. No experiment here establishes a luminiferous aether in nature.

### A pause under diffusion

After each contact let a band give a fraction D of its heat to each neighbour in frequency order. At either end the missing flux stays home. The arms remain separate. Ordinary dissipation, cooling and the effect of heat on later motion continue. Refrain itself keeps its original step. The comparison calls a [separate transport operation](../../research/aether-refrain/src/diffusion.rs).

In a second test we stopped the motion after writing, applied **only** this exchange and read the material afterwards. On a grid of N band centres the cosine of order d is an eigenvector of the insulated exchange. After s passes its coefficient should have retained the fraction

```text
[1 − 4D sin²(πd / 2N)]^s .
```

For N = 96, D = 1/8 and s = 320, the measured fractions for gaps 1, 6, 13 and 24 were 0.95807, 0.21419, 0.000738 and 2.70 × 10⁻¹¹. Across [432 fixed-heat trials](../undertone/fixed.csv) the largest absolute change in total heat was below 1.1 × 10⁻¹⁴. The largest absolute coefficient error against the prediction was below 1.7 × 10⁻¹³. The longer gap made a finer pattern. It disappeared first. The calculation concerns a projection of heat. It does not give a formula for the emitted light. D is a per-contact, per-neighbour fraction. Refining this grid at fixed D also changes its physical smoothing scale.

### A test with a cost

In each 328-contact preparation X flashes at zero and Y at d. Both fields have unit amplitude. A transfer supplies 32 units of new energy. A reference of amplitude 2 and the entire return Y from an X flash of amplitude √28 travel one contact to a cold recipient. The two lines of flight carry real energy. After 329 contacts the old sample and the last light in flight leave the experiment. We never copy the old state into its successor.

At generations 0, 1 and 32, reopen the measured specimen separately for each of 256 eight-bit beams. A success requires every one of the 64 binary readings to agree with that beam delayed by d. We use the original thresholds fixed before this experiment. Each entry gives **every** positive gap that succeeded among 1 through 24.

| Heat exchanged with each neighbour | Before transfer | After one | After 32 |
| --- | --- | --- | --- |
| 0 | 1–18 | 1–13 | 1–7 |
| 1/512 | 1–16 | 1–12 | 1–6 |
| 1/128 | 1–12 | 1–10 | 1–6 |
| 1/32 | 1–8 | 1–7 | 1–4 |
| 1/8 | 1–4 | 1–4 | 1–2 |
| 1/4 | 1–3 | 1–3 | 1–2 |
| Local sites, D = 0, 1/8 or 1/4 | None | None | None |

At D = 0, [the comparison](../undertone/bands.csv) agrees with the [earlier experiment](../refrain/intervals.csv) at 168 overlapping pulse and signed challenges, including all 72 shared full-word scores. At D = 1/8 the four original tasks scored 1, 1, 1 and 55 correct beams both before and after one transfer. A silent detector earns exactly those scores. [Original tasks](../undertone/tasks.csv) · [Local tasks](../undertone/local_tasks.csv)

## Where a tone comes from

Huygens describes successive communication of motion through an elastic medium in [chapter I of the *Treatise on Light*](https://www.gutenberg.org/files/14725/14725-h/14725-h.htm). We borrow that constraint. The collective modes of coupled oscillators provide a way to test it [in this modern treatment of waves](https://live.ocw.mit.edu/courses/8-03sc-physics-iii-vibrations-and-waves-fall-2016/7440c1aa9211d0d26f3b25746883790f_MIT8_03SCF16_Lec7.pdf). The conversion of an optical interference pattern into local heating also has a laboratory precedent in [Slayton, Nelson and Maznev's transient grating measurements](https://web.mit.edu/nelsongroup/outreach/docs/Transient_grating_measurements_of_film_thickness.pdf). Their experiment used films. The law below, its dimensionless units and its optical junctions are our own.

There is one transverse velocity v and one heat h per site. Adjacent sites share a strain e. Store energy as Σv² + Σe² + Σh. A boundary exchanges light and velocity by a norm-preserving junction. On each link use the old local heat to set

```text
a = atan(link / (1 + softening · (h_left + h_right) / 2)).
```

Rotate the left velocity and strain by a, the right velocity and strain by −2a, then the left pair by a. Each pass consists of disjoint pairs. The reversal control exchanges the order of the two ends. The squared norm survives the rotations even if the angle changes. Lost motion heats its site, with each link paying half to each neighbour. Old heat cools and the resulting heat diffuses between adjacent sites. Changing h changes the mixing angle without an explicit term for mechanical work done on an elastic modulus. This is a discrete energy accounting convention. The [Rust law](../../research/aether-undertone/src/lib.rs) contains no frequency list, requested delay, history label or test of resonance.

We struck one site in an isolated, lossless line. The [512-contact traces](../undertone/traces.csv) provided candidate peaks. We extracted a signed [spatial pattern](../undertone/profiles.csv) for the first resolved peak and excited that velocity alone in a new sample. The frequency estimate comes from the first step of that replay. The next 128 steps test its cosine recurrence.

| Specimen | First resolved replay frequency in cycles per contact |
| --- | ---: |
| 6 sites | 0.084966 |
| 12 sites | 0.041224 |
| 24 sites | 0.020303 |
| 48 sites | 0.010075 |
| 12 sites with a cut after site 6 | 0.084966 |
| 12 sites at uniform heat 0.05 | 0.032471 |
| 12 sites with weaker links | 0.033859 |
| Disconnected sites | No resolved nonzero peak |

The 12-site replay missed its predicted velocity vector by at most 2.72 × 10⁻⁵ in Euclidean norm. A local kick alone missed by 1.77. [Mode checks](../undertone/modes.csv) include the untouched far half beyond a cut. The boundary and the mesh participate in the tones. A spectrum arose from interaction in a finite line with supplied geometry and time.

**Heat crosses the distinction between two modes.** The two measured velocity patterns at bins 21 and 42 had overlap 2.96 × 10⁻⁶. We gave the first 0.6 units of energy, allowed 128 contacts of dissipation with cooling off, removed the remaining 1.39 × 10⁻⁵ of motion, froze the heat and excited the second pattern. At D = 1/8 its first projected velocity changed from 0.86903 to 0.91747. Exchanging source and probe changed 0.96664 to 0.97847. Both effects vanished when heat no longer affected the links. [Crossed probes](../undertone/cross.csv) also respond at D = 0. Even without transport, two patterns visiting the same site encounter the same heat.

## How far did the interval get?

The [96-site comparison](../undertone/local.csv) uses the old optical preparation, near-face ports and detector. At D = 1/8 every original pulse test peaked at contact 1. Every first recipient peaked at 2. In all 216 full-word tests on local lines the brightest intended dark reading met or exceeded the dimmest intended bright reading. No single power threshold could have fixed that record. The largest gap-one return fell from 0.003313 to 0.000784 after one transfer and 1.78 × 10⁻⁸ after eight. An all-zero floating point record at 32 cannot establish exact extinction. [Ablations](../undertone/ablate.csv) include stopped motion, flat heat, drained heat, length, link strength and sweep order.

We also asked a weaker question. On independent copies we applied an X probe of amplitude 1/8 and measured Y², or the difference of the two powers after a balanced junction, 2XY. There were 25 possible histories including a single-flash control. A gap counts only if its entire record is distinguishable from **each** alternative. For each alternative at least one of 64 readings must differ by more than twice the assumed absolute error per reading.

| Instrument and error bound | Original | Transfer 1 | 2 | 4 | 8 | 11 | 32 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Y², 10⁻⁹ | 7 | 2 | 1 | 0 | 0 | 0 | 0 |
| 2XY, 10⁻⁷ | 17 | 11 | 6 | 1 | 0 | 0 | 0 |
| 2XY, 10⁻⁹ | 24 | 24 | 22 | 11 | 1 | 0 | 0 |
| 2XY, 10⁻¹¹ | 24 | 24 | 24 | 24 | 6 | 1 | 0 |

The closest pair in the first recipient, 18 and 19, differed by at most 8.77 × 10⁻⁹ on the balanced instrument. The [full test](../undertone/distances.csv) includes both probe levels and every generation. This distinction belongs to an outside reader with a catalogue, fixed phases, controlled exposure and an assumed error bound. There is no such catalogue in the medium.

## A machine made out of the loss

The two earliest returns had different signs. A fresh source might pay for a difference left by old light. Our first design fed some Y back into the apparatus. The best of [216 runs](../undertone/return.csv) gave a contrast of 0.04079 after 8,192 contacts. At 65,536 it had fallen to 0.00000684. The [longer trials](../undertone/longer.csv) keep both the brightness and the contrast. Dividing two disappearing signals could otherwise make a striking result.

We took out the return path. In a 12-site line, heat shifted a measured tone through the frequency of a suitably chosen lamp. Could the material absorb the very light needed to stay near resonance? The question owes something to [Carmon, Yang and Vahala's thermally sustained optical cavities](https://authors.library.caltech.edu/records/4gyen-3s411). We did not import their equations.

### From two arms to one

1. We tested [729 lamp settings](../undertone/tuning.csv). Our three most interesting early responses all faded in [longer observations](../undertone/candidates.csv). A [separate calibration](../undertone/calibration.csv) compared cold and uniformly warm material. It gave us a 12-site line, loss 1/64, face exchange 1/4 and a lamp of period 30. We kept link 0.75, softening 12, cooling 1/4096 and spatial diffusion 1/8.
2. After [equal optical flashes](../undertone/optical.csv) of field 15/8 on X and Y and a continuing sinusoid of peak 3/128 on X, gaps 1 and 24 lit the right exit. Gap 2 lit the left. In the earlier apparatus a single transfer flash failed to establish either preference in the new material. The tuning was exploratory. The selected settings are part of the apparatus.
3. Stopping residual motion or flattening the heat separately in each arm preserved the preference. Draining heat destroyed it. Changing the lamp period to 29 or 31 destroyed it. [Reversing the sweep order](../undertone/controls.csv) changed the answer at gap 3. If the arms exchanged [1/32,768 of their heat](../undertone/bridge.csv) per contact, the pair of strong opposite preferences at gaps 1 and 2 was lost. We were still relying on two thermal compartments.
4. We discarded one arm. The remaining line receives two positive pulses at the same face, each of field `15/(8√2)`. It gets the original share of the lamp, peak `3/(128√2)`. There is one connected diffusing body per specimen. Under the lamp, gap 1 reflects **4.31%** of the incident energy in the last 64 cycles. Gap 2 reflects **78.04%**. The hotter line gives back less light. These settings expose different responses under sustained drive. A dark wait can erase the distinction.

### A child that never saw either flash

Let a parent live under the lamp for 65,536 contacts after the exposure. Shine its subsequent reflected field u down a guide. It arrives at a cold child after L contacts and mixes with the child's own lamp x at a passive junction.

```text
r = √(1 − t²)
child input  = t · u + r · x
unused light = r · u − t · x
```

After a further 65,536 contacts remove the guide and count its contents as exported light. The parent leaves. Keep the child's lamp running for another 65,536. Measure the fraction reflected in the last 64 complete cycles and again 256 cycles earlier. A bright result exceeds 0.6 in both windows. A dim result falls below 0.2 in both. The category never returns to the solver.

At t = 1/4, lengths 9 through 16 gave opposite categories. At the selected length 12, the bright parent produced a dim child and the dim parent produced a bright one. At t = 1 with the parent alone, both children were bright. At t = 0 with the local lamp alone, both were bright. [All 360 trials](../undertone/single.csv) include the energy actually delivered.

We used the surviving child to illuminate a new cold line. On both selected histories the brightness **reversed on every one of 32 transfers**. The [first recipient for every gap](../undertone/lineage.csv) is a necessary warning. Only gap 2 among the 24 positive gaps gave a bright original under this criterion. Omitting the second flash also gave a bright original. We transported a distinction between two prepared histories. The apparatus never acquired the general ability to count to two.

### What the apparatus supplies

The [two-arm guide](../undertone/guide.csv) makes the cost particularly clear. At t = 1/4 the sign inverted at 13 contacts and survived at 28, half a lamp period away. [All 24 gaps](../undertone/partition.csv) confirm that 1 and 24 collide. At the selected settings the [separated operation](../undertone/serial.csv) retained opposite responses across 32 replacements. [Simultaneously connecting eight cold pairs](../undertone/parallel.csv) left only the first with a strong contrast after one connection interval and one independent interval.

| Eight links, same two-arm optics | Contacts after preparation and initial wait | Incident lamp energy | Recipients with the expected preference |
| --- | ---: | ---: | ---: |
| Separate each recipient before sending | 1,048,576 | 431.9996 | 8 |
| Connect all, roughly equal energy | 174,762 | 432.0047 | 1 |
| Connect all, equal time | 1,048,576 | 2,591.9977 | 8 |

[The cost comparison](../undertone/budget.csv) changes a conclusion one could have drawn from the short run alone. The simultaneous device can reach eight in the same time if we power all nine lamps. We did not optimize the point at which any lamp could have been switched off. In the [phase scan](../undertone/phase.csv) only two of thirty receiver phases gave opposite signs at 1/4. In the [frequency scan](../undertone/drift.csv) shifts of ±10 parts per million survived and ±50 failed. These are sampled settings. In the process experiment even the hop number used to set the lamp phase belongs to the laboratory.

## Three places for an inversion

A bright line could leave a dim successor. What would happen if the successor could keep answering?

We joined single lines into a directed ring. The same junction now mixes the last reflection of a neighbour, delayed by 12 contacts, with a local lamp. The unused port is the only optical reading. Everything sent onwards leaves the reader's reach. No release, gate, comparison of inputs or alternation command occurs after closure. [One, two, three and four lines](../undertone/ring.csv) behaved differently. With one prepared line and the others cold, at t = 1/4 two and four settled into alternating bright and dim positions. Three kept moving. At 3/4 the four-line example also moved. A rule about odd numbers would be premature.

The first preparation gave one line a head start. We repeated the three-line experiment with identical energy and duration for every exposure. The gaps were **[1, 2, 2]**. After warm-up the lamps delivered the same field at all three sites. We integrated only the three escaping energies, in windows of eight lamp cycles. At each window we named a leader if the top two differed by more than one millionth of the energy supplied by a single lamp in that window.

* Across [4,096 windows](../undertone/orbit.csv) there were 43 changes of leader in 983,040 contacts. A long stay of about 43,920 contacts and a much shorter one of 2,160 or 2,400 alternated late in the run. A given outlet returned to the same part of this pattern after about 138,400 contacts. Nothing in the source was programmed with that slow period. This finite record does not establish an asymptotic cycle.
* [Rotating the preparation](../undertone/turns.csv) rotated the record. Fixing the link angles after preparation, removing the optical coupling, or substituting delay 27 abolished the late sequence. Three exactly equal histories remained tied. With [all 24 first gaps](../undertone/starts.csv) against the same two gap-2 histories, the **23 other gaps gave the same leader sequence and change times** at the stated resolution. This says nothing about equality of the full fields.
* Change a single lamp amplitude by a factor of 1 + 10⁻¹² on the first contact after closure. All three exposures have gap 2. At contact 194,160 a leader clears the margin. Late in the run the exits are taking turns. [All 24 nonzero perturbations](../undertone/perturb.csv) of either the exposure or the lamp gave late changes. The smallest changes are particularly sensitive to roundoff and to the mathematical library. The onset times are records of this run.

The ring can turn a slight imbalance into a persistent slow optical variation over the observation. A difference of the past can set it going. So can a difference of the present. The observer who arrives after the first turn has a new clock, and a very poor account of who wound it.
