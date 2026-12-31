# Can a question put back the answer?

[Construction 44](README.md) · [Change the chamber](index.html#edit) · [Follow the heat](index.html#field) · [Sweeping the delay](READER.md#time-to-ask)

A and C each release ten units at time zero. The centre B has a contact that can slide. The **bench** can prepare copies, inspect every component and pay for a push. The **contact** can yield. A free thermometer, a sign of the launch, a copy of the chamber or a dry-work log would give it additional powers.

## Erase before asking

At 64 the old mechanical marks are out of reach without new work. Remove even the remaining motion, including waves, shear, displacement and delay state. Take the energy budget back to 20. Set every reservoir and both directional populations to $20/222$. Now ask twice with kinetic cost $D=3.25096985317\ldots$ each time, at 64 and 128. Compare a third world with **no A or C release at all**, prepared directly with the same twenty units of uniform heat.

The [bench](../../research/aether-kiln/examples/kiln_memory.rs) compares the entire evolving state at the end of the experiment to the blank control. In all ten trials, across three meshes, it is equal. The first push never slides. The second always does.

| Mesh | Temperature span just before the second push | First slide step | Second dry work, any past |
|---:|---:|---:|---:|
| 2 | 0.013746 | 170 | 0.108157 |
| 4 | 0.013697 | 338 | 0.115037 |
| 8 | 0.013673 | 672 | 0.118471 |

The first read produced a new thermal gradient. On mesh 2 the [record](trace.csv) goes from a span of zero to 0.100027 after two units, then 0.013746 after 64. Remove the motion and level the heat **again**, this time to $(20+D)/222$, just before the second push. This changes the work to 0.074582 on mesh 2. All copies still slide. The first read left enough energy to change the verdict even when a second intervention erased its distribution.

The [prior table](prior.csv) calls the two preparations `even` and `flat_after`. In `natural` the old relation is still readable. In `rest` the residual motion alone is removed. In `matched` the removed energy is replaced as uniform heat, preserving thermal differences. All three give the opposed-only decision. In `bias` and `reverse` the scalar temperatures agree while the two directions still differ. Both signs slide on the repeat, with different work. [Follow those currents in the dark](FRONT.md).

The equal worlds are deliberately prepared. An untouched finite run retains small differences. At exact equilibrium the [limit argument](LIMIT.md) excludes recovery of the original relation from these equal-energy preparations. A receiver that equates a slide with a remembered opposition can report an encounter that never happened.

## Ask before erasing

Let the original distinct worlds receive the first push while their temperatures still differ. At 128 take each state apart just before the second push. All trials below use A negative, mesh 2, positive pushes. Each response runs 64 units. The decisions hold in the ten sign and mesh settings in [edits.csv](edits.csv). The [refinement test](INPUT.md#refine-the-exception) asks how far the last interventions can be extrapolated. There are four input pairs at meshes 2 and 4 and two at mesh 8.

| Before the final push | Aligned dry work | Opposed dry work |
|---|---:|---:|
| Skip the first push (`late`) | 0 | 0 |
| Keep both pushes (`intact`) | 0 | 0.009238 |
| Remove all motion after the first (`rest`) | 0 | 0.014032 |
| Also replace its energy uniformly (`thermal`) | 0 | 0.014034 |
| As above, mix directions in place (`no_current`) | 0 | 0.011701 |
| Heat the waited copy uniformly to the same budget (`added`) | 0 | 0 |
| Level every temperature at the same budget (`flat`) | 0.074582 | 0.074582 |
| Cool the primed copy uniformly back to 20 (`subtracted`) | 0 | 0 |
| Set only the B skin of a flat world to its primed value (`skin_only`) | 0.008583 | 0.034108 |
| Set the B skin of the thermal copy to the common mean (`same_skin`) | 0.047602 | 0.057579 |
| Exchange B skin readings between histories (`swap_skin`) | 0.002079 | 0 |
| Give the thermal copy its own unprimed skin (`no_primer_skin`) | 0 | 0 |

Here `thermal`, `no_current`, `added`, `flat` and the last four controls are all at rest with **the same energy $20+D$**. In particular, the same budget gives neither slide, only the opposed slide, both slides or only the aligned slide. The remaining load bound at the end of every intervention is below 0.312 against a cold cap of 7.265625. Even during the intact repeat, no hand at B exceeds 0.956 in magnitude and no offset exceeds 0.674. A mechanical unit mark and a slide are different witnesses.

The first read does two things at once. For opposed ends it raises the span from 0.047233 to 0.104710 two units later. At 128 the span has fallen to 0.019424, **below** the waited span of 0.033029. Meanwhile the two B skin temperatures have moved from 0.071564 / 0.076078 in the waited copies to 0.092091 / 0.096628 in the primed ones. Their difference grows by only about half a percent. Much of the leverage comes from moving both old readings close to yield.

## What had to be moved?

For the aligned and opposed `thermal` controls on mesh 2 the mechanical energy explicitly removed and uniformly replaced is 0.00004742 and 0.00005374 respectively. A temperature field can carry the relation with **no** residual mechanical coordinate. Mixing the remaining directional bias at that point changes how much work is done. A uniformly hot chamber with just the primed B skin does not suffice to reproduce the selectivity.

Every edit of the B skin in the last four rows compensates half the signed energy at each outer backing. The donor is the indicated recorded skin, before any uniform replacement of residual energy in that donor. The [separate compensation test](INPUT.md#who-paid-for-the-skin) crosses that change with where, or whether, its energy is paid back. The experimenter has access to both histories for these edits. No exchange of copies occurs during an ordinary read.

Positive and negative transfers are recorded separately over **all** reservoirs and both directions. Their difference pays for the change in total heat. The lab provides the sorting, timing and removal of motion. Moving energy from cold to hot, measuring a state and erasing records would require an apparatus of their own. The accounts measure energy entering or leaving the chamber, and do not assign a thermodynamic cost to operating that external apparatus.
