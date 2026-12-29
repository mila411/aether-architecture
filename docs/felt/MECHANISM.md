# A catch that does not test for silence

[Notebook](README.md) · [Protocol](PROTOCOL.md) · [State and update](../../research/aether-felt/src/lib.rs) · [Contact solve](../../research/aether-felt/src/contact.rs) · [Laboratory](../../research/aether-felt/src/bench.rs)

## What crosses the boundary

Regenerate the [Harp road](../harp/README.md) and [Witness histories](../witness/README.md). Use the open [Reprise](../reprise/README.md) shaft up to the first contact. Two unit masses exchange velocities. The moving hand at A starts with speed $V$ and kinetic energy $V^2/2$. We check this price at the strike. The upstream apparatus then drops out. This is a change of system boundary. Later light, the motion of the lamp and any later interaction with the striker are outside the experiment.

The nominal optical road uses 64 sections per unit time and four subdivisions per section. On the bare road contact occurs in tick 6654. It gives $V=5.769742740925417\times10^{-4}$ and $E_0=1.6644965648230771\times10^{-7}$. The new apparatus receives no later optical stroke. In some controls the laboratory supplies a separately priced packet already on a rail, or uses the opposite velocity. Packet-only and empty controls omit the stroke. No injection follows preparation.

The mechanical clock starts afresh at contact. Its interval is $h=1/(64q)$, even for a different optical mesh. In the main tables $q=4$. The apparatus knows $h$ through its material update. Only the bench counts ticks or calls a motion a mark. Its horizon is 64 time units. A check once per unit time can end a run at an exact static state.

## Strings and supports

~~~text
                 two spans                         one or two spans
   hand A ============================ hand B       shoe B ================= hand C
     |                                    |           |                        |
   shoe A                                 +--spring---+                      shoe C
~~~

Each hand and shoe has its own spring and dry contact with a fixed frame. Each hand is coupled to its shoe by a spring. The branch has no direct path from hand B. Every end in the diagram is permanently loaded. Travel is bounded by finite initial energy and the positive spring constants. There are no rigid travel stops.

A cell of a string of impedance $Z$ carries rightward and leftward velocity components $a,b$. Its energy is $hZ(a^2+b^2)$ and its signed transverse momentum is $hZ(a+b)$. A characteristic advances one cell each step. Speed is one. The mass per unit length and tension both have numerical value $Z$. At a join the incident components $a,b$ see the common velocity

$$
u_*=\frac{2(Z_l a+Z_r b)}{Z_l+Z_r}.
$$

The two departing components are $u_*-a,u_*-b$. This conserves energy and transverse momentum. A step from 8 to 0.25 returns $31/33$ of a velocity incident from the left when the other side is quiet. All ends sample the old rails before any advance. [String implementation](../../research/aether-felt/src/thread.rs)

A viscous contact of resistance $Z$ couples a line of impedance $Z$ to a body moving with new velocity $v$. The line force on the body is $Z(a-b)$. The resistance acts on $a+b-v$. Equating the two gives $b=v/2$. A stuck mass sends nothing even while it takes impulse and its contact dissipates heat. Slip heat per step is $hZ(a-b)^2$. On an unconnected degree of freedom the port impedance is zero.

## Two friction contacts

Write $x=(x_0,x_1)$ for the old hand and shoe coordinates and $u,v$ for the old and new velocities. The diagonal matrices $M,Z$ give masses and port impedances. The support and link stiffnesses give

$$
K=\begin{pmatrix} k_0+\kappa &-\kappa\\-\kappa&k_1+\kappa\end{pmatrix}.
$$

The contact rule is

$$
M(v-u)=h[Z(a-v/2)-K(x+hv/2)-F],\qquad x'=x+hv.
$$

Each $F_i$ belongs to $f_i\,\mathrm{Sign}(v_i)$. At zero velocity this is the entire interval $[-f_i,f_i]$. At nonzero velocity the friction magnitude equals the same limit. We assume ideal dry friction with equal breakaway and sliding limits. At rest the force can change without motion. There is no observation of that force inside the instrument.

The positive definite matrix $D=M+hZ/2+h^2K/2$ acts on $v$. With $p=Mu+h(Za-Kx)$ the update minimizes

$$
\tfrac12 v^T Dv-p^Tv+h\sum_i f_i|v_i|.
$$

The implementation tests each stationary face with the other coordinate solved by scalar shrinkage. If neither face works, the sign of the residual on each constrained face selects the direction of improvement away from it. Strict convexity then fixes both signs and one simultaneous two-dimensional solve gives $v$. No ordered pair of sequential impacts or tolerance for declaring a weak wave absent is used.

## What pays

For $E(x,u)=(u^TMu+x^TKx)/2$, take the inner product of the contact equation with $v$. With each port counted once,

$$
E(x',v)-E(x,u)
= h\sum_i Z_i(a_i^2-b_i^2)
- h\sum_i [f_i|v_i|+Z_i(a_i-b_i)^2]
-\tfrac12(v-u)^T M(v-u).
$$

The first term cancels the flux at the string. Dry and slip losses go to an external heat bath. **The final term is numerical loss** from the implicit velocity update. It is always debited separately. The frame takes the signed spring and dry contact impulses. Its displacement is zero. We hold the optical strike fixed during refinement. On `hold main` the numerical debit is 6.02%, 3.19% and 0.107% of launch energy for $q=2,4,128$.

In ordinary operation all outgoing components pass. A laboratory copy can replace only the departing branch component $b$ by $\alpha b$ with $|\alpha|\le1$. An external absorber takes $hZ(1-\alpha^2)b^2$ and signed impulse $hZ(1-\alpha)b$. The shoe sees the same load at emission. Later returns can differ. These copies use dates from the intact run. No date enters an ordinary contact. [Copy definitions](TRANSFER.md)

## Material values

The [source table](../../research/aether-felt/src/setups.rs) is authoritative. Entries in parentheses give hand and shoe, in that order. Friction entries multiply $10^{-5}$. All other columns are in simulation units.

| Instrument | Site | Mass | Stiffness to frame | Link | Friction |
|---|---|---|---|---:|---|
| plain, hold, echo | A | (1, 0.25) | (16, 8) | 16 | (4, 8) |
| plain | B | (1, 0.25) | (16, 8) | 16 | (10, 10) |
| hold, echo | B | (1, 0.25) | (4, 2) | 16 | (60, 15) |
| plain, hold, echo | C | (0.25, 0.125) | (2, 1) | 4 | (4, 4) |
| shed, pair, fork | A | (1, 0.25) | (0.4, 8) | 0.4 | (100, 50) |
| shed | B | (0.5, 0.5) | (8, 1) | 8 | (1, 1) |
| pair | B | (0.5, 0.5) | (8, 1) | 8 | (1, 9) |
| fork | B | (0.5, 0.5) | (8, 1) | 8 | (6.25, 4) |
| shed, pair | C | (0.03125, 0.125) | (0.0625, 0.25) | 0.125 | (3, 1) |
| fork | C | (0.03125, 0.125) | (0.0625, 0.25) | 0.125 | (1, 1) |

Lengths in this paragraph use sixteenths. The primary has lengths (21,21) and impedances (8,6.75) on plain, hold and echo. Shed, pair and fork use the same lengths with (8,8). The alternate plain paths keep (8,6.75) on (21,22) or (22,22), or use (8,24) on (21,8). The branch is 128 long with impedance 8, except for plain (2) and echo (first 1 at 8, remaining 127 at 0.25). The hand at A and both masses at B have an active line port. Only the hand at C has a port there.

## A static limit

Zero velocity in one sample is insufficient. A motionless pair can persist without incident waves exactly when both components of $Kx$ are inside their friction intervals. The whole system is certified fixed only when every pair satisfies this test, all six velocities are zero and all rail samples are zero. The reader checks actual cells. Tiny nonzero velocities fail.

The first row of $K^{-1}$ is positive. The largest possible magnitude of a statically held hand in zero incident field is

$$
x_{\max}=\frac{(k_1+\kappa)f_0+\kappa f_1}{k_0 k_1+\kappa(k_0+k_1)}.
$$

On shed the B limit is **0.2125 marks**. If this instrument settles it must lose any full mark at B. On pair the limit rises to 1.0125. These facts concern a loaded spring at rest. A stronger statement about a still-moving apparatus needs the [difference bound](RETENTION.md#before-the-last-return).
