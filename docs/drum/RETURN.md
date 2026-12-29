# When the retry supplies the answer

[Drum](README.md) · [Read the strip](WRITING.md) · [Run the observer](index.html#retry) · [Compare histories](index.html#alias)

## The standby

The two incoming spots are at $-2,+2$. The first starts at zero and the other at one. Call the state at time 2 the decision cut. All incident and turning cells are empty. The yielding strip is still waiting for its first transfer. The apparatus rejects a cut that would split a work episode or follow an earlier payment.

The [process harness](../../research/aether-drum/examples/drum_controls.rs) uses native executables and pipes. The apparatus stays alive while three other processes act on its record.

1. `drum exchange 6` offers two numbers. At $n=64$ each is $0.2461534503055917$. The listener receives no work total or mark.
2. `drum listen` emits `T` for a tie at resolution $2^{-24}$ and `W` for a difference. This is a protocol convention. An empty input produces no stroke.
3. The existing `ebb standby 1` answers `copy` on the tie. With policy `never` it answers `wait`, which the harness maps to `original`. The decision is returned to the waiting apparatus. Nothing in the pressure law requires a tie to lead to a copy.
4. The apparatus continues the same motion for another 24 units. A copy buys a second field at a fresh cost of about $0.500244140625$. The first two positions alone go through `drum infer`. The harness checks the process responses against the same continuation in memory.

The policy is a deliberately poor test of delivery. The [identical optical returns](WRITING.md#two-kinds-of-silence) from a free and a loaded skin give it no way to infer the pending work. Elapsed time in the process scheduler never advances the ring.

| Extra flight from the cut | First two positions | Marks by 26 | Total work |
| --- | --- | ---: | ---: |
| No copy | $+0.5,-0.5$ | 3 | 0.000860455 |
| 2 | $+0.5,+0.499999999987$ | 7 | 0.001915925 |
| 6 | $+0.5,+0.5$ | 5 | 0.001607902 |
| 8 | $+0.5,+0.5$ | 7 | 0.001785364 |
| 14 | $+0.5,-0.5$ | 3 | 0.005367213 |

At flight 6 the new lights arrive at 8 and 9. The first three marks start at $2.75,10.75,14.75$. Each costs $0.000373723605$. The expected second mark has become the third. The first two positions now report simultaneous illumination shifted half a unit to the right. Neither source moved.

The [ten process trials](standby.csv) distinguish identical wire bytes from identical printed estimates. At flight 2 the estimate matches at six decimals. At flight 4 the small inferred delay prints as `-0.000000`. At 6 and 8 the positions themselves match. At 14 the count matches the quiet control, yet a single third episode costs more than five times the quiet run's entire work. See the [twenty continuations](retry.csv) for all the closed marks. They use the same initial preparation.

## The short ring

The last comparison still allows a clock to expose the extra light. Can a change of geometry defeat the clock too? Compare two preparations.

| | A | B |
| --- | --- | --- |
| Circumference | 16 | 12 |
| Spot centres | $-2,+2$ | $-1.5,+2.5$ |
| Starts | 0 and 1 | 0.5 and 0.5 |
| Additional illumination | 8 and 9 | none |
| Source cost | 1.00048828125 | 0.500244140625 |

The strip sees neither optical footprint. The inward waves agree for the reason given in [the first comparison](WRITING.md#two-kinds-of-silence). Now consider the next pair of arrivals. On the short ring, the right spot's outward wave travels $8.5$ to $x=-1$ and the left spot's travels $9.5$ to $x=+1$. Add the start time $0.5$. On the long ring the copy travels one unit from each source to the corresponding edge, starting at 8 and 9. Both supply the same incident waves at the edges at times 9 and 10. These are distances between the indicated centres and edges. Each packet has finite support.

At 64 sites per unit the two full work episodes close at 2.96875 and 10.96875. **Every one of the six sampled quantities at every site in the strip still agrees** through 816 steps, to time 12.75. Local work agrees for 944 steps, to 14.75. Both worlds have three closed marks at time 18. Their total work is then 0.001121170815 and 0.000860454575 respectively.

This is an exact comparison of finite records in [alias.csv](alias.csv). It holds on four meshes. A reader restricted to this common prefix must give the same answer to both histories. It can be wrong or remain undecided. An observer with the circumference, the source bill or the full exterior optical movie has different evidence.

* Move the copy by one time step in either direction. The second mark changes on every tested mesh.
* Remove the copy or give both rings circumference 16. The pair no longer agrees.
* With circumference 14 and flight 8, the two marks agree even though the local motion already differs. With circumference 10 and flight 4 a tiny difference survives even in work. The [two platforms](CHECKS.md#the-one-step-disagreement) disagree by one step about its first local appearance.

## A probe

An observer with a fresh source can try to find a moving surface. The [probe experiment](probe.csv) forks the states at time 2. Use a free and a loaded ring with the same previous illumination. Pay for an identical new spot on each. Continue to time 16. Compare **two different pairs**.

* Compare the free and loaded probe replies by time, site and signed outgoing amplitude bits. Also compare their integrated energies after rounding. This comparison requires a reference run.
* Compare the loaded run's list of closed marks against the loaded run with no probe. Equality includes the start, end, work, position and width. It leaves unreported motion unconstrained.

At $x=1.5$ and $n=64$, the [three examples](index.html#probe) give the following readings.

| Start | Probe energy | Loaded minus free return | Same signed movie | Loaded marks unchanged |
| ---: | ---: | ---: | --- | --- |
| 3.5 | $1/1024$ | $+7.74444\times10^{-7}$ | No | Yes |
| 5 | $1/1024$ | 0 | Yes | Yes |
| 14.5 | $1/4$ | 0 | Yes | No, three marks close |

The third probe leaves without reporting a difference while adding an episode to the record being sought. In eight of 72 conditions at each of three resolutions the signed replies agree despite a change in the loaded record. The result depends on where and when the probe arrives. None of these trials provides a way for a lamp to recover an arbitrary past.
