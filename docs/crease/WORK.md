# The third turn

[Crease](README.md) · [Move the end](index.html#shafts) · [Change its orientation](index.html#choice) · [Solver](../../research/aether-crease/src/drive.rs) · [Tests](../../research/aether-crease/tests/drives.rs)

## Three simultaneous loads

A useful job is one complete turn of a shaft against unit torque. The shafts have negligible inertia. The laboratory may count turns. No turn, work limit, receipt or clock edge enters an evolution equation. B and C are distinct physical outputs already present at birth. We call C the third job because its light passes through an additional local store and, when unopposed, its first passage follows B's. We have supplied these ports. Inferring three jobs from one unmarked wave remains a different question.

Keep [Swell's first source and contact](../swell/WORK.md#make-the-shaft-itself-radiate). Write t for the laboratory coordinate of the initial profiles. All quantities use the guide units of [the moving end](ROAD.md).

```text
a = 4t exp(−t)                      b = (t+1/2)² exp(−0.4(t+1/2))/5
h′ = a−h       h(0)=0               h = 2t² exp(−t)
P = h²/2       v_A + v_A² = P       F = v_A/√2
```

The ordinary through and reflected fields a−h/2 and −h/2 leave on separate lines. The contact stores h²/2. P is split by the moving shaft into useful rate v_A and outgoing power v_A². The outgoing wave is divided equally between two transverse channels, each of amplitude F. Its two shares cost exactly the energy released by A. One can start the two local lamps with a single source √2 b at a balanced junction. We charge both lamps. Initial energy is 4 + 2E = 9.85901615 with E = (2797/640) exp(−0.4).

## Where the lateness comes from

A local lossless store driven by any real field f has

```text
X′ = λ(f−X)        X(0)=0           Hf = 2X−f      λ = 0.4
d(2X²/λ)/dt = f²−(Hf)² .
```

H is a causal all-pass filter. It preserves integrated energy over the whole positive time axis for these decaying inputs. It can reverse the sign of the output during part of a passage. Use the same construction separately on the lamp and reaction. For fraction β define a two-component field

```text
Tβ(f) = (√(1−β) f, √β Hf) .
```

The two terms use independent components. Set β_B=0 and β_C=3/4. F at the reaction entrance becomes Gⱼ = Tβⱼ(F). The local lamp at its work port is Uⱼ = Tβⱼ(b). The filters operate from birth. With β<1 the direct component of the lamp stays strictly positive for every finite time. The effective illumination has no dark interval. The two stores in C have different inputs.

As a check, Hb is exp(−0.4(t+1/2))/5 times (4t³/15−0.6t²−0.8t−1/4). The local rate λ has units. It supplies a material time scale without a common trigger.

## A return path with a past

In the shared installation the two reaction channels push the same sliding end with total I=|G_B|²+|G_C|². Each reflects at its own instantaneous amplitude times −K. In the independent control each sees its own I and its own motion. On return, an orthogonal mixing junction gives each local lamp power share q. The reflected polarization has signed projection p on the local axis. With u a launch label and r its receipt, the useful power is

```text
q |Uⱼ(r)|² + (1−q) K² |Gⱼ(u)|² − 2p √(q(1−q)) K Gⱼ(u)·Uⱼ(r) .
```

A complementary port takes the rest. For |p|<1 even exact cancellation in one polarization leaves another contribution. With 0<q<1 and these lamps both shafts continue receiving power. In launch coordinates the lifetime travel is

```text
Yⱼ = q E + (1−q) ∫ K |Gⱼ(u)|² du
           − 2p √(q(1−q)) ∫ Gⱼ(u)·Uⱼ(r(u)) du .
```

The factor K leaves the cross term because dr/du=1/K. The energy-matched control instead sends −√K Gⱼ after a fixed delay. For the purely viscous line K depends only on incident power. A stationary passive absorber can spend exactly (1−K)I per unit launch time. This keeps the energy sent home for each incident label, changing the alignment with the local lamps.

A fixed lossless delay commutes with H on inputs extended by zero before birth. The polarization identity and the energy identity for H then give equal inner products between the delayed and local fields before and after filtering both. Hence B and C have exactly equal lifetime travel on the pinned line. The deformation depends on the incident power. This commutation argument fails for a moving end.

## The first installation

Start with a round trip of 4, drag 0.15, q=0.41 and p=0.9. A makes a full turn at about 3.87287. At 4 its earliest radiation is just reaching the other shafts. A has made 1.02009 turns, B 0.35254 and C 0.10516. At this same laboratory time the actual wall already gives a round trip of 4.94115. The leading ray reflects the length it encountered earlier.

| Installation | A | B | C | Last round trip B / C |
| --- | ---: | ---: | ---: | ---: |
| Shared end | 1.15843 | 0.94697 | 1.05162 | 10.71588 |
| Separate ends | 1.15843 | 0.92219 | 0.94227 | 7.37858 / 7.77280 |
| End pinned | 1.15843 | 0.87940 | 0.87940 | 4 |
| Fixed delay, same per-ray loss | 1.15843 | 0.96514 | 0.92205 | 4 |
| Radiation diverted | 1.15843 | 1.20110 | 1.20110 | No return |
| A locked, matched sink | 0 | 1.20110 | 1.20110 | No return |
| Both downstream inputs direct | 1.15843 | 0.97254 | 0.97254 | 10.14598 |
| Exchange the stores | 1.15843 | 1.05162 | 0.94697 | 10.71588 |
| Restoring spring 0.04 | 1.15843 | 0.92647 | 0.97244 | 4.00000 |
| End mass 1 | 1.15843 | 0.88351 | 0.94334 | 11.57564 |

Values are numerical measurements at age 64. C passes one at about 13.39484 on the shared line. Without opposition it passes at 12.30921. A's reaction has reached both downstream shafts long before either of those times. C still pays a cost. B's missed opportunity contributes no energy to C. Both are affected by A's radiation on a shared route. The return does not sense the outcome of B's work.

In a [31 × 31 sweep](map.csv), drag varies from 0.04 through 0.34 and the fraction through C's two stores from zero through one. Both downstream turns occur in 176 settings, only C in 280, neither in 505, and only B in zero. These are grid counts. At β=1 the positivity guarantee for C from its direct component no longer applies. The [independent check](../../tools/check_crease.rs) integrates the actual powers in receiving intervals. The two numerical methods agree on all 961 classifications.

## The orientation experiment

Now choose a different preparation with initial round trip 7, drag 0.035 and q=0.33. The unopposed work at each downstream drive is only 0.96674. Here the reaction is required for either of them to succeed. Keep the same wall and exposure, and change only the sign of the polarization projection at the last mixing junction.

| Projection | B | C | What follows A |
| --- | ---: | ---: | --- |
| −0.9 | 1.06001 | 0.96011 | B |
| 0 | 0.98537 | 0.99929 | Neither |
| +0.9 | 0.91073 | 1.03846 | C |

The two signs give the same first shaft history, the same fields travelling back upstream of the junction, the same 0.26518 units of drag work and the same terminal round trip of 30.88370. The cross terms with B and C have opposite signs. Reversing p reverses their contribution. A comparison of the magnitudes at the end cannot identify the recipient. Access to either shaft or the relative orientation at the junction changes the observation.

With two independent sliding ends, a pinned guide or the fixed energy-matched absorber, −0.9 gives **both**, +0.9 gives **neither**. The [projection sweep](projection.csv) includes unopposed lamps. The device uses two fixed mountings in separate trials. No controller rotates a mount during a run.

## Reading the moving end

Keep the first installation. Let half the drag work go to the [matched return mode](READER.md#use-the-end-as-a-second-source) instead of heating. Total resistance is still 0.15, the signal can draw 0.08973 units over the passage and C still turns. If instead the transducer adds another 0.15 to the original drag, it receives about 0.06642 units and C reaches only 0.96194. More loading can buy less evidence and less useful work. The matching assumption and the projected work at contact are explicit in [the wall record](wall.csv). Do not add the reading to the full drag work a second time.

A [response sweep](response.csv) varies physical mass, spring stiffness, added drag and the fraction of drag converted in place. A mass of 0.25 leaves C at 1.01232. At mass 0.5 it reaches 0.98202 even though the final measured path is longer. The spring returns energy to the optical field while the end moves inward. The remaining energy column includes energy in a moving or extended mount. All measurements use the same finite horizon. These sweeps have numerical support. The enclosures below apply to the specified zero-inertia, zero-spring cases only.

For the named restoring experiment the condition κx<γ has a useful check. At a first extension x=3.75, a ray launched by s=24 would allow at most 27.75 units of wall time after the first contact. Spring energy plus the Cauchy–Schwarz lower bound on drag work would be at least 0.04x²/2 + 0.15x²/27.75 > 0.357. All of A's radiation carries less than 0.345, even including the stores. Beyond that launch time F ≤ √2 s⁴ exp(−2s). Its filtered state obeys X ≤ (0.4√2 · 24 / 1.6⁵) exp(−0.4s) by convolution. Even twice the incident power then lies below γ, forcing the end back at the proposed barrier. This argument is specific to this spring and preparation.

## Which time is being tabulated?

[Wall records](wall.csv) begin with the launch label u and give the contact and arrival coordinates for that ray. The shaft computation uses a fourth-order step in u for the moving end. The filter uses Simpson integration of the exponentially weighted input. [Time histories](turns.csv) invert the launch, contact and arrival maps separately by interpolation. At any one laboratory age the ledger contains

* both sources' remaining energy and the first contact's stored motion,
* energy in the local filters and work on the three shafts,
* outgoing radiation that has yet to meet the end and returning radiation that has yet to be received,
* total drag work, kinetic and elastic storage at the mount and all other optical exits.

The elapsed time of a received ray is the laboratory age minus its launch coordinate. A current wall delay of 4.94115 and an observed delay of 4 can coexist at the same age. The receiver can infer the latter only with access to the launch coordinate. The observer in the [optical ambiguity trial](READER.md) is denied that extra datum.

The [refinement table](ends.csv) lists first passages estimated by interpolating computed integrals. The response is independent of these marks. A missing crossing in a finite trace is an observation through age 64. It takes another argument to exclude a turn in the entire future.

## Lifetime certificates

[Integer bounds](bounds.csv) use a separate [Rust calculation](../../research/aether-crease/src/proof.rs). The settings below have no spring or end mass.

| Region | Initial round trip | Drag | β_C | q | p |
| --- | --- | --- | --- | --- | --- |
| Nominal | 4 | .15 | .75 | .41 | .9 |
| Box | [4,4.005] | [.1495,.1505] | [.749,.751] | [.409,.411] | [.899,.901] |
| Meter | 4 | .30 | .75 | .41 | .9 |
| Positive | [6.99,7.01] | [.0349,.0351] | [.749,.751] | [.329,.331] | [.899,.901] |
| Negative | [6.99,7.01] | [.0349,.0351] | [.749,.751] | [.329,.331] | [−.901,−.899] |
| Neutral | 7 | .035 | .75 | .33 | 0 |

All intervals are closed. Vary each coordinate independently. At 512 panels per unit, the shared end in Box gives 0.9398 < B < 0.9543 and 1.0397 < C < 1.0637. For independent ends C < 0.9558. In Meter C < 0.96510. For the shared end in Positive, B < 0.916 and C > 1.032. In Negative, B > 1.055 and C < 0.967. In Neutral the upper bound on C is 0.999421.

The interval calculation uses signed integers at scale 10¹⁴, with all endpoints rounded outwards. Evaluate exp(−a) at each extreme using the alternating series on a/64 through degrees 15 and 16, then square six times. On a panel [l,r] of width h the velocity at A lies between its endpoint values because 2 is a panel boundary. With c=exp(−λh) and F in the interval J, the new X lies in cX+(1−c)J. The hull of the old interval and this new interval contains the entire panel by positivity of the convolution.

Enclose I, K and the growth g on that panel. Accumulate lower and upper bounds on the delay. Bound the returned lamp product using the whole receiving interval from the earliest possible left endpoint to the latest right endpoint. Retain signs in all cross terms. At T=24 the omitted integral of v_A is at most

```text
R = exp(−2T) (T⁴ + 2T³ + 3T² + 3T + 3/2).
```

The tail of F² is bounded by R/2. For filtered light add β · 2X(T)²/λ to that bound. Call the result D. Since dr/du≥1 for the permanent slide, the omitted cross term before its weight is at most √(DE) in absolute value. This accounts for usable motion left in the store. The proof has no threshold in time for declaring a job lost.

[Corner integrations](corners.csv) and the [separate arrival calculation](../../tools/check_crease.rs) test the bounds in Box. Point samples cannot certify its interior. The discrete work projection uses the 512-panel bounds and refuses an ambiguous integer crossing.

## Every constant delay

Could we buy a little more fixed line and dispense with the moving end? There are two versions of the question.

* With a pinned, lossless delay the all-pass identity above gives B = C at **every** common length. The same argument works for a stable linear convolution applied identically to each component of both returns. It commutes with H. On the filtered component the entire output field is H applied to the corresponding direct output. Their lifetime energies agree.
* The [energy-matched absorber](#a-return-path-with-a-past) is nonlinear. It sees both bundles at once. Keep its loss for each launch label and vary a common fixed round trip d from zero to arbitrarily large values. Retain the four other parameter ranges of Box. Can only C finish after A?

The [Rust enclosure](../../research/aether-crease/src/proof.rs) gives a negative answer to the second question. For d ≤ 5.5, **C < 0.98632**. For d ≥ 5.5, **B > 1.01037**. The two intervals overlap at the cut. The cut occurred to us after seeing sample runs. The proof covers the intervals including unsampled lengths.

Here is how to check the unbounded part of the claim. The loss K(u) at the fixed absorber depends only on the arriving bundle. It is independent of the chosen delay. With z=u+1/2 the two fields of the local lamp at receipt have common factor exp(−0.4z) exp(−0.4d)/5. What remains is

```text
b       (z+d)²
Hb      4[(z+d)³−1/8]/15 − (z+d)² .
```

In the cross term replace K G by √K G and integrate over u with r=u+d. Each work integral is a constant minus an exponential in d times a cubic in d. The four coefficients are integrals over the same illumination in all trials. The reaction energy alone is independent of d. Beyond 5.5 even the earliest ray sees the decreasing side of b, whose maximum is at 4.5. B receives a nonnegative unfiltered F. Since the cross term enters with a negative sign, B can only increase with d. Its value at 5.5 supplies the lower bound on the whole half-line.

The calculation encloses the polynomial coefficients through launch 24 with 1,024 panels per unit. The earlier tail estimates hold uniformly in d by translation of the local lamp. For C evaluate the cubic by Horner's rule on 1,408 touching closed intervals of width 1/256. Bound the exponential over the **same** interval. The union of the resulting enclosures gives the short-delay bound. [64 numerical examples and the integer limits](constant.csv) · [Try the control](index.html#constant)

Break the common length. Now one absorber can feed two fixed guides of different lengths. The two channels still share their attenuation and all the lost energy. The remainder of each journey can be chosen independently because neither output feeds the absorber. Use total delays 4 for B and 7 for C. The travels are 0.96514 and 1.04248. Even allowing the same material ranges, B < 0.96974 and C > 1.03694. The two marks A and C alone cannot certify that a path moved.

## When even fractions agree

One might try reading the fractions left on the shafts. The two independent fixed paths can reproduce those too.

Use the nominal material constants. The two moving travels are enclosed at 4,096 panels per unit. Repeat the polynomial calculation at that resolution for the stationary pair. Bounds in this table are rounded outwards. The two columns can be adjusted independently **after** the common absorber.

| Quantity | B | C |
| --- | ---: | ---: |
| Delay interval | [3.23, 3.30] | [7.19, 7.27] |
| Stationary travel at the left endpoint, upper bound | 0.946379 | 1.050418 |
| Travel on the moving guide | [0.946731, 0.947211] | [1.051017, 1.052215] |
| Stationary travel at the right endpoint, lower bound | 0.947504 | 1.052832 |

Each stationary travel is continuous in its own delay. The strict inequalities put the moving result inside both ranges. Hence **an exact simultaneous match exists** by the intermediate value theorem. A is unchanged. The absorber takes the same total energy as the moving end. Only the totals are asserted equal. In particular the motion during the run can distinguish the installations.

For a numerical example we bisected each bracket 36 times using work at age 64, then ran with the two resulting delays held still. We found about 3.26690439 and 7.22972528. The [three numerical resolutions](replica.csv) give representatives. Neither bisection nor printing matching decimal places proves equality. The enclosure proves existence without a uniqueness assumption.

### A race without dates

Give a single outside reader a view of both shafts. Supply a common calibrated mark at nine tenths of a turn, chosen after inspecting the histories. Report only which shaft reached it first and which reached it next. The mark has no role in the equations of motion. We do not charge for this laboratory comparison. The charge and propagation of two real reports to a remote receiver remain open.

| Experiment | B at the cut | C at the cut | Order of passage |
| --- | ---: | ---: | --- |
| Moving, age 10.5 | > 0.90867 | < 0.84385 | B then C |
| Any matching pair in the two brackets, age 11.3125 | < 0.89835 | > 0.90382 | C then B |

These are two **proof cuts**, one per experiment. The observer can discard the times. Since work is monotone and both final travels exceed the mark, the orders reverse for every common mark in [0.89835, 0.90382]. The proof covers all matching choices inside the two brackets. With the mark at a full turn, only C reaches it in either installation. A long wait can cost evidence even when the shafts keep their positions forever.

For the finite calculation start with the complete lamp energy E. At age t subtract the tail of b² and, for the filtered fraction β, the stored energy 5βX². With y=0.8(t+1/2) the tail is

```text
24 exp(−y) [1+y+y²/2+y³/6+y⁴/24] / (25 · 0.8⁵) .
```

Multiply the remainder by q. Add the reaction energy and signed cross term only for launch labels whose returns have arrived. On panels that might straddle the cut, enclose the signed rate together with zero. Use 1,024 panels per unit and 32 closed subintervals in each fixed delay. Each output depends on one delay, so the two one-dimensional covers bound every pair. The [integer limits](race.csv) contain the two endpoint tests and both finite cuts. A [separate implementation](../../tools/check_crease.rs) computes work in receipt coordinates at the measured passages. [Change the mark](index.html#race)

## Who hears a turn?

Only the outside auditor knows the full lifetime interval. Send the symbol W for each certified full turn to the [original Ebb process](../../research/aether-ebb/src/client.rs). Do not send a timestamp, a worker identity or a terminal signal inside the protocol.

| Physical case | Message | Ebb reply |
| --- | --- | --- |
| A and B, negative projection | W W | original duplicate |
| A and C, positive projection | W W | original duplicate |
| A alone, repeated report | W W | original duplicate |
| A alone, report dropped | Empty | Empty |
| A locked, unassisted lamps both short | Empty | Empty |

[All deliveries](delivery.csv) include faithful, repeated and dropped records. End of input elicits no work. This is a test of a receiver with an impoverished interface. There is no consensus or recovery guarantee.
