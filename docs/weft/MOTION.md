# Light with no next choice

[Guide](README.md) · [Dark ring](index.html#clasp) · [Old lamps](index.html#phase) · [Local Rust law](../../research/aether-weft/src/motion.rs) · [Flights](../../research/aether-weft/src/ring.rs)

## The impossibility comes first

Keep only the four digits of [Riffle](../riffle/SHELL.md). Reversing every transverse velocity sends each digit q to 8 − q. Darkness 4444 is fixed by this operation J. If a deterministic update F respects sign reversal, then

```text
J F(s) = F(J s) = F(s)    whenever J s = s.
```

Hence 4444 stays 4444. Even in a larger state space, any light odd under J must remain zero from a completely sign-fixed state. A deterministic symmetric medium needs some part of the motion to take the other sign. A call to a seeded generator would simply add a machine with a history of its own.

## What survives a meeting

Give each site counts (x,y,z,w) of transverse velocities (+1,−1,+2,−2). Neither speed class specifies a side of arrival. With unit mass per component, write

```text
n = x + y + z + w           2E = x + y + 4z + 4w
M = x − y + 2(z − w)         C = x − y + 8(z − w)
K = M²/(2n)                  H = E − K
```

The signed light is M. K is the kinetic energy of the common velocity and H is the energy of deviations from it. Both are zero at an empty site. C is the third moment. A laboratory can read it, the optical eye cannot. In this model H is internal motion, with no claim of thermal equilibrium.

| Word | Counts | E | M | C |
| --- | --- | ---: | ---: | ---: |
| `a` | 2 0 0 1 | 3 | 0 | −6 |
| `b` | 0 2 1 0 | 3 | 0 | +6 |
| `q` | 1 1 0 0 | 1 | 0 | 0 |
| `h` | 1 1 1 1 | 5 | 0 | 0 |
| `.` | 0 0 0 0 | 0 | 0 | 0 |

Exchange all disjoint triples of type `a` with `b` and vice versa. There is no test for darkness.

```text
a = min(⌊x/2⌋, w)          b = min(⌊y/2⌋, z)          d = a − b
(x,y,z,w) ↦ (x−2d, y+2d, z+d, w−d)
```

The residual population contains neither triple. Exchanging again restores the original. Each triple conserves count, both speed populations, signed sum and energy. Now send ⌊k/2⌋ of each resulting species of size k to **each** neighbour. Retain k mod 2. The two packets are identical. Add the arrivals to the remainder. There are no persistent tracks, choices, rotations of an outlet, time counters or visits to an earlier state in this rule.

Simultaneous flight reads all senders before any arrival. For a [single contact](CONTACT.md) exactly one site can send. In both cases reflection and translation of the whole preparation commute with evolution. An outgoing pair with signed value v contributes (i−1)v + (i+1)v = 2iv to the first moment, taken modulo the circumference N at the seam. Thus D = Σ iMᵢ mod N is conserved as well. Include bound motion in this audit. The positive collector explicitly distinguishes transverse signs.

A local turn is an involution. **A flight can erase information.** Compare `(2,0,0,0)` at site 0 versus the same cell at site 2 with all other sites empty. Both produce exactly one +1 at sites 1 and 3. A finite closed orbit need only become periodic after a transient. Recurrence of the initial population requires a separate check.

## Where the first light comes from

On a dark site x−y = 2(w−z). Therefore d = w−z, the turn reverses all signs and the retained slow units cancel. The retained signed sum r and the first measured field on a dark ring are

```text
rᵢ = 2 [(wᵢ mod 2) − (zᵢ mod 2)]
Mᵢ′ = rᵢ − (rᵢ₋₁ + rᵢ₊₁)/2 .
```

Each departing packet carries −rᵢ/2. Only variation of this residual across space is visible on the first flight. The homogeneous preparation `aaaa` alternates between two populations in perfect darkness. `hqhq` stays dark even with unequal energy densities. In `abab`, all sites start at the same energy and even a spatial mirror through site zero changes nothing.

| Flight | Site 0 | Signed field | Total K |
| ---: | --- | --- | ---: |
| 0 | 2 0 0 1 | 0 0 0 0 | 0 |
| 1 | 2 0 1 0 | +4 −4 +4 −4 | 32/3 |
| 2 | 0 2 1 0 | 0 0 0 0 | 0 |
| 3 | 0 2 0 1 | −4 +4 −4 +4 | 32/3 |
| 4 | 2 0 0 1 | 0 0 0 0 | 0 |

Start the experiment at flight 1. Every luminous site has components of just one sign. The next completely dark configuration was made by a previous collision. With total energy 12 and no new input, it releases the opposite light, becomes dark, then restores the complete earlier luminous state. [Follow the individual counts](tracks.csv).

**The flash survives disabling the exchange.** `Through` uses the same split. Its sign is reversed on the first flight and the alternating start has period two. The exchange matters for the [travelling crests](SWEEP.md). The grain size matters for both. With m copies per site in `abab`, even m divides exactly and stays dark. For odd m the first signed amplitude stays at four with 3m components and energy 3m per site. K/E = 8/(9m²). The same ratio holds if every mass is scaled by 1/m to keep the total fixed. The [first and peak fractions through 64 copies](division.csv) oppose a continuum interpretation of this effect.

## Transfer the old dark state

We cannot recover counts from Riffle's four digits. Instead we intercept **all** 14⁴ compatible outgoing assignments before travel. [The bridge](../../research/aether-weft/examples/dark.rs) runs the original `Layout::Flight` and discards only slot identity on the Weft side. In [bridge.csv](bridge.csv) the three local groups `u, v, h` are (4,0,0,2), (0,4,2,0) and (2,2,1,1) with weights 1,1,12. The last symbol is local to this table. It has an extra `q` compared with the CLI's `h`. The 81 rows per law have total weight 38,416. A first flight of −1 in the column `first` means no light anywhere through transient and cycle.

| Transport | First light at 1 | First light at 2 | Forever dark | Ever reproduces (+8,−8,+8,−8) |
| --- | ---: | ---: | ---: | ---: |
| Riffle, one flight only | 33,182 | — | — | 1 on that flight |
| Weft | 0 | 16,512 | 21,904 | 0 |
| Through | 0 | 16,512 | 21,904 | 0 |
| Stride | 17,678 | 0 | 20,738 | 2 |

All three local groups have r = 0. After one flight the fast remainders can differ. To isolate the importance of distance, `stride` sends pairs of magnitude two out to distance two, retaining odd units as before. Then `uvuv`, stationary in Weft, goes through the old saturated picture, `vuvu`, its opposite picture and back. On this small ring the two longer paths meet at the opposite site. No choice between directions is needed. These preparations explicitly supply more information than the old digits.

## A clock made from rejected inputs

Give Weft [every packet in the old working sector](lamps.csv). Four slow and two fast components per site give 2,136 distinct count arrays across 240 balanced frames, weighted by 950,784 assignments. We use [the original lamp](../../research/aether-weft/examples/pairs.rs). It accepts even M from −8 to +8 and lights for magnitude 2 or 6.

Every lamp fails on the first flight. The slow and fast species each have even total at each site, so their retained signed sums vanish. Opposite sites receive the same two packets. All four readings are odd. Every full flight thereafter flips the input parity everywhere. The old complement holds again on even flights. We tested the range and the complement throughout every transient and cycle. The full periods are 4 for weight 742,912 and 12 for 207,872.

Here is the parity argument. Write Sᵢ = xᵢ + yᵢ and jᵢ for the number of slow units sent to one neighbour. Divide the ring into its two opposite pairs.

1. Initially D = 2 by the old sector. As Mᵢ = 2xᵢ + 4zᵢ − 8, the sum of x over the odd sites is odd. Balance gives the same for the even sites. Both parities persist. Turning changes x by an even number and departures and arrivals across a pair come in twos.
2. The sum of S on each pair starts at 8. Suppose each sum remains divisible by four and all four sites agree in parity. With even S, jᵢ ≡ Sᵢ/2 − xᵢ mod 2. With odd S, jᵢ = (Sᵢ−1)/2. Either way the sum of j on each pair is odd.
3. Each Sᵢ loses 2jᵢ and gains the opposite pair's odd sum. Every parity flips. The change in either pair total is twice the difference of two odd sums, preserving the induction. Mᵢ has the parity of Sᵢ.
4. When the levels are even, D = 2 gives M₁ + M₃ ≡ 2 mod 4. Balance gives the same residue for sites 0 and 2. This is exactly the lamp complement in the checked range.

A local check of evenness now supplies a common two-phase signal. Its synchronization depends on complete flights. Let site zero alone send once from the original preparation and the phases split for 475,392 assignments. D remains unchanged. The [dial](dial.csv) tests this intervention separately after each full step. It never uses site zero to decide who moves in a tie.
