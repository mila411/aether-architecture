# The witness and the missing dates

[Guide](README.md) · [Try the classifier](index.html#judge) · [Remove the dates](index.html#gaps) · [Rust inference](../../research/aether-weft/src/evidence.rs) · [Rust monitor](../../research/aether-weft/src/gaps.rs)

## What chance means here

Compare two specified materials. The **closed** one exchanges every available triple. The **fresh** one can exchange all triples at a site or none, with equal probability independently per site and flight. If the results agree, count both ways. Both send equal packets to both sides. The fresh rule belongs only to the comparison experiment. We add integer multiplicities over all alternatives. The closed collision has no argument for a choice.

Prepare all 2ᴺ words of `a` and `b` with equal weight. This specifies the observer's ignorance of the initial condition. Each individual closed word has just one future. The observer gets no sight of that word before the first flight. At flight one the exchange complements every initial letter. Under the fresh rule the letters after exchange are also uniformly distributed. Passing through the same transport therefore gives **exactly the same distribution even of full populations**. This equality depends on the preparation law.

## A perfect record from birth

Let P and Q be the probabilities of a record under the closed and fresh hypotheses. The best decision with equal prior probabilities picks the larger weight. For a fixed number of consecutive observations,

```text
overlap       = Σ min(P(record), Q(record))
best accuracy = 1 − overlap/2
compatible    = Σ Q(record) over records with P(record) > 0 .
```

The last line measures the chance of a fresh record still fitting some closed start. A plausible record can favour either law. At a point on four sites, after two readings, 84.375% of fresh records are still possible under the closed rule. The optimal accuracy is 60.9375%. These quantities answer different questions.

The [curves](curves.csv) propagate two distributions over hidden states per supported word for N = 3…6. A fresh history can always choose the closed move for any finite prefix. Its probability of doing so for T full flights is at least 2⁻ᴺᵀ. A branch with no closed mass contributes zero overlap and can be dropped from the aggregate. A [live judge](judges.csv) follows the actual supplied record, including fresh-only branches. It rejects records impossible under both laws. Counts have common denominator 2 raised to N(T+1). The table stops short of the `u128` limit.

### How far can perfect observation go?

At four sites the [graph](graph.csv) has 46 populations and [342 distinct edges](incoming.csv). The 16 starting words have indices 0…15 in binary order with `a` first. Each fresh row sums to 16. From every state there is a path to a fixed population. The four fixed states have indices 19, 20, 25, 26. Finiteness gives a uniform strictly positive chance of absorption within some bounded number of steps. Repeated blocks make the probability of avoiding absorption forever zero.

For each projected reading L and state i let qᵢ/30 be the probability of retaining L(i) forever from i under fresh choices. If wᵢⱼ counts the ways to reach j, then

```text
qᵢ = 30 at a fixed state
16 qᵢ = Σ wᵢⱼ qⱼ  over edges with L(j) = L(i).
```

The last five columns of the graph give integer certificates. Iteration proposes candidates. Exact equations and reachability of the absorbing states establish the result. For the closed evolution every start has entered a cycle of period dividing four by flight two. Six observations therefore group all distinct infinite closed records. An eventually constant one has equal readings at visits 3 through 6. For these records, weight each surviving fresh state at the sixth observation by qᵢ/30. Other infinite closed records have zero fresh probability. Apply the same overlap formula.

| Eye | Distinct infinite closed records | Best after 2 | [Best with the entire future](forever.csv) |
| --- | ---: | ---: | ---: |
| All mobile counts after launch | 16 | 68.3594% | 7/8 |
| All signed levels | 15 | 67.9688% | 7/8 |
| Signed level at zero | 11 | 60.9375% | 7/8 |
| Its magnitude | 5 | 60.9375% | 305/384 |
| Its presence | 4 | 60.9375% | 249/320 |

The full-state ceiling has a simple witness. `aabb` and its three rotations yield illuminated immobile states immediately. Each has first-flight probability 1/16 in either ensemble. No future event can revise those four identical histories. Knowing the earlier hidden triple or observing the choice itself would be a different experiment.

## Take away even the beginning

A stream of `0, +4` excludes all sixteen closed starts **if these are flights one and two**. The closed word `abab` gives `+4, 0, −4, 0, +4`. Visit only flights 2 and 5, or start late at 4 and read consecutively. The verdict is now wrong. The same two values suffice to fool the [process](judges.csv).

Instead allow any number of missed readings at any point. Keep only order, including the possibility of a late start. There is no verdict on a timeout. Two kinds of supplied information have particularly small monitors. In the following expressions the digits are magnitudes and a star permits zero or more repetitions.

| Input contract | All records compatible with the closed law |
| --- | --- |
| A subsequence of levels | Any word on {0,4}, or an optional single 0 or 4 followed by `2*` |
| A subsequence of genuine dark-to-lit transitions | `4*` or a single `2` |

To see the first language, `abab` supplies arbitrary subsequences of zeros and either sign of four. Other starts either stay dark, settle at magnitude two or reach a tail of twos after at most one exceptional level. For example `aaab` gives `+2,+2,−2,−2` periodically, `aaba` starts at zero before its twos and `abbb` starts at four. Skips allow either sign of any required two. A tail of twos never re-arms a dark-to-lit detector, even if the sign changes. The alternating start supplies arbitrary subsequences of signed rises at four. A presence-only eye with arbitrary gaps can see every binary word from that same start.

The [test of both languages](../../research/aether-weft/tests/gaps.rs) explores the finite product of the small monitor and the complete set of still possible closed positions. It tries all five signed letters, allowing arbitrary delays before each. It checks compatibility for every finite record, including records that never occur in either comparison. A rejection means only that the specified closed family is impossible given the contract.

### The cost of an intervening darkness

An onset transducer keeps one local lit bit, initialized dark. Every actual input resets that bit to the current presence. It emits a signed value only on a transition from zero to nonzero. The input wire must carry actual darkness. Silence never resets the bit. This is an ideal passive transducer with a memory contract. The [charged comparison](CONTACT.md) is a separate experiment.

With a fresh world supplying each selected event once and in order, what is the chance of **ever** seeing enough to exclude all closed histories, even with arbitrary omissions allowed in those explanations?

| Actual supply | Knowledge at the receiver | Exact chance | Approximation |
| --- | --- | ---: | ---: |
| All levels | Order | 113/192 | 58.854% |
| All lit levels | Order | 103/637 | 16.170% |
| Only rises | Order | 23/735 | 3.129% |
| The very same rises | Each is a distinct rise | 8/15 | 53.333% |

These are exclusion probabilities under one law. There is no prior on loss, no distribution on unknown dates and no assumption that one can ever certify the closed law from a finite compatible record.

[Each of the 300 rows](gaps.csv) pairs a fresh frame with a still possible monitor state. `immediate` counts the assignments entering rejection directly. The previous presence needed for a rise is already in the source frame. At common denominator d, every numerator n obeys 16 nᵢ = d × immediateᵢ + Σ wᵢⱼ nⱼ over the remaining edges. Assign zero wherever no path to rejection exists. Every other state has a path out, so these boundary equations determine a unique probability. [The generator](../../research/aether-weft/examples/gaps.rs) searches for a small denominator, verifies every equation and checks the same starting probability at all sixteen initial frames.

In [two native trials](rises.csv), the fresh path 0 → 23 → 36 → 23 gives `+2,0,+2`. A closed ring starting at frame 3 stays at `+2` after its first flight. Replay its only notice once. The pipes deliver `+2,+2` in both cases. Trusting the rises rules out the closed law in both. The second verdict has just excluded the actual source. A one-bit memory in the source cannot guarantee the identity of an event after it leaves.
