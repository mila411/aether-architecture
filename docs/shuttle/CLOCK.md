# Which part of a clock tells the time?

[Shuttle](README.md) · [Try the contacts](index.html#clock) · [First proposal](PROTOCOL.md) · [Clock in Rust](../../research/aether-shuttle/src/clock.rs)

Mount two masses on a translating guide. Displace only the left mass with an initial impulse. The right mass has no instruction to begin. Its first movement is the arrival of the left disturbance. A pitch is one unit of travel at the end of the guide. The two ends have neither a shared zero of time nor access to a simultaneous picture of their positions. We supply equal transverse pitch units, a direction, an empty line and two known contact laws.

## The guide and the mass

The medium carries a disturbance at unit speed. The supports move along the line at U with fixed separation L in the medium. The laboratory knows their two delays and half the round trip D.

~~~text
τ+ = L/(1−U)        τ− = L/(1+U)       2D = τ+ + τ−
L  = D(1−U²)        τ+ = D(1+U)        τ− = D(1−U)
~~~

The second line is how we **select different specimens** for equal round trips. No dynamic law contracts a moving body. The clock uses D = 1. Flight times must occupy positive whole cells in the [solver](../../research/aether-shuttle/src/flight.rs). Off-grid requests fail. The medium still has an integration step and a rest frame.

Let X be transverse mass position, v its rate and Y the adjacent guide end. Write b for outgoing velocity amplitude and a for the other end's b delayed by its flight. Through amplitude g is between zero and one. With unit sliding friction and unit guide impedance our contact law is

~~~text
b = v/2        M v′ = g a − b        Y′ = g a + b        X′ = v
Y − X + J = M v                     J = M v(0) .
~~~

An impulse J = 1 starts the left mass of 1/2 at speed 2. The right mass of 5/4 starts at zero. Input ends here. The work equation is

~~~text
(g a)² − b² = (M v²/2)′ + (g a − b)² .
~~~

An implicit midpoint at each contact gives the same accounting over a step. Both incoming motions are taken from the past before sending. [Glass](glass.csv) adds kinetic energy, energy in all guides, slip heat and absorbed meter work. Together they recover the initial energy, one in the main preparation. Auxiliary lanes carry positive work even if no one uses the reading.

## When the instruments are silent

Set g = 1. The velocities are bounded by the energy. The square of each acceleration is integrable by the slip loss. After the first arrivals the accelerations are uniformly continuous, since the delayed velocities have bounded slopes. Hence the accelerations tend to zero. The two speeds approach one another, because a flight is finite and the difference between a speed and its delayed value tends to zero. An invariant fixes their common limit. Integrals use zero prehistory.

~~~text
J = M_L v_L + M_R v_R
    + ½ ∫[t−τ+,t] v_L(s) ds + ½ ∫[t−τ−,t] v_R(s) ds
V = J / (M_L + M_R + D) .
~~~

The integral of the right mass equation gives X_R + 2M_R v_R = X_L(t−τ+). Insert this in the position identities above.

~~~text
X_L − X_R  →  (τ+ + 2M_R) V
Y_L − Y_R  →  (τ+ − D) V = U D V .
~~~

Thus equal late pitches of the **guide ends** are separated in medium time by t_R − t_L → UD. A left signal sent one outward flight before a right event and received one return flight after it has its midpoint UD earlier than the right event. The mechanism tends to that same pairing. Unequal masses change the rate and the mass reading. No rule drives a dial toward a declared midpoint.

For U = 1/4, V = 4/11. At the cut of 64 the ends have moved 23.330579 and 23.239669. The eighth pitches differ in time by 0.250000008. In this limiting design every optical comparison lane is dark. The laboratory can still read both sides.

## Paying for a comparison

At each first arrival reserve amplitude p = √((1−g²)/3) on each of three separate paths. One ends here. Two go back, one of which turns around once more. Subsequent turns are ideal. Each path terminates once. Thus g² + 3p² = 1. Integrating the three local absorbing meters gives d₁, d₂ and d₃ in order of path length. Each is proportional to an integrated outgoing b. Add two appropriately delayed pieces of Y′ to recover two past positions at the instant of a local reading.

~~~text
remote = (d₁ + g d₂)/p = Y_other(t−τ_in)
sent   = (d₂ + g d₃)/p = Y_here(t−2D)
f      = (remote − sent)/(Y_here(t) − sent)
~~~

The reader has just four positions and g. It cannot read the remote position at t. Insufficient light or unresolved travel gives no fraction. These passive readings use the same mechanical units on both sides and known routing of the three lanes. The two contacts can decide how well their motions agree with an echo midpoint. The chosen units of the laboratory do not travel with the light.

| U | Left f at pitch 8 | Right f at pitch 8 | t_R − t_L in the medium |
| ---: | ---: | ---: | ---: |
| −1/4 | 0.499278170 | 0.500903688 | −0.248373929 |
| 0 | 0.499278170 | 0.500903688 | +0.001626071 |
| +1/4 | 0.499278170 | 0.500903688 | +0.251626071 |

Here g = 0.999. [Paired marks](marks.csv) are an audit. The two `marks` commands emit only their own positions. For each hand the eight lines agree byte for byte across these runs on the archive machine. The left and right hands differ from each other. An observer can detect that residual.

The reason is a change of delay. Add δ to τ+ and subtract δ from τ−, shifting every right event later by δ. The right end still wakes on the same incoming motion. Each arrival back on the left has lost the extra δ. Induction along the line gives identical local histories in the continuous equations, with the shifted zero on the right. A known common preparation event, independent length calibration or a local velocity response would change the premises. The [separated bearings](BRIDGE.md) test this last possibility.

## The missing fourth mark

For g < 1 each extra passage attenuates a positive impulse. The integrated mass velocities satisfy X_L(∞) = 2J + g X_R(∞) and X_R(∞) = g X_L(∞). Positivity and the convergent geometric series justify integrating. Both final speeds vanish, so

~~~text
Y_L(∞) = J (1+g²)/(1−g²)       Y_R(∞) = 2J g/(1−g²) .
~~~

At g = 0.78 the limits are **4.107252** and **3.983657**. One contact crosses four. No extension of the run can bring the other to four. At g = 0.999 the different counts at 64 are only a difference at the cut. The solver withholds a numerically ambiguous pitch if the step displacement at its crossing falls below 10⁻¹¹ times the target. It never advances the clock on the basis of the analytic limit.

[Trajectories](rhythm.csv) · [Clock tests](../../research/aether-shuttle/tests/clocks.rs) · [Place a work event inside the round trip](HEAT.md)
