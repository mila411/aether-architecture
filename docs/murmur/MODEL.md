# Which part of the aether is hot?

[Murmur](README.md) · [The first questions](PROTOCOL.md) · [Mechanical law](../../research/aether-murmur/src/lib.rs) · [Energy meters](../../research/aether-murmur/src/lab.rs) · [Return](index.html#return)

## A question from the old medium

Towards the end of [*Ether*, Encyclopaedia Britannica, ninth edition, 1878](https://ether-wind.narod.ru/Maxwell_Britannica_Ether_1878/Maxwell_Britannica_Ether_1878.pdf#page=6), J. C. Maxwell asks how molecular vortices could sustain ordered motion without dissipating it into irregular agitation. We take the difficulty seriously in both directions. If the disorder is itself motion of the light-bearing material, can it ever do the work of the light?

Later models suggest two useful distinctions. In [Nyquist's treatment of thermal agitation](https://doi.org/10.1103/PhysRev.32.110), exchange is possible at thermal equilibrium. [Ford, Kac and Mazur](https://doi.org/10.1063/1.1704304) study a bath of coupled harmonic oscillators and the limits under which a particle can exhibit Brownian motion. We borrow the finite oscillator construction. We take no infinite-bath or stochastic limit.

The following tree, constants, launch, definition of a mark and output mechanism are our hypotheses. Maxwell never specified these masses. We represent one transverse polarization mechanically. The model has no electromagnetic field equations, molecular vortex law, relativity postulate or measured natural constants.

## A road with an inside

~~~text
  free end       free end         free end
    |               |                |
  72 pairs        72 pairs         72 pairs
    |               |                |
    A---1---2---3---B---5---6---7----C
        |   |   |   |   |   |   |
        o   o   o   |   o   o   o     one pair apiece
                    |
           hand spring to bench
           separate spring to load
~~~

Each dash stands for one bond. A and C are three units either side of B. The six intervening masses sit a half, one and a half and two and a half units from B. A spring of length $d$ has stiffness $4/d$. B has mass eight, all other visible masses one. The hand measures B against a fixed bench by a spring of stiffness one. The load of mass one hangs directly from B on its own unit spring. A positive load reading means that the load lies above B in the transverse direction. The bench takes impulse at zero displacement. Momentum of the moving parts alone need not be conserved.

The nine road sites carry nine **internal branches**. A, B and C each have a chain of 72 masses with a free far end. The six road sites in between have one each. In every branch each mass is $1/4$ and its incoming stiffness is four. Every spring is bilateral. Propagation, reflection and exchange all follow from the same local turns. The [two output contacts](OPERATION.md) are separate and unilateral.

The hidden degrees of freedom replace Kiln's 222 units of heat capacity. An internal stretch can also be a highly ordered spring. Throughout this construction **internal energy** or **bath energy** means energy on those branches. We reserve **equilibrium** for a probability law [defined separately](EQUILIBRIUM.md). Calling an entire branch hot gives no information about its phase coherence.

## The step

Root the tree at B. Index each spring by the child it serves. For a parent position $x_p$ and a child $i$ write

$$
s_i=\sqrt{k_i}(x_i-x_p),\qquad p_i=\sqrt{m_i}v_i,\qquad
E=\tfrac12\sum_i(s_i^2+p_i^2).
$$

The bench position is zero. Rust's `momentum` accessor returns the mass-normalized momentum $p_i$. To recover impulse units multiply by $\sqrt{m_i}$. The pair order in `State` is the road from A to C, load, then branches from A to C in increasing depth. There are **232 pairs, 464 real coordinates**. No accumulator, origin, local clock, glow flag or random stream takes part in their update.

During a single turn only one mass moves. Let $K$ be the sum of its incident stiffnesses. Form a unit vector $u$ with entry $-\sqrt{k_i/K}$ on its own bond and $+\sqrt{k_j/K}$ on each child's. Then $r=u^\top s$ and the force on this mass is $\sqrt K r$. Over time $h$ use $\alpha=h\sqrt{K/m_i}$ and

$$
p_i'=p_i\cos\alpha+r\sin\alpha,\qquad
s'=s+u\big[(\cos\alpha-1)r-p_i\sin\alpha\big].
$$

This is an exact rotation for the frozen neighbours. Masses at even distance in edges from B can all turn in one pass because none share a spring. The default step $U$ is even half, odd full, even half. One unit contains 32 steps. We also interchange the colours. The fixed-rate map is the object studied here. A finite step is a symmetric splitting approximation to simultaneous spring motion. It provides a shared time grid and a preferred order.

The free map is linear and orthogonal in real arithmetic. Running with reversed speeds, then reversing them again, gives the inverse. Every branch and the load exchange energy with the visible line *only* when the visible mass touching the boundary spring moves. Measure the difference of that spring's energy across its turn. Count positive and negative transfers separately. A branch can give a unit back many times. Never count the gross outflow as available work.

## The intervention

Give A and C normalized speeds $+\sqrt{20}$ each for `like`. Reverse the right end for `unlike`. A single end costs ten. The same price as both on just one end requires $\sqrt{40}$. No other coordinate moves initially. No additional light arrives.

The **intact** experiment is uninterrupted. A separate **cut** at age 32 exports all ten visible pairs and retains every internal pair. The bench removes 0.311670533434 from the like run. It takes the line, both spring extensions *and* both velocities to zero. Holding internal extensions fixed means translating branch positions with their parent when necessary. This is an imposed state preparation. The energy removed is in the book. We do not model actuators that could carry it out. Dates after a cut start at zero.

| Time after cut | Cumulative out | Cumulative back | Road | Hand and load |
|---:|---:|---:|---:|---:|
| 0 | 0 | 0 | 0 | 0 |
| 8 | 4.899847 | 1.800398 | 1.244571 | 1.854878 |
| 10 | 6.628591 | 3.361643 | 1.864818 | 1.402130 |
| 13.5 | 14.437582 | 7.700533 | 4.531955 | 2.205095 |

The last two columns sum to the difference of the preceding two up to display precision. These are [free runs](course.csv) with the finite load installed and no output masses. At 10 the load alone holds 0.569697. An excursion $|s|\ge1$ costs at least half a unit of **potential** energy. The laboratory calls a pair quiet after the first mark if $s^2+p^2\le0.01$. A return requires a later mark of the first sign. The pair has no register for either date.

## Where the signs come together

At any instant the road forces on B are $\sqrt8\,s_3$ and $\sqrt8\,s_5$. Add $2s_{B,1}$ from the first internal bond, the load extension and the negative hand extension. Multiply by the actual speed $p_B/\sqrt8$ for the instantaneous power on the mass. These are [local forces](focus.csv). They differ from the cumulative transfers above.

A second calculation asks which *initial* motion contributes to a later reading. In a free run pull the unit reading $e$ backwards, $w=(U^\top)^n e$. For each initial internal pair $z_j$ the signed contribution is $a_j=w_j^\top z_j$. Superposition applies until the sliders intervene. The laboratory computes this separation. B feels the sum.

| Preparation at release | A | C | B | Six small branches | Load at 13.5 |
|---|---:|---:|---:|---:|---:|
| Like | −0.704351 | −0.704351 | −0.284715 | −0.007120 | −1.700537 |
| Like, negate A | +0.704351 | −0.704351 | −0.284715 | −0.007120 | −0.291835 |
| Opposite | −0.845669 | +0.845669 | 0 | 0 | 0 |
| Opposite, negate A | +0.845669 | +0.845669 | 0 | 0 | +1.691337 |

The projected cosine is the signed sum divided by $\lVert w_{\rm bath}\rVert\sqrt{2E}$. At like release the gain vanishes and the recorded cosine is zero by convention. At 13.5 the cosine is −0.338782. Perfect alignment is unnecessary. Negating a column means negating **both** its coordinates at every depth. This preserves each pair's energy and every interior power $-\sqrt{k} s_j v_{j-1}$ at release. Negating velocities alone instead reverses the currents.

If each *column* independently changes sign, the mean squared reading is the sum of squares of the nine column contributions. If each *pair* independently gets a uniform phase at fixed energy, it is $\sum_j \lVert w_j\rVert^2\lVert z_j\rVert^2/2$. For this example these quantities are 1.074048 and 0.065024. The actual square is 2.891827 to six places. [Inspect all 222 pairs](index.html#inside) · [Individual contributions](sites.csv)

## Releasing the old Kiln

[The transfer](../../research/aether-murmur/examples/murmur_lift.rs) runs the original Kiln at resolution two to 64 and exports its remaining mechanical energy. It retains six contact energies and sums the two travelling populations in each of six sections. At rest a further 128 units in Kiln leave the hand still. In separate copies, two old paid reads give second dry work of zero for like ends and 0.009546 for opposed ends. Levelling the heat to 20 at zero flow gives 0.108157 for both and for the equally warm blank.

To transfer the [18 readings](bins.csv), distribute each skin over eight pairs and each backing over 64. For two directional section energies $a,b$, choose $s=\sigma_a\sqrt a+\sigma_b\sqrt b$ and $p=\sigma_b\sqrt b-\sigma_a\sqrt a$. The inverse squares $(s-p)^2/4,(s+p)^2/4$ return the amounts. This is an assumed change of basis. It does not preserve the old flux law.

One [uniform, still record](lift.csv) then permits peak absolute hand readings of 4.792994 with aligned stretches and 0.066549 with alternating stretches. The old ledger cannot supply the missing sign. There is no unique continuation of the old experiment. Murmur replaces its thermal and dissipative contact laws with reciprocal springs and tests the cost again.
