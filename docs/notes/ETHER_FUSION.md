# When two histories share one crest

[Reproduce the experiment](../fusion/README.md) · [Open the replay](../fusion/index.html) · [Previous experiment](ETHER_CONTINUITY.md) · [Next experiment](ETHER_BACKACTION.md) · [Paper](../paper/index.html)

At time 10.65 the three readings are **4.416122, 4.888731, 4.420175**. The earlier two eyes no longer exist as separate peaks. Reverse which window received which stimulus and the central value stays put. The two shoulders exchange places. Give the reader no way to tell one shoulder from the other and it can still recover the two kinds of experience in this example. It cannot assign them.

This result describes **a specified instrument in a constructed medium**. The words *observer*, *past* and *fusion* have operational meanings. An observer is an isolated bright interval with one resolved maximum and a passive local aperture. A past is a sequence of displacements at a phase window. A reunion requires previously separate bright intervals to become one interval with only one maximum on the sampled circle. Consciousness, a person, and a durable identity are outside the model.

## 1. The change to the medium

The [earlier motion](ETHER_CONTINUITY.md) could concentrate into a peak and divide. Repeating its instantaneous response or its first-order delay did not recover a single peak after the pair in the recorded unlit run through time 20. We tried a response that can overshoot. The time and damping were selected after exploratory runs that looked for reversals. This is an existence experiment with controls. Frequency estimates over a population of possible media would require a different design.

**Historical question.** In [*Treatise on Light*, ch. I](https://www.gutenberg.org/files/14725/14725-h/14725-h.htm), Huygens distinguishes propagated agitation from the travel of the material carrying it. His particles remain. [Thomson's *On Vortex Atoms*](https://www.cambridge.org/core/journals/proceedings-of-the-royal-society-of-edinburgh/article/abs/4-on-vortex-atoms/12A04500F99264C9BFB6B029DF7F798E) asks how organized motion might sustain material structure. Vorticity in an ideal liquid supplies no derivation of a diffusing phase density or of these reunions.

**Mathematical borrowing.** The two harmonic drifts and diffusion take their starting point from [Vlasov, Komarov and Pikovsky, Eq. 7](https://arxiv.org/pdf/1411.3204). Here all motion has one common spin. We treat the density as primitive. Reading, writing and partial erasure are distinguished following the experimental questions surveyed by [Keim and colleagues](https://arxiv.org/abs/1810.08587).

**New hypothesis.** Write $\langle f\rangle=\int_0^{2\pi}f\,d\theta/(2\pi)$, $Z_m=\langle e^{im\theta}\rho\rangle$ and $\langle\rho\rangle=1$. The coordinate is internal phase. The law between stimuli is

$$
\partial_t\rho=-\partial_\theta(v\rho)+D\partial_\theta^2\rho,\qquad
v=\Omega+\operatorname{Im}\!\left(2Z_1e^{-i\theta}-16q^2 Z_2e^{-2i\theta}\right).
$$

$$
\tau\dot q=p,\qquad \tau\dot p=|Z_1|^2-q-2\zeta p.
$$

The entire circle shares **one** strain $q$ and rate $p$. The forcing of that response is the square of collective coherence. The negative second harmonic lets the tendency to split lag behind the concentration which drives it. This choice of signs, gains, response, and optical law belongs to the experiment. No historical author is credited with it. The shared moment coupling is nonlocal. An external integration parameter and a phase circle remain.

The [Rust law](../../research/aether-sea/src/continuity/inertia.rs) takes a distribution and two real numbers as state. Its step has no branch on time, peak count, audience or previous observation. The initial distribution is $1+0.02\cos(\theta-\phi_0)$, $q=p=0$, with $D=0.1$, $\Omega=1$, $\tau=1$, $\zeta=0.05$ and $\phi_0=0$. Exact uniformity stays uniform in the zero-source control. The field is integrated with 48 positive harmonics and a common fourth-order Runge–Kutta step of 0.005, factoring out rigid spin. The [tests](../../research/aether-sea/tests/fusion.rs) restart the trajectory from its moments, strain and rate.

## 2. Two different experiences

The writer has a reference phase that the reader lacks. At times 7.5 and 8.5, take $x=\theta-\phi_0-\Omega t$ and $u(x)=[(1+\cos x)/2]^{12}$. Push the current measure forward by

$$
\theta\mapsto\theta+\sigma\,0.08\,[s_B u(x-0.85)-s_A u(x+0.85)].
$$

Here $\sigma$ is +1 on the first stroke and −1 on the second. Each $s$ can be +1, 0 or −1. The two signs set outward-then-inward, no local drive, or inward-then-outward. Between strokes the medium evolves, so reversing a displacement does not unwind the experience. This is a conservative injection of phase motion. It assumes phase-selective illumination. No packet carries a history string.

The windows never follow a detected observer. Just before the two strokes in the `+-` run, the intended peak's window weight was at least 0.97860 while the opposite window reached at most 0.000142 there. The nonzero tails remain in the calculation. These are point samples one integration step before a stroke, not integrated cross-talk bounds. Global coupling also communicates changes between the two sides. There is no drive after 8.5. See [the writer](../../research/aether-sea/src/lab/fusion/field.rs) and [beam audit](../fusion/check.csv).

## 3. Fusion is stricter than connection

The laboratory reconstructs connected intervals above 2.5 from each fresh snapshot. It orders a pair by signed phase relative to the instantaneous first moment. The labels A and B vanish during fusion. When they reappear, their ordering is defined anew.

| First sampled event | Unlit `00` | Opposite histories `+-` | What the instrument can read |
| --- | ---: | ---: | --- |
| One bright crest | 4.40 | 4.40 | One triple |
| Two separate eyes | 6.15 | 6.15 | Two triples |
| One connected interval again | 9.80 | 9.80 | Two peaks, no single reading |
| One maximum on the sampled circle | 10.45 | 10.40 | One triple |
| Two maxima again | 11.05 | 11.05 | Still connected |
| Two readable regions again | 11.35 | 11.35 | Two triples |

The [course](../fusion/course.csv) samples every 0.05. Times indicate the first frame satisfying the predicate. They are not exact transition times. The unlit control establishes that the apparatus need not write a past to produce reunion. At damping 0.075, `+-` formed a bridge at 9.85 and never reached a single-eye interval through 64. Merely naming a connected interval would have counted a false reunion.

The [scan](../fusion/scan.csv) varies the optical gate, damping, time constant, spectral order and response law. At floor 1.15 the first separation is lost to the detector. At 4 the first readable pair appears only after the strokes. Those conditions cannot certify two readable subjects during the preparation. With instantaneous or delayed strain the `00` record has no return through 20. The delayed pair itself first becomes readable after the scheduled stimuli, so the unlit comparison is cleaner.

| Damping | Single-eye intervals through 64, `+-` | First sampled single eye |
| ---: | ---: | ---: |
| 0.025 | 10 | 10.25 |
| 0.050 | 4 | 10.40 |
| 0.055 | 2 | 10.45 |
| 0.060 | 1 | 10.55 |
| 0.065 | 1 | 10.60 |
| 0.070 | 0 | — |
| 0.075 | 0 | — |
| 0.100 | 0 | — |

In the base run the intervals span 10.40–11.00, 15.75–16.25, 21.10–21.50 and 26.45–26.70 in sampled time. Both tested spectral resolutions give the same counts. Later, extremely faint extrema can change the count of **raw** maxima. The [episode file](../fusion/episodes.csv) reports how many frames in each optical interval also have exactly one raw maximum. This finite sweep locates a change of behavior in the tested family. It establishes neither an asymptotic cycle nor a critical exponent.

## 4. Which past can the eye read?

At a resolved maximum $\theta_*$ the aperture reads $\rho$ at offsets −0.32, 0, +0.32 radians. Only these three numbers pass to the [reader](../../research/aether-sea/src/lab/fusion/optics.rs). The reader has calibration from all nine histories at eight times, 126 examples in total. It rounds intensities before matching. It gets neither the sampling time nor side. The closest triples by squared distance must agree on a property to answer that question. Unknown inputs can receive a confident wrong answer.

| Time | Port | Early | Crest | Late |
| ---: | --- | ---: | ---: | ---: |
| 8.75 | A | 1.99007587 | 3.74875540 | 2.56883777 |
| 8.75 | B | 2.51562491 | 3.83748095 | 1.74384832 |
| 10.65 | Single | 4.41612224 | 4.88873135 | 4.42017482 |
| 12 | A | 1.67268667 | 3.68463733 | 2.52272575 |
| 12 | B | 2.52271163 | 3.68465869 | 1.67266381 |
| 16 | Single | 4.30840310 | 4.67090281 | 4.30840310 |

These are the [`+-` traces](../fusion/traces.csv). At 10.65 exchanging the histories changes the early and late bands by opposite amounts of magnitude 0.00405258. At the crest the absolute difference is below $10^{-12}$. Folding the two shoulders together by sorting them removes the handedness from the instrument. At five decimals all nine calibrated inputs retain their unordered content. Only the three symmetric inputs retain the order. Six abstain. On the finer run a reader calibrated at the original resolution recovers all nine ordered inputs with orientation.

At 12 both current eyes depend on both old windows. Holding B positive and changing A from negative to positive changes the crest of the new A by 0.000789. Holding A positive and changing B changes that same crest by 0.000810. The mixed difference $I_{++}-I_{+-}-I_{-+}+I_{--}$ is 0.000301. A purely additive pair of independent records would give zero. The [factorial contrasts](../fusion/effects.csv) vary one window at a time. At 14 the calibrated five-decimal reader abstains on the ordered answer in 12 of 18 exposures. At the second reunion, 16, it abstains in six of nine even with orientation.

This is a finite classification task. Equal code recovery alone would not demonstrate that a subject remembers two distinct episodes. The intervention on each input shows that both histories affect each later signal. The reflection control shows which part of the assignment requires the instrument's orientation.

## 5. Let brightness choose the instant

For each of four signed indices $j\in\{-2,-1,1,2\}$, set initial phase to $1.1j$ and spin to $-0.7j$. In separate families vary pulse strength by $5j$ percent, initial ripple by $0.25j$ percent, damping by $0.00025j$, or sampling time by $0.01j$. The calibration is frozen. Each family includes all nine codes. These are matched deterministic perturbations. The two eyes from one world are correlated.

The [local trigger](../../research/aether-sea/src/lab/fusion/optics/trigger.rs) samples rising brightness at 4.75 during reunion and 3.50 in the pair. The lab watches after the last stroke, accepts only brackets of unchanged resolved topology, and refines the crossing within a step. It sends the exact level and the two measured wings. No substep residual in the central band can convey the sampling time. This version has its own calibration of 27 nominal crossings. A laboratory still pairs observations and selects the run. An internally chosen level removes one timing assumption.

| Correct unordered content at five decimals | At 10.65, out of 36 | At 12, out of 72 | Rising 4.75, out of 36 | Rising 3.50, out of 72 |
| --- | ---: | ---: | ---: | ---: |
| Pulse strength | 36 | 72 | 36 | 72 |
| Initial ripple | 36 | 8 | 36 | 72 |
| Damping | 26 | 60 | 36 | 34 |
| Sampling time | 30 | 8 | — | — |

For the returning pair with changed damping, the local trigger also recovers the **order** only 24 times out of 72. With changed strength it recovers order 52 times while getting all 72 contents right. The same change of instrument can help one family and hurt another. The comparison changes calibration and the point in the trajectory together. It does not isolate a pure clock effect. See [complete exposures](../fusion/trials.csv), [fixed-time scores](../fusion/scores.csv) and [crossing-level results](../fusion/trigger.csv). Treat all codes as strings when aggregating them.

## 6. Identical present light, three futures

At 10.65 keep every harmonic of the `+-` run. Its strain is about 0.28677 and its rate about +0.22416. Take three copies. From the instant of copying onward all use the same law. The two changes of rate below are laboratory interventions. They are not stages of a spontaneous collision.

| Rate at the copy | Optical record at 10.65 | Bright regions at 11.35 | Bright peaks at 11.35 | Resolved eyes |
| --- | --- | ---: | ---: | ---: |
| Original | Identical | 2 | 2 | 2 |
| Zero | Identical | 1 | 2 | 0 |
| Opposite | Identical | 1 | 1 | 1 |

The [continuations](../fusion/futures.csv) use half steps in all branches to resolve the jump in the most strongly perturbed control. Both spectral orders reproduce this table. The profiles at the cut agree everywhere by construction. Future light can distinguish hidden material rates that present light cannot measure.

A second [set of interventions](../fusion/cuts.csv) holds the shared scalars fixed and changes the spectrum at reunion. Reflection reverses the signed shoulder contrast, +0.000458629 to −0.000458629. Keeping only the part even about the instantaneous first moment removes that contrast. Replacing just the spring with the unlit spring preserves it at the cut. Replacing only the spectrum with the unlit spectrum gives an initially symmetric profile but subsequently a different brightness from replacing both. **Order is visible here in the odd part of the distribution. Other consequences of illumination persist in the shared response.**

## 7. Did the old two come back?

There is no particle to follow. Two independent retrospective conventions assign portions of one and the same solution.

1. **Advection and diffusion.** Restrict the distribution to each old bright interval, project it on the retained modes and evolve the pieces under the velocity of the actual run. Apply the same conservative displacement during any subsequent stroke. This linear diagnostic can mix. A third piece covering the whole circle checks superposition. The residual is the amount originating outside both old intervals.
2. **Preserved order.** Use a primitive $F$ with $F_\theta=\rho/(2\pi)$ and mean-zero periodic correction to $\theta/(2\pi)$. The spatial mean current between strokes is $\Omega$. Therefore the material rank $F-\Omega t/(2\pi)$ follows the total current. Across each monotone push with displacement $h$ subtract a further $\langle \rho h\rangle/(2\pi)$. Measure overlap of old and new rank intervals modulo one. This is the one-dimensional current construction, related to the deterministic probability flow in [Boffi and Vanden-Eijnden](https://arxiv.org/abs/2206.04642). It preserves ordering by assumption.

The diagnostics never affect a step. All fractions below are percentages **of the current receiving interval**. Each entry is old A / old B / originally outside both. The first mark at 7.25 precedes both strokes.

| Time and current region | Advection and diffusion | Preserved order |
| --- | ---: | ---: |
| 10.65 single | 29.38 / 29.38 / 41.24 | 33.15 / 33.14 / 33.71 |
| 12 A | 42.43 / 16.73 / 40.84 | 99.97 / 0 / 0.03 |
| 12 B | 16.64 / 42.35 / 41.01 | 0 / 99.97 / 0.03 |
| 18 A | 33.73 / 25.31 / 40.96 | 98.05 / 0 / 1.95 |
| 64 A | 29.51 / 29.50 / 40.99 | 74.92 / 0 / 25.08 |

Move the mark to 8.75, after the two experiences. At reunion the diffusing fractions become **30.84 / 29.61 / 39.55**. At 12 the new A contains 46.20% from old A and 15.07% from old B. The new B contains 16.05% from old A and 45.02% from old B. The order account still assigns no cross-traffic. The [full ledger](../fusion/transport.csv) includes the dim remainder and the unconditional masses. These are amounts of activity. They are neither memory percentages nor probabilities that one subject is another.

The distinction survives a perfect optical instrument. Both diagnostics use the same density and total current and differ in the microscopic account one chooses to impose. The recorded light cannot select that convention. Intervention on the *causes* of the light, on the other hand, shows a contribution from both histories in each later aperture.

<a id="control"></a>

## 8. Must they meet for both pasts to matter?

There is already a warning at 8.75. The eyes are still separate, yet changing B from − to + with A fixed at + changes the crest of A by **0.085228**. The beam tails, diffusion and shared response have been active all along. A measurement at 12 cannot date the first exchange to the moment of reunion.

We therefore take a [copy at 8.75](../../research/aether-sea/src/lab/fusion/optics/control.rs), just after the two experiences. Preserve the entire density and strain. In one copy set the rate to zero **once** and release it immediately. In the other keep the original rate. Repeat for all nine inputs. The light and strain are exactly equal between the two copies of each input at the intervention. For `+-` the original rate is −0.400658. All copies use the same unforced equations from then on.

| Through time 12, inclusive | Uninterrupted | Rate set to zero once |
| --- | ---: | ---: |
| Frames with a resolved pair, across the nine inputs | 33–35 of 66 each | 66 of 66 each |
| Frames with one aperture and one raw maximum | 12–14 of 66 each | 0 of 66 each |
| Change in A crest at 12 when A flips with B positive | +0.000789 | +0.002373 |
| Change in A crest at 12 when B flips with A positive | +0.000810 | +0.002388 |
| Mixed difference for A | +0.000301 | +0.000389 |

The samples are 0.05 apart. All three contrasts use 48 harmonics. The two columns are separate histories of the medium. Reversing A or B in the table means changing the two earlier strokes in that window from the − sequence to the + sequence. Symmetry interchanges the two conditional contrasts for the other aperture.

**A response to both histories survives even in the branch with two separate regions at every observation.** Reunion is unnecessary for that response in the tested window. The zero-rate intervention changes the entire later trajectory, so the difference between columns cannot be identified with the effect of fusion alone. No direct conversation, message handoff or shared memory object connects the two eyes. The shared motion already does so.

See [the two branches](../fusion/control.csv), [the two finer grids](../fusion/refinement.csv) and [the interactive comparison](../fusion/index.html#control). Each row reports the accumulated counts through its sample time. Read the counts once per world and the optical answers once per aperture.

## 9. Where the computation can mislead

The [independent check](../../research/aether-sea/src/lab/fusion/grid.rs) evolves cells in a rotating phase frame, using conservative centered fluxes with positivity bounds, two-stage time stepping and preimages of cell faces for the two pulses. A local polynomial locates a maximum within a cell. It shares constants and the illumination law with the harmonic method. It uses no spectral trajectory.

| `+-` | Step | Fused crest, 10.65 | Returned A, 12 |
| --- | ---: | ---: | ---: |
| 128 cells | 1/400 | 4.882312 | 3.689673 |
| 256 cells | 1/800 | 4.887114 | 3.685884 |
| 512 cells | 1/2400 | 4.888330 | 3.684949 |
| 48 harmonics | 1/200 | 4.888731 | 3.684637 |

The [grids](../fusion/grid.csv) reproduce the topology at the reported checkpoints. The finest cell result at 12 differs from the spectral A crest by about 0.000312. Exchanging histories at that crest changes it by only 0.0000214. Subtracting matched runs can cancel common errors, but uncorrected high-precision readings do not automatically transfer between solvers. Some much later raw extrema lie below intensity $10^{-8}$. Their count changes with truncation. The older two eyes, the bridge and the first reunion do not rely on resolving these tails.

### Same reader, different resolutions

Extend the flux computation to all nine histories and both copies. The cell schemes above use 400, 800 and 2,400 steps per time unit. Add 1,024 cells with 8,000 steps per unit and 2,048 cells with 28,000. The first three grids and the spectral results were recorded on macOS. The two refinements were recorded on a Linux CPU using Rust 1.100.1 at revision [e5052fc](https://github.com/mila411/aether-architecture/commit/e5052fc5d3b3dcbe0421f11c602c665deaff664c). Compiler and host also vary across that boundary. Both cell size and step decrease. We make no claim of an isolated spatial order.

Keep the reader's 126 templates from the **uninterrupted 48-mode** experiment. Each exposure supplies only one oriented triple to the classifier. The table counts correct answers in the free branch at five decimals. The error column is the largest absolute difference in crest height over the 18 returned apertures relative to 64 modes. The last column gives the signed change at the A crest when B goes from − to + with A positive.

| Calculation | Ordered at 10.65 / 9 | Content at 12 / 18 | Ordered at 12 / 18 | Max crest error at 12 | B effect on A at 12 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 48 modes, calibration | 9 | 18 | 18 | 0.00000000154 or less | 0.00081028 |
| 64 modes | 9 | 18 | 18 | reference | 0.00081028 |
| 128 cells | 7 | 2 | 2 | 0.00503602 | 0.00073294 |
| 256 cells | 9 | 16 | 10 | 0.00125474 | 0.00081865 |
| 512 cells | 9 | 16 | 10 | 0.00031379 | 0.00081230 |
| 1,024 cells | 9 | 18 | 12 | 0.00007846 | 0.00081079 |
| 2,048 cells | 9 | 18 | 14 | 0.00001962 | 0.00081041 |

For `+-` on the 512-cell grid, **both returned apertures report − on their own side and + on the other**. Each has a unique nearest template. The A aperture chooses `-+` and B chooses `+-`. Even the unlit `00` run gives the same two mistaken reports. At 1,024 cells both identify the unlit control. At 2,048 both assign `+-` correctly. The remaining four assignment errors are one exposure each from `+0`, `0+`, `-0` and `0-`. All four must distinguish one unexposed window from an illuminated one. See [a two-process replay of the disputed readings](../fusion/README.md#recheck-the-two-independent-readings).

For the stopped copy the same reader gets only 4 of 18 contents and 2 of 18 assignments right at 12 at every tested resolution. The changed motion is outside its calibration. The large distances to the templates remain in the [records](../fusion/refinement.csv). The reader has no rejection threshold for that situation.

Thus the sampled topology and the conditional effects transfer more readily than the assignment. The 512-cell disagreement is a measured sensitivity to calibration and numerics. It supplies no evidence of a continuum law that forces a false memory. Even perfect agreement on the two inputs would leave the choice of material accounting open.

The result is conditional. This particular underdamped response allows reunion and another division. The later light is sensitive to both pasts. With orientation and calibration the two histories can sometimes be assigned. The assignment fades, and it never establishes an identity independent of a convention for following motion. For a distributed service the nearest analogy would be two replicas recovering the same apparent state with different futures. No protocol, ownership transfer or failover guarantee follows.
