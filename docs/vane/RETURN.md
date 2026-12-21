# What repeated reading does to the reader

[Interactive comparison](index.html#read) · [History](../notes/ETHER_VANE.md) · [512 actual inquiries](orbit.csv) · [Fully relaxed map](basins.csv)

There are two different experiments here. The junction actually runs through 512 contacts per read. Separately we can solve its motion between isolated pulses if the interval is long enough for complete relaxation. This second calculation explains a transition. It cannot prescribe the state of the first experiment.

## Reduce one inquiry to a map

Use the isolated, unsaturated body with $g=-1$. Illuminate only A with unit energy. Start every inquiry with zero momentum and zero held field. Write the three normalized squared weights as

$$
(x,y,z)=\frac{(e^{-2q_A},e^{-2q_B},e^{-2q_C})}
{e^{-2q_A}+e^{-2q_B}+e^{-2q_C}}.
$$

The three scattered powers before work are

$$
(R,U,V)=((2x-1)^2,4xy,4xz).
$$

In particular, $R$ has no access to the division of $1-x$ between the sides. The displacement after an isolated impulse of power $t$ and complete relaxation is

$$
D(t)=\frac{8\lambda t}{1+\lambda^2t},\qquad \lambda=1/256.
$$

The immediate momentum increment is $2\lambda t/(1+\lambda^2t)$. The displacement takes this increment and its subsequent geometric tail with ratio $3/4$. The optical field held in an isolated mouth drains through its own exit. It does not hit the pressure step a second time. After relaxation, the total light at that exit is $t[(1-\lambda^2t)/(1+\lambda^2t)]^2$. Thus a pre-work share of one third gives about 0.33332655 units of escaped light.

The new $(x,y,z)$ is proportional to

$$
(xe^{-2D(R)}, ye^{-2D(U)}, ze^{-2D(V)}).
$$

Normalize by the sum. The two side factors usually change by different amounts. A reading that could not see a distinction can make the next reading depend on it.

## Equal sides

When $y=z$ the equality persists. Write $s=\log(x/(1-x))$. The update of $s$ is

$$
s'=s+2D((1-R)/2)-2D(R).
$$

The two interior fixed fractions satisfy $R=1/3$, hence

$$
a_2=(1-1/\sqrt{3})/2=0.2113248654\ldots,\qquad
b_2=(1+1/\sqrt{3})/2=0.7886751346\ldots.
$$

Below $a_2$ the common fraction falls towards zero. Between the two values it rises towards $b_2$. Above $b_2$ it falls towards $b_2$. The map is increasing, so it cannot overshoot a fixed point. To see this, $|dR/ds|\le 1$ and $0<D'(t)\le1/32$. The correction to the derivative of the identity is at most $3/32$ in magnitude. The lower fixed point itself stays put.

This threshold concerns **normalized squared weight**. The returned power and the application's majority score have their own scales.

## Unequal sides

There is a useful bound on how much information a common question destroys. For $L=\log(y/z)$,

$$
L'=L-2[D(4xy)-D(4xz)].
$$

The correction opposes $L$. Because $|y-z|\le (1-x)|L|/2$,

$$
|L'-L|\le 4x(1-x)|L|/32 \le |L|/32.
$$

In exact arithmetic a finite number of these fully relaxed unit inquiries preserves the sign of every nonzero $L$. This is compatible with losing the ability to observe it. At small $x$, almost all power reflects and neither side receives much light. When the sides become nearly equal, the experiment may no longer resolve a difference.

An unequal pair has an advantage when competing with the common mouth. To see it, hold $x$ fixed and consider the sum of the two unnormalized updated side weights. Each term has the form $\phi(u)=u\exp[-2D(4xu)]$. For $0<x<1$, $0\le u\le 1-x$, the function is concave. Put $k=4x$, $t=ku$, $c=8\lambda$ and $d=\lambda^2$. Then

$$
\phi''(u)=-2k e^{-2D(t)}[2D'(t)+tD''(t)-2tD'(t)^2],
$$

and the bracket is $2c[1+(d-c)t]/(1+dt)^4>0$ for $0\le t\le1$. Thus equal sides maximize the sum. One occupied side minimizes it. At the same $x$, an unequal pair leaves **more** of the normalized weight at A on the next inquiry.

Let $F_m$ denote the update for $x$ with $m$ equally occupied side mouths. In log odds its correction is $2D((1-R)/m)-2D(R)$. Both maps increase with $x$ by the same derivative argument as above, now with bound $4/32$. The common fraction satisfies

$$
F_2(x)\le x'\le F_1(x).
$$

The fixed points of $F_1$ are $a_1,b_1=(1\mp1/\sqrt{2})/2$. This gives two regions in the open simplex.

- If $x<a_1$, even concentrating all side weight in a single mouth cannot save the side transmission. Iteration of $F_1$ bounds $x$ from above by a sequence tending to zero.
- If $x>a_2$, $x$ tends to $b_2$. Indeed, the lower comparison tends to $b_2$ and the upper comparison keeps $x$ away from one. On this compact interior range of $x$, the decreasing $|L|$ must tend to zero. A nonzero limit would keep subtracting a positive amount by the formula for $L'$. Hence $x'-F_2(x)$ tends to zero. Continuity and monotonicity make the upper limit a fixed point of $F_2$, and the lower comparison rules out $a_2$.

In the intervening band the division of side weight can decide the outcome. [The scan](basins.csv) records 2,048 iterations from different initial shapes. Those initial shapes are supplied by the bench. They are not claimed to be reachable by every source.

## One read in common

Start with the repeated order of [four flashes](alone.csv). Remove residual energy before the fork. In one copy keep the two side positions. In the other give both the value

$$
q_*=-\tfrac12\log[(e^{-2q_B}+e^{-2q_C})/2].
$$

This preserves the combined admittance and $q_A$. Taking the arithmetic mean of the positions would already change the first return. That separate control is `mean` in the table.

| Measurement | Original positions | Matched equal positions |
| --- | ---: | ---: |
| $x$ before read 1 | 0.198835 | 0.198835 |
| $q_B-q_C$ | −1.336269 | 0 |
| First change in $x$ | +0.001966 | −0.000440 |
| $x$ before read 7 | 0.211905 | Below 0.198835 |
| A output on read 52 | 0.001337 | 0.50511 |
| A output on read 512 | 0.333327 | 0.999939 |

The two first common waveforms differ in norm by at most $1.25\times10^{-16}$ over the contact sequence. On read 2 their peak discrepancy is 0.004086. Read 52 is the first disagreement in **majority destination**. This difference between measures matters. A signed receiver need not wait for a majority to change.

The original crosses $a_2$ on the way to read 7. The matched copy is on the equal-side line below $a_2$. The same initial value of $x$ was compatible with both futures. A mirror of the unmodified pair gives zero discrepancy instead. The hidden quantity that affects this experiment is the magnitude of the imbalance. Exchanging its sign changes nothing at A.

The [full contact run](../../research/aether-vane/examples/testbed/orbit.rs) reports both the displacement and normalized weight errors relative to a **single** step of the ideal map at each sampled state. The largest recorded local discrepancy is below $1.1\times10^{-14}$. This is neither an accumulated error bound nor a proof that finite spacing is equivalent to complete relaxation. For substantially overlapping inquiries, [the observed majorities can change again](wear.csv). Bounding the log weights also changes the map. See [saturation](saturation.csv).
