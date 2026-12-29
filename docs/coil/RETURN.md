# The bill for almost erasing a wave

[Coil](README.md) · [Geometry](MEDIUM.md) · [Direct integrations](recovery.csv) · [Independent quadrature](../../research/aether-coil/examples/coil_projection.rs)

## Take the long road

Open the exit after A. It leaves $0.0038465496944$ on the front skin at $n=64,E=1/4$. Allow that same outgoing profile to travel through a finite turn, a span, another turn and a second arm to B. The rest lengths 26 and 26 let it meet the two elastic waves at the opposite patch after 8 time units. Open after B. The leading plane is followed by the rest of the light in chronological order.

| Path at $n=64$ | Residual on both skins $K$ | Steering cost $D$ | First loss returned to the departing light at B |
|---|---:|---:|---:|
| [Fixed supports](recovery.csv) | $4.2806814\,10^{-8}$ | 0 | 99.998887% |
| [Material distance](recovery.csv), $M=16$ | $4.0578006\,10^{-8}$ | $1.1828595\,10^{-4}$ | 99.998945% |
| [Moving ends](recovery.csv), $M=16$ | $4.3718462\,10^{-8}$ | $1.1828595\,10^{-4}$ | 99.998863% |

The fixed result agrees with [Drum's chronological relaunch](../drum/relaunch.csv). There was no second preparation in Coil. Ideal supports still take momentum. In the moving case the two guides together keep over 2,700 times the mechanical energy left in the skins. The recovery fraction in the last column measures only the work at B.

[Change one arm by one optical cell](registration.csv) at $n=64$. The free residuals are $2.08321\,10^{-5}$ one cell early and $2.45515\,10^{-5}$ one cell late. The late case leaves about 562 times as much motion. Splitting the same total arm length of 52 in six other ways gives identical first residuals and arrival centroids at $n=32$. The guides start at rest and have yet to develop a history. Their subsequent passage need not respect that degeneracy.

A yielding strip can spend the elastic wave before the meeting. In [the dose sweep](yielding.csv) the fraction returned at $E=1$ falls to 74.46% with $\gamma=4,y=1/8$. The strip has already taken $0.01001$ by the observation cut at $t=11$. For each dose the four rows are open and free with $\gamma=0$, then open and free with $\gamma=4$.

## Why exact rest fails

Let the optical energies at the successive sections be $E$ into A, $A$ out of A, $T$ transverse, $b$ into B and $B$ escaping. There is no earlier escape. Both bends have finite masses and start at rest. For the fixed control set both inverse masses to zero and assign the reaction to the supports. Their final momentum pairs are $(-T,-A)/c$ and $(T,b)/c$. The two faces receive signed axial momenta $(E+A)/c$ and $-(b+B)/c$. With $W$ the work delivered, $P$ the momentum on both skins and $K$ their energy, this gives

$$
D=A-b=\frac{A^2+T^2}{2M_0c^2}+\frac{T^2+b^2}{2M_1c^2},
\quad K+W=E-B-D,
\quad cP=K+W+2D.
$$

Both skins together have mass 32. Cauchy–Schwarz gives $K\ge P^2/64$. Positive $D$ therefore leaves strictly positive $K$. This conclusion is independent of any fit. It applies to the single return from rest in this geometry. It does not forbid every conceivable eraser.

The [weak optical calculation](material.csv) goes further. At fixed material length a finite steering mass can leave the strip quieter than an ideal support. We proposed this **before** the dynamical sweep. For the free path we derived the time correction **after** seeing the first discrepancy. See [the initial protocol](PROTOCOL.md) and [the exploratory extension](APERTURE.md).

## Predict the residue without running the ring

Here $W=1/2$ denotes the pulse width. There is no load. Use equal masses $M$, an initially motionless road and $T_0=8$. The functions vanish outside their indicated supports. Let $\tau=1/4$, $g=1/8$, $\omega=\pi/\tau$, $f$ be the pulse in [the model](MEDIUM.md), $F$ its cumulative integral and $\Phi$ a primitive of $F$ zero before launch. Write

$$
\mu(a)=\cos(\omega a),\quad k(a)=-\mu'(a)/c \quad (0<a<\tau),
\quad h=f*k,\quad b=f*h .
$$

Here $h$ is a temporal function. The spatial grid has been removed from these integrals. The completed first-order velocity across the two half-turns, in local coordinates $X,t$, is

$$
A(X,t)=\tfrac12[b(t+X)+b(t+W-X)] .
$$

For a slice initially at depth $T$ the first fractional loss is $E r(X,T)+O(E^2)$. The spatially retarded response and projection onto one departing characteristic are

$$
H(v)=\int k(a)h(v+a)\,da,\quad
r(X,T)=\tfrac12\int f(Y) H(T-|X-Y|)\,dY,
$$

$$
\mathcal U[q]\,(z)=\tfrac12\iint f(X) f(T) k(a) q(X,T,a)\,dX\,da,\quad T=z+X-W-a.
$$

Expanding the midpoint pressure law through second order in the field energy gives an ideal residual characteristic $E^2 G(z)$ with

$$
G=\mathcal U\left[\frac{\mu(a)A(X,T+a)}{c}-
\int_0^a k(u)A(X,T+u)\,du+r(X,T)\right].
$$

The terms respectively come from the velocity in the impulse denominator, the prior work within a turn and the loss already carried by the returning slice. In [the independent program](../../research/aether-coil/examples/coil_projection.rs) the convolution $h$ is integrated analytically. On each body two direction derivatives at ages separated by $u$ have dot product $\omega^2\cos(\omega u)$. Integrating their common age interval and counting both bodies gives the additional fractional loss $E r_g(T)/M$ and its projection $V$,

$$
r_g(T)=\frac{2\omega^2}{c^2}\int_{-g}^g
(g-|u|)\cos(\omega u)F(T+u)\,du,\quad V=\mathcal U[r_g].
$$

For the free span evaluate the departing endpoint at local age $T+g$ and the arriving one at $T$. Their opposite displacements delay the arrival by $E d(T)/M$ to first order,

$$
d(T)=\frac1{c^2}\int_0^g\omega\sin(\omega a)
[\Phi(T+a)+\Phi(T-a)]\,da .
$$

Pushing a conserved intensity through this time change adds $-(E/M)(fd)'$ to its normalized arrival shape. The second press has opposite sign. Add $L=\tfrac12(fd)'*h$ to the recoil profile. This is a time redistribution with zero integral. The measured displacement of the *incoming centroid relative to the material case*, multiplied by $M/E$, reaches 0.00193948 at $n=512,M=1,E=2^{-14}$ against [0.00193951 from the integral](moving.csv). Subtracting the nominal travel time alone would include losses common to both paths.

## A sign that needs a finer grid

Write $J=V$ for the material case and $J=V+L$ for the moving span. The estimate for the two characteristics is

$$
K/E^4\longrightarrow 2\int (G+J/M)^2dz = I+C_1/M+C_2/M^2.
$$

| Quadrature, 256 panels per base interval | $I$ | $C_1$ | $C_2$ |
|---|---:|---:|---:|
| [Material](material.csv) | $1.16310834\,10^{-5}$ | $-1.37250456\,10^{-5}$ | $6.53635178\,10^{-5}$ |
| [Free](moving.csv) | $1.16310834\,10^{-5}$ | $+5.95509265\,10^{-8}$ | $7.63822087\,10^{-5}$ |

Time reflection about the middle of the profile makes $G$ odd. For $D_0=2W+\tau$, $V(z)+V(D_0-z)=2b(z)/c^2$. Only its odd part can reduce the ideal residual. The even part places a lower bound on the scaled energy of $2\int b(z)^2 dz/(c^4 M^2)\simeq 6.10515\,10^{-5}/M^2$. For moving ends, $d(W-T)-d(T)=(W-2T)/c^2$ adds $[((T-W/2)f)'*h]\,(z)/c^2$ to the reflected sum. The even floor rises to about $7.62357\,10^{-5}/M^2$. The quadrature tests these identities as well as the signed momentum integrals.

With fixed material distance the minimum is at $M=-2C_2/C_1\simeq9.525$. The lowest sampled result in [the finite sweep](masses.csv) is at 9.5 for each of the three incident energies. At $E=1/4$ it leaves $4.01318\,10^{-8}$ on the skins while the bodies take $1.99153\,10^{-4}$. The moving road nearly removes the cross term. Its sign proved harder to resolve than the optimum.

For each [direct fit](fits.csv) let $Y_M=K_M/E^4$. Estimate $I$ with fixed supports, $C_1=4(Y_2-I)-(Y_1-I)$ and $C_2=Y_1-I-C_1$. Test the prediction on the withheld mass 16. The free-path $C_1$ still had the opposite sign at the finest planned grid. We [extended the grid](frontier.csv) exclusively to examine this discrepancy.

| $n$ | Fitted free cross term at $E=2^{-14}$ |
|---:|---:|
| 64 | $-7.623\,10^{-7}$ |
| 256 | $-1.400\,10^{-7}$ |
| 512 | $-3.963\,10^{-8}$ |
| 768 | $-6.405\,10^{-9}$ |
| 1024 | $+1.016\,10^{-8}$ |
| 1536 | $+2.670\,10^{-8}$ |

Quartering the energy at 1024 gives $+1.006\,10^{-8}$. A linear extrapolation in $1/n$ using the last two grids gives $3C_1(1536)-2C_1(1024)=5.978\,10^{-8}$. This supports a first-order contribution from moving-volume rebinning. The raw value at 1536 remains under half the independent limit. Neither the order of convergence nor the interchange of the mesh and weak-energy limits is proved here.
