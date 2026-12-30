# A signal before the reader has an answer

[Stylus](README.md) · [The two springs](index.html#twins) · [Change the distance](index.html#loads) · [Terminal](../../research/aether-stylus/src/wire.rs) · [Comparison](../../research/aether-stylus/src/relay.rs)

## Use the symmetry twice

In the [loaded calibration](RECOVERY.md), exchanging H and R and reversing all signs carries one preparation into the other. The foot and detector velocities reverse too. The old gap $x-y$ is even under that transformation. The midpoint $(x+y)/2$ is odd. Couple the second mass to that midpoint with **zero offset**. The spring and the dry contact respect the transformation. The receiver has a signed extension of its own. Reversing the whole apparatus reverses the interpretation of the signs.

The transmitter has $m_D=1/8$, $k_D=1/512$, $F_D=\theta/32$, $K=64$ and $c=21\theta/32$. It waits mechanically while the two original gaps fall below a mark. A centred contact on the earlier `listen` material had too much free travel to move this way. All components here start on the original energy budget.

The operation is to leave a strain of one sign or the other on a **separate free pair of masses**. No component asks whether a mark has appeared. Its meaning comes from the two preparations. It cannot identify an arbitrary disturbance.

## What leaves the reader

Let $w=v_D'-v_P'$. A balanced pair of strands presents opposite components $a,-a$ to the transmitter. A lossless differential terminal sends $b,-b$ where $b=w/2-a$. The impulse on D is $hZ(a-b)$ and P takes the opposite impulse. Their net work is

$$
hZ(a-b)w=2hZ(a^2-b^2).
$$

The momentum of the pair of emitted components sums to zero. Energy propagates in both. This identity couples the terminal directly into the simultaneous dry solve. The port adds $hZ/2$ to the detector's relative inertia and $2hZa$ to the right-hand side. The outgoing data can be computed only after that solve.

At the far end the two masses are each $2\mu$ with velocities $\pm v/2$. Their separation changes at speed $v$. A spring and a dry contact oppose that motion. The matched terminal sends $b=v/4$ on the positive strand. Its impulse on the relative coordinate is $hZ(a-b)$. The two contacts heat by $2hZ(a-b)^2$. For a rigid termination use $b=v/2-a$ with zero slip heat. A rigid end can reflect motion even while it sticks.

On the short line $\mu=1/512$, $k=1/16384$, $F=\theta/8192$, $Z=1/128$ per strand. The free relative separation and velocities start at zero. Each direction takes $32q$ steps. All contact forces are local. The paired geometry and perfectly balanced coupling are assumptions.

## A physical result

| Tick | At the transmitter and the far end |
|---:|---|
| 15 | The hand mark is lost in A. B keeps it. |
| 175 | The two identical gaps go blank. |
| 189 | First contact. A component leaves each reader. |
| 317 | First arrival at the two remote pairs. |
| 321 | The far springs begin moving. |
| 449 | The first response reaches the transmitters. |
| 621 | The local detector displacements reach opposite marks. |
| 747 | The remote springs reach opposite marks. |
| 2,048 | Both lines are empty and the dry limits hold at both ends. |

On A the hand ends at −0.41760 and the reader at −1.28627. The corresponding hand in B ends at +1.12483. The shared gap is +0.70723. The remote extensions are **−1.15858 and +1.15858**. The comparison checks every pair of samples, including the exchange of the two old spring coordinates. The [full short trace](strand.csv) lets a separate implementation reconstruct the causal delay and both ports.

Per copy the terminal takes a net $0.00151963\theta^2$. At rest the far spring holds $0.00004096\theta^2$. Its dry contact dissipates $0.00017463\theta^2$, its matched termination $0.00129887\theta^2$ and integration costs $0.00000516\theta^2$. The four terms add to the work received up to rounding. Absent the line the near reader would have travelled 1.32839 marks.

## What counts as a fixed answer?

A stuck rigid end reflects $-a$ and a stuck matched end emits zero. Take the maximum component magnitude on the two lines, $p$. The largest extra load is $2Zp$ at a rigid end and $Zp$ at a matched end. If the original loads fit, both speeds vanish relative to their supports and the remaining margins are positive, no later reflection can initiate slip. In the short case the wave energy also reaches zero. Only at that point and with positive margins does the program truncate the remaining steps.

The following readings and counts use $q=4$.

| Change on copy A | D at end | Far end | What failed or survived |
|---|---:|---:|---|
| No tip contact | +0.00021 | 0 | The foot alone sends a weak wave at 235. The matched interface heats while the far masses remain at rest. |
| No line | −1.32839 | 0 | The reader marks and the remote pair receives nothing. |
| Reverse the whole preparation | +1.28627 | +1.15858 | Both signs reverse. |
| Eight times the flight | −1.25043 | −0.70043 | Three entries, then a fixed blank. |
| Rigid far termination | −1.27832 | −1.26806 | Six entries by time 96. The future test does not certify this reading. |
| Sixteen times the impedance | −1.08326 | −1.01577 | Twenty-four entries before the final mark holds. |

The high-impedance load receives a full mark **before the transmitter has one** on every tested mesh. At $q=4$ the first remote entry is at 559 and the local one at 754. The wave left earlier still. Entry counts run 22, 24, 13, 8, 5, 4 and 4 from the coarsest to the finest mesh. At $q=2$ the remote spring holds a blank of −0.94584 marks.

The [load trials](transmission.csv) include a stronger preparation. Connect the short line to `give` and the hand still recovers. With impedance 8 and a one-way length of 128 cells at $q=1$ (two time units or 512 nominal steps), it stays below the positive mark through time 96 on all seven meshes. The gap recovers. This last comparison changes both impedance and flight time. It leaves energy travelling and says nothing about permanent failure.

An application waiting for one entry per hand movement could count twenty-four. A spring using only the final sign can still perform a comparison. Both effects come from the motion paid for by one reading.
