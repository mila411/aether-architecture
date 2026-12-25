# What an alternating ring cannot forget

[Guide](README.md) · [Laboratory](index.html) · [Rust](../../research/aether-riffle/src/shell.rs) · [All 489 frames](shells.csv) · [Other widths](widths.csv)

## A collision with no surviving directions

At each site put six outgoing slots. Their displacements in one flight are −1, −1, +1, +1, −2, +2 on a periodic line. Their unsigned transverse magnitudes are 1, 1, 1, 1, 2, 2. Each carries either sign. The transverse sign and the direction of travel are separate variables. The magnitudes and the displacement lengths happen to have the same numerical values. Our energy account measures the transverse excitation alone.

For six signed components v define

```text
M = sum v              U = M / 6                 signed sum and mean light
E = sum v² / 2 = 6     K = 6 U² / 2 = M² / 12   excitation and optical energy
H = E − K = sum (v − U)² / 2                     internal motion
q = (M + 8) / 2 ∈ {0,1,2,3,4,5,6,7,8}
```

After an arrival, **only q remains**. The destinations see four slow and two fast arrivals, so their E is again exactly six. All stored fields in this model are already determined by the signed light. Even a saturated frame has K/E = 8/9. The different magnitudes preclude perfect alignment at a common value.

A site chooses uniformly among all compatible new assignments. Draws at distinct sites and fresh encounters are independent. A slow positive contributes one unit of q, a fast positive two. The number of choices is the coefficient of z^q in

```text
(1 + z)^4 (1 + z²)^2    →    1  4  8  12  14  12  8  4  1.
```

At q = 4 the packet can contain four positive slow components and two negative fast ones, its inverse, or two positives of the four slow and one of the two fast. These have multiplicities 1, 1 and 12. Thus even the old **number of positives** can disappear. A completely balanced incoming group can yield an imbalanced outgoing sub-group. There is no restored particle, old allocation, seed, mirror turn, launch test or test for darkness in the rule. The Rust solver sums over the alternatives. An ordinal selects one valid outcome for inspection. Independent choice is a constitutive assumption. We have no derivation of its randomness or its thermodynamic price.

## A small exact erasure

A frame is written in digits of q, with leading zeroes. The balanced four-site ring has sum q = 16.

| Earlier light M | Arrives at | Next signed drawing A | Meaning of the same event |
| --- | --- | --- | --- |
| A = (+8, −8, +8, −8) | 4444 | 8080 | A repeats |
| B = (−8, +8, −8, +8) | 4444 | 8080 | A appears for the first time in this preparation |
| No earlier drawing prepared | 4444 | 8080 | An unprompted fluctuation |

The two saturated launches have one legal assignment each. Fast components go to the same parity, slow ones go to the opposite parity. Their signed sums cancel on arrival. In all three rows there is exactly **one** assignment out of 14⁴ = 38,416 giving A next. Every destination must be saturated. This fixes every outgoing sign. Another 5,234 choices stay at 4444. Thus **33,182 of 38,416** produce some light in one step. Mean signed light remains zero by inversion symmetry. The expected optical fraction is 5/63.

The sample [record](drawings.csv) chooses that rare match twice. The [inference experiment](READING.md) explains what even a perfect observer can learn. Prepare a different history and restart at the very same four digits to reproduce the entire law.

## The parity left in space

Write I for the sum of q over even sites modulo two. The total is 4N for N sites. For even N either alternating set therefore gives the same I, even if we move the origin. Only the slow slots count modulo two. Every slow slot crosses to the opposite set. Thus I at the next arrival is the previous odd-set parity, hence the same I. This is a fact about the wiring and units of our medium.

A site can read q modulo two from the magnitude alone. It is odd exactly at |M| = 2 or 6. On four sites its opposite partner has the other parity when I = 1. **Exactly one lamp of the pair lights.** Either pair works. Every frame in that sector has at least two nonzero sites and K/E ≥ 1/36. The frame 5344 attains equality. A total blackout is impossible. Both members of our erased pair of histories lived in I = 0.

| Four-site law | Connected states | Directed edges including stays | Assignment mass |
| --- | ---: | ---: | ---: |
| Flight, I = 0 | 249 | 11,021 | 950,854 |
| Flight, I = 1 | 240 | 10,808 | 950,784 |
| Pause, both together | 489 | 45,833 | 1,901,638 |

In Pause move the two inner slow slots to distance zero, so the slow offsets become −1, 0, 0, +1. All the same packet multiplicities are available. From 4444, 19,200 assignments now reach I = 1. At stationarity conditioned on starting in I = 1, half the assignments leave it. A and B no longer have to arrive at the same dark frame. This intervention changes the dynamics as well as the readout.

Unexpected lattice invariants are an old issue in cellular automata. [Takesue, *Staggered Invariants in Cellular Automata* (1995), pp. 149–150](https://wpmedia.wolfram.com/sites/13/2018/02/09-2-3.pdf#page=2) discusses earlier examples and their dependence on the lattice. The modulo-two argument and lamp in this experiment follow from our own slot weights. We make no priority claim about such invariants.

## Why there are no other components

For a frame s let W(s) be the product of the local multiplicities. A flight reversing all the used links is an admissible assignment at the destination. Choose a fixed bijection between parallel slots and their reverses. This pairs each assignment from s to t with one from t to s. The counts agree in both directions. On any connected component the stationary weight is proportional to W. The individual history has still been discarded. Counting the reverse assignments does not identify which one actually occurred.

For rings N ≥ 4, two flights suffice for each of the following moves. All slots outside the exchange reverse their flights.

1. Two sites at separation two can send opposite signs of unit magnitude to a common neighbour. Swap those signs before reversing. This transfers one q between the two sites. A chosen slow slot can carry a positive for every q ≥ 1 and a negative for every q ≤ 7. The other slots represent every sum from zero through seven. Thus the move works whenever the source has a unit and the destination has room.
2. With even N, this connects all arrangements with fixed totals on the two alternating sets. To transfer two units between sets, send two positive slow slots from one site and one negative fast slot from the other set to a common neighbour. Exchange the two units at the meeting. The other slots can realize any remainder from zero through six. Step 1 allows the source to gather two units and the receiver to make two vacancies whenever the set totals permit it.

For odd N, distance-two moves already connect the ring. In Pause, two neighbours can share a meeting by using one slow wait. Unit transfers now connect every balanced configuration at any N. The [width table](widths.csv) counts coefficient sums by the parity of the chosen even labels, even when those labels have no invariant meaning. Its component counts use this argument. Four sites are checked by full graph traversal as well.

A finite connected chain with reverse edges visits every state almost surely. A direct argument is to take a positive-probability path from each start to the target. The finite maximum length and minimum probability bound failure over successive blocks by a geometric tail. The stationary visit fraction gives the reciprocal mean return time, including self returns. See [Aldous and Fill, §2.1](https://www.stat.berkeley.edu/~aldous/RWG/Book_Ralph/Ch2.S1.html). In Flight, A is unique in its assignment and goes to D = 4444 with certainty. The mean wait for A from D is therefore **950,853 flights**. In the odd sector it is infinite. Return almost surely within a sector gives no finite deadline.

## From a flash to motion

For four sites the two fast slots arrive at a common destination. At larger widths they separate. From a local dark packet a pair of slow slots has signed sum with second moment 12/7. A fast pair together has second moment 16/7. Separate fast slots from independent senders contribute 4 each. With two independent slow senders the expected K/E is

```text
N = 4     (2 × 12/7 + 16/7) / 72 = 5/63
N ≥ 5     (2 × 12/7 + 8)    / 72 = 10/63.
```

These local fractions persist as the ring widens at fixed population per site. The return probability of a specified saturated alternating drawing is 14^−N at even N. It is zero on an odd ring because the drawing would violate balance. A large ring can be full of fluctuations while an entire familiar picture is very difficult to see. [Refining the population itself](READING.md) asks a different question.

In [the motion test](travel.csv), require every signed value to shift by exactly one site, in the same direction, for k successive flights after the first light. Exclude s equal to its two-site shift, since the two directions then agree. Write R for a right shift. By translation and reversal, P(s,Rs) = P(s,R⁻¹s). For k ≥ 1 the two choices are disjoint. The probability of the test is

```text
sum over eligible s of P(D,s) × 2 × P(s,Rs)^k.
```

At k = 1 it is 0.02907920858824. At k = 4, one circuit, it is 0.000001926194282007. These are unconditioned probabilities at a fixed start. For a brightness reader the two orientations remain tied exactly on shapes with |s| of period at most two, where the absolute value is taken on M. Half that conditional mass is the best possible direction error under this test. It rises from 44.74% at one shift to 49.95% at four. The trials that last are different trials. Additional data about the same trial cannot make an optimal reader worse.

A particular drawing (+2,0,−2,0) at prescribed sites has birth chance 150/2401 and one specified next shift chance 13/294. [Dipoles](dipoles.csv) repeats the count through 20 sites with extra zeroes. A partial-arrival sum discards branches only when remaining slots cannot fill the target. At six sites an exact circuit of this specific drawing in either direction has probability about 6.44 × 10⁻²⁰. This test admits a moving pattern of fluctuations. It establishes neither a stable material carrier nor a propagating normal mode.

## Remove the simultaneous update

In [a second law](../../research/aether-riffle/src/contact.rs) only one local contact happens at a time. On the four-site ring choose a centre. The two neighbours contribute one slow component each and the opposite site a fast component. Each is drawn from the packet law at its source. The centre brings these three together and redistributes their signs uniformly at fixed signed sum. They go back to their source slots. The centre keeps its own q. Slots are forgotten immediately. This is an atomic three-site interaction. A common sequence of such encounters and the ring are still supplied.

Every individual contact preserves I. One can exchange a unit between opposite sites. A pair of slow positives can also be traded for a fast positive. In making the latter move the two slow donors must be distinct, which a preliminary unit exchange can arrange. [All 4,809 edges](contacts.csv) give the same two components. Equal independent exponential clocks would give a uniform choice of the next centre. We enumerate the resulting event chain including idle events. Waiting times are absent.

After one contact from D the chance of any light is 3/8. The first possible A is four contacts away. The chance at that time is about 1.55544 × 10⁻⁸. The cold A also needs at least four contacts to reach D. [Time series](asynchronous.csv) propagates mass in units of 2⁻⁹⁶. Each division rounds down and the missing column bounds the uncertainty of any event. Reachability uses a separate unrounded set.

This comparison preserves parity while changing the contact law. It does not reproduce simultaneous flights on an asynchronous machine. A [delayed read](READING.md) is yet a third experiment.
