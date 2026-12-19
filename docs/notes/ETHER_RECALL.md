# 32. Recall · Who decides when to shine and when to look?

[Replay the chain](../recall/index.html) · [Run the experiment](../recall/README.md) · [Previous study](ETHER_AFTERLIGHT.md) · [Paper](../paper/index.html#recall)

C absorbs two flashes. A absorbs one. The last light we put into the apparatus reaches a body at step 121. By step 641, C is shining. At 771, A starts to shine. A third instrument has no running clock until step 1,291. It completes a record at 2,254. In another run the same amount of light reaches A along a shorter path. A never shines and the clock remains at rest.

The steps belong to our notebook. The bodies receive none of those numbers.

In [Afterlight](ETHER_AFTERLIGHT.md) the experimenter chose a hold, opened the port, and told a recipient when to begin counting. Here we retain the ability to prepare light and choose materials. We remove the appointments. The question is how much of the timing survives as a consequence of the matter we made.

## 1. What we borrowed and what we supplied

In [`232 of *On the Change of Refrangibility of Light* (1852), p. 552](https://upload.wikimedia.org/wikipedia/commons/b/bc/On_the_Change_of_Refrangibility_of_Light_%28IA_jstor-108550%29.pdf#page=90), G. G. Stokes considers the transfer of energy from molecular motion into the surrounding matter and ether. We retain the possibility that light set something moving and the motion gave light back. Rayleigh's [*The Theory of Sound*, vol. I (1877), `30](https://upload.wikimedia.org/wikipedia/commons/2/27/John_William_Strutt%2C_3rd_Baron_Rayleigh_The_theory_of_sound_%281877%29.pdf#page=39) supplies a mechanical reason to try two nearly equal frequencies. His discussions of [forced motion](https://upload.wikimedia.org/wikipedia/commons/2/27/John_William_Strutt%2C_3rd_Baron_Rayleigh_The_theory_of_sound_%281877%29.pdf#page=60) and [resonance](https://upload.wikimedia.org/wikipedia/commons/2/27/John_William_Strutt%2C_3rd_Baron_Rayleigh_The_theory_of_sound_%281877%29.pdf#page=75) motivate the other test, a drive applied to a moving body.

Neither source specifies our material. The two fixed polarizations, absorption map, common radiating velocity, yield law, separate incoming guide and funded local clock are hypotheses of this experiment. The optical field transports directional energies. Its carrier phase was lost before this stage. A drive frequency refers to intensity modulation. A phase inside the absorber belongs to mechanical motion.

We call a release **unprompted** if all incident light has ended, there was a genuine dark interval, and the subsequent release draws its energy from motion left by earlier contacts. A stronger test of a **prompted** return is that more energy leaves than the *entire* later input could provide. Both tests concern the source. B must still take light out of the sea, turn and finish. Only then is there a record to interpret. The word *recall* here describes this operational sequence.

Read the [first design](../recall/PROTOCOL.md), [harmonic and identification controls](../recall/FOLLOWUP.md), [third-body experiment](../recall/CHAIN.md) and [weak-leak test](../recall/LEAK.md) in that order. Each follow-up names the earlier observations available when it was written.

## 2. A body without an appointment

[Bench::step](../../research/aether-sea/src/continuity/local/afterlight/recall.rs) takes no argument. It advances the prepared guides, contacts, radiation, transport and receiver. One step has duration $h=1/r$. The primary mesh has $N=r=240$. Each input guide translates one cell per step with vacuum behind its initial profile. Distance thus encodes an incident delay. Nothing reaches into a body later to change its coefficients or open a shutter. The laboratory counts $k=1,\ldots,10r$. A contact at distance $d$ occurs at the beginning of step $1+rd$. We inspect the projection at $(k-1/2)h$.

For one polarization let the incident directional energies be $e^+,e^-$. Put

$$
z=\frac{1}{\sqrt 2}(\sqrt{e^+}+\sqrt{e^-},\sqrt{e^+}-\sqrt{e^-}),\qquad E=\|z\|^2=e^++e^- .
$$

Each of the two permanent modes $m=(q,v)$ starts at zero. At every contact, including repeated contacts on the same mode, set

$$
c=e^{-12E},\quad s=\sqrt{1-c^2},\quad
m'=cm+sz,\quad H_{\rm contact}=\|cz-sm\|^2 .
$$

The two outputs together have energy $\|m\|^2+E$. An empty packet leaves motion alone. A strong new packet can turn earlier motion into heat. An arbitrarily long list of past encounters has to fit into four real coordinates. The laboratory chooses the input polarization. The body never allocates a slot per event.

In each half step apply a clockwise rotation by $\pi f_i h$ in the $(q_i,v_i)$ plane and an amplitude factor $\exp(-\lambda h/2)$. The lost norm squared becomes heat. Between the half steps put

$$
V=(v_1+v_2)/\sqrt2,\quad P=V^2,\quad
Q=(1-e^{-64h})\max(P-Y,0),\qquad Y=0.54 .
$$

Replace $V$ by $\operatorname{sgn}(V)\sqrt{P-Q}$, retaining the difference velocity. Both positions stay fixed during this loss. That pays exactly $Q$ for outgoing light. No crossing flag is kept. The separate-port control uses $P=(v_1^2+v_2^2)/2$ and rescales both velocities by $\sqrt{1-Q/(2P)}$ when $Q>0$. It retains each individual term and removes $v_1v_2$. Intrinsic loss $\lambda$ is zero unless varied.

The yield is decisive. A single unit on one polarization has $P\leq 1/2$. It **cannot** shine through the sharp port. This is a constraint we chose. When two modes are occupied, their common projection may exceed the same yield. Whether they will reach it and when they do are dynamical questions.

## 3. A later light can release an earlier one

Give A two four-turn modes. At distance 0.25 place one balanced unit on the first polarization. Starting one unit of flight behind it, put 480 weak packets on the second. Their energies sum to 0.08. In order along the train they are proportional to

$$
[1+\cos(2\pi(\nu(j+1/2)/r+\phi))]^p,\qquad j=0,\ldots,2r-1 .
$$

The main experiment uses $p=4$. [Vary the envelope](../recall/index.html#cue) at fixed total energy. Unless specified, these and subsequent source amounts use local energy units.

| Preparation | First radiation | Total by time 10 | After the final input |
| --- | ---: | ---: | ---: |
| Four cycles per unit, aligned | 374 | 0.19815626 | 0.02069044 |
| Same drive shifted by half a turn | — | 0 | 0 |
| Same energy spread evenly | — | 0 | 0 |
| Five cycles per unit | — | 0 | 0 |
| Only the first impact, or only the train | — | 0 | 0 |
| Both inputs on the same axis, or separate ports | — | 0 | 0 |

The aligned response starts during the train, which ends at 780. At least **0.11815626** of the emitted energy must be old, to the precision shown. The first mode ends with 0.82195328. The second ends with 0.01797326. Contact heat takes 0.04191721. Together with the outgoing light they account for 1.08. Exact sums use [the unrounded rows](../recall/source.csv). Less output than the later input would leave the old contribution undecided.

In the aligned sweep the largest response follows the material through three, four and five turns per unit. Other phases can move the maximum off resonance. There is also a response of 0.07152 at two cycles in the four-turn body. The [spectrum check](../recall/spectra.csv) finds a normalized Fourier component of 0.4 at four cycles in this incident profile. With $p=1$ that component falls below $10^{-13}$ and the response vanishes. The simpler four-cycle drive still gives 0.102469. The lower peak did not require a new material frequency.

## 4. A return in the dark

Prepare half a unit at 0.25 and half at 0.375, on different axes. The frequencies are 4 and 4.25. Both contacts are balanced. The first mode has turned halfway around when the second starts. Steps 61 and 91 are the only inputs. The [mechanical trace](../recall/course.csv) is dark through step 350. **259 whole empty steps** separate the last impact from the first radiation at 351. The total return by ten units is 0.453852. A full unit alone on either axis, either half alone, two hits on one axis, equal frequencies, the separate port and intrinsic loss 0.2 all give zero through the same horizon.

We can predict the first escape without integrating the emission law. Just after either half payment its mode has squared norm $M=(1-e^{-12})/2$. Let $u$ run from the second contact and $\Delta f=f_2-4$. Until the first loss,

$$
P(u)=\frac{M}{2}[\sin(2\pi f_2u)-\sin(2\pi\,4u)]^2
\leq M[1-\cos(2\pi\Delta f u)] .
$$

For $\Delta f=0$ the projection vanishes. Otherwise the envelope cannot admit radiation earlier than

$$
u_{\min}=\frac{\arccos(1-Y/M)}{2\pi|\Delta f|}.
$$

Here the bound is 1.050988 time units after contact. The first sampled midpoint above yield is 1.085417 units after contact. The [independent test](../../research/aether-sea/tests/recall.rs) compares the free projection and its first crossing at eleven splittings and four step sizes. The envelope alone cannot pick the tick. The faster oscillation matters too. Changing the second frequency from 4.25 to 4.03125 moves the first flash to 2,122. Changing the separation from 1/8 to 1/4 at the original frequencies moves it to 129.

| Steps per unit | Train, first step | Train, output | Dark, first step | Dark, output |
| ---: | ---: | ---: | ---: | ---: |
| 240 | 374 | 0.198156 | 351 | 0.453852 |
| 480 | 748 | 0.199178 | 701 | 0.453805 |
| 960 | 1,495 | 0.199442 | 1,400 | 0.453856 |
| 1,920 | 2,989 | 0.199499 | 2,800 | 0.453865 |

[Watch the two motions](../recall/index.html#dark). This delayed release is deterministic. The beat advances without new illumination. The hard port keeps the interval exactly black. Without the yield the first impact shines at step 61. The energy of the second impact is substantial, so subtraction of its entire energy from the return gives a negative number here. The evidence for joint motion comes from the single-input and cross-term controls.

## 5. The light that starts a clock cannot also be its first reading

Use the [earlier local sea](../backaction/METHODS.md) with two travelling streams and driven strain. The initial activity is one, divided equally between the streams. Light, deposits, strain and travelling history start empty. No old field or direct view of the input guide reaches B. The source at $-1/6$ of a turn divides $0.05 Q$ equally between directions, expressed as $0.05NQ/2$ per local stream. The sea advances. B absorbs at $+1/6$. There are at least $N/3$ hops, counting the emitting update. The first strictly positive withdrawal can be extraordinarily small. It is a numerical support bound, a poor measure of a readable arrival.

The [eye](../../research/aether-sea/src/continuity/local/afterlight/recall/eye.rs) takes a fraction $ag/(1-g+ag)$ from each stream, with $a=\pi h/\Delta x$. The sheet strength $g$ is 0.15 waiting, 0.65 recording and zero after completion or exhaustion. This form accounts for repeated opportunities while a ray remains at the same site. In the shutter control multiply $g$ by $\operatorname{clip}(2(\rho-2.5),0,1)$ at local activity $\rho$. All B amounts use **whole-sea units**. One source unit equals 0.05 of these.

1. While waiting, the spring loses amplitude at rate 0.04. Add the withdrawal to its squared displacement at rest. The pilot has been absorbing all along. The first deposit to take the spring to $10^{-6}$ goes entirely into motion, including any excess.
2. On subsequent steps, accumulate actual withdrawals into the current bin. Turn the spring at $0.8+0.4\rho/(1+\rho)$ cycles per unit, subject to the same damping. Close one bin at each velocity reversal. At less than a quarter of the activation energy, the spring can no longer count.
3. Expose a record only after eight reversals. An inert spring, an exhausted one and a working clock interrupted by the end of a run all give the reader an empty record after the header. The laboratory can distinguish those failures.

| Primary run | A radiates | B first pays | B starts | B finishes |
| --- | ---: | ---: | ---: | ---: |
| Two old impacts | 351 | 430 | 822 | 1,788 |
| Weak train | 374 | 453 | 942 | 1,905 |

Both finish on the four tested $(N,r)$ meshes of (120, 240), (240, 240), (240, 480) and (480, 480). Clock loss 0.45 exhausts both after three bins. A rate factor of 0.4 leaves five and four bins, respectively, at the horizon. The old moving background with its activity shutter admits no first payment in either case. The [97 runs](../recall/world.csv) and [sampled clock states](../recall/timeline.csv) keep those outcomes. The largest absolute residual in the whole-sea energy audit is $1.34\times10^{-13}$ or smaller. Driven strain has its own work and heat account with residual below $1.4\times10^{-15}$. The optical ledger is closed. An external work term for strain, a cost-free register and heat sinks remain.

## 6. Which part of darkness belongs to the detector?

Replace $\max(P-Y,0)$ by

$$
\tfrac12\bigl[P-Y+\sqrt{(P-Y)^2+4w^2PY}\bigr] .
$$

At any positive width $w$, positive projected motion leaks. In the dark experiment at width 0.0001 the first radiation moves from 351 to 61, while the cumulative output still reaches $10^{-6}$ local units at 351. That diagnostic belongs to the laboratory. To test B we instead [crossed five widths with three starting costs](../recall/leak.csv) and propagated the leakage all the way through the moving medium.

| Dark preparation at 240 / 240 | First light from A | First $P>0.54$ | B starts at cost $10^{-6}$ | B starts at cost $10^{-12}$ |
| --- | ---: | ---: | ---: | ---: |
| Sharp | 351 | 351 | 822 | 530 |
| 0.0001 | 61 | 351 | 822 | 529 |
| 0.001 | 61 | 351 | 822 | 411 |
| 0.01 | 61 | 351 | 819 | **304** |
| 0.1 | 61 | — | 685 | 253 |

At 0.01 the sensitive clock begins **before the body's projection crosses the original yield**, on all four meshes. The first payment on the primary grid is at 140. Light from the crossing itself cannot arrive before 430. Nothing has outrun that front. At 0.001 the claim that the clock beats the fastest possible arrival holds on only two of the four meshes. When both sources of light are already within reach, timing alone cannot assign the cause.

Even the two equal frequencies at width 0.0001 let the most sensitive eye finish on all four meshes. On the primary grid its clock starts at 717 and finishes at 1,678. All eight bins together hold only $4.27\times10^{-11}$, which rounds to eight zeros at eight decimal places. A paid zero-looking record differs from a missing record.

Of the 225 deliberately mixed controls, 43 clocks stay at rest. In 86 runs the clock starts and the old yield is never crossed. In 18 it starts before any light from the crossing could arrive. The other 78 starts are in reach. Of the 86 starts without a crossing, 85 finish. These are counts on a selected grid of parameters. [Change the instrument](../recall/index.html#leak). The first flash, the first strong motion and the first usable local time have come apart.

## 7. Let one return prompt another

Remove the shaped train. Upstream, C is a second instance of the same two-mode [body](../../research/aether-sea/src/continuity/local/afterlight/recall.rs) with frequencies 2 and 2.125. It receives two old half payments at 0.25 and 0.50. A receives one unit at 0.25. The experiment supplies no further light. Only one sixth of C's output goes into a [finite path](../../research/aether-sea/src/continuity/local/afterlight/recall/link.rs) to A's vacant polarization. The rest escapes. The path starts empty. We advance C, the path, A, the sea and B online. The input to A is a stream of actual emissions from C.

C first shines at 641. The energy delivered to A is 0.0757189484 in every primary trial. The frequencies add to 4.125, an interesting candidate because the common velocity is squared. Each of A's two modes has the same frequency. Compare two values and two flight times.

| A turns per unit | Flight | First delivery | A output | B |
| ---: | ---: | ---: | ---: | --- |
| 4 | 6/48 | 671 | 0.190748 | Full |
| 4 | 12/48 | 701 | 0 | Waiting |
| 4.125 | 6/48 | 671 | 0 | Waiting |
| 4.125 | 12/48 | 701 | 0.238889 | Full |

The short path and long path exchange outcomes. In the last row the old motion in A contributes at least 0.16316965. B's first payment is at step 850. Moving the initial light back by 180 empty steps leaves B counting when the run ends. [Continuing the very same apparatus](../../research/aether-sea/tests/recall.rs) lets it finish with the same record. A late answer is distinct from an oscillator that could never turn.

[![The eight frequencies by thirteen path lengths. Four outlined cells exchange silence and a finished record.](../recall/chain.svg)](../recall/index.html#chain)

On the [104-point grid](../recall/chain.csv) A shines in 54, returns more than it received from C in 22, and leaves B with a finished record in 32. In 22 other cases B is still turning. In 50 it never starts. The excess test and the unfinished count happen to have the same total. Of the 22 cases with excess radiation, 21 leave a complete record and one is still counting. For all 26 points at 4 and 4.125 the other three meshes agree on whether A shines, whether its output exceeds the cue and whether B finishes. The numerical times and amounts vary.

Suppress A's old payment, close the path, or give C equal frequencies. In all three controls A remains dark at all four selected settings. A path with fixed connectivity still encodes flight time. We have obtained a light cue without prescribing the phase of a late train. The number of bodies, their placement and the direction of influence remain external choices.

## 8. Can a record identify a past with no date?

For a separate [identification challenge](../recall/histories.csv), return to the nine two-stroke preparations from [Afterlight](ETHER_AFTERLIGHT.md). Use the old negative aperture at 8.75 to obtain just the directional imbalance

$$
x=\frac{\sum 2qv}{\sum(q^2+v^2)} .
$$

This earlier operation prepares a number. Neither the old field nor its time goes into the new receiver. Use $e^\pm=E(1\pm x)/2$ in one packet of fixed energy. For a prompted test vary the first packet in nine ways. For the dark test use all 81 ordered pairs. A single [calibration library](../recall/library.csv) mixes the families. The other process has only that library, its rounding rule and eight deposits. It has no label identifying a prompt, no solver index and no indication of how long it had to wait. The scorer alone compares the answer with the preparation.

| Challenge at eight decimal places | Exact rule | Nearest rounded record, sum of absolute differences |
| --- | --- | --- |
| Same 90 calibration cases | 90 correct | 90 correct |
| Add 180 initial dark steps | 90 correct | 90 correct |
| Increase the gap by 1/16 | 81 outside, 9 missing | 67 wrong, 14 ties, 9 missing |
| Clock 1% faster | 90 outside | 2 correct, 88 wrong |
| Settled background or coarser mesh, separately | 90 outside each | 2 correct, 88 wrong each |
| Replace every imbalance by zero | 2 correct, 88 wrong | 2 correct, 88 wrong |
| Half-turn shift of the train, nine cases only | 9 missing | 9 missing |

Matching the calibration cases shows separation under those conditions. At six places the nine prompted records collapse to three patterns and the 81 dark records to six. Only three answers remain unique. In the [blind process](../../research/aether-sea/src/lab/backaction/afterlight/recall/reader.rs) the old pair `+-` then `-+` gives 34 candidates. Speed up B by 1% and force the nearest answer at eight places. It reports `-0` then `+-`. [Try the wrong history](../recall/index.html#read).

There is an ambiguity even with ideal precision. An initial imbalance of $+1$ or $-1$ selects an angle of $+\pi/4$ or $-\pi/4$. Give the positive input an extra $1/16$ of time before the second contact. At four turns per unit that adds exactly a clockwise quarter turn. In the lossless sharp case the states now coincide. Neither could have radiated, and the second contact occurs at the same time. Every later deterministic update thus receives the same motion and light. The discarded contact heat was equal too.

The [two rival inputs](../recall/twins.csv) differ by at most $1.12\times10^{-15}$ per mechanical coordinate just before contact. The largest bin differences are $3.26\times10^{-19}$ for the train and $5.43\times10^{-20}$ in darkness, or smaller. Giving them the same age, moving the early one one more step or adding intrinsic loss 0.01 breaks this particular equality.

## 9. What has become internal?

There is no release date, observation appointment or command to recall a named event. There is still a supplied medium, a common numerical update, an initial spacing, selective coupling, a material yield, an always exposed pilot and a finite end to the experiment. A secondary reader has a dictionary we constructed. The first flash and last answer have very different dependencies.

C can disturb a still-moving A and A can wind a clock in B. Nothing inside this apparatus can consult the list of times at the top of the page. In one pair of worlds an earlier impact from the other direction gives exactly the same later state. A more precise clock cannot recover a distinction the motion itself no longer contains.
