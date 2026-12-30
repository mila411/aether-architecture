# A road that relaxes

[Skein](README.md) · [Section update](../../research/aether-skein/src/path.rs) · [Shared ports](../../research/aether-temper/src/lib.rs) · [Retention](BOUND.md) · [Resolution](#a-failure-under-refinement)

## The loan and the invention

[Maxwell’s discussion of a relaxation time](https://gilles.montambaux.com/files/histoire-physique/Maxwell-1867.pdf#page=6) concerns gases. [Roylance’s treatment of linear viscoelasticity](https://eng.libretexts.org/Bookshelves/Mechanical_Engineering/Mechanics_of_Materials_%28Roylance%29/05%3A_General_Stress_Analysis/5.04%3A_Linear_Viscoelasticity) separates creep under load from the decay of stress under fixed strain. These are two different bench tests here. [Braeck, Podladchikov and Medvedev](https://arxiv.org/abs/0805.3292) study a continuum with temperature-dependent viscosity and thermal runaway. Our mobility has a finite ceiling.

The two directions and a matched impedance follow the practice of [digital waveguides](https://www.dsprelated.com/freebooks/pasp/Digital_Waveguide_Theory.html). [First-order allpass interpolation](https://www.dsprelated.com/freebooks/pasp/First_Order_Allpass_Interpolation.html) supplies the frozen delay calculation. We choose a normalized state to keep the energy accounting valid even when the coefficient changes.

We supply the coupling of these ideas, every material number, the two paths, the heat law, the clock of the solver and the meaning of a mark. The mechanical wave is our representation of motion in the light-bearing medium. The old optical preparation supplies a velocity scale. There is no electromagnetic field solve and no assertion about a material in nature.

## Three contacts and two arms

~~~
 A      toward B →      B      ← toward B      C
 o ════════════════════ o ════════════════════ o
        ← toward A             toward C →
~~~

All three heads obey the [same contact update as Temper](../temper/MECHANISM.md#the-contact). Each describes a pair with relative position $y$, speed $v$, elastic displacement $e$, skin heat $S$ and backing heat $U$. The offset is $p=y-e$. The energy in the moving head is $(m v^2 + k y^2 + K e^2)/2$. Ordinary values are $m=k=1$, drag $1/2$, $K=4$, cold yield force 16. Each nominal arm has impedance $Z=2$ and one-way flight $L=3$ unless specified.

The local contact evaluates its law at the **previous** skin temperature. With $\phi=S/(8+S)$ the inverse time is $(1+15\phi)/2$ and the yield force is $16/(1+3\phi)$ in the ordinary head. Once the velocity and force have been solved together, viscous flow and dry sliding heat the skin, drag heats the backing, and heat conducts implicitly between capacities 8 and 64. The new [press](PRESS.md) changes the centre mass, cap and sensitivities.

Use $h=1/(64q)$ and put $L/(2h)$ sections in each arm. Read four old arrivals $ba,ab,cb,bc$, where $ab$ travels from A towards B. The three force drives are $2Z(ba,ab-cb,bc)$ and port resistances are $(Z/2,Z,Z/2)$. Each port delivers work $h(D-Rv')v'$ to its head. With $v'$ the newly solved speed the departures into the arms are

$$
A\to B=v'_A/2-ba,\quad B\to A=cb+v'_B/2,
$$

$$
C\to B=v'_C/2-bc,\quad B\to C=ab-v'_B/2 .
$$

Those four values and old neighbour outputs are the only inputs to the sections. There is no path-wide update from the state of a head. A wave cannot traverse a second section in the same step. The solver still supplies a shared integration step, topology, the number of sections and an orientation. The chamber has no tick counter, integrated creep, initial signs, read flag, target or copy of a lost mark.

## Creep without a permanent set register

Both arms count sections **from the outside towards B**. One section receives $f$ from the outer side and $g$ from the centre side. Write $s=f-g$ for signed elastic compression and $j=f+g$ for the common mode. The energy in the incident pair is $2hZ(f^2+g^2)=hZ(j^2+s^2)$. The stress scale is $Zs$.

Heat density $H$ belongs to this particular section. A unit of reference length has heat capacity $C=1$. The rate and local creep increment are

$$
\theta=\frac H{C+H},\quad r=r_0(1+\alpha\theta),\quad x=hr,\quad
d=2hr(s-d/2)=\frac{2x}{1+x}s.
$$

Send $u=f-d/2$ and $v=g+d/2$ to the delay stage. Their sum is $j$. Their difference is $(1-x)s/(1+x)$. Here $v$ is a wave sample, distinct from a head velocity. A section covers two reference steps, so the stress update spans $2h$, with a midpoint stress and the old thermal rate. The condition $hr_0(1+\alpha)\leq1$ excludes local overshoot of that stress. Opposite signed compressions can lose energy equally. A pure common mode has no loss at this encounter.

$$
\Delta H=Z(s-d/2)d=\tfrac12 Z\big[s^2-(s-d)^2\big]\geq0.
$$

The lost mechanical energy is exactly $2h\Delta H$. Heat changes the **next** encounter. It stays where the loss occurred. No thermal exchange along the line, source of usable work from heat or additional cost of maintaining a temperature gradient is assumed.

The [coupon tests](../../research/aether-skein/tests/road.rs) isolate the constitutive rule. Clamp a loaded sample at zero further travel. At fixed rate, after $n$ encounters its stress has the factor $[(1-x)/(1+x)]^n$. Instead start with elastic compression 1 and impose $2x/(1-x)$ more travel at each encounter with $x<1$. The final stress is restored each time. The imposed travel grows as the specimen heats and the bench work becomes heat. The test charges loading before relaxation, so this is a discrete load-restoration experiment. Inside a road only the current compression and the resulting heat matter. A laboratory may integrate the signed increments. The material cannot consult that integral.

## What it means to lengthen

The four mechanical samples of a site are its two outgoing values and two internal delay values. The temperature and, when enabled, a local compression estimate set the transit law. For response time $\tau>0$ use $z'=(\tau z+hs)/(\tau+h)$, otherwise use $z'=s$. Before adding the heat of this encounter set

$$
b=\beta\theta-\gamma\frac{z'}{1+|z'|},\qquad
a=-\frac b{1+b},\qquad c=\sqrt{1-a^2}.
$$

Each direction transforms its incoming sample $u$ and old delay state $p_d$ by

$$
\begin{pmatrix}o'\\p'_d\end{pmatrix}
=
\begin{pmatrix}a&c\\c&-a\end{pmatrix}
\begin{pmatrix}u\\p_d\end{pmatrix}.
$$

This matrix is orthogonal on every call. All four stored samples have energy weight $2hZ$. The coefficient obeys $|\beta|+|\gamma|\leq0.4$ and $|a|<1$. The short response variable controls the coefficient only. It has no independent mass, stored work or ability to launch a wave from zero motion. This is a remaining idealization.

At frozen $a$ the transfer function is $(a+\xi^{-1})/(1+a\xi^{-1})$. Its zero-frequency delay in steps is $(1-a)/(1+a)=1+2b$. Count another step to reach the neighbour. The nominal change in low-frequency transit is $2h\sum b$. The first nonzero contribution can arrive earlier than this group delay. When $a$ varies the reported length is a frozen diagnostic. No cells are inserted, no metric is solved, and a sum of instantaneous delays does not predict a moving front. Elastic compression, accumulated rearrangement and effective optical length are distinct quantities here.

| Law | $r_0$ | $\alpha$ | $\beta$ | $\gamma$ | $\tau$ |
|---|---:|---:|---:|---:|---:|
| `ideal` | 0 | 0 | 0 | 0 | 0 |
| `cold` | 1/16 | 0 | 0 | 0 | 0 |
| `warm` | 1/16 | 15 | 0 | 0 | 0 |
| `swell` / `shrink` | 1/16 | 15 | +3/8 or −3/8 | 0 | 0 |
| `flex` | 1/16 | 15 | 1/4 | 1/8 | 0 |
| `quick` / `lag` / `long` | 1/16 | 15 | 1/4 | 1/8 | 1/16, 1/4 or 1 |

When $b=0$ this transform swaps the input into storage and the old stored value into the output. With $r_0=0$ it reproduces the previous line exactly. A regression checks every incident and outgoing sample and all three heads for 4,096 steps in each of three different preparations.

## Closing the budget

At every checked time the sum of mechanical energy, both contact heat stores on all heads, $2h\sum H$ and the cumulative integration loss must match the energy after preparation. The integration loss per head per step is $[m(\Delta v)^2+K(\Delta e)^2]/2$. It is reported separately. Sending that loss back into a thermal state would change the experiment. A second identity checks the change in road energy against work delivered through all three ports and heat generated along the paths. A third checks the old signed strain against creep and the geometry term. [The audit](../../research/aether-skein/src/lab.rs) also checks both heat invoices separately. Probes and artificial removals have [their own boundary](THERMAL.md).

## A failure under refinement

Start with opposing ends and no centre motion. Integrate to 16. Let $a_n$ denote the two-component vector of old arrivals at B. With $a_0=0$ calculate $\sum\|a_n-a_{n-1}\|^2/(4\sum\|a_n\|^2)$. This statistic is sensitive to rapid alternation. It gives no continuum error estimate.

| $q$ | Immediate peak $\lvert y_B\rvert$ | Delayed peak $\lvert y_B\rvert$ | Immediate roughness | Delayed roughness |
|---:|---:|---:|---:|---:|
| 2 | 0.897709 | 0.898008 | 0.000231 | 8.79 × 10⁻⁶ |
| 4 | 0.838339 | 0.898280 | 0.120234 | 2.22 × 10⁻⁶ |
| 8 | 0.088873 | 0.898421 | 0.022102 | 5.58 × 10⁻⁷ |
| 16 | 0.051724 | 0.898494 | 0.063725 | 1.40 × 10⁻⁷ |
| 32 | 0.043053 | 0.898530 | 0.101613 | 3.50 × 10⁻⁸ |

[Shape](shape.csv) keeps all seven laws. [Ripple](ripple.csv) retains both incident components from time 3 up to time 5 on four meshes. The changes are large, nonmonotone and compatible with a closed energy balance. This disqualifies the instantaneous rule as evidence for a mesh-independent response. The press uses `lag` and includes fixed and thermal-only controls. The delayed results remain finite-mesh evidence. [Compare the grids](index.html#grain).
