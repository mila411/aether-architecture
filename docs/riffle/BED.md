# A receipt without an address

[Guide](README.md) · [Take a walk](index.html#receipt) · [Bed](../../research/aether-riffle/src/bed.rs) · [Passage](../../research/aether-riffle/src/passage.rs)

## Two constructions, two prices

The first construction uses the invariant in [the six-outlet ring](SHELL.md). A local process lights its indicator on input ±2 or ±6. It receives a single signed level and nothing about the other process. In sector one, opposite indicators are complementary at every common frame. This includes every ordering of the local contacts. It requires neither a designated holder nor communication between indicators. The geometry, charge unit, opposite placement, choice of sector and instantaneous read are essential. It implements a passive distinction, with no energy budget for an actuator.

| Two heads in stationary sector one | Neither | A only | C only | Both |
| --- | ---: | ---: | ---: | ---: |
| Flight, opposite sites, same frame | 0 | 475,392 | 475,392 | 0 |
| Flight, opposite sites, C one step late | 237,696 | 237,696 | 237,696 | 237,696 |
| Flight, neighbours, same frame | 237,696 | 237,696 | 237,696 | 237,696 |

[All pairs](pairing.csv) weights each source by its assignment count and then each outgoing assignment equally. For the sequential contact law, the stationary probability that the first lamp changes during one encounter is 1,477,120 / 7,606,272. Thus even without a shared update clock the same-frame property survives, while disagreement with a delayed sample remains possible. None of this guarantees mutual exclusion in real processes.

The two-state cycle 5344 → 4354 → 5344 has positive probability at every finite repetition. Two separate [lamp readers](lamps.csv) see a perfect alternation. Pair one output with the partner's next output and they report both on, then both off. Neither reader changed its mind.

The second construction spends actual excitation. It can afford to do this only by changing the medium.

## A material with vacancies

Take a **different** ring, with six sites and four mobile slots at each site. Offsets −2, −1, +1 and +2 connect each site once to every site outside its own opposite pair. The slots contain +1, −1 or 0. A cell stores p positives and n negatives, written as the two digits pn. Vacant slots have zero excitation. Every assignment to the four outlets is equally likely. Incoming directions are discarded.

```text
M = p − n         U = M/4
E = (p+n)/2       K = M²/8       H = E − K
```

Put four positives at site 0, four negatives at site 3 and nothing elsewhere. After one flight, the former sites are empty. Each other site has an opposite pair and two vacancies. Inverting the signs delivers the same state. Supplying that state directly without an earlier request also works.

```text
SOURCE    40 00 00 04 00 00     optical 4   internal 0
HOLES     00 11 11 00 11 11     optical 0   internal 4
```

The medium remembers where its energy is absent. Take the three translations of the opposite pair as equally likely. At darkness a reader of all six lights has accuracy 1/3 for locating that pair. A reader of excitation has accuracy 1. One encounter later the best accuracies are 34,604/62,208 using all signed light and 50,400/62,208 using excitation. [Location test](locations.csv) groups the exact arrival probabilities by each visible report and sums the largest mass per report. Nothing distinguishes the two old polarities in this preparation.

## Let a coincidence pay

Three is the same rule at every site, applied on the launch and after **every** arrival. Exactly three positive motions with a fourth slot vacant bind to an inert product, leaving four empty mobile slots. The product holds all three positive excitations at this site. Each binding emits one work stroke W. The letter is an observation of the transfer. It does not carry a second share of the energy. The product has no further interactions. This irreversibility, room for a stationary product and preference for one sign are explicit concessions.

[One-flight counts](products.csv) from HOLES cover 12⁴ = 20,736 assignments. Only the original two sites can collect three positives on the next flight. Each other site has only two occupied neighbours. For a particular old site an incoming slot is positive with probability 1/4 and vacant with probability 1/2. The four donors are independent. Exactly three positives and one vacancy therefore have probability 4 × (1/4)³ × (1/2) = 1/32. The events at the two sites are disjoint.

| Reaction at every site | No product | One | Two |
| --- | ---: | ---: | ---: |
| Three positive, one vacancy | 19,440 | 1,296 | 0 |
| Three of either sign, one vacancy | 18,256 | 2,368 | 112 |
| Two positive, two vacancies | 12,372 | 7,656 | 708 |

The initial four positives suffice for at most one Three binding. After payment only one positive remains mobile. In the free process every two sites have a common neighbour. Any two different mobile values, including vacancies, can be exchanged in two flights by meeting there and reversing. This connects the fixed-count state space. The free process therefore hits some eligible configuration almost surely. Up to that first hit the active law agrees with it. A self-loop at HOLES allows any finite delay. No finite deadline is safe.

The guarantee depends on this budget and the mixing law. With two positives it cannot pay. A fully occupied ring keeps every slot full, so the required vacancy can never appear. Requiring four positives binds at launch. A return of the exact original drawing from HOLES has probability 1/20,736. It has four positives in one place, so **it does no work under Three**.

## How much of the original address survives?

Every immediate payment lands on one of the two old sites. This is conditional on seeing a payment then. Leave the receiver installed and let the old vacancies fill. The chance of an eventual first payment at either old site falls to

```text
0.3747248299 < P(home) < 0.3747248345.
```

The two members of the pair have equal probabilities. Choosing any two fixed sites without evidence would give 1/3. The small excess is a memory of the preparation. The probability of recovering the old positive site alone is half the displayed amount.

[Passage table](passage.csv) · [Independent backward computation](../../tools/check_riffle.rs). Keep the old pair marked only in the laboratory. Permuting within any of the three pairs and interchanging the other two pairs preserves the free law and the two target sets. Sorting by these operations groups 14,160 count states into 1,265 classes. Direct expansion of one representative per class uses 4,759,173 assignments. Reweighting by class size gives 51,482,970, also C(24,4) C(20,4). There are 245,654 directed edges between classes. Every edge count times its source class size equals the corresponding reverse count times its class size.

Start with 2⁶² units at HOLES. Round each conditional probability down to this denominator. Round down again at every multiplication of current mass by an edge probability. Absorb first hits into home and away totals. Both are lower bounds, so one minus the away total is an upper bound for home even after infinite waiting. At 512 steps 20,501,317,990 units still move and 59,132,910 units have been discarded to rounding. Both remainders are included in the interval above. The independent checker enumerates populations first, uses different pair labels and propagates floating hitting probabilities backwards from the targets. Only the integer run certifies the bounds.

## What is a receipt?

Within this preparation and Three law an instantaneous mobile frame has

```text
sum M = 0    before payment
sum M = −3   after payment.
```

All later flights conserve this sum. Even the positions of the three bound positives are unnecessary for reading the bit. But they still exist. Choices 8929 and 496 at HOLES pay at sites 0 and 3 respectively and leave the **same entire mobile field** 00 01 10 00 01 02. Their future mobile laws coincide. Someone allowed to inspect the immobile products could distinguish these sites. Conversely, an initially unbalanced mobile preparation could have the same light without a payment. The reader needs a known balance and closure.

[All 64 instantaneous windows](windows.csv) at the first opportunity show that omitting even one site leaves overlapping readings. A full frame separates all 19,440 unpaid and 1,296 paid branches. If only site 0 is omitted, 84 different readings are ambiguous. The best rule still makes 440 errors under the exact branch frequencies.

### Read one site per encounter

The [walks](scans.csv) read site i at step i, starting with site zero after the indicated first choice from HOLES. These are support witnesses. After the last displayed sample the final choice closes a cycle for the first four rows below.

| Truth throughout the walk | First choice | Repeated choices | Readings |
| --- | ---: | --- | --- |
| Open | 12470 | 12470 | 0 0 0 0 0 0 |
| Spent | 154 | 89 89 225 225 133 327 | 0 0 0 0 0 0 |
| Open | 111 | 149 767 | 0 −1 0 −1 0 −1 |
| Spent | 561 | 153 305 | 0 −1 0 −1 0 −1 |

Each finite repetition has positive probability. The particular infinite periodic paths have probability zero. Treating the scan as an instant can be wrong in both directions.

Give a stronger reader the net inward signed currents Fᵢ into the visited prefix 0…i during flight i to i+1. Count **all** crossing links, including wrap and two-site jumps. Summing the local balance over that prefix telescopes to

```text
sum of six readings + sum of five Fᵢ = final mobile sum + 3 B.
```

B counts bindings that occurred after their site was visited. With no such binding this correction recovers the simultaneous verdict. The final two paths in the table file start at HOLES again after choice 12470, then pay by 8929 behind the reader or 496 ahead. They have identical mobile frames after payment. The corrected sums are 0 and −3 even though both have paid. Boundary measurements and knowledge of where each flight begins are already extra instrumentation.

## A replacement process

[Paths](paths.csv) records the complete laboratory account in eighths. [Wires](wires.csv) gives a separate Ebb standby only W events. A second standby receives the suffix after the first event. The harness requires a reply before the next letter or end of input. The six light values go to a different process. A missing letter produces no decision.

One launch, its sign reversal and the unrequested dark preparation all produce `original` on the chosen path. The symmetric rule can pay twice in one arrival or in two successive arrivals. The live standby calls the second `duplicate`. A replacement calls it `original`. The bounded material can limit the count and can retain evidence of payment. It cannot certify who requested it, that anyone requested it, or which external job it should count towards.
