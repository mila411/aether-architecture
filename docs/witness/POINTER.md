# A comparison paid in rotation

[Witness](README.md) · [First plan](PROTOCOL.md) · [Two throws at 64](CALIBRATION.md) · [Local force law](../../research/aether-witness/src/pointer.rs)

## What there is to read

Start [Harp's two roads](../harp/DUET.md) with dose $D=1/4$, speed $c=8$, lamp mass 8 and a tap of 1/4. The spring of interest adds stiffness only beyond $q=0.024$. Its early compression is the operation. The first drive leaves motion in the recipient. Disconnect it after that drive or replace the moving pairs, and the maximum excursion through time 10 and the free amplitudes at the cut both fall short. These controls run again in [the generator](../../research/aether-witness/examples/witness_roads.rs).

Use four histories. The lab lifts or fits the extra springs only when slack. Both changes conserve the position, momentum and energy of the strip. In the late case the bench watches the empty gap. The observer has no access to either intervention. Its lamp fires once.

Let $e$ be the share taken from an arriving plane. The lamp starts with $P=-D/8$ and two balanced pairs of unit-inertia rotors. Each pair rotates in opposite senses with common speed $R$ or $T$, so its energy is the squared speed. Use [Harp's existing clutch](../../research/aether-harp/src/split.rs) on the **current loaded shafts**.

$$
P'=P+e/8,\qquad \delta=e-(P'^2-P^2)/16.
$$

For $e>0$ put $\delta$ into $T^2$ if $T>0$ or if $R\ge0.32$ and $ne\le10^{-6}$. Otherwise put it into $R^2$. A depleted shaft loses its hold on the selection. This ideal selection remains a supplied part. The optical coupling takes a fixed fraction on each transit. No rotor state is used to steer the remaining light.

## The pointer

Use relative motion $(x,v)$ of two opposed moving parts of mass $2m$ each, with speeds $\pm v/2$. They have energy $mv^2/2$ together. A spring of stiffness $k$ stores $kx^2/2$. The axes are balanced internally. The transmission is an ideal local velocity coupling with a reciprocal force. No angular momentum is imported to drive a pointer. The mounting and stop geometry are given.

Take $N$ identical pointers in a symmetric linkage with a common stroke. From the seat at $x=0$ to the lip at $s$, use

$$
m\dot v=bT-aR-kx,\qquad
2\dot R=Na v,\qquad 2\dot T=-Nb v,\qquad \dot x=v.
$$

At the seat a nonpositive drive holds the pointer without doing work. At release the pointer disconnects. Set $m=1$, $k=0.4$, $a=0.45$, $b=1$ and $s=0.01$. The stop above the lip is at $H=0.03652916731650427$. With no second incident plane during a small travel $d=x'-x$, the shafts change by $Na d/2$ and $-Nb d/2$. The work per pointer is exactly

$$
\Delta E=(bT-aR)d-\frac N4(a^2+b^2)d^2.
$$

The second term is the cost of changing what the instrument measures. Differentiating the total $R^2+T^2+N(mv^2+kx^2)/2$ gives zero between absorptions and stops. A negative payment from an individual shaft means it gained motion. For `once` at 64 the measuring pair pays 0.0017278680, the reference takes back 0.0014610454 and the pointer leaves with 0.0002668227.

The implementation advances the linear oscillator about its instantaneous equilibrium. While in mesh its effective stiffness is $k+N(a^2+b^2)/2$. The mechanical step follows absorption. Split the arc at a turn before looking for a contact. Resolve the first crossing inside the step and use its remaining duration on the free arc. In free flight a tie in energy with the roof puts the pointer there with zero speed. A [binary-exact test](../../research/aether-witness/tests/grazing.rs) also checks the heights immediately above and below that tie.

If the roof catches the pointer, the strike dissipates $E-kH^2/2$. If the pointer falls to the lip, the strike dissipates $E-ks^2/2$. The caught body keeps the other part as strain. Only a positive impact produces a word on the pipe. A disconnected pointer has no throw and no margin. The coarse geometry, gap, constraints, damping and wire are hypotheses of this model.

## What changed at the source

The four preparations below use 64 sites per unit. Times are section numbers. The integration step is $1/64$. The score of an observer uses no section number. All four pointers leave their seats at 1479 and pass the lip in 1536. The light first carries a distinction at 1458.

| Early stop history | First compression | Throw energy | Impact section | Catch | Impact heat |
|---|---:|---:|---:|---|---:|
| Throughout | 600 | 0.00026657370 | 1797 | Lip | 0.00024657370 |
| Lifted at 686 | 600 | 0.00026682266 | 1797 | Lip | 0.00024682266 |
| Fitted at 728 | 1049 | 0.00026692937 | 1665 | Roof | 0.00000005335 |
| Bare | None | 0.00026704246 | 1664 | Roof | 0.00000016645 |

[Harp's free display](../harp/SPLIT.md) reported the two earlier compressions at 1495. The paid pointer reaches its lower stop 302 sections later. Its maximum height in the lifted case is $3.651535\times10^{-6}$ short of the roof. The impact on the later road lies between two samples. The [room](index.html#flight) places that point using the recorded offset. An observer that simply takes the greatest sampled displacement could miss it.

## Two reports, one source

* **Two full pointers.** When $N=2$ the same travel changes both shafts twice as far. On `once` each leaves with about 0.00023678244. All four histories return to the lip. The two contacts on the bare road produce two false reports. These simultaneous readers are the symmetric solution of a single linkage. We supply no statistical independence or communication between readers.
* **Half each.** Halve $a,b,k,m$ per pointer. The same displacement now puts the original reaction into each shaft. Divide the pointer equation by one half to recover the old trajectory. Each report has half the single-pointer energy. All four stop identities, total payment and landing sections match the single pointer in every preparation.
* **Continuous load change.** Multiply the four coefficients of one pointer by the same scale. This preserves the free frequency. Around unit scale on the 64 mesh, the lifted and fitted histories change stop near 0.998224 and 1.001776. The bare history switches near 1.005541. The [brackets](bounds.csv) come from 42 bisections between 0.5 and 2. The [local scan](sharing.csv) covers 129 scales. These are numerical crossings. We have no global uniqueness proof.
* **Restored shafts.** A deliberately invalid control restores the two pre-contact speeds after every mechanical interval. It retains the within-step reaction. The missing payment equals the pointer's accumulated heat plus its remaining mechanical energy. In the 64 lifted trial this is about 0.000296124 and the pointer hits the roof. An apparently small accounting choice reverses the answer.
* **Disconnected.** Set both couplings to zero. Even with changed optical input no pointer moves. In a different control, narrow the entrance to 0.012 with edge 0.002. A press occurs, but the light leaves before the change can reach the lamp. All four optical boundaries agree. Neither control entitles a waiting client to infer absence.

The [votes](votes.csv) also test moving before absorption and halving or doubling the mass alone. Moving first shifts the impacts by a section while leaving the nominal score at 3 of 32. Changing mass alone costs all three successes. A detector can miss the past even if the throws retain their ordering. [The next instrument](CARRIAGE.md) pays to move the roof.
