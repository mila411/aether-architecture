# A sign available to the hand

[Cradle](README.md) · [Interchange the receivers](index.html#exchange) · [Round the readings](index.html#gauge)

Give the observer two displacement readings and two speed readings. It knows its own hand B, the extension `X = L − B`, hand speed u and **absolute** probe speed v. Here absolute means relative to the bench. It also knows the spring constants, masses, tick duration and, in the first trial, the order of the local moves. There is no access to U, V, F, the road columns, the source or a blank. We grant the readout and arithmetic. Neither is a physical memory inside the apparatus.

## One instant, one interval, one recipient

At one instant, hold the four readings fixed. Reverse the signs of both receiver extensions while the port moves. This preserves the energy and reverses the instantaneous receiver pull. The same photograph can precede opposite transfers.

A stronger ambiguity persists for a **named** receiver. Exchange U and V with their attachment strains. Identical masses, strengths and couplings make this a symmetry of every tick. The hand sees only their sum. In seed 0 at equilibrium, over the first unit U gains 0.103402 and V loses 0.056593. Exchange them and U pays. The net remains +0.046808. The pair's common motion and the entire central movie agree in real arithmetic. [Change one attachment](accounts.csv) to 4.04 to test the assumption.

There is no such symmetry reversing the **total** while keeping both ends of every tick unchanged in this calibrated model. In fact one complete interval suffices.

## First reconstruction

Use subscripts 0 and 1 for consecutive tick endpoints. Let `ΔB = B₁−B₀`, `d = X₁−X₀`, `ΔL = ΔB+d`, `K = Σ λ_i² k_i` and `Ω² = 1+K`. For B, `β² = (18+K+4)/8` with the central column present, omitting 4 if absent. The half-step receiver turns do not move B or L.

During one uninterrupted harmonic move of length s with a fixed equilibrium point, the displacement is `tan(ωs/2)(v_in+v_out)/ω`. In two equal half moves sharing a middle speed, their difference therefore uses just the two outside speeds.

In hand-first order, B moves by `b₁`, L moves once and B completes its travel. During the probe pass its initial force is `F₀−X₀ + Ω² b₁` with `F₀` defined at the start of the road passes. The velocity update gives

~~~text
b₁ = (ΔB + tan(βh/4)(u₀−u₁)/β)/2
F₀ = X₀ + Ω(v₁ − v₀ cos(Ωh))/sin(Ωh) − Ω² b₁
legs = (−b₁, ΔL, b₁−ΔB)
~~~

[Scale](../../research/aether-cradle/src/sight.rs) also handles probe-first order. First infer probe travel `l₁ = (ΔL + tan(Ωh/4)(v₀−v₁)/Ω)/2`. The middle probe speed is `Ω l₁ / tan(Ωh/4) − v₀`. Use that speed at the end of a half probe turn to infer the pull, then the legs `(l₁,−ΔB,ΔL−l₁)`. With either order, integrate [the three payments](MODEL.md#what-we-book-as-work). This recovers even the two gross columns under this substep convention.

In seed 0 after the like writing, the calibrated observations recover all 4,096 active tick signs. Taking the wrong order reverses 33 of them. A 0.01 grid on all four readings with the right hand-first order reverses 101 and loses 1,215. We count a payment as active when its magnitude exceeds `10⁻⁹`. [Meter experiment](meter.csv)

## A better conditioned identity

Inferring an intermediate speed from noisy positions, then a force from that speed, divides the error by a small time **twice**. Use a whole tick instead. Define

~~~text
T = tan(Ωh/2)/Ω        S = tan(βh/2)/β
G = Ω² tan(βh/4)/β     R = 1/cos(Ωh/2)
H = (v₀−v₁)/(2T) − (X₀+X₁)/2
~~~

Write W as travel times negative mean receiver pull. In hand-first order the single probe turn gives `ΔL = T(v₀+v₁)`. Substitute it and `b₁` into `W/d = Kd/2 − F₀` for nonzero d. In probe-first order the single B move gives `ΔB = S(u₀+u₁)`. Between the two half probe turns it changes the probe's equilibrium by ΔB. The terms containing that jump cancel in the mean pull. The product form includes zero travel.

| Order | Travel d | Negative mean pull | W |
|---|---|---|---|
| Hand first | `X₁−X₀ = T(v₀+v₁)−ΔB` | `H + G(u₀−u₁)/2` | product |
| Probe first | `T(v₀+v₁)−RS(u₀+u₁)` | `H` | product |

For the second row, composing the half turns gives `v₁ = v₀ cos(Ωh) + (F₀−X₀) sin(Ωh)/Ω + Ω ΔB sin(Ωh/2)`. Eliminating the pull in the displacement equation gives the displayed travel. The formulas require adjacent samples on the stated clock. The telescope breaks with [missing dates](BLIND.md).

## When to withhold the sign

[Gauge](../../research/aether-cradle/src/gauge.rs) assumes rounding to the nearest multiple of q. A reading lies within q/2 of its recorded value. Intersect the travel interval `X₁−X₀ ± q` with the applicable second expression. Its radius is `q(T+1)` for hand first and `q(T+RS)` for probe first. In the latter case also require the hand travel intervals to intersect. The force radius is `q(1+1/T+G)/2` or `q(1+1/T)/2` respectively. Take the four corner products. If the order is hidden, keep the hull of every compatible answer. If the interval contains zero, withhold the sign. An empty intersection rejects the model for these readings.

These are outer bounds in real arithmetic. The implementation adds a scale-dependent floating point guard. This is a numerical check, without machine-verified interval rounding. Consistency does not establish that the assumed law is true. Summing independent intervals is deliberately conservative because neighbouring ticks share readings.

| Like light at seed 0, through time 128 | Direct W | First estimate | Midpoint estimate | Active signs forced with order hidden |
|---|---:|---:|---:|---:|
| 32 ticks per unit, hand first, q = 0.01 | +0.134574 | +0.434641 | +0.126425 | 1,469 / 4,096 |
| 32, probe first, q = 0.01 | +0.134317 | −289.292694 | +0.127984 | 1,463 / 4,096 |
| 32, mixed, q = 0.0001 | +0.134508 | +0.197362 | +0.135022 | 4,056 / 4,096 |
| 512, probe first, q = 0.01 | +0.139904 | −390,582.780482 | +0.138639 | 31 / 65,536 |

The last raw estimate is physically impossible in a 40-unit chamber. The midpoint **point** estimate happens to finish near the truth while reversing 22,327 active signs. The intervals prevent that plausible sum from being mistaken for a reliable account of each payment. At rate 32 in the mixed schedule the summed interval still spans zero at 0.0001. At 0.00001 it is wholly positive. All exact trials in [intervals.csv](intervals.csv) retain the active signs even when the order changes. The bounds keep the tick, spring constants and bench. Removing the observer's access to them remains an open experiment.
