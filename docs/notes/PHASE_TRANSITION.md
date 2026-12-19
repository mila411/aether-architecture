# The temperature at which a light path unravels and the light after a node stops

**The ether changed phase. Whether communication survived required another experiment.**

Send 5 requests through the same entrance every 32 time units. Stop A after A alone has read the first 2. Where do the next 3 go? The sender has no notice of the stop and keeps emitting from the same place with equal work.

| Sample and shared threshold | Start on side A and stop A | Start on side B and stop B |
|---|---|---|
| 25×15 vertices, earlier 0.076 | `AA---` | `BB---` |
| 25×15 vertices, earlier 0.071 | `**BBB` | `**AAA` |
| 25×15 vertices, 0.0737 after exploration | `AABBB` | `BB---` |
| 25×15 vertices, 0.0717 after exploration | `**BBB` | `BBAAA` |
| 49×29 vertices, 0.07197 after exploration | `AABBB` | `BB-AA` |

Each character records actual decoding of one request. `*` means both and `-` neither. Both sides use the same threshold in each row. When A read request 4 in the last row, missing request 3 stayed lost. We retain gaps and duplicates in [per-request exposures and times](../records/phase_links.csv) and [trial summaries](../records/phase_sequences.csv).

We evaluate material properties, light and communication in that order.

1. Coupling [heat and bonds](#law) produced two metastability limits in [one cell](#cell). A small locally heated region could [disappear or spread across the sheet](#front).
2. In [the light experiment](#path) equal temperature and pulse count yielded different transmitted work after different histories. Light still traveled after material connectivity broke.
3. In [the stop experiment](#stop) the receiving side switched spontaneously in one direction under certain conditions. Across these samples no shared threshold prevented both duplicates before the stop and loss immediately after it in both directions. The [control without a barrier](#controls) also showed a switch.

[Reproduction instructions](#replay) cover the numerical experiment and in-memory `Wave`. All quantities are dimensionless. Ordinary `Aether` and NATS delivery rules remain unchanged.

<a id="law"></a>
## 1. Assumptions about the medium

In [annealing and self-repair](ANNEALING.md) we placed two spring directions on a triangular elastic sheet. In each square, oriented bond fractions $m_+,m_-$ and the unbound fraction $1-m_+-m_-$ change. Add a degree of freedom $p\in[0,1]$ describing **how well these bonds can carry load**. $p=0$ denotes the ordered phase and $p=1$ the disordered phase. Even while deformation or heat remains, $p$ may recover.

We propose a constitutive law for a fictional luminiferous ether. We claim no historical observation of phase transition in such an ether. [NIST PFHub’s nucleation experiment](https://pages.nist.gov/pfhub/benchmarks/benchmark8.ipynb/) informed our nonconserved order parameter and interface treatment. Here temperature and spring work tilt the potential linearly. For latent heat and entropy we adapted ideas from [the thermodynamic phase-field model of Penrose and Fife](https://doi.org/10.1016/0167-2789(90)90015-H) to the discrete lattice energy.

### The same springs carry light and move the phase

Write $E_\pm$ for work per unit bond from extension and transverse displacement on each diagonal and $P=m_+E_++m_-E_-$ for work at complete order. All optical modes contribute to $P$. Combine the existing orientation storage term with the following free energy. Count each pair of cells sharing an edge once.

$$
F = \sum_i \left[
 A p_i^2(1-p_i)^2 -\frac{B}{2}p_i(1-p_i)
 + S(T_* - T_i)p_i + (1-p_i)P_i
\right]
+\frac{K}{2}\sum_{\langle i,j\rangle}(p_i-p_j)^2 .
$$

| Quantity | Default | Meaning |
|---|---:|---|
| $A$ | 0.0003 | Quartic coefficient. With mixing and tilt zero, barrier height $A/16$ |
| $B/A$ | 0 | Preference for intermediate states. Also test 0.75, 1 and 1.25 |
| $S$ | 0.0025 | Increase of structural entropy when a unit cell fully disorders |
| $T_*$ | 1.08 | Temperature at which the two phases balance in the unloaded uniform system. Bath $T_0=1$ |
| $K$ | 0.00015 | Cost of differing from the neighboring phase |
| $M$ | 400 | Phase mobility under force |

These are experimental assumptions. In particular we set $A$ on the same scale as the earlier bond cohesion coefficient. The values have no calibration against real matter. We allowed two minima when choosing the material. Hysteresis alone would therefore establish no independent physical law.

Local evolution has Allen–Cahn form with $\dot p_i=-M\,\partial F/\partial p_i$ constrained to admissible directions. As temperature or load rises, more bonds may disengage from load. Conversely the phase changes every diagonal spring coefficient affecting in-plane force, optical stiffness and orientation exchange to $(1-p)m_\pm$. The triangular elastic sheet and mass remain. Even $p=1$ opens no hole in space.

- Set [`with_phase_transition`](../../research/aether-optics/src/elastic/phase.rs) once at time 0 after `with_bond_exchange`. Omitting it retains earlier behavior.
- [`phase_cells()`](../../research/aether-optics/src/elastic/phase.rs) returns $p$ and original orientations $m_\pm$. [`bond_cells()`](../../research/aether-optics/src/elastic/bonds.rs) returns effective bond fractions and optical stiffness tensor. `--locked` freezes orientation exchange. `--no-phase` removes the phase variable.
- Both [weak probes](../../research/aether-optics/src/elastic/drag.rs) and [frozen samples](../../research/aether-optics/src/elastic/frozen.rs) see the same effective stiffness. Phase evolution knows only vertex heat, mechanical state and neighboring phases. It receives no message destination or node liveness.

### What happens when heat runs out?

[The existing heat balance](../../research/aether-optics/src/elastic.rs) uses reference temperature 1. `phase_storage` comprises the phase and interface terms of $F$ at reference temperature, already inside `strain`. Count in-plane spring work in `strain` and transverse work in `optical` once each. `phase_entropy` equals $S\sum_i p_i$. Adding it to both internal energy and entropy cancels in available work $U-T_0\mathcal S$. The stability condition of the cold uniform state $S(T_*-1)\ge B/2$ ensures nonnegative reference free energy of the phase.

For a change $d$ in one cell, hold position and orientation fixed and include differences along all adjoining edges. Writing $g(p)=A p^2(1-p)^2-Bp(1-p)/2$, the total sensible heat passed to the 4 vertices is

$$
q=-\Delta\left[g(p)+S T_*p+(1-p)P+
\frac K2\sum_{j\sim i}(p-p_j)^2\right] .
$$

Each vertex gets $q/4$. With this distribution the initial thermal driving temperature is the harmonic mean of the 4 vertex temperatures. The total entropy change due to cell motion is

$$
\Delta\mathcal S=\sum_{v=1}^{4} C_v
\log\left(1+\frac{q}{4 C_v T_v}\right)+S d .
$$

Update $p$ using a midpoint predictor. If a proposed change violates positivity of absolute temperatures or $\Delta\mathcal S\ge0$, halve the increment and retry. After 64 failed attempts return an error and discard the entire step. At extremely small heat capacities this limit also affects speed. Process 4 colors so no cells in one color share neighbors directly or share vertices. Reverse order after the mechanical update.

Let $\Delta\mathcal S_q$ be the thermal entropy difference and use $\bar T=q/\Delta\mathcal S_q$, taking the harmonic mean at zero change. Accumulate $\bar T\Delta\mathcal S$ in `generated.phase` and signed heat uptake $\bar T S d$ in `generated.latent`. Subtracting the latter from the former recovers sensible heat $q$. `Heat::total()` sums only irreversible dissipation. [Four-vertex adiabatic and cooling tests](../../research/aether-optics/tests/phase.rs) verified heat uptake during disordering and return upon recovery. When phase is enabled we include thermal available work in the upper bound on transverse velocity amplitude to avoid reclaiming communication slots too early.

<a id="cell"></a>
## 2. Can one cell have two critical temperatures?

Equal free energies of phases at equilibrium and disappearance of a metastable minimum are distinct conditions. Following [the distinction between coexistence and spinodals](https://courses.physics.ucsd.edu/2018/Spring/physics210a/LECTURES/CH07.pdf#page=15) we call the second a **metastability limit**. Finite-rate tests also include response lag. See [sweep rates and dynamic hysteresis](https://arxiv.org/abs/2308.09787). We restrict the comparison to deterministic grids.

For a uniform system at constant $P$ and $T$, write $x=p-1/2$ and $h=P+S(T-T_*)$ to obtain

$$
F'=4Ax^3+(B-A)x-h,\qquad F''=12Ax^2+B-A .
$$

For $B<A$ coexistence occurs at $h=0$. The metastability limits solving $F'=F''=0$ simultaneously are

$$
h_\pm=\pm\frac{(A-B)^{3/2}}{3\sqrt{3A}},
\qquad T_\pm=T_*+\frac{h_\pm-P}{S}.
$$

Under defaults with no load, $T_+=1.103094$ and $T_-=1.056906$. They merge at $B=A$. At $B>A$ there is one minimum. This expression serves only to compare with measurements and never enters the update.

### Cycle temperature on four vertices

Without light, [`phase_cell`](../../research/aether-optics/examples/phase_cell.rs) heats from 1.020 to 1.140 in increments of 0.002 and then cools the same cell. Record the first stage ending beyond $p=1/2$. The measurement interval extends back to the preceding stage. We cannot locate the exact crossing temperature within a step.

| $B/A$ | Duration per stage | Heating, previous → first crossing | Cooling, previous → first crossing | $p$ at 1.080 heating / cooling |
|---:|---:|---|---|---|
| 0 | 1.6 | 1.130 → 1.132 | 1.030 → 1.028 | 0 / 1 |
| 0 | 8 | 1.112 → 1.114 | 1.048 → 1.046 | 0 / 1 |
| 0 | 32 | 1.106 → 1.108 | 1.054 → 1.052 | 0 / 1 |
| 0 | 128, 512 | 1.102 → 1.104 | 1.058 → 1.056 | 0 / 1 |
| 0.75 | 512 | 1.082 → 1.084 | 1.078 → 1.076 | 0.25 / 0.75 |
| 1 | 128 | 1.080 → 1.082 | 1.080 → 1.078 | 0.4213 / 0.5787 |
| 1.25 | 128 | 1.080 → 1.082 | 1.080 → 1.078 | 0.4987 / 0.5013 |

[All temperature cycles](../records/phase_spinodals.csv). At 128 per stage halving the time step from 0.08 to 0.04 preserved default crossing intervals. For $B/A=1.25$ the difference at 1.08 was about 0.188 at dwell 8 and 0.00263 at 128. **Different crossing stages on heating and cooling alone cannot establish two phases.**

### Slowing of recovery at the critical point

Hold a cold cell at $T_*$. At $B=A$ the linear restoring force vanishes and the ideal isothermal equation becomes $\dot x=-4MAx^3$. For $p(0)=0$ the solution is $|x|=(4+8MAt)^{-1/2}$. Even quadrupling time reduces the offset only by about half.

| Time | $B/A=0.75$ | $B/A=1$ | $B/A=1.25$ |
|---:|---:|---:|---:|
| 81.92 | 0.250691 | 0.110007 | 0.019212 |
| 327.68 | 0.250000 | 0.056030 | 0.000012 |
| 1310.72 | 0.250000 | 0.028148 | < 0.000001 |
| 5242.88 | 0.250000 | 0.014091 | < 0.000001 |

Values are $|p-1/2|$. See [relaxation curves and half-step controls](../records/phase_relaxation.csv). The left column returns to the lower minimum, the middle shows mean-field critical relaxation under this law and the right quickly approaches the center. We infer no universal critical exponent from finite grids.

**Heating protocol.** Fix the bath at 1 and choose a surface heat transfer rate that halves the temperature rise each half step. Supply positive heat to each vertex to hit the setpoint immediately after first-half cooling. We neither prescribe the phase nor extract heat directly. Latent heat shifts temperature slightly during the reaction. At time 80 the discrepancy from the critical solution was about $6.52\times10^{-6}$ at step 0.08 and $3.3\times10^{-6}$ with half steps. Total heating and cooling depend on the step, precluding power comparisons between samples. In a separate adiabatic cell with large heat capacity and a single heat input, samples at ±0.001 about the upper theoretical limit stayed on different sides.

<a id="front"></a>
## 3. Can a phase spread after removing the heat source?

Use 17×13 vertices and 16×12 cells. Set the surroundings to 1.09 at the start of each phase reaction and heat the center more strongly until time 24. Then use 1.09 at the center too. No emission or reception. Setting ordinary thermal conductivity to zero lets us measure interface action without **heat conducted from the center after local heating ends**. At 1.09 the disordered phase has lower free energy but the ordered minimum persists.

| Centrally heated vertices and setting | Time 24 | 64 | 256 | 512 | First observation of complete crossing |
|---|---:|---:|---:|---:|---:|
| No local heating | 0 | 0 | 0 | 0 | Never reached |
| 3×3, 1.14 | 4 | 0 | 0 | 0 | Never reached |
| 5×5, 1.14 | 24 | 32 | 124 | 192 | 332 |
| 5×5, 1.14, zero interface cost | 16 | 16 | 16 | 16 | Never reached |
| 5×5, 1.14, surroundings and final setting 1.08 | 16 | 4 | 0 | 0 | Never reached |
| 3×3, about 1.22889 | 16 | 16 | 72 | 192 | 400 |
| No local heating, whole sheet 1.11 | 0 | 192 | 192 | 192 | 44 |

Values count cells with $p\ge1/2$. [Nucleus growth and disappearance](../records/phase_nuclei.csv). Time resolution is 4. Halving the step in the standard 5×5 sample gave the same first observation of full crossing at 332.

Varying heated area also changes input heat. We matched the product of central excess temperature and vertex count. After subtracting the case without local heating, total heat through time 24 was 563.1573 at 5×5 and 1.14, and 563.1509 at 3×3 and about 1.22889. Both spread to completion, 68 time units apart. A more intense 3×3 source can also grow a nucleus. **Heater width alone cannot determine critical nucleus size.** We established that small regions can shrink or grow under the same later external conditions, with interface coupling and thermal history affecting growth.

<a id="path"></a>
## 4. Distinguish material connectivity from paths for light

[`phase_lab`](../../prototype/aether-core/examples/phase_lab.rs) advances the same sample continuously through rising and falling inputs. Optical tests run on copies alone. Three quantities describe a possible path.

| Quantity | Measurement | What it tells us |
|---|---|---|
| Ordered connectivity `ordered_a` | Within cells $6\le x<19,\ 2\le y<6$ take all paths crossing left to right via shared edges. Maximize the minimum $1-p$ on the path | Whether order spans the entire strip somewhere |
| Net transmitted work `net19` | Integrate signed horizontal work toward $x=19$ across the frozen sample’s full width, including diagonal springs, divided by incident work. `net19_a` gives the part in strip A | Section balance including backflow |
| Absorbed work `band_a` | Fraction of incident work absorbed in the receiver layer within 2 above and below center $y=4$ of A. Half weight at both ends | Light reaching the strip during the window |

Strip B centers on $y=10$. `span_a` tests connectivity using $p$ and `free_a` uses $1-(1-p)(m_++m_-)$. Losing an ordered crossing does not imply a disordered crossing. [Connectivity search](../../prototype/aether-core/examples/thermal/records.rs) occurs after evolution. Light knows nothing of this path.

Launch probes only at the entrance $0\le x<6$ with work 0.00017. Observe 3 independent probes for 32 time units each, broad and focused on A or B. `live` passes weak light alone through a copy whose temperature, motion and phase keep evolving without further communication. `frozen` retains deformation, mass and effective bond fractions in a stationary sample with zero background velocity and material coefficients at reference temperature. `restore` additionally sets $p=0$ only in $6\le x<19$, keeping the original orientations, entrance and exit. In section columns for `live`, `-1` marks an unmeasured value.

### Uniform heating

On 25×15 vertices disable thermal changes of expansion, modulus and viscosity. Use the preceding heating procedure to cycle the setpoint before reaction from 1.02 to 1.14 in increments of 0.02, spending 24 time units per stage. Mean vertex temperature `mean_t` after cooling differs from the setpoint `target`. For instance without reaction heat a setting of 1.08 falls to 1.04 after second-half cooling.

| Approach to setting 1.08 | Mean $p$ | Full transmitted work | Transmitted work in A | Absorbed work in A |
|---|---:|---:|---:|---:|
| Heating | 0 | 14.544% | 5.942% | 5.208% |
| Cooling | 1 | 10.894% | 4.343% | 3.747% |

From [the full cycle of frozen samples](../records/phase_pairs.csv), `warm`, `frozen`, input `a`. At the same temperature, even with bonds ranging from maximum to zero, light crossed the triangular background. The reduction can include reflection, loss on the way and differences in arrival time. It is a finite-window reading.

### Increasing and decreasing the traffic by equal steps

Add the phase law to [the earlier deformation, cooling, annealing and orientation settings](../../prototype/aether-core/examples/thermal/anneal.rs). Enable temperature-dependent expansion, modulus and viscosity. Send $k$ evenly spaced flashes from side A of the entrance over 24 time units. Use $k=0,1,\ldots,6,5,\ldots,0$ for 36 flashes in total. At 0.24 work per flash the mean input power is $0.01k$. Add pulses to a single transverse mode and match net input work including interference with residual light. We count physical pulses here. The next section counts decoded `Wave` messages.

| Per 24 units | Ordered connectivity rising | Ordered connectivity falling | A absorption rising | A absorption falling |
|---:|---:|---:|---:|---:|
| 0 | 1.000 | 0.736 | 5.208% | 5.345% |
| 1 | 1.000 | 0.110 | 5.155% | 4.759% |
| 2 | 0.709 | 0 | 5.906% | 4.329% |
| 3 | 0.049 | 0 | 4.975% | 4.113% |
| 4 | 0 | 0 | 4.417% | 4.016% |
| 5 | 0 | 0 | 4.320% | 4.036% |
| 6 | 0 | Same turning point | 4.243% | Same |

[`light` with `live` and input `a`](../records/phase_pairs.csv). Light initially increased at 2 flashes on the rising branch. There was no simple decline in light as ordered connectivity fell from 1. Mean $p$ was 0.319 at the 6-flash stage and peaked at 0.384 at 3 flashes on the way down. It remained 0.122 after the first 24 without emission and reached 0 after another 24. Orientation, heat, deformation and vibration relax on different schedules. See [the idle record](../records/phase_history.csv).

### At which pulse counts does the connection break and return?

Counting bands retaining at least half order, stage ends show a break from 2 to 3 flashes on the way up and recovery from 1 to 0 on the way down. Sampling every 0.8 reveals a more complex history.

| Stage duration | First break | Brief return | Next break | Final return |
|---:|---|---|---|---|
| 24 | Time 65.6, 2 flashes | 66.4, 2 flashes | 76.8, 3 flashes | 308.0, 0 flashes |
| 24, half step | 65.6, 2 flashes | 66.4, 2 flashes | 76.8, 3 flashes | 308.0, 0 flashes |
| 48 | 113.6, 2 flashes | 115.2, 2 flashes | 124.0, 2 flashes | 580.8, 0 flashes |

[Connectivity time series](../records/phase_trace.csv). Counts are per 24 time units throughout. The 48 case repeats the pattern twice per stage. Times are first observations differing from the preceding sample and can miss breaks and recoveries between samples. In the standard series disordered connectivity peaked at 0.02855. No separate strip sustained $p\ge0.5$ throughout.

Relaxing the threshold to 25% order gave a final break at 82.4 and recovery at 300.0. Requiring 75% order gave a last break at 74.4 with no recovery by 312. The observer selects this threshold after the run. It never enters the light or phase equations.

### Did the interior phase increase transmission?

Compare the same 2-flash stage. Report fractions of input focused on A absorbed in strip A.

| Change | Rising | Falling |
|---|---:|---:|
| Standard moving medium | 5.906% | 4.329% |
| Half time step | 5.913% | 4.334% |
| Exchange top and bottom, emit toward B and measure B | 5.695% | 4.188% |
| Remove phase, retain the earlier bond exchange | 5.481% | 4.805% |
| $B/A=1.25$, one minimum | 5.578% | 4.610% |
| Stationary sample | 5.724% | 4.311% |
| Set $p=0$ only inside the stationary sample | 5.736% | 5.307% |

In the descending stationary sample restoring the interior phase also increased full-width transmission from 13.325% to 17.356%. **Interior disorder in this history impeded later light.** The increase on ascent largely persisted after restoring the interior. Motion, incidence and detector state also change, so phase alone cannot explain the brightening.

Even defining “path formation” as absorption in A exceeding a cold sample, the rising branch fell below at 1 flash, rose above at 2 and fell below again at 3. Opening and closing are nonmonotonic in input. **We identified no single critical traffic rate shared by cell metastability, strip connectivity and optical changes.**

<a id="stop"></a>
## 5. How can the medium know a node has stopped?

[`phase_link`](../../prototype/aether-core/examples/phase_link.rs) modulates real `Wave` frames and decodes them with [`Station::try_recv`](../../prototype/aether-core/src/spatial.rs). Services observe a shared medium in one process using the experimental clock. Stopping a service ends all future readout and emission including the next scheduled pulse. We add no hole, absorber or failure message.

- At times 0, 32, 64, 96 and 128 emit one request of work 0.00017 across the full entrance. No addressing, retries or prompts to another node.
- At the start emit once at A or B with work 0.24 to seed local activity. From the second interval onward, only a site that read the previous request emits the same work there at the start of the next interval. Duplicates light both sites and losses light neither. Future emitter locations cannot be reserved.
- Receivers sit at laboratory $(19,4)$ and $(19,10)$. Attach sources to material points around those same initial coordinates. Start reception 6 after each request and observe every step through 32. Each request uses a fresh band. Previous light keeps moving the medium. Use at most 14 modes. No recovery of requests after their windows.
- Each receiver uses only its own local band level $L$ to integrate $D=\int L^2\,dt$ by the trapezoidal rule since joining. $L$ equals transverse velocity amplitude divided by 0.005. Instantaneous level must exceed 0.01 and $D$ must **strictly exceed** the shared threshold. We verify decoded ID, channel, content, hop count, time and duplicates.
- Stop one side at time 64 after request 2. Earlier light, heat, phase, orientation and motion remain. The other receiver receives no stop signal. Reporting material properties at a stopped site counts as no reception there.

Minimum handover requires that only the stopped service read the first 2 requests and that the other read a request for the first time afterwards. Separately check the immediate next request, all remaining requests and whether a no-stop control avoided switching. We verified request decoding only. Sources supply response work. Delivery of results to the requester and application completion are outside the test.

### Preset conditions and later discoveries

At 0.076 from [the earlier local response experiment](ANNEALING.md#local) no-stop runs gave `AAAAA` starting at A and `BBBBB` starting at B. After a stop the last 3 were lost in both directions. At 0.071 both early requests were already duplicates.

Using the failed exposures at 0.076, find a range of thresholds switching readers immediately on stop. Write $I$ for the stopping side, $J$ for the survivor and $D_{i,r}$ for the largest integral while that band’s instantaneous level was above its floor. To retain the history up to stopping require

$$
L_0=\max(D_{J,1},D_{J,2})\le D_{\rm gate}
< U_0=\min(D_{I,1},D_{I,2}).
$$

Switching at request 3 requires $[L_0,\min(U_0,D_{J,3}))$. Emission depends only on success in the previous interval, independently of the step of reading. Thus a medium history applies only within thresholds preserving the same decoding sequence. For a sequence missing all requests from 3 on, find the upper bound for a **first reception** by request 5 by replacing $D_{J,3}$ with $\max_{r=3,4,5} D_{J,r}$. Once a request is read the next emission changes and the rest must be rerun. This assumes a single band decodes correctly as in this test. [The reducer](../../prototype/aether-core/examples/phase_summary.rs) checks consistency between actual outcomes and integrals.

| Vertices and time step | Direction | Lower limit $L_0$ | Upper limit for immediate switch | Upper limit for first read by request 5 |
|---|---|---:|---:|---:|
| 25×15, 0.08 | A→B | 0.07349635 | 0.07394108 | 0.07410847 |
| Same | B→A | 0.07148738 | 0.07191436 | 0.07206656 |
| 25×15, 0.04 | A→B | 0.07349628 | 0.07395038 | 0.07411318 |
| Same | B→A | 0.07149141 | 0.07191910 | 0.07207128 |
| 49×29, 0.04 | A→B | 0.07193317 | 0.07245173 | 0.07261949 |
| Same | B→A | 0.07136620 | 0.07190790 | 0.07201494 |

Bounds include the lower endpoint and exclude the upper. Values are rounded. See `first_lo`, `next_hi` and `horizon_hi` in [the original `stop`, `step` and `mesh` sequences](../records/phase_sequences.csv).

- Directional intervals are disjoint on the standard grid. We chose one value inside each after inspection and reran every interval. At 0.0737 A→B switched 23.12 after the stop. At 0.0717 B→A switched after 22.80. Both read the next 2 requests. No-stop controls gave `AAAAA` and `BBBBB` respectively. A common sensitivity led to gaps or duplicates on one side as in the opening table.
- Even on the fine grid one immediate upper limit of 0.07190790 fell below the opposite lower limit of 0.07193317. By request 5 the ranges overlap by about 0.00008176. We chose 0.07197 within it after inspection and reran both directions. A→B switched after 18.88 and B→A after 52.28. The latter lost one request. In both controls the original site read all 5 without a stop.
- Spatial refinement moved intervals more than halving only the time step. The reference grid gives triangles an orientation and breaks vertical equivalence from the start. On the fine grid the immediate bounds differ by only about 0.0000253. These 2 resolutions cannot settle the continuum result.

### What changes if we delay the stop?

On the standard grid fix each directional sensitivity found by stopping after 2 and also stop after 1, 3 and 4 requests. Emissions remain 32 apart. Time runs from stopping to the survivor’s first decode. Margin is the first subsequent integral minus the fixed threshold. At 0 or below there is no read.

| Requests before stop | A→B, 0.0737 | Margin | B→A, 0.0717 | Margin |
|---:|---:|---:|---:|---:|
| 1 | 22.56 | 0.000422 | 21.76 | 0.000383 |
| 2 | 23.12 | 0.000241 | 22.80 | 0.000214 |
| 3 | 24.48 | 0.000128 | 24.00 | 0.000101 |
| 4 | 24.88 | 0.000052 | 24.48 | 0.000033 |

See both directions for `after_1`, `window`, `after_3` and `after_4` in [the stop-time records](../records/phase_sequences.csv). All 4 conditions switched at the next request but longer operation delayed decoding and reduced margins. Duration and previous emission count vary together. Continued monotone deterioration is uncertain. Stopping after 4 leaves only one request to observe.

<a id="controls"></a>
### Did phase transition cause handover?

On the same 25×15 vertices fix thresholds at 0.0737 starting at A and 0.0717 starting at B. Vary only material properties to test how these exploratory choices transfer.

| Condition | Stop A | Stop B | Observation |
|---|---|---|---|
| Standard | `AABBB` | `BBAAA` | Switch at direction-specific sensitivities |
| Remove phase | `**BBB` | `**AAA` | Both read before stop |
| $B/A=1.25$ | `AABBB` | `BBAAA` | Switch with only one minimum |
| $K=0$ | `AABBB` | `BBAAA` | Switch without direct coupling of neighboring phases |
| Freeze orientation exchange | `AABBB` | `BBAAA` | Switch at fixed original orientation |

Removing phase gave an A→B lower bound of 0.074595 and upper bound through request 5 of 0.074181 from failures at 0.076. B→A gave lower 0.072575 and upper 0.072151. Both intervals are empty. In this comparison the added degree of freedom suppressed competing exposure before the stop. Yet handover also occurred without a barrier. **Neither two minima nor a spreading phase boundary is required by these observations.**

At the first local emission mean $p$ in the 2×2 cells around A briefly reached 0.99974 and returned to 0 after 32 time units. In the interval of request 3, the first read by B after A stopped, peak $p$ across every cell at every step was 0. The reverse direction gave the same outcome. Omitting startup flashes at both sites led B to read 5 requests at 0.0737 and both to read all at 0.0717.

These observations fit an explanation in which **the loss of response light made a site already reached by light readable again**. They show no evidence of fault detection carving a new waveguide.

The simplest control removed a read-only site. `--silent` keeps the first local emission but disables replies. B’s records matched in every row whether A stayed or left after 2 requests. In [a test using identical frames](../../prototype/aether-core/tests/phase.rs) phase and balances matched at every step, as did the other receiver’s decoding time and integral. This receiver has no backreaction. **The medium cannot see a stop that changes neither emission nor absorption.**

<a id="replay"></a>
## 6. Reproduction

### Material, light and reduction

All three need only the standard library and this repository’s `aether-optics`. Use the installed Rust toolchain at the workspace root. The examples below select small individual checks.

```sh
out=$(mktemp -d)
rustc --edition=2021 -Funsafe_code -Copt-level=2 -Ccodegen-units=1 \
  --crate-name aether_optics --crate-type lib research/aether-optics/src/lib.rs \
  -o "$out/libaether_optics.rlib"
for src in research/aether-optics/examples/phase_cell.rs prototype/aether-core/examples/phase_lab.rs \
           prototype/aether-core/examples/phase_summary.rs
do
  rustc --edition=2021 -Funsafe_code -Copt-level=2 -Ccodegen-units=1 \
    --extern aether_optics="$out/libaether_optics.rlib" "$src" \
    -o "$out/$(basename "$src" .rs)"
done

"$out/phase_cell" --hold 128 > "$out/cell.csv"
"$out/phase_summary" cell "$out/cell.csv"
"$out/phase_cell" --mix 1 --relax
"$out/phase_cell" --nucleus 2
"$out/phase_lab" --read compare > "$out/light.csv"
"$out/phase_summary" pairs "$out/light.csv"
```

`phase_lab --temperature` uses uniform heating. `--read state` prints stage-end properties, `--read trace` reports every 0.8 and `--read map` gives all cell distributions. `--at 2` records only the matching rising and falling stage. Unrecorded stages advance in the same order. `--cycles 2` extends each stage to 48 time units. `--cool` follows the last stage with dark intervals of 24, 48, 96 and 192.

### Real frames

Use the local Cargo cache. Measurements need no external server or real data. Omit `--stop` for a no-stop control.

```sh
cargo rustc -q --locked --offline -j 1 --manifest-path prototype/Cargo.toml -p aether-core --example phase_link \
  --config profile.dev.package.aether-optics.opt-level=3 -- -Copt-level=3 -Ccodegen-units=1
prototype/target/debug/examples/phase_link --start a --stop a > "$out/stop_a.csv"
prototype/target/debug/examples/phase_link --start a --stop a --dose 0.0737 > "$out/window_a.csv"
prototype/target/debug/examples/phase_link --start b --stop b --dose 0.0737 > "$out/cross_b.csv"
"$out/phase_summary" link "$out/stop_a.csv" "$out/window_a.csv" "$out/cross_b.csv"
```

`--after 1` through `--after 4` vary stopping time. Default is 2. `--refine` halves only the time step. `--grid` doubles cell count along each axis at fixed extent. For $s$ cells per unit length use internal step $s\Delta t$, multiply incident work by $s^2$, surface heat transfer and mobility by $1/s$ and $K$ in the discrete Laplacian by $s^2$. Give receivers $s D_{\rm gate}$ and convert records back to original units.

### Reading the records

[Index of all 80 trials](../records/phase_cases.csv) gives names, binaries and arguments, output rows excluding headers and SHA-256 of CSVs before reduction. Hashes check the original records. A different compiler or floating-point tail can change them.

| File | How to read it |
|---|---|
| [Temperature cycle](../records/phase_spinodals.csv) | Brackets on first crossing, both readings at 1.08 and maximum absolute energy residual |
| [Critical relaxation](../records/phase_relaxation.csv) | `entry_t` and `exit_t` flank the reaction excluding cooling half steps. `phase_free` is phase free energy at reference temperature |
| [Local heating](../records/phase_nuclei.csv) | 28 instants selected from each 128 samples. `radius` of 1 means 3×3, 2 means 5×5 and 0 no local heating |
| [Stage ends](../records/phase_history.csv) and [time series](../records/phase_trace.csv) | `mean_t` is heat-capacity-weighted absolute temperature and `mean_p` the cell mean. Zero `target` disables temperature control |
| [Probe comparison](../records/phase_pairs.csv) | A- and B-focused inputs read in the corresponding strip. `change_vs_up` is the difference from the same setting on ascent. `exposure` integrates the probe over the observation window |
| [Requests](../records/phase_links.csv) | `usable` is the maximum integral at decodable instantaneous level, −1 while stopped. `decoded` is time since emission or −1 on failure. `p_peak` is peak local mean phase and `p_max_sheet` the maximum across all cells |
| [Decoding sequences and sensitivity ranges](../records/phase_sequences.csv) | `reads` gives actual decodes and `pulses` local emissions including startup. A sequence holds from `keep_lo` inclusive to `keep_hi` exclusive. An absent upper limit is −1. `first_delay` runs from stop to first decode by the other side if only one side previously read. Unobserved or inapplicable values are −1 |

### Consistency and limits

- `energy_error` subtracts input work and external heating from `Balance::accounted_energy()`. In the traffic cycle `track` had maximum absolute residual below $1.86\times10^{-4}$ and the half-step `fine_track` below $4.65\times10^{-5}$. Stopping A gave less than $7.80\times10^{-6}$ in `stop_a` and less than $1.89\times10^{-6}$ in `step_a`. These energy errors do not bound decoding threshold errors.
- Using all 4,368 cell outputs of `--read map` we independently recomputed mean phase, interface work, structural entropy and three types of connectivity on both sides at each stage. All 78 connectivity measures over 13 stages agreed. Original samples at the same instants also matched between runs with probe copies and state-only runs.
- [Mechanics, light and phase tests](../../research/aether-optics/tests/phase.rs) cover positive temperatures at limited heat capacity, heat and latent balance, neighboring edge counts, actual light, weak light and rollback. [Communication tests](../../prototype/aether-core/tests/phase.rs) cover passive node departure and the absence of messages from phase changes without emission.
- At this stage 309 checks passed across `aether-optics` ordinary tests, examples and documentation and `aether-core` library, relevant integrations, examples and documentation. The existing high-resolution double-slit `screen_refinement` test was excluded from ordinary execution and left unrun. Runs were split offline on Rust 1.92.0-nightly with one job and locked dependencies.

It remains open whether reducing orientation and spacing effects leaves the interval for avoiding both immediate losses and duplicates empty. A useful next challenge would rotate the grid subdivision at fixed forcing and receivers. These 5-request runs establish no indefinite availability, transfer of work in progress, retries or state replication.
