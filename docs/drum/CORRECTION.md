# In what order did the first light lose energy?

[First prediction](NORMAL.md) · [Derivation and results](ANTIPODES.md) · [Drum](README.md)

This calculation follows the three measured relaunches. The ranking was already known. Test the explanation without evolving the ring or fitting the measured curves.

Let $X,T$ be the shifted position and entrance time in $[0,W]$. In the first passage the material at $X$ receives instructions from $Y$ after a time $|X-Y|$. With the [weak drive](ORDER.md#a-prediction-from-the-skin-alone) define

$$
H(u)=\int_0^\tau k(a)(f*k)(u+a)\,da,\qquad
r(X,T)=\frac12\int_0^W f(Y)H(T-|X-Y|)\,dY.
$$

The first-order world speed at optical age $a$ is the sum of the retarded drives, times $E/2$. Integrating the work over that age gives the fractional energy loss of an entrance cell as $E r(X,T)+O(E^2)$. The check is $\int f(X) f(T) r(X,T)\,dX\,dT=R(0)$.

At aligned opposite incidence the order-$E$ waves cancel. Let $C(z)$ be the half projection of the order-$E^2$ pressure that survives at equal doses. The first reflected profile reduces the magnitude of the second push by the loss at each matching cell. Add this correction to $C$,

$$
P(z)=\frac12\int_0^W\int_0^\tau f(X)f(T)k(a)r(X,T)\,da\,dX,
\quad T=z+X-W-a.
$$

Set the integrand to zero for $T$ outside the footprint. Reversing the outgoing planes gives $P(D-z)$ by reflection of $X$ and $a$ since $r(W-X,T)=r(X,T)$ and both kernels are symmetric. A uniform reduction gives $R(0)b(z)/2$.

For each addition $U$ test $2\int(C+U)=0$ and compare $2\int(C+U)^2$ against the measured $K/E^4$. The difference in leading energy between the reversed copy and the chronological copy should be $4\int C(z)[P(D-z)-P(z)]\,dz$. The two copies carry the same total energy. Their difference tests a correlation with the part of the pressure defect that changes under reversal. This argument gives no universal ratio or ordering.

Keep the previous equal-dose output intact. Vary the quadrature panels separately from the simulation grid. Do not read a single simulated cell to evaluate these integrals.
