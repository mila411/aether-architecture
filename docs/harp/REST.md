# A bit at the bottom of a well

[Harp](README.md) · [The map](WINDOW.md) · [Integer calculation](../../research/aether-harp/examples/harp_rest.rs) · [Initial characteristics](rest_seed.csv) · [Five enclosures](rest.csv)

One site can give back **all** the work of the first contact and come to rest in either of two places. On one material it regains its original state. On another the same local energy, zero, accompanies a changed position. The difference is legible to someone who can see the relative coordinate. The next site is still moving or strained in both cases.

## Precisely which claim?

Start at section 352 of the $n=32$ narrow road. Regard the [two front characteristics at each of 512 sites](rest_seed.csv) as exact binary rational numbers. Set the back characteristics and light in the road to zero and each receiver to $(-d,0)$. The optical evolution producing this section used binary64. Only the **continuation of the dark subsystem**, with the same discrete step and real arithmetic, is being enclosed. Outgoing flight and the guides have no further input to it.

With the same incoming skin data, reduced mass per unit length $\mu=1$, yield $1/8$ and coupling $g=35/32$, there are two choices of spring constants and well spacings for which the following statements hold.

1. At site 31 of the strip the energy after the first contact exceeds the saddle energy. The coordinate subsequently takes positive values.
2. At section 655 the state is exactly $(+d,0)$ for one choice and $(-d,0)$ for the other. The adjacent site 32 has strictly positive energy.
3. No further drive acts at either site through section 768. Thus the central state remains at that minimum throughout the rest of this interval.

The choices have different material parameters. No claim of two futures for one deterministic initial state is involved. These are existence results. They say nothing about uniqueness, arbitrarily long retention, the exact trigonometric inputs of a continuous optical problem or a return of the entire ring to rest.

## Where the numbers came from

The first guess came after the wide scan. A grid point with a small nonzero residual suggested a search for a simultaneous zero of displacement from a minimum and momentum. Varying $\omega$ at fixed material scale can zero the displacement while leaving a small velocity. We solved for both variables numerically to propose centres. The guesses play no part in deciding whether a box passes.

Use $\omega=f/64$ and $s=\omega d=wg/8000$. Rows 1–3 of [rest.csv](rest.csv) vary $f,g$ at a fixed $w$, with radius $2^{-29}$ in each coordinate. Rows 4 and 5 vary $f,w$ and keep $g$ fixed, with radius $2^{-26}$. The first estimate of the right fixed-gain centre failed both edge tests. We refined the guesses for both centres and kept the half-widths unchanged.

| Target | Approximate $f$ | Approximate $w$ | $g$ | Lower bound on $H_1/B$ | Lower bound on $H_{2,32}/B$ |
|---|---:|---:|---:|---:|---:|
| Right | 30.882336053 | 43.891032121 | 1.09375 | 5.54349 | 0.00041427 |
| Left | 43.428855748 | 41.715886838 | 1.09375 | 6.13297 | 0.00095399 |

The exact centres and radii are integers in the file divided by $2^{88}$. Decimal displays are for reading. The claim concerns some point inside each box.

## What the integer code checks

Use the [eight-site reduction](WINDOW.md) with velocities reconstructed from the saved left and right waves. No extra force is supplied. At each step outside the two rectangles the upper bound on the disconnected relative speed plus twice the sum of the largest absolute skin kicks per tick must be smaller than yield. The remaining margin is `slack`. The next possible wrap to an active site would arrive after the second window. All five lower bounds on the unused margin exceed 0.00584. The measured maximum absolute relative skin speed on the strip before the saved section was about 0.0858. Every spring in question was still in its undriven initial condition then.

### Affine enclosures

Let $X,Y\in[-1,1]$ be the two unknown material offsets in units of the radius. Each scalar is enclosed by

$$
(c+xX+yY+e)/S,\qquad |e|\le r,\quad S=2^{88}.
$$

Every step uses the same $X,Y$. Every remainder may vary independently. Addition and negation are exact on the integer coefficients. To multiply, keep the constant and linear terms. With $D=|x|+|y|+r$, a sufficient error radius is

$$
5+\lceil |c_1|r_2/S\rceil+\lceil |c_2|r_1/S\rceil+
\lceil D_1D_2/S\rceil .
$$

The five units cover flooring one product for the constant and two for each linear coefficient. The integer product is split into 44-bit parts before division by $S$. The program checks operand sizes and the recorded build enables overflow checks. To invert $z$, guess a dyadic $k$, enclose $t=1-kz$ and require $|t|\le1/2$. Use $k(1+t)$ with remainder bounded by $2|k|\,|t|^2$. Only this integer inequality is trusted. The floating guess can fail the test.

### Implicit motion

In the coordinates of [the device comparison](WINDOW.md), write

$$
G(x,x')=(x+x')(x^2+x'^2-2)/8,\qquad x'=x+\tau m .
$$

The velocity equation $F(m)=0$ has derivative
$2+\beta^2+\tau^2((x+x')^2+2x'^2-2)/8>1$
on the supported sector. There is a unique real root. Its absolute value is bounded by $|F(0)|$. Enclose this interval first. Substitute that enclosure into

$$
m=\frac{2p_*+\beta u/s-\tau G(x,x+\tau m)}{2+\beta^2}
$$

twelve times. Each substitution contains the same root. No numerical convergence assumption is needed. Use the impulse equation for the updated momentum to preserve common dependence on the input. The program also checks which side of the velocity threshold applies at every retained encounter. At least one intermediate section has positive relative displacement over the entire box.

### Signs on whole faces

Define $F_*=(x_{655}-\sigma,p_{*,655})$ with $\sigma=+1$ or $-1$. The root above depends continuously on parameters, as do the finitely many operations composing $F_*$. Premultiply by a fixed nonsingular two-by-two integer matrix from columns `a,b,c,d`. This approximately separates the effects of $X$ and $Y$. Only its determinant and the resulting inequalities matter.

For the first component require $x_1-|y_1|-|c_1|-r_1>0$. For the second require $y_2-|x_2|-|c_2|-r_2>0$. These give opposite signs on each corresponding pair of **entire edges**. The [Poincaré–Miranda theorem, Theorem 2](https://www.ugr.es/~acanada/docencia/doctorado/arhimede2016-bolzano.pdf#page=9) gives a simultaneous zero. The smallest of the four divided margins for the two fixed-gain boxes exceeds $1.34\times10^{-8}$. A positive lower bound on the adjacent site's energy prevents a conclusion of global rest.

### What the full executable did

The program also launches from the original light at each rounded centre. For the two fixed-gain settings, the computed local residuals $H_2/B$ are $3.89\times10^{-29}$ and $4.45\times10^{-28}$. They are positive. The next nonzero local drive occurs in the step ending on section 905 in both floating runs. That future is measured at the centres. The integer argument stops at 768.

Use `harp_rest NEW_DIRECTORY` to create both tables. Use `harp_rest OTHER_DIRECTORY docs/harp/rest_seed.csv` for the exact stored dark input. On replay, the early speed bound, the check of darkness, the check of the back skin and the floating launches in the last columns all use the local build. The program replaces only the front characteristics used in the enclosure and does not require bitwise agreement between the stored section and a new launch. A platform whose light preparation differs can still check the archived real continuation. The generating run repeated both paths and compared both tables byte for byte.
