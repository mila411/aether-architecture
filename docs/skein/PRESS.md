# Skein · A press that spends its own answer

[Construction 43](README.md) · [First read](index.html#press) · [Second read](index.html#twice) · [Instrument](../../research/aether-skein/src/press.rs) · [Slide records](press.csv) · [Waited twins](again.csv)

## What counts as work

There is no service retaining a signed result. Instead prepare two contacts and let their energy go. A later impulse can make the central contact slide. The useful output of the device is the slide itself. A laboratory measures the dry work $\sum Y|\delta_s|$ and whether it is positive. A chamber needs no variable containing that sum. Force can reach the cap without any slip, so use the actual inelastic increment. The heat of a slide stays in the skin and can change the next answer.

The pathway has two loss mechanisms even before gross sliding, viscous rearrangement in each contact and relaxation within every section. Drag also heats the backing. The read has to pay all three. The only later energy source is a supplied impulse. The device has no internal means to choose time 64 or manufacture that impulse.

## Selection and rejected designs

The [search](touch.csv) kept ordinary contacts and varied the velocity increment from 2.5 through 10. The [profile experiment](THERMAL.md) produced an offset threshold. Lowering the ordinary B cap to 5.5 promoted that into a slide. With `warm` paths, mass 1 and increment 5.5625 at $q=2$, the opposed pair slides at step 59 and the aligned pair stays put. At $q=16$ **both slide**, at steps 434 and 499 respectively. [Joint rows 97, 113, 1073 and 1081](joint.csv) preserve the failed instrument.

[Vary the inertia](tune.csv) at matched kinetic scales. [Vary thermal sensitivity](stock.csv) at mass 8. These were design screens. We chose 7.0625 from the separation of uncapped peak loads. All outcomes below are deterministic tests on a selected preparation. They are neither a random population nor a blind success rate.

## The press

A and C start with the [same two input suites](BOUND.md#what-was-lost). Here both signs must be nonzero. B starts at rest and is already present during writing. Set $m_B=8$, return stiffness 1, shear stiffness 4 and cold cap $Y_0=7.0625$. With $\phi=S/(8+S)$ choose one of two materials

| Material | Relaxation rate | Yield force |
|---|---:|---:|
| Mild | $(1+0.25\phi)/2$ | $Y_0/(1+0.25\phi)$ |
| Strong | $(1+15\phi)/2$ | $Y_0/(1+3\phi)$ |

All three contacts are already in a guaranteed blank at time 64. Among 848 rows the largest pre-read displacement bound is below 0.009. No B contact has slid. The maximum fraction of its cap used while writing is below 0.246. The primary trials now apply a fixed increment $\Delta v=V/\sqrt8$, with $V=7.212178426156771$ set by the earlier optical preparation. The actual impulse work is $8\Delta v(v_B+\Delta v/2)$. A reversed increment checks sign. A matched-work control uses the old speed to set the final speed to $\sqrt{v_B^2+V^2/8}$. The laboratory must know that speed. All controls pay $V^2/2$ only in the matched-work case, or when the old speed is zero for the fixed magnitude.

The main paths respond to heat and compression with delay `lag`. Also run `warm` and `swell`. Let the chamber evolve for 32 further units. The final inequality $\sqrt{2 K E}<Y_0/(1+\text{weaker})$ uses remaining mechanical energy and the lowest possible future cap. A slide requires the elastic coordinate to reach the cap. Therefore a negative result stays negative without new work. In all 848 rows the left side is below 9% of the right side at the final checkpoint.

### A physical inversion

| End settings | Mild throughout | Strong throughout |
|---|---|---|
| Aligned $(-1,-1)$ | Holds, peak ratio 0.993166 | Slides at 821, heat 0.084241 |
| Opposed $(-1,+1)$ | Slides at 1,353, heat 0.095273 | Holds, peak ratio 0.980196 |

[Rows 841, 844, 845 and 848](press.csv) have $q=16$ on `lag` paths. Dates count steps after the impulse. The two aligned probes each cost 26.007759. The opposed probes cost 25.996536 and 26.002522 because the old speed has not quite vanished.

For a sharper control, duplicate the whole chamber at 64. Change only the sensitivities of B to its own temperature. The [constructor](../../research/aether-skein/src/press.rs) preserves every mechanical and thermal state. The two laws share the same elastic energy. The energy cost of actually replacing a material is outside the model. In row 845 the mild reader slips. Starting from the same state the strong one in 846 holds at 0.982242. In rows 847 and 848 the original writer was strong. Switching to mild again produces a slide.

Every one of the 224 `Whole` reads has the same orientation of the test. Of these, 112 use a single material throughout. The other 112 exchange the response. The dose counts are 128 fixed, 48 matched and 48 reversed. Mesh 16 tests only `lag` with a fixed increment. Reversals and matched doses occur on meshes 2 and 4. This is an uneven design. Do not multiply the factors together to infer untested cases.

| State before probing | Mild aligned | Mild opposed | Strong aligned | Strong opposed |
|---|---|---|---|---|
| Intact or all heat | Hold | Slide | Slide | Hold |
| Path heat only | Hold | Slide | Slide | Slide |
| Remove path heat or keep B heat only | Hold | Hold | Slide | Hold |
| Mechanical state alone or empty | Hold | Hold | Slide | Slide |

These combinations summarize the tested interventions, including 624 rows with altered state. In the mild device, the line's heat is necessary in the tested deletion contrast and sufficient in the path-only contrast. The strong device discriminates even without the road heat. Its own thermal response suppresses the very slip that an empty strong pad would have made. Reducing the local cap and relaxing the force more quickly act in opposite directions. [Rows 817–840](press.csv) show the two effects on the same mesh.

## Ask again

[Again](again.csv) uses `lag` and one fixed material throughout. Use a matched dose of 26.0077588254 for every push. Keep an untouched twin. In the first copy ask at 64 and again at 128. In the other ask for the first time at 128. Measure each response over 64 units. Every starting radius is less than 0.016. A bound on future force also excludes a hidden later slide. In the waited twin there was no earlier slide while it waited.

| At $q=8$ | First at 64 | First at 128 | Second at 128 |
|---|---:|---:|---:|
| Mild, aligned | 0 | 0 | 0.229126 |
| Mild, opposed | 0.090891 | 0.097658 | 0.264476 |
| Strong, aligned | 0.079147 | 0.079147 | 0 |
| Strong, opposed | 0 | 0 | 0 |

Entries are dry heat. The time of reading alone leaves the slide distinction intact. One extra read removes it. The yes/no answer is spent while two positive work amounts can still differ. The second response does not imply complete equality of the two worlds.

### Where did the first read go?

At the same age take the thermal state of the paths from one copy and all three head temperatures from another. Remove all mechanical samples and compression estimates. Debit two donor budgets, retain only the specified heat and export the rest. Push this assembled chamber once. `idle_used` takes paths from the waited copy and heads from the earlier reader. `used_idle` reverses the choice.

In the aligned case at $q=8$, previously read paths alone with idle heads make a mild pad slide and release 0.144117. Idle paths with previously read heads also suffice, releasing 0.010201. At $q=2,4$ that second operation falls just short, an important resolution dependence. On the strong material, previously read heads suppress the slide even with idle paths. Used paths with idle heads still give 0.133649 at $q=8$. Keeping only the heat of both used donors reproduces the second **bit** without reproducing the entire amount of work.

### The empty pair

Remove both preparations. At $q=2$ an untouched mild instrument holds and an untouched strong one slips, with 0.045809 dry heat. This is also the aligned verdict. With just A prepared the strong answer itself changes between $q=2$ and $q=4$. These are failures of the input assumption. A useful reading requires knowing that two nonzero inputs of the prescribed size were present. No proof of presence, completion, identity or fault tolerance follows from this device.

In the language of services, a retried read can create an affirmative answer in one material and consume it in another. The chamber offers a physical instance of this failure. Its constructive use is narrower. A chosen pair of warm paths can decide whether a later push has enough load to move a contact, and the first decision participates in the next one.

## How finely must the reader be set?

The last test gives the pressure needed for a first slip without sweeping a list of arbitrary caps. Start a copy at cold cap 64. No B slide occurs during writing or the read. In the resulting elastic and creeping trajectory form

$$
P=\max_n |K e'_n|(1+\text{weaker}\,\phi_n).
$$

Here the skin temperature belongs to the start of the step. A smaller cold cap would first change the solution exactly when this expression exceeds it. Equality still permits zero slip. Before that instant the entire state is independent of the cap, including its path heat. This is valid only for caps that did not already change the writing. The maximum during writing is recorded separately.

After 16 units bound every later equivalent load by $(1+\text{weaker})\sqrt{2 K E}$. If this is still too large, extend through 32. Every reported upper bound is below the peak already attained. The maximum in the table therefore covers the whole future under the same assumptions. It predicts **whether** a first slip occurs. The amount and all subsequent motion require solving again with the actual cap.

At a given work setting and mesh, intersect the constraints from the aligned and opposed histories in each of the two materials. The lower endpoint is the largest of the aligned mild peak, opposed strong peak and every writing peak. The upper endpoint is the smaller of the opposed mild and aligned strong peaks. The lower endpoint is included and the upper one excluded in exact arithmetic. The [measurements](margin.csv) round the endpoints. Use an interior choice.


| Work as a fraction of the reference | Common lower limit | Common upper limit | Does 7.0625 work? |
|---:|---:|---:|---|
| 0.980 | 6.936820 | 7.012187 | No |
| 0.985 | 6.956237 | 7.031580 | No |
| 0.990 | 6.975611 | 7.050929 | No |
| 0.995 | 6.994944 | 7.070236 | Yes |
| 1.000 | 7.014235 | 7.089499 | Yes |
| 1.005 | 7.033485 | 7.108720 | Yes |
| 1.010 | 7.052694 | 7.127898 | Yes |
| 1.015 | 7.071863 | 7.147035 | No |
| 1.020 | 7.090991 | 7.166129 | No |

[Adjust the cap](index.html#margin). Each row intersects four meshes $q=2,4,8,16$. Use `lag` throughout, A negative, B unchanged, one probe at 64 and a matched energy budget. At nominal work, the tight lower limit comes from $q=16$ and the upper from $q=2$. A single cap in approximately $[7.052694,7.070236)$ works for all four **sampled** doses that include 7.0625. Even that intersection says nothing about untested intermediate work. In particular we did not assume monotonicity of the heated return.

At 99% work the mild contact fails to slide for opposed ends on the coarsest mesh alone. At 101.5% it begins sliding for aligned ends on the two finest meshes. The strong contact still separates the two preparations in both comparisons. There is a failure on each side of the selected dose and they go in opposite directions.

The [288 records](margin.csv) include twelve more doses on meshes 2, 4 and 8 only. The tail estimate closed 166 cases at 16 and the remaining 122 at 32. The high-cap test and the [actual slides](press.csv) agree for the eight directly comparable matched-work rows. An [independent solver](../../tools/skein/replay.rs) also repeats the experiment for seven doses on the coarsest mesh. It sets the cap to the inferred threshold minus $10^{-5}$, the threshold plus $10^{-5}$ and the chosen setting. All 84 first-slip outcomes agree with the prediction. This test maps a selected instrument's operating conditions. It cannot make a cold cap universal.
