# The length of a second opportunity

[Keel](README.md) · [Flight](index.html#flight) · [Reach](index.html#reach) · [Ray law](../../research/aether-keel/src/ray.rs) · [Experiment](../../research/aether-keel/src/bench.rs)

The initial light moves **away** from the job. Its source is the hammer. The first useful blow spends some of the recoil. The returning light finds a different road.

## What one ray costs

Use one spatial coordinate increasing from reflector to die. The medium carries a ray at speed $c$ in its own coordinates. For energy $E$ and direction $d=\pm1$ the signed momentum is $dE/c$. Bodies have Newtonian kinetic energy. This hybrid is a constitutive law of the simulation. The [protocol](PROTOCOL.md) identifies the historical question and later ingredients.

An emitter of mass $b$ and velocity $v$ receives impulse $I=-dE/c$. Its supply pays $E+I(v+I/(2b))$. At an absorbing surface the impulse is $dE/c$ and the local heat is $E-I(v+I/(2b))$. At a reflecting surface let $j$ be the positive magnitude of impulse. The outgoing ray reverses direction with $E'=cj-E$. Momentum conservation then holds by construction. Energy requires

$$
\frac{j^2}{2b}+(c+dv)j=2E,\qquad
j=\frac{4E}{c+dv+\sqrt{(c+dv)^2+4E/b}} .
$$

Use $I=dj$. An impulse on the hammer changes pair drift by $I/T$ and relative speed by $I/m$. The [spring, matched waves and two inelastic contacts](MEMORY.md#three-bodies-and-two-ports) take care of the rest. A held reflector is a separate control. The clamp takes $2dE/c$ momentum with no kinetic gain. Reflection into the open measurement port ends a trip. Nothing on that port comes back for free.

## A single emission

Put $H=S=0$, $D=1/16$ and the far end at $-L$. Start all four bodies at rest. Choose hammer mass $m=1/8$, seat mass $B=2$, die mass $M=1/2$ and end mass $R=1$. Preload is 1/8, stiffness 1, side coupling zero, $c=4$, $E=0.72$. The front port remains coupled. There is no incident signed wave. These are dimensionless choices from an exploratory search. The [search boundary](CHECKS.md#how-the-example-was-selected) matters.

The hammer sends light to the left. It takes 0.18 momentum and 0.1296 kinetic energy. The supply pays **0.8496**. The hammer strikes at 0.054831186, delivers 0.038607718, and lands back at the moving seat at 0.627071128 in the two principal trials. The pair and the die then coast at different speeds.

For initial end velocity $v_R$, the outbound time is $L/(c+v_R)$. At the turning event $(t_1,X_1)$ the end takes its impulse. The next arrival is the first solution of

$$
X_1+c(t-t_1)=H(t).
$$

This equation follows the hammer through every intervening contact. The length actually flown on return is $H(t)-X_1$. The simultaneous separation of endpoints is $H(t)-X_R(t)$. The mirror is free to move after turning the light. These lengths need not agree.

| Free experiment | 111/64 | 112/64 |
|---|---:|---:|
| Turn at | 0.433593750 | 0.437500000 |
| Return at | 0.877262596 | 0.885160700 |
| Distance flown on return | 1.774675384 | 1.790642800 |
| Separation at return | 1.927790914 | 1.945135968 |
| Gap to die at return | 0.166737518 | 0.167783151 |
| Maximum relative advance | 0.167305777 | 0.167305777 |
| Advance less gap | +0.000568259 | −0.000477374 |
| Second impact | 1.103053989 | absent |
| Second work | 0.000161555 | 0 |

The visible energy triple in both runs is **0.72 → 0.660448785920 → 0.379045226338**. The first number is emitted, the second has turned at the far end, the third has turned on the moving hammer into the exit. Total axial energy alone cannot establish that the second job happened. Flight time, differential radiation and a later examination of the bodies are separate observables.

| Energy at the cut | 111/64 | 112/64 |
|---|---:|---:|
| Both useful contacts combined | 0.038769273 | 0.038607718 |
| Seat heat | 0.002367283 | 0.002367373 |
| Differential wave output including variance | 0.332894073 | 0.333152846 |
| Axial escape | 0.379045226 | 0.379045226 |
| Remaining mechanical energy | 0.096524145 | 0.096426837 |

Each column sums to the price within rounding. At the cut the hammer has seated, the die is pulling away and the far end is receding. With no further injection there is no later meeting. The [positions](path.csv) are sampled from each continuous trajectory. [length.csv](length.csv) carries the unrounded budgets.

## The last possible return

Consider the region where the return comes after the first seat landing. Let the pair speeds just before and after the returning kick be $V_1,V_2$. Let the die speed be $U$ and suppose $V_1<V_2<U$. A return at time $r$ sees gap $G(r)=D(r)-H(r)$, growing at rate $U-V_1$. At that instant the spring is closed. Give the hammer the actual impulse $j$. Allow a hypothetical unimpeded excursion $q(s)$ starting with $q=0$ and $\dot q=j/m$. The most it can close is

$$
A=\max_{s\ge 0} \left[(V_2-U)s+\beta q(s)\right] .
$$

While extending, the relative velocity strictly decreases. The maximum occurs where $\beta\dot q=U-V_2$, provided the initial velocity exceeds that value. On contraction the gap grows. Work requires **strictly** $A>G(r)$. Equality only gives a tangent. A diagnostic in [survey.rs](../../research/aether-keel/src/survey.rs) finds the maximum from the two exponential modes. No contact decision uses it.

The last possible return on this branch is

$$
r_* = r+\frac{A-G(r)}{U-V_1}.
$$

At the default energy $r_*=0.881554893408$. For a mirror initially at rest with the hammer starting at zero, $2L_*=cr_*-H(r_*)$, giving **1.742866550163**, between 111/64 and 112/64. This is a local threshold. At short lengths the return can join the first attempt before any work occurs.

## Which motion changed the answer?

| Timing or load | At 111/64 | At 112/64 |
|---|---|---|
| Free, actual ray | 0.877263 · two | 0.885161 · one |
| Old time, `scheduled` | 0.867188 · two | 0.875000 · two |
| No-hit time, `ghost` | 0.888571 · one | 0.896267 · one |
| End clamped | 0.877263 · two | 0.885161 · two |
| Absorb on return | 0.877263 · one | 0.885161 · one |
| Divert the return | one | one |

**What the first impact does.** The no-hit timing control puts the die 4,096 units further away in a second calculation with the same launch. It takes only that arrival time and replays the same returning packet against the **real struck rig**. Without the first impact the hammer recedes further. At 111/64 the borrowed time loses the second blow. The impulse of the first job shortened the road relative to emission alone.

**What releasing the supports does.** The old-time control applies both encounters after $L/c$ each. The bodies still pay the impulses. At 112/64 it invents a second opportunity. Both timing controls violate the actual intersection condition by design. They are laboratory interventions. The free device has no such scheduler.

**What the return does.** Diverting the return prices the outgoing ray as escaped energy. Its intersection time is retained as a reference. Absorbing deposits less impulse than reflecting. Clamping the end saves recoil energy. All three controls change a physical boundary.

## The next ray

Hold $L=112/64$ and start the reflector at rest. In all eleven tested masses the return arrives at 0.885160700. The ray has already turned when the reflector begins to retreat. Raising $R$ from 1 to 1.5 increases the returning energy from 0.660448786 to 0.679212586 and restores the second blow. The threshold here is bracketed by sampled masses.

After 1.5 further time units, put a new free lamp of mass 1/2 one unit to the left of the reflector. It sends 1/4096 energy to the right. For $R=1$ the end approaches this lamp at speed 0.345112196. The pilot comes back with 0.000290237. This time the flight as well as the energy depends on the earlier kick. Repositioning the pilot at a common gap controls the initial distance. It is a laboratory preparation. See [132 mirror trials](mirrors.csv).

## More light, fewer second blows

On the free grid $L=i/64$ for $i=1,\ldots,192$, the default energy gives two blows for **6 through 111**. Returns 6 through 79 precede the seat landing. Returns 80 through 111 follow it. At $E=0.88$ two blows occur for **4 through 88**, including only 83 through 88 after landing. The corresponding late threshold falls to 0.697864294068. Stronger launch also accelerates the departing die. A larger supply need not enlarge the region where the second job succeeds.

These counts describe this grid. They are neither probabilities nor a monotonic law across materials. [Second energy](power.csv) · [First material and late failure](tail.csv) · [Independent integrator](CHECKS.md)

[Close the exit](CIRCUIT.md) to test a second reflection from the same moving end, or [move the whole experiment](CIRCUIT.md#moving-the-whole-experiment) at fixed energy and fixed price.
