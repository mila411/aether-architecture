# The body sees the same light

[Swell](README.md) · [Open the ring](index.html#blind) · [Two-component solver](../../research/aether-swell/src/ellipse.rs) · [Tests](../../research/aether-swell/tests/ellipse.rs)

## A bright ring without uniform translation

The [scalar witness](CONTACT.md) has a large constant velocity. Give the ring two transverse components and remove that bias. Below, a complex number is a pair of real velocities. Multiplication by a phase denotes an ordinary rotation. Travel speed and impedance are one, and circumference is 2π. Let S stretch just the second component by s = √(257/256).

```text
ω = 5/3                 τ = 3√3/5                junction mass = 2τ
B = S(2 exp(iωt))       V = S(2 exp(iωt−iπ/3))
D = exp(imt)            R = B + D                 L = B − D
m = 2 in the first preparation, 1 in the second
```

Fields on the ring at birth are these incoming velocities indexed by remaining travel. They are normal modes of this particular ring and load. No oscillator receives t. The phases, frequencies, two sides and placement of the contact are paid for in the preparation or the geometry. The initial forms above refer to the unprobed material. Every component has zero mean over the three circuits that repeat the full state.

The contact feels only the sum of the incident velocities. Its motion satisfies `τ V′ = 2B − V`. Send `V−B+D` and `V−B−D` back around the ring. Direct substitution gives `V(t)−B(t) = B(t+2π)` and `D(t) = D(t+2π)`. The equations hold at every time. A circuit is a distance through the medium, with no reset.

The two worlds agree on V and all its derivatives, on the power arriving from both sides together, on stored kinetic energy and on the entire past and future of all these quantities. Even total energy on the ring agrees at each time. Every characteristic has length at least 1 since |B| ≥ 2 and |D| = 1. The ellipse makes `τ |V|²` vary. The junction is actively exchanging energy while this equality holds.

A deterministic reader limited to this common record and the same initial state must give the same answer in both cases. At equal prior weight, even an arbitrarily long record of that kind gives at most one correct answer in two on this pair. Access to strain, the incident sides separately or the missing relative phase changes the experiment.

## Counting the prepared crests

An emission count needs a definition. Here the laboratory counts strict local maxima of **one incident power** on a primitive repeat, identifying the two endpoints. In this ring each side gives the same count. A separate [source experiment](LIGHT.md) counts maxima at the actual outlets of emitters.

Set x = t/3, δ = 1/256, k = 3m, p = |5−k| and q = 5+k. The powers on the two sides are

```text
5 + 2δ (1−cos 10x) ± 2 [(1+s) cos(px) + (1−s) cos(qx)].
```

Away from |px−jπ| ≤ π/6 the leading slope has magnitude at least 2. The remaining slopes together are below 0.122. Inside each of those neighbourhoods the leading curvature has magnitude above 3.46, and the rest contribute less than 1.26 in absolute value. Hence one critical point per neighbourhood and p maxima in 0 ≤ x < 2π. That gives **one** in the first world and **two** in the second. The [289 samples](orbit.csv) include both endpoints. The argument does not require that sampling interval.

## Give the difference to a reader

Keep the common junction. Install a second mechanical port for the antisymmetric motion. The first coordinate is the mean motion of the two ends. Taking a difference now permits relative motion at the contact. The two ends need no longer be welded to the same velocity.

A fraction η of the incident difference power leaves the loop. The returning term is now ±√(1−η) D. Take a compatible decaying mode

```text
γ = −log(1−η)/(4π)                 D(t) = A exp((im−γ)t).
```

The factor accumulated over a flight is exactly √(1−η). There is no external switch time. Changing the tap changes the compatible initial profile. The labels one and two identify which unprobed family supplied the mode. They do not assert a fixed number of peaks after a measurement.

Split the extracted power equally between a short arm and an arm longer by ℓ. Let Dₗ be D delayed by ℓ. The filled experiment includes the matching negative-age profile on that finite arm. In the empty experiment Dₗ is zero until the front reaches the end. The incoming trajectories on the ring have no such gap.

```text
P± = η |D ± Dₗ|² / 2
Q̇± = P± − Q±/4                       Q±(0) = 0
drive rates = Q±/4                    net travel rate = (Q+ − Q−)/4
```

Use equal unit-torque drives and compare their displacements through a differential. Useful motion in one direction and the cost on both sides are recorded separately. The drive and transmission are idealized. No decision about the waveform enters this law.

Every term is charged. Let an integral with upper endpoint t and a lower endpoint t−ℓ start at zero if the empty arm has not yet filled.

```text
ring       = 2 ∫[t,t+2π] (|B|²+|D|²)
junction   = τ |V|²
delay      = η ∫[t−ℓ,t] |D|²
in stores  = Q+ + Q−
delivered  = ∫[0,t] (Q+ + Q−)/4
```

The derivative of the first two terms is −2η|D|². The arm adds η(|D|²−|Dₗ|²), leaving −P+−P−. The five terms have constant sum. Reversing both velocities or exchanging the two incident sides leaves the comparison unchanged. [Time series](direction.csv) includes the individual energies for the second world, the signed output in both, and both kinds of initial arm. The stored energies exchange roles between worlds at ℓ = π/3.

After both arms carry light,

```text
P+ − P− = 2η A² exp(γℓ−2γt) cos(mℓ).
```

The leaking stores are positive convolutions of these powers. With equal initial stores the sign of the difference is fixed by this cosine as soon as it can differ from zero. No threshold or supplied phase comparison is needed inside either store.

| Extra path ℓ | First, m = 2 | Second, m = 1 | Outcome |
| --- | ---: | ---: | --- |
| π/3 | −1/2 | +1/2 | Opposite directions |
| 2π/3 | −1/2 | −1/2 | Both complete power records coincide |
| π | +1 | −1 | The verdict reverses |

The delay is a material reference and an energy expense. It selects a particular correlation. A different family can share that correlation. [Path sweep](steering.csv) · [Process readouts](meters.csv)

## Spending the evidence

Let b = 0 for a filled arm and b = ℓ for an empty one. When η > 0 the two reservoirs eventually empty. Over the whole lifetime, the differential advances by

```text
X∞ = (η/γ) A² exp(γ(ℓ−2b)) cos(mℓ).
```

At η = 0 no energy ever reaches it. For every fixed finite time the output tends to zero as η tends to zero. Taking the infinite-time limit first gives `4π A² cos(mℓ)` as η tends to zero from above. A very weak observation and an absent observation can look alike for a long time.

Holding A = 1 fixed changes the initially available energy. The odd part at birth carries `η A²/γ` with the empty arm, or `η A² (1+exp(2γℓ))/(2γ)` with the filled one. Both limits at zero tap are 4π A². In a second sweep we set A before the run so the odd motion including the arm always carries π. Both sweeps keep the common mode unchanged. This matches the energy while changing the profile. It is a comparison of preparations.

| Laboratory horizon | Highest sampled travel at fixed A | Highest sampled travel at fixed energy |
| --- | ---: | ---: |
| 4 | 81% | 96% |
| 12 | 63% | 90% |
| 40 | 35% | 54% |
| 120 | 17% | 26% |

The percentages give the fraction extracted per circuit in the second world at ℓ = π/3, with the arm initially empty. The [grid](duration.csv) goes from 0 through 96% in steps of one percentage point. 96% is an endpoint. At matched energy, the lifetime travel drops from 1.39942 to 1.20123 when the fraction increases from 75% to 96%. For the empty arm the lifetime efficiency is exactly `exp(−γℓ) cos(mℓ)`. Faster work and more work select different materials.

A separate equality check keeps A and geometry the same. Use a filled arm, η = 1/2 or 3/4, and ℓ = 2π log₂((2+√7)/3). With z = (2+√7)/3 the energy equality reduces to `4(1+z) = 3(1+z²)`. The integrated travel still differs. The [test](../../research/aether-swell/tests/ellipse.rs) also checks instantaneous power, feedback after one flight and both symmetries.

## What is left to count?

At 75% with A = 1 and the delay initially empty, the magnitude of the difference in the two output rates goes from 0.24628 at t = 4 to about 2.21 × 10⁻¹¹ at t = 120. The reference continues to illuminate the contact. The distinction is still mathematically present at finite times. A real threshold could lose it.

During the [three circuits starting at 120](late.csv), each incident beam in **both** worlds now has **ten** maxima. These are weak variations of the common ellipse. The odd component has fallen below 1.8 × 10⁻⁶ in amplitude. More explicitly, using x = t/3 the power is

```text
4 + 2δ(1−cos 10x) + exp(−6γx)
  ± 2 exp(−3γx) [(1+s) cos(px) + (1−s) cos(qx)].
```

On that interval the derivatives of the terms containing γ have magnitude below 0.0001 and their second derivatives are below 0.001. The leading term has slope amplitude 20δ and curvature amplitude 200δ. The same π/6 neighbourhood argument around multiples of π in 10x counts ten maxima. The endpoints of the measured interval fall outside those neighbourhoods. Counting what is there now can give a third answer.

## A separate, less selective instrument

For the [scalar beams](CONTACT.md) try absorbing the fraction `min(1,F²/36)` of each incident power F² in its own chamber, times a tap strength between zero and one. Each store obeys `Q′ = P − Q/τ`. The remainder goes through and each chamber radiates Q/τ on another guide. [Train](../../research/aether-swell/src/tap.rs) uses a prefilled incident line long enough for the experiment. No energy cycles back into its incident profile. Long observations cost a longer preparation. This differs from the depleted ring above.

A linear half-power tap gives equal means. Combining the beams before separating the readouts also loses the distinction. At full strength the quartic pump difference on the stated family is `(2/9)(B³D + BD³)`. Its mean is zero for sine and 2c/3 for cosine. At c = 3/8 and τ = 256 a cold reader separates the two families by an absolute output difference of 1/8 at any age at least 512, for any initial phase. The Fourier coefficient sum of the pump difference is bounded by `(2/9)(125|c|+5|c|³)`. Every nonconstant harmonic has output amplitude at most 1/τ of its input amplitude. Including the cold transient, the error around the mean times `1−exp(−t/τ)` is below 0.047. The nonzero centre magnitude exceeds 0.216. The number 1/8 belongs only to the reporting process.

This reader has a useful failure. For cosine at c = 0.2 there is **one** crest. The mean difference 0.13333 exceeds the readout threshold. At phase 0.6 and age 2000 the [actual process](meters.csv) reports high. It has detected a correlation.

A deliberately calibrated alternative takes X = |(R+L)/2|−4 and U = (R−L)/(2·3/8), clips both into [−1,1], and sets `J = (8X⁴−8X²+1)(2U²−1)`. The stores receive fractions `(1±J)/8` of total power, scaled by strength. J is −cos²(4t) for the first preparation and +cos²(4t) for the second at the standard contrast. Any positive duration with nonzero coupling gives opposite signs of stored difference in exact arithmetic. The assumed scale and the fourth harmonic are built into this device. Its success measures how much a calibrated reader can buy.

[128 initial phases per condition](taps.csv) · [Direct convolution check](../../research/aether-swell/tests/tap.rs). The linear response to each of the finite set of pump harmonics is integrated analytically. The 32 quadrature points recover coefficients through harmonic twelve. They supply no ticks to the stores.
