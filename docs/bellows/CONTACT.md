# Three bodies in one compression

[Bellows](README.md) · [Try the serial control](index.html#contact) · [Forces](../../research/aether-bellows/src/anvil.rs) · [Mechanical controls](../../research/aether-bellows/src/trio.rs)

## A collision with no first pair

Put three masses of 1, 2 and 1 at first touch on a line, moving at $+1,0,-1$. Use contact displacements $x=s-h$ at the back and $y=h-d$ at the front. The coordinates measure surface offsets. Positive displacements mean compression. The back and front springs have stiffnesses $K$ and 128. A [passive load](MEDIUM.md#paying-for-work) at the front has depth $3/32$ and drag 512.

The instantaneous force vector on the three moving bodies is

$$
(-A,A-B,B),\qquad A=K[x]_+,\quad B=128[y]_++D(y,\dot y).
$$

When $K=128$, symmetry holds the centre still. Both compressions follow $\sin(\sqrt{128}\,t)/\sqrt{128}$ through $t=\pi/\sqrt{128}$. The maximum $0.0883883$ is short of $0.09375$, so the load stays idle and the final velocities are $(-1,0,1)$. No pair gets priority.

For the [serial control](serial.csv), admit one isolated pair, let it separate, throw away the gaps and admit the next closing pair. The third body coasts on a separate rail. This changes the physical problem deliberately. The same springs and load give three different outcomes.

| Rule | Back velocity | Centre velocity | Front velocity | Work |
|---|---:|---:|---:|---:|
| Both together | −1 | 0 | 1 | 0 |
| Back, front, back | −0.452781 | −0.363195 | 1.179172 | 0.0703602 |
| Front, back, front | −1.222222 | 0.370370 | 0.481481 | 0 |

With the load removed the back-first answer is $(-13,-10,33)/27$. The front-first answer is its reflection. Energy and momentum balance in all three calculations. A conservation test alone cannot tell which contact model we ran.

## When the rear spring is harder

With the same three bodies and an unchanged approach, $K=256$ reaches $y=0.101581$ and delivers 0.00399028 to the front. The centre need not choose a winning side. The two spring forces differ. [trio.csv](trio.csv) varies $K$ and opens a small gap on either side before impact. The cases with gaps $\pm10^{-6}$ tend toward the symmetric control at $K=128$. The finite equations have continuous forces even as the order of first touch changes.

An independent calculation predicts the onset. While both springs are engaged and the load is still out of reach,

$$
\begin{pmatrix}\ddot x\\ \ddot y\end{pmatrix}
=-
\begin{pmatrix}3K/2&-64\\-K/2&192\end{pmatrix}
\begin{pmatrix}x\\y\end{pmatrix}.
$$

Both displacements start at zero and both rates at one. Let $\lambda_-<\lambda_+$ be the eigenvalues of the positive-stiffness matrix and $a=(\lambda_+-192+K/2)/(\lambda_+-\lambda_-)$. Then

$$
y(t)=a\frac{\sin(\sqrt{\lambda_-}t)}{\sqrt{\lambda_-}}
 +(1-a)\frac{\sin(\sqrt{\lambda_+}t)}{\sqrt{\lambda_+}}.
$$

Locate the first maximum near $t=0.14377$ and bracket its crossing of $3/32$ in $171<K<172$. The estimated stiffness is **171.5256644**. This is the onset of first reach in this fixture. Exact tangency at zero closing speed costs no work. At 171 the loaded numerical trial delivers zero. At 172 it delivers $1.49891\times10^{-8}$. [onset.csv](onset.csv) keeps three resolutions and the samples 0.01 and 0.05 to each side of the estimated boundary. No global monotonicity claim follows.

## The returning hammer

For [Keel's fourth lap](../keel/CIRCUIT.md) take seat mass 2, hammer mass $1/8$, die mass $1/2$, free mirror mass 1 and $c=4$. The preload is $P=1/8$. With $q=h-s$ the new rear force on the hammer is

$$
A=[P-Kq]_+-P-q-\dot q.
$$

The compressed seat just balances the preload at $q=0$. For $Kq<P$ its combined elastic potential is $(K+1)q^2/2$. Elsewhere it is $Pq+q^2/2-P^2/(2K)$. Both branches meet with the same slope. This keeps a previously seated hammer in equilibrium without a stop impulse. Differential radiation removes $\dot q^2$ at matched ports. The front force still uses $y=h-d$. The new reference load has depth $9/2048$ and drag 4096. The old useful impact heat and this output are different observables.

## Three starting sections

**At contact.** [The preparation](../../research/aether-bellows/controls/keel.rs) runs Keel for three laps, checks its refusal on the fourth, follows the old reseating and coasts to the die. At this section the seat and hammer move together. Both are free to move during the ensuing contact.

| Initial span | Time of reseating | Time of remote turn | Time of contact | Relative kinetic energy | Earliest possible next incidence |
|---|---:|---:|---:|---:|---:|
| 111/64 | 0.577922 | 1.135358 | 1.717040 | 0.001138256 | +0.685533 |
| 112/64 | 0.577471 | 1.148416 | 1.063197 | 0.001602157 | +1.333217 |

Times start at the third return. At the longer span the ray is still heading out when all three bodies touch. [sections.csv](sections.csv) projects its future Keel return backwards to compute the remaining path. Write $U$ for three-body centre velocity and $E_r$ for energy in that frame. Up to the next optical incidence, passivity gives $v_H\ge U-\sqrt{2E_r/m_H}$. Divide the projected gap by $c-U+\sqrt{2E_r/m_H}$ for a lower bound on the wait. A cut 0.5 after first touch isolates the three-body motion for both preparations.

Reaching the recess requires at least $64(9/2048)^2=0.001235962$. The shorter preparation cannot afford it before any further input. The longer can, but reaching it also depends on how quickly the seat reacts.

| Span | Rear stiffness | Peak compression | Time on both contacts | Work |
|---|---:|---:|---:|---:|
| 111/64 | 4096 | 0.00415144 | 0.179151 | 0 |
| 112/64 | 256 | 0.00395194 | 0.211201 | 0 |
| 112/64 | 1024 | 0.00473175 | 0.185841 | 4.56634e−6 |
| 112/64 | 4096 | 0.00490408 | 0.178309 | 1.13339e−5 |

The depth was chosen after the [pilot](PROTOCOL.md). [seated.csv](seated.csv) varies the depth, drag, seat stiffness and step. At zero depth even a shallow hit can transfer energy. With no drag no hit pays this load.

**After the third reflection.** Instead of keeping the old landing, switch to compliant mechanics as soon as the third return has left the hammer. Set $K=4096$. The remaining seat oscillation changes what the die receives. At 112/64 and the reference depth the die stays in contact from 1.058603 to 1.242647. Positive power runs from 1.128453 to 1.141374 and from 1.155720 to 1.165367. The load remains engaged between them. It is the sign of closing speed that changes. Opening the remote port preserves the effect. The next light cannot be its cause.

Change only the depth in the [open control](engage.csv). In every row below the striker touches the die just once.

| Depth in 1/8192 | Engagements | Positive power intervals | First work | Second work |
|---:|---:|---:|---:|---:|
| 36 | 1 | 2 | 1.98647e−5 | 5.13422e−7 |
| 38 | 1 | 2 | 4.38504e−6 | 2.93085e−7 |
| 39 | 2 | 2 | 9.90832e−7 | 3.33469e−8 |
| 40 | 1 | 1 | 1.03982e−8 | — |
| 41 | 0 | 0 | — | — |

At 39 the load actually opens at 1.151876 and closes again at 1.160437 while the striker is still on the die. Neither the number of contacts nor the number of engagements defines a unique count of completed jobs.

**From the original emission.** Rebuild the entire forward experiment with a finite reflector at each end. Supply initial ray energy 0.72 and recoil the hammer. The source cost is 0.8496. Every turn and strike after that emission has duration. In [circuit.csv](circuit.csv) at the cut $t=10$, both spans give the following counts.

| Optical force $F$ | Die contacts | Power intervals |
|---:|---:|---:|
| 0.125, 0.5 or 1 | 1 | 1 |
| 2 | 2 | 2 |
| 4 | 2 | 1 |

For $F=2$ and 111/64, the [fourth return](flight.csv) leaves the hammer at 8.184002. The [second output](intervals.csv) starts at 9.560557 and carries $4.55855\times10^{-6}$. Opening the far end leaves just the first output through 10. At $F=0.5$ the cut catches the third return inside the hammer. Its exit is left missing in the table. These counts have a horizon. The closed apparatus can still contain light.

The three starting sections answer different questions. The hard preparation reaches a state whose continuation Keel could not define. Starting earlier changes the state that reaches the same place. No compliant run supplies a unique continuation independent of the material or the earlier history.

## Waiting past ten

The first run stopped at 10. That choice hid late work. [The extension](horizon.csv) repeats the closed experiments from their original states through 24 and 48 with 32,768 steps per unit or finer. A later horizon alone can never certify that a job will not recur.

A sufficient condition for the die to have escaped uses both balances. Let $M=2+1/8$ be the mass of the pair, $m=1/2$ the die mass, $R=1$ the mirror mass, $V$ the pair centre speed, $u$ the die speed and $P_0$ total momentum. Let $T$ be all remaining energy including the ray and elastic stores. Up to any further contact, $u$ and $P_0$ are constant and $T$ cannot increase.

Choose $\xi=((M+m)u-P_0)/R$. For $0\le\xi\le c$, a ray of momentum $p$ obeys $H\ge-\xi p$. For mirror momentum $p_R$, completing the square gives $p_R^2/(2R)\ge-\xi p_R-R\xi^2/2$. If $V\ge u\ge0$, momentum balance gives

$$
T\ge T_{\rm catch}=\tfrac12(M+m)u^2+\tfrac12R\xi^2.
$$

Thus $T<T_{\rm catch}$ rules out even matching the die's speed with the centre. The hammer can still extend. Since the seat potential is at least $q^2/2$ for $q\ge0$, a present gap greater than $(2/M)\sqrt{2T}$ from **pair centre** to die makes even this reach insufficient. The gap can only increase. This proof allows the ray to keep reflecting. No further launch or outside push is admitted.

At 24 only 14 of the 20 closed trials pass both inequalities. At 48 all 20 do. The smallest observed energy margin $T_{\rm catch}-T$ is 0.0477674 and the smallest gap margin is 0.322194. The two minima need not come from the same row. These are numerical states tested against a sufficient inequality. The time integration has no interval enclosure.

| From launch | Second output begins, span 111/64 | Second output begins, span 112/64 | Further contact excluded by 48 |
|---|---:|---:|---|
| $F=0.125$ | 36.219597 | 36.257202 | yes |
| $F=0.5$ | 13.465394 | 13.506894 | yes |
| $F=1$ | 10.676248 | 10.730380 | yes |
| $F=2$ | 9.560557 | 9.619960 | yes |
| $F=4$ | none | none | yes |

Both $F=4$ runs have **two die contacts and only one output**. With the weaker turns there are two of each. Starting immediately after Keel's third reflection gives one contact in each of ten trials. It carries no output at 111/64 and two power intervals at 112/64. The old preparation changes what happens even after the horizon question has been settled.

Run `bellows orbit 1.734375 1 10`, then replace the last argument by `24` or `48`. The command uses the longer run’s 32,768 steps per unit before event subdivision at every cut. Each `power_start` gives the onset of a positive interval at the load. These are laboratory readings. The printed flag `no_more_contact=false` means the inequality could not decide. It never promises another encounter.
