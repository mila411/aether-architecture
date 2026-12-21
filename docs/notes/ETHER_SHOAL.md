# Shoal · The opening is gone

Construction 09 · [Observatory 17](../shoal/index.html) · [Previous construction](ETHER_VANE.md) · [Protocol](../shoal/PROTOCOL.md) · [Rust](../../research/aether-shoal/src/lib.rs) · [Reproduce the measurements](../shoal/README.md)

For seventeen consecutive contacts, a beam offered to every part of a ring would have returned without crossing anywhere. At the next contact three sites opened on the far side. The ring was still losing energy.

There was a way to get the same answer without ever having had an opening.

## The question

[Vane](ETHER_VANE.md) could compare the order of two encounters. It gave each of its moving mouths a permanent place in the world. Even an entirely dark junction kept three places to which a future disturbance could be delivered. What would a comparison belong to if the places themselves could lose that function?

We built a different material. A site retains two signed components of mechanical motion, travelling in opposite directions. The two components add to make a local velocity. A light front crosses in proportion to a function of that velocity. The rest reflects and pushes the material. The motion travels and spreads into neighbouring sites, losing energy to heat. No light stays inside the sheet between contacts. There is no object to follow from one opening to another.

The [field note](../shoal/FIELD.md) separates the historical motivations from our additions, including the threshold. In this experiment an opening is a connected region of positive transmission. We supply the ability to open at a speed above 0.5. We never tell a site to open again, tell it which source acted upon its neighbours or give it a relationship to an earlier opening.

## A first passage

Write two flashes at one seven-site patch on a 64-site ring. The first comes from the front at contact 0 and the second from the back at 8. Both have amplitude 2. Call this FB. BF exchanges the faces. A diagnostic instrument exposes a separate copy to unit light at every site on each contact. The original receives no further light.

| Contact | Sites open | Energy in motion | Largest speed | Total capacity |
| ---: | ---: | ---: | ---: | ---: |
| 9 | 7 | 10.162 | 0.94182 | 3.5874 |
| 12 | 0 | 9.1028 | 0.46841 | 0 |
| 20 | 0 | 7.3222 | 0.44157 | 0 |
| 28 | 0 | 6.0763 | 0.40970 | 0 |
| 29 | 3 | 5.9448 | 0.53275 | 0.29799 |
| 31 | 5 | 5.6951 | 0.71029 | 1.9915 |
| 36 | 0 | 5.1395 | 0.01897 | 0 |

The [first reading](../shoal/pulse.csv) after the gap is at least 28 lattice steps from every site that opened before it. The two components at the antipode each contribute 0.26638. A small part of the distributed energy becomes coherent velocity again. The [first two episodes](../shoal/returns.csv) last from 29 through 33 and from 39 through 43. A single final opening touches the original region at 63. By 69 the separate component maxima have a sum below 0.5. No dark evolution can increase that bound.

On a long absorbing line with one preparation, the same two components move apart. They never open another site after 11. With only diffusion a closed sheet stays closed. The ring supplies a return path. Diffusion makes the return harder. Setting its weight to zero preserves repeated returns. Raising it to 3/8 prevents even the first one in this trial. [Changing circumference](../shoal/paths.csv) to 63 or 65 shifts the first return to 29 or 30. On a 32-site ring the candidate touches the old region, disqualifying it as a new location. At 159 no candidate appears in the tested window. The [grid checks](../shoal/paths.csv) also retain a distant return when refining space and time together, within the available range of nonnegative stencil weights.

## What carried it

At 20, while everything is shut, fork the motion. The seven old sites hold about 0.000000600 units out of 7.3222. [Erase those sites](../shoal/cuts.csv). The far opening still appears at 29. Its integrated capacity changes slightly, from 11.504043 to 11.503865. Keep only those sites and there is no return. Remove either travelling component and there is no return. Each component on its own is already everywhere too weak.

Three edits preserve the energy **at every site**.

| Edit in darkness | First later contact | Minimum distance at onset | Later pulses through 52 |
| --- | ---: | ---: | ---: |
| Reverse both signs | 29 | 28 | 2 |
| Reverse one travelling component | 34 | 22 | 1 |
| Reverse both signs at alternate sites | None | — | 0 |

A fourth energy-preserving edit exchanges the two directions. The next opening is back on old ground. The energy alone does not identify the continuation.

Now [suppress all openings through 19](../shoal/sealed.csv) by raising the yield to 2. Restore the ordinary law at 20. Both writing flashes met closed material in the original trial. With no reading lamp, every mechanical amplitude at 20 and every later transmission agrees exactly. The old opening has no causal necessity here. What survives is a relation in motion written by light. With the reading lamp on, early transmission changes the pressure paid during reading and the equivalence fails.

## Two pasts, one new region

Take away the ring. Put a writing patch on either side of a 321-site line, 64 steps apart. Supply each with a pair. Motion from the left and motion from the right enter the intervening space. Exchanging FB and BF at just one source reverses one of those motions.

| Left and right | Global closure after writing | First new sites relative to midpoint | Subsequent bright intervals |
| --- | --- | --- | --- |
| FB and FB, or BF and BF | 12–28 | −1, 0, +1 | 29–33 and 39–43 |
| FB and BF, or BF and FB | 12–33 | −7 through −4 and +4 through +7 | 34–38 |

After either preparation, the [mechanical energy at each site strictly between the writing patches](../shoal/crossing.csv) agrees at every sampled time across the two runs. In that strip the right-moving component can only have come from the left and vice versa. Their squares do not contain the sign of their product. The transmission does. In the reversed case the midpoint stays shut throughout the encounter. Light passes on both sides of it instead. Either source on its own leaves the intervening region closed.

[Keep the first and last faces fixed](../shoal/interiors.csv). Write FFBB on the left and either FFBB or FBFB on the right, with 96 steps between sources and eight contacts between flashes. In the standard spreading material the late capacities sum to 93.013 and 39.375. The written mechanical energies also differ. In the no-spreading control, both written energies are 49.60554 and both sums are 143.55469. There are still **two** distinct late pulses in one trial and **one** in the other. Measuring only the integral would discard this distinction.

[Stagger the preparations](../shoal/stagger.csv). At separation 80 let the first patch go dark for eight contacts before the second patch receives its first flash at 20. The equal-order response begins at 47 and the opposite-order response at 52. The locations move as well. Knowing the time of a return alone would require knowing who started when.

## A place that was absent

At separation 80 and simultaneous launch, the central 17 sites have exactly zero motion up to and including the state before contact 14. The nearest illuminated sample is 29 steps from the edge of this strip. Fourteen updates can reach at most 28. We can omit the middle entirely, start a [new process](../shoal/PROCESS.md) at that contact and let it receive only the mechanical boundary traffic.

The [equal histories](../shoal/virgin.csv) open the middle at 37 and later open it again. Reversing one order produces two openings at 42. Every transmitting site in the later encounter lies in this previously untouched strip. With no early job, the motion agrees with the intact line. A weak job on the entire sheet at contact 1 breaks the equivalence. A closed strip can still take a kick. A missing strip cannot.

The laboratory decided to insert the material. The opening within that material formed without an instruction to do so. The comparison is available in the encounter between arriving fields. The calculation supplies no test by which this opening could identify itself as its predecessor.

## Two ways of asking again

Present a single common beam after the long rest used in Vane. The [Vane reading](../shoal/bridge.csv) is 0.36279 for repetition and 0.88113 for reversal. Shoal admits zero in all four cases. The two instruments have different preparations and different output channels. The old operation has gone.

A closed site can still respond differently to the next beam. [At the antipode](../shoal/reflection.csv) an FB history and a BF history give the same transmission at 29. A front-face probe returns 0.62368 or 1.0740. The larger return draws energy from the sheet. Reverse the probe along with the history and the two responses agree again. An externally known face is a reference.

[Send a new pair](../shoal/serial.csv) at the original patch. At a wait of 69 the old motion alone can never again open the ring. It nevertheless changes the response to the new flashes. The sign of the difference can change with the wait. At 32,768 the remaining contrast of 0.00506947 is accounted for by a nearly uniform velocity. [Remove the mean](../shoal/residue.csv) and that contrast vanishes. The repeated motions have dispersed. The ring has kept the net impulse.

## A construction and its failure

[Shoal](../shoal/OPERATION.md) illuminates the whole line continuously. No reader has to find a new opening. Four onsets indicate two equal orders and three indicate opposite orders in the nominal experiment. All four reference calls succeed. Delay one source by six contacts and an opposite order can give the wrong answer. A single patch can imitate both records of starts. A nonzero leakage floor removes the silences the construction needs. The counter, the incident sheet of light and the end of the experiment are supplied.

[Give the light a job](../shoal/index.html#job). In one trial the original worker exits at 34. At 41 the newly arrived worker receives 1.0513 units and performs an effect. Its complete later physical evidence agrees whether the first actuator paid or missed. The parent can count one action or two. There is no acknowledgement in the material law. Even a perfect record of the surviving motion cannot reconstruct an event that left no difference in it.

The next question is what happens if a receiver has to be made from that same motion. We have removed the aperture's permanent address. We have kept a counter that can wait outside, in perfect darkness, for the next opening.
