# One hand, two histories

[Question before the trial](TESTS.md) · [Input and reader](../../research/aether-yoke/src/blind.rs)

The right end sees a constant velocity 1/4 for half a unit of time. It moves 1/8 and absorbs 1/32. Two different joints can do this. So can **the same joint with a different past**. Here is a construction for the continuum equations that does not require a computer to make their outputs agree.

## What is known

Use a left test velocity A = 1/2 in one transverse mode and a dark right input. Put the soft slide at rest with zero extension and zero drift. Give the two line ends a free bearing with inertia I = 1/8 and drag μ = 0.08. Start it at θ = π/4. A pilot of velocity w = 1/8 presses on the same slide and bypasses the bearing. A separate hidden beam supplies a variable, nonnegative pressure and ends at a dump. At first the reader has access only to the test outlet.

Prepare the bearing **before** coupling the slide. For half a unit send identical velocities to both ends, either +1/8 on both or −1/8 on both. They move the two end coordinates together by ±1/8. The angular force vanishes. The old outputs dissipate the entire 1/64 preparation in each trial. The slider retains a free displacement. This costless retention is a physical assumption. The new reader has no record of the preparation. The fixed final leg to the reader adds the same delay in both runs.

## Prescribe the output, solve for the source

Use u for time at the joint and q for the incident label at the slide. Put z = u − q, g = dq/du. The joint receives left velocity A g. Let X denote its free slider, y = X sin θ the right end, ω = dθ/du, and v = 1/4. For 0 ≤ u ≤ 1/2 require

~~~text
y(u) = y₀ + v u                      y₀ = ±1/8 .
~~~

There is no incoming wave on the right. Its output is exactly the velocity of this end. Substitute the slider constraint into the normal reaction. The terms in ωX² cancel.

~~~text
X′ = 2 A g cos θ
v  = A g sin(2θ) + ω y cot θ
I ω′ = −2 A g X sin θ − (X² + μ) ω
     = −2 v y / sin(2θ) − μ ω

θ′ = ω
g  = (v − ω y cot θ) / (A sin(2θ))
P  = [K z + 2 B (1 − g)/(1 + g)] / g − A² − w²
~~~

Here K = 1/4 and B = 3/4. The last line inverts the pressure law for zero drift. Since q increases strictly, P(u) specifies an ordinary input power P(q) in advance. The absorber never drives the source.

### Can the pumps actually push that way?

Assume |θ − π/4| ≤ 0.1 up to a first exit. Then sin(2θ) ≥ cos(0.2) > 0.98 and 0 < cot θ < 1.224. Dropping damping in the upper bound, integrate 4(1/8 + u/4)/0.98 once and twice. Over this half unit,

~~~text
|ω| ≤ 0.375/0.98 < 0.383
|θ − π/4| ≤ (4/0.98)(1/64 + 1/192) < 0.086 .
~~~

There is no first exit. The smooth equation has a bounded solution throughout the interval. The sign of ω opposes y, so 1/2 ≤ g < 0.752. The lowest pressure bound, even discarding K z, is

~~~text
P ≥ 1.5 (1 − 0.752) / [0.752 (1 + 0.752)] − 1/4 − 1/64 > 0 .
~~~

Both launches still have test light available at the stopping point because q ≤ 0.376. Neither the pilot nor the hidden pressure requires a negative power.

### Do the flights differ?

In the plus preparation θ decreases. In the minus preparation θ increases. Write d for the magnitude of this angular departure. On either side the drive in the equation for d is proportional to |y|/cos(2d), increasing with d in the interval above. Starting with zero d and zero speed, the plus drive has larger |y| for every u > 0. Integrating the speed equation with the same positive damping factor preserves that strict ordering of both speeds and departures. The plus run also has larger cot θ. Hence g₊ > g₋ for u > 0 and z₊ < z₋. The right velocity is identical. Even giving that hand an accurate elapsed time and the entire unrounded velocity over this interval would leave both solutions.

## Recover a conditional measurement

The [local reader](../../research/aether-yoke/src/blind.rs) advances a rack by 1/256 per tooth. The rack records cumulative displacement D and energy E. Each increment obeys (ΔD)²/ΔE ≤ Δu by Cauchy–Schwarz, with equality for constant positive velocity. Let H be the sum of these quotients. It equals 1/2 on the plateau. Without a witness the hand knows only D/(A H) = 1/2.

Reveal the pilot displacement W. Its integrand is w g, so q = W/w. Now the hand can infer the excess flight H − q and a signed conversion D/(A q). The latter is an integrated displacement ratio. A moving bearing can radiate. Squaring the ratio does not give a general transmission probability. The result assumes a calibrated source, a dark opposite input, an initially unextended slide, and a pilot that shares the slide exactly. With variable test velocity, H gives a lower bound on duration and the flight estimate can be low.

## What can be replayed

* The first preparation (`prepare`) brackets the gain of each finite chord, inverts the slide and stores only incident widths and pump powers. The second (`smooth`) integrates the reduced continuous equations above with fourth-order Runge–Kutta, accumulating q and pump energy. It averages the latter over each incident width. Neither preparation gives a trajectory to the forward solver.
* The tapes extend the construction through 9/16 as a guard beyond the last tooth. Then they stop pumping and finish the same half unit of test and pilot launch. Both use the ordinary slide and joint in replay. The energy account includes the tail. It excludes the separate preparation, which was already terminated. The receiver stops earlier on its own displacement.
* In `plus` and `minus` the limiting excess flights are about **0.214770** and **0.246318**. The conversions are **0.876486** and **0.985484**. The bare rack has 33 rows including zero, quantized to 10⁻¹⁰. A visible pilot costs 1/128 at launch. Hiding its readings still costs that much. Removing its light at fixed pump changes the pressure.
* Replaying a finite tape on a finer mesh reveals staircase errors. Crossing the pumps and preparations breaks the match. Following the light beyond the chosen interval can break it too. The claim concerns a local interval with unknown loading. It cannot establish that all histories or all rest frames look alike.
