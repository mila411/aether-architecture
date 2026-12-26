# Two bearings with a field between them

[Shuttle](README.md) · [Prediction](BRAKES.md) · [Bearing law](../../research/aether-shuttle/src/bridge/contact.rs) · [Light in transit](../../research/aether-shuttle/src/bridge/road.rs) · [Experiments](../../research/aether-shuttle/examples/bridge.rs)

[Selvage](../selvage/MECHANICS.md) applied a twist and a rotation to two transverse displacements at one point. Keep the twist on the right, the divider on the left. A disturbance must now propagate in **either** direction to reach the other constraint. No step evaluates a joint scattering matrix across the gap.

~~~text
                                   b →                twist β
feeder B → slide → divider α   ═══════════════════   ← slide ← feeder C
                  ↙       ↘        ← l                     │
              shaft L      matched power line ────────→ shaft R
                  ⇄        report and return lines         ⇄
~~~

The supports keep a finite separation L and translate together. Each slide takes up extra feeder length locally. Its extension does not change the support separation in this construction. The lines have the [same two flights](CLOCK.md#the-guide-and-the-mass). The final arrow to the right shaft carries work already coupled out at the divider. Neither shaft can read the far state.

## Continuous equations

Use two transverse components, J for a positive quarter turn and R for a plane rotation. On a feeder use its own positive direction toward the slider. Write u = U on B, −U on C. Its initial length is F, additional length x, w = x′, source origin t₀ and source velocity e. X is local transverse displacement. A returning velocity is written −d. A matched source takes that return away.

~~~text
s = t − t₀ − (F+x)/(1−u)            f = e(s)/(1−u)
a = (1−u−w) f                       X′ = a − d
P = (1−u−w) |f|²                    Rₚ = |d|²/(1+u+w)
w = m (P + Rₚ)                      plain slide of mobility m
~~~

P and Rₚ are the incident and reflected pressure terms. Retain a subsonic slider, with zero speed on a fixed slide. Feed from [Whorl via Selvage](../../research/aether-shuttle/src/bridge/feed.rs) for the inherited experiment. The calibration uses finite unit-duration velocities (0,1) and (−cos 0.713,−sin 0.713). These and the pitch-triggered second question are prepared sources.

Let p = l(t−τ−) reach the left, r = b(t−τ+) reach the right. The adjacent bridge end on the left has position Z. The twist sets the right end to Y. The constraints and their transposed reactions give

~~~text
left   κ = α′/2        d_B = κ Z                b = κ X_B
       Z′ = p+b        H = a_B+d_B              K = p−b
       A =  cos α H + sin α K                   torque = X_B·K − Z·H
       B = −sin α H + cos α K

right  λ = β′/2        Y = R(β) X_C
       d_C = λ J X_C − R(−β) r
       l = R(β) (a_C + λ J X_C)                torque = −(J Y)·(l−r)

both   I θ″ = torque − μ θ′                    or clamp the angle
~~~

A and B here denote velocities of the two **outputs**. The second use of B is local to that equation. The leading labels on X and d identify feeders. The zero-flight equations give Z′ = Y′. When they start together this recovers the point constraint. In the actual stepping code each flight is strictly positive.

## Work through a moving support

The feeder identity separates the slide from translation.

~~~text
P − Rₚ = u(P+Rₚ) + w(P+Rₚ) + |a|² − |d|² .
~~~

The first term on the right is signed external support work. The slide dissipates the second. The residual goes into the contact. For example, on the left add |p|² and recover |b|², |A|² + |B|², rotor kinetic change and μ α′². The right has no output loads at the twist itself. A bridge characteristic carries reduced power |b|² or |l|². For a laboratory energy flux across the translating section divide by 1−U or 1+U respectively and include the corresponding support work. The code uses **reduced work** consistently on the support, including the load and report lines.

In [spans.csv](spans.csv) `taken` sums the two integrals of (1−u)P. Its ten destinations from `reflected` to `work_r` include (1+u)Rₚ, both slide losses, angular drag, kinetic energy, three amounts in flight, absorbed reports and both work counters. A brake’s loss is part of slide loss. There is no second credit for the catch inside a shaft. A separate [return account](SHUTTLE.md#the-return) follows that subset. The guide clocks have their own initial impulse and ledger.

`reserve` clips negative unused input to zero and adds kinetic energy, the bridge and the travelling load. Already committed reports cannot power a future shaft. `deficit` records integration overspend separately. The numerical classification compares each current work and its maximum further increment to price with a 0.00025 allowance. `open` is permitted. This is a finite-mesh screen. It supplies no interval proof for continuum tails.

## A finite step

Each cell transports a strip of constant pieces. Cut at arrivals and solve for local leading and trailing fronts by bisection of retarded source age. Use a fixed point for the midpoint, with incoming history held fixed. An ordinary midpoint rotation need not preserve the endpoint geometry. Use the chord of the rotation for the reaction as well as the displacement. Write Δ for the piece duration, ω for midpoint rate, ξ = ωΔ/2, c = cos ξ, s = sinc ξ, j = ωs and η = sin² ξ/(1+c²). Positions and rotations on the right-hand sides are midpoint values.

~~~text
left   W = (Z,−X_B)             E = (a_B,p)
       (d_B,−b) = c j W/(1+c²) − η E
       (H,K) = c [E − (d_B,−b)] + j W
       torque = −s W·(H,K)

right  d_C = c [j J X_C − 2 R(−β) r]/(1+c²) − η a_C
       l = R(β)[c(a_C−d_C) + j J X_C] − r
       torque = −s (J R(β) X_C)·(l−r)
~~~

In both cases d = d₀ − η a. For a plain slide set q = w/(1−u), k = (1−u)/(1+u), z = m/(1−u)², D₀ = d₀ − η e and I₀ = |e|². Solve the positive root, avoiding cancellation.

~~~text
k [1 + z(1−η²) I₀] q²
+ [1 + z((1−k) I₀ − 2k η D₀·e)] q
− z (I₀ + k |D₀|²) = 0 .
~~~

Other brakes use a separate force bisection. Unresolved fronts, failed convergence, supercritical speed or a broken work account stop the run. The laboratory checks the integrated output positions and Y−Z = ∫ in-flight l − ∫ in-flight b. It recomputes the final in-flight accounts from the actual strips. [Tests](../../research/aether-shuttle/tests/bridge.rs) change one input at a time, reverse the two local updates and challenge the apparatus with a front inside a cell.

## Three attempts to imitate the moving apparatus

1. **Reuse the old source.** At t = 12 compare with the point solver. For the translating preparation, reducing D from 1 to 1/1,024 takes the final two-angle error from 0.567206 to 0.000169. Reuse the stationary source composed for the point apparatus without refitting. Its angular error against the moving bridge falls from 0.251555 to 0.000097. [Short links](collapse.csv) support the point limit over this interval. At full length the old replay fails.
2. **Prepare a dark continuation.** In the translating run use the left cut at 6 and the right cut at 6.25. For a stationary continuation scale F and x by 1/(1+u) and mobility by 1/(1+u)². Copy the rightward strip sent over [5,6] and the leftward strip sent over [5.25,6.25]. Start new work accounts while retaining what is in flight. Compare the two histories with their local offsets for twelve further laboratory units. Preserve the strips and both poses match. Reverse their order **at fixed integrated displacement and energy** and the maximum pose gaps reach 0.05584 and 0.03638 at n = 256. With undisturbed strips but fresh left light, the left gap reaches 0.37860. [Dark comparisons](dark.csv) use time −1 for a maximum. This is an auditor's preparation from past motion, including a later slice of the target. A single snapshot of the bearings would omit part of that preparation.
3. **Change the material in advance.** The moving reference uses U₀ = 1/4, F = m = 1, inverse inertia 10, μ = 0.04 and zero initial angles. Give each example its own equal-trip bridge. Trigger both springs by their own first pitches. A third pitch can release a second left ramp of velocity (0.4,0.8) lasting 5/8. No table of motion drives the imitation.

## Two live brakes

Generalize the [stationary proposal](BRAKES.md). Use a = 1−u, bₛ = 1+u, k = a/bₛ. A subscript 0 denotes the reference. Choose h = k₀/k, H = max(1,h), F = F₀ a/a₀ and m = m₀ (a/a₀)² H. Fit a local speed scale equal to bₛ. Oppose retreat with the additional force

~~~text
(1−1/H) P  +  [1 − h(1+w/bₛ)/(H(1+h w/bₛ))] Rₚ .
~~~

Both coefficients are nonnegative for retreat. Substitution gives the reference equation for q. Thus x/a, retarded age and the incoming factor 1−q agree. The earlier prediction about a Doppler factor applies to this incoming factor. The reflection returning to the outer source still has a factor 1/(1+kq). A calibrated slide, heat or a return at the outer source can distinguish these materials.

Changing τ+ shifts the right history. The clock supplies this shift at release. The extra on the outbound leg cancels the deficit on the return. For equal local solutions up to the next arrival the same argument applies again. This gives a family of equivalent **restricted** observations assuming unique subsonic local responses, the same scaled preparations and corresponding initial histories. The tuning constants use knowledge of the target. These are different instruments.

| Stationary comparison with the extra question, n = 256 | Largest pose gap | Largest work gap |
| --- | ---: | ---: |
| Retuned brakes, lengths and local starts | 9.73 × 10⁻¹⁵ | 4.77 × 10⁻¹⁵ |
| Remove the optical brakes | 0.003434 | 0.001193 |
| Keep the target launch dates | 0.210153 | 0.119368 |
| Keep the target feeder lengths | 0.407546 | 0.151338 |

The [copy measurements](copies.csv) compare 3,841 points per contact here. They include transverse position, adjacent guide displacement, angle, rate, reduced slide, accumulated work, catch, sent and received light. In the first comparison the largest **unscaled** slide discrepancy is 0.672008 and the heat discrepancy is 0.002730. [Let the divider feel that heat](HEAT.md).
