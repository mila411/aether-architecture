# The line remembers a length

[Temper](README.md) · [Ports](MECHANISM.md) · [Checkpoints](reserve.csv) · [Two ends](BALANCE.md) · [Rust](../../research/aether-temper/src/lib.rs)

A flow increment $\delta_f=hr e'$ can spend arbitrarily little per unit of travel. Dividing remaining energy by a fixed yield force no longer bounds that travel. There is a different bound. It uses the fact that the lines retain a signed displacement even when no mass moves.

## An invariant without a counter

Put $w=(1/2,-1,-1/2)$. Sum over the **contents** of the two arms, including both directions, not just the samples arriving at their ports. Define

$$
I=h\left[\sum_{\rm left}(AB-BA)-\sum_{\rm right}(CB-BC)\right] - w\cdot y .
$$

Substitution of the four departure rules gives change $h(v'_A/2-v'_B-v'_C/2)$ in the line term. The head term cancels it. The code computes $I$ for inspection from current cells and positions. No step stores or consults it. Creep, sliding, heat and integration loss all preserve this identity in real arithmetic. Physical rewiring of an arm or externally replacing a head need not preserve it.

## Future motion at a checkpoint

For positive return springs let

$$
D=\frac{L_A+L_C}{2Z}+\sum_i \frac{w_i^2}{k_i},\qquad
\lambda=\frac I D,\qquad y_i^*=-\frac{w_i\lambda}{k_i}.
$$

The minimum mechanical energy at this $I$ is $E_*=I^2/(2D)$. To see it, set speeds and contact strains to zero and set every cell in the order $AB,BA,CB,BC$ to $(+,-,-,+)\lambda/(4Z)$. Use the positions above. The state obeys the charge constraint. Expanding the quadratic energy around it gives a cross term $\lambda\,\Delta I=0$. The remainder is a sum of nonnegative squares. Static line energy is real in this model.

Mechanical energy can only decrease. With $G=E_{\rm mech}-E_*$, the following inequalities apply at every later step without new inputs.

$$
|y_i-y_i^*|\leq\sqrt{2G/k_i},\qquad
|p_i-y_i^*|\leq\sqrt{2G(1/k_i+1/K_i)} .
$$

The second follows by bounding $(y_i-y_i^*)-e_i$ in the same quadratic form. It bounds distance from a centre. It does not bound accumulated travel. The code adds $10^{-9}(1+E_{\rm mech})$ to the nonnegative gap as a numerical margin. This is a diagnostic around floating-point checkpoints. The proof concerns the exact discrete equations. There is no interval certification of every rounded update.

## Does this state have to be reached?

For fixed finite arms with fixed $h>0$, all $k_i,d_i,r_{0i}>0$ and finite passive parameters, the limiting positions and offsets **are** $y^*$. No assumption that the head is already quiet enters the dynamics.

1. Dissipation has a finite sum. In particular $\sum_n hd_i(v'_{i,n})^2$ and $\sum_n hK_i r_{0i}(e'_{i,n})^2$ are finite. Thus every speed and elastic deflection tends to zero, including on steps that slide. Every position changes by $o(1)$ over any fixed number of steps.
2. Write $a=BA$ at A and $c=BC$ at C. The two end impulse balances imply $2Za=k_Ay_A+o(1)$ and $2Zc=k_Cy_C+o(1)$. The arrivals therefore also change by $o(1)$ over one flight. At B the two values are $AB=-a+o(1)$ and $CB=-c+o(1)$. A return flight then gives $a=-c+o(1)$. This excludes a permanently travelling mode hidden from all three lossy heads.
3. Set $\lambda_n=-4Za$. The B equation gives $k_By_B=\lambda_n+o(1)$. All heads and cells have the minimum-energy form above up to $o(1)$ with $\lambda_n$ replacing $\lambda$. There are finitely many cells. Hence $I=D\lambda_n+o(1)$ fixes the limit.

This argument supplies no rate uniform in mesh size, no continuum limit and no last crossing when a limiting value is exactly on a band edge. Heat and the record of energy lost to the stepper need not agree between two histories with equal $I$.

## A contact whose flow is stopped

In a control with $r_{0A}=0$ the slider can still move. To certify a stationary offset $p_A$ from a checkpoint forward, use the balanced zero-wave state with $F_0=-p_A/(1/k_A+1/K_A)$, $y_A^0=-F_0/k_A$, $e_A^0=F_0/K_A$. Other coordinates vanish. Measure the quadratic gap $G_0$ relative to this state. For fixed $p_A$ the linear cross term is zero.

An uncapped trial step cannot increase this gap. Thus its trial force magnitude is at most $|F_0|+\sqrt{2K_A G_0}$. The temperature of either local reservoir stays below the greater of the two current temperatures plus $G_0/\min(C_s,C_b)$. Conduction mixes the temperatures, and the total heat that can be added under fixed offset is bounded by the free energy. If the trial force bound is strictly below even the cap at this worst temperature, the trial must be the actual step. Induct. Otherwise `held_a()` declines the stronger bound. It makes no prediction of sliding.

With this certificate and positive rates at B and C, replace $k_A$ by $\kappa_A=k_A+K_A$ and put $s_A=K_Ap_A/\kappa_A$. Elsewhere $\kappa_i=k_i$ and $s_i=0$. Repeat the line argument with $y_i=s_i-w_i\lambda/\kappa_i$ and $\lambda=(I+s_A/2)/D_\kappa$, using $\kappa$ in $D$. The offset at A stays $p_A$. The code omits `limit_y` where its hypotheses fail.

## What length buys

A single velocity at otherwise empty heads has $I=0$. Every purely mechanical return in the flowing, damped chamber must eventually yield to a blank band. A preload $y_A=-8$, $e_A=2$ gives $I=4$. In the table below B starts with the optical kick $v_B=+7.212178426\ldots$. All other speeds, all waves and both thermal reservoirs of each head start at zero. With ordinary springs, $Z=2$ and equal one-way flights $L$, the B limit is $8/(L+3)$. Both histories can have a bright early return.

| $L$ | Limiting B | Consequence |
|---|---:|---|
| 3 | 4/3 | At $q=16$ and time 4096, B's offset radius is 0.14437. A is inside −2/3 ± 0.14437. Both A marks are gone and both B marks are protected by the budget. |
| 4 | 8/7 | Eventually above the edge. |
| 5 | 1 | At $q=16$ B enters the hand band 4,815 times through time 2048, counting the original. Across seven meshes the counts run from 4,792 to 4,819. |
| 6 | 8/9 | The early return will leave the band. |

In the held copy of the first case, A retains $p_A=-10$ and B has offset centre 0 and radius 0.14443. At $q=128$ the flowing B radius is still 0.83221 at time 4096. That late snapshot alone could not certify survival there. The rows with lengths 319 and 321 in [reserve.csv](reserve.csv) shift each flight by one sixty-fourth on either side of the critical value. No number of crossings at the middle value establishes infinite recurrence.
