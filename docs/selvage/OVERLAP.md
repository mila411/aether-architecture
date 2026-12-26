# Is the missing scale already in the light?

[Selvage](README.md) · [Dark-arc prediction](ARC.md) · [The undated reader](CURVE.md) · [Source replay](READER.md#a-stationary-source-for-the-entire-movie)

The two dark motions can conceal a wind. A separate calibration can expose it again. But the observer still has the illuminated part of the same record. Can it replace the second source?

## A prediction from the bright tangent

Assume a dark arc of full rank. It gives fitted mobilities Mᵢ = sᵢ² mᵢ/c² and the fitted ratio Γ = (s_B/s_C)γ, where γ = (1+U)/(1−U). Neither longitudinal scale is given. They must stay constant. The transverse scale c is common to the two incoming planes and constant as well.

Take a tangent with both inputs lit. Use the recorded units and the same local parameter λ on both sides. Write rᵢ for each positive longitudinal derivative and dᵢ for its recoil vector from the two observed bearings. Set Pᵢ = |Xᵢ′ + dᵢ|² and Dᵢ = |dᵢ|². Pᵢ here is a squared rate along the curve. The incoming power in medium time is a different quantity. Let h = s_C(1−U) dt/dλ > 0. With those substitutions the [two pressure laws](WIND.md#two-incoming-directions) read

~~~text
r_B/M_B = P_B/(Γh/γ − r_B) + D_B/(Γh + r_B)
r_C/M_C = P_C/( γh  − r_C) + D_C/( h + r_C) .
~~~

No equality of incident fields or of their histories appears. Define g_B = Γ, g_C = 1. On the interval where both residuals qᵢ are positive put

~~~text
qᵢ(h) = rᵢ/Mᵢ − Dᵢ/(gᵢ h + rᵢ)
zᵢ(h) = rᵢ + Pᵢ/qᵢ(h)
z_B(h) z_C(h) = Γ h²                  γ = z_C(h)/h .
~~~

Each z is positive and nonincreasing. Their product exceeds the right side as h approaches the lower admissible endpoint. At a positive lower endpoint some q vanishes and its P is strictly positive. At zero the right side vanishes. The product is bounded for large h while Γh² grows. There is exactly one root. At that root both incoming denominators are positive. Rescaling the tangent by a common factor rescales h by the same factor and leaves γ invariant.

Thus one exact illuminated tangent and the dark coefficients can determine U without an independently calibrated ruler or another pulse. This argument concerns a known guide law and an observer able to register both arms together through both regimes. It does not cover changing gains, arbitrary transverse distortions, or an observer born after the last ray.

## Tests

Return to the moving apparatus and the stationary replay with reshaped illumination. Hide the two longitudinal gains again. Give the reader only the same eight ordered coordinates. Retain cases where the dark fit failed, cases where a bright tangent cannot be found and records with varying sensitivity. A numerical estimate needs its own spread check. An exact solution for one tangent does not make every noisy fit reliable.
