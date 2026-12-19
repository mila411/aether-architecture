# A local optical cost on the phase circle

[Results](../notes/ETHER_BACKACTION.md) · [Design before the run](PROTOCOL.md) · [Reproduction](README.md) · [Material](../../research/aether-sea/src/continuity/local.rs) · [Instrument](../../research/aether-sea/src/lab/backaction/detector.rs)

## What the sources supply

In [*Treatise on Light*, chapter I](https://www.gutenberg.org/files/14725/14725-h/14725-h.htm), Huygens argues from a travel time to successive motion of intervening matter. That question survives here. His wavefront construction, particles and three-dimensional geometry do not define our rotating field.

The [previous medium](../notes/ETHER_FUSION.md) borrowed a two-harmonic drift and diffusion from [Vlasov, Komarov and Pikovsky](https://arxiv.org/abs/1411.3204). [Goldstein](https://doi.org/10.1093/qjmam/4.2.129) shows how a persistent walk at finite speed leads to a telegraph equation. [Sethia and Sen](https://arxiv.org/abs/1107.2991) treat propagation delay and the extent of coupling separately on an oscillator ring. Their ring indexes oscillators. In this experiment the angle indexes **internal phase itself**. Their stability results cannot be carried over.

An instrument can change a classical system. [Golokolenov and colleagues](https://arxiv.org/abs/2011.13814) describe a microwave optomechanical example. There is no cavity model here. The two optical streams, the local shutter, the strain drive, the receiver and the rule for asking again are proposals for this constructed medium. Everything below is deterministic.

## What remains in the world

Work in the frame rotating at the common spin. Site $i$ samples $x_i=2\pi i/N$. There is a clock for the update and a geometry for phase. A site is a quadrature point. We specify no person, particle, address, ancestry, target merger time or persistent object at a peak.

Each site has directional activity $a_i^\pm$, directional radiant energy $e_i^\pm$, strain $q_i$, rate $p_i$ and stationary detector deposit $h_i$. Set $\rho_i=a_i^++a_i^-$ and $E_i=e_i^++e_i^-$. Initially both fields are $1+0.02\cos x_i$ with equal portions in each direction and zero strain, rate and deposit. The mean of $\rho$ stays one. Before any absorption or emission $E=\rho$ pointwise. Their units are separate. A detector can leave a large motion dark. Nothing divides the remaining light by its new mean.

A [checkpoint](../../research/aether-sea/src/continuity/local.rs) also contains the samples in flight. Preparing a new world repeats its starting source into the past. Forking an existing one retains the actual past. A detector's later actions, calibration and phase order labels belong to the apparatus.

## Travel and strain

Choose an integer radius $R\le N/2$ and a delay $L$ in steps per cell. Let $d=2\pi/N$, step $\Delta t=1/r$, and let $b_k$ be one except for half weight at $k=\pm R$. For a source $S$, write

$$
\mathcal A_i^n(S,f)=\frac{1}{2R}\sum_{k=-R}^R
 b_k\,S_{i+k}^{n-L|k|}\, f(kd).
$$

Indices wrap around the circle. At $R=N/2$ the antipode is counted exactly once. Define $C_R=\sum_k b_k\cos(kd)/(2R)$ and

$$
X_i=\mathcal A_i^n(S,\cos-C_R),\quad
Y_i=\mathcal A_i^n(S,\sin),\quad
V_i=\mathcal A_i^n(S,\sin(2\,\cdot)).
$$

Subtracting the arc's own cosine average makes a uniform stationary arc exert zero drive even at short range. Subtracting a fixed unit background from the samples in the code is algebraically neutral. Neither correction uses a contemporary global statistic. The window is normalized by geometric width. Narrowing it also changes the harmonic response. This is a property of this kernel.

With $S=E$, let $F_i=X_i^2+Y_i^2$. Each cell has its own underdamped oscillator. With $F$ frozen during a step use the implicit midpoint rule

$$
m=\frac{p+\Delta t(F-q)/2}{1+\zeta\Delta t+\Delta t^2/4},\quad
Q=q+\Delta t\,m/2,\quad q'=q+\Delta t\,m,\quad
p'=p+\Delta t(F-Q-2\zeta m).
$$

The damping is $\zeta=0.05$, the response time one. The angular bias, including an optional writer input $w_i$, is

$$
v_i=2Y_i-16Q_i^2 V_i+w_i.
$$

The incoming signal changes the local strain. Strain itself does not diffuse to adjacent cells. For the instantaneous whole-circle control all equal initial oscillators stay in step. With $E=\rho$ this is the old shared **force law** in the rotating frame. It still uses the new transport. In the channel controls `Strain` replaces $E$ by $\rho$ in the drift moments only, `Drift` makes that replacement in the strain drive only, and `Neither` does both. Every channel keeps its own delayed samples when needed.

The [implementation](../../research/aether-sea/src/continuity/local/signals.rs) accumulates a directed sum over $k=0,\ldots,R-1$ for each harmonic. Shift the neighbouring sum from $L$ steps ago by one phase step, add the new local value, subtract the departing value from $LR$ steps ago, then correct the endpoint weights. The running sums are disposable. A restart reconstructs them from the last $LR$ source rows. A second evaluation sums every delayed term literally. The two versions are checked across the seam, absorption, release and restart.

## Transport without an instantaneous diffusion tail

Keeping the old parabolic diffusion term would leave an unbounded domain of dependence in the continuum model. Here both activity and light can move at most one cell in a step. For either pair $u^\pm$, put $c_m=\pi$, $D=0.1$, $\lambda=c_m\Delta t/d$, $s=\operatorname{clip}(v/c_m,-1,1)$ and

$$
\omega=\left(1+\frac{D-c_m d/2}{c_m^2\Delta t}\right)^{-1},\qquad
u_*^\pm=(1-\omega)u^\pm+\frac{\omega}{2}(1\pm s)(u^++u^-).
$$

$$
u_i^{\pm,n+1}=(1-\lambda)u_{*,i}^{\pm}+\lambda u_{*,i\mp1}^{\pm}.
$$

Both stages preserve total amount and nonnegativity for $\lambda\le1$ and $D\ge c_m d/2$. The program rejects grids outside those limits. `limited` counts every cell-step for which $|v|>c_m$, including faint regions. It is a constitutive speed bound. A result with clipping should be read with that bound in mind.

The choice of $\omega$ matches a neutral long-time diffusivity on the unwrapped line. Without bias, the signs of the directions have lag-$k$ correlation $(1-\omega)^k$. A hop of length $d$ occurs with probability $\lambda$ independently at each step. Thus after $n$ steps, before wraparound,

$$
\langle x^2\rangle=d^2\left[n\lambda+2\lambda^2\sum_{k=1}^{n-1}(n-k)(1-\omega)^k\right].
$$

Dividing by $2n\Delta t$ and taking the unwrapped long-time limit gives $D=c_m d/2+c_m^2\Delta t(1-\omega)/\omega$. The code moves densities directly. It draws no random numbers. The [finite-time variance test](../../research/aether-sea/tests/backaction.rs) checks the full sum. This derivation does not assert equivalence to the old drift-diffusion equation in a compressed, strongly biased region.

The signal speed is $d/(L\Delta t)$ when $L>0$. The strict computational bound for both channels together is $d/\Delta t$, since even a small fraction of a stream can hop at every step. $c_m$ controls the **mean directed speed**. These three speeds must be distinguished. For the main finite runs $L=1$ and the first two bounds coincide. At fixed mesh, shortening the time step while preserving signal speed changes the computational bound and transport error. `instant` is intentionally exempt from a finite cone.

| Main law | Cells | Steps per unit | Radius | Delay per cell | Signal speed | Half-turn travel time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `instant` | 240 | 240 | 120 | 0 | instantaneous | 0 |
| `wave` | 240 | 240 | 120 | 1 | $2\pi$ | 0.5 |
| `fast` | 240 | 1,920 | 120 | 1 | $16\pi$ | 0.0625 |

The speed comparison at a **common** 1,920 steps per unit is in [controls](controls.csv). The separate range comparison uses 240 steps per unit. Range limits one direct communication. Further hops through the material remain possible.

## The writer

The nine codes are `00`, `+0`, `-0`, `0+`, `0-`, `++`, `+-`, `-+` and `--`. Keep them as strings. The first and second characters give $s_A$ and $s_B$ in $\{-1,0,1\}$. With $B(x)=\cos^2(\pi x/1.6)$ for $|x|<0.8$ and zero elsewhere, use

$$
w(x)=0.8\,\sigma[s_B B(x-0.85)-s_A B(x+0.85)].
$$

The first stroke has sign +1 over $[7.45,7.55)$, the second −1 over $[8.45,8.55)$. The nominal integrated input at a window centre is 0.08 in magnitude. Transport may produce a different displacement. The compact windows have no tails at the other site. The older instantaneous displacements are preserved in a separate [shared-start test](legacy.csv).

## Payment, work and the next exposure

Define $g(x)=\operatorname{clip}(2(x-2.5),0,1)$. At an enabled pixel a shutter with local setting $f$ accepts fraction $b=f g(\rho)$. Its simultaneous update is

$$
e^\pm\gets(1-b)e^\pm,\qquad h\gets h+bE.
$$

The receipt is $bE$ from the pre-exposure cell. The first intervention is at 8.75. A and B occupy the negative and positive halves. Single-side shutters exclude the two endpoints. A joint shutter can open at the endpoints and divide their receipts equally. No pulse changes $a,q,p$ directly or withdraws signals already travelling. The receiver can return a fraction of its own deposit locally to equal streams. One check compares storing and discarding the optical record while retaining the same deposit.

Three ledgers are evaluated separately. Angle brackets denote the average over all sites.

$$
\langle\rho\rangle=1,\qquad \langle E+h\rangle=1,\qquad
\Delta\langle(q^2+p^2)/2\rangle=\Delta t\langle mF-2\zeta m^2\rangle .
$$

The oscillator identity follows by multiplying the midpoint increments by $Q$ and $m$. The commanded one-time stop removes $\langle p^2/2\rangle$ separately. A fresh illumination adds its stated energy to the optical balance. The oscillator is **driven**. Its work is an explicit input, and its damping exports heat. No term bills that work to the photons. Delayed samples convey a force signal with no second optical energy account. The model has a finite optical budget and an open mechanical budget. It does not close the thermodynamics of the entire apparatus.

| Intervention | Local rule |
| --- | --- |
| `once` | One exposure at 8.75. A setting of zero leaves the trajectory free. |
| `blind` | Same extraction with no retained record. |
| `train` | Eight opportunities from 8.75 through 10.50 every 0.25. The shutter is built from activity and can remain present in dim light. |
| `bright` | Replace $g(\rho)$ by $g(E)$ at every opportunity of the train. |
| `ask` | After the first tap, reopen only pixels whose previous local receipt was at least 0.125. A missed tap disables that pixel. |
| `reply` | At 9.00 release half the deposit at each pixel whose first receipt reached 0.125. No extra source. |

The [feedback experiment](feedback.csv) is a distinct follow-up. It uses accumulated receipts to decide whether the **opposite** preparation can be named. The report of who was present, and the truth used to score that report, cannot affect an update.

## Who is present, and what is readable?

On each sampled circle count connected intervals **strictly above** 2.5, all local maxima, and maxima above the gate. A plateau contributes its first locally rising sample. A resolved pair has two intervals and two above-gate maxima. A single requires one interval and just one maximum on the entire circle. A bridge has one interval with two bright maxima. Others include fragmented or wholly dim profiles. A few very faint subsidiary maxima can disqualify a single. This makes the raw count worth reporting.

A reunion requires a resolved pair at 8.75 immediately **before** the intervention. Count the next pair as a redivision only after a qualifying single. The `first` and `second` columns independently ask if the preparation had two eyes at each stroke centre. `a_` uses the normalized activity. `e_` uses the remaining light with the original absolute threshold. A disappearance between two events is possible and is tallied separately. The gate-free check asks if a profile with one raw maximum later has two or more. The lab checks every 0.05 and, in [dense](dense.csv), every integration step for selected cases. The term *observer* refers to an aperture on the motion. Two electrical records can survive when two separate luminous bodies do not.

At each pixel let $z=|x|/\pi$. Partition its deposit among three bands with weights $((1-z)^2,2z(1-z),z^2)$. Their sum is one. Each half sums its bands and divides by $N$. The orientation is inward to outward on both sides. This is an engineered receiver with a phase reference. Only three **actual deposits** pass through the pipe. The fixed apertures remain diagnostic channels in a merged field. `structural_pair` and `visible_pair` require two resolved regions on opposite sides, with neither central nor antipodal cell over the relevant threshold. At later checkpoints each test uses a disposable copy with $f=1/16$. The continuing trajectory does not receive those extra probes.

The library for a given experiment has nine A records. Round each band to the chosen number of decimals, find the nearest triples by squared Euclidean distance in integer bins, and require unanimity separately for the same side and the opposite side. B gets no independent calibration. Reversed order is its expected answer. A zero triple is missing. A squared distance over 12 is marked outside, a deliberately chosen tolerance comparable to an error of two bins in every band. An abstention has a question mark in the affected position. An answer outside tolerance can have a unique nearest neighbour. The table keeps that neighbour to expose the error a forced answer would make.

The [first-read tests](trials.csv) freeze a matching nominal library at each tested cost. For the quarter setting, perturb the ripple by ±0.0001, damping by ±0.0005, nominal impulse by ±0.008, detector gain by ±1%, or the three bands by $(+1,-1,+1)$ times ±0.00001. Vary step and grid. `X` means the first positive stroke with no second stroke. It is outside the alphabet. A nominal repetition checks calibration. A new preparation tests transfer. The [later readings](receipts.csv) compare quantized collisions under the matching schedule with a library calibrated on the undisturbed world at the same time. The experimenter selects that time.

## Asking again

The follow-up [controller](../../research/aether-sea/src/lab/backaction/optics/feedback.rs) puts one charge integrator at the centre of each **open** half circle. Exclude the seam and antipode. Allow time for each receipt and the return command. The farthest pixel is at most $\pi/2$ away. Round the round trip up to a multiple of 0.25. The intervals are 0.50 for `wave` and 0.25 for `fast`. A common cadence and the ability to sum deposits within a half are supplied. Information delivery within that bound is assumed. No additional instantaneous input from the other half is supplied.

The two ports start together. Each active port integrates a new exposure with local fraction 0.5 and either the activity or brightness gate. At each round it compares its own accumulated bands to the nine templates for that round, trained with **both** sides always open. An exact bin match must exist and all matching codes must agree on the opposite history. Otherwise it asks again up to eight attempts. A port need not know its own label to stop. Stopping can invalidate the other side's calibration. With zero new charge an attempt can leave the counter unchanged. `attempts` and `payments` distinguish the two. The same physical ports may still be present after the light no longer resolves into two eyes. This is feedback by an apparatus, with no claim of a continuous identity through a merger.

## Wiping out the light

At 8.75 absorb the entire radiant distribution everywhere, bypassing the apertures. Keep the deposit inaccessible. In separate copies set $(q,p)$ to zero, clear all in-flight samples, or do both. These cuts are imposed by the laboratory. The strain balance for each branch starts **after** the cut. Wait from 0 to 64 time units in darkness. On independent forks add no light, a uniform $1/16$, or $(1+0.5\cos 2x)/16$ split evenly into both streams. This is an additional, identical source in each preparation. Never return the old charge.

After one more unit of evolution a flat shutter takes one quarter of the new light at every phase. It bypasses the activity gate, so a surviving difference in $\rho$ cannot masquerade as a difference in the test beam. The two three-band receipts share a fixed total of $1/64$ if the source was on. The [blackout table](blackout.csv) therefore tests redistribution of new light at equal energy. The `none` experiment checks for leakage. A count of distinct readings concerns the chosen bands and resolution only.

## Controls with a common past

[Shared start](legacy.csv) advances the [earlier conservative cell solver](../../research/aether-sea/src/lab/fusion/grid.rs) at 240 sites and 960 steps per unit to 8.75. It retains the earlier writer. In `shared` the old transport acts on two copies, one carrying activity and the other carrying light. The light sets the two moments and the drive. At zero cost this reproduces the original integrator, including its strain. In the other two continuations every site inherits the same old $q,p$ and its own old density. Set the directional currents to zero by splitting both fields equally. For `wave` supply the actual 120 earlier density samples from 8.25 up to, but excluding, 8.75. For `instant` no history is needed. All three take the same charge. The two kinetic continuations can be compared to one another without a further change of writer, current or transport.

[Range after preparation](reach.csv) begins with the wide `wave` history. At 8.75 reduce $R$, retaining the last $LR$ rows needed at that range. This changes what can arrive, including which old signals can still arrive. The [range sweep](controls.csv) instead applies the range from the first step. When a short arc prevents two eyes from forming, a failed preparation and a failed reunion must be recorded separately.

[Prescribed stops](stops.csv) uses the same disjoint ports and calendar as `fast` feedback with the activity gate. For each of the 81 pairs $(n_A,n_B)$ in $\{0,\ldots,8\}^2$, open each port only for its first $n$ opportunities. This replays the physical schedule without the classifier. [Transfer](transfer.csv) tests the `+-` feedback run on four meshes with either the original 240-site templates or a new library trained on the test mesh. Its signal speed stays $16\pi$. [Echo](echo.csv) uses the same procedure as `blackout` with no cuts, five meshes, five waits and the two fresh sources. Its signal speed stays $2\pi$. A change in resolution can move a reading across a bin edge even when the underlying field changes continuously.

[Equal cost](equal.csv) was specified [after the schedule map](FOLLOWUP.md). A [calibration fork](../../research/aether-sea/src/lab/backaction/optics/feedback/equal.rs) measures the charge already taken, $P$, and available incremental charge, $U$, with the last port or ports fully enabled. It fixes their last local fraction to $(2/3-P)/U$ in the two matched runs. The five fixed schedules keep 0.5. Each measured world starts at 8.75 with no information from its future. Record every integration step through 64. For $k>0$ consecutive pair samples after a single, the interval spanned by the samples is $(k-1)/r$. When no pair returns the reported duration is zero and the event time is blank. Counts of taps with a pair inspect the state immediately before simultaneous exposures. They count each nonzero port separately.

All times are dimensionless. The preparation and intervention are assigned to exact grid steps. The observer has no access to an event count or to the latent state. The experimenter still supplies clocks, apertures, orientation, shutters, calibration and the decision rule. The experiments test whether those apparatus choices can alter the very motion on which they depend.
