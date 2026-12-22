# Reading two lengths

[Span](README.md) · [The springs](FIELD.md) · [Processes](PROCESS.md) · [Observatory](index.html)

## One sample

The [reader](../../research/aether-span/src/readout.rs) sees the absolute twist and the square roots of local kinetic and shared elastic energy. Multiply each by 4,096 and round to the nearest unsigned 16-bit bin. Treat a missing triple as unresolved. The elastic term involves **both** neighbours. There is no signed gradient, site number, clock value or physical spacing in the packet.

Assume the local tail belongs to one standing [breather](https://courses.physics.ucsd.edu/2009/Spring/physics221a/LECTURES/CH10_SOLITONS.pdf#page=21), with angular frequency ω, η² = 1 − ω², dimensionless distance z = D/M and phase φ. Then

    u = tan(|q|/4) = (η/ω) |sin φ| / cosh(ηz)
    k² = K/V = (∂t log u)² = ω² cot² φ
    g² = G/V ≈ (∂z log u)² = η² tanh²(ηz).

In the continuum, u²(1 − η² + k²) = η² − g². Eliminate φ and ω. The envelope height at the centre follows from the local tangent.

    s = u²/(1 + u²) = sin²(q/4)
    η² = s(1 + k²) + (1 − s)g²
    r = atanh(g/η)
    D/M = r/η
    W/M = 2 acosh(u cosh r)/η.

A ridge is at |q| = π, where u = 1. A height no greater than one predicts no positive width. For zero signal, a twist outside (0,2π), invalid energy, or failure of 0 ≤ g < η < 1, withhold the reading. The domain test is not a goodness-of-fit test. Other motions can fool this inverse.

Use an exact continuum profile only in [standing.csv](standing.csv). Set both initial twists to zero with rate 4η sech(ηz), each measured from its own chosen centre. Use three ruler parameters, six offsets, four resolutions, no writing, and three visits per case. At √C = 4, 35 of 36 visible targets reach the two-length tolerance. At 8, 16 and 32 all 36 do. At each resolution 18 other samples are correctly classified as absent.

At a true distance of zero the first unrounded readings for η = 0.84 are 0.12477, 0.06247, 0.03125 and 0.01562. This is nearly **half a bond**. At a smooth symmetric peak the two springs both store energy. With δ = 1/√C, a Taylor expansion gives G/V = η⁴δ²/4 + O(δ⁴) at the centre of the standing wave. The inverse returns D/M ≈ δ/2. No subtraction based on the bench resolution is available to the observer.

## Writing a direction

At each gate, decode the existing [four linear polarizations](../../research/aether-span/src/witness.rs) before writing. Form a unit vector d proportional to (1, |q|, √K, √G) using the current quantized values. Let v be the reader's local rate and w the vector of recording rates. With z = d·w and θ = 0.125,

    v′ = v cos θ − z sin θ
    w′ = w + d [v sin θ + z (cos θ − 1)].

The sum of kinetic energies is invariant. The signed debit (v² − v′²)/2 is the energy added to the recording modes. Existing motion can return energy. Two co-located readers in the shared version couple via (v₁ + v₂)/√2 and preserve their difference. Distinct sites change disjoint velocities. Recording costs motion. We supply the comparator, its reference component, quantization, and evaluation of the inverse. There is no thermodynamic model of computation here.

Each recording component has the same elastic neighbours and a harmonic local spring. Contract all rates by exp(−γτ/2) on either side of the conservative step. Book the kinetic loss on each contraction as heat. There is no heat feedback here. A single impulse on an empty record propagates as a scalar response times d. The local reference pair a consists of position and rate in component zero. For each other component b recover t = (a·b)/(a·a). Withhold the mark if a·a < 10⁻¹⁶ or if √(Σ|b − ta|²/(|a|² + Σ|b|²)) > 0.01. Quantize the recovered triple again. Superposition can pass these tests and give a convincing earlier record of the wrong event.

### Scoring

A diameter is twice the inferred distance under the mirror hypothesis. The width is unchanged. A local reader gets only one recovered triple and one fresh one. To report changes it needs a valid width and distance from both. In each coordinate report + if new > 1.10 old, − if old > 1.10 new, and = otherwise. This uses a multiplicative band in either direction. A zero and any positive value are different. A missing decision prints `??`.

For the single-reader surveys a comparison requires two consecutive gates in one run, a laboratory target at each, at least one positive D and at least one whole [blank step](FIELD.md#a-whole-blank) between them. A **primary pass** needs both signs correct and both independent fresh readings within 0.20 M of both true lengths. An **oracle** uses the actual preceding fresh triple instead of whatever the record gives back. It follows the same paid trajectory. It can still be wrong.

## What loss bought

| Trial | Consecutive pairs | Eligible | Correct signs | Wrong | Unanswered | Primary passes | Oracle passes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [First screen](screen.csv) | 700 | 174 | 28 | 3 | 143 | 17 | 72 |
| [Skewed](skew.csv) | 170 | 52 | 1 | 5 | 46 | 1 | 40 |
| [Same skew, γ = 1.5](cool.csv) | 170 | 52 | 39 | 10 | 3 | 39 | 40 |
| [Transfer, γ = 0](holdout.csv) | 144 | 44 | 4 | 3 | 37 | 4 | 35 |
| [Transfer, γ = 1.5](holdout.csv) | 144 | 44 | 34 | 4 | 6 | 32 | 35 |

On the first screen, 16 passes came from 35 eligible first comparisons and one from the 139 later ones. Of 868 visits, 492 had a geometric target. The inverse missed 55 of them, claimed ten others and met both tolerances on 305. In both skewed sets ten of 60 launches gave no visits. They remain as zero-event rows.

After inspecting the screen we [selected eight preparations](TRANSFER.md). In [order of increasing loss](friction.csv), γ = 0, 0.25, 0.5, 1, 1.5, 2, 2.5, 4 yielded 5, 7, 8, 14, 16, 14, 14 and 11 primary passes in 18 eligible pairs per value. We chose γ = 1.5 there. All of these choices preceded the 36 disjoint preparations in the transfer grid. No independence or performance estimate is implied.

In transfer the two arms each give 180 births. At zero loss all 36 second births recover the first mark exactly. At 1.5 three lose it below the reference threshold. Among later births exact recovery goes from zero to ten. For the five eligible first comparisons primary passes go from three to one. For the 39 later comparisons they go from one to 31. Even an exact memory cannot cure a poor fresh estimate.

Loss moves the fifth visit from step 753 to 752 in runs 20/21 and 44/45. The second case has no ruler then. Require both visits of a pair to match across arms in step, site, measured lengths and fresh mark. Of 42 matched comparisons, 30 pass only with loss, three only without, one in both and eight in neither. At the fourth and fifth visits in 70 and 71 the actual old mark is `8487|691|4260`. The lossy reading uses `8481|672|4261` and correctly reports `+=`. The lossless reader declines.

Require the recovered past itself to fit the actual previous geometry and both separations to be at least three bonds. Of 40 such candidate pairs, zero pass without loss and 31 with it. Requiring D > W/2 on both visits gives zero and 13 of 18. With the whole three-contact neighbourhood outside the ruler, zero and 11 of 16. These stricter measures guard against a near-zero radius and physical overlap.

### Perturbations

[Controls](controls.csv) 0–13 use preparation 3 and 14–27 use 71. Within each group use the original, reflection, half time step, half density, double density, half-bond shift, cross-couplings 0.01 and 0.1, recorder splits 0.001, 0.01 and 0.1, disconnected writer, angle 0.5, and a longer chain. Split gives recording mode j bond ratio 1 + j × split. At split 0.001 run 71 loses its fifth decision. At 0.01 it also loses the sixth. Reflection and distant pinned ends preserve these reports. Disconnection can move a gate. The reader is part of the experiment.

In [two blank interventions](erase.csv), erasing only the record or reversing both position and rate of its first data component removes the next comparison. The reversal costs zero energy. Exchanging two components preserves energy but changes the decoded mark. Removing only the ruler preserves the trace with a zero current mark. Removing the reader, with or without the ruler, leaves no births through the horizon. The four linear modes cannot open a gate by themselves.

## Two emerging points

In [one sensing polarization](endpoints.csv) each of 24 even drives gives either one gate per event step or none. Eleven of the 24 odd preparations yield 29 two-gate steps. Eight steps have a ruler and two distinct sensing excursions. Only two successive comparisons qualify across a blank. Neither gives a decision. On run 39 the diameter passes through 12.25, 17 and 22 M. The isolated far tail is a poor model of the available signal.

The [rebuild](shared.csv) adds one more sensing polarization on one line. Test the 36 transfer preparations with mirrored second drives, once with matching signs and once with reversed signs. Each arm gives 180 simultaneous events, nine coincidences at one site, 89 distinct pairs with a ruler and 44 comparisons across a blank. Count the two ends together. Require primary accuracy and an accurate recovered past **at both ends**, using 0.20 M on the entire diameter. This halves the permitted radius error. Both signs are invariant to doubling.

| Preparation | Correct signs | Wrong | Abstain | Full passes | Launches with a full pass |
| --- | ---: | ---: | ---: | ---: | ---: |
| Same sign | 32 | 6 | 6 | 30 | 17/36 |
| Opposite signs | 31 | 6 | 7 | 28 | 15/36 |

The two ends supply identical marks for every mirrored visit. Run 71 passes the last two comparisons at each of [six resolutions](refine.csv). This supports a conditional reading. The companion's position is a hypothesis. [Reverse it in a blank](PROCESS.md#the-missing-end) to see what the hypothesis costs.

### Which side?

Prepare readers 3 and 9 together. They both open at step 223. With separate records, reflecting the second reader preserves the marks. The separation changes from 0.25 to 1.25 M. A single unsigned radius gives no side. With a shared bank the distinction can leak through the act of writing. On the same side, the second reader already sees the first mark two steps after the first writer.

At step 40 the first impulse enters a rate at 359. The second site is 357. After n discrete steps an impulse can affect rates n bonds away and twists n−1 bonds away. The last half kick at step 42 reaches that second site. The elapsed time is 0.0625 for a distance of 0.25 M. This early response cannot be attributed to the continuum wave speed.

At fixed √C = 8 it survives time refinement. Under joint refinement at √C = 32, 64 and 128, the squared reference falls to 4.58 × 10⁻¹⁵, 3.48 × 10⁻²² and 1.78 × 10⁻⁴¹. The last two fail the threshold. These last two runs cover only the first arrivals, through time 1.5. The longer runs also expose sensitivity of simultaneity. At √C = 8 with τ = 1/128, the two gates previously scored together at 223 now occur on steps 889 and 890. The laboratory loses its pair.
