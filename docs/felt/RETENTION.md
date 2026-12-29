# A wave too weak to move a hand

[Notebook](README.md) · [Self-return](index.html#echo) · [Two inputs](index.html#pair) · [In flight](index.html#future) · [Limits](index.html#limits)

Times are mechanical ticks at four steps per section unless a table specifies the mesh. One mark is $\theta=10^{-5}$. Measurements are on the positive bare strike unless explicitly varied.

## What the old test loses

The last seat in [Tether](../tether/MECHANISM.md) could use an exact comparison of an incoming characteristic with zero. Felt supplies no such information. We stop the optical simulation at the first impact, keep its velocity, and ask whether the new local pair at A ever returns to four zero coordinates after moving and before hearing back. This tests a prerequisite for an analogous reset. Tether's original entire apparatus has not been rerun with this seat.

The [four-path comparison](roads.csv) has 332 nominal histories per path. Of these, 320 delivered an impact and twelve delivered none. The tick and velocity agree with the corresponding [old strikes](../tether/runs.csv). Only nine of 83 settings have all four expected directions, negative on live and once and positive on late and bare.

| Primary lengths in sixteenths | Impedances | Strikes | Both A and B still together before first return, after B moved | A unstrained and still before first return |
|---|---|---:|---:|---:|
| 21, 8 | 8, 24 | 320 | 17 | 0 |
| 21, 21 | 8, 6.75 | 320 | 0 | 0 |
| 21, 22 | 8, 6.75 | 320 | 0 | 0 |
| 22, 22 | 8, 6.75 | 320 | 0 | 0 |

The first return includes any prompt reflection. On the three long paths B cannot even move and come to rest before the reflection at the first join gets back. On the short path 17 simultaneous stops include a blank on both scales, with a path still in use. Apparent quiet survives. The unstrained origin does not.

## A packet supplied by the laboratory

On `hold` the initial rail facing the B shoe contains 64 consecutive samples after 768 empty ones. Its speed is $0.75 f_1/Z=1.40625\times10^{-5}$. The packet arrives on ticks 769–832. Its energy is $3.955078125\times10^{-10}$, about 0.238% of the optical impact. The shoe's unloaded transverse force from this input stays below the static limit. With an otherwise empty instrument all six masses remain exactly at their origins. The frame takes impulse and the entire packet energy becomes slip heat. A hypothetical force gauge or calorimeter could register it.

| Preparation | First B mark | First subsequent blank | Last B motion, either mass | B at rest | Shoe at rest |
|---|---:|---:|---:|---:|---:|
| Strike alone | 713 | 890 | 920 | 0.85944 | 0.35516 |
| Packet alone | — | — | — | 0 | 0 |
| Both | 713 | — | 911 | **1.16867** | 0.78756 |
| Reverse only the packet | 713 | 880 | 921 | 0.74596 | 0.22531 |
| Move the same packet to ticks 1153–1216 | 713 | 890 | 1218 | 0.85944 | 0.48634 |

The hand keeps the mark by **stopping sooner**. Both the packet-only trajectory and the empty trajectory have zero displacement. Ordinary addition with the strike trajectory would predict no difference at all. The fraction of load carried by static friction depends on the present motion and strain. The two runs have different friction histories.

The delayed packet gives a stronger caution. Its maximum absolute change in B hand position over the whole run is exactly zero. The pad finishes 0.13118 marks farther along. A test that checked equality of the two full devices failed for this reason. [End states](marks.csv) · [Difference ledger](contrast.csv)

## Let the shoe supply its own wave

Keep the branch length eight. Change its impedance from 8 to 0.25 after 1/16 of a unit. Both lines start empty. B's shoe first sends a wave on 712. B first reads on 713. At 737 the first rise reaches its peak. The first reflected component returns to B on 744, exactly 32 ticks after emission. The last arrives on 896. The peak force is **40.8763%** of the unloaded pad's friction limit. B stops moving after 915, retaining 1.04771 marks.

C receives its first wave only on 2760 and never moves. There is no return from C. The measured flux back through B's shoe is $1.4244651\times10^{-10}$. It is part of the original budget, recirculated through the branch. [Waveform and times](replay.csv)

* Remove the change of material while keeping a join at the same distance. The six trajectories coincide with the uniform construction.
* Place the recorded return, at its original delays, on the uniform branch at launch. Price this copy separately. Without the strike all six masses stay still. With the strike, B's two positions and velocities match the self-return run at every compared step through the later static certificate. The two fields and C need not match.
* Move the first join from 1/16 to 2/16. At the same impedances B drops to 0.95345. Change only the distal impedance to 1 at the nearer join. The four-step reading of 1.00662 falls to 0.99613 at 32 steps. This marginal crossing is sensitive to the scheme. [Reflection sweep](return.csv)

## A joint record at C

Change the material to `pair`. Price an initial 24-section packet at 75% of the new shoe limit. It arrives on 769–864. Its energy is $2.1357421875\times10^{-10}$. The table gives signed final displacements in marks, after static certification.

| Input | Hand B | Shoe B | Hand C |
|---|---:|---:|---:|
| Strike | 0.56671 | 1.25550 | 0.86765 |
| Packet | 0 | 0 | 0 |
| Both | 0.72028 | 1.56116 | **1.11472** |
| Strike with reversed packet | 0.45687 | 1.03623 | 0.70062 |
| Strike with delayed packet | 0.56671 | 1.25550 | 0.86765 |
| Reverse both | −0.72028 | −1.56116 | **−1.11472** |

On the combined preparation B goes blank on 869. C first reads on 2868. The separately supplied phase, width and position still matter. At a gap of 192 sections the smallest positive tested fraction that leaves C marked shifts from 0.5 at $q=4$ to 0.375 at $q=32$. For the hold instrument at B the corresponding values shift from 0.375 to 0.5. These are samples of a boundary. [Packet positions and signs](pulse.csv)

A more ambitious operation would route a mark exclusively to either B or C by changing only the packet. In 4,032 ordered comparisons, 4,024 have both static certificates. None has positive margin for that operation. This is a failed search over [these materials](route.csv).

## Before the last return

Subtract two unforced updates with identical material and path. Let $D$ be the elastic and kinetic energy of the coordinate and velocity differences plus the travelling energy of the rail differences. The linear parts subtract exactly. The dry contribution to the decrease in $D$ is

$$
h\sum_i(F_i-\widetilde F_i)(v_i-\widetilde v_i)\ge0
$$

by monotonicity of the dry graph, including at zero velocity. The slip and numerical debits are squares of differences. The line is lossless. Thus $D$ cannot increase in this discrete law. Opposite cuts, changed materials or further input would invalidate the comparison.

Minimizing spring energy over the shoe at fixed hand position gives

$$
k_{\rm eff}=k_0+\frac{\kappa k_1}{\kappa+k_1},\qquad
|x_0-\widetilde{x}_0|\le\sqrt{2D/k_{\rm eff}}.
$$

The initial difference in the packet trials costs precisely the packet energy. On hold the absolute bound is 1.17007 marks. The measured difference for the early packet is 0.30923 marks. The change from a blank to a readable positive mark is compatible with passivity. The [42 comparisons](contrast.csv) close the difference ledger to within $4\times10^{-23}$ at the sampled checkpoints.

**Use a stationary world as the second solution.** Pick static reference displacements $z$ supported by friction at all sites, with zero velocities and empty lines. Keep the real state intact. At any snapshot, compute $D$ relative to that reference. In the absence of additional input all future hand positions must lie in the interval of radius $\sqrt{2D/k_{\rm eff}}$ about $z_0$. The laboratory can calculate this from the world. The hand cannot.

The [bound program](../../research/aether-felt/examples/felt_future.rs) scales each pair of offsets towards zero until the load fits inside 0.99999 of each limit, then truncates onto a grid of spacing $2^{-42}$. It widens each computed radius by a factor of $1+10^{-8}$ and adds $10^{-14}$ in displacement units. The [reader](../../tools/felt/envelope.rs) checks the static inequalities as integers and recomputes the energy and radii. This is an analytical bound for exact evolution of the recorded discrete state with numerical evaluations of its energy. The padding is a rounding precaution. It provides no formal interval proof for unlimited floating-point execution or a continuous medium.

| Snapshot | Tick | Energy on lines | Future B interval in marks |
|---|---:|---:|---:|
| Hold, strike only | 2880 | $5.54\times10^{-13}$ | [0.81565, 0.90323] |
| Hold, both | 4928 | $2.12\times10^{-12}$ | [1.08296, 1.25437] |
| Shed, strike only | 7104 | $2.18\times10^{-10}$ | [−0.50484, 0.89791] |

Endpoints are rounded outwards. In the last row C is still undecided. At 13248 its own interval lies between 1.11035 and 1.24143. [Approach to rest](approach.csv)

Of 194 uniform controls without a static certificate, this test bounds 14 B hands in the negative band and one in the blank band. The other **179 remain open**. The test is sufficient only. We do not relabel any of these runs as stationary. [Every reference state](future.csv)

## How selective is the result?

The [range table](range.csv) repeats six preparations on the same 332 archived histories. The reserve settings were already public. The denominators include the twelve missing impacts. A comparison needs a fixed point for each relevant run. A missing certificate is an unresolved condition.

| Measured outcome at four steps | Holds | Other certified outcome | Missing certificate |
|---|---:|---:|---:|
| B loses its mark on the uniform path and keeps the positive mark with the packet | 13 | 125 | 194 |
| Same comparison using self-return | 7 | 131 | 194 |
| B goes blank, then C keeps a positive mark on shed | 16 | 70 | 246 |
| Impact alone never marks C, then the combined input gives the ordered outcome on pair | 3 | 134 | 195 |

The range test counts outcomes. It does not isolate the cause of each C mark. The detailed [causal controls](TRANSFER.md) use the selected bare example.

Vary one friction limit, one support spring, one link or one shoe mass by 5% in either direction at each site. The [neighbour table](neighbours.csv) retains 30 such changes per apparatus per mesh plus seven path and reference cases. Hold succeeds on 30 then 29 of 30 at four then 32 steps. Echo gives 27 at both. Pair and shed give 30 at both. On shed the four substituted primary paths all fail the stricter transfer test at both resolutions. The axes vary one at a time. These counts are descriptive, with no sampling distribution attached.
