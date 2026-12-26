# A delayed aperture

[Move the spot](index.html#screen) · [Prediction](APERTURE.md) · [Rust](../../research/aether-reed/src/aperture.rs) · [Fields](openings.csv) · [Angles](screen.csv)

What would it mean to see light turn? In the original two-hand apparatus a graph connects ports. An arrival can be late. There is no angle to measure. Give one spring an alternative outlet with a transverse coordinate. Then look for direction in the light actually leaving it.

## One spring, two lengths

Prepare a **stationary** version of the soft guide with an energy shutter, fee 0.0095 and no echo. At the right closure the catch holds 0.16986898554 in the n = 1,024 calculation. The left catch is empty. Use that one discharge in place of the ordinary return, with no feedback. Its age begins at the local trip. No energy from the earlier feedback demonstration is available here.

Give the outlet a width of two. For transverse position y in [−1,1] divide the power of the decay 2A exp(−2a) as follows.

* Send 95% down a short path. Distribute this **writing** power as a Gaussian in y with width parameter 1/4 and center +1/2. Mirror or center the spot in controls.
* Send 5% down a path longer by d. The **reading** power is proportional to cos²(πy/2). All parts of this field start in step. There is no programmed transverse phase ramp.

These are two orthogonal fields. Normalize each power profile by its own discrete integral. Both act on the same local [slide](FLIGHT.md) at each strip, K = 1/4, drag 3/4. Different strips have no lateral coupling. The read field has its own pressure. Removing the writing field leaves a live, symmetric slide. Clamping the slides leaves both fields. Discharge, profiles, additional path, orientation and aperture are supplied.

For the main run take 65 strips, 256 incident steps per unit and d = 1. Average power by analytically integrating the decay in each incident interval. Follow the strips through twelve incident units after the weaker beam starts. Each has its own exit map. Report the unpaid tail and remaining strain separately. The [outlet account](screen.csv) for the right spot has 0.137739434 in outgoing writing light, 0.008494655 in reading light, 0.023633273 in heat, 0.000001624 still elastic and about 1.15×10⁻¹² in the tail. A little of the first beam's payment has entered the second. Each frequency row repeats this single account.

## A direction from a finite pulse

Retain the complex temporal transform at four frequencies already present in this finite pulse. A read interval of incident width w and power density P exits with duration l = w/J, velocity J√P and midpoint arrival r. With the common path time removed its contribution at frequency f is

~~~text
δF(y,f) = √P w sinc(π f l) exp(i 2π f r)        sinc(x) = sin(x)/x .
~~~

The gain cancels in the integrated area. The phase and duration remain. Sum the terms at each strip. The four column pairs `h`, `a`, `b`, `c` in [openings.csv](openings.csv) correspond to f = 1/2, 1, 2 and 4 cycles per time unit. A date shift common to the whole aperture changes no intensity.

Use the [angular spectrum method](https://interactivetextbooks.tudelft.nl/interactive-optics/content/Chap6_Diffraction/DiffractiveOptics_2022_01Clean.html) for a scalar outlet of unit wave speed into a homogeneous half-space. Keep the propagating components. With strip width b and angle θ from the normal toward +y,

~~~text
k_y = 2π f sin θ
S(θ) = b sinc(k_y b/2) Σ F(y,f) exp(−i k_y y)
flux(θ) ∝ cos²θ |S(θ)|²
mean = ∫ sin θ flux(θ) dθ / ∫ flux(θ) dθ .
~~~

One cosine projects flux onto the normal. The other changes the measure from transverse wavenumber to angle. This reconstructs **relative directional flux**. It does not match a radiating half-space mechanically to the slides. It charges no second load and sends nothing back. The [archive checker](../../tools/check_reed.rs) repeats the main moment on a separate grid of 4,096 transverse wavenumbers. The room calculates the pattern again from the complex fields.

## A spot leaves a direction

At f = 1 the main angular grid has 720 equal intervals from −90° to +90°. The peak is a bin center. The signed mean uses the whole pattern.

| Preparation | Maximum delay at the leading edge | Mean sine | Peak |
| --- | ---: | ---: | ---: |
| Right spot, d = 0 | 0 | +0.016669 | +0.75° |
| Right spot, d = 1 | 0.215753 | +0.152941 | +8° |
| Left spot, d = 1 | 0.215753 | −0.152941 | −8° |
| Centered, d = 1 | 0.211408 | ≈0 | 0° |
| Clamped, d = 1 | 0 | ≈0 | 0° |
| Writing power absorbed elsewhere, d = 1 | 0 | ≈0 | 0° |
| Right spot, d = 4 | 0.102331 | +0.074043 | +3.5° |
| Right spot, d = 16 | 0.001909 | +0.001386 | 0° |

At d = 0 the leading edge is straight. The rest of the pulse is already responding to the drive. At d = 16 the angular maximum has come back to the normal on this mesh. The first moment still detects some memory. The centered case at d = 1/2 and f = 4 has tied maxima. A tie within 10⁻¹⁰ of the peak earns no preferred bin.

In a diagnostic projection replace each complex F by its magnitude, retaining every brightness difference. The signed mean vanishes to within 10⁻¹² in all 220 rows. This intervention changes no archived mechanical history. A real spatial profile has a conjugate-symmetric spectrum. The loss of the sign checks the role of the phase.

At d = 1 and f = 1 the right-spot mean goes from 0.152002 to 0.152992 when the strip count increases from 17 to 129 at 256 steps. At 65 strips, changing the incident steps from 64 to 1,024 gives 0.152941347 and 0.152940942. Doubling the angular grid moves the 8° peak to 7.875°. The evidence is a skewed wavefront after a local mechanical interaction. The experiment still gives the wave a fixed speed in the open half-space. There is no gravity, dynamical spacetime metric or observation of a ray curving in an empty region.
