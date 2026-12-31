# A past outside the thermometer

[Construction 44](README.md) · [Equalise](index.html#flux) · [Arrival](index.html#front) · [Heat pulse](index.html#packet) · [Equations](MODEL.md)

## Give every thermometer the same answer

At 64 take two histories, one aligned and one opposed. Stop both completely. Replace every scalar temperature by $20/222$. Charge the removal of motion and its replacement as heat. In each section preserve the signed difference $j$ of the two populations, reverse it, or mix it away. No new force or light acts during the dark run. The first two preparations are deliberately out of equilibrium.

For mesh 2 with the old currents retained, the centre skin in the aligned history starts warmer by **zero**. Two units later the temperatures are 0.090910162 and 0.090710542. The difference at that date is 0.000199621 on mesh 2, 0.000199512 on 4 and 0.000199456 on 8. Reverse the currents and the difference changes sign. Mix the currents away and every temperature stays at the imposed value. Both mechanical budgets stay zero.

In the opposed history on mesh 2 the scalar temperature span grows from zero to 0.00229144 over those two units. The weighted full spread falls from 0.00099735 to 0.00022928. There is no increase in the [full variance](LIMIT.md). The scalar instrument has started to see an existing difference. [All dark runs](flux.csv)

## Erase a neighbourhood too

Mix the currents in the nearest $k$ sections of **each** arm as well. The head, both nearby roads and every scalar temperature in the entire chamber now agree. No motion survives except heat transport beyond the cleared region. The remaining currents came from the two different pasts.

Each tick can carry a difference at most one section. The first possible difference in the B skin is at $k+1$. Write $\Delta j$ for the sum at the two nearest uncleared sections in the aligned history minus that sum in the opposed history. With the selected half stream and $\rho=1/(1+h)$ the contribution on this first tick is

$$
\Delta T_B(k+1)=\frac{h\rho}{16}
   \left(\frac{1+\rho}{4}\right)^k\Delta j .
$$

The initial difference reaches the inward population with factor $\rho$. At every intervening section only the forward part can arrive in time. Scattering retains $(1+\rho)/2$ of a forward difference and half streams. The last exchange has capacity weight $h/16$ at B. When $k=0$ only this last exchange and the first scattering are needed. No section remains for $k=96q$, and the two complete states agree.

[Front records](front.csv) give three observation rules. The middle one subtracts two ordinary binary64 readings. The last one asks for a difference strictly above $10^{-6}$. Here the cleared neighbourhood extends one unit from B on each arm.

| Mesh | First possible tick | Predicted difference there | First unequal stored readings | First above sensitivity | Time of that last reading |
|---:|---:|---:|---:|---:|---:|
| 2 | 65 | $8.054\times10^{-26}$ | 74 | 117 | 0.914063 |
| 4 | 129 | $2.187\times10^{-45}$ | 169 | 243 | 0.949219 |
| 8 | 257 | $3.216\times10^{-84}$ | 381 | 498 | 0.972656 |

All three ordinary subtractions at the leading edge return **zero**. The prediction propagates a signed contrast instead of adding the perturbation to a common temperature of about 0.09. The [independent replay](../../tools/kiln/replay.rs) transports that contrast separately at mesh 2. More spatial resolution can hide the first edge even as a later macroscopic difference persists. Time here is counted by the laboratory. A measured first tick depends on the observation rule.

## Pay for a witness

Start a separate copy from each preparation. Ask at the preparation and eight units later. A twin waits through the first appointment. All 39 comparisons give neither early nor waited slip. **Both** primed histories slide in all 39. Their terminal load bounds fall below 3.053 against 7.265625. The occurrence of work carries no distinction here.

| Cleared width | Mesh | Far current | First steps, aligned / opposed | Dry work, aligned / opposed |
|---:|---:|---|---:|---:|
| 1 | 2 | Retained | 169 / 169 | 0.08594957 / 0.08576275 |
| 1 | 4 | Retained | 334 / 335 | 0.09181104 / 0.09162653 |
| 1 | 8 | Retained | 665 / 665 | 0.09475451 / 0.09457119 |
| 1 | 2 | Reversed | 170 / 170 | 0.08443335 / 0.08462096 |
| 3 | 2 | All erased | 169 / 169 | 0.08519215 / 0.08519215 |

In all 27 preparations retaining a nonzero outside current, the aligned copy does more work. In the nine reversals tested, it does less. Only two of those 36 give different first steps. Both are single-tick differences on mesh 4. There is no comparable timing distinction on the finer mesh. Erase everything and each of the three meshes gives identical final states, checked for the primed and waited copies separately. A further body able to receive a small difference in dry work would be an additional experiment.

## Calibrate propagation without any histories

Give the middle section of a cold arm one unit of heat, half in each direction. The [240 packet measurements](packet.csv) stop before the fastest path can touch a boundary. The [checker](../../tools/kiln/audit.rs) sums the exact finite-step velocity correlations, independently of the field code. The largest absolute discrepancy in variance is below $5\times10^{-15}$ on the native Rust check.

For unit scattering, half streaming and elapsed time 0.5 the variance falls through 0.21710358, 0.21508034, 0.21407030, 0.21356568 and 0.21331347 as the mesh doubles from 2 to 32. The [free-space limit](MODEL.md#an-independent-length-scale) is $2(0.5-1+\exp(-0.5))\simeq0.21306132$. This calibrates a heat pulse in the chosen medium. It supplies no universal speed or claim about the behaviour of light in vacuum.
