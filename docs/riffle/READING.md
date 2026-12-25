# The observer's evidence

[Guide](README.md) · [Try both pasts](index.html#begin) · [Mixing and motion](SHELL.md) · [What an action leaves](BED.md)

## A drawing can have two birthdays

The observer arrives at D. The laboratory knows what preceded it. The observer has no register from that time. The admissible inputs include every site and, in the strongest test, the whole current population. The random choices after arrival are independent of the laboratory label.

Let H be A, its inverse B, or a dark preparation made without either. In the [six-outlet material](SHELL.md) each reaches exactly the same D. For any observable of the future, including a decision to wait for a particular sight,

```text
P(observation in S | H, D) = P(observation in S | D).
```

For a finite path this follows by multiplying the same transition probabilities from D. For unlimited observation the equal path laws also give the same distribution to any measurable decision. A reader whose own state is produced by the same future cannot add independent evidence about H. A reader that kept a clock or a mark from before D changes the premises.

With two equal priors, best accuracy stays at 1/2. With three equal priors on these preparations it stays at 1/3. With a different prior the reader can always pick the most likely past. **The history of an optical shape and the influence of that history on its present occurrence are different questions.** An actual A can occur twice. The second occurrence is equally likely without the first.

Here is a less artificial null. In the stationary even sector of the same material, count all incoming allocations at D. Exactly one of 38,416 came from A. Reversing each link proves this without reconstructing identities. Even after observing A next, the chance that A immediately preceded D is still 1/38,416. An observer who knew the previous A already would answer the historical question trivially. No such memory is used here.

## Deliberately return part of the evidence

[Incoming](../../research/aether-riffle/src/retention.rs) retains the six actual incoming signs in each cell at the cut. At this collision only, each site independently reflects its packet with probability r. Otherwise it redraws. The two possible saturated starts are equally likely. Given the complete target A,

```text
p = P(next A | previous A) = ((1 + 13r) / 14)⁴
q = P(next A | previous B) = ((1 − r) / 14)⁴
P(previous A | next A) = p / (p + q).
```

For all trials, group the two complete distributions by the instrument's reading x. The best classifier takes the larger mass at each x. Its accuracy is (1 + TV)/2, where TV is half the sum of absolute differences of reading probabilities.

| r | Best accuracy from one signed frame | P(previous A given the exact A frame) |
| ---: | ---: | ---: |
| 0 | 50% | 50% |
| 0.01 | 51.61% | 62.93% |
| 0.10 | 64.48% | 97.71% |
| 0.50 | 94.46% | 99.998% |
| 1 | 100% | 100% |

[Exact counts](retention.csv) · [Change the reader](index.html#memory). At r = 0.1 only 0.03728% of all trials pass the signed A selection. The selected posterior cannot be quoted as the reader's overall accuracy. A reader of all four magnitudes gets exactly 50% for every r by sign inversion. The fractions in the archive retain the evidence when a decimal rounds to one.

## A smaller independent control

Use four slots of unit magnitude and displacements −1, 0, 0, +1. Here both waiting outlets are distinguishable only at assignment. A fully occupied site stores its positive count a and negative count 4−a. Its light is (2a−4)/4. Its energy is 2 and its optical energy is (2a−4)²/8. We fix eight of each sign over four sites. [85 states](states.csv) and [1,733 edges](edges.csv) exhaust this ring. Here a two-digit pair such as 22 denotes two of each sign. This serialization differs from the six-outlet q digits.

A = 40044004, B = 04400440. Both reach D = 22222222. Of 6⁴ = 1,296 assignments from D, one gives A, one gives B and 114 remain dark. The expected fraction of optical energy after one flight is 5/24. A local scalar that replaced all randomness by the expectation of signed light would predict zero light forever.

Introduce a second law that explicitly keeps the incoming slots and sends them back on the very same links. Its movie from the cut is D, A, D, A, … . Now the observer knows the phase of the cut. This is a test of **two laws**, not a way of telling the two erased pasts apart. The probabilities that a mixed ring imitates the next sample are

| Instrument | Chance of matching |
| --- | ---: |
| Whole signed frame | 1/1,296 |
| Total optical energy | 1/648 |
| Signed sum at one specified site | 1/24 |
| Brightness at that site | 1/12 |

For total energy, full alignment at every site could in principle include other shapes. From D, the site supplying the two waiting slots must send the opposite sign to both neighbours for saturation. Every reachable saturated frame is alternating. For a site, its waiting pair is positive with probability 1/6 and the neighbours each provide a positive with probability 1/2.

Over several samples the mirror has one possible movie. Under equal priors the minimum error is half the mixed probability of that entire movie. For signed frames this mass is 1296^−ceil(t/2), since A forces a return to D. A single-site observer must sum all possible hidden continuations. [Movie](movie.csv) uses exact integer propagation with a common one-step denominator 20,736 for up to eight steps. [Readers](readers.csv) checks the chosen matching path, the mirror and a quiet path on a pipe that receives only the signed level. The word `both` reports compatibility. It does not report equal odds.

## When was the reader allowed to begin?

The waiting and neighbouring slots permit any adjacent exchange in two steps. Send two signs to a common site, exchange them and reverse everything else. This connects the fixed-budget ring. An assignment in which D returns to D makes it aperiodic. Its stationary weight is the product of the binomial counts divided by C(16,8) = 12,870. The reciprocal return argument in [the flight calculation](SHELL.md) gives a mean of 12,869 steps from D to A, or 6,434 from D to either A or B. [Wait](wait.csv) distinguishes seeing A now from having seen A by now.

| Mixed ring asked to imitate A, D, A, … for L frames | Probability |
| --- | --- |
| Start one step after D | 1296^−ceil(L/2) |
| Start on the first A, conceal elapsed waiting | 1296^−floor((L−1)/2) |
| Search without a deadline for any matching length-L block | 1 for every finite L |

On the first A the next D is certain under either law. The third frame is the first fresh test. In the retrospective search one can try again from D at arbitrarily many disjoint opportunities. Every fixed finite block has positive probability. The chance of matching an infinite movie from a given start is zero. [Start rules](selection.csv) explicitly separate these operations.

A further test allows an **unconditioned** stationary preparation. Most such worlds have light already at the cut. Compare a single delayed observation in that ensemble against a world that began at D. With equal priors and the full frame the best accuracies at delays 0, 1, 4 and 8 are approximately 94.965%, 52.694%, 50.0124% and 50.0000085%. [Delayed readings](delay.csv) retain exact fractions. This transient evidence identifies preparation statistics. It cannot distinguish two histories actually coalesced at D.

## What happens if we divide every motion?

Keep N even. Duplicate each of the four slots m times, scale the signed amplitudes by 1/√m and hold total energy fixed at 2 per site. Write B = 4m and M for the **unscaled** signed sums. With R = sum M²/(NB²), a full alternating match at the next step from D has probability C(4m,2m)^−N. The mean cycle length through A is C(4mN,2mN). The same exchange proof applies to parallel slots.

For a fixed cell with mean sign μ, the variance of a sum of k samples without replacement is k(B−k)(1−μ²)/(B−1). The two neighbour groups have size m and the waiting group size 2m. The expected motion follows the averaging operator P with weights (1,2,1)/4. Summing the independent conditional variances over the receiving sites gives

```text
α = 5 / [8(4m−1)]
E[R(next) | M] = ||P M||² / (NB²) + α (1 − R).
```

The nonconstant Fourier modes have multipliers cos²(πj/N). Total signed sum is zero. Iteration from D bounds E[R] at every prescribed date by min(1, α/(1−cos⁴(π/N))). The first share is α. At stationarity, drawing B signs from NB balanced signs gives (N−1)/(4mN−1). The [refinement data](size.csv) use logarithms for the counts and probabilities.

D is the only predecessor of A because saturation fixes every sending sign. By a union bound the probability of ever seeing A by a deadline T is at most T C(4m,2m)^−N. At fixed N, first taking m large at any finite deadline gives zero. First waiting forever on every finite ring gives one. The upper bound on a prescribed date is not a bound on an observer who waits for the rare event. The refinement is of this population law only.

## No fresh choices

A deterministic sign-equivariant law on a state fixed by sign inversion cannot leave that fixed set. The next state too must equal its own inverse. A vanishing first moment alone need not imply this property when other degrees of freedom survive.

[Hand](../../research/aether-riffle/src/hand.rs) makes the cost explicit. A three-site ring counts motions without a capacity limit in the model. Each opposite pair sends its positive right and its negative left. Remaining like pairs separate to either side. A solitary remainder stays. The opposite hand reverses the pair preference. A third control keeps opposite pairs still. Light is the signed sum. The optical energy of a group of n motions is M²/(2n), zero at an empty site.

With the right hand the following earlier lights all reach the same two pairs and one vacancy. The next light is R = (−1,+1,0).

* R returns.
* (+1,+1,−2) gives R for the first time.
* (−1,−1,+2) also gives R for the first time.

The [three full predecessors](ancestry.csv) have placement weights 4, 2, 2 when initially placing labelled motions independently. A uniform prior over count states gives 1/3 for a return. The placement prior gives 1/2 after conditioning. Both posteriors remain unchanged by the entire future movie. Adding five balanced pairs per site keeps the signed pattern, divides its optical energy by eleven and gives 23 possible count predecessors in this audit.

Without handedness the paired preparation stays dark. With it, a passive observation sees R repeatedly. A separate [binding rule](handed.csv) consumes adjacent isolated signs (−,+) into a stationary product. From the second preparation it intervenes at the first R and prevents its return. The direction preference and the irreversible load are supplied material properties.
