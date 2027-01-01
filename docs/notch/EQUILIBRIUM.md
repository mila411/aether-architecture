# A thermal record without a visit

Construction 47 · [Notch](README.md) · [Count the marks](index.html#heat) · [Gibbs preparation](../../research/aether-notch/src/lab.rs)

## A blank costs something

Take T = 20/235, with the thermal constant set to one, and g = 1/2, ω = 1, b = 3/4. No output mass is attached here. Prepare all 235 old pairs and the recording mass together. Draw once. There is no later noise supply. The optical line has thermal motion even with no light added.

Positions can be replaced by successive spring extensions on the anchored tree, then by f and x. The linear support shifts have constant Jacobian. For the asymmetric springs, scaling the extension by √k contributes the sign-dependent factor 1/√k. The probabilities of a positive extension are 1/3 and 2/3. Conditional magnitudes and all scaled speeds are Gaussian magnitudes at the common T. The old shell normalization is undone by using the Gaussian draw's own energy. This is a canonical preparation with a fluctuating energy, unlike [the old seed](RECOIL.md).

For the new mass, propose a well uniformly and a Gaussian residual and speed. Reject a residual that puts the mass in the wrong cell. Let a = b/√T, P = erf(a/√2) and φ be the unit normal density. The three position integrals in units of a whole Gaussian are (1+P)/2, P and (1+P)/2. Their sum is J = 1+2P. The speed is independent. The disk of energy below B = b²/2 fits inside any well.

| Gibbs quantity | Formula | Prediction |
|---|---|---:|
| In the middle | P/J | 0.332199 |
| Ready, a confined middle | (1 − exp(−B/T))/J | 0.323283 |
| In a confined outer well | Twice the ready probability | 0.646566 |
| Mean E_M | T(1 − 2aφ(a)/J) | 0.082956 |
| Mean p² or f² | T | 0.085106 |

For a deliberately ready instrument we instead reject Gaussian pairs until their energy is below B. This is conditioning. If the ready set has probability p, the conditioned density divided by equilibrium density there is 1/p. Its excess nonequilibrium free energy is T ln(1/p), **0.096105** for these settings. This uses the [relative entropy identity](https://journals.aps.org/pre/abstract/10.1103/PhysRevE.63.042103). The model has no device performing this selection. We have measured neither an erasure cycle nor a heat bill for one. Compare the externally operated memory in [Bérut et al.](https://doi.org/10.1038/nature10872).

Each elementary turn is a conservative Hamiltonian motion of one coordinate with the others fixed. At a transmitted ridge the normal velocity is continuous, so the incoming and outgoing phase volumes match. The symmetric composition preserves energy, volume and hence the Gibbs density in exact arithmetic, away from degenerate ties. Velocity reversal inverts a step. Equilibrium therefore gives zero mean signed change of any integrable stored energy at fixed dates. An individual payment can be large.

## Do not start by clearing the machine

The [unrestricted block](bath.csv) uses seeds 0 through 2047. At release 1,338 already have an outside record. There are 1,314 at time 128. Of the 669 initial middles, 120 end outside. Of the initial outside positions, 122 end in the middle. Some paths change wells many times. These are comparisons of two dates.

At time 128 the [mean signed changes](balance.csv) are +0.000739 on F and +0.002377 on the recorder. The respective sample standard errors are 0.002580 and 0.002402. The mean on both together is +0.003116 with standard error 0.003348. Fixed dates in one trial are correlated. This is a consistency check on the preparation.

Now inspect just the 649 chambers found ready at release. Leave every one of them alone.

| Through time 128 | No record at 128 | Record at 128 |
|---|---:|---:|
| No arrival at a tick | 543 | 78 |
| Arrival at one or more ticks | 14 | 14 |

All 78 also pass the stricter negative test. No visit occurs inside any split move and the maximum gain on F remains below half a unit. Of the 649, 619 satisfy both negative conditions. The 78 can be reported as 78/649 among ready starts or 78/619 among these negative histories. Of the 92 records at time 128, only 14 accompany a visit. Only two of those have a first arrival tick greater than zero and strictly before the first ridge tick. Conversely, half of the 28 visiting chambers have no record at that date. These proportions depend on the event, the preparation and the inspection time.

Finding a record raises the observed fraction of visits from 14/557 among empty instruments to 14/92 among stored ones. That is useful evidence in this population. A rule that accepted every record as a receipt would still be wrong about 78 of the 92.

In seed 1978 the mass crosses once, at 183. F never gets beyond 0.707514 in magnitude. Its largest net gain is 0.046614 and it ends down 0.086442. The recorder takes 1.990769 and gives back 1.967187. These were real transfers. The absent event is the particular visit or half-unit payment we asked the shape to certify.

## Leaving the instrument alone

Continue the [92 recorded paths](aging.csv) from the same histories without a reset or intervention. This table follows only the 78 negative histories identified at 128. Membership stays fixed.

| Time | Any outside record | Record on original side | Never crossed back | Also confined at every endpoint |
|---:|---:|---:|---:|---:|
| 128 | 78 | 78 | 78 | 78 |
| 256 | 51 | 44 | 33 | 21 |
| 384 | 60 | 47 | 16 | 8 |
| 512 | 53 | 39 | 11 | 6 |
| 768 | 50 | 26 | 9 | 4 |
| 1,024 | 45 | 17 | 7 | 3 |

The last two columns start at 128. A crossing and return within one tick breaks continuity. Confinement is checked only at endpoints. All seven continuous shapes still have neither a visit nor the half-unit gain at 1,024. In seed 1978 the isolated-energy test first fails at tick 6,374. The mass never crosses back. A final inspection cannot count how many times a well was abandoned.

## Make a visit energetically impossible

Change the temperature to T/64 and b to b/8. Keep the old mark at one. Scaling all displacements and speeds by 1/8 scales every force by 1/8 and energy by 1/64. The joint signs and ridge times survive. This is a controlled rescaling of the same draws. It supplies a useful bound independent of the sampling frequency.

The [649 ready chambers](ceiling.csv) have at most 0.379711 units of total energy each. Even giving every last bit to the spring leaves |f| ≤ √(2H) < 1. At 128, **92** have a record. Restore the old spacing at the same low energy and identical initial local coordinates. **None** reaches a ridge. The rescaled recorder is more sensitive. The difference matters.

There is also a fixed-spacing test. Concentrate 0.48 units in the two signed speeds of the tip and recorder in 64 equally spaced directions. Everything else starts at rest. Of 34 initially confined middles, four give an outside record with the usual spacing and none does when disconnected. At angle 24/64 of a turn each mass starts with 0.24, moving in opposite directions. The chamber cannot afford an arrival. It can afford a change of shape. This last test demonstrates reachability under a prepared concentration, with no estimate of its thermal frequency.

## What changes with light?

Now deliberately prepare the recorder in a confined middle. Use the default geometry and no output. Each of [512 matched sets](paired.csv) uses the same old thermal draw and initial recorder strain and speed. Seeds 0 through 511 reuse the earlier line draws. Do not pool the two experiments. The last three treatments put an additional 20 units into the old chamber. Like and opposite light differ in the relative signs of the two launched signals. The radial control lengthens the existing vector of strains and speeds on the whole old line.

| Treatment | Endpoint visit | Swept visit | Record at 128 | Both | In order | Record with neither event |
|---|---:|---:|---:|---:|---:|---:|
| Detached | 18 | 18 | 0 | 0 | 0 | 0 |
| Middle only | 20 | 20 | 0 | 0 | 0 | 0 |
| Blank | 22 | 22 | 71 | 6 | 0 | 64 |
| Like light | 481 | 482 | 180 | 165 | 6 | 14 |
| Opposite light | 22 | 22 | 73 | 7 | 1 | 66 |
| Radial control | 169 | 173 | 173 | 67 | 22 | 100 |

*Both* requires an endpoint visit and a record at 128. *In order* also requires a first arrival tick greater than zero and strictly before the first ridge tick. The last column excludes every swept visit and every net gain on F of at least 0.5. A detached recorder with the chosen initial energy cannot change wells. A middle-only load has no outside well.

Like light and the radial control produce almost the same record count. Under like light, 159 of the 165 records accompanied by an endpoint visit first crossed a ridge **before** the first such arrival. Only six had the proposed order. The two treatments leave a record together in 68 sets. Another 112 have one only under like light and 105 only under the radial control. The difference of seven in the totals hides 217 changed outcomes.

Try ordinary seed 0. With no pulse the first ridge comes at 518 and there is a record at inspection without a visit. With like light the recorder crosses at 3073, F arrives at 3518 and no record is held at 128. The [second instrument](CARRY.md) asks what the displacement can drive even when the order is unreliable.
