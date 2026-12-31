# A differential receiver loses its decision

[Construction 44](README.md) · [Switch contacts](index.html#ask) · [Let it cool](index.html#age) · [Mechanics](MODEL.md) · [Limit](LIMIT.md)

## Ask the old question first

Release the same A and C as in [Skein](../skein/PRESS.md#ask-again). Each end costs ten units. Apply its matched kinetic dose $W=7.212178426156771^2/2$ in the positive direction at B. The old device distinguishes aligned and opposed ends by a slide. Its verdict changes with the contact. To separate the effects of transport and the choice of energy closure, change only one at a time.

These are [measured dry works](reads.csv) on mesh 8, with A negative and C negative / positive. The repeated copy pays twice. Every response has its own 64-unit horizon.

| Thermal boundary | Reader | First at 64 | First at 128 | Second at 128 |
|---|---|---|---|---|
| Trapped sections, exported defect | Mild | 0 / 0.090891 | 0 / 0.097658 | 0.229126 / 0.264476 |
| Trapped sections, exported defect | Strong | 0.079147 / 0 | 0.079147 / 0 | 0 / 0 |
| Conducting, returned defect | Mild | 0 / 0 | 0 / 0 | 0.105265 / 0.107645 |
| Conducting, returned defect | Strong | 0 / 0 | 0 / 0 | 0 / 0 |

The first two rows recover [the earlier run](../skein/again.csv). Among all 48 common input and read settings, first-slip steps agree exactly. The largest difference in impulse work, dry work, final mechanical energy or integration loss is below $4.89\times10^{-13}$, within the earlier table's printed precision. At mesh 4 keep the defect export and change only transport. The opposed Mild first read goes from 0.076209 to zero. The aligned Strong first read goes from 0.068649 to zero. Returning the defect to its own backing leaves these two verdicts unchanged. Closing the thermal path and changing the treatment of integration loss are separate interventions.

Across 40 closed trials with both ends present, **none** of the early reads slides. None of the waited first reads slides either. After an early read, every one of the 20 Mild repeats slides and none of the 20 Strong repeats does. Both signs of the push are represented at meshes 2 and 4. At meshes 8 and 16 the comparison uses A negative and the positive push. This is a deterministic set of sign, mesh and material choices. The endpoint at mesh 16 for Mild is 0.112244 / 0.114615. Even there both decisions agree and the amounts differ.

The maximum bound on the old hand and offset before the first of these closed probes is below 0.032. The maximum [future cold-cap bound](LIMIT.md) at the end of any of these probe windows is below 0.028, against 7.0625. An unforced late slide cannot rescue the distinction. A measurement of the gap at B, the exact trajectory or the amount of dry work would be a different test. Two distributed reporters that record only the occurrence of work lose this bit.

## Wait in the dark

Now leave the Strong chamber alone. Here is how far its state still is from the equilibrium of the two inputs. The span measures ordinary temperatures. The RMS includes motion of heat in both directions. All entries come from [age.csv](age.csv), mesh 2, no vent, local return of the integration defect.

| Age | Scalar span, aligned | Scalar span, opposed | Full RMS, aligned | Full RMS, opposed |
|---:|---:|---:|---:|---:|
| 64 | 0.062241 | 0.046948 | 0.028046 | 0.021072 |
| 128 | 0.043502 | 0.032836 | 0.019609 | 0.014733 |
| 1,024 | 0.00029031 | 0.00023627 | 0.00013086 | 0.00009937 |
| 4,096 | 1.009 × 10⁻¹¹ | 2.389 × 10⁻⁸ | 4.546 × 10⁻¹² | 9.516 × 10⁻⁹ |

The ordering of the two spreads changes. A finite observation of either curve cannot assign a time at which all differences vanish. In the same mesh at 512, with heat trapped, the scalar spans are still 1.363408 and 0.812032. With open vents, each world retains about $2.71\times10^{-11}$ in heat at 4,096. The closed worlds retain 20 within the numerical account. The [convergence argument](LIMIT.md) says where those worlds go.

## A memory made by the integrator

Export the contact solver's defect instead. The mean temperatures of the two conducting worlds separate. At 256 the remaining mechanical energy is below $2.3\times10^{-14}$ for either sign on all three meshes.

| Mesh | Defect lost, aligned | Defect lost, opposed | Absolute mean temperature gap |
|---:|---:|---:|---:|
| 2 | 0.01999449 | 0.02318586 | 1.43755 × 10⁻⁵ |
| 4 | 0.01010650 | 0.01170815 | 7.21465 × 10⁻⁶ |
| 8 | 0.00508109 | 0.00588342 | 3.61410 × 10⁻⁶ |

The difference in lost energy divided by 222 accounts for the gap up to the residual motion and rounding. Mesh refinement roughly halves it. A thermometer could exploit the discrepancy in this solver. It would be reading a difference in the energy left in the two boxes. This is why the primary experiment also closes that budget and why the [equilibrium preparation](MEMORY.md) specifies the total explicitly.

Internal transfers are signed. One unit of heat leaving one arm has to arrive at a skin. [Books](books.csv) lists the four transfers, the three changes between skins and backings and the local sources. All eight local balances, mechanical conversion and total energy are checked once per time unit in the paired reads. The largest recorded absolute discrepancy is below $1.35\times10^{-11}$ in chamber units.
