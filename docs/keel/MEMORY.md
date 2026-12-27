# A moving seat in a dark guide

[Keel](README.md) · [Twins](index.html#twins) · [Probe](index.html#probe) · [Pulse](index.html#pulse) · [State and contacts](../../research/aether-keel/src/mechanics.rs)

## What changed after Toll

[Toll's two histories](../toll/TWINS.md) still run. Their closed optical records match for 16,384 strips at 128 strips per unit. They disagree on the ordinal of a later blow. Here are four experiments at that resolution. [Control rows](control.csv) preserve the different lengths of observation.

| Die and exit | Cut | Unequal strips | Blows A / B | Pair velocity A / B |
|---|---:|---:|---:|---:|
| Original Toll, far load 31 | 128 | 0 | 2 / 1 | 0 / 0 |
| Original Toll, far dump | 128 | 0 | 1 / 0 | 0 / 0 |
| Rigid die carried on a free seat, matched exits | 1/64 | 0 | 1 / 0 | 0 / 0 |
| Separate free die, matched exits | 1/64 | 0 | 1 / 0 | −0.370155 / 0 |

A moving seat alone does not guarantee a record. If it carries its own die, the stop is at a fixed relative extension and the impulse stays inside the pair. We include the die in the seat mass and use Toll's relative contact law with the reduced mass. With a separate die, two bodies can leave in opposite directions. Total momentum can remain zero throughout.

The carried control above preserves the original reduced mass. A [second weld](weld.csv) uses exactly the free apparatus's three masses. Joining the die to the seat increases the reduced mass to $3/160$. Keep the same initial energy by choosing relative speed $\pm 4\sqrt{(1/64)/(3/160)}$, about $\pm3.651484$. A delivers 0.062868027 of work and B none. The two strips agree at 128. The seated pair finishes at zero velocity in both runs. The weld removes the independent recoil that a later ray could have read.

The free apparatus opens both signed ports into matched loads. It has **two** strips at 128 during the exposure. The longer closed Toll record belongs to the control. We add a separate pressure-carrying ray for ranging. A relative port sees no uniform translation. An axial ray can see it. The distinction between these couplings is a constitutive assumption.

## Three bodies and two ports

Write $m$ for hammer mass, $B$ for seat mass, $M$ for die mass, $T=m+B$, $\beta=B/T$ and $\mu=mB/T$. At pair center $C$ with speed $V$, the hammer and seat positions are

$$
H=C+\beta q, \qquad S=C-(1-\beta)q.
$$

Here $q \ge 0$ is spring extension, $u=\dot q$, $D$ is the position of the free die and $U$ its velocity. Between impacts, $C$ and $D$ coast. The front input $a$ is constant on an optical strip, the side input is zero, and the second coupling is $g$. The two differential forces are equal and opposite.

$$
\mu \dot u=2a-(1+g^2)u-F-kq,\qquad
b=u-a,\qquad s=gu .
$$

The left side of the energy accounting is $a^2-b^2-s^2=2au-(1+g^2)u^2$. This is exactly the derivative of $\mu u^2/2+Fq+kq^2/2$ on a free arc. A strip of width $h$ transmits means using $\bar u=\Delta q/h$. Its unresolved outgoing energy is

$$
(1+g^2)\left(\int_0^h u^2\,dt-h\bar u^2\right).
$$

We charge it to a matched load. A reader with access to the load has more information than the optical reader. These are internal, differential wave ports with zero net axial thrust. The [axial law](FLIGHT.md) carries momentum explicitly.

At a closing die contact, $w=V+\beta u-U>0$. An impulse $J=mMw/(m+M)$ goes from hammer to die. The useful loss is $Jw/2$. Update $V$ by $-J/T$, $u$ by $-J/m$ and $U$ by $J/M$. At a seat landing, set $q=u=0$ and release $\mu u_{\rm before}^2/2$ as heat. The pair velocity survives a seat landing. With no outward force the seated bodies coast together. No state records a contact number.

## Two histories

Start with $m=1/48$, $B=1/16$, $M=1/8$, $S=0$, $H=3/512$, $D=1/128$, $u=\pm4$ and $V=U=0$. This makes $\mu=1/64$ and $\beta=3/4$. Use $F=1/8$, $k=1$, $g=2$, and $a=-8$ for 1/64. Both histories start with energy 0.125749588013 and zero total momentum. Each receives exactly one more energy unit.

| At 128 strips per unit | Toward A | Away B |
|---|---:|---:|
| First die contact | 0.000836329 | absent |
| Seat landing | 0.006799486 | 0.001526570 |
| Work | 0.026641728 | 0 |
| Seat heat | 0.053845767 | 0.106993729 |
| Outgoing means | 0.928222656 | 0.928222656 |
| Unresolved variation | 0.107524535 | 0.090533203 |
| Kinetic energy left | 0.009514903 | 0 |
| Pair velocity | −0.370154832 | 0 |
| Die velocity | +0.246769888 | 0 |

Both first strips finish with $\bar u=-3/4$. The complete incident and outgoing sequences $(a,0,b,s)$ are `−8 0 7.25 −1.5` and `−8 0 8 0`. The reader sees them bit for bit. At 256 strips per unit two strips differ. At **every tested resolution** the open apparatus has no light left in flight once the exposure ends. Equal old samples, an empty road and equal past work are separate propositions. See [all initial states and balances](dark.csv) and [the actual strips](strips.csv).

## A paid question

After another 0.5 time units, a mass of 1/2 initially resting at −1 sends $E=1/4096$ towards the hammer at $c=8$. It recoils at launch and absorbs the return at its moving position. It pays 0.000244141556 including recoil. A reflected ray changes the hammer velocity even if it never causes a blow.

| Prior preparation | Prior blows | Returned energy | Round trip |
|---|---:|---:|---:|
| Toward | 1 | 0.000267726116 | 0.193764520 |
| Away | 0 | 0.000244051251 | 0.250368121 |
| Drift | 0 | 0.000267726116 | 0.193690549 |
| Aligned | 0 | 0.000267726116 | 0.193764520 |

The first two returns differ by about 9.70% of the weaker return. In A the pair slows to −0.369387032. Outgoing energy can exceed the lamp input because the hammer loses kinetic energy. In B the question itself sets an initially resting pair in motion.

For this right-going ray the [reflection equation](FLIGHT.md#what-one-ray-costs) predicts a gain exactly when $v_H<-E/(mc)$. One way to check is to substitute the impulse $2E/c$ that would leave the ray energy unchanged. With $m=1/48$ the required approach speed is $6E$. The hit in A still happened when the probe energy increases to 1/16, yet the weak-probe rule now fails. Changing the seat mass at fixed reduced mass changes the motion too. For $M=1/8$ the gain ratio falls below one between the tested $B=16$ and $B=128$. The [mass sweep](masses.csv) also includes light seats where the optical samples already disagree.

[Absolute rounding](precision.csv) to steps of $2^{-b}$ merges the weak returns at $b=14$. At $b=15$, A rounds to 9 and B to 8 units. Timing is a separate channel. In [probe.csv](probe.csv) a long enough wait allows a moving endpoint to exhaust the free interval. There is no automatic wraparound.

## An inverse preparation

Can a miss produce the same response while keeping **both** budgets? Use A's outgoing pair and die velocities $V_*,U_*$ as initial velocities for another rig. Give it the negative initial relative speed

$$
u_0=-\sqrt{16-\frac{T V_*^2+M U_*^2}{\mu}}=-3.844748685\ldots .
$$

The initial momentum is again zero. This **Drift** trial starts at the original positions and trades relative energy for bulk motion. The die is never struck. The full weak pulse energy agrees with A. Their different distances leave different trip times.

One further change removes that clue. Let $\tau$ be A's first hit time. Set $C'_0=C_0-V_*\tau$ and $D'_0=D_0-U_*\tau$. This **Aligned** trial starts with a slightly different geometry. Once A has struck and both pairs have seated, the straight lines of their centers and dies coincide in exact arithmetic. At the end of the first exposure the computed centers differed by one binary64 step on the reference machine. After coasting for 0.5 the two computed rigs agreed exactly. The inaccessible losses differ. Neither the losses nor the retrospective construction is fed back to the equations.

This is an inverse design using measured values from A. It demonstrates ambiguity when preparation is unknown. The restricted pair A and B remains distinguishable by this question. The [state tests](../../research/aether-keel/tests/physics.rs) separate the two claims.

## The unlit encounter

A separate branch gives the far body mass 1/64 and an elastic face on the hammer rail. Place it at −1 as the exposure ends and set incident energy to zero. The seat and die move on separate rails. Only the hammer contacts this face. The pair is seated, the die is separating, and the first encounter time follows from distance divided by closing speed. No laboratory alarm initiates a flash.

In A contact occurs at 2.690740902 after exposure. The elastic impulse $2mR(v_R-V)/(m+R)=0.006609908$ excites relative motion. The end leaves at −0.423034093 and the pair at −0.290835939. The hammer lands at 2.733371674. The wave ports receive **0.000781547073** energy, and the landing receives 0.000004888765. B has zero closing speed. It stays dark. The drift and aligned misses also radiate on contact.

| Strips per unit | End position | Nonzero strips | Visible energy | Unresolved energy |
|---:|---:|---:|---:|---:|
| 16 | −1 | 0 | 0 | 0.000781547073 |
| 16 | −1.018 | 2 | 0.000094204170 | 0.000687342903 |
| 128 | −1 | 6 | 0.000408526480 | 0.000373020594 |
| 4,096 | −1 | 175 | 0.000757992707 | 0.000023554366 |

The first pulse fits wholly inside one coarse bin. Moving the end changes which bins straddle the motion. The exact radiated energy stays the same. The apparatus can turn a hidden motion into light without a new lamp, given a mechanical coupling. Coasting in isolation supplies no such mechanism. See the [release law](../../research/aether-keel/src/release.rs), [accounting](release.csv) and [waveforms](wave.csv).
