# Before distance. Clocks and neighbours made of aether

**Replace 24 grains with a connected world of 48. No optical record at the observer changes.**

What if I flash once more? In each world one observer uses its first emission as the cue for one additional probe. In trial 1, reception starts to differ at interval 3. Red differs by more than $10^{-5}$ at interval 4. Yet if my other self in the larger world does the same thing, the light agrees again.

[Compare worlds](../origin/index.html#cover) · [Observed light](../origin/twins.csv) · [Eight trials](../origin/cover.csv) · [Reproduction](../origin/README.md)

Here “I” is the first grain whose internal rotation matures enough to emit a probe. There is no consciousness or volition. The laboratory compares worlds. The observer has no second universe, names of other grains or view of all their clocks.

| Question | Result | Retained assumptions |
|---|---|---|
| [Place](#locality) | Repeat contacts, finite groups and countable paths | Recognition, finite supply and contact acceptance |
| [Time](#time) | Partial order of events and emission periods of mature rotators | Ordered pair updates and a rotation law per contact |
| [Perception](#light) | Emission, absorption and round trips in local flashes | Colour conversion, absorption and a detection floor |
| [Rulers](#metric) | Source-dependent intervals and triples incompatible under constant clock rescaling | A single reflector enabled by the laboratory |
| [World size](#cover) | Exact matches at different sizes and responses to asymmetric acts | Matched encounters. Frequency without preparation is unknown. |
| [Node death](#silence) | Old light delays suspicion, two sides write on recovery, the judge itself can stall | Roles, write rules and intervention boundaries |

<a id="hypotheses"></a>
## 1. Removed and retained assumptions

The [earlier ring](ETHER_FRAMES.md#strand) had order, neighbours, spacing and circumference. Start [`Cloud`](../../research/aether-sea/src/origin.rs) with no stored bonds. Grains have no position, distance, velocity field, grid, length, initial adjacency or timestamp. Numbers are laboratory references. Their magnitude, difference and digits never set direction or interaction. Point layouts are drawn afterwards.

This new law uses internal planar spin from `Turn` and complex amplitudes for weak light. It omits compression, spatial elastic gradients, flow, gravity and heat diffusion. Grains and partner recognition already exist. Birth here concerns bonds, rotation and emission.

### Sources and extensions

- [Huygens, Treatise on Light, chapter I](https://www.gutenberg.org/cache/epub/14725/pg14725-images.html) suggests motion passing between constituents. Grains without space, our rotation law and three optical modes are new assumptions.
- [Quantum Graphity by Konopka, Markopoulou and Severini](https://arxiv.org/abs/0801.0861) explores locality in a changing graph with highly connected and ordered phases. Here we start with zero bonds and use neither a quantum Hamiltonian nor an objective rewarding low dimension.
- [Causal sets in Bombelli and colleagues](https://mathweb.ucsd.edu/~dmeyer/research/publications/SpacetimeCausalSet/SpacetimeCausalSet.pdf) and [Lamport’s ordering of distributed events](https://lamport.azurewebsites.net/pubs/time-clocks.pdf) motivate local precedence without shared seconds. Reconstruct order from contacts without a spacetime manifold or relativistic light cones.

### First encounters

Propose an ordered pair of distinct grains. Only that pair updates on acceptance. Rejection advances no rotation, emission, absorption or memory. The proposal count supplies an external cutoff.

Start with 24 grains of equal unused supply $q=5$, zero angle and zero angular momentum. The [lottery](../../research/aether-sea/src/origin.rs) draws one uniformly and with probability 0.45 draws a remembered partner proportional to accumulated weight. With no partner or otherwise, draw uniformly among all other grains. This leaves **nonlocal opportunity** as an axiom. It provides no complete graph of transmission links.

Remove opportunities and ordering completely and no input selects the next two grains. `closed` is this control. Here the question of what comes first becomes concrete.

<a id="locality"></a>
## 2. Remembering a neighbour and shutting strangers out

If both have unused supply each spends one unit. On first contact they remember one another. On meeting again increase multiplicity $w$. Once either is exhausted, allow only previously remembered partners. A stranger never displaces an existing memory. These irreversible memories depend on the encounters. Each grain remembers at most $q$ partners.

### Balance of one contact

Let $J_i,J_j$ denote the two internal angular momenta at unit inertia and $m,d$ their mean and half difference. Spending supply releases one unit of energy across the pair. Denote the proposer by $i$.

$$
m=(J_i+J_j)/2,\qquad d=(J_i-J_j)/2,\qquad
J'_i=m+\sqrt{d^2+1/2},\qquad J'_j=m-\sqrt{d^2+1/2}.
$$

Their sum is preserved. Rotational energy increases from $m^2+d^2$ to $m^2+d^2+1/2$. Of the remaining $1/2$, a total $1/4$ goes to bonds and $1/4$ to source reserves. Proposal orientation breaks spin symmetry independently of labels. This angular momentum belongs to the internal plane, without a claim about spatial or translational momentum.

Compare final rows of [`birth.csv`](../origin/birth.csv) at 9,600 external opportunities. In `closed` no contact is ever proposed.

| Setting | Contacts | Supply-consuming pairs of units | Remembered pairs | Emitters | Emissions |
|---|---:|---:|---:|---:|---:|
| No opportunity `closed` | 0 | 0 | 0 | 0 | 0 |
| Rotation converted to heat `still` | 5,064 | 59 | 37 | 0 | 0 |
| Bond energy to heat, unrestricted contact `mix` | 9,600 | 59 | 0 | 22 | 1,774 |
| Standard `bind` | 5,064 | 59 | 37 | 23 | 1,133 |

Standard initial energy is 60. At the end 1 remains unused, 29.5 in rotation, 14.75 in bonds, 14.74936728 in sources, about 0.00002362 in light and 0.00060910 in heat. The unrounded absolute discrepancy is about $7.1\times10^{-15}$. Only grain 18 has two unused units and no eligible partner with which to spend them. It spins but cannot emit. [Bonds and first light](../origin/bonds.csv) places first emission at contact 135 and the last bond increase at 321. A witness appears before formation ends.

### How much space?

In [`scale.csv`](../origin/scale.csv) use eight trials each of 16, 32, 64 and 128 grains. No bond length is stored. Traverse final bonds by breadth-first search to measure shortest paths and components. Reachability is the fraction of distinct pairs sharing a component. Span is the largest finite shortest path. Take two subsequent intervals of $3N$ contacts each, their unordered pair sets $A,B$ and recurrence $|A\cap B|/|A\cup B|$. The table averages trial results for 128 grains.

| Law and draw | Largest group | Reachable fraction | Span | Recurrence |
|---|---:|---:|---:|---:|
| $q=1$ | 2.00 | 0.78% | 1.00 | 99.61% |
| $q=2$ | 78.50 | 42.84% | 60.38 | 91.38% |
| $q=3$ | 119.75 | 87.72% | 14.63 | 80.78% |
| $q=5$ | 127.00 | 98.46% | 8.25 | 65.14% |
| $q=5$, redraw a remembered partner with probability 0 | 128.00 | 100% | 5.00 | 54.57% |
| $q=5$, redraw a remembered partner with probability 0.9 | 107.75 | 71.01% | 13.63 | 77.87% |

With $q=2$ the degree limit of two permits isolated vertices, paths and cycles as finite components. Any apparent one-dimensionality follows from that limit. With $q=5$ increasing population from 16 to 128 increases mean span from 4.375 to 8.25 edges. This determines neither embedding dimension nor a continuum. Some trials still have unused supply at cutoff.

In `open` remember bonds and keep using them in draws while allowing strangers to interact. Recurrence is 12.84% versus 2.35% in memoryless `mix`. Memory alone biases reunions.

[Copy one formed state](../origin/leak.csv) and change only stranger acceptance. In eight trials each at $q=1,2$ enable one reflector at a time outside the first emitter's component. Over 16 intervals at detection floor $10^{-5}$, the standard rule gives **0 / 299** returns and `open` gives **299 / 299**. Both memory and rejection create the boundary. The `open` map alone cannot predict reachability.

<a id="time"></a>
## 3. Three meanings of time

**Contact order.** Take each participant's preceding contact as a parent. The two parents and their ancestors give the possible past of this contact. This is an [external audit](../../research/aether-sea/src/lab/origin/causal.rs). Neither ancestry nor a global serial number enters a grain.

In trial 1 the longest chain among the first 768 contacts had length 141. Of 294,528 distinct pairs, 40,696 were incomparable. Sort by increasing chain height and reverse each height group. This moves 754 contacts but preserves exactly all 118 corresponding emission records and every final state. [Eight trials each with bonds and without memory](../origin/causal.csv) also agreed. Omit rejected proposals from replay. Changing the order of two contacts competing for one grain can change the world.

**An individual period.** At each accepted contact advance internal phase as follows. Use post-contact multiplicity $w$, or 1 if there is no memory.

$$
\Delta\phi_i=2\arctan(0.24\,J'_i\sqrt{w}).
$$

This hypothesis bounds one change below half a turn. Represent internal angle in the `Turn` plane $x,y$ by $(\cos\phi,\sin\phi)$. After supply is exhausted, angular momentum stays fixed. Two turns of accumulated phase travel then enable reception and conversion. From the third turn onward each turn permits emission. Spin rate is an outcome and two preparatory turns an input. No rule specifies emissions per external second.

**Producing another event.** Can the external lottery stop? Divide each disk into sectors by order of first memory and width proportional to multiplicity. Let phase point to a prospective partner. In the [lottery removal experiment](../origin/release.csv) suppress emission during formation and enable it in the inherited state.

| When the draw stops and what follows | Eight trials |
|---|---|
| Mutual choice before meeting | No candidates, contacts or flashes |
| Mutual choice after a single encounter | Only those two grains choose each other. They flash 224 times in 512 contacts. The other 22 never participate. |
| Mutual choice after 9,600 proposals | All trials run out of mutually choosing pairs after 9–28 contacts. |
| Same formed state, only the last recipient nominates the next partner | All trials reach 512 contacts. All 24 grains participate and 20–24 flash. |

Pairs satisfying mutual choice simultaneously share no grains. Count the whole set as one layer and stop the audit at 512 layers. Reversing execution order within each layer leaves the result unchanged. Recipient handoff gives one contact per layer.

In this construction **order and clocks can exist without a next event**. Under mutual choice no phase advances while everyone waits. Recipient handoff avoids this standstill at the cost of a single chain of events. Only one grain holds the right to start. This tells us little about the spontaneous emergence of parallel time.

<a id="light"></a>
## 4. Light arrived. Whose was it?

The [optical law](../../research/aether-sea/src/origin/light.rs) has three complex amplitudes for clock flashes, blue probes and converted red light. All bands mix on the same contact. For amplitudes $a,b$ in the same band at opposite ends,

$$
\theta=\arctan(0.65\sqrt{w}),\qquad
a'=a\cos\theta+\mathrm i b\sin\theta,\qquad
b'=b\cos\theta+\mathrm i a\sin\theta .
$$

The exchange conserves $|a|^2+|b|^2$. Phase can extinguish light at one end. Each grain then absorbs 6% of the energy in each band. Heat includes the detector reading exactly once. Scale amplitude by $\sqrt{0.94}$ for the next contact. A mature negative rotator applies a real rotation through $\arctan J$ to the blue and red components. Red can also become blue. A positive rotator adds blue once on its first flash. Both signs emit a clock flash on each turn.

A flash adds $10^{-3}$ to the real component. Charge the source reserve the difference in field energy across emission, including interference with light already present. One measurement unit is the energy $10^{-6}$ of a single flash into darkness. The model dissipates through absorption. It omits back-reaction of optical phase on the clock hand.

### What the observer records

`Exposure` contains six values. For each of three colours it stores commanded emission strength and absorption since the previous flash. The command uses isolated emission energy units. Actual expenditure includes interference with the field. Interval 0 contains reception during preparation before the observer first flashes. The blue probe leaves at flash 0. Only subsequent intervals count towards a round trip.

- In trial 1, 12 grains emitted blue light. Ten had already received at least $10^{-5}$ of red in interval 0.
- Grain 15 emitted the first probe and [detected red at its next flash](../origin/trace.csv). With all reflectors off, residual blue was visible and red was zero. [Single probes and spontaneous emission](../origin/sky.csv) use different preparations.
- [Replay with only the emitters changed](../origin/voices.csv) covers 16 intervals after emission for each of 12 grains. In **55 of the 192 intervals, emitting too reduced the light received**. Grain 17 in interval 1 sees 0.003337 from itself alone, 0.007459 from others alone and 0.004315 together. The difference of −0.006481 is interference. Only the laboratory can run the isolated trials.

[Replay this difference in the observatory](../origin/index.html#light). Intensity alone cannot uniquely indicate the number of senders or whether they are alive.

<a id="metric"></a>
## 5. Three clocks fail to give a common distance

Following [Perlick on radar measurement](https://arxiv.org/abs/0708.0170), use emission and reception at one observer to delimit an interval. Leave the units in that observer’s flashes, without stipulating a speed of light or convention of simultaneity.

Form one sample with emission off and another with spontaneous light under the same encounters. Take the 23 actual emitters in the second as candidates. In copies of the first, enable one source and just one other grain as reflector. The source emits blue once on its first flash regardless of spin sign. The reflector converts between blue and red. The rest relay and absorb light. Light carries no destination. Here **the laboratory isolates the reflector** in a separate experiment from spontaneous emission.

Let $k_{ij}$ be the first interval after the initial flash in which absorbed red reaches the floor. The half-round-trip scale is

$$
D_{ij}\in\left((k_{ij}-1)/2,\ k_{ij}/2\right].
$$

This range halves the reception window. It leaves one-way travel time, reflection delay and path length unresolved. Fainter light may have arrived earlier. Leave a blank after 16 intervals without detection. Neither zero nor infinity represents this observation.

### One pair, two round trips

In [all 506 directions](../origin/radar.csv) an external audit also tracks causality using contacts alone. At runtime we require exactly zero red absorption until a blue influence could reach the reflector and a red influence could then return to the source.

| Source → reflector → source | Shortest bond count | Contact at emission | All contacts until a round trip becomes possible | Source contacts among them | First detection | Half-round-trip scale |
|---|---:|---:|---:|---:|---:|---|
| 5 → 19 → 5 | 3 | 49 | 318 | 30 | 6 | $(2.5,3]$ |
| 19 → 5 → 19 | 3 | 3 | 67 | 5 | 2 | $(0.5,1]$ |

Even under the same opportunities the two grains emit at different moments. With the same shortest path, different numbers of contacts pass before encounters occur in the required order. External counts restart after formation. Round-trip counts exclude the emitting contact.

### Could clock units explain this?

Allow one arbitrary positive scale factor $s_i$ per observer. For a shared symmetric distance for each pair, the two intervals obtained by reversing directions must overlap. This requires

$$
(k_{ij}-1)s_i < k_{ji}s_j
$$

Multiply the inequalities along a cycle of three observers to eliminate the clock factors.

$$
(k_{ij}-1)(k_{jl}-1)(k_{li}-1) < k_{ji}k_{lj}k_{il}.
$$

For 1 → 3 → 10 → 1 the first detections are 15, 5 and 4. In the reverse directions they are 8, 1 and 2 respectively. The left side is $14\times4\times3=168$ and the right side is $8\times1\times2=16$. **Even with a full flash period of uncertainty, no choice of clock units makes 168 smaller than 16.** This necessary condition for symmetry comes before any triangle inequality.

| Reception floor | Missed directions / 506 | Pairs detected both ways | Of those, unequal counts | Triples measured in all directions | Triples ruling out rescaling |
|---|---:|---:|---:|---:|---:|
| $10^{-10}$ | 0 | 253 | 179 | 1,771 | 37 |
| $10^{-5}$ | 13 | 240 | 188 | 1,530 | 107 |
| $10^{-3}$ | 359 | 41 | 24 | 16 | 0 |

[Four continuations](../origin/clocks.csv) from the same formed state give 107, 53, 85 and 93 counterexamples at standard sensitivity. Passing this test on a triple offers no guarantee of a global fit. Clock rate depends on contact history, emission times differ, and light interferes and attenuates in transit. This result limits **this observation protocol with constant clock conversions**. Other geometries remain open.

<a id="cover"></a>
## 6. A connected world of unknown size

It is easy to hide an unreachable population. In [the test](../../research/aether-sea/tests/origin.rs), moving two extra grains in a separate population always leaves the original record intact. Now construct a case where all grains are connected.

We draw on [Bilu and Linial on two-lifts](https://arxiv.org/abs/math/0312022) and [Casteigts, Métivier and Robson on topology recognition in anonymous networks](https://arxiv.org/abs/2101.01409). Here [`cover.rs`](../../research/aether-sea/src/lab/origin/cover.rs) tests the encounters and optical states directly.

1. Both the 24-grain and the 48-grain worlds start without memory or rotation. For each encounter of $i,j$ in the smaller world give two corresponding opportunities to $i_0,i_1$ and $j_0,j_1$ in the larger one.
2. Only at the pair’s first encounter does the laboratory draw a bit. Straight pairing gives $i_0,j_0$ and $i_1,j_1$. Crossed pairing gives $i_0,j_1$ and $i_1,j_0$. Reuse that assignment for the pair. Sides and indices exist only in the laboratory ledger.
3. Apply the usual contact law to each pair. If corresponding grains agree in internal state and in the order of remembered partners, they encounter the same multiplicities, rotations and light. Since partner numbers never enter the dynamics, the correspondence survives each contact. This is induction from the initial state.
4. Trace the bonds at the end. With no crossings there are two populations of 24. In all eight crossed trials the 48 grains form a single component. In [trial 1](../origin/cover.csv), 22 of the original 37 pairs cross, giving 74 corresponding bonds in total. The shortest route from grain 15 to its farthest grain grows from 4 to 5 bonds.

With ordinary emission, **17,562 emission and reception records** over eight crossed trials matched the corresponding originals. This count includes both counterparts in the 48-grain world. Comparisons use no floating-point tolerance. In trial 1 grain 15 has the same history across 68 flashes.

### May I change my own emission?

[`twins.csv`](../origin/twins.csv) compares reception at the same grain in units of a single probe. Interval 0 contains the first probe emission.

| Intervention in trial 1 | Red in interval 8, 24 grains | Red in interval 8, 48 grains | First red difference of at least $10^{-5}$ |
|---|---:|---:|---|
| Ordinary flashes | 0.01912276 | 0.01912276 | No difference |
| Only my counterpart in the 48-grain world withholds its first probe | 0.01912276 | 0.02085704 | 4 |
| Only I add one probe at the end of interval 1 in each world | 0.01381425 | 0.01936553 | 4 |

The first flash can cue the extra one. The laboratory selects just one grain to act. The very ability to choose one introduces asymmetry. When both counterparts in the 48-grain world also act identically for the second flash, the records agree again at every contact. Without crossings, changing a flash in the other population leaves this record untouched.

**Some worlds have no unique size as long as the same question is asked symmetrically.** Asymmetric action can make observations differ. It remains unclear how anyone inside could reconstruct the population from a single record. We deliberately matched encounter patterns across worlds. The result gives no probability of accidental agreement under independent draws.

<a id="silence"></a>
## 7. Light outlives a stopped node

[![Trial 2. Reception agrees for 51 intervals under a pause and a permanent stop. Both observers write at interval 50 in the pause trial.](../origin/silence.svg)](../origin/index.html#silence)

[Replay the silence](../origin/index.html#silence) · [Records by flash](../origin/silence.csv) · [Eight trials and decision rules](../origin/service.csv) · [Service experiment code](../../research/aether-sea/src/lab/origin/service.rs)

Following [Chandra and Toueg on failure detectors](https://ecommons.cornell.edu/entities/publication/7948ff49-7263-49f8-a29b-d062e7cbb240), distinguish missing a failure from suspecting a live peer. The detector here uses a small rule of our own.

Assign the first and second emitters in the spontaneously lit sample to roles A and B in the dark sample with identical contacts. The laboratory imposes service roles from here on. A stands by and B is primary. The other grains continue to absorb and transmit light.

- On each turn B makes one write and emits one red flash. Residual red interferes with the next flash. Colour is the only marking. There is no source number or emission timestamp.
- At each of its own clock flashes A reads the preceding interval’s red absorption. Once it has seen light at or above the floor, $K$ consecutive subthreshold intervals trigger one write at this and each subsequent flash. Detection stops writes immediately. A never starts judging if nothing reaches it from the beginning.
- Defaults are $K=3$ and a floor of $10^{-3}$. `Watch::see` receives a single `Exposure` from A. Neither rejected proposals nor B’s state advance the timeout.
- Intervene just after A’s 24th flash and lift temporary interventions just after its 48th. Normally run until its 80th. Both worlds start from the same state and random stream.

### Effects by intervention

| Intervention | B’s movement and work | Trials with both writing in an A interval, 25–80 | Of those, trials including causally unordered writes |
|---|---|---:|---:|
| Healthy | Continue contact, writes and emission | 1 / 8 | 1 / 8 |
| Pause | Maintain contact. Suspend work and emission temporarily. | 6 / 8 | 5 / 8 |
| Permanent stop | Maintain contact. Stop work and emission permanently. | 0 / 8 | 0 / 8 |
| Block light only | Continue writing. Suspend light temporarily. | 8 / 8 | 8 / 8 |
| Hold contacts | B keeps meeting one known peer. Queue proposals across the boundary of that pair in both directions. | 8 / 8 | 8 / 8 |
| Remove primary | Remove all contacts involving B | 0 / 8 | 0 / 8 |

Reissue held proposals in arrival order after release. The external fault queue neither stores nor copies light. Removing B’s contacts leaves other grains’ memories of B intact. The pause abstracts a garbage collection pause. No live service, garbage collector or TCP stack undergoes fault injection.

The first double-write measure requires at least one B write between consecutive A flashes and an A write at the closing flash. It can depend on the laboratory’s ordering. The second asks whether contacts connect a B write in that interval to A’s write. At each contact a separate audit passes the latest ancestral B write number to both ends. We exclude writes at the same contact from unordered pairs. The detector and optical law cannot read this variable. These measures count signs of dual primaries. Mutual exclusion and consensus are outside the experiment.

### A witness in trial 2

A is grain 22 and B grain 0. Fork the world into a pause and a permanent stop. A reads the following light.

| A’s flash | Pause | Permanent stop |
|---|---|---|
| 24 | Stop B’s work after this flash | Same |
| 35 | Red still about 0.001138, above the floor | Same |
| 38 | A starts writing after three dark intervals | Same |
| 48 | B resumes after this flash | B stays stopped |
| 50 | A and B each write once, with no causal chain between the writes | Only A writes |
| 51 | All six optical values at A agree from the first flash through this one | Same |
| 52 | Red about 0.004573. A stops writing. | Red about 0.000009787. A keeps writing. |

Furthermore, letting B write while pausing only its emission gives A the same light through the last interval as pausing B’s work too. The key assumption is that writes themselves leave the optical state unchanged. A deterministic reader given identical inputs cannot distinguish the two.

Now stop A’s contacts. A cannot count past flash 24. While the laboratory makes another 8,192 proposals, B produces **50–90 writes** per trial. A cannot even complete an interval of prolonged darkness.

### Would higher sensitivity help?

By default A first writes after a permanent stop at flash 35–44. Lowering the floor to $10^{-5}$ delays this to 49–63. Trials with both writing on recovery from a pause fall from six to one. Raising the floor to $10^{-2}$ produces double writes in all eight healthy trials. In three, A was already writing at flash 24.

Detecting fainter light reduces missed live peers while extending the visibility of dead ones. Both effects appear in eight trials. This small sample gives neither a production failure probability nor an optimal timeout.

<a id="boundary"></a>
## 8. What remains assumed

Grains initially know no partners. The medium now supports preferential reunion, reachable groups, local clocks and a reader whose only input is light. This construction establishes neither a physical luminiferous aether nor spacetime from nothing.

Three assumptions invite further work.

1. **Who remembers that it is the same partner?** Internal references persist across contacts. Could we reinforce a bond again if recognition depended only on traces of light or rotation?
2. **Who selected the first two grains?** Without external opportunities motion can pass only among known partners. Mutual choice stalls and a single right to initiate serialises events.
3. **Which of two symmetric observers may flash again?** The laboratory chose here. How much optical difference survives if finite source reserves or local fluctuations break symmetry on their own?

When the clock stops, there is no duration of waiting. While a peer’s light lingers, its death has no clear timestamp. The first judgement to blur in this world was whether a peer is here now.

[Nameless grains and two flashes](ETHER_RESONANCE.md) changes the first and third assumptions. It removes the stored partner and makes the next probe depend on each grain’s own motion. The opportunity to pick two grains still comes from outside.

[All 15 tables and reproduction](../origin/README.md) · [Medium source](../../research/aether-sea/src/origin.rs) · [Previous frame study](ETHER_FRAMES.md) · [Research purpose](../../ARCHITECTURE.md#research)
