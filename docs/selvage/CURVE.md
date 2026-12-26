# Reading a wind after the last ray

[Selvage](README.md) · [Try the shutters](index.html#arc) · [The prediction](ARC.md) · [Rust reader](../../research/aether-selvage/src/arc.rs) · [Test arrangements](../../research/aether-selvage/examples/curves.rs)

A [stationary source](READER.md#a-stationary-source-for-the-entire-movie) could write an entire transverse history of motion. The two hidden variables were how far the ends had retreated. We gave the reader those positions and took away its regular shutter.

## What an undated curve contains

The input is an ordered list of eight numbers per exposure. X_B and X_C are two transverse vectors, α and β are the unwrapped angles, x_B and x_C are the extensions. There are no times. Both arms occur in the same exposure. The observer has a common transverse convention and the mechanical law. Taking the pictures still costs nothing in this experiment. The [paid optical channel](WORK.md) carries a different observation.

Consider an arc with both incoming waves absent. The plate can be moving and sending waves back. Choose any local parameter λ increasing along the curve. The unknown H = dt/dλ may change at every point. Write rᵢ = dxᵢ/dλ and Fᵢ = |dXᵢ/dλ|²/rᵢ where both rᵢ are positive. The [moving slider law](WIND.md#two-incoming-directions) gives

~~~text
rᵢ/H = mᵢ |dXᵢ/dλ|² / [H²(1 + uᵢ + rᵢ/H)]
mᵢ Fᵢ − rᵢ = (1 + uᵢ) H .
~~~

Opposite directions mean u_B = U and u_C = −U. Divide out H between the two arms. For γ = (1+U)/(1−U) the following equation is linear in three unknown constants.

~~~text
[ F_B    −F_C    r_C ] · [ m_B    γ m_C    γ ]ᵀ = r_B
U = (γ−1)/(γ+1)
~~~

This eliminates an arbitrary common rate. Full column rank determines the coefficients, hence U, under the stated constitutive assumptions. To see what supplies the rank, divide the row by H and use Fᵢ/H = (1+uᵢ+wᵢ)/mᵢ with wᵢ = dxᵢ/dt. Invertible column operations give the three columns 1, w_B, w_C. Three noncollinear pairs of retreat speeds suffice. A common clock rate, a bright reference or a measurement of either mobility is unnecessary in this particular inverse.

The two ends are still compared at the same instant. Two unrelated parameterizations would supply two different H values. A hidden correspondence between the ends is a physical assumption of this experiment.

## What the executable does

The [laboratory](../../research/aether-selvage/src/solver/curve.rs) integrates the original contact and retains positions from birth. It passes no end-of-light marker. The first shutter keeps every position. A second leaves gaps of 1, 3, 2, 5, 2, 1 and 4 integration intervals in a repeating pattern. The third keeps the next position when the sum of squared changes of the six original coordinates since the last accepted position reaches 10⁻⁶. This is a supplied motion threshold, evaluated on a finite grid before rounding. Only the laboratory knows the grid. A separate executable reads the retained coordinates through a pipe.

1. Take nine successive exposures. Choose the coordinate with the largest net change among the six transverse and angular entries. Orient and scale it from zero to one. Reject changes under 10⁻⁸ or normalized spacings under 0.01. Differentiate the degree-eight interpolants at the middle exposure in this local coordinate.
2. Require both longitudinal increments to be at least 10⁻¹¹. Form the two recoil vectors dᵢ with the [same parameter](READER.md#the-six-numbers). In each plane require |Xᵢ′+dᵢ| ≤ 10⁻⁵ |Xᵢ′|. This checks consistency with dark input. A weak enough incident field can pass a finite test.
3. Divide each equation by F_B+F_C. Keep rows whose smaller normalized extension increment is at least 2% of the peak of that quantity across the available clip. This is a retrospective reading. The observer needs the clip. It cannot announce that all useful motion has ended.
4. Require 24 rows. Fit alternate rows with a QR factorization and a second orthogonalization pass. Reject a column whose independent fraction is below 10⁻⁹. Require positive mobilities, a positive time increment and subsonic speeds on both arms. Check the other rows. The largest absolute equation residual divided by r_B+γr_C must be at most 1%. Neighbouring stencils overlap. This checks an equation on withheld rows, without statistical independence.

These choices followed pilot calculations. The [earlier prediction](ARC.md) concerned the continuous law. It did not set the sampling thresholds. An **unresolved** trial lacks an admissible fit. A **residual** trial fails the last check. Neither yields a reported velocity. An accepted residual bounds an equation error, without guaranteeing the same accuracy in U.

## Two ways of being still

Return to the pair in the [opening exhibit](index.html#replay) at U = 1/4. The stationary replay gets the previously calculated input profiles. Compare a separate stationary twin with the same flat launch as the moving rig. The prepared light is oblique in all three cases.

| What the reader gets | Moving | Stationary replay | Stationary twin |
| --- | ---: | ---: | ---: |
| Six positions, equal intervals, flat drive assumed | 0.249999254 | 0.249996623 | 0.000011 |
| Eight positions, all rows, cadence hidden | 0.249999928 | rejected | 0.000000027 |
| Eight positions, gaps | 0.249999943 | rejected | 0.000000015 |
| Eight positions, motion shutter | 0.249999939 | 0.000014556 | −0.000000048 |

For these eight-coordinate runs the laboratory took 1,024 steps per unit through age 5 and rounded to 16 decimal places. The motion shutter sent 1,739 positions from each of the first two worlds. The fits used 90 and 94 qualifying rows. A 3% fall of launch speed leaves the moving reading at 0.249999948. An orthogonal pair gives no reading. At U = 3/8 the dark part of the trace is missing at age 5. Extending the cut to 8 gives 0.375000107 with the motion shutter. At −3/8 the same shutter still fails.

The smaller stationary slides can move too little between exposures to resolve their changes accurately. For that replay the worst withheld error was 7.40% with all positions, 6.59% with gaps and 0.169% under the motion shutter. More frequent sampling need not help this derivative. The [138 trials](arcs.csv) contain 76 accepted, 25 rejected on residual and 37 unresolved results. The largest absolute error among accepted results was 0.002976, rounded up. Those counts describe the selected grid.

## The old light

Remove the oblique preparation. Feed the actual [Whorl departures](MECHANICS.md#the-source) to the translating rig. Use the same reader and keep the exposure open until age 16. An exact closed stroke can leave the first mount spinning forever at the pivot while the second device coasts in the dark.

At U = 1/4, the shutter with gaps yields **0.250000235** for either sign of the old spin. A level inquiry, a reversed inquiry and the clipped stroke all fail. Each leaves a lever at the first mount and light on the road. Asking another question can remove the dark interval that made the wind readable.

Of [105 trials](old.csv), 12 gave a reading, all on the two closed preparations. There were 22 rejected residuals and 71 unresolved trials. The motion shutter read 0.113942 at U = 1/8. Even the accepted fit was wrong by about 0.011. No negative velocity passed this particular screen. In a [laboratory control](../../research/aether-selvage/src/arc.rs) take the derivatives directly from the mechanical law on a dark interval and vary their common scale from row to row. For the closed positive preparation all seven velocities from −3/8 to 3/8 then fit to within 10⁻⁷. Failure to estimate the tangent can hide an available distinction.

## Two dark instruments

Scale each longitudinal readout by sᵢ and both transverse readouts by c. Substitution in the linear equations gives

~~~text
m̂ᵢ = mᵢ sᵢ² / c²                     γ̂ = (s_B/s_C) γ .
~~~

A common longitudinal factor cancels. At U = 1/4 the ratios 1, 3/5 and 9/25 make the same motion read as +1/4, zero and −1/4. This effect has a mechanical counterpart. Start a second linkage **at rest in the medium**, with the same transverse positions, angles and angular rates as the moving one during the dark interval. Its bearings are moving. On each side let g = 1+u and set

~~~text
L* = L/g                  x* = x/g                 m* = m/g² .
~~~

In the dark the transverse and angular equations lose their dependence on the sliders. They have the same solution with the same initial state. The stationary slider has w* = w/g because w(g+w) = m|d|². Both ends must remain subsonic in their own installations. The original bound m|d|² < 2(1−u) need not imply the second bound m|d|² < 2g². The [control](../../research/aether-selvage/tests/arc.rs) includes an inadmissible stationary copy.

Now follow a ray back to the source support. It meets the moving support at t+(L+x)/g. Its signed displacement rate there is g b, where b = −d/(g+w) is the wave in the medium coordinate. The stationary guide gives the same arrival age t+L*+x* and the same rate −d/(1+w*). The waves between the ends can differ while the comoving supports receive the same light.

In [24 coast trials](coast.csv) we took the first integration step with both launch coordinates above 1.01 and started two independent one-unit continuations. Six velocities and four step sizes gave largest discrepancies below 1.5 × 10⁻¹⁴ in return age and 4 × 10⁻¹⁷ in signed rate at the supports. The largest raw wave discrepancy exceeded 0.01 in every trial. The equivalence concerns rays emitted during the dark continuation. Earlier returns, the original preparation, mechanical costs and an observer with a common ruler are outside it.

## Another light

Suppose a separate fresh installation with the same material and readout scales accepts two nonreflecting pulses of equal reduced dose E = ∫|e|² ds. For each complete pulse the [slider equation](WIND.md#two-incoming-directions) integrates to Δxᵢ = mᵢ E/(1−uᵢ). Let hᵢ be the observed extension divided by the corresponding fitted mobility m̂ᵢ. Then hᵢ = c² E/[sᵢ(1−uᵢ)], so γ = √(γ̂ h_B/h_C).

This extra preparation recovered the assigned speeds to within 10⁻⁶ across the [22 ruler trials](rulers.csv). The two travelling energies in the medium frame can differ even for equal reduced doses. The calibration used the full final extensions of a separate crossed drive, with no extra rounding beyond floating-point arithmetic. Unequal doses multiply the recovered γ by √(E_B/E_C). Here the promise of a common ruler has moved into a promise about light. What if the needed information is [already in the first illumination](OVERLAP.md)?

The experiment has a preferred medium frame. What disappears depends on the evidence one can carry between the two sides of the machine.
