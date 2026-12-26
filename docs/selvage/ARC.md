# One more sensor, one less clock

[Design](PROTOCOL.md) · [Six positions](READER.md) · [The moving guide](WIND.md)

The first reader can be made to see a wind while standing still. Its two hidden coordinates were the longitudinal extensions. Give them back. Take away the cadence. Can the machine now use the last motion of its own bearings?

## A prediction before fitting the curves

Keep the contact and the light unchanged. Write λ for **any** common increasing parameter along a piece of the recorded motion. A prime here denotes differentiation with respect to λ. Write H = dt/dλ, which the observer does not receive. Let rᵢ = xᵢ′ be the longitudinal increment rate. Use Xᵢ for the transverse end.

When there is no incoming light, the signed motion Xᵢ′ equals −dᵢ, with dᵢ reconstructed from the increments of the angles by the [local law](READER.md#the-six-numbers). This offers a local test for the absence of incident light. It requires a strictly subsonic contact. A dark input can coexist with a bright return.

On a portion of that curve where both extensions increase, put Fᵢ = |Xᵢ′|²/rᵢ. Substitute into the pressure on the slider due to the reflected light alone.

~~~text
mᵢ Fᵢ − rᵢ = (1+uᵢ) H
γ = (1+U)/(1−U)
m_B F_B − γ m_C F_C + γ r_C = r_B .
~~~

Three independent rows determine the three constant coefficients m_B, γ m_C and γ. This gives U = (γ−1)/(γ+1) without the cadence, the source, or either mobility. Reparameterizing the curve multiplies each row by a common positive number for that row. Full rank requires a noncollinear set of pairs of physical extension velocities. One idle arm, zero return or perfectly proportional motion will not do.

Suppose the two longitudinal readings use scales s_B and s_C and both transverse planes use scale c. The fitted mobilities are now sᵢ² mᵢ/c². The inferred ratio is (s_B/s_C)γ. A common scale cancels. An unknown relative scale can stand in for a wind.

## What to try

* Use only ordered positions. Give the observer the whole record, including illumination. Detect useful arcs from the recorded motion. Withhold rows when fitting. Repeat with irregularly missing samples, coarser readings, reversed translation and a change in the source.
* Put the stationary imitation through the very same reader. Keep a case without any useful recoil. Report failed inversions.
* Make the scale ambiguity physical. Try a second dark contact at rest with the same transverse and rotational state and with xᵢ* = xᵢ/(1+uᵢ), mᵢ* = mᵢ/(1+uᵢ)². Check the subsonic conditions of **both** systems. Compare the load fields, the returns in the medium and the returns at the translating launch supports. This control grants the initial state of a dark interval. It does not grant a matching illuminated past.

The identity is for differentiable curves with the stated rank and no incident field. Selecting a portion from a finite polygon is a separate experiment. A small residual alone cannot certify darkness, calibration or a unique velocity.
