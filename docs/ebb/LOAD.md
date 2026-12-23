# The late act and the light that paid for it

[Replay](index.html#contact) · [Prediction](DILATION.md) · [Two clocks](CLOCKS.md) · [Mill](MILL.md)

Two clocks whose strokes have run out can still have enough unfinished work between them for a full payment. The late date tells us when they met. It need not tell us when they earned the money.

## What was left in the light?

In the biased launch both shocks arrive at contact with jump `|δ|`. The new jump is `2|δ|`. Exactly `δ²` of optical energy remains. With half shares and the 3/4 output price the combined working credit at contact is `9/8−δ²/8`. This already covers the act for every `0 < |δ| ≤ 1/2`.

Try instead an entire working share and a price of 9/4. Here the combined pre-contact credit is short by `δ²/4`. After contact the remaining motion is `9/(t+1/2)²`. The job has enough credit at `√12/|δ| − 1/2`. At the smallest realized bias this is around 7.80046 × 10¹⁵. At contact itself the deficit was only 4.93 × 10⁻³². Rounding it away advanced the job by more than 10¹⁵ time units. The [three prices](contact.csv) and [numerical audit](ACCURACY.md) retain the distinction.

## Remove the perfect hold

Keep the optical law and the original half share. On a shock between equal expanding slopes m let an unreleased working credit C obey

```text
dC/dt = J³/24 − λ m C.
```

The leakage goes to heat. The clock side is unchanged. This is a new passive constitutive assumption for the load. The [comparison](../../research/aether-ebb/examples/dilation.rs) measures only the first work crossing. It follows a hypothetical unreleased weight to bound all later heights, even if it would have paid earlier.

From local initial jump D and slope m₀ put `r=log(1+m₀t)` and `b=D³/(24m₀)`. Before a merger,

```text
dC/dr = b exp(−2r) − λ C
C(r)  = C(0) exp(−λr) + b [exp(−λr)−exp(−2r)]/(2−λ).
```

At λ = 2 the source term is `b r exp(−2r)`. The derivative has at most one interior change from positive to negative. Test the maximum and invert only the rising part. A finite crossing includes equality. Equality at an unattained supremum gives no stroke.

Put `Y=3/|δ|`. The pooled credit at contact is `(9/4)(Y⁻λ−Y⁻²)/(2−λ)` with the continuous extension at two. Even perfect holding from that moment on could add only `9/(2Y²)`. For every fixed λ > 0 the sum tends to zero as the merger is moved later. Hence for a fixed positive price **a sufficiently late reunion loses its power to act** in this model. The perfect hold was doing real work in the unbounded-delay example.

[Sixteen leakage rates at 51 dates](slip.csv) include the following cases.

| λ | Contact | Held | Highest without release | First payment of 3/4 |
| ---: | ---: | ---: | ---: | ---: |
| 0.1 | 95.5 | 0.750114 | 0.750114 | 95.5 |
| 0.1 | 191.5 | 0.699969 | 0.699969 | none |
| 0.287 | 5.5 | 0.748923 | 0.750196 | 5.775546 |
| 0.29 | 5.5 | 0.746019 | 0.747190 | none |

Leakage need not turn every late event into silence within the sampled range. With λ = 0.01 all 51 contacts pay. The bound concerns the continuum limit.

## Rebuild around a local invariant

Take the weight and clock away. On a shock between expanding slopes m and n define

```text
R = J / √(m n).
```

The jump acquires the factor `1/(ab)` of the [flight](FIELD.md). The slopes acquire `1/a²` and `1/b²`. Thus R is constant on the flight, even with unequal expansion. No initial reading is needed to know its present value.

Let the [material](../../research/aether-ebb/src/gauge.rs) of span ℓ divert a fraction `max(0, 1−(ℓ/R)³)` of the lost power. Close it if either slope is nonpositive. This is the mill with a threshold that rises and falls with the local expansion. It carries no unfinished stroke. The comparison uses an ideal analogue deformation without a reading charge.

For the biased pair R = 3 before contact and R = 6 afterwards. In the tie it stays at three. Choose ℓ = 4.5. The load never turns before a merger. Afterwards it receives 37/64 of all remaining optical energy.

```text
W = (37/64) δ² = (333/64) / (T+1/2)².
```

[Every nonzero realized bias](gauge.csv) gives a positive response, down to 1.14015 × 10⁻³¹. To buy one external act of 10⁻⁶ from that response, a contact at 1535.5 still suffices and the next one at 3071.5 does not. There is no guarantee of an observable bit at a fixed cost for arbitrarily late contact.

## What the gauge cannot establish

* A single triangular launch on period six has R = 6 at its very first focus. It produces the same fraction without a reunion.
* Scaling all widths by two also doubles R. The unadjusted material now turns on both approaching shocks. Halving the widths can make it miss the whole history. [Scale and lone-shock controls](span.csv)
* Measuring the gradients grants a new local instrument. The constant ℓ is measured in **phase units**. Calibrating it again for every new universe would import a ruler. The program keeps it as an explicit material parameter.

An indefinitely late response is possible here because its price in energy falls with the light. A fixed-size service and a finite-resolution reader do not inherit the result.
