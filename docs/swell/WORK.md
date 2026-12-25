# A turn already in progress

[Swell](README.md) · [Run the shafts](index.html#handoff) · [Change a light path](index.html#pathways) · [Try the rack](index.html#rack)

The laboratory calls one unit of forward displacement a completed pitch. It can poll the trajectory, estimate the remaining travel or send a receipt. None of these actions enters a constitutive law. The first two experiments use ideal matched terminations driving against unit resisting torque. Their speed equals the power they receive. The third uses a massive runner whose work and displacement have different units.

## Prepared motion

Each guide has unit characteristic speed and carries power equal to the squared transverse amplitude. At birth give the two incoming guides profiles indexed by remaining distance t.

```text
a(t) = 4t exp(−t)                   energy 4
b(t) = (t+1/2)² exp(−0.4(t+1/2))/5   energy (2797/640) exp(−0.4) ≈ 2.929508
```

At t = 0, b is already nonzero and growing. Its maximum arrives at 4.5. Neither contact starts a second source. A finite guide can replace the semi-infinite preparation by putting a three-coordinate source at its end, advanced by the guide length.

```text
ż₀ = z₁ − k z₀           ż₁ = 2z₂ − k z₁          ż₂ = −k z₂
f(t) = (z₀ + z₁t + z₂t²) exp(−kt)
```

The source energy is the positive Gram form ∫₀^∞ f² evaluated at its current state. Its derivative is minus current output power. The [source test](../../research/aether-swell/tests/crossing.rs) moves the preparation boundary and accounts for both parts. This buys a lifetime upper limit even when no observer knows where the light ends.

## One optical contact

Write k for the first contact coupling, independent of the source decay constants. A local motion h is driven continuously.

```text
h′ = a − h                 h(0) = 0           h(t) = 2t² exp(−t)
stored = k h²              through = a − kh   reflection = −kh
power at A = 2k(1−k) h²    0 ≤ k ≤ 1
```

Differentiate the store. Adding the through, reflected and work powers gives exactly a². At k = 0 the contact is transparent. At k = 1 it does no work but has a reactive response. An ordinary reflection can suppress work even without a worker. This prompted a second experiment with a **motion-driven** return.

The reaction guide has length d and is initially empty. Its front is a consequence of the initial data. Define r = −kh(t−d) for the part that has arrived. At B put b on the first polarization axis and r on a unit direction having projection p on that axis. Split the two vectors by an orthogonal transformation.

```text
y = √s b + √(1−s) r             power at B = |y|²
z = √(1−s) b − √s r             unused power = |z|² .
```

The orientation, source shapes and share s are material choices. For 0 < s < 1 and |p| < 1, B receives strictly positive power at every finite time. Any zero of one component leaves the other, and if the reaction vanishes the incident wave remains. Small motion can persist forever while failing to complete a pitch.

### A nonmonotone boundary

Put E = ∫ b², u = d+1/2. Direct integration gives

```text
∫ h² = 3
C(d) = ∫₀^∞ b(t+d) h(t) dt
     = 0.4 exp(−0.4u) [24/1.4⁵ + 12u/1.4⁴ + 2u²/1.4³]
A∞ = 6k(1−k)
B∞ = sE + 3(1−s)k² − 2k p √(s(1−s)) C(d).
```

With k = s = 1/2 and p = 0.8, the equality B∞ = 1 has roots at approximately **0.15453144** and **4.40172254**. The derivative of C has a quadratic factor with one positive root and one negative root in u. The positive root lies above 1/2. B∞ is below one between the boundaries. At either exact equality the remaining tail is positive at every finite time. A mark at one would never be crossed. The [solver](../../research/aether-swell/src/crossing.rs) reports a numerical boundary band of 10⁻¹¹ around equality.

| Path d | A, lifetime | B, lifetime | B first passage |
| ---: | ---: | ---: | ---: |
| 0 | 1.5 | 1.02672 | 12.89473 |
| 2 | 1.5 | 0.84930 | never |
| 3 | 1.5 | 0.88004 | never |
| 8 | 1.5 | 1.39296 | 6.71032 |

At d = 3 the first turn completes at 2.82934. By the time the reaction front reaches B, B has already made 0.22304 turns. Remove A and B finishes at 6.71032. At d = 8 that turn is already past when the reaction arrives. Nothing in this law can subtract it. [Finite histories](crossing.csv) include remaining incident energy, energy held in the contact, and energy still travelling. [Length and polarization sweep](lengths.csv)

Two failures of the inference from work to optical effect follow directly.

* With d = 3 and s = 1/2, k = 1/4 and k = 3/4 both give A exactly 1.125 turns. B makes 1.07865 and 0.86893 respectively at p = 0.8. With k = 1 and d = 2, B falls to 0.98385 while A makes zero turns.
* Replace the termination at A by a sink of the same impedance. It takes the same power without turning a shaft. The entire return is unchanged. Nothing reaching B proves completion at A.

In the [41 × 41 grid](regions.csv) at d = 3 and p = 0.8, 493 settings let only A complete at least one turn, 506 only B, 450 both, 232 neither. Those are counts of prepared settings. No probability distribution is assumed.

## Make the shaft itself radiate

This is the installation at the [entrance](index.html#handoff). Use the same incoming profiles. Keep k = 1/2 but give the ordinary reflection its own outgoing line. The work port supplies P = h²/2 to a light shaft with negligible inertia. It works against unit torque and a second guide with radiative impedance Z.

```text
P = v + Z v²
v = 2P / (1 + √(1+4ZP))       useful rate at A
r = −√Z v                     optical amplitude sent back
```

The wave now requires actual shaft motion. It begins with the motion, long before a pitch is complete. The negative orientation is built into the mounting. It is consequential. Opposite polarization overlap can make the reaction help B. At the second contact use exactly the same orthogonal mixing as above.

For Z = 1, d = 4, s = 0.45 and p = 0.9 the competing shaft has already advanced 0.38694 turns when the return reaches it. A is then at 1.02009. About 0.33046 energy units are still on the return path. Integrate the useful rates over the entire future.

| Material or route | A | B | Full turns at A / B |
| --- | ---: | ---: | ---: |
| Connected | 1.15843 | 0.90181 | 1 / 0 |
| Lock A, matched sink | 0 | 1.31828 | 0 / 1 |
| Divert to an equal impedance | 1.15843 | 1.31828 | 1 / 1 |
| Weak radiation, Z = 0.1 | 1.44370 | 1.10943 | 1 / 1 |
| Heavy radiation, Z = 3 | 0.90558 | 0.83258 | 0 / 0 |
| Long return, d = 10 | 1.15843 | 1.30929 | 1 / 1 |

The lock disposes of the whole supply. Diversion preserves the motion at A, and only changes where the reaction goes. It is the stronger control for attributing the lost turn to the travelling wave. A slow moving shaft can fail to finish and still prevent the other turn. B never receives a certificate about A.

[Instantaneous powers and in-flight energy](shafts.csv) · [Impedance sweep and real-valued estimates](motors.csv) · [Local law](../../research/aether-swell/src/shaft.rs) · [Checks](../../research/aether-swell/tests/shaft.rs)

### A whole region of single turns

Let every parameter vary independently throughout the following closed intervals.

| Quantity | Low | High |
| --- | ---: | ---: |
| Z | 0.98 | 1.02 |
| d | 4 | 4.04 |
| p | 0.89 | 0.91 |
| s | 0.448 | 0.452 |

With the connected guide, A has passed one by time 4 and its total travel is between 1.15353 and 1.16339. B ends between 0.87183 and 0.93403. Lock A from birth and B ends between 1.31241 and 1.32414. Thus precisely one full pitch is made for either preparation throughout the region. The conclusion also survives changing both pitch lengths anywhere in [0.94, 1.01]. The length changes the audit. Neither material receives a target or stops at the first pitch.

The [integer enclosure](../../research/aether-swell/src/enclosure.rs) uses only nonnegative fixed-point bounds with scale 10¹⁴. Its regions have rational endpoints. It rounds products, divisions and square roots outwards. Exponentials use the alternating partial sums at orders 15 and 16 on the argument divided by 32, then five squarings. The largest reduced argument is 3/4. The shaft speed rises to t = 2 and falls thereafter. Every integration partition includes 2. A second amplitude can peak inside a panel at t+d = 4.5, which is included in its range. Bound the positive terms separately before the subtraction.

```text
B∞ = sE + (1−s) Z ∫v² − 2p √(s(1−s)Z) ∫v(t)b(t+d)
E  = (2797/640) exp(−2/5)
```

Beyond T = 24, v and b are both below 1 and v ≤ P. Each omitted integral of v, v² or vb is bounded by

```text
exp(−2T) (T⁴ + 2T³ + 3T² + 3T + 3/2).
```

[Bounds](boxes.csv) use 64, 128, 256, 512 and 1,024 panels per unit distance. The numbers in the text round the 512 results outwards. The [separate checker](../../tools/check_swell.rs) integrates in arrival coordinates and checks all 16 corners as well as the other nominal settings. The interval computation supplies the statement about the interior. Floating-point trajectories, the approximate enclosures in `motors.csv` and corner checks alone would not suffice.

### The outside process

The audit sends a `W` per certified whole pitch to [Ebb](../../research/aether-ebb/src/client.rs). It sends neither time nor shaft names. The six configurations at the entrance are alternative installations, each prepared at birth. This experiment does not turn a running load on or off mid-flight.

A single notice under the connected and locked preparations earns the same reply. Faithful delivery with two completed jobs and duplicate delivery with one job both earn `original duplicate`. Loss of the last notice and absence of any completion can both give an empty stream. The receiver makes no decision at EOF. [All deliveries](standby.csv) include physical turns, transmitted marks, and replies. The driver runs the real Rust processes separately from the in-memory reference.

The two shafts form one possible system fitted to this medium. They can spend their coupling to select which one makes a full turn. They cannot use that coupling as an acknowledgement. No recovery, consensus or exactly-once contract is implied.

## One body, two opportunities

Give a prefilled scalar guide the sum f = f₁+f₂ of `0.54 sech²(t−4)` and `0.54 sech²(t−4−d)`. Even the tails overlap. Let q and v be the position and velocity of a runner with mass M = 0.3. Start at rest.

```text
q′ = v                        M v′ = 2f − v − F
F = 20 sin²(πq) v³            reflected amplitude = v − f
delivered power = Fv          kinetic energy = Mv²/2
```

Then `f² = (v−f)² + Fv + (Mv²/2)′`. The delivering port can be a line carrying amplitude `√20 sin(πq) v²`. Friction depends only on the current velocity and the static track. Removing the first tooth sets F to zero throughout |q| < 1. The force and its gradient match at the edges. No mark is sensed during a run.

| Preparation | Incident energy | Travel | First passage | Second passage |
| --- | ---: | ---: | ---: | ---: |
| Early alone | 0.38880 | 1.11793 | 5.75925 | unseen |
| Late alone, d = 1.5 | 0.38880 | 1.11878 | 7.25492 | unseen |
| Sum, d = 1.5 | 1.11574 | 1.84322 | 5.09530 | unseen |
| Same sum, first tooth missing | 1.11574 | 2.41143 | 4.12679 | 6.28691 |
| √(f₁²+f₂²), d = 1.5 | 0.77760 | 1.72900 | 5.29481 | unseen |
| Sum, d = 6 | 0.77789 | 2.27616 | 5.75816 | 11.17512 |

The square-root profile has exactly the integrated energy of the two separate illuminations. It is another scalar profile. Replacing the cubic load by `2 sin²(πq) v` gives the first integral

```text
Mv + 2q − sin(2πq)/(2π) = 2 ∫₀ᵗ f .
```

The linear law depends on cumulative impulse in the long run. At fixed impulse it has no separate spacing preference. Starting at zero cuts different small tails from the late profile as d varies. We also keep free and uniform cubic controls.

Because f is positive and the force opposes v, v stays nonnegative. For the exact trajectory the remaining travel after T satisfies

```text
0 ≤ q∞ − q(T) ≤ Mv(T) + 2 ∫[T,∞] f .
```

For the square-root profile use f₁+f₂ as an upper bound in this expression. At d = 1.5 on the intact track the estimated tail at T = 24 is below 5 × 10⁻¹⁶. This bounds the effect of the remaining illumination given the terminal state. It does **not** bound accumulated integration error. Fixed-step RK4 gives 1.84321575 at 50 steps per unit and 1.84321598 at 400. The independent checker uses midpoint integration with 5,000 steps per unit. We treat this result as numerical. The certified two-shaft case above provides a different type of evidence.

[Runner](../../research/aether-swell/src/rack.rs) · [Profiles and progress](tracks.csv) · [Spacing sweep](travel.csv) · [Six integration scales](steps.csv) · [Tests](../../research/aether-swell/tests/rack.rs)
