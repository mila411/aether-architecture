# 31. Afterlight · A past the second eye never saw

[Open the observatory](../afterlight/index.html) · [Run the experiment](../afterlight/README.md) · [Previous blackout](ETHER_BACKACTION.md#7-what-is-left-when-all-the-old-light-is-gone) · [Paper](../paper/index.html#afterlight)

An eye takes light out of a moving medium. Suppose that payment sets the eye itself in motion. Can a second eye learn something about an event it missed, using only light radiated by the first?

**A limited yes.** In a new receiving world, nine different histories leave nine distinguishable eight-bin records, even after equalizing the energy at every emitting site. Equalizing the phase of that motion as well leaves one record. In the original world the nine histories can remain distinguishable even when the first eye emits nothing. We need both experiments to tell a memory carried by the eye from a memory already in the room.

## 1. Which part came from a source?

In [*On the Change of Refrangibility of Light* (1852), p. 552, ``232–233](https://upload.wikimedia.org/wikipedia/commons/b/bc/On_the_Change_of_Refrangibility_of_Light_%28IA_jstor-108550%29.pdf#page=90), G. G. Stokes considers molecular motion giving up its energy to surrounding matter and to the luminiferous ether. The interesting possibility here is that an absorber can continue to move and disturb the medium again.

A much later experiment by [Fiore, Dong, Kuzyk and Wang (2013)](https://arxiv.org/abs/1302.0557) used external writing and readout pulses to exchange an optical excitation with a mechanical mode. They tested optical coherence. Our incoming variables are two **energies**. They have already lost the optical carrier phase. Our phase is the angle of an internal mechanical oscillation constructed from them.

The particular conversion below is our hypothesis. Stokes supplies no such matrix. We omit colour, spontaneous quantum transitions and a coherent read beam. The [local transport law](../backaction/METHODS.md) and its driven strain come from the preceding experiment. Memory will mean a difference in a later optical record under a specified intervention and precision.

## 2. What the first eye keeps

Use the `wave` medium. The phase circle has $N=240$ sites, $r=240$ steps per unit time, radius $N/2$ and one tick of delay per cell. Start with $1+0.02\cos x$ split equally into the two directions for both activity and light. The [writer](../backaction/METHODS.md#the-writer) acts during $[7.45,7.55)$ and reverses during $[8.45,8.55)$. Each local command has integrated magnitude 0.08 at its centre. The two characters in `00`, `+0`, `-0`, `0+`, `0-`, `++`, `+-`, `-+` and `--` are the signs on the negative and positive sides. Zero leaves that side unwritten. We call the **new** late counter B. It did not take either original sample.

At 8.75, check for a resolved pair. Only A, on the open negative half-circle, absorbs. With activity density $\rho$, let $g(\rho)=\operatorname{clip}(2(\rho-2.5),0,1)$ and $f=g/4$ there, zero elsewhere. For incident directional energies $e^+,e^-$ an initially empty [mode](../../research/aether-sea/src/continuity/local/afterlight.rs) receives

$$
a=\sqrt{f e^+},\quad b=\sqrt{f e^-},\quad
u=(a+b)/\sqrt{2},\quad v=(a-b)/\sqrt{2},\quad
e^\pm\gets(1-f)e^\pm .
$$

The squared norm $M=u^2+v^2=f(e^++e^-)$ is the local payment. The mean over the circle gives its energy in units of the original light. This agrees with the sum of A's three charges in the [earlier instrument](../backaction/trials.csv). The new modes start empty. We never spend an old stationary deposit.

There is a deliberate bias in this hypothesis. Given $(u,v)$ immediately after capture, one could reconstruct both absorbed streams by squaring $(u+v)/\sqrt{2}$ and $(u-v)/\sqrt{2}$. We have **built in** the ability to keep directional information. Whether it survives emission, transport and B's aperture is open. The `reverse` control exchanges the incoming streams immediately before absorption. This changes $v$ to $-v$ with exactly the same energy and displacement. It is an extra intervention separate from the nine histories.

During a dark hold $h$, the port is closed. Rotate $(u,v)$ by $-\omega h$ and multiply both by $\exp(-\gamma h)$. At coupling the equations are

$$
\dot u=\omega v-\gamma u,\qquad
\dot v=-\omega u-(\gamma+\kappa)v,\qquad
\dot M=-2\gamma M-2\kappa v^2 .
$$

Use $\omega=2\pi$, $\kappa=2$, $\gamma=0$ unless varied. One step applies half of the isotropic loss, half a rotation, the full radiative loss, half a rotation and half of the isotropic loss. The emitted amount is $v_{\rm mid}^2[1-\exp(-2\kappa/r)]$ at the radiative substep. Deposit half into each travelling stream at the same site. The isotropic loss goes to heat. The laboratory chooses when the port opens. After that the mode alone pays for its emission. Its location is fixed on the phase mesh.

The [analytic check](../../research/aether-sea/tests/afterlight.rs) starts at $(1,0)$ with $\gamma=0$. Halving the step from 1/120 through 1/960 reduces the error at time 0.75 by a factor above 3.9 on each refinement against $\ddot u+2\dot u+(2\pi)^2u=0$. With rotation disabled, the initial displacement remains trapped. With a lossless half-turn **both** coordinates reverse. The subsequent linear motion stays opposite, so $v^2$ makes these two states exactly indistinguishable to an intensity receiver in identical surroundings.

## 3. How to give B no part of the original event

The decisive [isolation](../../research/aether-sea/src/lab/backaction/afterlight/field.rs) is an intervention. Send all uncollected light to a sink. Transfer only the array of modes into a separate world with the same phase registration. A's activation pattern, old signals, strain, deposits and writer labels stay behind. The array still has a geometry. A shared origin and a clock are resources.

For `settled`, prepare B's medium with its own `00` history, remove its light, then let activity, strain and signals evolve for half a unit in darkness. This is the longest delay on the circle. [Check every queued source sample](../../research/aether-sea/src/lab/backaction/afterlight/hosts.rs) for zero and rebuild the moving sums. A turns freely for that half-unit. At release B's medium has its own moving strain and zero radiant energy. The same receiving state is used for every A.

Each tick, A radiates, the medium advances and B absorbs. In the disjoint arc $[\pi/6,\pi/2]$ let $w_i$ be the fraction of cell $i$ inside it. Take $1-\exp(-4w_i g(\rho_i)/r)$ of the local light. A fixed detector uses $g=1$. B's entire evidence is **eight successive half-unit deposits** starting at release. Only these eight scalars cross the process boundary. An unseen release delay and an unknown start of the sampling window are different problems. We still supply the start of the window.

[These traces](../afterlight/course.csv) and [receiver controls](../afterlight/hosts.csv) use `+-`, ordinary incidence on the primary mesh. Each receiver except `free` uses its local activity gate.

| What belongs to the receiver at preparation | Last open step out of 960 | Energy received by 4 |
| --- | ---: | ---: |
| `free`, fixed detector in the cold copy | 960 | 0.002134081 |
| `eye`, activity alone | 137 | $1.109\times10^{-11}$ |
| `strain`, activity and its own strain and rate | 920 | 0.000070176 |
| `rays`, activity and its own delayed samples | 332 | 0.000002980 |
| `awake`, both channels, no settling | 960 | 0.001743795 |
| `settled`, both channels followed by half a unit of darkness | 960 | 0.001039856 |
| `off`, settled receiver with A quenched | 336 | 0 |

The activity gate of the first cold eye closed too early. All 18 records round to zero at nine decimal places on the primary grid. A brighter `awake` result includes 4,878 drift clips across cells and steps. The settled example has none. The `warm_eye` control inherits the actual old background and clips 4,902 times. It cannot demonstrate transmission through the body alone.

### An energy audit

For the settled example A takes 0.050819318684, leaving 0.949180681316 at the sink. The first possible arrival is step 44, since the optical update moves at most one cell per step. The first positive receipt is on step 44. The running charge first reaches $10^{-12}$ on step 90.

| Location at time 4 after coupling | Energy |
| --- | ---: |
| Still bound in A | 0.000015486440 |
| Heat from A | 0 |
| Moving through B's world | 0.049763975936 |
| Absorbed by B | 0.001039856308 |

Cumulative emission, 0.050803832244, is the sum of the last two rows. Counting it again would double the optical transfer. At [time 20](../afterlight/tails.csv) the largest residual site energy is below $4\times10^{-18}$ in all 16 continuations. The direct and reversed witnesses have then radiated the same total to within $4\times10^{-16}$ of each other. B's cumulative difference, direct minus reversed on the primary mesh, is still $-3.016\times10^{-7}$ for the settled receiver and $+1.518\times10^{-6}$ for the cold fixed detector. Much of the light is still travelling.

Across the archived runs the largest recorded activity or optical balance residual is below $4\times10^{-13}$. The strain work balance closes to $1.6\times10^{-15}$. The latter counts a separate **external drive**, as in the [previous work equation](../backaction/METHODS.md#payment-work-and-the-next-exposure). No closed thermodynamics for the underlying medium or the cost of the apparatus follows.

## 4. Remove the brightness map

In `settled` the 18 ordinary and reversed cases all have different receipts at seven decimal places. Reset every mode to $(\sqrt M,0)$ and **nine** records still survive. Different histories energize different sites. Swapping the streams just before absorption could only establish that an imposed reversal can be remembered.

To isolate the original strokes, run the [extra control](../afterlight/ENVELOPE.md). On a separate pass over the nine direct inputs take $C_i=\min_{\rm code}M_i$. Freeze that array per mesh. On fresh exposures retain $\min(M_i,C_i)$ at each site, sending surplus to heat. Either scale both coordinates together (`phase`) or put that energy entirely into positive displacement (`level`). This uses knowledge of the laboratory family. It is a passive ceiling with no ability to fill an underpaid site.

There are [288 rows](../afterlight/envelope.csv) across two receiving apparatuses, four meshes, two phase preparations and 18 inputs. No site falls short. The largest local error in the common energy map is $3.34\times10^{-16}$ or less. On the primary mesh the 18 positive sites hold 0.045247879062 in total after clipping.

| Cells / rate / lag | Direct histories with distinct tapes at 7 places | Joint cases with a unique match at 7 | At 8 | Distinct records after reset at 8 |
| --- | ---: | ---: | ---: | ---: |
| 160 / 160 / 1 | 8 of 9 | 13 of 18 | 18 | 1 |
| 240 / 240 / 1 | 9 of 9 | 14 of 18 | 18 | 1 |
| 240 / 480 / 2 | 8 of 9 | 14 of 18 | 18 | 1 |
| 480 / 480 / 1 | 9 of 9 | 12 of 18 | 18 | 1 |

The first count is the size of a set, so a single colliding pair among nine gives eight. The next two counts include only cases without a rival. All four meshes keep the retarded signal speed $2\pi$. At eight places all nine direct histories separate in each, and each reset group has one **bit-identical** tape. The cold fixed aperture also gives 18 versus one at eight places. On the primary grid the settled eye distinguishes 14 joint cases at seven places using time bins, only four by rounding the total at that precision. At eight places even the total separates all 18. There is no universal advantage to counting bins.

Under the common energy map the settled receipt of `+-` is 0.000727544912 and that of `-+` is 0.000727787348. That ordering holds on all four grids. It reverses with the fixed detector on its cold background. These are two different apparatuses. [Try the phase reset](../afterlight/index.html#phase) before assigning a meaning to a larger reading.

## 5. A reader can inherit a mistake

The [reader](../../research/aether-sea/src/lab/backaction/afterlight/reader.rs) rounds each bin in units of the initial energy. A fully zero record is missing. Exact matching keeps only the signs and incident direction on which all matches agree. The following **transfer** experiment uses the ordinary `settled` records, without the common ceiling. Freeze all 18 primary-grid templates before changing the writer. The question here is recovery of the two stroke signs.

For `guard` use seven places. If $t$ is a template, let $D(t)$ be the smallest Manhattan distance in integer bins to a template with different signs. Accept only if $2\lVert b-t\rVert_1<D(t)$. This rule can refuse a reading. The diagnostic `shape` first divides each *unrounded* receipt by its total and then uses the same rule. It requires additional measurement precision.

| Challenge to the frozen library | Correct signs | Wrong signs | Abstentions |
| --- | ---: | ---: | ---: |
| Ten changed conditions, exact | 9 | 0 | 171 |
| Same, guard | 148 | 12 | 20 |
| Same, shape | 148 | 0 | 32 |
| Other three meshes, guard | 39 | 2 | 13 |
| B has its own nonzero history, guard | 6 | 40 | 98 |
| Same changed B, shape | 0 | 4 | 140 |

The [180 challenges](../afterlight/scores.csv) comprise 18 cases per condition, including some unchanged controls such as `00` under altered stroke strength. For `guard` the correct/wrong/abstaining counts are 12/2/4 at each of ±5% stroke strength, 14/2/2 and 14/1/3 at −0.0001 and +0.0001 ripple, 18/0/0 for each of ±1% source damping and ±one step of hold, and 12/4/2 and 12/1/5 at −1% and +1% detector gain. These are a finite deterministic grid, with no population accuracy implied.

An exact reader rejects every other-mesh repetition under that frozen calibration. Per-grid separation and transfer are different tests. The outsider `X0`, a single positive stroke with no reversal, is rejected by exact matching. Both permissive rules call it `+0` in both directions. In the [receiver cross](../afterlight/hosts.csv), B's own `0+` makes `guard` report `+0` even when A saw `00` direct. We excluded B's `00` repetitions from the 144 changed receivers.

### A false past from an unknown age

A fixed sensor observes `0+` direct held for $9/32$ of a turn. At five places the eight integer bins are `0 1 8 25 45 62 74 82`. A reader assuming immediate emission finds one match, **`++` direct**. It assigns a stroke to the side that was silent. This example was selected after inspecting the [wait sweep](../afterlight/waits.csv). Recalibration on the coarser mesh and the shorter step gives no match at that resolution. The finer mesh gives `0+` reversed. This particular false history is sensitive to rounding.

Across 306 cases covering 17 holds from 0 through 1/2 the immediate reader gives 20 correct unique joint answers, nine wrong unique answers (seven sign errors), 16 ties and 261 rejections. Include all 17 ages in calibration without naming the actual age and the same example has four matching templates. At seven places the surviving templates agree on `0+` direct. At five places over that expanded library, 98 joint answers are unique, 208 tie and 281 recover the signs alone. [Change the hold](../afterlight/index.html#age).

With amplitude loss $\gamma=1/8$ throughout storage and emission, the isolated energy before release falls as $\exp(-h/4)$. At waits 0, 1, 2, 4, 8, 16, 32, 64 and 128, even with a fresh library at each wait, the numbers of unique joint records at seven places are 18, 18, 18, 18, 18, 16, 0, 0 and 0. At 32 all collide. At 64 all round to silence. The lifetime of a distinction depends on the instrument.

## 6. The receiving eye can close and open again

In the [power sweep](../afterlight/power.csv), use the ordinary absorbed profile. Lose energy only during the half-turn before release. To leave a positive fraction $f$ choose amplitude loss $-\log f$ for that interval. Quench for zero. Check the aperture at every tick of the four-unit exposure.

For `+-` direct at half energy the counter can accept light on steps 1–365 and 584–765. Its charge stops at $2.10939\times10^{-6}$ throughout **218 closed steps**, then rises to $5.01714\times10^{-6}$. At zero energy it opens on 336 steps yet receives nothing. At full energy it is open for all 960. All 18 primary cases at half energy reopen once, as do both `+-` directions on the three other grids. At three quarters only six of 18 reopen on the primary grid. The edge of this behaviour moves with resolution.

[![When the late eye can absorb, at five retained energies](../afterlight/shutters.svg)](../afterlight/index.html#gate)

The [full seven traces](../afterlight/shutters.csv) include step zero for orientation. Counts start on step one. The threshold 2.5 and the position of the arc belong to the apparatus. Reopening cannot establish that the observer who returned is the one who closed.

## 7. Put the counter back in the original sea

The transplant deliberately removed the competing past. Now [leave the world running](../../research/aether-sea/src/lab/backaction/afterlight/shared.rs). After A's ordinary absorption at 8.75, preserve the uncollected light (`lit`), or divert it all to a sink (`dark`). In both branches the original activity, strain and force history evolve uninterrupted for half a unit. At 9.25 a counter with no earlier readings begins its four units of observation. Its supporting material was present throughout.

The [216 continuations](../afterlight/shared.csv) cross nine histories, four meshes, two light conditions and three states of A. Radiate normally, erase mechanical phase at fixed local energy, or turn all of A's intake into heat. On the primary mesh the nine dark ordinary runs exactly reproduce the diagonal of the independent receiver cross. The new experiment makes the common history explicit.

### Following a contribution without tagging the physics

In this coupling the **total light** determines the transport and strain. Given that trajectory, transport is linear in each directional pair. A [second calculation](../../research/aether-sea/src/continuity/local/afterlight/trace.rs) uses its own passive activity slots, initially empty, to follow just the local additions. It advances with the same total light, checks the total streams, strain, rate and stationary deposit against the real calculation, then applies the real aperture fractions. Any divergence stops the trial. The actual eye reads only $b_1,\ldots,b_8$. The laboratory alone gets $r_1,\ldots,r_8$ for the returned part. Removing the audit leaves the same eight total readings in the [live test](../../research/aether-sea/src/lab/backaction/afterlight/shared.rs).

| Original world, `+-` on 240 / 240 | First receipt | First from A | Total at B | Attributed to A |
| --- | ---: | ---: | ---: | ---: |
| Lit, A shines | 1 | 46 | 0.456651597 | 0.000162163 |
| Lit, A quenched | 1 | — | 0.452448168 | 0 |
| Dark, A shines | 44 | 44 | 0.000969118 | 0.000969118 |
| Dark, A quenched | — | — | 0 | 0 |

At seven places the lit records distinguish nine histories even with A quenched, on every mesh. The dark quenched world gives only zero. When the dark A radiates, B's energy comes entirely from A. The dark medium still carries strain from the event. Only the independent control removes that path.

In the lit example the directly returned share is **0.0355% of B's receipt**. Yet switching A on increases the receipt by 0.004203429, **25.92 times** that share in energy units. Across 36 lit comparisons the ratio ranges from 17.59 to 26.68. This is a change in the collection of light already present. It creates no energy. A's emission changes the field that moves the remaining light, and also the material that opens the receiver.

### Exchange the openings

Unexpectedly, every lit eye opens for fewer steps when A radiates. The [follow-up](../afterlight/GATES.md) replays the complete sequence of fractions at each cell and step. An imposed sequence uses another world's information. It changes only the gate. Both absorption and propagation remain active. The [144 measurements](../afterlight/gates.csv) include the two natural cases and both crossed cases. Here $Y_{sg}$ is total intake, with $s$ indicating whether A shines and $g$ indicating which source state supplied the aperture schedule.

| `+-` on 240 / 240 | Gate from silent A | Gate from shining A |
| --- | ---: | ---: |
| Silent A | $Y_{00}=0.452448168$ | $Y_{01}=0.450956895$ |
| Shining A | $Y_{10}=0.458008452$ | $Y_{11}=0.456651597$ |

Substitute the shining aperture first. Intake falls by 0.001491272. Turn on the source under those same openings. Intake rises by 0.005694701, of which 0.000162163 arrives from A and 0.005532538 comes from a change in the older light collected. Take the other path and the source adds 0.005560284 before the aperture removes 0.001356855. The net increase is the same.

Both fixed-schedule source effects increase collection of **old** light in all 36 comparisons. At either fixed source setting, switching to the aperture of the radiating world reduces total intake. The interaction $Y_{11}-Y_{01}-Y_{10}+Y_{00}$ lies between 0.000131 and 0.000178. An attribution to a particular gate or trajectory must specify what was held fixed. [Try both paths](../afterlight/index.html#shared).

## 8. What we can claim

A motion in the first absorber can carry a distinction across an optical blackout. The later light can be the second eye's only source of energy and, in the isolation experiment, its only source of variation across histories. Even then the signs come from comparison with a supplied library. The recipient's motion can erase a difference or make the wrong history fit. In the original medium a very small return can change which part of an older field the new eye receives.

The experiments do not establish spontaneous formation of a detector, continuous personal identity, a unique account of the past, or the existence of a physical aether. The geometry, shutter, capture map, hold, release, calibration and synchronized bins were chosen. An informative next cut would let the material decide when to radiate and when to begin counting, leaving both decisions unknown to the reader.
