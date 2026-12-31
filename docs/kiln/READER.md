# Kiln · A contact warmed by the question

[Construction 44](README.md) · [Try the contact](index.html#ask) · [Fixed setting](SETTING.md) · [Trials](gate.csv) · [Where the energy went](MEMORY.md)

## Operation

Choose a centre that creeps at a fixed rate but whose resistance to sliding is very sensitive to heat. The ends still speed up and soften. Both roads still change their mobility and transit time. The medium runs from preparation to the last push with these materials in place. The chosen centre has mass 8, cold yield force $465/64=7.265625$, $f=0$ and $w=15$ in [the same law](MODEL.md) as the failed device.

Prepare the ends with signs $a,c\in\{-1,1\}$. Wait 64 units, give B kinetic work $D=7.212178426156771^2/16=3.25096985317\ldots$, wait 64 more and give it the same work again. Compare to a world that skipped the first push. Output is local dry slip. A positive result spends mechanical work on the skin itself. No bit in the medium carries a previous response. No external code evaluates the signs to control a pulse.

The input energy is 20. The repeated copy receives $2D$, the waited copy $D$. The signs of the final speeds and the call times are bench choices. The primary comparison uses measured old speed to match work. [Change how the bench pays](INPUT.md) for a control on that access. The [matched thermal preparations](MEMORY.md) separately compare worlds with identical total energy.

## The prediction survives refinement

All **22** nominal settings with both ends present give the same decision. No slip at B during writing, the first push or the waited first push. Only opposed ends yield on the second push. The 22 include both input signs and both push directions on meshes 2 and 4, all four pairs with a positive push on 8 and the two A-negative pairs with a positive push on 16. Ten settings with a missing end or both missing give no slide. An aligned pair and a missing writer can agree.

Here A is negative. The four rows compare the two signs of C with positive pushes. The peak columns are independent high-cap trajectories. The last two columns are the **actual** output with the selected contact. Dates count steps after the second push.

| Mesh | Aligned peak | Opposed peak | Dry work, aligned / opposed | First opposed slip |
|---:|---:|---:|---:|---:|
| 2 | 7.181524 | 7.292291 | 0 / 0.009238 | 203 |
| 4 | 7.205509 | 7.316637 | 0 / 0.017770 | 396 |
| 8 | 7.217587 | 7.328888 | 0 / 0.021974 | 785 |
| 16 | 7.223654 | 7.335048 | 0 / 0.024066 | 1,563 |

The binary response is more stable than the work. Opposed dry work changes by a factor of 2.6 between the extreme meshes. These runs do not establish a continuum limit of the slip.

Every old hand and offset lies within a future bound of 0.032 before the first question and 0.012 before the second. That bound assumes no further push. A dry contact can be a more sensitive witness than either old unit mark.

## Why a threshold can be predicted without a slide

Take the same trajectory with cold cap 100. This control never slides. Compute

$$
Y_*=\max_n |F_n|(1+15\phi_{n-1})
$$

at the contact. The force is the new solution, the temperature the one available when that solution was made. The temperature multipliers, propagation, motion and heat agree up to the first attempted excess. For any smaller cap that is still greater than the earlier maxima, the same free solution therefore applies through every earlier stage. At the first strict excess, the trial leaves the allowed interval. From then on the two trajectories may differ. The high-cap trajectory predicts first slip only. The actual work requires the low-cap trial.

Over the nominal cases, the largest high-cap load while writing is 4.332486. The largest first and waited maxima are 6.718422 and 6.826167. The maximum aligned second load is 7.2236539484. The smallest opposed second load is 7.2922907461. Every tested unforced continuation after the probe windows has a [remaining load bound](LIMIT.md) below 0.337. Thus **any cap strictly inside the measured common interval of approximately (7.223654, 7.292291)** suffices for these nominal trajectories in the discrete model. The interval excludes reliance on a decision at exact equality. Its lower end comes from mesh 16 and its upper end from mesh 2. The selected value was [fixed before those two finer tests](SETTING.md).

## A narrow instrument

For the following [dose trials](gate.csv), scale **both** pushes by the same factor. Use A negative and a positive push. H means both hold, O means only opposed ends slide and S means both slide. The table reports the second push.

| Fraction of the selected work | 0.25 | 0.50 | 0.98 | 0.99 | 0.995 | 0.998 | 1 | 1.002 | 1.005 | 1.01 | 1.02 | 2 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Mesh 2 | H | H | H | H | H | O | O | O | O | O | S | S |
| Mesh 4 | H | H | H | H | O | O | O | O | O | S | S | S |

At double cost even the first responses slide. These sampled points do not prove monotonicity between doses. The page offers the small perturbations around the nominal setting. The larger failures remain in the table.

Change one parameter instead, again at meshes 2 and 4. The same four A-negative trials per change give the following outcomes. A control that returns the integration defect but keeps every section disconnected is called `still`. The original `pinned` material in [the earlier comparison](BREAK.md) also exports the defect.

| Single change | Second response |
|---|---|
| Export integration defect | Opposed only |
| Disconnect sections or halve the streamed fraction to 0.25 | Both hold |
| Increase scattering rate from 1 to 4 | Both hold |
| Open the backing vents at 0.5 | Both hold |
| Give B a small temperature dependence of creep, $f=0.25$ | Both hold |
| Increase stream fraction to 0.75 | Both slide |
| Reduce scattering rate to 0.125 | Both slide |

Slow exchange can starve the read. Faster exchange can make an aligned pair pass as opposed. The instrument needs a particular thermal history, a preparation family and a time to ask. Even the appearance of a clean answer is conditional.

## Time to ask

Keep the first appointment at 64. In one twin the first push is omitted. In the other it is paid. Give the last push after each stated gap, then follow B for 32 units. All 112 waited trials hold. In the other 112, 81 slide. Every terminal bound is below 3.905, so further unforced motion cannot change a hold into a slide. The table uses the same key H, O, S as above. Dashes are untested gaps.

| Gap | 4 | 8 | 16 | 24 | 32 | 40 | 48 | 64 | 80 | 96 | 112 | 128 | 512 | 4,096 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Mesh 2 | S | O | O | O | O | H | O | O | O | O | O | S | S | S |
| Mesh 4 | S | O | S | O | O | O | O | O | O | O | S | S | S | — |
| Mesh 8 | — | — | — | — | O | — | O | O | O | S | — | S | — | — |

[All gaps](delay.csv) · [Try the dates](index.html#delay)

At 40 on mesh 2 the opposed response reaches 7.263522 against 7.265625. Its neighbours at 32 and 48 pass the cap. Mesh 4 still gives a positive answer at 40. On the three meshes, every **common sampled** gap from 32 through 80 distinguishes the ends. That statement covers four dates. It cannot fill the gaps between them.

At 4,096 on mesh 2 the two repeated dry works are 0.0745817464 and 0.0745817473. The temperature spans immediately before the last push are still around $10^{-8}$. The two records remain numerically distinct long after the slide has become common. Compare the 0.074581745 from [levelling the same budget exactly](MEMORY.md). In the limit the slide remembers that the budget grew. It has lost which pair supplied the first twenty units.
