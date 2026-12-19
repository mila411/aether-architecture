# Nodes born and moving in the ether

**Emit once and remove the source. Let time advance to 48 with nobody reading the message. Does the light remaining in the ether depend on when the receiver came into existence?**

From [the single-flash record](../records/mobile_births.csv) compare two histories with identical emission and readout start but different receiver birth times. Values come from `delays` at time 48. All energies and heat use units of $10^{-6}$.

| Receiver history | Optical energy in the whole field at time 48 | Heat absorbed so far | Heat absorbed from time 48 to 80 |
|---|---:|---:|---:|
| First placed at time 48 | 6.563 | 0 | 1.953 |
| Present before emission | 4.235 | 7.923 | 1.139 |

With the body present from the beginning, about 35.5% less light remained in the field at time 48. The body had already absorbed light, moved and transferred heat to the sheet before readout. The difference in light alone cannot determine absorbed heat. The last column gives all heat absorbed afterwards. Only part [could support decoding](#birth).

In [an illumination experiment without messages](#motion), work applied from one side moved the body. Symmetric illumination from both sides left it nearly stationary while absorbing about twice the heat of one-sided illumination. [The separation of two bodies](#placement) retained strong grid dependence.

Time, length and work are dimensionless. [Aim](../../ARCHITECTURE.md#research) · [Dynamics](#law) · [Birth and afterglow](#birth) · [Controls without messages](#control) · [Light and recoil](#motion) · [Two bodies](#placement) · [Limits](#limits) · [Reproduction](#replay) · [Communication](#application)

<a id="law"></a>
## 1. What does it mean for matter to pass through the ether?

[Kelvin’s 1901 published lecture](https://doi.org/10.1080/14786440109462664) raises a difficulty with an elastic solid supporting transverse waves. How could a body move through it? Taking [the historical text](https://ether-wind.narod.ru/Kelvin_1901/Kelvin_1901.pdf#page=2) as a starting point we ask what a receiver measures when it appears inside already vibrating matter and moves at a different speed.

In [the earlier model](EMBEDDED_NODES.md#matter) an `EmbeddedBody` sticks to the sheet and adds mass at its vertices. The new [`MobileBody`](../../research/aether-optics/src/elastic/mobile.rs) has its own in-plane mass $M$, position $X$ and velocity $V$. It slides without breaking the elastic mesh and exchanges transverse vibration, in-plane motion and heat over a finite region. Both can coexist. Mobile bodies have no assumed rotation, excluded volume, gravity or direct collisions with each other.

[Drezet et al.](https://arxiv.org/abs/2002.08147) study a bead sliding freely on a vibrating string. [Stone’s discussion](https://arxiv.org/abs/cond-mat/0012316) relates wave pseudomomentum in a medium to forces on bodies. We choose the following contact law for this model ourselves. We attribute it to no historical ether theory and never assign electromagnetic momentum $E/c$ to a node.

### Birth and departure

- Call `spawn_mobile` between steps even on a moving sheet. Without changing time or field, place a body at temperature 1 with zero accumulated heat and exposure. At least one sheet vertex must lie inside its radius. The experimenter supplies time, position, initial velocity and properties.
- The body brings momentum $MV$, angular momentum $X\times MV$ and work $M|V|^2/2$. `remove_mobile` takes away current motion and sensible heat. Heat already transferred to the medium and light still in flight remain. Entry and exit are open-system operations.
- A sheet never reuses a `MobileId`. A `mobile_station` follows the current position of a body. After departure, placing another body at the same coordinates never reactivates the old receiver. When branching an experiment create a receiver on the branch.
- `Balance` includes mobile bodies in mass, in-plane momentum, angular momentum and energy. `body_mass` and `body_thermal` are included subtotals. Add exported energy to `accounted_energy()` and subtract imported energy, external work and initial energy to obtain the balance error.

### What the detector hears and what it pushes

For one transverse mode let sheet vertex $i$ have position $x_i$, in-plane velocity $v_i$, mass $m_i$, transverse displacement $q_i$ and material time derivative $r_i$. Average displacements of vertices inside the receiver aperture of radius $R$. Write $(z)_+=\max(z,0)$.

$$
a_i=(X-x_i)/R,\quad K_i=(1-|a_i|^2)_+^3,\quad
w_i=\frac{K_i}{\sum_j K_j},\quad \bar q=\sum_i w_i q_i .
$$

The node signal is the time derivative of this moving average. With a displacement gradient, relative passage of aperture and sheet alone produces a signal.

$$
D_i=\frac{(q_i-\bar q)\nabla_X K_i}{\sum_j K_j},\quad
g=\sum_i D_i,\qquad
s=\frac{d\bar q}{dt}=\sum_i \big[w_i r_i+D_i\cdot(V-v_i)\big].
$$

A common velocity shift leaves $s$ unchanged. For uniform $q_i$ we have $D_i=0$ and no direct thrust even when absorbing strong temporal vibration. Losing contact with all vertices removes the signal and the body flies freely. We supply no wall repulsion.

Hold positions and displacements fixed for a substep of length $h$ and solve friction $-\zeta s$ proportional to signal. For generalized friction impulse $j$,

$$
A=\frac{|g|^2}{M}+\sum_i\frac{w_i^2+|D_i|^2}{m_i},\quad
f=1-\exp(-\zeta A h),\quad j=-\frac{s f}{A}.
$$

| Recipient | Impulse received |
|---|---|
| In-plane body motion | $j g$ |
| In-plane sheet motion | $-jD_i$ per vertex |
| Transverse sheet motion | $j w_i$ per vertex |

In-plane impulses cancel in pairs and act along lines joining each pair, conserving angular momentum too. Over this substep the signal falls to $(1-f)s$. Lost kinetic energy $Q=-j s(1-f/2)\ge 0$ becomes body heat. Both `absorbed` and per-mode `last_absorbed` measure this $Q$. The difference from kinetic energy lost directly by transverse vibration, `light_loss`, is work on in-plane motion of both parties. A moving detector can absorb more heat than the light loses.

### Friction, heat and emission

For in-plane slip project relative body and vertex velocity onto $a_i$ to get $s_i=a_i\cdot(V-v_i)$. In the expression above use $A=|a_i|^2(1/M+1/m_i)$ and friction coefficient $10\eta w_i$. Apply $\pm j a_i$ to body and vertex. The factor 10 follows from $\langle a_x^2\rangle=1/10$ in a uniform continuous disk weighted by this kernel. `drag_heat` measures slip heating. The body of heat capacity $C$ and sheet use [the previous two-body heat transfer](EMBEDDED_NODES.md#matter) with coefficient $G w_i$. Body sensible heat equals `absorbed + drag_heat - released`.

`flash_mobile` emits using external transverse impulse $J$ and a vector $b$ giving the timing offset across the aperture. First hold positions fixed and displace by $\Delta q_i=[b\cdot(X-x_i)] Jw_i/m_i$. Recompute $D_i$ and $g$ and apply $j=J$ in the table above. In a dark field $b=0$ gives zero recoil at emission. Reversing $b$ reverses recoil in the dark. Emission work `emitted_work` is the change in total energy and is supplied externally without depleting body heat. No direction to a receiver or next destination enters.

Place contact half steps on either side of sheet elasticity and free flight. In the latter half reverse the order of bodies, contact points and modes. Multiple contacts incur splitting error. Failed steps and flashes leave no partial updates to impulses, temperatures or wave registration. [Motion tests](../../research/aether-optics/tests/mobile.rs) cover independent differentiation of the moving average, translation, symmetry, entry and exit balances, coexistence with attached bodies, weak probe light and rollback on failure.

<a id="birth"></a>
## 2. What can a body absorb and read after the source has gone?

[`mobile_link birth`](../../prototype/aether-core/examples/thermal/birth.rs) tests one transmission procedure in two histories inside `SpatialAether`. For one flash, emit a `Wave` at $(3,7)$ at time 0 and **remove the sender without advancing time**. The impulse is 0.04 and tilt $(0.8,0)$. Work is about $2.000\times10^{-4}$. Light remaining after removing sender motion is about $1.9997\times10^{-4}$. The removed body has no opportunity to retransmit.

| History | Before emission | Join time $t_b$ |
|---|---|---|
| `new` | No receiving body | Place a new mobile body at $(12,7)$ and begin receiving |
| `resident` | Place a body at the same initial position. It absorbs, moves and transfers heat even without readout | Begin receiving at its current position. Exclude earlier heat from the reading |

Copy each history just before each join. Absorption in a run joining at time 8 never leaks into a run first joining at 16. Both histories start at zero integrated reading. Thereafter, accumulate per-band absorbed heat for consecutive steps observed. No skipped interval is filled retrospectively. Repeated reads in one step count heat only once.

### Two physical conditions and a communication condition

1. Integrated heat in the band must **exceed** threshold. We fix $H=1.7\times10^{-6}$ at 1% of the common test flash work $W_0=0.00017$. Emission work varies with medium and grid. We keep the same threshold throughout.
2. At the same time, amplitude given by the aperture signal norm divided by gain 0.005 must exceed 0.01 and the sheet must cover the aperture center. Heat alone cannot reconstruct content.
3. Age since the recovered wave’s send time must fall below its lifetime and policy checks such as hop count must pass. The usual lifetime is 300 and 1 on the experimental clock corresponds to one second. Each receiver returns each ID and hop combination once.

The [communication layer](../../prototype/aether-core/src/spatial.rs) retains a coding basis per band and spatial coefficients. `try_recv` synthesizes the code from the current velocity signal. Here each frame gets an independent band. The sender log checks time, ID, channel, body, hop count and duplicates. Test receivers are tuned to their bands. In [reception tests](../../prototype/aether-core/tests/mobile.rs) even one `past.*` receiver joining after sender removal read three distinct bands. Two receivers started at different times on the same body each reconstructed the same wave once. Their integrals differed. The body’s full state and sheet balance matched a history without readout throughout 100 steps.

### One flash and the same observation duration of 32

Selections from `delays` in [the full comparison](../records/mobile_births.csv). Amounts show the maximum accumulated heat available while the amplitude condition holds in units of $10^{-6}$. Threshold is 1.700 in this table. Wait measures time from joining to decoding. `—` represents a blank, with no reception during the observation window.

| Join time | New body amount | Wait | Decode time | Existing body amount | Wait |
|---:|---:|---:|---:|---:|---:|
| 0 | 6.582 | 10.16 | 10.16 | 6.582 | 10.16 |
| 8 | 6.069 | 3.92 | 11.92 | 6.206 | 4.00 |
| 16 | 4.128 | 10.80 | 26.80 | 3.409 | 11.52 |
| 24 | 4.336 | 8.24 | 32.24 | 3.148 | 12.64 |
| 32 | 3.464 | 6.16 | 38.16 | 2.171 | 21.12 |
| 36 | 3.023 | 10.72 | 46.72 | 1.959 | 24.88 |
| 40 | 2.264 | 15.76 | 55.76 | 1.315 | — |
| 44 | 2.458 | 12.32 | 56.32 | 1.386 | — |
| 48 | 1.937 | 23.28 | 71.28 | 1.134 | — |
| 52 | 1.470 | — | — | 0.940 | — |
| 64 | 0.810 | — | — | 0.429 | — |
| 160 | 0.032 | — | — | 0 | — |

At time 48 total remaining optical energy was $6.56\times10^{-6}$ for the new history and $4.24\times10^{-6}$ for the existing history. The existing body had already absorbed $7.92\times10^{-6}$ before readout. Differences include absorption, scattering, heat and slight motion. When a receiver began to exist becomes part of the channel’s history.

**We cannot assign a lifetime of 52.** For a new node joining at 52 the peak amplitude was 0.0667, above 0.0549 when joining at 48. Extending observation to 64 allowed enough heat for decoding 101.44 after transmission and 49.44 after birth. A birth at 56 still failed with a wait of 64. Shortening observation to 16 prevented reception even at birth time 48. Available exposure sometimes rose from time 40 to 44. A finite reflecting field gives no reason to assume a monotone cutoff at unsampled times.

| Grid and step | Decode time for birth at 40 | Birth at 48 | Birth at 52 | Existing body |
|---|---:|---:|---:|---|
| 25×15, 0.08 | 55.76 | 71.28 | — | No reception in all three |
| 25×15, 0.04 | 55.76 | 71.24 | — | Same |
| 49×29, 0.04 | 53.32 | 71.56 | — | Same |

All observations lasted 32. Reception outcomes agreed between `aged_step` and `aged_mesh`. Refining the grid changes emission work itself. Grid dependence of decoding time remains open.

### Does reading a flash mean the message was stored?

Emit three requests in separate bands at 0, 8 and 16. The sender stays present through the last emission and absorbs its own light. Remove it immediately after the flash at time 16. The table gives `train` results. Numbers are request indices in **actual decoding order** over a window of 32 after joining.

| Delay since last emission | Join time | New | Existing |
|---:|---:|---|---|
| 0 | 16 | 2 → 3 → 1 | 2 → 3 |
| 16 | 32 | 3 → 2 | 3 → 2 |
| 24 | 40 | 3 → 2 | 3 |
| 32 | 48 | 3 | 3 |
| 40 | 56 | 3 | — |
| 48 | 64 | 3 | — |
| 52 | 68 | — | — |

A new receiver joining at time 16 read request 2 at 21.12, request 3 at 26.16 and request 1 at 39.60. The sender remains present for different times after a single flash and after the first flash of three. Separate code bands share heat, motion and stress.

- In `cleared`, after one flash, `absorb()` explicitly extracts all light and code bases just before joining. At times 8, 32 and 48 both histories gave zero exposure and zero decodes. Heat and deformation alone failed to recover the original message.
- In `expiry` the single transmission expires after 20. On new entry at time 16 the largest heat integral meeting the amplitude condition was $4.128\times10^{-6}$, or $0.777\times10^{-6}$ within the lifetime. Even when enough light arrives later, birth never rewrites send time.
- `early` and `far` change only the location of a body born at rest at time 32. At $x=6,12,18$ the waits were 6.32, 6.16 and no reception. Proximity at emission alone cannot determine the result.
- `approach` and `depart` use initial velocities $-0.16,+0.16$ for birth at $x=12$ at time 32. Waits were 5.84 and 6.88. Positions after 32 were 9.446 and 14.555. A `resident` with initial velocity moves from time 0 and is elsewhere at joining.
- `matched` raises the threshold to $2.0\times10^{-6}$, about 1% of single-flash work. A new arrival at time 48 then fails even after waiting 32. In `blind` zero friction for reception leaves zero accumulated heat even with finite amplitude.
- `beam` and `beam_cavity` supply work $W_0$ in the same shape from a common external source in place of the sender. On the standard sheet births at 16, 32, 48, 52, 96 and 160 all failed. An elastic sheet without substrate dissipation allowed decoding in the same 6 conditions. Even at time 160 joining was followed by reception 3.84 later. This compares the whole medium including absorbing layers and boundaries.

<a id="control"></a>
### Separate optical lifetime from message expiry

In [the same single-flash records](../records/mobile_births.csv) compare `delays` and `expiry` changing only message lifetime from 300 to 20. Across shared join times 0, 8, 16, 24 and 32, both new and existing histories matched to all recorded digits in optical energy at entry, heat absorbed during observation, maximum amplitude and final $x$ coordinate. A body appearing at 16 absorbed $4.128\times10^{-6}$ of heat in both cases. With lifetime 300 it read the message at 26.80. With lifetime 20 it failed.

In [another control](../../prototype/aether-core/tests/mobile.rs) we first emitted light without a message. On a uniform `ElasticSheet` of 13×9 vertices, apply transverse impulse 0.12 and tilt $(0.7,0)$ to a source at $(3,4)$ and immediately remove it. Step by 0.08. Advance 16 steps without source or receiver and copy the field. Add a receiver at rest at $(7,4)$ to only one copy.

| Two histories without messages | Optical energy at step 96 | Heat absorbed by receiver | Receiver displacement along $x$ |
|---|---:|---:|---:|
| Continue unchanged | $1.58853\times10^{-3}$ | — | — |
| Place a receiver at step 16 | $1.54357\times10^{-3}$ | $4.48743\times10^{-5}$ | $+2.29025\times10^{-4}$ |

**Optical energies matched on insertion. After 80 steps the side with a receiver had about 2.83% less.** This difference belongs to this grid and material. The opening histories use a different grid, emission, material and insertion time.

Next keep the receiver conditions and carry a message on the same excitation. At 80 milliseconds per experimental step the receiver appears 1.28 seconds after emission.

| Emission method | Readout | Receptions |
|---|---|---:|
| Light alone via `flash_mobile` | No receiver process | Outside measurement |
| Message via `emit_mobile` | Lifetime 300 seconds | 1 |
| Same message | Lifetime 0.6 seconds, expired before receiver birth | 0 |

Compare the three systems containing a receiver at 81 instants from insertion through 80 steps later. Absolute differences between light alone and light carrying a valid message were below $10^{-11}$ for every energy in light, sensible heat, in-plane motion and strain, transverse displacement and its material derivative at $(7,4)$, absorbed heat and each receiver position and velocity component. Between systems differing only in lifetime, `Balance`, that point’s `LocalState` and receiver `MobileState` matched at every instant.

We emitted once without letting readout trigger another emission. [When reading causes the next emission](#placement), differences in whether or when it occurs can change the field thereafter.

<a id="motion"></a>
## 3. Which way does absorption or emission move the body?

[`mobile_lab`](../../prototype/aether-core/examples/mobile_lab.rs) has no requests, replies or decoder. Place one body at rest at $(12,7)$. The `--plain` option uses an elastic sheet with symmetric boundaries and disables substrate viscosity, absorbing layers, temperature feedback, plasticity and structural change. Reflections in the finite sheet remain, as do optical absorption, friction and heat exchange by the mobile body.

For incidence from the left give the sheet at $0\le x<6$ a transverse velocity proportional to $\sin^2(\pi x/6)\exp[-(y-7)^2/8]$. Right incidence is its reflection. Superpose both sides in the same mode and match total work to 0.12 for all three cases. For emission give the body itself $J=0.8$. The table uses time 32 from [the single-body summary](../records/mobile_motion.csv) and [time series](../records/mobile_history.csv). All three impulses are $x$ components received by the body.

| Run | $x$ displacement | Absorption impulse | Emission impulse | Slip impulse | Heat absorbed |
|---|---:|---:|---:|---:|---:|
| From left `left` | +0.27833 | +0.01940 | 0 | −0.01102 | 0.02079 |
| From right `right` | −0.27833 | −0.01940 | 0 | +0.01102 | 0.02079 |
| Both sides `both` | About 0 | About 0 | 0 | About 0 | 0.04135 |
| Left, no absorption `left_clear` | −0.00006 | 0 | 0 | −0.00003 | 0 |
| Left, no slip drag `left_free` | +0.42334 | +0.01931 | 0 | 0 | 0.02095 |
| Right-biased emission `flash` | −0.45423 | +0.01041 | −0.03333 | +0.01817 | 0.02498 |
| Left-biased emission `flash_back` | +0.45423 | −0.01041 | +0.03333 | −0.01817 | 0.02498 |
| Zero tilt `flash_even` | About 0 | About 0 | 0 | About 0 | 0.02529 |

**Taking up heat need not select a direction of thrust.** Simultaneous illumination from both sides produced nearly twice the heat of one side and central displacement below $10^{-9}$. Even with absorption disabled the moving sheet pulled the body slightly. Immediately after right-biased emission body momentum was $-0.03333284$ and sheet momentum $+0.03333284$. Subsequent self-absorption and slip drag both reduced the initial recoil.

We independently checked emission bias by integrating squared transverse velocity through time 8 at sheet points $(7,7)$ and $(17,7)$, each 5 from the center. With $b_x=+0.8$ the right gave 6.42 times the left. Reversing tilt exchanged sides. This measures local signal intensity. Total radiated energy per side remains unmeasured. Opposite tilts both used work 0.06602, against 0.04083 at zero tilt.

- On a dark sheet with initial speed 0.16 and slip drag disabled the displacement and speed at time 32 were 5.120 and 0.160. Restoring drag gave 2.553 and 0.0322. No constraint locks velocities to the sheet.
- On the standard sheet with thermal response and structural change the same work from the left gave displacement +0.12480. Right-biased emission at the same impulse gave −0.49665 with work 0.08165. Several coefficients changed, precluding attribution to phase transition alone.
- Halving the time step gave displacements +0.27835 for left incidence and −0.45419 for rightward emission. Halving spacing too gave +0.28736 and −0.46888. Signs persisted, with about 3% difference in magnitude.

<a id="placement"></a>
## 4. How does repeated emission change the gap between two bodies?

[`mobile_link layout`](../../prototype/aether-core/examples/thermal/placement.rs) places services A and B with the same computation at $(9,7),(15,7)$. Each request carries integer $n$. Each service squares only a value it can reconstruct and emits a fresh wave with original request ID, answer and emitter mark. There is no destination and no knowledge of the other position, processing state or exposure. We supply neither an optimal distance nor a rule for yielding duplicate work.

| Time | Operation |
|---|---|
| 0, 32, 64, 96, 128 | Excite 5 address-free requests in succession, each with a reception window of 32 |
| 32, 64, 96, 128, 160 | Services that read the last request emit at **their own current positions**, including processing wait |
| 32 after each emission | Reconstruct replies at the requester’s probe and check ID, request association, square and emitter |
| Usually 64 starting at 192 | Stop new input and evolve freely, preserving waves and stored heat |
| After rest | Save new coordinates then send one weak probe. Its diagnosis never feeds back into placement |

Requests apply the signed velocity distribution of [`beam`](../../prototype/aether-core/examples/thermal/plastic.rs) to sheet region $x<6$. Fix the requester probe at $(3,7)$ and use ordinary instantaneous amplitude for replies. The right-side control mirrors source and probe. Bilateral input superposes symmetric distributions on the same band at matched total work and reads replies at left. Requests and each reply use separate bands. To receive a request each node must absorb more than a fixed fraction of input work as heat and meet the instantaneous amplitude criterion.

### Requests from the left, reply direction and mass

[Summary by configuration](../records/mobile_layouts.csv). Default reception threshold is 1%. Both services receive the same fixed emission tilt. Positive favors the right. “Center” means mean $x$ coordinate of the two bodies. “Gap” is $x_B-x_A$. Values are at time 256.

| Run | Work per request | Reply impulse and tilt | Center shift | Gap | Results for 5 requests |
|---|---:|---|---:|---:|---:|
| `service` | 0.00017 | 0.04, 0 | +0.00055 | 6.00013 | 10 |
| `none` | 0.12 | No reply | +0.31896 | 5.85602 | 0 |
| `light` | 0.12 | 0.04, 0 | +0.31906 | 5.85638 | 10 |
| `even` | 0.12 | 0.8, 0 | +0.35801 | 5.99719 | 10 |
| `jet` | 0.12 | 0.8, +0.8 | −2.54580 | 6.04511 | 10 |
| `back` | 0.12 | 0.8, −0.8 | +3.29901 | 6.06903 | 10 |
| `hefty` | 0.12 | 0.8, +0.8, mass ×100,000 | −0.00021 | 6.00000 | 10 |

With weak input displacement falls short of a thousandth of a cell. A strong reply biased to the right moved bodies closer to the requester on the left. Biasing toward the requester moved them farther away. The experimenter selected emission direction in both cases. The sign reversal arose without an objective rewarding proximity. Cumulative reply work for `jet` and `back` was 0.79763 and 0.79671. Even at equal impulse magnitude, local conditions and emission positions slightly change actual work.

### Can coordinates alone change exposure to the next probe?

For each history test a probe with the same code and work $W_0$ under three conditions. `cold` places the original configuration in fresh medium. `placed` takes **only the two coordinates** after communication into fresh medium. Both start with identical bodies at rest and initial temperature. `probe` continues the original history. The first two isolate the effect of coordinates, while `probe` retains velocity, temperature, residual light and structure.

In `jet`, near service A waited 5.76 in `cold`, 3.28 in `placed` and 3.28 in `probe` before reading the probe. In `back` the waits were 5.76, 8.64 and 8.80. Changing emission direction made later requests arrive sooner or later through the resulting placement.

We then reran all histories at **an exploratory threshold of 2%** chosen near B’s readings. The number and location of replies change. Applying a cutoff retrospectively to the 1% observations would miss this history. Input work is 0.12 with reply impulse 0.8 and tilt −0.8 unless specified. In the table `*` means both services. In the runs below the readers, emitters and emitters actually heard by the requester matched when aligned by original request index.

| Run | Results for 5 requests | Rest before probe | B in `cold` | B in `placed` | B in `probe` |
|---|---|---:|---:|---:|---:|
| `select_light` weak symmetric replies | `AAAAA` | 64 | 1.830% | 1.862% | 1.873% |
| `select_heavy` mass ×100,000 | `AAAAA` | 64 | 1.830% | 1.830% | 1.869% |
| `select` standard bodies | `AA***` | 64 | 1.830% | 2.261% | 2.331% |
| `select_step` half time step | `AA***` | 64 | 1.830% | 2.262% | 2.331% |
| `select_now` no rest | `AA***` | 0 | 1.830% | 2.245% | 2.369% |
| `select_mesh` half time step and spacing | `A****` | 0 | 1.813% | 2.293% | 2.405% |

Percentages give peak integrated heat meeting the amplitude condition divided by probe work. In every row A read the probe under all three conditions. In `select` coordinates shifted from $(9,15)$ to $x_A=12.2965,\ x_B=17.1279$. **Transferring only the coordinates raised B’s available fraction from 1.830% to 2.261%.** At the 2% threshold B could then read the probe along with A. Final positions alone cannot say at which point in communication the difference arose.

In [the interval records](../records/mobile_frames.csv) B in `select` had usable fractions of 1.906%, 1.992%, 2.028%, 2.119% and 2.307% by request. Halving only the time step also crossed 2% on request 3. On the finer grid request 2 reached 2.007% and B started emitting then. Even request 5 of `select_heavy` reached just under 1.999%. Results near the boundary and the exact onset of duplicates call for caution.

### Vary only initial separation on a symmetric sheet

Use `--plain --side both --work 0.12` for simultaneous identical waveforms from both sides. They interfere within the mode. Replies are weak with no lateral bias. The table gives horizontal separation at time 256 after emissions ended. All central $x$ shifts were below $4\times10^{-8}$. The bodies also move slightly vertically. Spatial distance can be computed separately from `x,y` at each time.

| Initial separation | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---:|---:|---:|---:|---:|---:|---:|
| 25×15 | 3.441 | 3.634 | 4.061 | 7.380 | 8.094 | 8.304 | 8.695 |
| 49×29 | Unmeasured | Unmeasured | 5.403 | 7.009 | 8.227 | Unmeasured | Unmeasured |

Starting at separation 6, halving only the time step gave 4.060. Suppressing replies gave 4.061, disabling absorption gave 6.002 and additionally disabling slip drag gave 6.000. Multiplying mass by 100,000 gave 5.99993. Reducing requests to weak probes gave 5.99901. Single-source `from_left` and `from_right` both gave 4.6385 with center shifts +0.3330 and −0.3330 respectively.

**Does an established separation stabilize?** On coarse grids starting at 6 and 8, extending rest to 256 gave gaps of 3.596 and 8.905 at time 448. Reflected light and motion persist when input stops. At initial gap 7 refinement nearly eliminated expansion. At gap 6 it even reversed the change in `placed` exposure. We cannot infer a preferred gap or stable placement. Apertures of radius 2.4 can overlap at shared vertices when the gap narrows. Bodies have no mutual repulsion or occupancy constraint.

<a id="limits"></a>
## 5. Model limits

The experiment runs entirely within in-memory `SpatialAether`. It uses no ordinary delivery service, persistence, paid service or live network. Body birth times and counts, emission tilt, power supply, reception threshold and expiry are external conditions. We supply no automatic service count, material law of node creation, placement instructions or failure notification.

Code bases consume memory. We assume no unbounded access to the past. Single and triple emission tests use at most 3 modes. Placement uses at most 16 for 5 requests, up to 10 replies and one probe. `mobile_level` diagnoses optical intensity independently of expiry or reception policy. Attenuation and expiry provide no confidentiality. All inputs are synthetic.

A moving aperture signal contains a product of spatial gradient and slip velocity. Transverse sheet speed alone cannot certify future silence. While mobile bodies exist `level_bound()` therefore returns infinity and `reclaim_if_quiet()` leaves bands allocated. Use `absorb()` for explicit extraction, which also changes subsequent propagation.

Handling arbitrary sheet deformation requires scanning all vertices each time we locate a contact region. For $P$ bodies, $S$ vertices, mean contact count $K$ and mode limit $N$, a contact half step costs roughly $O(PS+PKN)$. Emission temporarily copies the sheet to allow rollback. Results for 1–2 bodies give no reliable runtime or memory bound for many services.

The [weak probe](../../research/aether-optics/src/elastic/drag.rs) follows bodies on the original sheet and damps first-order light alone. Second-order recoil and heat from the probe stay outside the original history. In the [stationary optical control](../../research/aether-optics/src/elastic/frozen.rs) body centers stay fixed in laboratory coordinates. The `placed` control above allows subsequent movement.

<a id="replay"></a>
## 6. Reproduction and reading records

[Body and sheet settings](../../prototype/aether-core/examples/thermal/mobile.rs) use size 24×14, normally 25×15 vertices, step 0.08 and two-stage integration. The standard sheet shares plasticity, annealing, thermal feedback and a right absorbing layer with [the phase transition experiment](PHASE_TRANSITION.md). Mobile parameters are $M=0.8,\ R=2.4,\ \zeta=4,\ \eta=0.04,\ C=0.4,\ G=0.08$. `--refine` halves the time step. `--grid` halves spacing and step, with $u=2$ cells per unit length. Internally multiply lengths and times by $u$, masses, heat capacities, work and transverse impulses by $u^2$ and absorption, slip and heat transfer coefficients by $u$. Speed, tilt and output values retain common comparison units.

### Recompute motion with only the Rust standard library

Run at the repository root. Measurements used `rustc 1.92.0-nightly (a454fccb0 2025-09-15)`. This example measures incidence and emission for a single body only.

```sh
out=$(mktemp -d)
rustc --edition=2021 -Funsafe_code -Dwarnings -Copt-level=2 -Ccodegen-units=1 \
  --crate-name aether_optics --crate-type lib research/aether-optics/src/lib.rs \
  -o "$out/libaether_optics.rlib"
rustc --edition=2021 -Funsafe_code -Dwarnings -Copt-level=2 -Ccodegen-units=1 \
  --extern aether_optics="$out/libaether_optics.rlib" \
  prototype/aether-core/examples/mobile_lab.rs -o "$out/mobile_lab"
rustc --edition=2021 -Funsafe_code -Dwarnings -Ccodegen-units=1 \
  prototype/aether-core/examples/mobile_summary.rs -o "$out/mobile_summary"
"$out/mobile_lab" --drive left --plain > "$out/left.csv"
"$out/mobile_lab" --drive flash --plain > "$out/flash.csv"
"$out/mobile_summary" motion "$out/left.csv" "$out/flash.csv"
```

### Compare light alone with message-bearing light

[The four-history test](#control) computes from the initial medium without saved CSVs. `--nocapture` prints optical energy, absorbed heat and displacement at step 96. Dependencies come from the local cache.

```sh
cargo test --locked --offline -j 1 --manifest-path prototype/Cargo.toml -p aether-core --test mobile \
  a_free_pulse_responds_to_matter_and_ignores_message_expiry -- --exact --nocapture --test-threads 1
```

### Try communication at a few times

Continue in the same shell with `$out` and the reducer built in the standard-library motion example above.

```sh
cargo rustc -q --locked --offline -j 1 --manifest-path prototype/Cargo.toml -p aether-core --example mobile_link \
  --config profile.dev.package.aether-optics.opt-level=3 -- -Copt-level=3 -Ccodegen-units=1
prototype/target/debug/examples/mobile_link birth --ages 32,48,52 > "$out/late.csv"
prototype/target/debug/examples/mobile_link birth --train --ages 0,24 > "$out/three.csv"
"$out/mobile_summary" birth "$out/late.csv" "$out/three.csv"
prototype/target/debug/examples/mobile_link layout --work 0.12 --impulse 0.8 --tilt -0.8 \
  --fraction 0.02 > "$out/select.csv"
"$out/mobile_summary" layout "$out/select.csv"
```

### Records

[Conditions, row counts and SHA-256](../records/mobile_cases.csv) records 18 single-body, 18 birth and 34 placement commands. Each row represents one condition. Hashes cover the entire standard output of the respective binary. If floating-point tails vary across tools or environments also compare balances, displacement, decoding time and margin to threshold. [The reducer](../../prototype/aether-core/examples/mobile_summary.rs) uses the input CSV stem as `case`.

| File | Contents |
|---|---|
| [Motion](../records/mobile_motion.csv) and [history](../records/mobile_history.csv) | Final single-body state, maximum balance errors, left and right intensity integrals at time 8 and a time series every 0.8. `loss` is transverse energy loss and `absorbed` heat generated by contact |
| [births](../records/mobile_births.csv) | 120 rows pairing new and existing bodies at the same join time and request. `delay` runs from last emission to joining, `age` gives request age at entry, `wait` runs from joining to decoding, `new_age` and `resident_age` give ages at decoding. `total` is heat absorbed during observation. `usable` is the largest integral satisfying the amplitude condition. `live` further restricts it to the lifetime. `work` gives emission work in the new history |
| [layouts](../records/mobile_layouts.csv) | In request order, `reads` lists decoders, `launches` emitters and `results` emitters heard by the requester. `*` means 2 bodies and `-` none. `duplicates` and `missed` count results. Final probe fractions are relative to work. Multiply by 100 for percentages |
| [frames](../records/mobile_frames.csv) | All 916 rows per interval and body. `start_x,start_y` gives initial position and `x,y` the endpoint. Impulse and heat accumulate since birth. `total,usable` cover only the request band. `decoded` is the wait for this request and `returned` is time from sending the **preceding** request to receipt of its result. `-1` means inapplicable or missing within the window. `cold,placed` are independent trials from time 0 |

At the 1,894 raw record points maximum absolute energy balance errors were below $9.25\times10^{-7}$ for singles, $1.74\times10^{-9}$ for birth and $7.09\times10^{-6}$ for placement. In single-body and placement tests in-plane momentum error norm was below $2.44\times10^{-15}$ and angular momentum error below $2.08\times10^{-14}$. Peak energy error for `select` was $5.26\times10^{-6}$ and $1.10\times10^{-6}$ with half steps. These check balance. Waveform and decoding-time convergence require separate tests.

<a id="application"></a>
## Appendix. Reading the experiment as communication

| Sheet event | Service behavior | Outside the evidence |
|---|---|---|
| Add a receiver midway and read residual waves | A new replica may process an earlier request | Complete or ordered history, state recovery |
| Placing a receiver alone changes the field | Even a dormant body affects where later requests arrive | Equivalent absorption in a physical network |
| Emission moves both source and sheet | Returning results changes the next processing location | Machine, process, data or connection migration |
| Placement changes increase readership | Changed reach can duplicate work | Optimal placement, load equality, exactly-once processing |
