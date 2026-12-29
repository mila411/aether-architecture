# A lamp that keeps its own reference

[Harp](README.md) · [Try the rotors](index.html#wheels) · [Rule before the sweep](SPLIT_PLAN.md) · [Rust](../../research/aether-harp/src/split.rs) · [71 settings](split.csv) · [284 histories](wheels.csv)

In the first-only history the extra spring had been gone for 809 steps when the lamp reported that it had been pressed. A lamp on a second road with a spring in place at the time of the reading stayed silent.

The question was one bit. **Did the extra spring compress during the second drive?** There were four histories to try. The instrument had to speak in two of them and remain quiet in two. One positive answer can apply to two different histories.

## Make the division at the source

Keep the same single launch and the [four stop histories](DUET.md). At the original port replace one pair of opposite rotors with two balanced pairs. Let $R,T$ be their spin magnitudes, $P$ the axial momentum of the lamp. Each rotor has unit moment of inertia. The return of light to the source changes its translation. The rest of an absorbed energy $e$ has exactly one destination.

$$
P'=P+e/8,\qquad
\delta=e-(P'^2-P^2)/16,\qquad
R'^2+T'^2=R^2+T^2+\delta.
$$

The first pair takes the whole increment until a faint plane arrives with the first pair already turning at $R\ge0.32$. That plane starts the second pair. Once $T>0$ every further increment goes to the second pair. The first pair coasts. Faint means absorbed power $0<I\le10^{-6}$. Darkness has no effect. The lamp carries no information about the number of flights or the time of an intervention.

Why is a second set of rotors affordable? Absorption at this port is fixed by the optical tap. Axial impulse depends only on the light removed. The split cannot change what goes down the arm. The code evolves a replacement set of internal coordinates from the very planes absorbed by [the original port](MEDIUM.md). It retains the original single spin as an independent accounting check. Use either $R^2+T^2$ or the old squared spin in the world budget, exactly once. At each step the axial momenta agreed exactly. Across all histories the largest energy discrepancy was below $5.83\times10^{-16}$.

## A calibration from earlier light

Changing the sampling mesh shifts the spin just before news arrives. On the [three available traces](duet_light.csv), the shift near the end of the next return is about three times as large. Subtract three times the earlier spin with a fixed offset. This slope is a calibration. There is no requirement for another material to have it.

The sensor receives the current $P,R,T,I$ only when there is light. A fresh process can act on one such sample. It reports `PRESS` for $T>0$, faint $I$ and

$$0.36798\le \lambda\left(\sqrt{R^2+T^2}-3R\right)+0.97065<0.368016.$$

Use $\lambda=1$ in `compare`. In `level` use the source's current motion to estimate the emission energy. In this apparatus the quantity

$$Z=R^2+T^2+P^2/16-8P$$

stays constant. At launch it is $D+D^2/1024$. Take $D_*=2Z/(1+\sqrt{1+Z/256})$ and $\lambda=\sqrt{0.25/D_*}$. The maximum difference between this estimate and the prepared dose was below $4.45\times10^{-16}$. The estimate knows nothing about the fraction intercepted on a given transit.

## At 64 sites per unit

The [source](../../research/aether-harp/src/main.rs) sees precisely the same initial light in the four preparations. Section 979 starts the second pair. The reference spin $0.32355175197$ is already set when the first optical difference reaches the lamp at 1458. No light is sent to ask what happened. The following values are for the unscaled comparison at section 1495.

| Extra spring | First press | Second spin | Score | Original `listen` through 48 | `compare` through 48 |
|---|---:|---:|---:|---:|---:|
| Throughout | 600 | 0.175337120 | 0.368001322 | 2009 | **1495** |
| Never | — | 0.175384268 | 0.368023789 | — | — |
| First engagement only | 600 | 0.175362161 | 0.368013254 | — | **1495** |
| Installed later | 1049 | 0.175372893 | 0.368018368 | 2009 | — |

In the third history the pressure went away and the bench lifted the stop at 686. In the fourth it installed the stop at 728. Their distinction reaches the same lamp section. The previous primary reader answered the wrong question in both histories. A different allocation of the same recovered energy can keep an earlier reference long enough to answer this one.

## What survived the frozen rule?

Every one of the 71 settings passed the [two-drive test](DUET.md). The first press of the unmodified apparatus was within the second drive. Disconnecting the load or replacing it after the first drive prevented this press through time 10. Installation on the late road took place after 10 and before the next engagement of the original. All four optical roads emptied by 48. Require an answer in the first and third histories after a change of skin reaction has reached the port, and no answer in the other two histories.

| Family | Settings | Original `listen` | Earlier `early` | `compare` | `level` |
|---|---:|---:|---:|---:|---:|
| Original, all multiples of 8 from 8 to 256 | 32 | 0 | 1 | **29** | **29** |
| Launch energy changed | 18 | 0 | 0 | 0 | **6** |
| Fraction intercepted changed | 18 | 0 | 0 | 0 | 0 |
| Narrow entry | 3 | 0 | 0 | 0 | 0 |

* **Mesh.** Both new readings passed at every tested resolution from 32 through 256. Full power histories at 32, 64 and 128 informed the calibration. Eight more nominal meshes had earlier summaries. Of 21 entirely new resolutions, 20 passed. At 8 every lamp stayed silent. At 16 only the lamp with a permanent stop stayed silent. At 24 the later-only history also reported a press. The smallest absolute margin of a best eligible sample on the successful base grids was about $1.912\times10^{-6}$, on the late road at 56.
* **Launch energy.** Apply the factors 0.99, 0.999, 0.9999, 1.0001, 1.001 and 1.01 at 32, 64 and 128. Level recovered both changes of 0.01% on all three grids. At −0.1% all four histories passed the mark. At +0.1% only the fully guarded lamp did. The feature changes with the motion of the road even when the lamp knows its initial energy.
* **Tap.** Apply the same factors to the intercepted fraction of 0.25 at fixed dose. Increasing it to **0.250025** silenced the fully guarded lamp and made all three other lamps speak at all three resolutions. Both new readings made the same mistake. The changed tap takes energy away from subsequent flights and changes what the rotors count as a reference. These tests do not apportion the error between those two effects.
* **Narrow entrance.** The first pair spins, the second never starts. The source runs out of evidence [before the reaction can affect it](DUET.md#when-there-is-nothing-left-to-read). A real press still occurs.

A no in the scoring table requires the laboratory's view of a road exhausted of light. The recipient of the pipe never declares failure from a pause or an end of file. The table counts settings, including deliberate controls. It estimates no probability. The four preparations leave many other possible histories untested. We have supplied a lossless way to switch rotors, a perfectly coasting reference, a calibrated measurement interval and a free display at a fixed material port.

## One road at a time

In the [four-history experiment](../../research/aether-harp/examples/harp_split.rs) the bench watched both a guarded road and a bare one before installing the stops late. We asked whether the bench could repeat these controls without the other road or a timetable.

On a single strip wait until any pair moves past the clearance. At the first subsequent section when **all** pairs have returned to or below it, change the apparatus once. On the guarded road lift the extra springs. On the bare road fit them. In the second case the bench is watching an empty gap. This intervention and its memory belong to the laboratory. The expense of moving the parts is still outside the model. The lamp has access only to the usual port.

At 64 sites per unit these events occur at 686 and 728. The [test](../../research/aether-harp/src/main.rs) recovers all 64 intervention sections in [the nominal sweep](split.csv) this way. The [native process tests](../../research/aether-harp/tests/cli.rs) compare 1,016 illuminated samples on the three calibration grids with [the archived spin and power](duet_light.csv). The sender never reads the archive. This agreement is specific to the preparations tried.

~~~sh
h=target/release/harp
"$h" bench beam once 48 | "$h" listen
"$h" bench beam late 48 | "$h" listen
"$h" bench wheels once 24 | "$h" compare
"$h" bench wheels late 48 | "$h" compare
"$h" bench wheels once 24 | tail -n 1 | "$h" compare
~~~

Expect silence, `TOUCH`, `PRESS`, silence and `PRESS`. The old display reports the late spring. The new one reports the earlier press. At 64 the last illuminated sample through time 24 is section 1495. A fresh reader receives just four words in the final pipe. A `beam` sample instead has two words, spin and power.

## Reproduce the distinction

~~~sh
h=target/release/harp
"$h" wheels duet 23 64 | "$h" compare
"$h" wheels duet 24 64 | "$h" compare
"$h" wheels unguarded 48 64 | "$h" compare
"$h" wheels unguarded 48 16 | "$h" compare
"$h" wheels duet 24 64 | tail -n 1 | "$h" level
~~~

Expect silence, `PRESS`, silence, a false `PRESS` and `PRESS`. The last reader gets one sample. Each command prepares its own world. In these five commands the apparatus stays in its initial configuration. [The tables](TABLES.md) distinguish the first accepted sample from the one with the greatest margin. [The independent check](../../tools/harp/split.rs) uses the original optical records for the three calibration meshes.
