# The receipt and its price

[Room](index.html#receipt) · [Calibration](index.html#reader) · [Contact law](CONTACT.md) · [Reader](../../research/aether-chime/src/listen.rs) · [Notebook](README.md)

## Three questions

1. Did something return?
2. Did the remote resistance take energy from the beam?
3. Did my discharge make the other shaft finish a stroke?

In the tuned apparatus the answers to the last two questions can disagree. The first question can have an answer before the remote mass has time to contribute.

| Laboratory time | Event at 2,048 strips per unit |
|---:|---|
| 11.358139 | Right closes its shutter on report energy. |
| 11.358398 | Right starts discharging. |
| 12.108398 | Left first answers the spring light. |
| 12.134770 | The connected left shaft crosses 0.375. |
| 12.358398 | The first returning spring light reaches Right. |
| 12.790039 | The right spring meter has taken 1/128. |
| 13.358398 | Earliest possible arrival of the spring wave that visited Left. |
| 13.385254 | A clutch release first makes the right strips differ. |
| 13.392578 | The mismatch detector fires on the clutch run. |
| 13.635254 | The bill covering the crossing becomes visible. |

The path from Right to Left takes 3/4. Left to Right takes 5/4. An outgoing right wave can return from the joint in one unit. The first spring reading of 1/128 is entirely compatible with reflection at the joint. It buys no evidence of a left visit. This meter and the 0.375 shaft use different prices. Check the meter directly on column six of the local stream.

```sh
target/release/chime expose tuned shaft 2048 |
  awk '{a+=$6*$6/2048} a>=1/128 && !seen {print NR,NR/2048;seen=1}'
```

## Two silent differences

On the **quiet** rig the spring waves see a mass, a spring and a resistance. Take exactly the same resistance work into a heat bath. The shaft now misses. Its paid report changes, but both reports disappear inside the matched termination. The right data stay identical.

On the **tuned** rig the reports themselves move two masses and return light. Direct heat changes the fee and is detectable after 27,870 matching strips. Try a stricter control. Pay the same fee on every extracted unit, and then divert the part that would have driven the shaft into heat. We call this setting `idle`.

| Use of the resistance | Work on left shaft by 16 | Upper bound | Left stroke | Common right prefix with `shaft` |
|---|---:|---:|---:|---:|
| shaft | 0.43688199 | 0.43836249 | 12.134770 | 32,768 |
| idle | 0.37441014 | 0.37441188 | none | 32,768 |
| heat | 0.37441014 | 0.37441188 | none | 27,870 |
| held | 0.37441014 | 0.37441188 | none | 23,262 |
| clutch | 0.37503253 | 0.41863042 | 12.134770 | 27,413 |

The [laboratory](posts.csv) compares all six signed components by their binary representations. The [process run](ebb.csv) also compares the exported bytes with the independent right dial included. There is a reason the agreement can persist. Start both rigs with equal motion. Equal incoming strips drive the same resistance, pay the same fee, and create the same emitted strips. The division between shaft and heat has no influence on the next strip. Induction gives the same accessible history for as long as that wiring and dynamics hold. Any decision based solely on this history is the same in the two runs. This argument is specific to the isolated destinations.

For the clutch, the first whole strip after payment has zero resistance. Position and speed survive the release. The right record first changes after a further 5/4. This is a physical disclosure **if only a completed stroke can release that clutch**. A fault that realizes the same resistance history would also pass the test.

## A one-sided inverse

The input is a strip of three outgoing and three incoming signed velocities at Right. The independent dial feeds the timeout only. The calibration supplies the round trips, step width, initial bearing at rest, initial orientation, inertia I, drag μ, both materials and stub delay. No far state, trigger date, work counter or shutter bit enters the reader.

Delay the right launch by one round trip to pair `a_R` with `b_R` at the bearing. Write `V_R = a_R + b_R` and `F_R = a_R − b_R`. With a vector of slider displacements X, the right endpoint is `Y = sin(θ) X`. Integrate `Y' = Y + h V_R`. Guess a mean angular speed Ω and iterate

```text
δ = hΩ/2                     θ' = θ + 2δ
s = sin(θ + δ)               c = cos(θ + δ)
Z = sinc(δ) [Y / sin(θ) + Y' / sin(θ')] / 2
Ω = [2Iω + h Z·F_R / c] / [2I + hμ]
```

The zero force along the slider gives `F_L = −s F_R / c`. The normal component of the endpoint velocity gives `V_L = (c V_R − Ω Z) / s`. Recover the incident and outgoing left fields at the bearing by halving their sum and difference. Advance `ω' = 2Ω − ω`. Losing a projection or the iteration ends the reconstruction. With the light bearing and moving report ends (`sounding`) it stops after **15,297** strips, before the stroke. This is a failure of this inverse. Other observers might use different information.

Delay the wave headed to Left by one left round trip to combine it with the wave from Left. This pairs the incident and outgoing fields at the mass. Integrate its observed velocity `u = a+b` and recover `v' = 2u−v`. Its extraction through that point is

```text
D = Σ h(a²−b²) − (m v² + k x²)/2 .
```

Even a clutch that has let go is covered by this balance. The alternative estimate `Σ h d u²` assumes the damper stays engaged. At right time 16 the latest visible contact is 14.75. The [end-to-end error check](visible.csv) uses this retarded prefix. The tuned shaft run reconstructs 0.06361188 extracted units. Comparing it directly with the 0.06405447 at left time 16 would blame the reader for light still travelling.

For each report stub, substitute `a = u−b` into the moving contact equation. Given the echo b,

```text
u = [2m v − h(2b + kx)] / [2m + h(d−1+hk/2)]
a = u − b .
```

We support this inverse for positive mass and d ≥ 1. A matched end gives no recovered bill. The two components supply a total report expenditure B by integrating their squared norm, and a second estimate by integrating the first component. Delay the extraction estimate a further quarter unit to align it with the older bill. At right time 16 the latest visible fee covers left time 14.5.

## A conditional counterfactual

Assume a matched lamp supply independent of feedback, full routing to the shaft after the fee, and no other source of spring light. Under this contract estimate the actual and withheld work at the **same far date**.

```text
W           = B S/C
W_without   = W − D S/(S+C)
```

Withhold the right discharge and the initially empty spring polarization remains dark. Its contribution to the left fee and shaft vanishes. The independent lamp remains. At right strip **27,925**, W is **0.375028227**, and the estimate without the discharge is **0.374405841**. In the laboratory the left shaft and a lamp-only calculation agree with those two numbers. A separate held-spring run never crosses the price even with the remaining supply.

The `idle` reader obtains the same two estimates. Its actual shaft at the corresponding date is **0.374405841**. The premise that the work behind the bill reaches the shaft has failed. The inverse is accurate about motion.

## What Ebb hears

The [live adapter](../../research/aether-chime/src/wire.rs) sees a signed strip and the right dial. It emits W once on a chosen reading and T at a chosen dial pitch. It rejects a tie on the same strip. End of input emits nothing. These are separate runs of different readers on the same records.

| Reader | When W fires |
|---|---|
| `echo` | The returning spring field deposits 1/128. |
| `change` | The integrated squared difference from a continuously engaged load reaches 10⁻⁶. |
| `bill` | The recovered bill reaches 0.0095. |
| `need` | Both bill estimates reach the fee. The peak instantaneous meter disagreement stays within 10⁻⁷. There was release and positive extraction. W without that light lies between zero and the price less 10⁻⁵. |
| `budget` | An exploratory test after [cross-solver replay](CHECKS.md). Integrate absolute meter disagreement in shaft units. Require it below 10⁻⁵. Subtract it from the lower estimate of paid work and allow it against the withheld-work test. |

The two chosen dial pitches occur at about 12.248 and 15.238. At pitch four, `budget` gives Ebb `T W` on both the shaft and idle runs. It starts a copy, then reports a duplicate even when the left job never happened. At pitch five the word is `W T`. Ebb accepts the original and waits, leaving the idle job undone. The old process reports its own belief. It has no access to the inventory used to refute that belief.

[Uncertainty and replays](CHECKS.md) · [Data dictionary](TABLES.md) · [Actual process outputs](ebb.csv)
