# The mark left on the giver

[Reprise](README.md) · [Follow-up plan](RESIDUE_PLAN.md) · [Try all 84 cells](index.html#mark) · [Measurements](residue.csv) · [Independent calculation](../../tools/reprise/limits.rs)

There are two springs in the question. The extra spring out on the optical road can be gone. The small mass here has its own spring and has never been on that road. What can it keep from one blow of the pointer?

## Keep the first blow

Let $U(y)=ky^2/2+by^4/4$. A mass at rest can stay at a deflection $y$ if $|U'(y)|\le F$. This equality is tested only at zero speed. An ordinary turning point will not do.

At mesh 64, with $M=1$, $k=0.45$, $b=3200$, elastic contact and $F=0.02$, all four recipients stick on their first excursion.

| Road spring | Stuck by section | Final position | Elastic energy |
|---|---:|---:|---:|
| Present throughout | 1855 | −0.0105717 | 3.51389 × 10⁻⁵ |
| Removed after compression | 1855 | −0.0105805 | 3.52134 × 10⁻⁵ |
| Fitted late | 1666 | +0.00000266754 | 1.60104 × 10⁻¹² |
| Never present | 1666 | +0.00000832170 | 1.55814 × 10⁻¹¹ |

The two weak marks fall below the clearance of $10^{-5}$. None of these four recipients pays the pointer back. Across the 80 settings with contact, all 320 hold. A smaller friction limit of 0.0003 holds 115 and sends 205 back. [All devices](runs.csv) include the three narrow settings with no strike.

For a received energy $E$, the first amplitude $A>0$ solves $U(A)+FA=E$. The first excursion sticks immediately when $U'(A)\le F$. A paid crossing requires $U(A)>FA$. Between those criteria a spring can start back and stop short. The [independent reader](../../tools/reprise/limits.rs) finds the friction thresholds from the [previous experiment](../witness/throws.csv) alone.

| Preparation | Last possible crossing at the limit of zero speed | First-turn sticking begins |
|---|---:|---:|
| Throughout | 0.007416041 | 0.013591121 |
| Removed | 0.007421025 | 0.013600719 |
| Late | 0.000077490 | 0.000126555 |
| Never | 0.000136931 | 0.000223689 |

A centre arrival at zero speed transmits no work. At the boundary use $2U(A)=E$ for the left column and $U(A)+A U'(A)=E$ for the right.

## Give back the blow and keep a trace

For an elastic return to a unit pointer at rest, the recipient leaves the centre with a fraction $(M-1)/(M+1)$ of its incoming velocity. Just below unit mass it bounces. Just above it continues through. Either way, the pointer receives the same **direction**. A little friction can hold the small remainder.

The [second design](RESIDUE_PLAN.md) proposed masses 0.999 and 1.001 at $F=5\times10^{-6}$. The plan requires exactly one return with positive **work** per history. Either direction of motion can transfer positive work. Both materials return all four signs on the first pass, with common readings at 1967–1973. Here is what remains on the **recipient** at time 48.

| History | Pointer at reading | $y$ at 0.999 | $y$ at 1.001 |
|---|:---:|---:|---:|
| Throughout | + | −8.82555 × 10⁻⁶ | +8.81182 × 10⁻⁶ |
| Removed | + | −8.83249 × 10⁻⁶ | +8.81875 × 10⁻⁶ |
| Late | − | +2.43189 × 10⁻⁹ | −2.42703 × 10⁻⁹ |
| Never | − | +7.90358 × 10⁻⁹ | −7.88779 × 10⁻⁹ |

A direction in the residue says little on its own without the material of the recipient. In the matched case $M=1$ the return leaves the recipient exactly still at the origin. There is no static copy.

The residual energy of the late stroke at mass 0.999 is only $1.33067\times10^{-18}$. Subtracting the initial and final energy of the whole apparatus would lose it. Check this degree of freedom locally. With incident pointer speed $v$, compute

$$
E=\frac{2Mv^2}{(1+M)^2},\qquad W=E-2FA,\qquad
L=\left(\frac{M-1}{M+1}\right)^2 W.
$$

Solve $U(z)+Fz=L$ for $z\ge0$ and check $U'(z)\le F$ before using $z$ as the magnitude of a fixed mark. The 48 checks at mesh 64 cover the two masses, four histories, three subdivisions and both friction conventions. Predicted offsets and strains agree within relative error $10^{-10}$. This tests the local computation near zero. It gives no instrument the ability to read that far down.

On meshes 56, 64 and 72 both materials keep a static mark on every road after one correct return each. All six timing conventions agree. The joint test fails on 32, 96, 128 and 256. At 64 the full $7\times12$ grid gives 84 four-history recalls. **50** also keep four nonzero static marks after a single return without a miss. **Zero** of those 50 leave all four marks at or above $10^{-5}$. The run checks every held state for two further time units without light.

## A limit between the samples

This argument came **after** the grid. It applies to the ideal mechanics of [this contact](MECHANISM.md), with the measured incident speeds held fixed. It does not require taking the sign of a tiny numerical difference.

Take the removed and late preparations. Write $s$ for the stronger incident energy and $w$ for the weaker. Both use the same initially resting recipient, the same material and the same constant dry friction. Require a paid first centre crossing against the seated pointer on each road. After that, require actual rest with **no other centre crossing**, including a pass through an empty seat. Allow no other source of work. The material parameters may vary between experiments.

Let $K_i=v_i^2/2$ be the pointer's incident kinetic energy and $\rho=K_w/K_s<1$. The same fraction $M(1+e)^2/(1+M)^2\le1$ reaches either recipient, so $E_w/E_s=\rho$. The fraction reaching the centre is

$$
\frac{W_i}{E_i}
=1-\frac{2F}{U(A_i)/A_i+F}.
$$

Since $U(a)/a$ increases for $a>0$, the weak stroke loses at least as large a fraction as the strong one. On the way back to a seated pointer the common fraction $((M-e)/(1+M))^2$ stays on the recipient. Its remaining energy therefore satisfies $L_w\le\rho L_s$. If this fraction vanishes there is nothing to keep. At $F=0$ the only static position is zero.

For $F>0$, let $B$ be the strong recipient's next turning amplitude after the return. If $U(B)>FB$, it must cross the centre again before it can stick. That would be another payment or an empty pass. Thus

$$
U(B)\le FB,\qquad L_s=U(B)+FB\le2FB.
$$

The weak stroke did reach the centre with positive energy. Consequently $U(B)/B\le F<U(A_w)/A_w$, giving $B<A_w$. Then

$$
\frac{kB^2}{2}\le U(B)\le FB<FA_w<E_w/2\le K_w/2.
$$

Getting from the centre to a final weak offset $z_w$ costs at least $F|z_w|$. This yields the bound

$$
F|z_w|\le L_w\le\rho L_s\le 2\rho FB,
\qquad
\boxed{|z_w|<2\rho\sqrt{K_w/k}}.
$$

At mesh 64, $K_w=5.33523\times10^{-8}$ and $K_s=2.46823\times10^{-4}$. The upper bound is approximately $1.489\times10^{-7}$ at the nominal stiffness. Even at the minimum permitted stiffness $k=0.1$ it is below $3.16\times10^{-7}$.

Of the 83 optical settings, nine send the correct incident directions for all four histories. The other 74 already fail the first requirement. Across those nine, $K_w<8.51\times10^{-8}$ and $K_s>2.46\times10^{-4}$. Rounding both outward gives **less than $6.4\times10^{-7}$** for the final weak displacement, over the entire allowed mass, restitution, cubic stiffness and dry friction range. The [checker](../../tools/reprise/limits.rs) recomputes the inputs for all ten devices and evaluates the bound on every eligible setting. The [atlas](index.html#atlas) shows it beside each eligible preparation.

This is a conditional incompatibility between a clean return and a second legible copy on the giver. Merely observing no second payment before a deadline would be insufficient. Further passes, a different guide, unequal input coupling, another source of motion or a different memory test would require a new argument.
