# A support that takes the impulse

[Notebook](README.md) · [Circuit](../../research/aether-trestle/src/lib.rs) · [Contact](../../research/aether-trestle/src/contact.rs) · [Bounds](../../research/aether-trestle/src/bound.rs)

## What was freed

A, B and C each have a hand H, a second indicator R and a foot P. The engraved point on R is the ruler. Two springs and two dry contacts act between the indicators and P. A third spring links H to R. A transverse elastic span connects the feet of B and C. No support has a spring or drag against a laboratory origin.

~~~text
 paid strike
     ↓
    H_A ─────── primary ─────── H_B ↔ R_B ───── direct ───── H_C ↔ R_C
     ↕                           ↘   ↙                        ↘   ↙
    R_A                           P_B ══════ support ═════════ P_C
     ⋮
    P_A
~~~

Each hand and its ruler are coupled to each other and to the local foot. The primary joins the two hands A and B. The direct line joins R at B to H at C. A free terminal at C can still return motion to B. The elastic part of a support comprises its local springs and the massive span, with one lumped foot at each end. Each mass has one transverse degree of freedom. Longitudinal stretching of the route, bending stiffness, spatial drift of the material coordinate, and thermal return remain outside this construction.

[The original optical preparation](../../research/aether-felt/src/source.rs) regenerates a road, a lamp and the shaft up to the first paid strike. The nominal `bare` strike arrives at optical tick 6,654 with signed speed $5.769742740925417\times10^{-4}$. Its recipient is a unit hand at A. The mechanical clock starts there. The world inherits its energy and momentum at that boundary. The optical apparatus does not continue to push it. The `balanced` preparation gives the opposite impulse to the foot at A as well, at **twice** the ordinary total kinetic cost for the nominal unit masses.

## The material

[Selected parameters](../../research/aether-trestle/src/materials.rs) for `cut`, with $\theta=10^{-5}$. The dry limits are forces in units of $\theta$. The same numerical scale serves as a displacement unit in the readout.

| Site | Mass H | Mass R | Foot | Spring H | Spring R | Link | Dry H | Dry R |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| A | 1 | 1/4 | 1 | 0.4 | 8 | 0.4 | 100 | 50 |
| B | 1/2 | 1/2 | 1/8 | 16 | 1 | 2 | 1 | 1 |
| C | 1 | 1/8 | 1/32 | 1/16 | 1/4 | 1/8 | 6 | 4 |

The primary has two sections of length 21/16 each, both with impedance 8. The direct span has length 8 and impedance 8. The shared support has two pieces of length 4 each and impedance 4. In normalized units tension and linear density both equal the impedance $Z$, so wave speed is one. The support alone has mass 32. Splitting its middle gives two free ends and preserves both halves. A split can return a wave to its own source.

A [beam](../../research/aether-trestle/src/span.rs) stores two travelling velocity components per cell. At step $h=1/(64q)$, a line of length $L$ has $L/h$ cells. In one step each component advances one cell. With components $a,b$ its cell velocity is $a+b$ and its strain is proportional to their difference. The cell carries momentum $hZ(a+b)$ and energy $hZ(a^2+b^2)$, including both kinetic and elastic contributions. The Rust arrays pair samples by **time left to the opposite ends**. To recover a displacement rate at one spatial position, pair a forward sample with the reverse sample at the mirrored index in travel order. Summing energy and momentum over a whole line is independent of that reordering. An unloaded terminal reflects velocity with the same sign. All endpoint inputs are taken before any outputs replace them.

## Solve all three bodies together

Let $x=H-P$, $y=R-P$, $r=(x,y)^T$ and $g=x-y$. The Coulomb limits for static and sliding contact coincide. Define

$$
K=\begin{pmatrix}k+c&-c\\-c&l+c\end{pmatrix},\qquad
w_i=v_i'-v_P',\quad i\in\{H,R\}.
$$

The hand and ruler springs have constants $k,l$ and the link has constant $c$. A prime denotes the new state. Use $r'=r+hw$, spring force $s=K(r+hw/2)$, and signed friction $F_i\in f_i\,\mathrm{Sign}(w_i)$ with $\mathrm{Sign}(0)=[-1,1]$. Each attached terminal has a viscous slip resistance equal to the line impedance. For incoming component $a_j$ the outgoing component is $v_j'/2$. The impulse on the body is $J_j=hZ_j(a_j-v_j'/2)$. A disconnected body has $Z_j=0$.

$$
m_i(v_i'-v_i)=J_i-h(s_i+F_i),\qquad
m_P(v_P'-v_P)=J_P+h\sum_i(s_i+F_i).
$$

The link cancels out of the foot equation. The foot coordinate in the CSV is a laboratory integral of $v_P'$ and never enters the force law.

Eliminate the new foot speed by summing the three equations. With $d_j=m_j+hZ_j/2$, $D_m=\sum d_j$ and $d=(d_H,d_R)^T$, the two relative velocities have coefficient matrix

$$
A=\mathrm{diag}(d)-dd^T/D_m+h^2K/2.
$$

The first two terms are positive definite because the foot has positive mass. The dry graph is monotone. Equivalently the solution minimizes a strictly convex quadratic plus $h\sum_i f_i|w_i|$. This gives a unique update even on the boundary of sticking. The solver tries the two stationary faces before selecting a sliding quadrant. The [independent calculation](../../tools/trestle/reaction.rs) goes back to three equations and tries all nine combinations of stick and signed slip.

## The price of motion

The mechanical energy of a site is $\sum m_j v_j^2/2+r^TKr/2$. Dot each impulse with the corresponding **new** velocity. The midpoint spring term gives the exact change in stored elastic energy. Each port delivers net flux $hZ(a^2-b^2)$ with $b=v'/2$. The difference between this flux and its work is $hZ(a-b)^2$. For the whole circuit the three nonnegative losses per step are

$$
Q_{\rm dry}=h\sum_i f_i|w_i|,\qquad
Q_{\rm slip}=h\sum_j Z_j(a_j-b_j)^2,\qquad
N=\tfrac12\sum_jm_j(v_j'-v_j)^2 .
$$

The bath receives the first two. $N$ is dissipation introduced by the integrator. It is recorded separately. Each external filter multiplies an outgoing component by $\alpha$ after contact, diverting $hZ(1-\alpha^2)b^2$ and $hZ(1-\alpha)b$ of signed momentum. Reversal thus carries an impulse bill even when its energy bill is zero. A released slip joint carries no stored energy. An ideal release costs no work in this model. In [147 main runs](costs.csv) the largest absolute energy and momentum residuals were below $2.7\times10^{-20}$ and $5.0\times10^{-18}$ respectively.

## What can be known about later waves?

A stationary-looking sample can be followed by an echo. The laboratory tries several sufficient tests with no future drive, topology change or filter, except for the explicitly continuous interception below.

### Energy relative to a translating equilibrium

Choose one common velocity $U$ from total momentum divided by mass and a static strain $z$ at each site satisfying $|(Kz)_i|\le f_i$. A line in this comparison carries $U/2$ each way. After the feed lifts, A and its complete line are separate. The tighter B and C calculation includes the entire direct line even when free at C. One common comparison velocity also works for disconnected pieces.

Let $D$ be the energy of the difference from this equilibrium, using velocities relative to $U$, strains relative to $z$ and line components relative to $U/2$. Subtract the two updates. Slip, numerical dissipation and the monotone dry reactions give a nonincreasing $D$. The directional radius of any measurement $a^T r$ about $a^T z$ is at most

$$
\sqrt{2D\,a^T K^{-1}a}.
$$

The compliance factors for the hand and gap are $(l+c)/[kl+c(k+l)]$ and $(k+l)/[kl+c(k+l)]$, respectively. The implementation uses $D(1+10^{-8})+10^{-30}$ and adds $10^{-14}$ to the radius. A whole interval inside one band fixes its sign even while the bodies move. A straddling interval says nothing. Preloaded equilibria here are comparison states only.

### Locking one or two triples

* **C, support only.** If C is already sticking, bound the next incident component relative to $U/2$ by the larger of the current forward peak and $\sqrt{D/(2m_{P,B})}$. The latter bounds every future emission from B. For C of total mass $M$ and a peak $A$, the magnitude of common acceleration is at most $Z(A+\sqrt{D/(2M)})/(M+hZ/2)$. If the current springs and the inertial demand on both sliders stay inside the dry limits, a common next speed solves the contact equations. Induction applies. This test requires the intact support and a free or missing direct terminal at C.
* **Both feet after lifting the feed.** With both triples sticking, enclose their speeds and twice every remaining travelling component in an interval. Each new common speed is a convex combination of the old speed and the doubled incoming components. New doubled emissions are just these speeds. Free reflection and the equal join preserve the enclosure. Each required dry force is affine in the old speed and three incoming values. Check all 16 corners at B and at C. Positive slack on both gives a forward invariant with fixed internal extensions.
* **Isolated retreat.** In `only` and `level_only` the collector keeps removing every later forward wave. Once the forward line is empty and C sticks, the maximum future common acceleration is $Z|v_P|/(2M+hZ)$. Common speed can only decay. Check the same two dry limits against that bound. A moving uniform state generally fails to survive a permanent collector. The first two tests are inapplicable to that intervention.
* **Separated and unexcited.** In `level_split` no signal enters the C component at any time. Its zero initial state stays zero.

For `cut` at nominal resolution the joint box first passes at a sampled time of 704. The omitted case passes at 272. The isolated hand passes the local test at 16. On the equal receiver, `level_cut` and `level_omit` pass the box at 2,112 and 896. These are laboratory checks at chosen intervals. No mass knows when they pass.

[First apparatus](future.csv) · [Return apparatus](bounds.csv) · [Common motion](common.csv). The inequalities apply to the specified discrete equations in exact arithmetic. The reported evaluations use binary64 with small safety margins, without a validated enclosure of roundoff. Neither an exact stopping time nor a continuum limit is inferred.
