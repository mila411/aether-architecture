# Can a blank hand still return?

[Lamella](README.md) · [Contact](MECHANISM.md) · [Global budget](../../research/aether-lamella/src/world.rs) · [Upstream shoes](../../research/aether-lamella/src/road.rs) · [Long runs](after.csv) · [End budgets](bounds.csv)

The first return is a historical event. The hand can lose its mark again. A long blank interval alone gives no finality. Here is a sufficient test for the discrete mechanical model with no further drive.

## Freeze a comparison state

At the end of a run choose a single speed $U=P_{\rm total}/M$. Evaluate all ordinary kinetic energies about $U$, including the old travelling components about $U/2$. The paired strands and their receiver have no common momentum. Leave their energies unchanged. The shift of the total is constant by momentum balance.

On each C fix the tangent $\tau=V'(x_0-d_0)$ to the jaw potential at the present reach $r_0=x_0-d_0$. Use the same tangent at **all** future times. Fix two reference forces $a,b$ with $|a|<Y_X$ and $|b|\le Y_S$. Subtract
$$
a(x-e_X)+b(s-e_S)
$$
from the local energy. Up to an additive constant its potential part becomes
$$
\begin{aligned}
 &\tfrac12 k_x(x-(a-\tau)/k_x)^2
 +\tfrac12 k_d(d-(b+\tau)/k_d)^2\\
 &+\tfrac12 B(s-d-b/B)^2
 +\tfrac{(e_X+\chi_X a)^2}{2\chi_X}
 +\tfrac{(e_S+\chi_S b)^2}{2\chi_S}\\
 &+ V(r)-V(r_0)-\tau(r-r_0).
\end{aligned}
$$
For an ideal hand shoe omit its elastic square and set $e_X=0$. The last line is nonnegative by convexity, even across a reversal of the jaw, and zero at the comparison state. The implementation chooses $a$ by clipping $k_x x_0+\tau$ to $\pm0.95 Y_X$. It clips $(s_0-e_{S0}-\tau/k_d)/(1/k_d+1/B+\chi_S)$ to $\pm Y_S$ for $b$. These choices reduce the stored energy left in the estimate.

On A and B let $L$ be the two-spring stiffness matrix including the link. Use the present stretch vector $z$ if $|Lz|$ lies within the two limits, otherwise zero. Replace the spring energy by the quadratic about $z$, and centre each elastic square at $-\chi(Lz)_i$. This subtracts $(Lz)\cdot(y-e)$ up to a constant. Again all these references are fixed for the proof.

## What cannot be paid for

Let $G$ be the sum of the nonnegative shifted energies at the comparison state, including **all** lines and the receiver. The change in the subtracted terms is linear in signed plastic travel. For each shoe, the dissipated cost minus the largest possible credit is at least $(Y-|a|)|\Delta p|$ with its own reference force. All other losses are nonnegative. For the receiver there is no credit. Therefore at any later update
$$
|x-x_0|\le \frac{G}{Y_X-|a|}
+|e_{X0}+\chi_X a|+\sqrt{2\chi_X G},\qquad
\sum |\Delta p_r|\le G/Y_r.
$$

The first bound controls displacement from the last observed hand position. Elastic oscillations can travel farther in total. The second controls **total** future travel of the receiver's plastic offset. A strict gap between either hand bound and its distance to the nearest mark fixes that hand's current band. A strict gap between $G/Y_r$ and $|p_r|$ preserves the sign of the receiver's offset. The latter does not guarantee its first sign, its exact value or any particular reading of the hand.

`held` requires both hand gaps on a single run. `retained` requires the receiver gap. A zero flag is inconclusive. Use both worlds when inferring that the contrast is final. The bench multiplies the evaluated energy by $1+10^{-8}$ and adds $10^{-29}$ in raw units. This is numerical padding. The inequality is for the discrete law in exact arithmetic. Evaluations in binary64 are diagnostics, without interval enclosures of every operation or an infinite floating-point trajectory.
