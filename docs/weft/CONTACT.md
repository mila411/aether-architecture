# A reader that moves the light

[Guide](README.md) · [Try the ring](index.html#clasp) · [Test the comparator](index.html#ear) · [Rust](../../research/aether-weft/src/reading.rs)

## Counting encounters

Use the [same local exchange and equal departures](MOTION.md). A site can send exactly when some count is at least two. Exchange preserves that predicate. In `contact`, the only permitted update is one sender and its two neighbours. The experimenter refuses to choose between multiple senders. A configuration with no sender has no next contact. The implementation counts possible senders to **audit** uniqueness. It gives no site a picture of the ring.

Equip every site with the same rule, `Clasp`. On arrival at an unoccupied reader with nonzero light, if one unit of every species is available, bind one of each. The bound set has zero signed sum, five energy units and a transverse orientation given by the incident sign. When the mobile population there becomes **empty**, release all four, forgetting their orientation. Check once after each arrival, including the remainder of a departing site. A dark site can still be full of motion.

All the following preparations are dark. Site 0 has `a`. Other sites have `q` except for the indicated changes. No site has a built-in role. We deliberately placed the unequal populations. The transition contains no preferred longitudinal direction. Here a reader means a place where binding occurs.

| Change | What follows the first contact |
| --- | --- |
| None | Two senders. The single-contact test declines to continue. With simultaneous flights, the eventual period is four for N = 3…64. |
| `h` at site 1 | One sender. The front goes round by decreasing index. |
| `h` at site N−1 | One sender. Reflect the whole preparation and the front goes the other way. |
| An empty site at 1 | Same signed field as the first reader experiment at every contact. No capture ever occurs. |
| `h` at both neighbours | Ten energy units tied down. Both readers still see light. No site can send again. |

## Why a circuit works

Number the contacts from a dark start with one `h` at site 1. The first sender turns `a` into `b`. It keeps +2, sends a −1 each way, and leaves the head holding its four constituents. The mobile population at the head is now one −1. On the far side, `q` gains a second −1 and becomes the next sender.

On firing, this pair leaves +1 behind. One −1 travels back, repairing the old gap. The other makes the next pair. More precisely, let eᵢ be a unit at site i with indices read modulo N. For 1 ≤ t < N,

```text
M(t) = e₀ − e₁ − e₋ₜ + e₁₋ₜ .
```

After the first contact the +2 at zero also receives a −1 on the next contact. For 2 ≤ t < N the mobile populations are the list `(0,1,1,0), (0,1,0,0), q, …, q` with one extra −1 at −t and one −1 missing at 1−t. This description includes N = 3. The only enabled sender is −t. At t = N−1 the pair sits on the reader itself. One more contact empties it, restores `h` and leaves `b` at zero. The entire preparation has reversed signs. Sign symmetry supplies the second lap.

The complete period is 2N since the sender returns only after multiples of N and the two dark sources differ. Light vanishes after N, while its signed continuation has changed. Each departure still splits equally. A hole at 1 goes through the same mobile states while the reader would be tied, then stays empty at release. At the dark instants both the hole and `h` have zero signed level. The two entire optical histories agree. The total energies are N+1 and N+6 respectively. This equality concerns M. An instrument that measures mass or total energy has different evidence.

A reader records just three local changes per lap. It binds, receives again and releases. Its record is independent of the circumference if it has no other clock. The second neighbouring reader blocks the far pair at birth. Further laboratory inspections count the same illuminated state, never another local contact.

[Complete records](circuit.csv) · [Only the head](audition.csv) · [All widths 3–64](sizes.csv) · [Tests](../../research/aether-weft/tests/eyes.rs)

In a separate [simultaneous experiment](locations.csv) place `h` at any one or two nonsource sites for N = 3…12. Equal indices mean one site. All 65 single placements keep moving and all 220 distinct double placements stop. The proof above uses adjacency. The wider placement sweep is finite.

## Keeping enough of the last encounter

`Compare` gives the same four constituents two ordered pairs. The slow pair takes sign s, the heavy pair initially takes −s. On a vacancy with opposing signs, return just the slow pair and orient the heavy one along s. Its energy of four remains unavailable to the mobile population. At the next capture only a slow pair is taken. If it is parallel to the heavy pair, neither pair can leave again. The head is locked. The heavy orientation and the locking rule are extra material assumptions. Binding measures energy held. It does not estimate a thermodynamic minimum for a bit.

In the closed circuit signs always alternate, so no lock occurs. The dark source returns but the pristine reader never does. In the comparison law [both possible collisions](../../research/aether-weft/src/evidence.rs) are counted with equal weight. At the start of each lap the triple can exchange or stay. Everywhere else those choices have the same effect. Either launch leaves a moving pair of one sign. Its completion prepares the corresponding dark triple for the next launch. Each new sign is fair even given the past.

Once locked, the mobile site behaves like the hole. **The wave keeps going after comparison has ceased.** The magnitude field at every site agrees for every sign sequence, including after lock. The orientation codes in the records are 0 for bare, ±1 for `Clasp`, ±2 for the retained heavy pair, ±3 for two opposing pairs and ±4 for a lock.

| Visits L | Fresh chance of matching alternation | Best accuracy with equal priors |
| ---: | ---: | ---: |
| 1 | 1 | 1/2 |
| 2 | 1/2 | 3/4 |
| 5 | 1/16 | 31/32 |
| 10 | 1/512 | 1023/1024 |

Take the first dark triple equally often in either orientation. Only two of 2ᴸ fresh sign words alternate. The closed law puts all its mass on them. Classifying a locked head as fresh and the rest as closed attains 1 − 2⁻ᴸ. L is an outside audit index. A locked head needs no count. One isolated sign at a newly emptied head or any record of magnitudes alone gives 1/2. A fresh source can match an arbitrarily long finite alternation. The probability of doing so forever is zero under this specific independent law.

[All five-sign histories](signs.csv) · [All alternatives through twenty laps](costs.csv). The latter groups equal physical states by multiplicity, including both initial orientations. Each row samples the launch phase. After lock, `pulse` still describes the mobile wave and the head keeps its earlier mark.

## Delivery without a shared step

Split the two equal packets. The [relay](../../research/aether-weft/src/relay.rs) reacts immediately to an arrival, settles, sends any pairs and settles its remainder. A packet carries four counts. The transport retains a destination until delivery. This changes the atomicity of a contact. It leaves the order of delivery outside the medium.

[All reliable orders](orders.csv) include reordering within a link. The audit state contains the site populations, a multiset of pending packets and the previous capture sign for checking alternation. Remove capture edges. A path to a stop or a cycle in the remaining graph would defeat a finite bound on deliveries to the next capture. Elimination from the ends gives the shortest and longest gaps, including the delivery that captures.

| Sites | States with one head | Delivery choices | Gap in deliveries |
| ---: | ---: | ---: | ---: |
| 3 | 51 | 127 | 3–10 |
| 4 | 263 | 915 | 3–16 |
| 5 | 1,295 | 5,807 | 3–22 |
| 6 | 6,175 | 33,903 | 3–28 |

There is no repeated sign or terminal with one neighbouring head in these graphs. These bounds say nothing about elapsed time. A second neighbour stops both fronts. The [native trials](wires.csv) use seven separate peers and a driver with pipes. Delivery numbers through zero label initialization. In `drop` the driver loses the single packet heading away from the reader. One capture remains and no next packet exists. The missing half-unit appears under `lost2`. In `queue` and `stack` the driver stops inspecting after 42 deliveries. This last cutoff is only a recording limit.
