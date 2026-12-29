# A moving standard of comparison

[Witness](README.md) · [Plan](CARRIAGE_PLAN.md) · [Second calibration](CARRIAGE_MARK.md) · [Source](../../research/aether-witness/src/carriage.rs) · [Inspect a road](index.html#roof)

The nominal fixed pointer failed on 29 meshes. In each of the 32 settings the higher of the two early throw energies lay below the lower of the other two. That gap ranged from $9.78\times10^{-8}$ to $1.10\times10^{-7}$. The absolute energies moved farther. Even a working separation can pass across a fixed threshold as a group.

We used that finding to design a second observer. The [plan](CARRIAGE_PLAN.md) records why the lever has a slope of 2.75. The two heights were then fixed from a new pair of loaded throws at 64. Only the last twelve settings were reserved for this device.

## Motion before the comparison

Give the reference pair a balanced sliding carriage of effective mass $M=1/8000$ with spring $K=0.002$, coupling $G=0.002$ and drag $c=0.001$. With carriage position $y$ and velocity $u$, let

$$
M\dot u=GR-Ky-cu,\qquad \dot y=u,\qquad 2\dot R=-Gu.
$$

The slide starts at rest. Over a step $h=1/n$, eliminate the mean reference speed and displacement in the midpoint rule.

$$
\bar u=\frac{2Mu+h(GR-Ky)}{2M+hc+h^2(K+G^2/2)/2},\quad
\Delta y=h\bar u,\quad u'=2\bar u-u,\quad \Delta R=-G\Delta y/2 .
$$

The sum of $R^2$, spring energy and kinetic energy decreases by $hc\bar u^2$. The slide moves until the main pointer lifts. The pointer pins the carriage and the remaining slide kinetic energy goes to heat. Its spring keeps $Ky^2/2$. None of the recorded pins disengages before a catch. Reverse the order of the slide and pointer updates for a control.

Motion of the unloaded roof in the linkage has no separate inertia. Its position is $0.027539158376496675+2.75\max(0,y-0.32)$. The parked control has the same moving slide with the roof set to 0.03660689904477761. That roof is calibrated on the loaded pair too. In the normal update order, both devices have exactly the same energy at the lip on every road where the pointer is released.

At 64 the first pair has enough speed to switch the light at 979. At 1478 the slide is pinned at $y\approx0.32329736$. Its strain holds about 0.00010452118. Drag and clamping have taken about 0.00006003188. This expense is already in the ledger when the pointer leaves the lip. The roof is precisely where the parked control expects it at this calibration. At 96 the moving stop sits lower. The late history reaches it and fails to reach the parked one.

## What travelled across settings

Count one success only if the four histories qualify, light exits, all four actuate after the distinguishing signal, and exactly the two early roads hit the lip. The [free comparison](../harp/SPLIT.md) instead requires a report on each early road and silence on the others through the bench cut.

| Prepared settings | Count | Harp free | Fixed pointer | Parked + slide | Moving roof | Reverse |
|---|---:|---:|---:|---:|---:|---:|
| Mesh 8 to 256 by eights | 32 | 29 | 3 | 3 | **27** | 27 |
| Emission changed | 18 | 0 | 3 | 3 | 0 | 0 |
| Tap changed | 18 | 0 | 3 | 3 | 0 | 0 |
| Narrow entrance | 3 | 0 | 0 | 0 | 0 | 0 |
| New meshes 264, 288, 320, 384 | 4 | 4 | 0 | 0 | **4** | 4 |
| New spatial imbalances | 8 | 8 | 0 | 0 | **8** | 8 |

The moving roof succeeds from 48 through 256 on every nominal mesh tested in that interval. The parked instrument still gets only three. On the new fine grids the smallest absolute moving margin is about $1.20\times10^{-8}$. The small spatial changes use Harp's mirrored beam at 96 and 192 sites per unit. Multiply the energies of the two halves by $1-b$ and $1+b$, with $b=\pm0.001$ or $\pm0.01$, at the same total dose.

The movement can compensate a particular variation of the returned light. It cannot track every way of changing that light. The lever loses the few changed-dose and changed-tap successes the fixed pointer had. The optical selection threshold remains ideal. We have demonstrated a comparison with a material cost under selected conditions. We have no grid-independent standard.

[All decisions](standards.csv) · [Carriage and work](carriage.csv) · [One trajectory](slide.csv) · [Reserved light](reserve/planes.csv)
