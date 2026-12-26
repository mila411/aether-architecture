# A mirror that gives the right answer for the wrong reason

[Shuttle](README.md) · [Try the echo](index.html#mirror) · [Mirror in Rust](../../research/aether-shuttle/src/echo.rs) · [Controls](../../research/aether-shuttle/tests/echoes.rs)

This separate preparation asks how much a single end can learn by sending light. Here D = 1.5 initially. The mirror can retreat. Its changing position alters both the returned waveform and the time of its next arrival. The near observer has neither the absolute date of an event nor a ruler reaching the mirror.

## Two strengths

A flat transverse velocity √I is released for E/I. Let U be the speed of the carriage, w the additional longitudinal rate at the tip and r the magnitude of the negative reflection. Write a = 1−U, b = 1+U. Solve the local force law at the tip and propagate both edges. The estimator plays no role in that solve.

~~~text
k = (a−w)/a             P = I k/a             R = r² k² I/(b+w)
F = P + R               J = k b/(b+w)
duration at tip = E/(I k)                     returned duration = E/(I J)
return velocity = −r J √I                     returned work = r² J E
~~~

The incoming ramp stretches twice. A matched meter takes a known share s of the return. Its four readings are launch displacement d, launch work E, signed meter displacement h and meter work Q. The [near reader](../../research/aether-shuttle/src/echo.rs) can recover

~~~text
I = (E/d)²        r² = (h/d)²/s        x = Q/(sE)        J = x/r²
y = (1−J)/(J I) .
~~~

For linear drag F = w/m this reduces to y = 2m/(a²b) [1 + (a/b)x]. Two distinct points determine the intercept and slope. Their ratio gives a/b. Later points test the same line, with rejection above a residual of 10⁻⁷. A completely dark meter cannot identify a point.

| Name | U | Initial separation | Resistance |
| --- | ---: | ---: | --- |
| moving | 1/3 | 4/3 | m = 8/27 |
| twin | 0 | 3/2 | m = 5/12 |
| layer | 0 | 3/2 | twin up to 5/8 extension, then m = 9/20 |
| soft | 0 | 3/2 | F = 8w/(3+w) |
| brake | 0 | 3/2 | F = 2w + R/2 |

Start with r = 1. Both linear mirrors return half of E = 1 at I = 4/5. Their first leading and trailing edges are at 3 and 5.5. At I = 8/3 and E = 39/20 the accumulated return becomes 0.987500 versus 1.012338. A unit shaft can now distinguish them. With an optical sample of 1/64 the twin can no longer turn that shaft on these two ramps. A reader gets more light by taking away the effect it meant to observe.

The layer mimics the moving mirror through both ramps. A third with I = 3/8, E = 1/4 rejects the fitted line with residual 0.106362. [All three challenges](echoes.csv) keep the displacements, costs, residuals, inferences and laboratory dates separate.

## A stronger imitation

For full reflection the soft resistance gives the moving relation y = 1 + x/2 at every admissible strength. Change polarization to change r. A [local servo](../../research/aether-shuttle/src/echo/balance.rs) adjusts intensity by bisection between 1/4 and 2, spending 1/64 at each launch. Each return tail releases the next source without restoring the slide. Match J on the two polarizations. At common J the tip has the same w for a given U, so a resistance depending only on w must see equal total pressure. It follows that

~~~text
a/b = (I₂−I₁)/(I₁ x₁ − I₂ x₂) .
~~~

The [servo records](adaptive.csv) recover zero for the soft mirror and 1/3 for the moving mirror. Using the same reflectance on both leaves the pressure comparison unresolved. The stationary brake changes resistance with reflected pressure. Substituting F = 2w + R/2 gives y = 1 + x/2 **even when r changes**. The servo reports 1/3 for that brake.

In a homogeneous region the derivative of return time with respect to launch time is 1/J. Equal initial round trips, the same J for each input and equal reflection therefore preserve the entire near return under these controls. A dark interval preserves the offset. A locally chosen next ramp starts from the same near record. This is an exact degeneracy of these two force laws on the specified class of excitations. It does not extend to every measurement at the mirror.

## The other observer

Give the partially reflecting tip two displacement readings (longitudinal d and transverse h) and two matched work readings (drag Q and absorption A). On one flat exposure with known 0 < r < 1, set

~~~text
z = A/((1+r)h)        w = d(1−r)z/h        C = Q/(d z²)
C v² + (1−r²)v + 1+r²−C = 0               U = v−w .
~~~

Here z is incident transverse speed at the tip, v the full longitudinal speed. Keep both subsonic roots and demand a common answer across exposures. The [far reader](../../research/aether-shuttle/src/echo/right.rs) receives no drag law or remote launch strength. With r = 1/2 two dim exposures separate the roots in these trials. At I = 16/17 and E = 1 both the moving mirror and stationary brake return 1/8. Both keep 7/8 at the far end. The [division of that work](tipping.csv) is different.

| Mirror | Slider | Absorber | Can the absorber pay 19/40? |
| --- | ---: | ---: | --- |
| moving | 0.425 | 0.450 | no |
| brake | 0.375 | 0.500 | yes |

A single meter pooling both jobs would miss the distinction.

## One launch

Replace the train with a single unit. A near splitter takes half of each return to a matched shaft and sends the other half straight back from the leading edge. The decreasing amplitudes provide different probes with no scheduled second launch. Verify non-overlap before using this solution. [Nine returns](circuits.csv) bring the moving shaft to 0.460302, enough for a price of 0.46. The twin has 0.457642 and at most 0.000757 left. It cannot pay. The stationary optical brake has the moving shaft's record.

Run the [clock and echo together](../../research/aether-shuttle/src/combined.rs) on independent modes. The first local pitch releases the unit. At pitch 8 estimate the left position at the event on the right from which the current light came. Interpolate between the known departure and arrival positions using (1+U)/2. The [ring estimate](pairing.csv) assigns 7.694690 in the moving and brake cases. The medium gives 7.694774 and 7.542131. Linear interpolation on a changing clock introduces an additional small discrepancy. The servo has no result ready at pitch 8. Its later answer cannot change that reading.

[Pitch versus shaft in a waiting process](delivery.csv) · [Generalize the optical brake to both active bearings](BRIDGE.md#two-live-brakes)
