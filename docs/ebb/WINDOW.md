# The first light in an empty window

[Try it](index.html#window) · [Prediction](EMPTY.md) · [450 comparisons](window.csv) · [The numerical failure](ACCURACY.md#an-aperture-in-the-dark)

The little [bump](CLOCKS.md#first-separate-four-silences) got dimmer to arrive later. We can keep the peak speed, total energy, momentum, phase circumference and even the entire distribution of velocities fixed. It still takes arbitrarily long to answer a very local question.

## A generous grant

Give the listener a permanent aperture `−1/2 ≤ x ≤ 1/2`, unlimited resolution in space and time and a clock that never stops. Allow the listener to know that four triangular disturbances are present and tell it their full velocity histogram. Only the experimenter knows the arrangement. This is a control with a stronger instrument than anything in [the standby experiment](CLOCKS.md).

On a period of twelve place the [four triangles](../../research/aether-ebb/src/preparation.rs) of the [plan](EMPTY.md) over the following bases. Each is zero at both ends. Between the fourth and the first there is a flat part of length four. Use `|b| ≤ 1/8`.

| Start | End | Midpoint velocity | Integral |
| ---: | ---: | ---: | ---: |
| 1−2b | 3 | +1 | 1+b |
| 3 | 5 | −1 | −1 |
| 5 | 7−2b | +1 | 1−b |
| 7−2b | 9−2b | −1 | −1 |

In every launch four phase units have velocity zero. The other eight give uniform density four on [−1,1]. The momentum vanishes and the energy is 4/3. Changing the sign of b exchanges the widths of the two positive triangles. Even a complete histogram of the initial light cannot recover b.

## An interval of exact rest

Integrate the initial velocity from the window to obtain the periodic primitive Φ. The window is level at zero. The only other possible minimum is at five, with value b.

For b ≥ 0, the label at x in the window minimizes `Φ(a) + (x−a)²/(2t)` uniquely for every finite positive t. Any competitor has strictly positive cost. The velocity at x is identically zero. Shocks elsewhere can continue to spend energy. At b = 0 two survive, with total motion `16/[3(1+t)²]` after the focus at one.

For b = −d < 0, negative values of Φ occur only on the two rising velocity ramps around five. On the left, the primitive is `−d+(a−5)²/2`. Let D = 5−x. Completing the square in the action gives the best possible cost, label and incident velocity there.

```text
cost       −d + D²/[2(t+1)]
label       5 − D/(1+t)
velocity   −D/(1+t)
```

The first tie with the still label occurs at `T(x)=D²/(2d)−1`. At the tie the offset from five is at most `2d/4.5`, well inside the ramp. Earlier, even the unconstrained quadratic minimum is positive.

For the right ramp the denominator of the primitive is `2(1+d)`. In this lift the nearest candidate on the right is the point five itself. The next copy to the left is centred at −7. Even its unconstrained favourable ramp gives a date no earlier than `6.5²/(2d)−1−d`, later than the whole crossing and both sets of samples. More distant copies cost more. The shock sweeps the window from right to left. The velocity at its exact location has two traces.

| d | Right edge | Centre | Left edge |
| ---: | ---: | ---: | ---: |
| 1/8 | 80 | 99 | 120 |
| 1/16 | 161 | 199 | 241 |
| 2⁻⁵² | ≈ 4.56 × 10¹⁶ | ≈ 5.63 × 10¹⁶ | ≈ 6.81 × 10¹⁶ |

Given any finite observation horizon H, take `0 < d < 4.5²/[2(H+1)]` within the allowed range. Both histories are exactly zero over the entire aperture through H. A decision made there on the evidence so far has to be the same. The statement quantifies over a continuum of launches. If a positive lower bound on d is known, the listener can use it. If the entire initial field is disclosed, a single primitive comparison decides the question.

Global rest is another question. With the given energy the listener already knows that the **whole** field was moving. The earlier [bump versus equilibrium](stillness.csv) addresses the case in which this information is withheld.

## The cost of the news

On the crossing, `D=√(2d(1+t))` and `J=2d/D`. The power available to a local load is `J³/12`. Integrate over the window using `dt/dD=D/d` to find

```text
loss in the window = (2d²/3) (1/4.5 − 1/5.5) = 8d²/297.
```

Even if one detector could collect the entire loss over its width, any fixed positive price eventually exceeds it. A mark can become harder to afford at a fixed total launch energy.

## Where the measurements end

The [two instruments](../../research/aether-ebb/examples/action.rs) read both edges and the centre just before and after the predicted arrival, at 31/32 and 33/32 of T. On the negative side they also invert their own readings inside that bracket. Fifty magnitudes and three signs, including the repeated zero control, give 450 rows. The 150 moving rows have a maximum relative date error below 10⁻¹⁵ for each method against the expression above. The other rows contain `none` in the arrival columns. The proof of rest is the action inequality. The finite readings are checks on it.

Keeping the same place to watch was a gift. The [next test](STAMP.md) gives away even more, the complete optical field after a job.
