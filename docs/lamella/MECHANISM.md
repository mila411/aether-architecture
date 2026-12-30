# The support can yield

[Lamella](README.md) · [Before the measurements](PROTOCOL.md) · [Contact](../../research/aether-lamella/src/lib.rs) · [Projection](../../research/aether-lamella/src/return_map.rs) · [Receiver](BRIDGE.md)

## What moves

Start from [the three level roads](../stylus/RING.md) with the same simultaneous strikes. The original hand and ruler on C start in identical states, have identical parameters, experience the same foot acceleration and each take half the tip impulse. By exchange symmetry and uniqueness they stay equal. Replace these two by their common coordinate X with twice their individual mass, stiffness and dry limit. Their old gap is identically zero. The reduction would fail for unequal indicators.

Cut a fraction of the detector mass out as a moving contact layer S. D is the remaining detector core and P the remaining foot. No mass is taken away from the hand or added to the detector. All four bodies start at rest. Define the three stretches
$$
y=(x,d,s)=(X-P,D-P,S-P).
$$
On the main material, row 3327 of [the old grid](../stylus/level.csv), $m_X=1/16$, $m_D+m_S=6/256$ and $m_P=1/128$. The springs to P have $k_x=1/8$, $k_d=1/2$. A spring of stiffness $B$ and a viscous element of coefficient $\eta$ bind D to S. The two jaws have common stiffness $K=32$ and free play $c=\theta/4$ in each direction. Both the limit on X and the default limit on S are $1.5\theta$, with $\theta=10^{-5}$. These are dimensionless experiments.

The ordinary spring and jaw energies are
$$
U=\tfrac12[k_xx^2+k_dd^2+B(d-s)^2],\qquad
V(r)=\tfrac K2 (r-\operatorname{clamp}(r,-c,c))^2,\quad r=x-d.
$$

## A contact that can strain

Take the tangential displacement of S against P as the sum of an elastic displacement $e$ and a plastic offset $p=s-e$. Keep $s$ and $e$ in the state. Let $\chi>0$ be the compliance of the interface and $Y$ its yield force. For a step of length $h$ let $w$ be the **new** velocity of S relative to P. Use
$$
e'=\operatorname{clamp}(e+hw,-\chi Y,\chi Y),\quad
F=e'/\chi,\quad \Delta p=e+hw-e'.
$$
Positive $F$ pulls S back and pushes P forward. Before yield $\Delta p=0$ even though S moves. A nonzero force at this interface requires a nonzero elastic strain. At yield the slip has the sign of the force. Neither surface consults a reading to choose its direction. Unloading can remove the strain and leave a permanent offset. The charge is exact for the step
$$
Fhw=\Delta\!\left(\frac{e^2}{2\chi}\right)+Y|\Delta p|
                  +\frac{(e'-e)^2}{2\chi}.
$$
The last term belongs to the **integrator**. The middle term is dry heat. Reversible extension during a step below yield has a cost even if the integrated slip is zero.

The comparison using the old X catch retains ideal dry friction at X. The full compliance experiment gives each of the two shoes at each A and B, and each separate H and R, spring stiffness $k$. X therefore has compliance $1/(2k)$. The old moving shoes provide inertia upstream. Only D is split into a core and a new layer. The [upstream solver](../../research/aether-lamella/src/road.rs) also uses the projection above. Its plastic integration loss is grouped with its velocity loss in the road ledger.

## One simultaneous update

Let $\nu=(w_X,w_D,w_S)$ be the three new velocities relative to P. Advance $y'=y+h\nu$. Evaluate $\nabla U$ at the midpoint. The bond drag takes impulse $h\eta(w_D-w_S)$ from D and gives it to S. The signed tip impulse for X is $-J$, with the opposite on D, where
$$
J=h\frac{V(r')-V(r)}{r'-r}
$$
and the derivative is used at equality. This pays the exact change in jaw energy across the dead zone.

A single support terminal on P receives a component $a$ and emits $b=v'_P/2$. Its impulse is $hZ(a-b)$, net inward travelling energy $hZ(a^2-b^2)$ and heat $hZ(a-b)^2$. The extra differential port has weights $t=(0,0,1)$ on the face or $t=(0,1,-1)$ on the bond. It contributes $hZ_s tt^\top/2$ to the relative system and $2hZ_s a_s t$ to the right side. These terms charge the [outgoing and returning arms](BRIDGE.md).

Eliminate the foot velocity by total momentum. With the first three masses in $m$, the free relative inertia is
$$
\operatorname{diag}(m)-\frac{mm^\top}{m_X+m_D+m_S+m_P+hZ/2}.
$$
Positive foot mass makes this matrix positive definite. Add the spring Hessian times $h^2/2$, the viscous term and the differential port. Call the resulting matrix $A$ and the right side $b_0$ after applying a trial $J$. Let $E$ select $w_X$ and $w_S$. The tangential impulse vector $j$ minimises a quadratic on the box $|j_i|\le hY_i$. Its Hessian and linear term are
$$
G=EA^{-1}E^\top+\operatorname{diag}(\chi_i/h^2),\qquad
g=EA^{-1}b_0+e/h,\qquad
\min\ \tfrac12 j^\top G j-g^\top j.
$$
Use $\chi_X=0,e_X=0$ for the ideal dry control. The unconstrained hand coordinate can be eliminated analytically. Clip the other optimum to its interval and recover the hand. If the hand lies outside its interval, convexity puts the answer on that face. Minimise the remaining scalar there. The velocity is $A^{-1}(b_0-E^\top j)$. The two dual constraints are solved together.

On a single compressed branch the jaw adds a positive semidefinite term to $A$. At a crossing the trial impulse lowers the final reach monotonically, while the secant slope of the convex potential increases with final reach. The scalar root is unique. The free-step impulse and zero bracket it. The code bisects to equality, adjacent floating-point endpoints or 64 iterations. The same update accounts for all masses and contacts.

## Total cost

Multiply the four momentum equations by the new velocities. Opposing impulses cancel from common momentum. The work of the support terminal and paired arm together equals
$$
\Delta(T+U+V+E_{\rm elastic})
+\sum Y_i|\Delta p_i|
+h\eta(w_D-w_S)^2+hZ(a-b)^2
+\tfrac12\sum m_i(\Delta v_i)^2
+\sum_{\chi_i>0}\frac{(\Delta e_i)^2}{2\chi_i}.
$$
For an ideal dry shoe use its whole relative travel as $\Delta p$. The last two sums are numerical loss. Heat is booked and has no thermal feedback in this construction. The global ledger includes the old roads, paired lines and receiving masses. [Independent checks](CHECKS.md) reconstruct selected steps without the contact solver.

Only mechanical coordinates, elastic stretches, velocities and travelling components advance the medium. The external bench records the first yield, the displacements crossing one mark and comparisons between runs. The distinction between exact equality and a physical output matters at the first unequal sample.
