# What the medium is allowed to do

[Experiment guide](README.md) · [Protocol](PROTOCOL.md) · [Numerical audit](ACCURACY.md) · [Rust](../../research/aether-ebb/src/field.rs)

## A debt to optics

In Chapter I of [Huygens, *Treatise on Light*, pp. 17–19 and 22](https://www.gutenberg.org/files/14725/14725-h/14725-h.htm), regular wave spacing in a drawing is a convenience. Many motions can involve the same portion of ether. The account also requires waves to cross without hindrance. [Maxwell, *Ether*, ninth edition of the *Encyclopædia Britannica*](https://en.wikisource.org/wiki/Encyclop%C3%A6dia_Britannica%2C_Ninth_Edition/Ether_%282.%29) considers the constraints of transverse vibrations on the medium.

Here we keep the question of concurrent motion. We spend two of those optical requirements. A scalar phase velocity has no transverse polarization. A meeting can be irreversible. In particular the transformation below permits a **loss** of optical motion just where the historical crossing argument asks that the two signals survive. This is a proposed law inside a digital aether. Neither author supplies it.

As a control let the resultant profile translate at a common speed, `u(x,t) = u₀(x−t)`. The distance between every pair of characteristics stays fixed. A continuous launch has no new jumps, hence no work at the loads used here. Two translated preparations can overlap at launch, and a pulse can pass a fixed probe. Removing the appointed encounters did not itself create new ones. [Probe comparison](stillness.csv)

## The concession

[Landfall](../landfall/FIELD.md) took a multiset of amplitudes and offered a quartet an opportunity to turn. The new field has a **cyclic order** x of circumference L. Its arbitrary cut can change. An observer has no persistent address at a particular phase. A phase difference nevertheless has a magnitude. That restores a substantial part of the structure removed in earlier experiments.

The initial state is a single signed function u₀. Components used to draw it carry no labels into evolution. For finite inputs Rust joins consecutive samples by straight lines, including the closing segment. One can also supply unequal widths and downward jumps. Upward jumps require a resolved rarefaction and are rejected. There are no fronts on the input list of a continuous launch. A sharp change of slope is a drawing corner.

The laboratory grants a time parameter, units, a choice of sign, a deterministic equation and a rule for collisions. It supplies no spacing of meetings, number of light quanta, attempt rate or random seed. A change of launch can change the answers. The [infinite examples](SCALES.md) deliberately put correlations on all scales into the launch.

## A candidate law

Use the entropy solution of the inviscid Burgers equation on the circle. The characteristic and shock rules are standard. See [Ketcheson, LeVeque and del Razo, *Burgers’ equation*](https://www.clawpack.org/riemann_book/html/Burgers.html) and [Bec and Khanin, *Burgers turbulence*, section 2.1, equations 2.5 and 2.9](https://arxiv.org/pdf/0704.1611#page=4). The interpretation of u as light-bearing motion and the way its losses operate a device are the experiment.

```text
u_t + (u²/2)_x = 0
x(t) = b + t u₀(b)                 before a crossing
M = ∫ u dx                          conserved
K = ∫ u²/2 dx                      available above drift K − M²/(2L)
```

On a smooth part with initial slope m the slope is `m/(1+mt)`. A negative extremum of the initial slope gives the first focus at `−1/min m`. A flat launch has no such date. At a smooth isolated first focus a finite jump may take time to grow. An entire straight descending portion can focus at once. Once characteristics would cross, keep a single compressive discontinuity. Its velocity is the average of its traces.

For incident values l > r, jump J = l − r and shock speed V = (l+r)/2, the kinetic energy flux is u³/3. The rate lost at the shock is

```text
(l³−r³)/3 − V (l²−r²)/2 = J³/12.
```

A birth or instantaneous contact has zero duration and releases no separate lump of energy. If two unfinished strokes can be added at contact, all the energy for that immediate act was taken earlier. Each apparatus diverts a specified part of the loss. The unused loss becomes heat. Neither heat nor the attached apparatus changes the chosen entropy solution. This last one-way coupling is another assumption.

## From this shape to its next change

Let s start at the current shape and set `a=√(1+m s)` and `b=√(1+n s)` for the slopes m on the left and n on the right. Until either piece disappears, integration of the average-speed law gives

```text
displacement         s [l − J a/(a+b)]
instantaneous jump   J/(ab)
left labels consumed J s / [a(a+b)]
right labels         J s / [b(a+b)]
loss through s       J³ s (1 + 1/(ab)) / [6(a+b)²].
```

Differentiating the displacement gives the average of the two advected traces. Differentiating the loss gives the cube of the instantaneous jump divided by twelve. The equal-slope case is regular. These expressions also cover a smooth boundary by taking J = 0.

Both consumed label widths are monotone. A piece disappears when the two sets of consumed labels first cover it or when its last free width collapses. [Flight](../../research/aether-ebb/src/field.rs) solves for that first date. It uses an equivalent difference of boundary positions to protect very thin remaining widths. The bracket and bisection evaluations introduce no interactions or detector samples. Surviving portions are used to draw the next field. When the boundary passes a bend, the number of shocks may stay fixed. If there is no later change, [Flux](../../research/aether-ebb/src/flux.rs) integrates to infinity. For a positive jump between expanding slopes the total loss is `J³ / [6(√m+√n)²]`. At least one slope must be positive in this tail. The terminal motion approaches uniform drift.

## What varies when the drawing stays the same?

The eight velocities `1, −2, 0, 1, 3, −1, 0, −2` on a period of six give [seven stages](visits.csv).

| Time | Shocks | Motion K |
| ---: | ---: | ---: |
| 0 | 0 | 4.5 |
| 0.1875 | 1 | 4.5 |
| 0.25 | 2 | 4.206312 |
| 0.375 | 3 | 3.584158 |
| 0.795736 | 2 | 2.536670 |
| 2.093750 | 2 | 0.882019 |
| 3.187310 | 1 | 0.641268 |

The last shock fades over the whole remaining future. The [192 controls](controls.csv) change the cut, reverse both phase and velocity, boost the motion uniformly, subdivide the drawing or add components that cancel. Every run gives the same first focus, eight paid ticks and two jobs. The analogue work varies by less than 3 × 10⁻¹⁴. Uniform drift changes what an absolute velocity meter can see.

A different resultant matters. On period six let N identical triangular waves have amplitude `1/√N`. Their total energy is `1/N` and their first focus is at `1.5/√N`. In the [last ripple](ripple.csv), 1,024 shocks arrive at 0.046875. A load of stress 1/4 never opens. Small energy controls neither the first meeting nor its multiplicity.

## A bound on everything still moving

The maximal upward slope at positive time t is at most 1/t and all jumps point down. An entire phase turn can recover at most L/t. Thus every jump is at most L/t. A constant threshold g puts the last possible work no later than L/g.

For uniform x and `z=u(x+h)−u(x)` the mean of z is zero, and z lies between `−(L−h)/t` and `h/t`. Average the product of the two nonnegative distances from these endpoints. It gives `mean(z²) ≤ h(L−h)/t²`. Averaging over h makes the left side twice the velocity variance. Consequently

```text
0 ≤ K(t) − M²/(2L) ≤ L³/(24 t²).
```

A single rising ramp with a downward jump approaches equality at late times. The [143 cuts](budgets.csv) check the bound on eleven launches. It is useful when the accountant knows t and L. The client has neither. The bound says nothing about work already held outside the light.
