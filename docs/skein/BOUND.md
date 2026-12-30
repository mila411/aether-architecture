# One arm can spend the relation

[Skein](README.md) · [Material](MECHANISM.md) · [Bound in Rust](../../research/aether-skein/src/hold.rs) · [Releases](fall.csv) · [Lifetime experiment](hold.csv) · [Replay](index.html#life)

## What was lost

Take the [two-ended preparation](../temper/BALANCE.md). Set $y_A=4a$, $e_A=-a$, $y_C=4c$, $e_C=-c$ for $a,c$ in $\{-1,0,1\}$. The initial contact and spring forces balance. B can have a velocity with either sign or zero. Neither path is loaded. The histories $(-1,-1)$ and $(-1,+1)$ each cost 20 with B at rest.

For either path form $J=h\sum(o_f-o_g+p_f-p_g)$ from the outgoing and internal samples. Write $w=(1/2,-1,-1/2)$. Temper kept

$$
I=J_A-J_C-w\cdot y,\qquad I_0=2(c-a).
$$

One port update adds $h(v'_A/2-v'_B-v'_C/2)$ to the difference of the path sums. This cancels the head displacement. But each local rearrangement subtracts $h d$ from its own path sum. With a variable delay, let $G$ be $h$ times the sum of the differences between a delay stage's new and old signed sums. The old sum at that stage includes the **relaxed** incident pair and the old internal state. Thus

$$
\Delta I=-h\sum_A d+h\sum_C d+G_A-G_C .
$$

The geometry term vanishes under fixed travel. Including both cumulative terms in the chamber would manufacture a constant from an observer's ledger. Only the [external audit](../../research/aether-skein/src/lab.rs) integrates them.

## Where the old service breaks

A mark is present at magnitude at least 1. A hand $y$ and an offset $p=y-e$ are scored separately. An end is blank only when both marks are absent. We start counting B alone after the last time either end is marked in the run. We require both B marks with the same sign. The suffix choice belongs to a retrospective experimenter.

| Paths | Ends blank | First B hand | First B offset | Hand goes | Offset goes | Future blank by | $I(64)$ |
|---|---:|---:|---:|---:|---:|---:|---:|
| Ideal | 5,151 | 5,477 | 6,426 | — | — | — | 4 |
| Fixed rate | 5,027 | 5,968 | 7,022 | 10,201 | 10,991 | 34 | 0.638353 |
| Thermal rate | 4,919 | — | — | — | — | 11 | 0.005483 |
| Thermal rate and swell | 4,925 | — | — | — | — | 11 | 0.006254 |

Rows 1127, 1129, 1131 and 1133 in [fall.csv](fall.csv) have $q=16$, two three-unit arms, opposite preparations and no centre kick. All event dates are **step numbers** with 1,024 steps per unit. The future blank column is in **whole units**, the sampling cadence for the bound. A dash means absent through 64. With ideal arms the terminal offset is 1.333369. At fixed rate B stays alone for a time. With thermal acceleration even the largest hand and offset, 0.898549 and 0.855850, fail to make a mark.

In the full screen each law faces 27 inputs on four pairs of paths at $q=2,4$. The pairs are $3+3$, $2+4$, $5+5$ and $6+6$. The old five-unit edge is present. A centre kick can itself supply an earlier mark.

| Law | B alone at least once | Future blank certified by time 64 |
|---|---:|---:|
| Ideal | 116 / 216 | 20 / 216 |
| Fixed rate | 84 / 216 | 216 / 216 |
| Thermal rate | 18 / 216 | 216 / 216 |
| Thermal and swell | 20 / 216 | 216 / 216 |
| Immediate compression | 16 / 216 | 216 / 216 |

The future blank test uses nonincreasing mechanical energy $E$. Heat can change the rate, cap and transit law. It cannot pay for a new displacement. At head $i$,

$$
\max(|y_i|,|p_i|)\leq \sqrt{2 E (1/k_i+1/K_i)} .
$$

This follows by Cauchy–Schwarz on the two springs. Whenever the right side is strictly below 1 on **all three** heads, neither mark can come back without a new preparation. A failed test leaves the question open. In particular, the 196 ideal cases that fail this bound have no common verdict. Heat, small motions and subthreshold offsets can all remain after a positive blank test.

### A check against the single launch

[Temper's `unwind`](../temper/DEPARTURE.md) starts C moving with no other preload. At $q=4$ both marks return at B on ideal paths, steps 6,378 and 6,431. At fixed rate neither returns. With thermal paths they never form. Peak hand and offset are 0.264034 and 0.241174. The loose spring at C keeps the final radius at 1.2081. This test alone cannot conclude permanent erasure. See rows 1096–1098.

A different result survives in `cross`, where A is loaded and B has an initial velocity. In row 1093, thermal paths, the ends are blank from step 957. The hand comes back at 1,214 and the offset at 1,317. The marks leave at 1,594 and 1,667. By step 2,816 every future mark is excluded. There is room between a restoration and a durable record.

## Why only one arm needs to relax

Consider exact real arithmetic on a fixed **finite** mesh. There is no further external work. Use the positive return springs, contact drag and positive base contact rates of the experiment. Take one entire arm with positive base path rate. The other may be perfectly elastic. The following argument covers fixed travel, including the one-sided tests below.

1. Stored energy is bounded and each dissipation is summable. The three velocities tend to zero by drag. The three elastic displacements tend to zero because $h K r e'^2$ is summable and the contact rates have a positive lower bound. Every incident compression $s$ on the relaxing arm tends to zero because its local heat production is a positive multiple of $s^2$ with coefficient bounded away from zero on this mesh.
2. Take a limit of translated finite windows of the bounded trajectory. A diagonal subsequence gives a complete bounded orbit, extending into the past as well as the future. The continuous update holds there. On it all three positions are constant, all velocities and contact forces vanish and the two inputs at every relaxing section agree at every step.
3. Say the relaxing arm is A's. Its endpoint equation gives $2Z ba=k_A y_A$, a constant. A sends $-ba$ back. The first section sees equal inputs. With fixed transit, a constant input on the complete orbit produces that constant after the delay. Its return to A must equal both $ba$ and $-ba$. Hence $ba=0$. The same argument along the arm forces both travelling components to vanish at B.
4. At zero B velocity, the B departure towards A equals the arrival from C. It too is zero. The departure towards C equals the arrival from A and is zero. Pure shifts empty a finite ideal arm. A second relaxing arm obeys the same argument starting at C. Force balance now gives all three positions zero.

Thus every limit orbit has **zero mechanical energy**. The same conclusion follows for the tested thermal and delayed variants with two positive-rate arms. Heat converges locally by bounded monotonicity. On the complete orbit the causal compression estimate is zero and the delay coefficient is constant. For a constant incident value the first-order delay has just one bounded two-sided response, the same constant, because its internal pole has magnitude less than one. This argument supplies neither a mesh-independent lifetime nor erasure of heat. Losing a positive spring, a lower rate bound, or the no-input condition changes the argument.

## A sufficient lifetime from one sample

Use fixed transit and an arbitrary checkpoint with energy $E_0$ and signed strain $I_0$. From here subscripts 0 denote the checkpoint. For a moving section the heat increment is $Z d^2/r$. Use zero contribution from a perfectly elastic section. For any elapsed time up to $T$, Cauchy–Schwarz and the number $L/(2h)$ of sections give

$$
(I-I_0)^2 \leq T R (E_0-E),\qquad
R=\sum_{\rm arms}\frac{L\,r_{\max}}{2Z},\qquad r_{\max}=r_0(1+\alpha).
$$

Write $D=\sum L/(2Z)+\sum_i w_i^2/k_i$. Each of four line samples contributes $h^2/(4hZ)$ to this squared dual norm of $I$. At fixed $I$ the least mechanical energy is $I^2/(2D)$. For $TR>0$ minimize the sum $E+(I-I_0)^2/(TR)$. Completing the square gives

$$
D_T=D+TR/2,\quad F=I_0^2/(2D_T),\quad
y_i^*=-w_i I_0/(k_i D_T),\quad e_i^*=0.
$$

**$F$ bounds the sum of mechanical energy and minimum rearrangement cost.** Mechanical energy alone can go below $F$. Projecting the remaining ellipsoid onto the offset coordinate gives

$$
|p_i-y_i^*|\leq
\sqrt{2(E_0-F)\left(1/k_i+1/K_i-\frac{(w_i/k_i)^2}{D_T}\right)} .
$$

The same radius covers the hand, whose exact squared radius omits $1/K_i$. This follows by eliminating all other quadratic coordinates or by a rank-one inverse. The limit $TR=0$ recovers the exact fixed-strain slice. The test asks for the whole centre interval beyond the mark in the direction of $I_0$ and both outer intervals inside the blank. These sets of reachable candidates can only grow with $T$. Binary search returns the last sufficient whole duration. [The independent check](../../tools/skein/budget.rs) instead evaluates the least work needed to touch a forbidden threshold.

## A nearly ideal path

Release the same two opposed ends. At time 32 measure just once, before integrating the future. Take $q=2$, fixed mobility on A's side and a completely elastic path to C. Here $D=3$. Times below are chamber units.

| Inverse rate | Further guaranteed units from 32 | Actual hand exit | Actual offset exit | All future marks excluded by |
|---|---:|---:|---:|---:|
| Infinite | Unbounded | — | — | — |
| 16 | Already blank at B | 22.891 | 23.813 | 64 |
| 64 | 3 | 78.656 | 80.086 | 247 |
| 256 | 33 | 299.672 | 301.047 | 975 |
| 1,024 | 153 | 1,183.438 | 1,184.805 | 3,889 |
| 4,096 | 632 | 4,718.477 | 4,719.844 | 15,545 |
| 16,777,216 | 2,616,502 | Unseen | Unseen | Unseen |

[Hold rows 1–7](hold.csv). The last run stops at **128**. The long bound comes from the inequalities. At $q=4,8$ its counterparts are 2,613,381 and 2,611,572. At $q=2$ with thermal acceleration the conservative test gives 163,531. This change reflects use of a worst-case rate. It does not measure a factor of sixteen in the actual lifetime. All 42 tests at finite inverse rates up to 4,096 attain the unconditional future-blank test during their runs.

We use ordinary floating point with an allowance $10^{-9}(1+E_0)$ for the retention test and $10^{-10}(1+E)$ for the future blank and force tests. These are sufficient tests in the stated real-arithmetic model applied to measured states. A machine-level interval proof is outside their scope. At the longest reported grant the outer radius plus absolute centre is 0.9999999742. The practical distinction is between an extended finite guarantee and permanent support. The last digit of the grant is sensitive to rounding.
