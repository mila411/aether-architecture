# The forty measurement tables

[Harp](README.md) · [Contact law and units](MEDIUM.md) · [Checks and reproduction](CHECKS.md) · [Rust experiments](../../research/aether-harp/examples/)

42,598 data rows, excluding headers. A row may describe a site, a decision, an entire run or 209 pairs of well labels. Some experiments deliberately revisit the same preparation. The counts do not measure independent trials.

The links identify the generating code. Each archived Kaggle CPU job produced two byte-matched sets of tables. The Rust generators used Kaggle except for `harp_turn` and `harp_split` on a Colab CPU. The four device tables come from separate double-precision calculations on a Colab T4. The [frozen](GPU.md) and [nonlinear](WINDOW.md) notebook cells are optional checks.

## Read a section

* At resolution `n` an elastic site spans $h=1/n$ and an optical cell spans $8h$ in material coordinates. Section $k$ is the state at $k/n$. Tick $k$ advances section $k$ to $k+1$. Drive intervals use ticks and exclude their end. Event dates are sections unless specified. A zero first-event date usually means no observation through the cut. Inactive controls can leave an untested comparison at zero. A silent lamp has no clock with which to infer a negative answer.
* Strip sites run from 0 to $2n-1$. The reported centre is usually site $n-1$ at $-h/2$. Ordinary $q,p$ are relative displacement and momentum density. Multiply energy density by $h$ for a cell. Strip energies include the widths. Positive work increases the recipient's energy. Refunds are recorded as positive magnitudes. `carried` belongs to components removed on a laboratory copy.
* `dose` is initial optical energy. The source also pays recoil. `tap` is the fraction taken from each return. `opening` is entrance clearance, with $-1$ for an unbounded road. `gap` on a pad is its clearance. Power at the lamp is absorbed energy per step divided by $h$. A dark road can still have light coasting outside it.
* Global errors are maxima over audited sections. `unresolved` sums absolute transfers that failed to change the pair or its stored energy in binary64. A zero error is a numerical observation under the stated test.

## Frozen impulses and coupled springs

[harp_frozen](../../research/aether-harp/examples/harp_frozen.rs) uses [Coil's 226 recorded impulses](../coil/pixels.csv) as an external drive. [Local and pooled](FROZEN.md) ratios divide energy after both strokes by energy after the first. The coupled spring experiments below let the recipient react to the skins.

| Data | Rows | Contents |
|---|---:|---|
| [frozen.csv](frozen.csv) | 4,097 | At $\theta=2\pi m/131072$, energies by spatial symmetry, analytical ratios and direct stepping. `phase` is $512\theta$ in radians. |
| [dense.csv](dense.csv) | 16 | Local minimum and fine index in each band of 65,536 samples. `half` and `pooled` give both ratios at the band centre. |
| [device.csv](device.csv) | 4,097 | [T4 time-pair sums](GPU.md) sampled at every 256th fine index. Join to the Rust sweep by `m`. |
| [minima.csv](minima.csv) | 16 | Same bands as `dense.csv` on the T4. A tiny negative pooled ratio records cancellation error. |
| [spectrum.csv](spectrum.csv) | 513 | [harp_spectrum](../../research/aether-harp/examples/harp_spectrum.rs) scans two turns at $n=64$. `bare_` predicts energy per squared gear. `drive_` uses actual impulses. [Column definitions](SPECTRUM.md#reading-the-columns). |
| [weak.csv](weak.csv) | 144 | Same generator and columns on nine meshes, four gears, two periods and two frequency rules. This table leaves `m` empty. The scan leaves `period` empty. |
| [cone.csv](cone.csv) | 112 | [harp_cone](../../research/aether-harp/examples/harp_cone.rs) compares keeping and replacing pairs. Path counts, ticks of possible overlap and [mirror tests](CONE.md#read-the-table) on the two skins. |
| [phase.csv](phase.csv) | 288 | [harp_phase](../../research/aether-harp/examples/harp_phase.rs) gives six branches per cut. `cut` is in time units. Compare the [additive prediction and skin projection](PHASE.md#read-the-table) with the signed second payment. |
| [motion.csv](motion.csv) | 2,487 | [harp_motion](../../research/aether-harp/examples/harp_motion.rs) at 64. Every fourth section and every step with gain. `transfer` covers just the last step. `event` counts drive intervals begun. |
| [strip.csv](strip.csv) | 1,920 | Same cases at times 16, 24, 32, 40 and 48. `held` and signed `w1,w2` are per cell. The latter sum payments up to 16 and from 16 to 24 respectively. |

## A spring with two wells

In the [whole-road studies](WELLS.md), $\omega=f/16$ and $d=w/(2000\omega)$ for `frequency_id` and `width_id`. Well coordinates are $q/d$ and $p/(\mu\omega d)$. Local energy and local transfers divide by $B=\mu(\omega d)^2/8$. Sides $-1,0,+1$ or `L,O,R` mean left confinement, no confinement certified, right confinement. The sign of the position alone cannot establish confinement.

| Data | Rows | Contents |
|---|---:|---|
| [well_map.csv](well_map.csv) | 2,809 | [harp_search](../../research/aether-harp/examples/harp_search.rs) at 32. `first,before,second,end` refer to times 13, 20, 21 and 28. `first_right` uses −1 for no positive position. |
| [wells.csv](wells.csv) | 945 | [harp_wells](../../research/aether-harp/examples/harp_wells.rs) at nine resolutions. Copies start at 16. `t` is time. `positive,negative` accumulate at the centre. `net` is the increment since the last cut or branch. Replacement starts a fresh history. |
| [well_trace.csv](well_trace.csv) | 5,967 | At 64 every fourth section and every central step with gain in the recorded interval. Here `tick` is the **ending section**. `transfer` is local work divided by $B$ per unit length. `drive` is impulse density divided by $\mu\omega d$. |
| [well_sites.csv](well_sites.csv) | 2,688 | All 128 pairs on the unmodified branches at seven times. Sum `energy` and multiply by $B/64$ to obtain `strip`. |
| [well_changes.csv](well_changes.csv) | 387 | Local parameter grids and controls. Local energies at times 13, 21 and 29. `crossings` counts sign changes through 28. |

## A reduced road and exact local rest

[harp_window](../../research/aether-harp/examples/harp_window.rs) keeps eight sites at $n=32$. In the [fine map](WINDOW.md), $\omega=f/64$, $d=w/(8000\omega)$. Each `states` string lists the sides at sections 399 and 655 for each $w=16,\ldots,224$, in order. Together the rows cover 210,881 spring settings per calculation.

| Data | Rows | Contents |
|---|---:|---|
| [seed.csv](seed.csv) | 112 | Disconnected relative skin speeds at ticks 392–398 and 648–654, sites 28–35. |
| [window.csv](window.csv) | 1,009 | Per frequency, `w,minimum` select the lowest second energy on the right, or 0 and −1 if absent. `peak` is the largest second energy. `margin` measures distance from the barrier. `outside,bound` test omitted contacts. |
| [overlap.csv](overlap.csv) | 2,809 | Uses the original map's indices. `before_q,before_p` are at section 648, eight steps later than `before` in `well_map.csv`. Compare energies and sides at the two window ends. |
| [accelerated.csv](accelerated.csv) | 1,009 | T4 solution in scaled variables using `seed.csv`. Same fields as `window.csv` except `outside`. |
| [blocks.csv](blocks.csv) | 4 | T4 frequency blocks with exclusive stop. Maxima of root residual, relative energy drift across free flight and the skin impulse bound. |
| [rest_seed.csv](rest_seed.csv) | 512 | [harp_rest](../../research/aether-harp/examples/harp_rest.rs) saves both travelling components of the front skin at section 352 as hexadecimal binary64 words, indexed around the entire ring. |
| [rest.csv](rest.csv) | 5 | [Integer enclosures](REST.md) for target signs ±1. Divide `radius,f0,g0,w0` and `slack` through `margin2` by $2^{88}$. `axis` gives the second variable alongside $f$. `early` onward gives floating observations. `residual` is local $H/B$ at the rounded centre, `next_contact` the next driven section there. |

## From a received plane to a reading

In the [port](PORT.md) and [scale](SCALE.md) tests the centre reaches a displacement mark at $+0.04$. In the [pad test](PAD.md) any extra spring storing positive energy counts as an operation. Do not pool these targets. `plane` numbers count from one across the run. `packet` labels contiguous illuminated steps. The reader sees no such grouping.

| Data | Rows | Contents |
|---|---:|---|
| [port.csv](port.csv) | 480 | [harp_port](../../research/aether-harp/examples/harp_port.rs) tests native readers through time 24. `hit` marks the crossing and `wake` marks 0.002 absorbed. `action_word` counts transmitted words. `at_action,at_cut` list surviving candidates. |
| [returns.csv](returns.csv) | 1,960 | Positive absorbed plane energies, their hexadecimal bits, running total, axial lamp momentum, central displacement and crossing history. |
| [scale.csv](scale.csv) | 130 | [harp_scale](../../research/aether-harp/examples/harp_scale.rs) compares two loads. `cut` is a section. `factor` gives $r$ in $q_A=r q_B$ under scaling, zero for ordinary controls. `skin_diff` through `energy_diff` are first differences. |
| [carriage.csv](carriage.csv) | 486 | Same preparations. Replay changes of displayed recoil and spin. `strip,centre` mark first positive energy anywhere and at the centre. `positive,either` mark positive and absolute displacement thresholds. Suffixes distinguish decision words from sections. |
| [pad.csv](pad.csv) | 368 | [harp_pad](../../research/aether-harp/examples/harp_pad.rs) compares pad and free pairs. `reaction,cell,light,axial,spin` date first differences in skin impulse, absorbed profile, its total and lamp motion. `at_axial,at_signal` are pad energies, −1 if absent. |
| [pad_trace.csv](pad_trace.csv) | 1,920 | Five cases at 64 every eighth section. Central motion on both roads and the guarded road's budget. `free_flight` is escaped light. |
| [pad_planes.csv](pad_planes.csv) | 598 | Steps with any interception in those same pairs of roads. `live,bare` give energy absorbed on that step. |
| [balance_fit.csv](balance_fit.csv) | 220 | [harp_balance](../../research/aether-harp/examples/harp_balance.rs) chooses an apparatus on grids 32 and 64. End spins, causal checks, eligibility, mark, [score and choice](BALANCE.md). |
| [balance.csv](balance.csv) | 42 | Fixed mark under changes of grid and apparatus. `pass` requires a causal sequence, only the guarded lamp tripping at or after spin divergence, and both roads empty by 48. |
| [rotor.csv](rotor.csv) | 2,026 | [harp_motion](../../research/aether-harp/examples/harp_motion.rs) on grids 16, 24, 64, 128. Every eighth time unit, every spin change and every pad transition. `live,slack` are spins. `light_` gives absorbed energy per step. |
| [engagements.csv](engagements.csv) | 22 | Sections with positive total pad energy on the guarded strip. `start` is inclusive and `release` exclusive. Zero release means still engaged at the cut. `peak` is integrated over sites. |

## Two drives and one stop

[harp_duet](../../research/aether-harp/examples/harp_duet.rs) adds a slack stop to a harmonic receiver. [The four histories](DUET.md) keep it throughout (`live`), omit it (`bare`), lift it on first release (`once`) or fit it later (`late`). A change from `bare` is evidence of an effect. `once` versus `bare` isolates the first engagement. All four have the same launch. Only the laboratory knows which history it is observing.

| Data | Rows | Contents |
|---|---:|---|
| [duet.csv](duet.csv) | 113 | One row per setting. `w1,w2` are signed whole-strip payments. `h1,h2` are densities at the first selected site, the latter accumulated from time 6 to first compression. `onset` is limited to time 10. `both,linked,reads` test two-stroke dependence, optical feedback and a decision on the two unmodified roads. |
| [duet_controls.csv](duet_controls.csv) | 904 | Eight branches per setting. The four removal or disconnection controls run from time 6 to 10. The four stop histories run through 48. `cut` is a section. `peak_q` stops at time 10. `peak_pad` runs to the cut. `spin` is final spin, `spin_change` a section. `work` measures balance error. |
| [duet_site.csv](duet_site.csv) | 256 | At $n=64$ follow site 50 on the original, four controls and the bare strip after every step ending at sections 385–640. |
| [duet_light.csv](duet_light.csv) | 508 | At 32, 64 and 128 each `k` with any light taken. Per history, spin after absorption, power and the primary acceptance flag for that sample. Multiple hits can produce a single announcement. |
| [turn.csv](turn.csv) | 264 | [harp_turn](../../research/aether-harp/examples/harp_turn.rs) compares [equal-energy sign changes](TURN.md) with the same changes on bare springs. `cut` is a section. `work` is signed second work. `first` extends to time 48. `site` and local densities refer only to compression by 10, with −1 for no early site. |
| [split.csv](split.csv) | 71 | [harp_split](../../research/aether-harp/examples/harp_split.rs) tests [two internal spins](SPLIT.md). `disconnect,replace` give peak displacement after branching through 10, enlarged to include final free amplitude if still below clearance throughout. `compare,level` are four-history pass flags. |
| [wheels.csv](wheels.csv) | 284 | Per history, `changed` dates the first absorbed power difference from bare and `split` the first moving spin. `primary,early,compare,level` date first acceptances. Final lamp state and energy, dose and world discrepancies follow the two sample groups. |

In `wheels.csv` suffixes 1 and 2 refer to [Compare and Level](SPLIT_PLAN.md). `ax,ref,mov,flux` save axial momentum, reference spin, moving spin and power at first acceptance. `k,p,r,t,i,margin` save the first eligible section maximizing the signed margin, the four corresponding readings and that margin. The margin is the smaller of the distances above the lower edge and below the upper edge. A negative margin misses the band. Its upper edge is excluded. Check the section before using the values. Zero dates leave the associated sample fields at zero.
