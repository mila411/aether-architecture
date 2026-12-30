# How narrow is the effect?

[Initial questions](PROTOCOL.md) · [Notebook](README.md) · [Explore the limits](index.html#limits) · [Independent counts](../../tools/trestle/range.rs)

The questions were recorded before the first trajectories of the mobile frames. Materials, circuits, windows of interest and comparison criteria below were selected with access to the results. These are deterministic settings. Counts describe these grids only.

## What became of Felt?

Use the previous [pair and fork preparations](../../research/aether-felt/src/bench.rs), including the energy already travelling in a weak packet where specified. The anchored rows reproduce the earlier [marks](../felt/marks.csv) and [two-world test](../felt/fork.csv). For each mobile row the three feet have equal finite mass. Each lower foot now sees an elastic span. Leave the original direct line attached. Try the shared support and both pieces with the middle separated.

| Pair, nominal mesh | Strike | Packet | Both | Observation |
|---|---:|---:|---:|---|
| Fixed | +0.86765 | 0 | +1.11472 | Only the pair of inputs marks C |
| Shared, mass 0.5 | +0.70228 | 0 | +0.67417 | The combination never enters through time 64 |
| Shared, mass 1 | +1.03692 | 0 | +1.07704 | The strike alone enters |
| Shared, mass 65,536 | +0.86766 | 0 | +1.11473 | The old signs return on this horizon |

Entries are C hand strains in marks at verified rest for the fixed rows and time 64 for mobile rows. The energy interval for several light examples is still undecided. See [all comparisons](previous.csv). Adding a path and freeing the feet are two changes. A separated half still loads its own foot.

At mass 32 on the shared fork the two inputs give B **+1.01312** and **+0.94415** at time 64. C crosses at tick 2,838 in both. Its displacements first differ on 3,016. Their maximum difference is 0.08853 marks. Its entire three-state history agrees through time 64 and the subsequent sign is enclosed in the same positive band. B's opposite outcomes and C's common future band are certified in all seven mesh tests. This claim concerns a threshold observer. [Fork comparisons](fork.csv)

## Starting over

With the old `shed` material and trial feet $(1,1/2,1/8)$, `initial` misses the hand mark at C on every mesh. At nominal resolution the gap does show a mark from ticks 2,855 to 2,989. We looked for a retreat at B that could write an initially resting hand at C through the support.

The [screen](../../research/aether-trestle/examples/trestle_sieve.rs) tries 4,032 source settings at $q=4$. The factors are seven B foot masses, six support impedances, four hand springs, two links, four inlet release settings including no release, and three direct loads including no line. At the direct terminal C lets go before arrival when a line exists. Keep the first three time units of the B emission after the inlet flight. There is no time for C to affect it. A positive lobe with a measured peak and a subsequent blank fits the window in 3,945 settings. For each, try three C foot masses, five hand masses and ten dry limits, a total of **591,750** receiver trials.

For each C, replay the whole short train, the retreat only, the train with the retreat removed and a coasting foot. The score is the smallest of five margins, measured against one.

* Negative hand displacement at the end of the whole short train, with its sign reversed for scoring.
* The same quantity for the isolated retreat.
* Distance below clearance of the maximum absolute excursion with the retreat omitted.
* Distance below clearance for the coasting input.
* Distance below one of the ratio of initial foot kinetic energy to the [isolated minimum](TRANSFER.md#could-a-coasting-foot-alone-have-done-it).

For the first two margins subtract one from the scored magnitude. A strictly positive minimum passes. **6,225** receiver trials pass, spread over **665** sources. [All source rows](screen.csv) keep counts and the best receiver for each. Individual losing receivers can be regenerated from the grid. A missing short lobe uses a score of −999. No duration of retention is inferred from a short pass.

Run the best receiver on each passing source through time 64 for all three wave choices. There are 1,995 [full circuit rows](shortlist.csv). Of the 665 omissions, 596 avoid any C hand mark. Among all 665 sources, 255 give exactly one ordinary B entry, an ordinary and isolated C strain at or below −1 at the horizon and no C entry on omission. No moving-equilibrium claim is made from a shortlisting radius under continued interception.

### Why row 848?

Require an actual direct line to release, a feed lift and a lift strictly before the first B peak. This leaves 31 passing sources. The largest short margin among them is 0.407077530 at [row 848](screen.csv#L849). Row 851 scores higher without the timing restriction. Its lift is on 736 after its peak on 726. The selected peak comes six steps after the lift. Neither route can bring input to B during the selected retreat. This is an exploratory choice of a particularly clean time interval.

## Moving the boundaries

[708 settings](survey.csv) vary one parameter at a time, 177 on each of four meshes. Each copy uses its own intact positive retreat, if there is one. Require a blank before a possible support round trip and within ten time units, zero B input across the retreat, and disconnection no later than the first possible direct arrival. At time 64 require B blank, C at or below −1 ordinarily and on isolation, and no C entry on omission.

| $q$ | Eligible lobes | Full contrast | ±5% tests | Length tests |
|---:|---:|---:|---:|---:|
| 2 | 174 | 142 | 22/22 | 18/18 |
| 4 | 174 | 141 | 22/22 | 18/18 |
| 8 | 175 | 141 | 22/22 | 18/18 |
| 16 | 175 | 141 | 22/22 | 18/18 |

The lengths run from 0.5 through 32. Changing impedance here changes both density and tension, preserving wave speed. At nominal resolution halving the launch speed misses the eligible excursion. Doubling the hand stiffness at B fails the contrast. Late releases fail its causal requirement even if C still writes. Allowing 64 direct samples before disconnection leaves a gap of −1.05451 at time 64. Allowing 128 leaves −0.95582. These measurements neither isolate a critical value nor bound all intermediate settings.

## Looking for a delayed sign

While removing the scheduled releases, we noticed a delayed gap crossing in `floating` at a dry limit of $2\theta$ on the C ruler. At $q=2$ the crossing happens on the first flight. Even the no-return control reaches −1.00109. At $q=4$ that control stops at −0.99683. A single mesh would have overstated the effect.

Reduce that one limit by 1/16 in force units of $\theta$ to 1.9375. In the saved [friction sweep](friction.csv), the four **sampled** levels 1.875, 1.90625, 1.9375 and 1.96875 require a return for the ordinary gap mark on all seven meshes and give no mark with both lines attached through time 64. The sweep covers 27 settings on each of four meshes, five on each of three finer meshes and three circuits. At the nominal step, 1.75 gives no mark even with return, and 2.25 gives one early on all three circuits. Only the selected circuits have the extended [future checks](bounds.csv).

For the [equal indicators](SCALES.md#the-same-light-on-a-connected-apparatus), an exploratory search for a connected version of the symmetry included loaded and unstrained trials. The final [short grid](pairs.csv) retains unstrained trials with six equal slider masses, 15 common dry limits, two topologies and four launches. The selected mass 1/32 and dry limit $0.75\theta$ permit the same receiver to be compared on the two routes. Extended motion in [the follow-up](common.csv) can change a result at time 64. Four heavier-ruler cut cases have only a finite horizon. The symmetry argument holds for an equal pair under a common input.

## Earlier light

For each preparation use the `step` row at $q=4$ from [Felt](../felt/roads.csv) exactly once. The step name selects a historical launch velocity. All subsequent motion uses the new apparatus. Twelve preparations deliver zero speed and stay in the denominator. The source is a designed grid with 83 settings per history. The [record](roads.csv) compares four devices through time 64.

| Past | B crosses then ends blank in `cut` | C hand ends marked in `cut` | Gap ends marked in `round` | First gap delayed and both controls blank |
|---|---:|---:|---:|---:|
| `live` | 75 | 11 | 73 | 0 |
| `once` | 78 | 20 | 76 | 0 |
| `late` | 77 | 22 | 69 | 0 |
| `bare` | 54 | 32 | 37 | 3 |
| All 332 | 284 | 85 | 255 | 3 |

All 85 happen among the 284. This is co-occurrence. A claim about which part of the recoil was required needs the separate omission and isolation experiments. Count the very same `cut` outcomes at the very same horizon using the two local scales.

| C at time 64 | Gap blank | Gap marked |
|---|---:|---:|
| Hand spring blank | 68 | 179 |
| Hand spring marked | 2 | 83 |

Both hand-only rows had earlier gap marks. They are `live` at `dose4`, $n=32$, and `bare` at `base`, $n=80$. Of 332 cases, 264 have a hand entry at some point, 85 finish with one. A different question, how many gaps finish marked, yields 262.

For a delayed response require a marked final gap on `round`, first entry at or after 6,817 and **no entry at all** through time 64 on `no_return` or `two_lines` with that same strike. The survivors are `base`, `dose2` and `dose3` at $n=64$ on `bare`. Their first entries are on 6,893, 6,910 and 6,877. The latter two are finite observations. No probability of recognition or fault tolerance follows.
