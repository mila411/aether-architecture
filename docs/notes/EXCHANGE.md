# Can two observers agree about light neither saw?

The [previous observer](EYE.md#finding) missed two cancelling beams yet could distinguish what had passed by choosing an axis for later illumination. The laboratory matched that illumination precisely. Now build the illuminator, reflector and reader’s clock from motion in the field.

[Results](#finding) · [Sources](#sources) · [Dynamics](#law) · [Emission](#birth) · [Reflection](#mirror) · [Time reversal](#reverse) · [Two clocks](#world) · [Traces](#separate) · [Fluctuations](#judge) · [Without correct labels](#relative) · [Optical replies](#talk) · [Reconsideration](#again) · [Late motion](#late) · [Which side changed?](#estimate) · [Limits](#limits) · [Reproduction](#replay)

<a id="finding"></a>
## 1. Agreement about the past and the existence of that past

**In a world without earlier light, both observers said there had been light. Each correctly understood that the other had said so too.** This happened in 10 of 32 [standard exchanges](../exchange/talk/lab.csv) varying strength, spread, time and position. Count symbol transfer, agreement and actual exposure separately.

| Variation | Both correct | Disagree | Both wrong | Both receive the other’s answer correctly |
|---|---:|---:|---:|---:|
| Independent strength variation within ±5% | 32 | 0 | 0 | 32 / 32 |
| Strength, spread, time and position | 17 | 5 | 10 | 32 / 32 |

Per row use 16 apparatus settings, each with and without previous exposure. In one shared field each observer first emits once, judges history from its own record alone and emits again according to that answer. The table shows **decisions at transmission**. History classification uses separate calibration on two kinds of past.

- **Which source changed?** In a [small-grid repeat changing one side](#estimate) each observer identified the side and direction of change in all 32 cases from its own records. They knew only one side changed.
- **Withhold the correct labels.** Provide only an example of a past. Which of two new records is closer to it? Varying only strength, both observers chose correctly across [240 pairings of different settings](#relative). This does not say which past to call “light present”.
- **Read the second waveform again.** In the standard 32 cases both corrected the earlier 10 errors. Yet by this time the first actuation has an effect even in [a control without optical coupling](#late). Incoming light and old optical traces alone cannot explain the corrections.
- **Keep only motion left in the surroundings.** Erase residual light and restore earlier emitters and both bodies to no-history states. In [two exchanges](#small) on a small grid both revised correctly in 16 of 16 cases varying only strength and 3 of 16 varying all four factors.
- **No visible difference.** Swap the signs of the old beams and mirror current offsets of both emission centres. We can produce [identical records through the second round](#twins). The question now concerns sign arrangement, finer information than **presence** of a past.

All are numerical experiments reproducible from identical initial conditions. Counts apply to particular settings without implying success probabilities for unknown emitters in general.

[Field calculation in Rust](../../research/aether-optics/examples/ether_exchange.rs) · [Single-reader Rust code](../../research/aether-optics/examples/exchange_read.rs) · [Data and columns](../exchange/README.md) · [Recheck the archive](../../research/aether-optics/examples/ether_exchange/archive.rs)

<a id="sources"></a>
## 2. Questions inherited from the literature

| Source | Test here | Limit |
|---|---|---|
| [W. Thomson, *On Vortex Motion*, 1868, section 1](https://www.cambridge.org/core/journals/earth-and-environmental-science-transactions-of-royal-society-of-edinburgh/article/abs/vion-vortex-motion/199D3A4D9A2315DAD8D7B709EB9BEA25) | Give motion of a space-filling medium material properties too. Represent source and receiver by the same variables. | Distinguish vortices of the original incompressible inviscid fluid from this internal rotation. See [independent check of the source model](MATTER.md#column). |
| [W. Thomson, 1884 lecture on light, final demonstration with spheres and jelly](https://sourcebooks.fordham.edu/Mod/1884kelvin-light.asp) | Generate a wave in the surroundings from internal oscillation. | Spheres and jelly have separate roles there. Assigning both to one field is our hypothesis. |
| [G. G. Stokes, *On the Perfect Blackness of the Central Spot in Newton’s Rings*, 1849, collected papers vol. 2, p. 90](https://upload.wikimedia.org/wikipedia/commons/a/ac/Mathematical_and_physical_papers_%28IA_mathphyspapers02stokrich%29.pdf#page=106) | For position-dependent force reverse every part’s velocity to retrace motion. | [Check computationally](#reverse) what counts as every part. This omits the geometry of Newton’s rings and their reflection phase. |
| [Rayleigh, *On the Light from the Sky, Its Polarization and Colour*, 1871](https://en.wikisource.org/wiki/On_the_Light_from_the_Sky%2C_Its_Polarization_and_Colour_%281871%29) | Measure modifications by a small scatterer separately from reflection at a broad surface. Also examine scattering differences as wave sources in the medium. | Light has one degree of freedom here. We leave polarisation, sky colour and inverse fourth-power scaling untested. |
| [Rayleigh, *On the Application of the Principle of Reciprocity to Acoustics*, 1876](https://soundandscience.net/wp-content/uploads/2026/11/383_Rayleigh1876_Application_text.pdf#page=1) | On exchanging emitter and receiver distinguish source strength and direction from what the receiver actually reads. | Acoustics motivates the question. No equality of transfer is imposed on an evolving nonlinear field. |

Combining these ideas into one historical theory would clash with adding internal axes and springs to a continuous perfect fluid. We take questions about shared material roles from the sources, state the missing laws explicitly and test consequences with balances and controls. No conclusion follows about physical aether or the validity of the historical theories.

<a id="law"></a>
## 3. What makes light and advances a clock?

Use [the previous](EYE.md#sources) [`matter` springs](../../research/aether-optics/src/matter.rs). Let $X,Y,Z$ denote space axes, $\mathbf q=(x,y,z)$ internal displacement at each point, $w$ optical displacement and $\mathbf p=\dot{\mathbf q}$ velocity. Define

$$
 s=|\mathbf q|^2,\qquad \rho^2=x^2+y^2,\qquad
 V(s)=\frac{s}{2}[1+\beta s(s-2)],\qquad u=w-gz\rho^2.
$$

Add neighbour terms $b^2|\nabla\mathbf q|^2/2$ and $c^2|\nabla u|^2/2$ to local kinetic energy and $V$. The equations for light and internal tilt are

$$
 \ddot w=c^2\Delta u,\qquad
 \ddot z=b^2\Delta z-[1+\beta s(3s-4)]z-g\rho^2\ddot w.
$$

Motion of $z$ changes the optical spring. Incoming light moves $z$ through that same spring while $x,y$ keep moving. No reflection coefficient, mirror reversal or automatic reply is prescribed. In-plane components $i=x,y$ have acceleration $b^2\Delta i-[1+\beta s(3s-4)]i-2gzi\ddot w$. Sum differences to both neighbours on each axis and divide by $h^2$. Advance position half a step, velocity a full step and position half a step.

The main periodic square has side 48, 193² sites and 12 steps per unit time. Use $c=1, b=0.3, \beta=0.5, g=0.4$ with zero extra attraction. Internal motion also travels to neighbours. Slower internal springs than before allow [an optically decoupled trial](#separate) to measure that direct route. Observers receive no wave speeds. All quantities are dimensionless.

<a id="formation"></a>
### Formation of four concentrations

[Prepare](../../research/aether-optics/examples/ether_exchange/medium.rs) the whole field with $\mathbf q=(a,0,0)$, $a=0.55$, $w=\dot w=0$ and $p_x=p_z=0$, then set

$$
 p_y=a\omega\left[1+\sum_j \eta_j
 e^{-|\mathbf r-\mathbf r_j|^2/(2.5b)^2}\right],\qquad
 \omega^2=1+\beta a^2(3a^2-4).
$$

The initial data specify locations and sizes of inhomogeneities. Rotation concentrates during later field evolution. Here are [measurements](../exchange/growth.csv) of internal rotation density $\ell=xp_y-yp_x$.

| Preparation time | Two earlier sources $X=\pm10.5$ | A at $Y=-4.5$ | B at $Y=+4.5$ | Mean |
|---:|---:|---:|---:|---:|
| 0 | 0.22286 | 0.22288 | 0.22294 | 0.22070 |
| 24 | 0.30663 | 0.30708 | 0.31011 | 0.22070 |
| 28 | 0.45117 | 0.45250 | 0.46039 | 0.22070 |
| 32 | 0.70455 | 0.70590 | 0.71432 | 0.22070 |

$\eta$ is 0.0103 at B and 0.01 elsewhere. Unlisted coordinates are zero. Without inhomogeneity density stayed uniform. With internal spring $\beta$ set to zero, A and B densities returned to about 1.00004 times the mean at time 32. Light stayed zero in every dark preparation. **Concentrated planar rotation alone stays dark.** If $z,p_z,w,\dot w$ are all zero the equations preserve that state.

<a id="birth"></a>
### Can the sea leave darkness?

[Initial-data-only emission](../../research/aether-optics/examples/ether_exchange/birth.rs) puts rotation speed variations only at A and B and sets $p_z$ to 0.008 everywhere. Start $w,\dot w,z$ at zero. No interventions during or after preparation. Initially uniform axial motion develops spatial differences as spin inhomogeneity grows. Light starts moving through $\Delta(z\rho^2)$.

| [At time 40](../exchange/birth.csv) | Optical energy | Kinetic part from $\dot w$ |
|---|---:|---:|
| With inhomogeneity | $3.3250\times10^{-4}$ | $3.1596\times10^{-4}$ |
| Half initial axial velocity | $8.3017\times10^{-5}$ | $7.8866\times10^{-5}$ |
| Uniform | 0 | 0 |
| Zero initial axial velocity | 0 | 0 |
| $g=0$ | 0 | 0 |
| $\beta=0$ | $9.16\times10^{-9}$ | $4.10\times10^{-9}$ |
| Inhomogeneity, 241², 16 steps per unit | $3.3387\times10^{-4}$ | $3.1755\times10^{-4}$ |

Optical energy includes springs in $u$. Report the $\dot w$ part separately. Net outward optical flows through squares of half-width about 2 around A and B were $4.83\times10^{-5},4.89\times10^{-5}$. Multiply mean $\dot w$ across each boundary link by $-c^2$ and the outward difference of $u$. Sum over edges and time. Internal motion supplied energy from the beginning. No creation of light from vacuum is implied.

<a id="release"></a>
### Timing an emission for communication

The previous trial offers no way to select a moment to communicate. Add the [mechanical hypothesis](../../research/aether-optics/examples/ether_exchange/medium.rs) that we can turn internal velocity once. At distance $r$ from the centre use tangential velocity $p_\theta=\ell/\rho$ to set

$$
 \theta(r)=\alpha\max(1-r^2/R^2,0)^3,\qquad
 \begin{pmatrix}p_\theta'\\p_z'\end{pmatrix}
 =
 \begin{pmatrix}\cos\theta&-\sin\theta\\\sin\theta&\cos\theta\end{pmatrix}
 \begin{pmatrix}p_\theta\\p_z\end{pmatrix}.
$$

Leave $\rho=0$ sites unchanged. Preserve radial velocity, displacements and optical velocity. Disallow simultaneous acts on the same site. Motion then determines strength and shape of light. “Strength ±5%” in this note varies angle $\alpha$. Optical energy is free to respond.

Orthogonality preserves instantaneous kinetic energy while changing in-plane angular momentum. In the first standard exchange without prior illumination both observers spent 0.00357 angular momentum in total, recorded in [the ledger](../exchange/series/lab.csv) under `spin_cost`. The model omits mechanism recoil and physical formation of decision and memory apparatus.

<a id="mirror"></a>
## 4. Does light return without a reply command?

### 4.1 Two rotations with almost no matter between

In the [round-trip check](../../research/aether-optics/examples/ether_exchange/reflection.rs) optical springs fill space while only two places host internal rotation. This control prescribes the contours initially. Set $x=0.9$ through radius 0.65, taper smoothly to zero by 1.5 and take $p_y=x\sqrt{1+\beta x^2(3x^2-4)}$. All other components start at zero. Place the two at $Y=\pm D/2$. After two time units tilt only the negative side’s internal velocity at radius 0.94 and angle 0.12. Leave the positive side untouched.

Set $b=0.08$ to extend the interval when almost only light crosses the middle. Evolve a matched specimen without the other rotation and take the signed field difference. This **laboratory check** avoids counting residual source oscillations as a reply.

From [all measurements](../exchange/echo.csv) take $D=12$, 321² and 20 steps per unit. Each column gives the first laboratory time reaching magnitude $10^{-7}$. At each test line measure control $\dot w$ outbound and between-sample $\delta\dot w$ on return.

| Test line $Y$ | Outbound | Return |
|---:|---:|---:|
| −1.047 | 3.30 | 16.05 |
| 0 | 4.30 | 15.00 |
| ＋1.047 | 5.25 | 13.95 |

At the receiver $z$ crossed threshold at 10.35. At the emitter $z$ first differed at 21.50. **The crossing order reverses on return.** Along the central test line and both adjacent rows one spacing away, internal amplitude $|\mathbf q|$ stayed at or below $6.30\times10^{-19}$ throughout both measurements.

| Distance $D$ | Peer response in $z$ | Time of first difference in emitter $z$ |
|---:|---:|---:|
| 10 | 8.40 | 17.40 |
| 12 | 10.35 | 21.50 |
| 14 | 12.30 | 25.60 |

Increasing distance by 2 delayed the return by about 4.1. Finite extent and the detection threshold separate these times from point-to-point flight times.

Also check direction of flow. Using centred differences of $u=w-gz\rho^2$, integrate $-c^2\delta\dot w\,\partial_Y\delta u$ along $X$ on each line. Integrate the magnitude of the negative part over time for `toward` and the positive part for `away`. `returned` gives their difference. Run from emission to $2D+3$. At the centre for $D=12$, `toward` is $9.30\times10^{-9}$ and `away` is zero. Halving the angle gives $2.34\times10^{-9}$. Suppressing emission or setting $g=0$ gives zero.

This checks direction carried by **the difference field**. Energy differences also include interference. `returned / incident` cannot serve as intrinsic energy reflectance.

<a id="secondary"></a>
### 4.2 Where in the shared field did the wave return from?

In [another test](../../research/aether-optics/examples/ether_exchange/scatter.rs) use the concentrations grown in section 3. No prior exposure. Only A emits, with no voluntary velocity tilt by B. Split the actual $m=z\rho^2$ of the light equation by distance from B’s initial position into $f m$ and $(1-f)m$. From zero compute two auxiliary waves using these as sources.

$$
 \ddot w_B=c^2\Delta(w_B-gfm),\quad
 \ddot w_R=c^2\Delta(w_R-g(1-f)m).
$$

$f$ is 1 inside radius $R-0.5$, 0 outside $R+0.5$ and smooth between. Neither auxiliary wave affects the original field. Each step extracts sources from **actual motion** including nonlinear interactions. `rebuild_error` gives the maximum absolute error between $w_B+w_R$ and $w$ and between corresponding velocities. It remained below $2.64\times10^{-16}$ for every sample.

In [split-source records](../exchange/scatter.csv) at $R=1.8$ and 193², tilt appeared at B’s initial location 6.83 after emission. At the site nearest A’s initial location $|\dot w_B|$ exceeded $10^{-7}$ at 13.67. Return was zero with optical coupling off or A silent.

| $R$ | With initial inhomogeneity at B | Without only B’s initial inhomogeneity |
|---:|---:|---:|
| 1.4 | 7.51 | 5.30 |
| 1.8 | 7.41 | 8.03 |
| 2.2 | 7.39 | 9.60 |

Values multiply the auxiliary flow crossing the centre towards A by $10^8$. **Even without B’s concentration the rotating background sends waves back.** Adding the concentration reduced dependence on partition radius without consistently strengthening reflection. The split depends on what region we call B. We cannot assign every return to it.

<a id="band"></a>
### 4.3 Growth of extended surfaces

Extend initial velocity variations to two bands at $Y=\pm D/2$, uniform along $X$. Use periodic width 72 and $b=0.15$. For a control omit the variation only in the receiving band. Evolve freely to time 32 and tilt only one band. At $D=16$ the receiver centre reaches spin density about 0.641 against an initially uniform background around 0.221.

In [band records](../exchange/band.csv) at 361² and $Y\simeq-1,0,+1$ the outbound times are 5.0625, 6 and 6.875 and returns 13.4375, 12.4375 and 11.4375 respectively. Central `returned` measures $4.056\times10^{-5}$, changing to $3.47\times10^{-5}$ at 481² and zero without coupling.

Crossing order reverses again. Yet $z$ at the receiver’s **centre** reaches threshold only at 13.875, after a difference appears at the middle test line. In a medium with extended inhomogeneity and influence, a single ideal mirror at the centre cannot explain reflection.

<a id="reverse"></a>
### 4.4 Does reversing optical motion alone restore the past?

Apply Stokes’s question to the two rotations in section 4.1. Use $D=12$ and angle 0.12. Set time 0 just after actuation. Keep a wave reference at 6 and reverse velocities once at 22. Advance 16 and compare with $w$ at 6. Advance a further 6 and compare with the initial state. For reversed velocities use the **sum** with original velocity as error. Only the laboratory performs this intervention, never during mirror tests.

| [161² records](../exchange/reverse.csv) | Maximum displacement error relative to the wave at 6 | Maximum $p_z$ error on return to start |
|---|---:|---:|
| No reversal | 0.02335 | 0.07257 |
| $\dot w$ at every site | 0.02059 | 0.05674 |
| Also $p_z$ | 0.00780 | 0.02562 |
| $\dot w,p_x,p_y,p_z$ at every site | $3.12\times10^{-17}$ | $1.46\times10^{-16}$ |

At time 6 the maximum $|w|$ was 0.01682. Reversing every velocity left final $\mathbf q,\mathbf p$ maximum error $3.78\times10^{-15}$ and at most $6.64\times10^{-15}$ even on 121². This checks the expected consequence of position-only forces and symmetric steps. **Light returning, motion retracing itself and two observers knowing the past** require different conditions.

<a id="world"></a>
## 5. Separate emitters and clocks

[Field evolution](../../research/aether-optics/examples/ether_exchange/world.rs) · [Local clock](../../research/aether-optics/examples/ether_exchange/station.rs) · [Laboratory controls](../exchange/controls/lab.csv)

### Earlier light

Call preparation time 32 laboratory $t=0$. Fork two worlds from identical initial conditions.

- Without prior exposure all four concentrations keep moving.
- With prior exposure the two at $X=-10.5,+10.5$ act once with peak angles $+0.9,-0.9$ radians respectively and radius 1.25. Their light cancels at $X=0$.

Deliberately impose symmetry only on the earlier pair to create **a past light the observers could not see**. Under reflection of $X$, $w,z$ are odd and $x,y$ even. Until just before the first later emission, check $w,\dot w,z,p_z$ at every site on the plane every step. Also check $z$ at both moving observers. All readings were zero except for the deliberately asymmetric `leak` control. This concerns point reception. A finite body may change elsewhere.

### Later light

Starting at their initial locations A and B move with local spin current $\mathbf J$. At positive grid faces $J_{i\to j}=b^2(y_i x_j-x_i y_j)/h$ and marker speed is $\mathbf J/\ell$. Interpolate current and density separately. Average velocity before motion and at the predicted destination. Abort if supporting spin density falls to 0.01 or below. No constraint recentres a marker on an axis.

Each hand points along $(x,y)$. Each observer tilts internal velocity once at the first step reaching its own set number of turns since initialisation. The experimenter supplies initialisation and recording rules. The experiment starts jointly with no guarantee of equal rates or simultaneous emission.

| Setting | A | B |
|---|---:|---:|
| Turns of own clock before emission | 1.69 | 1.87 |
| Peak velocity tilt in radians | 0.12 | 0.09 |
| Radius of action | 0.94 | 0.86 |
| $X$ offset from own marker to emission centre | ＋0.11 | −0.065 |
| Default emission time in laboratory | 157 / 12 | 174 / 12 |

While both move in one field, earlier light, later emissions and recoil on both clocks obey the same equations. No independently calculated one-way paths are joined.

[Recorded tilt](../../research/aether-optics/examples/ether_exchange/station.rs) is $s_{\rm eye}=z/|\mathbf q|$. From each observer’s own emission, collect 64 samples over two turns, spaced by $1/32$ turn. Interpolate between steps by hand advance. In single-emitter controls the silent observer starts at its scheduled emission. Decisions have no access to earlier motion, laboratory coordinates or time, the peer’s record or actual emission settings. **The record includes direct bodily motion due to the observer’s own emission.** We assume no ideal organ isolating received light.

### Can the two directions have equal amplitudes?

Without earlier light, letting one side emit gives silent A an RMS tilt $2.535\times10^{-4}$ from B. Silent B gets $4.790\times10^{-4}$ from A. Source, clock and receiver combinations differ. This alone leaves propagation reciprocity open. In a [small test](../../research/aether-optics/examples/ether_exchange/checks.rs) matching formation, emission apparatus and timing, exchanging sides exchanged records.

<a id="separate"></a>
## 6. Did light leave this motion?

Tilting an earlier concentration also propagates $z$ itself. Near the observers the earlier actuation remained readable even without light. Vary separation and disconnect only optical coupling with initial rotation operations held fixed.

In the table $D$ is RMS difference between the specimen’s 64 samples and 64 no-history samples at the same emission settings. Only the laboratory comparing two fields can obtain this value. `live` evolves freely.

| Intervention along the way | $D_A$ | $D_B$ |
|---|---:|---:|
| None, standard pair | $4.30\times10^{-6}$ | $2.83\times10^{-6}$ |
| $g=0$ throughout, compare with no-history $g=0$ | $1.59\times10^{-11}$ | $9.46\times10^{-11}$ |
| Erase light, tilt and corresponding velocities everywhere at time 12 | $4.57\times10^{-7}$ | $8.05\times10^{-7}$ |
| Also restore outside state including distant emitters | $4.52\times10^{-7}$ | $4.55\times10^{-7}$ |
| Also restore both observers’ surroundings and clocks | $2.08\times10^{-7}$ | $3.34\times10^{-7}$ |
| Same final operation, $g=0$ until 12 | $9.74\times10^{-15}$ | $2.32\times10^{-14}$ |

In [copy preparation](../../research/aether-optics/examples/ether_exchange/experiment.rs) at time 12 zero $w,\dot w,z,p_z$ while retaining $(x,y,p_x,p_y)$. Next keep a strip $|X|\le3.5$ and restore the no-history state for $|X|\ge4.5$. Finally match no-history state within radius 2 of both initial positions and fully retain the strip difference only beyond radius 3. Blend across unit-width seams with $t^2(3-2t)$. Use no-history marker positions and clocks in the last specimen. `faded` reads the resulting pair of worlds.

This operation can change total energy and rotation. It constructs a counterfactual and cannot apportion a single actual history among terms. `outside` inherits instruments and ledger from a no-history copy. For earlier energy see `live`.

- On the finer 241² `fine-cuts` grid the final differences are $2.48\times10^{-7},3.57\times10^{-7}$ for the two observers. Both stay below $3\times10^{-15}$ without optical coupling.
- In `near` with the earlier pair at $X=\pm2.75$, even $g=0$ through time 12 leaves differences $1.64\times10^{-4},6.38\times10^{-5}$ after the same operation. Here the emitters themselves lie inside the strip. Direct internal motion cannot be ruled out.

At large separation, **even in-plane motion outside both bodies altered by prior optical coupling alone can change subsequent readings**. Natural samples also retain light. The first row cannot all be attributed to in-plane memory.

<a id="judge"></a>
## 7. How far can source fluctuations be removed?

[Emission settings](../../research/aether-optics/examples/ether_exchange/trials.rs) · [Calibration and judgement](../../research/aether-optics/examples/ether_exchange/judge.rs) · [A’s record](../exchange/series/a.csv) · [B’s record](../exchange/series/b.csv) · [Scoring ledger](../exchange/series/lab.csv)

Give each observer its own local examples of known histories, first 17 without and then 17 with exposure. Each set comprises one default and 16 individual increases and decreases of angles, radii, actuation times and offsets of both instruments. Calibration amplitudes are 1%, 1%, 0.025 turns and 0.025 respectively. This relies on the laboratory recreating identical initial states. The observers have no such calibration procedure within one world.

Let $y$ be one observer’s 64 samples and $y_0,y_1$ the two standard examples. For each variable subtract low from high and add the two histories’ differences to make one direction. Orthogonalise the directions and call removal of their span $P$. Skip a direction nearly contained in those already kept. This discards variations explained by small source changes and may discard some historical information too.

$$
 d=P(y_1-y_0),\qquad v=P(y-y_0),\qquad
 S=\frac{v\cdot d}{d\cdot d},\qquad
 E=\frac{\|v-Sd\|}{\|d\|}.
$$

Report present for $S>0.5$ and absent otherwise. $E$ measures unexplained deviation in units of the calibrated history difference. It carries no probability interpretation. No signal yields a blank and vanishing template contrast fails calibration. Retain even large-$E$ cases below.

### Jointly correct and jointly wrong counts

Each cell gives **both correct / both wrong**. Subtract both numbers from 32 for disagreements. Moving right removes each new variation in addition to the preceding ones. Even the first column uses two default history templates.

| Test fluctuations | Uncorrected | Angle | + Radius | + Time | + Centre offset |
|---|---:|---:|---:|---:|---:|
| `dim` angle ±0.01% | 32 / 0 | 32 / 0 | 32 / 0 | 32 / 0 | 32 / 0 |
| `gain` angle ±5% | 8 / 8 | 32 / 0 | 32 / 0 | 32 / 0 | 32 / 0 |
| `strong` angle ±25% | 8 / 8 | 30 / 0 | 28 / 0 | 31 / 0 | 30 / 0 |
| `width` angle ±5%, radius ±0.8% | 9 / 9 | 10 / 6 | 32 / 0 | 32 / 0 | 32 / 0 |
| `time` angle ±5%, time ±0.035 turns | 5 / 5 | 8 / 7 | 7 / 6 | 17 / 3 | 18 / 12 |
| `loose` angle ±5%, radius ±0.8%, time ±0.035 turns, centre ±0.025 | 6 / 6 | 8 / 6 | 9 / 8 | 9 / 9 | 18 / 11 |

Add 21 to integer `index` and reverse the digits after the radix point in bases 2, 3, 5, 7, 11, 13, 17 and 19 respectively. Double each value, subtract 1 and multiply by the variation amplitude above. Assign in order to angles A and B, radii A and B, times A and B and centres A and B. This is a reproducible deterministic sequence. `series` uses 0–15. Apply settings identically to both histories and hide row correspondence from the reader.

In the last `gain` column both observers had $E<0.062$ throughout. In the same column of `loose` all B results had $E>1.28$. This offers a way to flag mismatch, though accurate reconstruction of the instrument remains uncertain. Rounding actuation to the first threshold-crossing step also complicates corrections based on small continuous variations.

### When one observer stays silent

Recalibrate per arrangement. Use a different set with `index` 16–31. In `gain` both observers got all 32 cases right in every arrangement. Even a silent receiver could distinguish histories by local tilt. Results for `loose` follow.

| Emission | A correct | B correct | Both correct | Both wrong |
|---|---:|---:|---:|---:|
| [A alone](../exchange/left/lab.csv) | 32 | 20 | 20 | 0 |
| [B alone](../exchange/right/lab.csv) | 17 | 32 | 17 | 0 |
| [Both, history retained only outside bodies](../exchange/faded/lab.csv) | 16 | 17 | 16 | 15 |

Motion of one’s own apparatus can supply evidence. Two correct answers alone cannot establish that exchanged light was decisive. In `series` case `gain` both observers got all 32 correct even using just the first 16 samples. In the default unexposed case silencing only the other party affected those 16 by zero at A and less than $6.33\times10^{-13}$ RMS at B.

<a id="relative"></a>
### What if no correct labels are supplied?

Give [reader mode `relative`](../../research/aether-optics/examples/exchange_read.rs) only 17 calibration trials of one unknown history. Supply neither the other history’s records nor presence labels. From its one set each observer builds $P$ and reports distance $\|P(y-y_*)\|/\sqrt{64}$ to reference $y_*$ for one record at a time. This ends the observer’s task.

The laboratory takes one case sharing the reference history and one with a different history and scores **which distance was shorter**. Excluding identical setting indices gives $16\times15=240$ pairings. Repeat with the reference history exchanged. No distances tied.

| Sample | Reference known to the laboratory | Both correct | Disagreements | Both wrong |
|---|---|---:|---:|---:|
| `series gain` | Each of absent and present | 240 | 0 | 0 |
| `series width` | Each of absent and present | 240 | 0 | 0 |
| `series loose` | Absent | 122 | 31 | 87 |
| `series loose` | Present | 112 | 14 | 114 |
| `faded gain` | Absent | 223 | 17 | 0 |
| `faded gain` | Present | 222 | 18 | 0 |

In uncorrected `series gain` either reference gave 62 jointly correct pairs and 62 jointly wrong. After correction with an absent reference, A’s maximum same-history distance was $2.07\times10^{-7}$ and minimum different-history distance $2.80\times10^{-6}$. B gave $7.96\times10^{-8},1.28\times10^{-6}$ respectively.

This **ranking comparison reuses 32 specimens**. It provides neither 240 independent experiments nor names for histories observed in a single world.

<a id="talk"></a>
## 8. Communicate a judgement through the same field

[Decision and emission](../../research/aether-optics/examples/ether_exchange/message.rs) · [A’s reply record](../exchange/talk/reply_a.csv) · [B’s reply record](../exchange/talk/reply_b.csv) · [Read a peer’s symbol](../../research/aether-optics/examples/ether_exchange/hear.rs)

### 8.1 The route of an answer

At 2.5 local turns after first emission invoke that observer’s reader on its first 64 samples alone. Remove the eight directions in section 7. Send 1 if $S$ exceeds 0.5 and 0 otherwise. Tilt rotation at that location by $+2\alpha$ for 1 and $-2\alpha$ for 0. Recompute centre relative to the moving marker. “Same location” designates the same marker and apparatus.

Earlier motion and first-emission recoil continue. Apply simultaneous interventions only after both readings. The laboratory checks that replies begin after both finish the first reading. The shortest `talk` gap is 28 steps. Neither observer waits for the other to synchronise.

From its own reply each records another two turns, 64 samples $y'$. The receiver knows its own symbol and local waveform. In calibration force all four pairs 00, 01, 10 and 11. Denote the two templates sharing the receiver’s own symbol by $a,b$ in peer symbol order. Define

$$
 m=(a+b)/2,\qquad d=(b-a)/2,\qquad
 e=d-\frac{d\cdot m}{m\cdot m}m,\qquad H=\frac{y'\cdot e}{e\cdot e}.
$$

Remove the common component of unknown strength and read $H>0$ as peer symbol 1 and a negative result as 0. If the common component vanishes use $e=d$. No effective component fails calibration. A projection within rounding uncertainty gives no reading. Each direction has its own templates.

| [`talk` controls](../exchange/talk/lab.csv) | A reads B | B reads A | Both succeed |
|---|---:|---:|---:|
| All four symbols independently of angle variation | 32 / 32 | 32 / 32 | 32 / 32 |
| All four symbols independently of all variations | 32 / 32 | 32 / 32 | 32 / 32 |
| Same four symbols with coupling removed | 2 / 4 | 2 / 4 | 1 / 4 |

In the first two rows send all four combinations at each apparatus setting for both histories. Simply echoing one’s own symbol as the peer’s answer would fail half the time per observer. The uncoupled control uses the coupled reader unchanged.

When does changing only the peer’s symbol change local records? Holding the local symbol at 0, absolute differences first exceeded $10^{-7}$ at A’s sample 34 and B’s 23. On 241² these became 35 and 24. RMS differences over 64 samples on the standard grid were $9.96\times10^{-4},1.64\times10^{-3}$ respectively. Removing optical coupling reduced them to $1.26\times10^{-17},3.39\times10^{-13}$ and neither crossed threshold. Count from each observer’s own transmission.

### 8.2 One shared mistake

[Ledger](../exchange/talk/lab.csv) line 86 including the header, `loose` case 16. No previous exposure.

| Experience of each observer | A | B |
|---|---:|---:|
| First emission step | 156 | 176 |
| Step completing 64 samples | 356 | 377 |
| $S$ | 0.87232 | 1.98673 |
| Unexplained difference $E$ | 1.56794 | 7.13552 |
| Actual symbol sent | 1 | 1 |
| Reply step | 405 | 425 |
| Reception score $H$ | 0.96915 | 0.91962 |
| Did the other also answer present? | Yes | Yes |
| Revised score combining both receptions | 0.12414 | 0.02741 |

Laboratory steps were attached during scoring. Both had $E>1$ from the start, leaving unexplained variation larger than the calibrated history difference. Hearing the other say “present” did nothing to reduce it.

<a id="again"></a>
### 8.3 After the symbol is read, what remains in the waveform?

For [reconsideration](../../research/aether-optics/examples/ether_exchange/again.rs), vary sent symbols independently of known history during calibration. For unknown samples select templates by **the symbol I sent and my estimate of the peer’s symbol**. The reader never gets the peer’s actual sent column. As in the first round, read either the second 64 samples alone or the concatenated 128. Weight both series equally, each sampled by its own turns.

In `talk` use four angle settings and four all-variation settings per symbol pair. Calibration `index` 32–35 are separate from test 16–31. Pair histories for each setting $j$. Use each history’s mean as standard and remove up to seven directions along which pair midpoints depart from the first setting’s midpoint. Use four settings on the finer grid and two on the wider domain. Reread the first round alone the same way. During calibration check that later forced symbols leave first-round waveforms unchanged.

Count joint correct decisions under `loose`. The last three columns share calibration samples.

| Sample | Cases | At transmission | Recalibrated first | Second only | Both rounds |
|---|---:|---:|---:|---:|---:|
| [193²](../exchange/talk/lab.csv), eight settings | 32 | 17 | 6 | 32 | 32 |
| [241²](../exchange/talk-fine/lab.csv), four settings | 16 | 8 | 3 | 16 | 16 |
| [257², enlarged domain](../exchange/talk-wide/lab.csv), two settings | 8 | 4 | 2 | 2 | 2 |

The standard case corrects all 10 shared mistakes. No third emission carries the revised answers. **Only the laboratory knows that both reached the same revised conclusion.**

The enlarged domain preserves spacing and extends the side from 48 to about 63.92. Sample and calibration counts also vary, prompting [an extra check](../../research/aether-optics/examples/ether_exchange/archive.rs). With just two calibration settings on the same eight cases in the original domain, two were correct. Using the original eight calibration settings in the wide domain gave eight correct. The second waveform does depend on domain size. Periodic boundaries alone cannot explain the entire performance gap.

<a id="late"></a>
## 9. Did exchanging light cause the correction?

The second reading combines elapsed time, own reply and peer emission. Direct internal motion from the old sources also takes time to arrive. Hold emission settings fixed and impose **the same positive reply** under both histories. Measurement-only cases use the same local clock trigger. Each window spans two turns with state-dependent laboratory timing.

[Late controls](../../research/aether-optics/examples/ether_exchange/late.rs) · [All measurements](../exchange/late.csv)

RMS differences between exposed and unexposed records when both emit twice. `direct` disconnects optical coupling for the first 12 time units only and uses the `outside` replacement. `free` disconnects throughout and compares against an equally decoupled unexposed sample.

| Retained motion | A first | B first | A second | B second |
|---|---:|---:|---:|---:|
| `live` free evolution | 4.30e−6 | 2.83e−6 | 1.20e−4 | 7.38e−5 |
| `plane` in-plane only | 4.57e−7 | 8.05e−7 | 1.08e−4 | 7.63e−5 |
| `strip` central strip only | 4.52e−7 | 4.55e−7 | 7.53e−7 | 6.21e−7 |
| `outside` also remove observers’ surroundings | 2.08e−7 | 3.34e−7 | 1.13e−6 | 6.05e−7 |
| `direct` initially no optical coupling | 9.76e−15 | 2.32e−14 | 1.91e−12 | 2.04e−12 |
| `free` never coupled | 1.59e−11 | 9.46e−11 | 5.56e−5 | 8.52e−5 |

Even with no optical action on internal motion, the first actuation eventually affects both observers. The drop from `plane` to `strip` is also consistent with removing distant internal motion. Each row evolves from a different state. Differences between rows cannot give a percentage attributable to light.

| Emission schedule under free evolution | A second | B second |
|---|---:|---:|
| Both emit twice | 1.20e−4 | 7.38e−5 |
| Both emit in first round only | 2.32e−5 | 1.43e−5 |
| Both emit in second round only | 1.39e−4 | 7.69e−5 |
| Both in first round, only A in second | 1.24e−4 | 1.45e−5 |
| Both silent | 0 | 0 |

A large difference also occurs when emission begins only in round two. It includes response to one’s own emission and late motion. Section 8 established symbol transfer. **More correct second answers alone cannot establish that dialogue caused the improvement.**

<a id="small"></a>
### Do fluctuations persist across rounds?

Continue on 121² with eight steps per unit time. Eight settings with `index` 48–55 give 16 cases each series. Counts, grid and calibration differ from the standard trials. For every symbol pair prepare both histories under the 17 settings of section 7. Calibration repeats each apparatus setting twice and fixes the reply at 2.5 turns from the first emission.

- “Persistent” repeats the same deviations. “Changed” adds 73 to the setting index for the second round alone. If timing varies, add the new offset to the 2.5-turn delay too. Keep the revised reader’s calibration fixed.
- Use identical instrument sequences for [free evolution](../exchange/talk-again-small/lab.csv) and [in-plane motion outside bodies alone](../exchange/talk-again-faded/lab.csv). In the latter intervene once at time 12, then let light propagate freely. Calibrate each series separately.

Decision columns give **both correct / both wrong**. Only the symbol column counts cases where both correctly read the other’s judgement. Each row covers 16 cases.

| History | Variation | Instrument deviations | At transmission | Symbols | Second only | Both rounds |
|---|---|---|---:|---:|---:|---:|
| Natural | Angle | Persistent | 16 / 0 | 16 | 16 / 0 | 16 / 0 |
| Natural | Angle | Changed | 16 / 0 | 16 | 4 / 4 | 2 / 6 |
| Natural | All four | Persistent | 12 / 0 | 16 | 16 / 0 | 16 / 0 |
| Natural | All four | Changed | 12 / 0 | 14 | 8 / 5 | 3 / 4 |
| Outside bodies | Angle | Persistent | 16 / 0 | 16 | 13 / 0 | 16 / 0 |
| Outside bodies | Angle | Changed | 16 / 0 | 16 | 4 / 4 | 4 / 4 |
| Outside bodies | All four | Persistent | 7 / 4 | 16 | 8 / 5 | 3 / 0 |
| Outside bodies | All four | Changed | 7 / 4 | 13 | 3 / 3 | 3 / 3 |

When angle alone varies between flashes both observers read the peer correctly, yet combining rounds makes results worse than the first. The failed assumption in the reader is that **both rounds share directions of variation**. Information loss in the records remains unestablished. Changing fluctuations on every emission and two exchanges under `outside` have only small-grid evidence.

<a id="mismatch"></a>
### Clues that an emitter changed

Start two specimens from identical first records and symbols. Compare $E$ for both rounds together. Ranges below include both observers over all 16 cases per condition. This is reader output `joined_error`.

| Sample | Variation | Persistent | Changed in round two |
|---|---|---:|---:|
| Natural | Angle | 0.00171〜0.113 | 12.9〜99.6 |
| Natural | All four | 0.0676〜1.73 | 18.5〜163 |
| Outside bodies | Angle | 0.0250〜2.78 | 362〜3133 |
| Outside bodies | All four | 2.89〜61.9 | 979〜4941 |

**Within a preparation every changed-emitter case had a larger residual than every unchanged case.** Even when history became unreadable, the apparatus assumption left a sign of failure. These ranges were observed afterwards. Other departures from calibration can increase $E$. No transferable threshold or unique emitter diagnosis is established.

<a id="estimate"></a>
### Which emitter fluctuated?

By the second symbol reading each observer already holds calibration waveforms reversing each symbol in turn. Try inferring both history and second-round angle changes from these. This adds a reader that relaxes the assumption of identical emission settings across rounds.

Let $p$ be the observer’s own symbol paired with its reading of the peer’s. Reverse only the local symbol for $p_a$ and only the peer’s for $p_b$. Let $M(p)$ be the mean second calibration record at that pair. With 17 settings use the default pair of histories only. Under the section 8 procedure average across pairs too. Permit the following two changes in just the latter half of the joined record.

$$
 a=\left(0,\frac{M(p)-M(p_a)}{2}\right),\qquad
 b=\left(0,\frac{M(p)-M(p_b)}{2}\right).
$$

The first half holds 64 zeros. Use differences at two symbol values to approximate slopes for small changes of strength. Express readings as a linear combination of calibrated variation directions, the history difference and $a,b$. Remove all other directions when estimating each coefficient. In [the calculation](../../research/aether-optics/examples/ether_exchange/again.rs) `variable` is the history score. `own_change` and `peer_change` estimate changes of own and peer angle multipliers on the second emission. If a first angle is 1.03 times nominal and the signed double-angle reply is 1.05 times nominal, the correct change is $+0.02$. Leave estimates blank for dependent directions.

This analysis reuses records. Keep the failures of the original method beside it. For each set of 16 cases changing both second-round settings, report RMS angle multiplier errors across the two observers’ 32 estimates.

| Preparation and variation | Both correct with fixed angles | Both correct allowing changes | Own change error | Peer change error |
|---|---:|---:|---:|---:|
| Natural, angle only | 2 / 16 | 16 / 16 | 0.000140 | 0.0112 |
| Natural, all four | 3 / 16 | 7 / 16 | 0.0284 | 0.365 |
| Outside bodies, angle only | 4 / 16 | 5 / 16 | 0.000249 | 0.0221 |
| Outside bodies, all four | 3 / 16 | 6 / 16 | 0.0285 | 1.057 |

With natural history and angle changes alone both observers identified all signs of their own and the peer’s changes. Varying position and time too pushed peer error above 0.0494, the error from assuming no change. Keep even extreme estimates unclipped. With persistent deviations as in `talk` case `loose`, allowing change reduces joint accuracy from 32 to 30. Added freedom can also remove historical differences.

### Hold the reader fixed and change one side

We designed the estimator after seeing earlier results. Freeze reader and calibration, use new settings 64–71 and vary only the two angles at first. For the second round add $+0.02$ or $-0.02$ to just one side’s angle multiplier, reversing the increment every two settings. Eight settings, two histories and two changed sides give 32 cases. Notebooks omit the changed side and amount.

| Cases with both correct | [Natural history](../exchange/talk-again-small/lab.csv) | [Outside bodies alone](../exchange/talk-again-faded/lab.csv) |
|---|---:|---:|
| Changed side and direction given that exactly one changed | 32 / 32 | 32 / 32 |
| Presence and direction of change judged separately for each emitter | 32 / 32 | 24 / 32 |
| History from first round only | 32 / 32 | 32 / 32 |
| History from both rounds, angles fixed | 16 / 32 | 4 / 32 |
| History from both rounds, angle changes allowed | 32 / 32 | 18 / 32 |

The first row assumes exactly one change. The second uses a threshold 0.01, half the true magnitude, to classify each instrument as increased, unchanged or decreased. They differ when a smaller change is also inferred at the unchanged instrument. All eight errors outside bodies involved A inferring changes in both itself and the peer.

For example take outside bodies, setting 64, no earlier light and A alone changing by $+0.02$. A estimated $+0.01984$ for itself and $-0.01709$ for its peer. B estimated about $-0.000007$ for itself and $+0.01956$ for its peer. Both saw A grow stronger. They disagreed about B.

**Identifying an emitter change and subtracting it accurately enough to read a weaker past are distinct abilities.** Here the first round alone recovered history. Different uses of the second could preserve or degrade that result.

<a id="limits"></a>
## 10. Limits of identification

<a id="twins"></a>
### Histories still indistinguishable to two observers

In two `audit` specimens swap only signs of the earlier beams. Preserve positions and travel directions while reversing internal velocity tilt. Keeping later sources fixed gives RMS record differences $7.70\times10^{-6}$ at A and $3.64\times10^{-6}$ at B.

Now swap signs and reflect both current source offsets too. A moves from $+0.11$ to $-0.11$ and B from $-0.065$ to $+0.065$. Differences fall to $1.41\times10^{-17}$ at A and $1.22\times10^{-19}$ at B. With both offsets zero, swapping old signs leaves differences below $5.02\times10^{-17}$ at both. Angles, radii and timing of the two emitters remain unequal.

The grid itself has reflection symmetry. Reflecting $X$ exchanges earlier sources. Reflect the later offsets too and marker paths correspond under reflection with equal internal displacements. Clocks advance equally and identical rules on identical records give identical replies. A [small-grid test](../../research/aether-optics/examples/ether_exchange/checks.rs) replies using the sign of the first sample and compares through round two. Whether past light existed and which sign came from each side are different questions.

### How much change broke the decision?

- **Formation.** In `drift` change only heights of the observers’ initial velocity variations independently. Keep emission settings standard. At ±0.01%, ±0.1% and ±1% of original height, both were correct in 16, 16 and 14 of 16 cases. This varies formation separately from emission.
- **Earlier strength and sign.** A reader calibrated at $0,+0.9$ given earlier peak angle $+0.45$ returns $S$ of 0.553 at A and 0.329 at B. At $-0.9$ they return −0.755 and −0.134. Both read absence despite exposure. Classification fails outside the calibrated alternatives.
- **Incomplete cancellation.** Increasing one side’s angle in `leak` by 0.001% gives peak $|z|$ of $2.76\times10^{-8}$ before first emission. At 0.1% it reaches $2.76\times10^{-6}$. The latter $S$ values are 0.218 and 1.467. The past is now directly detectable in principle. The later sources operate without this symmetry requirement.
- **Precision.** Round calibration and unknowns in `series gain` at the same quantum. Correcting angle alone gives 32 of 32 jointly correct at $10^{-6}$ and 19 at $10^{-5}$. Removing all eight directions gives 32 and 16 respectively. At $5\times10^{-4}$ both readers’ default history templates coincide completely and calibration fails.
- **Template transfer.** Reading [`repeat`](../exchange/repeat/lab.csv) at 241² with matching templates gives 16 of 16 jointly correct for angle only and eight with all four factors. Applying 193² templates produces disagreement in all 16 cases under both conditions.

### Varying space, time and dimension

RMS differences under exchanged histories at standard emission settings follow. In three dimensions add a third spatial axis while keeping one light component. Shorten the cube side to limit calculation.

| Grid | Side | Steps per unit | $D_A$ | $D_B$ |
|---|---:|---:|---:|---:|
| 145² | 48 | 10 | 4.62e−6 | 3.25e−6 |
| 193² | 48 | 12 | 4.30e−6 | 2.83e−6 |
| 241² | 48 | 16 | 4.87e−6 | 2.94e−6 |
| 289² | 48 | 20 | 5.00e−6 | 3.20e−6 |
| 193² | 48 | 24 | 3.91e−6 | 2.92e−6 |
| 257² | 63.92 | 12 | 4.30e−6 | 2.83e−6 |
| 97³ | 36 | 10 | 3.37e−7 | 1.86e−7 |
| 145³ | 36 | 14 | 4.06e−7 | 1.69e−7 |

Differences persisted. We cannot claim monotone convergence. Two-round decisions and exchange in three dimensions remain untested. Even in two dimensions returning periodic light can mix into late records. Equal first samples on domain enlargement need not imply equal second records.

Final absolute relative total energy change stayed below $1.40\times10^{-5}$ in `series`, below $2.47\times10^{-5}$ in the two-round `talk` and below $1.40\times10^{-5}$ in `talk-fine`. In all three, energy change across actuation was zero to output precision and relative spin error excluding actuation was below $6.5\times10^{-13}$. These global balances cannot bound tiny local waveform differences.

Both observers inhabit one branch with optical and rotational springs. Other studies’ heat bath, dissipation, plasticity and transport retries are absent here. One implication for distributed computation is to test whether two agreeing stations on a shared medium have inherited the same error.

<a id="replay"></a>
## 11. Reread records locally

Run from the repository root. The reader needs only the standard library and has no dependency on the simulator or laboratory answer key. Only the verifier built with `--test` reads both notebooks and ledger together.

```sh
out=$(mktemp -d)
rustc --edition=2021 -Funsafe_code research/aether-optics/examples/exchange_read.rs -o "$out/read"
rustc --edition=2021 -Funsafe_code --test research/aether-optics/examples/exchange_read.rs -o "$out/check"
"$out/check" --test-threads=1
```

### Start with one notebook

```sh
s=docs/exchange/series
"$out/read" < "$s/a.csv" > "$out/scores.csv"
"$out/read" book 64 1e-5 < "$s/b.csv" > "$out/rounded.csv"
head -n 35 "$s/a.csv" > "$out/cal.csv"
"$out/read" "$out/cal.csv" < docs/exchange/talk/a.csv > "$out/first.csv"

# Supply a single reference history, then the unknown trials.
awk 'NR <= 18 || NR > 35' "$s/a.csv" | "$out/read" relative > "$out/distances.csv"
```

The last two `book` arguments give sample count and rounding quantum, default 64 and 0. For the opposite reference in `relative` use `NR == 1 || NR > 18`. Results follow input order. Keep the ledger separate during measurement.

### Follow the shared error on line 86

```sh
d=docs/exchange/talk
for who in a b
do
  "$out/read" hear < "$d/reply_$who.csv" > "$out/heard_$who.csv"
  paste -d, "$d/$who.csv" "$d/reply_$who.csv" |
    "$out/read" again 8 > "$out/again_$who.csv"
done
sed -n '1p;86p' "$d/lab.csv"
sed -n '1p;82p' "$out/heard_a.csv"
sed -n '1p;82p' "$out/heard_b.csv"
sed -n '1p;18p' "$out/again_a.csv"
sed -n '1p;18p' "$out/again_b.csv"
```

`hear` uses four initial calibration rows and `again 8` uses 68. The same specimen therefore appears on lines 82 and 18 respectively. `peer_bit` is the inferred peer answer, `joined` the two-round score and `joined_error` unexplained difference. `variable` allows angle changes on the second emission with estimated local and peer changes `own_change` and `peer_change`.

### Score both observers afterwards

```sh
awk -F, 'NR == 1 || NR > 69 { print $1 "," $3 "," $6 "," $7 }' \
  "$d/lab.csv" > "$out/key.csv"
paste -d, "$out/key.csv" "$out/again_a.csv" "$out/again_b.csv" |
  awk -F, 'NR>1 && $1=="loose" {
    if ($5=="" || $16=="") { missing++; next }
    truth=($2!=0)
    sent[($3==truth)+($4==truth)]++
    readback[(($10>0.5)==truth)+(($21>0.5)==truth)]++
    both+=($5==$4 && $16==$3)
  }
  END {
    print "correct observers,at_send,after_review"
    for (k=0;k<3;k++) print k "," sent[k]+0 "," readback[k]+0
    print "both heard",both+0,"missing",missing+0
  }'
```

Both wrong falls from 10 to 0, exactly one correct from 5 to 0 and both correct rises from 17 to 32. Both received the peer’s symbol in all 32 cases. No missing readings.

### Score the one-sided retests

```sh
for name in talk-again-small talk-again-faded
do
  d=docs/exchange/$name
  for who in a b
  do
    paste -d, "$d/$who.csv" "$d/reply_$who.csv" |
      "$out/read" again 17 > "$out/change_$who.csv"
  done
  awk -F, 'NR == 1 || NR > 137 {print $1 "," $2 "," $3}' "$d/lab.csv" > "$out/label.csv"
  paste -d, "$out/label.csv" "$out/change_a.csv" "$out/change_b.csv" |
    awk -F, -v name="$name" '
    function detected(x,y,sgn) {return sgn*x > sqrt(y*y)}
    $1=="change_a" || $1=="change_b" {
      if (NF!=25 || $14=="" || $25=="") exit 1
      sa=($1=="change_a")
      sgn=(int($2/2)%2==0 ? 1 : -1)
      found+=(detected(sa?$13:$14,sa?$14:$13,sgn) && detected(sa?$25:$24,sa?$24:$25,sgn))
      truth=($3!=0)
      past+=((($11>0.5)==truth) && (($22>0.5)==truth))
      n++
    }
    END {print name,"trials",n,"source and sign",found,"history",past}'
done
```

Both give `source and sign 32`. For `history` they give 32 and 18 respectively.

### Make a new small specimen

```sh
rustc --edition=2021 -Funsafe_code -Copt-level=2 -Ccodegen-units=1 \
  --crate-name aether_optics --crate-type lib research/aether-optics/src/lib.rs \
  -o "$out/libaether_optics.rlib"
rustc --edition=2021 -Funsafe_code -Copt-level=2 -Ccodegen-units=1 \
  --extern aether_optics="$out/libaether_optics.rlib" \
  research/aether-optics/examples/ether_exchange.rs -o "$out/ex"
"$out/ex" a book-check | "$out/read"
"$out/ex" both talk-check > "$out/talk.csv"
"$out/ex" both reverse > "$out/reverse.csv"
cargo test --offline --locked -j 1 -p aether-optics \
  --example ether_exchange --example exchange_read -- --test-threads=1
```

The small sample checks inputs, outputs and dynamics. See the [data index](../exchange/README.md) for all tests. Large grids can take minutes. The main series and three-dimensional calculations originally ran on private Kaggle CPU with external communication disabled. Extra small tests, reversal, late controls and archive checks used one job. No GPU or TPU was used.
