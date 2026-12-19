# Nameless grains and two lights

**The two received identical light up to the instant when only one flashed again.** Where was the difference?

[Follow trial 113](../resonance/index.html#light) · [Raw records](../resonance/remnant.csv) · [Contact law](../../research/aether-sea/src/origin/resonance.rs) · [Reproduce 13 tables](../resonance/README.md)

Until their first probe the observers met partners in matching states and their own states agreed completely. Different rotations overlapped farther out. Just after the probe the vibrations they encountered drove the two emitters in opposite directions.

| Contacts after first light | Amplitude A | Amplitude B | Emitter event |
|---:|---:|---:|---|
| 0 | 0 | 0 | Same first probe |
| 1 | +0.061040 | −0.037224 | Awaiting the next crest |
| 18 | +0.698301 | −0.468573 | First crest, both emit only periodic light |
| 19 | +0.720433 | −0.497905 | A crosses the positive threshold |
| 35 | +0.698809 | −0.721383 | B crosses the negative threshold |
| 37 | +0.728873 | −0.690804 | Next crest, A alone adds a probe |

The emitter needs absolute amplitude at least 0.72 at a rotation crest. **B crossed too, but fell back before the crest arrived.** Holding the first crossing until the next crest made both emit.

At contact 37 both absorbed 0.45748228 of periodic light, 0.07596482 of probe light and 0.06246684 of return light. Even the unrounded readings agreed. Reception first differed at the next crest. A flash here is the **single extra blue probe** available to each. Both continue periodic emissions.

We selected this example after inspecting the results. In 64 trials at this setting only four retained a single extra emitter through 64 cycles. Of those, only this one also matched reception through the extra emission. See [all trials and controls](#symmetry).

<a id="premises"></a>
## 1. What we took away

In [the previous world](ETHER_ORIGIN.md#locality) each grain remembered past partners and the laboratory could use that memory to arrange another meeting. We remove both the partner field and the lottery that relied on it. The old `Cloud` remains available for comparison.

| Location | Available state |
|---|---|
| [One `Grain`](../../research/aether-sea/src/origin/resonance.rs) | Unused supply, angular momentum, angle and rotation since saturation, work reserve, six complex modes, emitter state, light and heat |
| `Law::meet(&mut a, &mut b)` | Current pair and common law. Returns overlap, coupling, transmission, absorption, amplitude and emission for the contact. |
| [Laboratory](../../research/aether-sea/src/lab/resonance.rs) | Storage position, draw seed, pairing, ground truth on prior contacts, maps and stopping conditions. Some experiments match encounters. |
| [Optical reader](../../research/aether-sea/src/lab/resonance/readout.rs) | Two sequences of six emitted and absorbed quantities aligned by emission count |

No grain stores a name, pointer, partner-specific frequency, seed, coordinates, distances, adjacency list or absolute time. All start alike. No individual random value is hidden in vibration. Copying one establishes no connection to its source.

Two distinct values still persist and someone can choose the next pair. Ordinarily draw two different grains uniformly. The proposal direction sets the first spin direction. All share the same plane, six harmonics and initial phase zero. The common internal reference, order of updates and possibility of contact remain assumptions.

### Historical questions and new assumptions

- [Huygens, Treatise on Light, chapter I](https://www.gutenberg.org/cache/epub/14725/pg14725-images.html) suggests motion passing from part to part of a medium. He gives no origin for space or way of recognizing past partners.
- [Keim and colleagues, Memory formation in matter](https://arxiv.org/abs/1810.08587) motivates writing a history into the state, reading it and erasing it. Test writing and erasing vibration and comparison with strangers separately.
- [Golubitsky and Stewart on synchrony in coupled systems](https://www.asc.ohio-state.edu/golubitsky.4/reprintweb-0.5/output/papers/symsynch.pdf) motivates controls matching input at each step. [Röhm, Lüdge and Schneider](https://arxiv.org/abs/1712.01610) find stable broken-symmetry solutions in symmetric coupled oscillators. Existence of such solutions differs from divergence from an exactly symmetric history.

The six modes, angle update, overlap-dependent transmission, gains and thresholds below are our hypotheses. No constant comes from a historical text. The experiment concerns a virtual light-bearing medium.

<a id="law"></a>
## 2. Motion left by contact

### Read before writing

Grain $i$ holds complex modes at harmonics $k=1,\ldots,6$ with amplitudes $z_{ik}$ initially zero. Compare the residual motion at both ends **before** adding the new motion.

$$
E_i=\sum_k |z_{ik}|^2,\qquad
C+iL=\frac{\sum_k \overline{z_{ik}}\,z_{jk}}
{\sqrt{(E_i+0.2h^2)(E_j+0.2h^2)}},\qquad h=0.002.
$$

$C$ is the in-phase component and $L$ the signed quadrature. Exchanging grains preserves $C$ and reverses $L$. A common phase rotation leaves the overlap invariant. A small reference energy in the denominator restores zero correlation when the vibrations vanish.

With unused supply on both sides, each spends 0.5 energy and the [previous exchange of angular momentum](ETHER_ORIGIN.md#locality) adds 0.5 rotational energy to the pair. Each puts 0.125 in its light source and 0.125 in the work reserve for modes and emitter. Coupling $w$ is then 1. Subsequently use

$$
w=0.025+0.975\max(0,C)^2,\qquad
\Delta_i=2\arctan(0.24\,wJ_i),\qquad \phi_i\leftarrow\phi_i+\Delta_i\pmod {2\pi}.
$$

$J_i$ is internal angular momentum. The lower bound on $w$ permits a first encounter or negative correlation. The `selective=false` control fixes $w=1$. The diagnostic threshold 0.4 has no role in this law.

### Superpose the modes

$$
u_{ik}=\frac{hw}{\sqrt{6}}e^{ik\phi_i},\qquad
z^-_{ik}=r^w e^{0.08\,ik\Delta_i}z_{ik},\qquad
z'_{ik}=z^-_{ik}+\frac{u_{ik}+u_{jk}}{2}.
$$

The $i$ in the exponential is the imaginary unit. Write the same average excitation at both ends. Spin shifts the phase of residual motion. Retention $r$ defaults to 0.9. No decay advances between contacts. Sharing motion is itself a hypothesis. The `Own` control uses only the grain's own $u_{ik}$ and `None` applies no excitation.

Lost vibrational energy becomes heat. Exchange the excitation cost, including interference, with the reserve and skip an unaffordable excitation. The intervention `relax()` moves all mode energy to heat while preserving angles, spins, light and emitter amplitude.

### Light and the emitter

In each contact mix both complex amplitudes of [three colours](../../research/aether-sea/src/origin/light.rs) by angle $\alpha=\arctan(0.65w)$. For one-sided illumination transmission is $T=\sin^2\alpha$. Two incident signals interfere. Each end absorbs 6% of the mixed energy. Spin grows into a readable clock. Positive spin emits a probe at the first crest. Negative spin converts between probe and return colours.

The first probe of a positive source initializes $x=0$. Subsequent motion follows this rule, with $-L$ at the other end.

$$
x'\ =x+w\{\tanh(gx+dL)-x\}.
$$

Use $d=0.22$ by default. Gain $g$ and threshold $\theta$ vary by experiment. Amplitude energy is $10^{-6}x^2$. Advance only if the increment is affordable. At a crest satisfying $|x|\ge\theta$ emit one extra probe, convert emitter vibration to heat and disable further probes. With `latch=true` hold the first crossing amplitude to the next crest. Actual source work includes interference with existing light.

We supply a second-probe mechanism, a finite emission budget and the crest gate. No rule names a grain or picks just one, and no random disturbance breaks a tie. Both can flash or both can remain silent.

Check total angular momentum and the sum of unused supply, rotation, work reserve, six modes, emitter, light source, propagating light and heat. This reduced model has neither heat recovery nor spatial gradients. [Motion tests](../../research/aether-sea/tests/resonance.rs) check balances and exchange of contact order.

<a id="memory"></a>
## 3. Can a grain recognize a former partner?

[Reunion and forgetting](../resonance/index.html#memory) · [Matched contact counts](../resonance/memory.csv) · [Unscheduled reunions](../resonance/stream.csv)

### Partners with matched experience

Form four groups of six with four random pair contacts in each group. Label one grain from each A, B, C and D. Give A and B as many meetings as C and D, return each to its group and allow intervening contacts with others. Disable light and use uniform coupling. At one instant the laboratory compares A’s overlap with B and with C without adding a measuring contact.

| Intervening contacts | B ahead after one meeting | B ahead after four | B called familiar | C falsely called familiar |
|---:|---:|---:|---:|---:|
| Before meeting | 125 / 256 | 125 / 256 | 157 | 151 |
| 0 | 189 / 256 | 239 / 256 | 199 | 114 |
| 1 | 182 / 256 | 197 / 256 | 151 | 86 |
| 8 | 146 / 256 | 140 / 256 | 25 | 22 |
| 16 | 133 / 256 | 138 / 256 | 19 | 16 |
| 64 | 133 / 256 | 128 / 256 | 22 | 18 |

The last two columns count $C\ge0.4$ after one meeting. Both candidates start unfamiliar. Ties count as half a win. None occurred in these pairs. We did no cross-comparison with other trial groups.

Even immediately after one meeting there are 57 misses and 114 false positives. Moving the vibration to heat ties all 256 comparisons. With faster decay $r=0.5$ the familiar partner leads in 250 immediate comparisons but only 134 after two other contacts. Forgetting old unrelated motion faster can help reveal the newest encounter.

### Without matching time

Draw from 24 grains without favouring old partners. Use the first 96 of 1,104 contacts per run for preparation and score the rest across 32 runs. With standard coupling, 1,420 / 6,080 first encounters and 425 / 2,083 returns after 0–2 intervening contacts across both partners satisfy $C\ge0.4$. First meetings cluster early and trigger more often in a pooled count.

Just before A meets B again, compare every stranger C whose contact count differs from B's by at most one. All three must have exhausted their initial supply. Across 1,086 eligible comparisons at gaps 0–2, familiar partners score **54.4%** with standard sharing, **70.9%** with uniform coupling, 49.8% with own motion alone and 50% without modes. One encounter can contribute multiple comparisons.

If vibration sets coupling, a weak contact leaves little new motion and slows decay of old vibration. Reading a reunion and favouring passage through similar motion have different effects.

### A case without a unique answer

[Two independent pairs receiving the same encounters](../../research/aether-sea/tests/resonance.rs) grow B and D into identical states. Presenting stranger D to A gives exactly the same overlap, light and subsequent state as B. For any deterministic two-grain law $F$, equality $B=D$ implies $F(A,B)=F(A,D)$. A laboratory with the answer key can see the swap. A grain can respond selectively only to the motion that history produced.

<a id="space"></a>
## 4. Can the memory form space?

[Compare map and light](../resonance/index.html#space) · [Map survival](../resonance/space.csv) · [One spontaneous flash](../resonance/pulse.csv) · [Excluding direct contact](../resonance/indirect.csv)

### A map with predictive value

At one instant draw an edge between all pairs satisfying $C\ge0.4$. Count shortest edge paths on this laboratory map. Freeze it and continue uniform encounters. Dynamics cannot consult the map. Proximity changes transmission when contact occurs.

Pool 12 worlds of 32 grains with initial supply 4 and 2,048 preparation contacts. The frozen maps contain 683 edges. Count original pairs satisfying the criterion again at each checkpoint, including those lost and regained.

| Contacts since mapping | Original edges present | Expected after relabelling | Mean $T$ at former neighbours | Mean $T$ elsewhere |
|---:|---:|---:|---:|---:|
| 128 | 509 / 683 (74.5%) | 11.9% | 4.40% | 0.16% |
| 512 | 276 / 683 (40.4%) | 11.0% | 3.14% | 0.33% |
| 2,048 | 108 / 683 (15.8%) | 9.9% | 1.50% | 0.52% |

Weight each world's later edge density by its original edge count for the analytic expectation. The observatory also displays density over all possible pairs. $T$ is transmission at actual contacts since the previous checkpoint, distinct from absorbed light. Erase only vibration immediately after mapping. After 128 contacts zero original edges remain and mean $T$ is about 0.027% in both groups.

With own vibration alone, 430 / 660 edges still survive 128 contacts. Selecting similar spins can already produce groups. For 16, 32 and 64 grains the mean neighbour count grows from 1.90 to 3.56 and 6.38. At 32 grains, edge criteria 0.2, 0.4 and 0.6 change mean largest component size from 31.92 to 23.50 and 6.75. The data establish no fixed neighbourhood size, dimension or preferred boundary.

### Follow spontaneous light

Prepare 32 grains in the dark and enable all sources. At first light map the world and branch it into unchanged coupling, vibration converted to heat, and uniform coupling. Replay identical contacts with new emission and colour conversion disabled. Sum absorption across colours and count remaining light.

| Initial map | Grain observations | Intact | Vibration erased | Uniform coupling |
|---|---:|---:|---:|---:|
| Source | 32 | 85.6644% | 97.7513% | 13.9130% |
| Neighbour | 105 | 2.6627% | 0.0659% | 2.5797% |
| Two edges | 120 | 0.5818% | 0.0791% | 2.8354% |
| Three or more edges | 292 | 0.1431% | 0.0911% | 2.8683% |
| Another component | 475 | 0.1392% | 0.0579% | 2.7468% |

Divide absorption through 2,048 subsequent contacts by each trial's emitted energy. Average **per grain** by group over 32 runs. Columns need not sum to 100%. In the intact branch the source itself absorbed 85.6644% on average, others 14.2901%, leaving about 0.0455% in flight. Check the balance at each time.

Two cautions apply. The law explicitly favours transmission between similar vibrations. Weak contact below the map threshold also transmits. Energy reached other components. The map does not delimit reachability.

### Do intermediate grains matter?

Restrict attention to grains with $C$ at most zero with each source at emission, no possible new spin kick and identical minimum direct coupling. Exclude direct meetings with any source over the next 512 contacts. Any light received must traverse intermediates.

Of 256 exploratory trials, 26 had both a two-edge group and a more distant or disconnected group. Per-grain absorption was greater at two edges in 14. Add 1,792 new trials under the same conditions.

| Intervention | Two edges ahead within a world | Per grain at two edges | Per grain farther or disconnected |
|---|---:|---:|---:|
| Intact | 80 / 136 | 0.05433% | 0.01253% |
| Vibration erased | 55 / 136 | 0.000291% | 0.000295% |
| Uniform coupling | 69 / 136 | 1.88202% | 1.76699% |

Both groups were available in only 136 of 1,792 trials. The last columns average over 152 two-edge grains and 666 farther ones. With motion intact the mean within-world difference is 0.0405 percentage points of emitted energy, median 0.00160. A few strong receptions influence the mean. These data cannot identify individual paths or demonstrate that a grain reconstructed the map.

<a id="symmetry"></a>
## 5. Can a common past produce a different action?

[Sensitivity and controls](../resonance/index.html#symmetry) · [Exploration](../resonance/gain.csv) · [64 further trials](../resonance/twins.csv) · [64-cycle follow-up](../resonance/duration.csv)

### Three tests of sameness

1. **Body and inputs through first light.** At each contact compare the observers' entire states and their partners' prior states, including dark periods.
2. **Optical history.** Compare every past emission and absorption through the current reception, omitting the pending emission. Also compare both ends' fields, absorption counters, fuel and probe flags before each contact.
3. **Whole-world correspondence.** Check whether exchanging a grain and its counterpart preserves every future input. This is stronger than matching light.

Pair 24 grains of initial supply 1. Proposal orientation alone gives opposite spins. Fix A and B as the positive rotators of the first two pairs before seeing results. Their absolute angular velocities coincide. With uniform coupling and one contact per grain per round their crests coincide. Each computes its crest from its own rotation.

In `shelter` keep the first two pairs matched until first light and vary pairings among the other 20. Thereafter pair all grains randomly across opposite spin signs. The laboratory matches encounters. The sources have no A or B condition. Uniform coupling keeps clock and optical inputs alike while allowing different partner modes to affect $L$.

### Sensitivity

At the initial $g=1.16,\ \theta=0.72$ neither flashed on the next crest. In trials 1–32 we explored 10 gains and 12 thresholds and chose $g=1.08,\ \theta=0.30$ for frequent unilateral emission. Exploration kept emitters active without releasing light and inferred first crossings from crest amplitudes. This uses the lack of optical feedback on mechanics and sufficient fuel in the window. [Check against actual emission](../../research/aether-sea/src/lab/resonance/twins.rs). The following independent trials 33–96 emitted real model light.

| Crest after the first probe | Neither | A only | B only | Both | Matching optical inputs through decision |
|---|---:|---:|---:|---:|---:|
| Original sensitivity and uniform coupling | 64 | 0 | 0 | 0 | 64 |
| Only the surroundings differ | 8 | 15 | 14 | 27 | 64 |
| Common post-probe encounters across trials | 6 | 10 | 17 | 31 | 64 |
| Repeat first post-probe partners | 12 | 13 | 16 | 23 | 64 |
| Matched input across the whole world | 64 | 0 | 0 | 0 | 64 |
| Same full symmetry, gain 1.6 | 0 | 0 | 0 | 64 | 64 |
| Convert all vibrations to heat at first probe | 0 | 0 | 0 | 64 | 64 |
| Retain own modes only | 64 | 0 | 0 | 0 | 64 |
| Randomly mix observers before first light too | 0 | 8 | 7 | 49 | 64 |
| Remove pairing by spin after first light | 28 | 13 | 12 | 11 | 0 |
| Vibration sets coupling as well | 36 | 10 | 11 | 7 | 0 |

Mixing the observers gives equal light but different full states before first emission. In the last two rows no pair retained equal optical input through the decision. In the final row interval 1 need not be simultaneous for the two.

### First to emit or the only one?

With only the surroundings different, 29 / 64 pairs had one emitter at the next crest. By eight cycles both had emitted in every pair. In [trial 33](../resonance/witness.csv) B flashed in interval 1 and A in interval 2. Swapping their subsequent encounters exchanged amplitudes and emission times for all 64 pairs.

Follow up on trials 97–160, including two settings with one-sided emission through 64 cycles in exploration. Equal reception below counts unilateral pairs with matching optical histories up to the decision. Other emitters remain active, so later decisions can include different light from third parties.

| $g$ | $\theta$ | Neither emits in 64 cycles | One emits | Both emit | One emits with equal inputs |
|---:|---:|---:|---:|---:|---:|
| 1.16 | 0.72 | 64 | 0 | 0 | 0 |
| 1.08 | 0.30 | 0 | 0 | 64 | 0 |
| 1.25 | 0.72 | 0 | 4 | 60 | 1 |
| 1.60 | 0.90 | 0 | 5 | 59 | 0 |
| 1.25 | 0.72 with first crossing held | 0 | 0 | 64 | 0 |

In trial 113 with $g=1.25$ the first post-probe contact gave $L_A=+0.277801$ and $L_B=-0.169280$. By contact 35 both read $-0.057357055635$ to twelve decimals. The emitters still moved oppositely. The motion accumulated before a crest matters along with the partner met there.

- Exchange A and B’s subsequent encounters and B alone flashes at interval 2. Convert all six modes in every grain to heat at first light and both flash in interval 1.
- Holding every emitter at its first crossing catches A at 19 and B at 35. Both flash at 37. This changes third parties too and can disturb the optical match.
- [Extend just this case to 8,192 cycles](../resonance/runout.csv). B's largest absolute amplitude at a crest under the original rule was 0.713941. Only A sent an extra probe. B retained about 0.121 in its source, about $3.53\times10^{-7}$ in the work reserve and zero displayed vibrational energy. Absolute errors at checkpoints stayed below $5\times10^{-13}$ for total initial energy 12.

At $L=0$ the multiplier near $x=0$ is $1+w(g-1)$. With $g>1$ small differences can grow. Isolated fixed points solve $x=\tanh(gx)$. For $g=1.25$ the nonzero solutions are about $\pm0.7104$, inside the threshold. Forcing, finite work and the crest gate all matter. An 8,192-cycle observation establishes no infinite-time stability.

<a id="double"></a>
### Exact symmetry of the world

Identical states updated by the same deterministic law with identical ordered inputs give identical outputs and next states. This holds by induction over paired contacts. Even $g>1$ cannot amplify an exactly zero difference.

Rebuild [the earlier double world](ETHER_ORIGIN.md#cover) with grains lacking partner memory. In [`double`](../resonance/double.csv) prepare two groups of 24, each with 12 positive rotators. At dark layer 56 change two same-sign contacts among four grains in just one copy to two opposite-sign contacts. Keep these four away from the other ten positive observer pairs through first light. After first light randomly cross proposals between copies and verify connectedness of all 48 grains.

| Dark intervention | Equal input and one extra probe at next crest |
|---|---:|
| Fully matched | 0 / 640 |
| Change four grains once | 3 / 640 |
| Exchange the disturbed side | 3 / 640, all reversed |
| After rewiring erase vibration at first light | 0 / 640 |

One pair each in trials 304, 313 and 340. The denominator counts ten pairs in each of 64 worlds. We changed other grains' encounters without injecting observer noise or naming an emitter. We saw no spontaneous divergence from complete symmetry.

<a id="free"></a>
### Without ever matching encounters

In the [random birth follow-up](../resonance/free.csv), 24 grains meet uniformly with no matching. Within each world compare all grains that sent their first probe and reached the next crest. Compare absorption at both. With initial supply 1 and variable coupling, only five grains across 32 worlds reached the second crest at the original cutoff. Extend the same runs from 6,144 to 24,576 contacts.

| Initial supply | Coupling and sensitivity | Comparable pairs | One at next crest | Same first emission record | Same reception through decision |
|---:|---|---:|---:|---:|---:|
| 1 | Variable, original sensitivity | 2,112 | 0 | 0 | 0 |
| 1 | Variable, selected sensitivity | 2,112 | 1,021 | 0 | 0 |
| 1 | Uniform, selected sensitivity | 2,112 | 1,057 | 11 | 0 |
| 4 | Variable, original sensitivity | 1,655 | 0 | 1 | 0 |
| 4 | Variable, selected sensitivity | 1,655 | 594 | 1 | 0 |
| 4 | Uniform, selected sensitivity | 2,198 | 1,076 | 5 | 0 |

Even rounding each colour's energy in units of $10^{-4}$ or $10^{-2}$ for scoring only yielded no equal input through the decision. No condition gave a pair matching the entire body and partner states up to first light. Pairs in one world and conditions using a shared seed are dependent. These counts are not probabilities.

**Finding two observers with a common past was as difficult as making them behave differently.** Matched encounters show possibility. This sample could not estimate the frequency without matching.

<a id="limits"></a>
## 6. What the medium retained

Even with no name stored, similar motion can elicit a different response after a previous encounter. For as long as vibrations overlap and decay, light has near and far destinations. That does not recover individual identity or establish a unique space.

In distributed terms a heartbeat has uncertain origin, apparent proximity can favour transmission and identical reception histories can lead to different retries. Both may emit or both stay quiet. This supplies neither authentication nor exclusive election.

The six harmonics and plane orientation are still shared. The laboratory still supplies encounters. Even after erasing past vibration, spin and the emitters persist. Which movements must vanish before the world can no longer read sameness?

[Reproduction](../resonance/README.md) · [Observatory](../resonance/index.html#light) · [Research aim](../../ARCHITECTURE.md#research)
