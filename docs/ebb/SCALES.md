# Nothing has happened yet. There is no next event.

[Replay the drawings](index.html#first) · [Prediction](ACCUMULATION.md) · [Ordinary finite launches](FIELD.md)

The general solver always has finitely many drawing pieces. Every change removes at least one. An evolution engine built around that fact could confuse a constraint on its input with a property of the aether.

## A field with no resolution parameter

On the unit circle, set u(0) = 0. At each x in (0,1) let w be the largest integral power of two no larger than x, and `y=x/w−1`. Let B be the linear interpolant through `(0,0), (¼,1), (¾,−1), (1,0)`. The launch is a function of phase alone.

```text
u(x) = A(w) B(y)             A(w) = w h(w) / 4.
```

For the four choices below the amplitude tends to zero and the absolute slope is bounded. Each launch is Lipschitz continuous. There is no incident jump and the total energy is finite. The launch contains a highly organized sequence of scales. We did not derive that organization from random data.

Why can a part of the solution be followed separately? Every interval [w,2w] contributes zero momentum. The initial primitive rises above its value at the left endpoint and returns to that minimum at the right. At an endpoint the unmodified label gives both minimum primitive and zero distance in [the action](ACCURACY.md). Every other label costs more at finite time. The endpoints are therefore stationary characteristics. No boundary condition is installed between intervals.

Inside one interval the downward slope is −h. It focuses at `τ = 1/h = w/(4A)`. The two rising pieces then fill the interval with a standing shock at its centre. For t ≥ τ,

```text
J(t) = w/(t+τ)
K(t) = w³/[24(t+τ)²]
K(τ) = w A²/6.
```

This also constructs the limit without needing a first entry in a queue. Finite truncations set the small tail to zero. The exact fields agree everywhere else for all time. The omitted intervals shrink to zero measure and their velocities remain bounded. The weak equation and the entropy inequalities pass to the limit by integrating against smooth periodic tests. At fixed t > 0 the limit is defined interval by interval, including the case of a countable simultaneous focus.

## Four orders of arrival

Let `w=2⁻ⁿ`, n = 1, 2, … . The indices describe the proof. No index enters the local evolution rule.

| h | Dates of the first folds in the interiors | What a queue encounters |
| --- | --- | --- |
| w | 2, 4, 8, 16, … | Every wait is finite. There is no last fold. |
| 1 | 1 at every scale | One date with countably many shocks |
| 1+w | 2/3, 4/5, 8/9, … | Infinitely many before one, no final entry below one |
| 1−w | 2, 4/3, 8/7, … | Infimum one. No first fold. |

In the last row **nothing has folded at one**. For any ε > 0 there are infinitely many folds before 1+ε. Picking the minimum in a finite drawing will always return a date. The last [52-level drawing](scales.csv) nominates 1.0000000000000002. The full field has no such nominee. Numerical refinement alone could never prove this assertion.

For `h=c+d w` the energy omitted after n resolved halvings, with `z=2⁻ⁿ`, is

```text
z³ (c²/7 + 2 c d z/15 + d² z²/31) / 96.
```

It follows by summing `w³ h(w)²/96`. The [208 drawings](scales.csv) have all been evolved with the general solver. The [second calculation](../../research/aether-ebb/src/cascade.rs) accepts a physical threshold. It takes no drawing depth.

## What can be felt?

The [mill](MILL.md) takes the local excess over a jump g. On an interval with `r=g/(2A) < 1` it works between τ and `w/g−τ`, receiving

```text
(w A²/6)(1−r)²(1+2r).
```

At or above r = 1 it receives zero. The peak 2A decreases towards finer scales for all four launches. This fact gives a finite calculation of the *entire* useful output for every positive resolvable g. The omitted energy still enters the heat account. [Nineteen stresses per launch](tails.csv) compare that answer with the ordinary 24-level drawing.

At g = 1/32 in the field with no first fold, only n = 1, 2 and 3 can drive the load. It starts at 8/7 and stops at 14. The first physical fold does not exist. The first response does.

The independence of the intervals is fragile. Add `b [min(x,1−x) − 1/4]` to a finite launch. In [84 trials](fray.csv) all 4, 8 or 12 shocks last indefinitely with b = 0. The tested positive tilts leave one and the negative tilts two. Even `|b|=2⁻¹⁶` suffices in these drawings. This is a finite perturbation test. We make no claim that an arbitrary perturbation of the infinite field has either outcome.

## What if even useful work has no first onset?

Take A = 1 throughout. This bounded input has no limit at zero. We pay for the stronger result by losing continuity there. The pieces still have the same primitive minima. Their dates are w/4. With g = 1, each supplies power from w/4 to 3w/4 and does w/12 of work. For any sufficiently small positive t, a productive width lies in `(4t/3,4t]`. Only one or two widths can be active at that instant. No width is first.

The whole circle spends 1/6 of kinetic energy, half as work. Exposure through a date t can be computed without stepping from zero. Sum the closed widths as a geometric series. For active widths add

```text
w/6 − w³/[24(t+w/4)²] − (t−w/4)/12.
```

The [sections](exposure.csv) include the repeated power pattern under halving t. Total work is continuous at zero even though no first productive shock can be scheduled.

Now let each local load retain the motion for a stroke of price p. A width can pay only if w/12 ≥ p. Equality counts because the yield ends at a finite date. A price of 0.01 buys 4 + 2 + 1 strokes at the three largest widths. The [first payment](strokes.csv) arrives at 0.07541233 and the last at 0.30164931. A price of 0.05 buys none, even though the entire medium could afford it. These loads never meet. They cannot pool their balances.

The [specialized Rust implementation](../../research/aether-ebb/src/rough.rs) sums by width and orders the paid outputs. It proves no general ability to traverse infinitely many events. This particular law admits an evaluation that does not require traversing them.
