# Four paid meetings and a fifth collision

[Prediction after the first ring](SEPARATION.md) · [Field](FIELD.md) · [Integer interval test](../../research/aether-spindrift/tests/cone.rs) · [Reader](../../research/aether-spindrift/src/readout.rs)

## A conditional law

Take a ring of N equally spaced input sites. Pitch D is a multiple of four. Each input j starts with a[j] in {0, 1} doses. The rest of the sheet starts empty and still. Every input receives the same amplitude-4 beam once at contact 0, including the sites with no material. Every load is connected. Use zero spreading, speed 2 for both the product and the internal characteristics, rotation sine 1/2, the two-mode price W = 1/8 and zero immediate restitution. No light arrives afterwards.

A layer is D/4 contacts. At layer k the right-going characteristic from j crosses the left-going characteristic from j + k. Their physical meeting place is D(j + k/2) modulo ND. The laboratory labels this position j for that layer. Nothing in the sheet stores k or j.

**Claim.** At layers 1 through 4 the launch at j is the product

```text
B(k,j) = a[j] a[(j+k) mod N].
```

Layer 5 has exactly these products as collisions. No launch occurs there or at any later layer. This claim is about the stated real arithmetic law. The tests also check the numerical code. Different coupling, nonzero spread, extra stock, missing light, other loads and later drives fall outside the claim.

## Why a fresh launch acts like passage

Initially a lit site with stock launches two halves. One with no stock launches none. The same pressure and same free emission leave the same wave in either case. Until a collision fails to pay, a colliding pair disappears, restores one dose and immediately supplies a fresh pair with the same two velocities at the next contact. Each unopposed half passes through. After each successful meeting the loose stock there is empty.

Inductively the occupied right and left rays continue as if they had passed through. The original matter can have changed partners many times. The coincidence depends only on the two endpoints. Summing the launches over j gives the circular autocorrelation at separation k while payment lasts. In particular the centre of 101 does not need an initial dose for the outer two places to meet. The first [eight-place study](masks.csv) had predicted a product over a contiguous run. At layer two that prediction failed for 166 of 256 words in the clear sheet.

## Enclosing every local past

A crossing at layer k depends on at most k + 1 initial slots. The two incoming amplitudes come from the adjacent, overlapping windows of length k. Periodic wrap may repeat a bit. Allowing all windows covers these repeated cases too. Between crossings a solitary mode streams unchanged, since d = 0 and it has no partner to radiate with. Thus all five layers are covered by 64 six-bit windows, independent of the size of the ring.

The [standalone calculation inside the cone test](../../research/aether-spindrift/tests/cone.rs) uses integer interval endpoints scaled by 10¹². Products, division and integer square roots round outwards. It begins with r = l = 1.6/√2 after the uniform contact. At paired sites take the velocity rotation in [the field law](FIELD.md), retaining strain. At all crossings compute

```text
P = 2r²l²/(r²+l²)
g = 2rl/(r²+l²)
(r_out, l_out) = sqrt(1 − g²/2) (r,l).
```

Here r and l are the values after any capture. The interval test assumes a pair according to the endpoint product through layer five. Each bound on layer k certifies the pairing assumption for the following layer through k = 4. These are conservative limits rounded outwards again for display.

| Layer | Lower bound on the offer with an impact | Upper bound | Consequence |
| ---: | ---: | ---: | --- |
| 1 | 1.141017 | 1.141018 | Pay |
| 2 | 0.551328 | 0.610287 | Pay |
| 3 | 0.294940 | 0.334416 | Pay |
| 4 | 0.177205 | 0.189050 | Pay |
| 5 | 0.110955 | 0.119835 | Keep the material |

After layer five all outgoing amplitudes are nonnegative and below 0.270. Suppose there were a first later launch. Every half still flying until then follows a ray that has escaped capture since layer five. Its accompanying component can only attenuate. Hence any new impact before or at that launch has both incoming components in [0, 0.270]. For c = √3/2 a mixed right amplitude is

```text
r_new = (1+c) r/2 − (1−c) l/2 + √W/4.
```

The left amplitude has the same bound by symmetry. Both remain nonnegative and below 0.341. An already captured ray with no associated moving half cannot share another capture in its direction without a new launch. All other steps can only attenuate. P is at most the square of the largest component, and 0.341² < 0.125. Even at a pile of old stock the supposed first launch cannot occur.

## What the inverse instrument measures

At layer five stop replacing the lost halves. For each k ≥ 5 mark the remaining opposed rays that would meet at j and j + k, remove both and put one dose at half-slot (2j+k) mod 2N. Each ray now survives only until its first unspent partner. The right and left populations are equal. If a pair from opposite directions were both still flying after N consecutive layers they would have missed a meeting that must have occurred in those layers. By layer N + 4 no mobile half remains.

The [recorder](../../research/aether-spindrift/src/readout.rs) actually runs a pitch-four sheet. It observes only the number of dissolved pairs at each layer from 1 through N + 4 and the sequence of final piles on the 2N half-slots. It removes translations and reflections of the piles, including a shift of half a slot. It does not see the input once the sheet has been prepared. The [reader](../../research/aether-spindrift/src/main.rs) separately enumerates candidate binary shapes up to rotation and reflection of the input slots. It evaluates the discrete prediction above, using no wave amplitudes or launch history. The preparation and the common sampling step are external knowledge.

### Finite boundary

- [All 1,696 fresh words](blind.csv) at N = 5, 7, 9 and 10 supported the four paid layers and the fifth collision. Some words have no eligible pair. All four first layers together have 15,904 post-flash launches.
- At N = 8, 11011000 and 11100100 have the same circular pair counts. In the [lean setting](separation.csv) their paid totals match at every sampled lag. At lag ten the first has one impact, the other zero. Distinct inputs with equal autocorrelation are called homometric. [Grimm and Baake](https://arxiv.org/abs/0808.0094) explain the general inverse problem. The extra record of exhausted collisions is specific to this construction.
- In the [clear limit](horizon.csv) the joint instrument resolves every enumerated class for sizes 4 through 18. For 19 it gives 14,309 records on 14,310 shapes. Two representatives, 9483 and 10509, share the same record. The [standalone archive check](../../tools/check_spindrift.rs) enumerates the configurations again using ordinary arrays. The wave solver tests all 5,090 representatives through 16 and the ambiguous pair at 19. The intervening larger classes use the discrete result.
- Recovering a class assumes a specific preparation. It cannot recover a unique source position, distinguish a mirror, tell which halves have the same ancestry, or establish any logical request identity. A counterexample to this scope starts with flying matter in [the equal-energy substitution](swaps.csv).
