# A path with inertia

[Tether](README.md) · [Original design](PROTOCOL.md) · [Dynamics](../../research/aether-tether/src/lib.rs) · [Measurements](PATH.md)

## Which connection changed?

Keep the single optical launch of [Harp](../harp/DUET.md), the differential and hands of [Witness](../witness/POINTER.md), and [Reprise through the instant of impact](../reprise/MECHANISM.md). On the nominal road the lamp emits energy $D=1/4$ at speed 8 and absorbs a quarter of each returning input at its tap. The optical tap does not depend on the angles of the shafts. The CLI propagates the field anew. The larger bench can reuse the exact incoming energies.

At the lip or the roof the pointer exchanges velocity with a stationary unit striker on the **near** end of the string. The local impact is still ideal. The pointer keeps its spring energy and follows its guide back to a dissipative seat. The striker does not know which face hit it. Its angle is cyclic and neither contact can read it. Its velocity and the motion of the intervening string replace the direct impulse at the distant body.

One optical section lasts $1/n$. Divide it into $q$ mechanical intervals of length $h=1/(nq)$. Absorption precedes the first one. Resolve the strike inside an interval. The new striker velocity first acts on the string during the **next** interval. That staggering costs up to one mechanical step. The apparatus has no section number or event log.

## What moves between the ends

Take a transverse displacement $w$ on a taut span of density $\rho$ per unit length and tension $T$. Work in normalized units. The local equation and the wave impedance are

$$
\rho w_{tt}=T w_{xx},\qquad c=\sqrt{T/\rho},\qquad Z=\sqrt{T\rho}.
$$

A cell of length $ch$ has mass $Zh$. With rightward and leftward velocity components $a,b$,

$$
w_t=a+b,\qquad c w_x=b-a,\qquad
E_{\rm cell}=Zh(a^2+b^2),\qquad P_{\rm cell}=Zh(a+b).
$$

The two contributions to the energy are kinetic and elastic. The code stores both characteristics, equivalently velocity and strain. It carries no absolute transverse origin. The end mounts fix a common sign. A rigid transverse offset of the intervening string has no energy in this model.

The [line](../../research/aether-tether/src/line.rs) advances each characteristic by one cell without interpolation. It reads the two boundaries and both sides of the join before replacing the old samples. Circular storage implements translation. A length must occupy a positive integer number of cells. A finer step at fixed material properties increases their number. The line has a fixed topology and a common integration step.

For incident velocities $a_1,a_2$ arriving at the join, continuity of velocity and balance of transverse force give

$$
s=\frac{2(Z_1a_1+Z_2a_2)}{Z_1+Z_2},
\qquad b_i=s-a_i.
$$

The weighted differences $\sum Z_i(b_i^2-a_i^2)$ and $\sum Z_i(b_i-a_i)$ vanish. An incident wave from the left alone gives $b_1/a_1=(Z_1-Z_2)/(Z_1+Z_2)$. With equal impedances the implementation just exchanges samples, leaving an empty return exactly empty. The nominal spans have lengths $21/16$ and $1/2$, speed 1 and impedances 8 and 24. Their masses are 10.5 and 12. The distant load has mass 1.

## What an end can spend

Use $a$ for a wave *arriving* at an end and $b$ for the wave leaving that end. The string delivers impulse $hZ(a-b)$ and work $hZ(a^2-b^2)$. A restrained tip returns $-a$, a free tip returns $a$, and a matched sink returns zero. The sink takes energy $hZa^2$. The restrained tip transmits impulse to its support even when it takes no work.

The moving end is a [mass and spring](../../research/aether-tether/src/end.rs) with displacement $y$, velocity $u$, mass $M$ and stiffness $k$. A viscous joint of resistance $G$ exerts force $G(a+b-s)$ on the mass at mean velocity $s$. Equate this with $Z(a-b)$, use $g=G/(G+Z)$, and integrate the spring force at mean displacement.

$$
\begin{aligned}
s &= \frac{2Mu+h(2gZa-ky)}{2M+hgZ+kh^2/2},\\
y' &= y+hs,\qquad u'=2s-u,\\
b &= (1-2g)a+gs,\\
Q_{\rm slip} &= hZg(1-g)(2a-s)^2 .
\end{aligned}
$$

Consequently the increase in $Mu^2/2+ky^2/2$ plus slip heat equals the work delivered. When $g=1/2$ only motion of the mass emits. Pin the mass at the same joint and it emits $(1-2g)a$ with all remaining input converted to heat. Changing $Z$ at constant $g$ changes the physical resistance. The `drag` and `short` controls instead retain $G=24$.

When the mass freely crosses natural length with no incoming wave in that interval, the seat catches it. Resolve the first crossing at $\delta\le h$ by bisection of the same discrete update. Transfer the remaining kinetic energy to heat and its momentum to the support. Return the cell average $b\delta/h$ of the partial pulse and book the missing variance as $Z\delta(1-\delta/h)b^2$. At a mere turning point the mass retains its deformation. During incident motion the seat does not engage. This explicit sensitivity to *exact* silence is a major assumption. The `ring` control removes the catch.

At the near end the unit striker follows the same update with $k=0,g=1$. The brake then removes an impulse $I$ of the sign of the new velocity $v$, with magnitude $\min(|v|,0.0015h)$. It produces heat $I(v-I/2)$. When the striker is spent, the tip reflects at a fixed support until a ready pointer meets nonzero incoming motion. The pointer then takes the end with $M=1,k=0.4,g=1$ and no catch. It remains on that guide until it reaches exact zero in both coordinates. The return does not hit a second face. While it is engaged, later absorption can still change the lamp but cannot drive this pointer. The [arm](../../research/aether-reprise/src/arm.rs) and the guide are supplied.

## Costs and remaining privileges

At each step the instrument checks the join, both ends, nonnegative loss and the local energy residual. At the horizon it sums the cells independently and compares the result with integrated flux. With axial lamp momentum $P$, shaft speeds $R,T_s$ and cumulative external heat $Q$, the loaded instrument satisfies

$$
P^2/16+R^2+T_s^2+E_{\rm hands}+E_{\rm pointer}
+v_{\rm drum}^2/2+E_{\rm line}+E_{\rm far}+Q
=D^2/1024+\sum E_{\rm tap}.
$$

The laboratory also charges any state removed from a copy. Fixed supports take impulse. There is no claim of three-dimensional momentum conservation for a free mounting. Heat cannot reenter the motion here. Neither geometry, a first pulse nor a clock emerges in this construction. The [separate wave reader](../../tools/tether/fields.rs) recovers the movement of the pointer and the recipient from the archived waves without calling the solver.
