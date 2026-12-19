# Thermal fluctuations and the first communication

**After the light goes out, the aether is still moving.** We can measure this on a sheet of 5×5 nodes. Now send light with no address. The sender never looks up who received it. Each site decides its next emission from its own light alone. Must someone outside the medium select the first responder?

**Once just one side received light, the next light reached the other side.** After exploring sensitivity and fluctuation strength, we sent 128 requests for each of eight fresh seeds. All eight runs alternated from the first single reception. Four alternated throughout. One missed the first request, delivered 27 in succession to both sites and finally alternated for 100 requests starting at number 29. Without fluctuations the same settings missed all 128.

**The band used for request 29 still held light from request 21.** Omitting 29 leaves both sites silent under the residual light alone. Sending in the usual band reaches only A. Putting the same work in a fresh band reaches both. Moving just 21 to another band or merely reversing the sign of its waveform also lets both receive 29.

**We never appoint the responder.** The experimenter supplies the request source, two receiver positions, sensitivity, response timing and response work. A response uses about 1,412 times the work of a request, supplied separately at the responding end. The finite grid also has a small geometric bias. We test whether thermal fluctuations can produce different responses from the same preparation. These results establish neither a thermodynamic phase transition nor distributed mutual exclusion.

- The physics uses only the standard library. See [viscosity](../../research/aether-optics/src/elastic/dissipation.rs), [fluctuations](../../research/aether-optics/src/elastic/fluctuations.rs) and [elastic motion](../../research/aether-optics/src/elastic.rs).
- Communication checks proceed through [thermal and mechanical observations](../../research/aether-optics/examples/thermal_motion.rs), [received levels](../../prototype/aether-core/examples/thermal_fluctuations.rs) and [decoding synthetic Wave frames](../../prototype/aether-core/examples/thermal_routing.rs).
- Received-level experiments cover 87 settings, 2,507 trials and 8,570 observation windows. There are 8,006 windows with requests and 564 without. These include paired seeds and reruns. Pass `arguments` in the [settings summary and argument list](../records/thermal_fluctuations.csv) directly to the level experiment. [Reception order by trial](../records/thermal_fluctuation_paths.csv) covers every setting with repeated observations. The [aggregator](../../prototype/aether-core/examples/fluctuation_summary.rs) reads completed CSVs alone, allowing summary checks without recomputing the physics.

This single command reads an existing example. In `trace`, `.` means a miss, `*` a duplicate, and `A` and `B` single reception on the indicated side.

```sh
grep '^holdout,40004,' docs/records/thermal_fluctuation_paths.csv
```

## A first local run

Start at the repository root without communication or external services. With dependencies already available, one line suffices.

```sh
cargo run --locked --offline -j 1 -p aether-optics --example thermal_motion -- 42
```

Use the same random sequence on three free sheets. The first stays dark. Each of the other two uniformly absorbs one unit of light per unit mass. With specific heat 1, absorption raises temperature from 1 to 2. Couple just one to a bath at temperature 1 with coefficient 0.05. Disable temperature dependence of viscosity and modulus to isolate the effect of temperature on fluctuation strength.

`kinetic_T` converts in-plane kinetic energy $K$ to a temperature scale via $2K/(47k)$. Subtract two rigid translations and one rotation from the 50 in-plane degrees of freedom of 25 nodes. Average over windows of 100 steps or 8 time units. Actual mean temperature $T$ from nodal heat capacities, velocity at fixed point $(2,2)$ and optical energy are instantaneous end-of-window readings. Set $k=10^{-6}$ and start time 0 at the end of initial absorption.

| Time | Cooling $T$ | Dark `kinetic_T` | After absorption, insulated | After absorption, cooling | Cooling center velocity $(v_x,v_y)$ | Cooling optical energy |
|---:|---:|---:|---:|---:|---:|---:|
| 8 | 1.670317 | 0.7913 | 1.5825 | 1.4599 | (0.000663, −0.001602) | 0 |
| 24 | 1.301194 | 1.1354 | 2.2710 | 1.6008 | (−0.001649, −0.000853) | 0 |
| 160 | 1.000335 | 1.0522 | 2.1044 | 1.0527 | (0.000444, −0.000918) | 0 |

Over the ten later windows from time 80 to 160 the means are 1.00222 in darkness, 2.00443 after absorption with insulation and 1.00704 after absorption with cooling. Heat returns to motion, so even a cooled region has a fluctuating instantaneous velocity. This is one trajectory at seed 42.

### Trying the API

```rust
use aether_optics::{Dissipation, ElasticSheet, Material, ThermalFluctuations};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut sheet = ElasticSheet::<1>::uniform(5, 5, Material::REFERENCE, 0.04)?
        .with_dissipation(Dissipation::viscous(0.16))?
        .with_thermal_fluctuations(ThermalFluctuations {
            boltzmann: 1e-5,
            seed: 42,
        })?
        .with_two_stage_integrator()?;

    for _ in 0..32 {
        sheet.advance()?;
    }
    let b = sheet.balance();
    assert!(b.kinetic > 0.0 && b.fluctuations.to_motion > 0.0);
    assert_eq!(b.optical, 0.0);
    println!("motion {}  heat {}  net {}", b.kinetic, b.thermal, b.net_heating());
    Ok(())
}
```

`ThermalFluctuations` is also available from `aether_core::spatial`. Existing sheets stay free of fluctuations unless explicitly configured. The `with_two_stage_integrator()` integration method is an independent option.

## Where does the first response arise?

### Sites of decision

Use the [cooling experiment](THERMAL_EQUILIBRIUM.md) and its [shared medium](../../prototype/aether-core/examples/thermal/medium.rs). The reference grid has 25×15 nodes over length 24 and height 14 with step 0.08. Specific heat is 0.1, conductivity 0.05 and surface cooling coefficient 0.002. In-plane shear and bulk viscosities are both 0.16, optical viscosity 0.10. Use expansion coefficient 0.03, modulus slope 2 and log viscosity slope 1.

1. Both responses and initial velocities normally start at zero. Only the `--primed` control assigns initial work 0.24 to B.
2. At each cycle start, every site that received the last request emits light nearby with default work 0.24. A emits at $(10,4)$ and B at $(10,10)$. There is no response at startup or after a miss. Both emit after a duplicate.
3. After 4 time units an independent source near $x=3$ emits one request with work 0.00017 and a waveform uniform along $y$. The inputs contain no receiver list.
4. A observes at $(19,4)$ and B at $(19,10)$ for 32 time units. Each registers reception when the absolute material derivative of the request's transverse displacement divided by 0.005 first **exceeds** sensitivity $L$. Save both the peak and first crossing time. Neither site uses the other's measurements.
5. Requests are 36 units apart. Continuous runs rotate through eight groups of three modes, two responses and one request. Reuse modes without erasure. During `--pause` suspend requests and responses while retaining heat, motion, residual light and the random sequence. Set both responses to zero on restart.

Pair seeds across conditions. For example, illumination from either side using seeds 10001 through 10256 does not give 512 independent initial states. Changes in step or grid alter random draws per unit time. In those cases compare distributions without assuming paired trajectories.

### First reception and fluctuation strength

Start with ordinary velocity Verlet integration, sensitivity 0.180 and a fresh sheet per trial. The denominator counts sheets. The last column gives single-reception rate and a [95% Wilson interval](https://www.itl.nist.gov/div898/software/dataplot/refman1/auxillar/propconf.htm). Treat trials within each row alone as independent Bernoulli samples. The intervals exclude parameter exploration and grid uncertainty.

| $k$ and condition | Trials | Miss | A only | B only | Both | Single rate and interval |
|---|---:|---:|---:|---:|---:|---:|
| 0 | 1 | 1 | 0 | 0 | 0 | Deterministic control |
| $10^{-6}$ | 64 | 64 | 0 | 0 | 0 | 0% [0, 5.7] |
| $10^{-5}$ | 128 | 128 | 0 | 0 | 0 | 0% [0, 2.9] |
| $3\times10^{-5}$ | 128 | 113 | 7 | 8 | 0 | 11.7% [7.2, 18.4] |
| $10^{-4}$ | 256 | 183 | 31 | 36 | 6 | 26.2% [21.2, 31.9] |
| $3\times10^{-4}$ | 128 | 67 | 27 | 27 | 7 | 42.2% [34.0, 50.8] |
| $10^{-4}$, send from right | 256 | 185 | 34 | 33 | 4 | 26.2% [21.2, 31.9] |
| $10^{-4}$, temperature dependence off | 128 | 100 | 11 | 15 | 2 | 20.3% [14.3, 28.1] |
| $10^{-4}$, advance 72 in darkness | 64 | 47 | 6 | 10 | 1 | 25.0% [16.0, 36.8] |

Local temperature determines fluctuation strength even with temperature-dependent properties disabled. Moving material changes density and placement relative to the probes, which can change received levels. Across 256 reference trials the peak standard deviations are 0.001341 for A and 0.001327 for B, close to the gap of about 0.00128 from sensitivity at rest.

**There is a mesh bias.** With zero fluctuations and emission from the left, A peaks at 0.17872192 and B at 0.17871216. Mirror symmetry is imperfect. `--right` preserves grid diagonals and the $y$ coordinates of A and B while mapping source, absorber and receivers by $x\mapsto24-x$ to send from the right. The small difference reverses with 0.17871106 at A and 0.17872076 at B. Both remain below sensitivity. Equal total single receptions with fluctuations in this sample give no general guarantee of fairness across directions.

### Matching levels to messages

Select the first seed giving each outcome in the reference trials. Repeat in `SpatialAether` with a synthetic `Wave`. The table gives measured peaks at each site. All four examples agree with the level-only calculation to eight displayed decimal places. The code checks the original ID and payload on reception.

| Seed | A | B | Decoding |
|---:|---:|---:|---|
| 10001 | 0.17856842 | 0.17862353 | Neither |
| 10007 | 0.18035299 | 0.17752652 | A |
| 10008 | 0.17786843 | 0.18012042 | B |
| 10014 | 0.18029846 | 0.18084767 | A and B |

Of six duplicates in the reference trials, three crossed at the same time and three differed by just one step. Local detection has no way to know immediately about reception at the other site. Record delivery and exactly-once processing separately.

## Once a side is selected, do responses continue?

### The first 12 requests

The sequences below use the two-stage method described later. Each run starts from rest with 12 successive requests on one sheet. Response work is the default 0.24. **Even after a miss the next request is new.** The count excludes retransmissions of the same message.

| Sensitivity $L$ | $k$ | Trials | Single by request 4 | Any single in 12 | Started by 4 and alternated to end | Requests (miss / A / B / both) |
|---:|---:|---:|---:|---:|---:|---|
| 0.180 | 0 | 1 | 0 | 0 | 0 | 12 / 0 / 0 / 0 |
| 0.180 | $10^{-6}$ | 24 | 0 | 0 | 0 | 288 / 0 / 0 / 0 |
| 0.180 | $10^{-5}$ | 24 | 0 | 0 | 0 | 288 / 0 / 0 / 0 |
| 0.180 | $3\times10^{-5}$ | 24 | 5 | 12 | 1 | 216 / 37 / 35 / 0 |
| 0.180 | $10^{-4}$ | 24 | 19 | 24 | 2 | 138 / 74 / 73 / 3 |
| 0.179 | 0 | 1 | 0 | 0 | 0 | 12 / 0 / 0 / 0 |
| 0.179 | $10^{-6}$ | 32 | 1 | 5 | 1 | 346 / 19 / 19 / 0 |
| 0.179 | $10^{-5}$ | 24 | 21 | 23 | 21 | 31 / 120 / 125 / 12 |

Starting by 4 and alternating to the end requires the first single reception by request 4, only misses before it and alternating singles through request 12. We count complete service from the first request separately. We added sensitivity 0.179 after observing a cold-sheet peak near 0.17872. Seeds start at 20001 for 0.180 and 30001 for 0.179. Reuse the same starting numbers within each group when changing fluctuation strength.

- At sensitivity 0.180 and $k=10^{-4}$, all 24 trials include at least one single detection. None goes all 12 requests without a miss or duplicate. Turning off temperature-dependent properties leaves single receptions in 14 of 16 trials with at most three alternating requests.
- At sensitivity 0.179 and $k=10^{-5}$, **four trials alternate throughout all 12 from the start**. First single reception occurs on request 1 in four trials, 2 in 12, 3 in five, and 5 and 6 in one each. These 23 runs alternate from that first single to the end, starting with A in 11 and B in 12.
- In the remaining trial both sites receive every one of the 12 requests. A single recipient creates one response source. Two recipients create two heat sources in the next cycle. The same response rule can sustain a succession of duplicates.
- As a comparison, with sensitivity 0.180 and $k=0$, specifying only the first response at B gives 12 alternating receptions, six per site. Priming has a large effect.

### Three actual decodes per example

Repeat two examples at sensitivity 0.179 and $k=10^{-5}$ using `Wave`. Measure temperature at the response emission locations just before sending each request. For all six compare numerical peaks, site decisions and next emission.

| Seed | Request | Prior emission | Temperature rise A / B | Peak A / B | Decode |
|---:|---:|---|---|---|---|
| 30002 | 1 | None | −0.000204 / 0.000903 | 0.178665 / 0.178435 | Neither |
| 30002 | 2 | None | −0.001081 / 0.000981 | 0.179147 / 0.178003 | A |
| 30002 | 3 | A | 0.034237 / 0.007182 | 0.177085 / 0.181369 | B |
| 30005 | 1 | None | 0.001609 / 0.001409 | 0.179063 / 0.179291 | Both |
| 30005 | 2 | Both | 0.037110 / 0.036282 | 0.179114 / 0.179048 | Both |
| 30005 | 3 | Both | 0.044876 / 0.045792 | 0.179363 / 0.179547 | Both |

### After cooling and when a used band receives no new light

With `--primed --pause 4 720 --rounds 8` prime B once, send four requests, wait 720 without communication, then send four more. Neither site receives startup work on resumption. At sensitivity 0.180 and $k=0$ all four after restart go unread. In 16 trials at $k=10^{-4}$ the first after restart reaches A alone in three and neither in 13. Eleven trials include at least one single reception in the four after restart and only one alternates throughout. Initial priming cannot ensure continuity across the pause.

In `--primed --omit 9 --rounds 9` observe the first band due for reuse at request nine without sending that request. Keep the response to the previous detection. In 12 trials at sensitivity 0.180 and $k=10^{-4}$, residual light reaches at most 0.00013893. There are zero threshold crossings. We distinguish a band with history and no new transmission from complete darkness. These observations apply only to the tested sensitivity and reuse interval.

## Following 128 requests from different initial states

### Choosing the condition

Among six settings for 12 requests from the left with no priming, temperature-dependent properties and fluctuations, select the largest fraction starting by request 4 and alternating to the end. Break ties first by fewer duplicates and then by more single receptions. Sensitivity 0.179 and $k=10^{-5}$ led with 21/24. The next best gave 2/24.

Because both sensitivity and fluctuation strength were explored, 21/24 cannot estimate success directly on unseen initial states. Fix the condition and use seeds 40001 through 40008. Response work is 0.24 and period 36. Leave the first site open and keep the settings unchanged after observations begin. Four-run controls reuse the first four seeds. Only on the finer grid use the previously fixed sensitivity ratio to get $0.16815162\times0.179/0.180\simeq0.16721744$.

### When alternation starts

**Four of eight trials alternate for all 128 requests from the first.** Requiring startup by request 4 with earlier misses allowed but no duplicates gives 6/8. Allow duplicates before the first single too, and all eight trials alternate from the first single through request 128. Of the 1,024 requests there are eight misses, 495 at A alone, 493 at B alone and 28 duplicates. With $k=0$ otherwise unchanged, all 128 requests go unread.

| Seed | First single | Prior misses | Prior duplicates | A only | B only | Alternating run to end |
|---:|---|---:|---:|---:|---:|---:|
| 40001 | Request 1, A | 0 | 0 | 64 | 64 | 128 |
| 40002 | Request 1, A | 0 | 0 | 64 | 64 | 128 |
| 40003 | Request 1, A | 0 | 0 | 64 | 64 | 128 |
| 40004 | Request 29, A | 1 | 27 | 50 | 50 | 100 |
| 40005 | Request 1, B | 0 | 0 | 64 | 64 | 128 |
| 40006 | Request 4, A | 2 | 1 | 63 | 62 | 125 |
| 40007 | Request 3, B | 2 | 0 | 63 | 63 | 126 |
| 40008 | Request 4, A | 3 | 0 | 63 | 62 | 125 |

The denominator counts eight trajectories. Wilson 95% intervals are 21.5–78.5% for alternation throughout (4/8) and 40.9–92.9% for sustained alternation starting by request 4 (6/8). The pattern after the first single emerged on inspection and remains a description of these runs. Treating 1,024 receptions as independent would contradict the premise that reception history changes the next material state.

#### The instant 27 duplicates end

At seed 40004 sensitivity stays at 0.179. Request 1 reaches neither site, 2 reaches both and both start emitting on 3. In the [request sequences](../records/thermal_fluctuation_paths.csv), row `holdout,40004` has one miss `.`, 27 duplicates `*` and 100 alternating `ABAB…`.

| Request | Prior emission | Peak A | Peak B | Reception | Sheet thermal energy at cycle end |
|---:|---|---:|---:|---|---:|
| 1 | None | 0.17827850 | 0.17875368 | Neither | 0.00011 |
| 2 | None | 0.17946041 | 0.17900775 | Both | 0.00397 |
| 28 | Both | 0.17963965 | 0.17981680 | Both | 0.46461 |
| 29 | Both | 0.17907479 | 0.17894611 | A | 0.44867 |
| 30 | A | 0.17750038 | 0.18029774 | B | 0.34844 |
| 31 | B | 0.18123711 | 0.17708843 | A | 0.29138 |
| 32 | A | 0.17704007 | 0.18137979 | B | 0.26163 |

At request 29, A exceeds sensitivity by about 0.000075 while B falls short by about 0.000054. This alone removes one response source on request 30. A now misses by about 0.00150 and B exceeds by about 0.00130. The local decisions directly change the number and position of subsequent heat sources.

The same band has carried light before. Just before request 29 the residual levels are 0.000084 at A and 0.000074 at B, comparable to the margins at threshold. Phase and amplitude change between emission and peak. Simple subtraction cannot attribute this request to thermal fluctuations alone. A later control changes the band of a single emission with earlier light still present.

### Heat balance and numerical error

Over the final 32 periods the ratio of net heat released to total input work is 0.999871–1.000050 across the eight trials. Heat-capacity-weighted mean temperature rise at request 128 is 0.006683–0.007046. Internal motion and instantaneous temperature keep fluctuating even near balance between driving and cooling. Exact return to the temperatures of the earlier deterministic periodic state is unnecessary.

- Energy error $|\epsilon|$ defined below accumulates to at most $8.22\times10^{-4}$ over 128 requests. At the end the ratio to total work is at most 0.00224%, yet the error exceeds the work $1.7\times10^{-4}$ of a single request. The largest change $\lvert\epsilon_j-\epsilon_{j-1}\rvert$ between adjacent cycle ends is $1.13\times10^{-5}$.
- With half the step in four 32-request trials this last maximum is $1.37\times10^{-6}$. Alternation also occurs at the changed step. Energy balance alone cannot tell us whether numerical error contributes to a particular threshold crossing.

### Changing material, direction, grid and pauses

| Condition | Trials × requests | Miss | A only | B only | Both | Longest alternation |
|---|---:|---:|---:|---:|---:|---:|
| Standard grid, first 32 requests of first four seeds | 4 × 32 | 1 | 50 | 50 | 27 | 32 |
| Thermal feedback off | 4 × 32 | 92 | 20 | 14 | 2 | 2 |
| Step 0.04 | 4 × 32 | 3 | 63 | 62 | 0 | 32 |
| Send from right | 4 × 64 | 7 | 120 | 118 | 11 | 64 |
| 49×29 nodes, calibrated sensitivity | 4 × 12 | 5 | 21 | 22 | 0 | 12 |
| Same fine grid without fluctuations | 1 × 12 | 12 | 0 | 0 | 0 | 0 |
| Standard grid, **only after** pause of 720 | 4 × 32 | 4 | 62 | 62 | 0 | 32 |

Turning off thermal expansion and changes in modulus and viscosity together leaves the exchange between heat and in-plane motion. There are 34 single receptions and at most two alternating requests. This control cannot separate the three material effects.

Sending from the right, the first singles occur on requests 1, 4, 11 and 6. On the fine grid they occur on 1, 3, 1 and 4. Each run alternates from its first single until observation ends. The trial count and duration leave the stability limit for each direction and grid open.

In the last row, all 128 readings through request 32 match their counterparts without a pause. After 720 of silence, the first singles occur on requests 2, 1, 4 and 1 after restart. All runs then alternate through the end. Two detect the first request on restart.

## Isolating what the response produces

Can thermal motion sustain alternation without response light? When both sites keep receiving the same request, can skipping one request recover single reception? The following explorations follow up on the earlier observations. Use sensitivity 0.179, $k=10^{-5}$ and two-stage integration on the standard grid.

### Keep detection active and vary only response strength

For seeds 40001 through 40004 send 32 requests each. Hold detection rules, request light and random number order fixed. Vary only the work $W$ each site emits after reception through 0, 0.12, 0.24 and 0.48. At $W=0$ only requests leave light, heat and motion in the medium.

| $W$ | Miss | A only | B only | Both | Trials alternating for all 32 | Longest alternation |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 87 | 20 | 14 | 7 | 0/4 | 2 |
| 0.12 | 17 | 53 | 53 | 5 | 1/4 | 32 |
| 0.24 | 1 | 50 | 50 | 27 | 3/4 | 32 |
| 0.48 | 1 | 48 | 48 | 31 | 3/4 | 32 |

At $W=0.24$ every value across 128 measurements on four seeds matches the opening 32 requests of the 128-request runs. Count no additional independent samples.

- With responses off, 34 requests still reach a single site. The next request can reach the same side again or neither, with alternation lasting at most two. Temperature-independent properties gave the same maximum of two. Under these conditions **the onset of single reception and its continuation to the next request can be examined separately**.
- At $W=0.12$, A and B each receive 53 requests alone, exceeding the 50 each at $W=0.24$. Only one run alternates from the start through all 32. Balanced totals cannot establish uninterrupted operation.
- At seed 40004 every case misses the first request and duplicates the second. Responses first enter on request 3. Peaks at $W=0$ are 0.178365 for A and 0.178756 for B, and at $W=0.48$ they are 0.180744 for A and 0.180027 for B. Alternation starts on request 5 at $W=0.12$ and on 29 at 0.24. At 0.48 duplicates persist for 31 consecutive requests through number 32. **Stronger responses can prolong duplicates.**

### Changing a history of duplicates

Select seed 30005 where all 12 requests reached both sites. Also take all four seeds (10014, 10077, 10099, 10108) where both peaks exceed 0.179 on rereading the first 128 velocity Verlet `low` runs. These selected cases cannot estimate duplication rates. Restart each with the two-stage method and follow through observation 36 under four interventions.

- `continue` keeps requests and responses running as before.
- `omit` skips only request 13. Respond to request 12 as usual. A site receiving nothing will give no response in the following period.
- `pause` suspends all emissions for 720 after request 12. Restart with request 13 alone.
- `silent` disables response light from request 1 with detection still active.

All five examples duplicate the first request under two-stage integration. Every measurement of the first 12 requests agrees across `continue`, `omit` and `pause`. Only 30005 still duplicates at request 12. The table marks the start of the final uninterrupted alternating run. Search from request 14 after omission and 13 after a pause. Numbers count from the start of the whole trial.

| Seed | Initial duplicates without a break | Start, continuous | Start after skipping 13 | Start after pause of 720 |
|---:|---:|---|---|---|
| 10014 | 3 | 4, B | 14, A | 13, B |
| 10077 | 1 | 2, B | 15, A | 13, A |
| 10099 | 8 | 9, B | 22, A | 14, A |
| 10108 | 4 | 5, A | 15, B | 16, B |
| 30005 | 15 | 16, A | 14, B | 13, B |

- **Seed 30005** duplicates through request 15 when run continuously and alternates for the remaining 21 from request 16. Skip just 13, and both sites respond in that period with neither detecting a request. At 14 both response sources are gone. A peaks at 0.17899666 and B at 0.17922105, so only B detects. Alternation lasts 23 requests from there. A misses by about 0.00000334.
- **Seed 10099** already alternates from request 9. Skip request 13 and both miss 14–19, both receive 20–21, then alternation returns at 22. A single omission can help or hinder alternation according to the preceding state.
- When request 13 is omitted, the highest peak in its usual band across five trials is 0.00013214. None crosses threshold. Over 180 requests in five `silent` trials with responses suppressed throughout, there are 129 misses, 18 at A alone, 27 at B alone and six duplicates. The longest alternation lasts two.
- Fluctuations continue during the 720 pause. Restart suppresses response sources even after reception immediately before the pause. Cooling, elapsed time, progression of the random sequence and response suppression act together. Their joint effect cannot isolate cooling.

## Changing one band with earlier light still present

Return to the end of 27 consecutive duplicates at seed 40004. Request 29 uses a component already used by 5, 13 and 21. Weak residual light changes both wave superposition and the velocity increment required to add the same work.

`--fresh N` sends and observes only request N on an independent transverse component never previously excited. Leave the old band intact. Forces on the medium from all components, optical loss, conversion to heat and thermal fluctuations continue. The intervention isolates adding new light to the **same component** as earlier light. The influence of earlier communication through heat and deformation persists. With `--omit N` observe the usual band after the response in that period without sending a request.

Use `--fresh` or `--omit` once at request 29 or its neighbors 28 and 30. Also use `--fresh` once on one of 5, 13 and 21, the earlier uses of that band. Follow all nine runs through request 32. These are interventions chosen after inspecting this case. Other initial states may yield different margins.

### A change in reception at request 29

All measurements before each intervention agree with the ordinary run at the same seed. The fresh component reads zero at both sites just before injection. At request 29 each run applies the usual rule for responding to the preceding reception.

| One intervention | Peak A at 29 | Peak B at 29 | Reception at 29 | Sequence 28–32 |
|---|---:|---:|---|---|
| Ordinary | 0.17907479 | 0.17894611 | A | `*ABAB` |
| Fresh only at 5 | 0.17907401 | 0.17894796 | A | `*ABAB` |
| Fresh only at 13 | 0.17906690 | 0.17894706 | A | `*ABAB` |
| Fresh only at 21 | 0.17912000 | 0.17901859 | Both | `**ABA` |
| Fresh only at 28 | 0.17907479 | 0.17894611 | A | `*ABAB` |
| Fresh only at 29 | 0.17911133 | 0.17902138 | Both | `**ABA` |
| Fresh only at 30 | 0.17907479 | 0.17894611 | A | `*ABAB` |
| Omit only 28 | 0.17808800 | 0.17815422 | Neither | `n..AB` |
| Omit only 29 | 0.00011608 | 0.00011808 | Unsent, undetected | `*nABA` |
| Omit only 30 | 0.17907479 | 0.17894611 | A | `*AnBA` |

`n` denotes an unsent and undetected window. `.` denotes a sent request that went unread. **In this case light remaining in the same band lowers B's peak by about 0.000075.** That alone switches single and duplicate reception. Moving just request 21 changes the decision on 29 eight periods or 288 time units later. Moving just 28 leaves the decision unchanged.

### Testing by reversing the light

`--invert N` reverses the sign of request N's waveform. Detection uses magnitude, so reversing a fresh component should leave the outcome unchanged. In a component carrying residual light the sign also changes the coefficient needed to [inject fixed work](../../research/aether-optics/src/elastic.rs).

Denote the profile by $u$, optical velocity just before injection by $v$, coefficient by $g$ and mass matrix by $M$. Write $N=u^\mathsf{T} M u$ and $P=u^\mathsf{T} M v$. The work needed for $v\gets v+g u$ is

$$
W=P g+\frac{N g^2}{2}.
$$

For roots $g_+,g_-$ of opposite signs and positive fresh-component root $g_0$, we have $g_+\lvert g_-\rvert=2W/N=g_0^2$. Keep work at 0.00017 in every case and record the signed coefficient as `probe_gain`.

| Component and sign at 29 | Coefficient $g$ | Peak A | Peak B | Reception |
|---|---:|---:|---:|---|
| Used, positive | 0.004998008450 | 0.17907479 | 0.17894611 | A |
| Used, negative | −0.004997268837 | 0.17914787 | 0.17909666 | Both |
| Fresh, positive | 0.004997638630 | 0.17911133 | 0.17902138 | Both |
| Fresh, negative | −0.004997638630 | 0.17911133 | 0.17902138 | Both |

- Positive reruns on both used and fresh components reproduce every shared measurement for all 32 requests in the preceding section. All four runs above also agree through request 28. Cumulative input at 29 is 12.96493 in every case. The value of $g_+\lvert g_-\rvert/g_0^2$ is 1.0000000000000004.
- **On a fresh component all records of all 32 requests agree apart from sign settings and the injection coefficient.** On the used component the positive injection has slightly greater coefficient magnitude and a lower B peak. Reversal raises B's peak by about 0.000151 and crosses threshold. Coefficient magnitude alone cannot explain this.
- Relative to the fresh component, B's peaks for positive and negative light on the used component differ by about $-7.5274\times10^{-5}$ and $+7.5275\times10^{-5}$. Their mean matches the reference within $4.86\times10^{-10}$. This agrees with previous optical velocity superposing with the current waveform on the same component. Peaks are maxima over a window, and field and heat also differ during it. The agreement cannot establish linearity of the full system.
- Keep 29 in its ordinary direction and reverse **only 21**. B now peaks at 0.17909106 at request 29 and both receive. Reversing only 28, which uses another component, gives 0.17894611 and only A receives. A change in one earlier request can leave its duplicate reception unchanged and alter reception eight periods later. This history effect belongs to the particular trajectory examined.

## Reading the result in a distributed system

| Sheet variable or operation | Communication reading | Unresolved here |
|---|---|---|
| Light from a source with work 0.00017 | A request emitted without consulting a destination list | Guaranteed reachability, retries or persistence |
| Crossing sensitivity at a site | Local detection, with duplicates and misses visible in aggregate | Whether another site received or processing finished |
| Next flash by a detecting site | Externally supplied response work changes local state and affects the next request | Conversion to CPU usage or queue length |
| Heat, deformation and residual light | Recent load persists over different timescales | Expiry from attenuation alone or erasure of past content |

Long runs track optical detection. Each site uses just its own previous decision to determine whether to emit. The aggregator compares the two sites after the experiment. The simulator shares a time step. Delays and synchronization between nodes communicating on real machines remain untested.

In the [late arrival test](../../prototype/aether-core/tests/thermal.rs) emit with one probe present, then add a second at the same coordinates ten steps later. Both decode the same ID and value once each. Explicit absorption removes the light. Thermal motion continues but the old message goes unread. Both decoding checks start after the second probe joins. This provides no guarantee of reading messages that have already passed.

In 544 dark windows and 20 windows with a used band and no new request, zero of the 564 windows cross sensitivity. The latter contain residual levels up to 0.00013893, and such a component can affect a future reception. What is unreadable now can still matter later.

Ordinary `Aether` delivery rules remain unchanged. Applications that cannot tolerate duplicates still need a separate procedure such as checking processed IDs or committing an outcome. Here material history biases the next detection site and sustains alternating reception under specific conditions.

## Mechanism

### Motion that remains in the dark

The [preceding cooling experiment](THERMAL_EQUILIBRIUM.md) uses absolute reference temperature $T_0=1$. Even a fully cooled state contains internal energy. Give node $i$ heat capacity $C_i$ and heat difference $Q_i$ relative to the reference.

$$
T_i=1+Q_i/C_i,\qquad U_i=C_i+Q_i=C_i T_i
$$

A node with $Q_i<0$ can still supply heat as long as $U_i>0$. No outside operation specifies which node to shake. Internal heat generates motion in the very triangle and direction where viscosity dissipates it. The three nodal forces sum to zero to avoid accelerating the entire sheet in one direction.

See [Donev, Vanden-Eijnden, Garcia & Bell, On the Accuracy of Finite-Volume Schemes for Fluctuating Hydrodynamics](https://arxiv.org/abs/0906.2425) for discrete fluctuation and dissipation, and [Stoltz, Stable schemes for dissipative particle dynamics with conserved energy, section 3](https://arxiv.org/pdf/1612.04154) for local acceptance with finite internal energy. The triangular elastic body, optical coupling and mapping to communication are hypotheses of this repository. The model uses no measurements of a classical luminiferous aether.

### A round trip through the same viscous component

[Viscosity](../../research/aether-optics/src/elastic/dissipation.rs) and [fluctuations](../../research/aether-optics/src/elastic/fluctuations.rs) use the same gradient rows $b$ corresponding to shear components $\partial_x v_x-\partial_y v_y$ and $\partial_y v_x+\partial_x v_y$ and area change $\partial_x v_x+\partial_y v_y$. With mass matrix $M$ normalize as follows.

$$
\nu=b^\mathsf{T}M^{-1}b,\qquad
z=\frac{b^\mathsf{T}v}{\sqrt{\nu}}
$$

The kinetic energy accessible along one row at this instant is $z^2/2$. Other rows need not be orthogonal. Recompute from current velocity for every row. Since $b^\mathsf{T}v=0$ for rigid translations and rotations, increments along $M^{-1}b$ preserve total linear and angular momentum.

For current triangle area $A=J/2$, time $h=\Delta t/2$ and viscosity $\eta$, first make a proposal from an Ornstein–Uhlenbeck process with fixed coefficients.

$$
a=e^{-hA\eta\nu},\qquad
T_*=\frac{3}{\sum_{i=1}^3 1/T_i},\qquad
\sigma^2=kT_*(1-a^2),\qquad
z'=az+\sigma\xi,\quad \xi\sim\mathcal{N}(0,1).
$$

$k$ is `ThermalFluctuations::boltzmann`, a coefficient in simulation units that sets the energy scale per resolved degree of freedom. For an infinite reservoir at constant temperature it preserves the variance of $z$ at $kT_*$. Equal division of work among three nodes makes the entropy slope with respect to heat the arithmetic mean of reciprocal temperatures. This leads to harmonic mean $T_*$. The temperature dependence of viscosity itself continues to use the **arithmetic mean temperature** of the three nodes.

### Finite heat and the reverse probability

For proposed work $\Delta K=(z'-z)(z'+z)/2$ compute $Q'_i=Q_i-\Delta K/3$. Reject the exchange on this row if any $T'_i\leq0$. For remaining proposals, hold deformation and other velocity components fixed and use Metropolis–Hastings with the local density $\pi(z)\,dz\propto\exp[\sum_i C_i\ln(T_i)/k]\,dz$ defined from nodal thermal entropies.

$$
\ln R=\sum_i \frac{C_i}{k}
      \ln\!\left(1-\frac{\Delta K}{3U_i}\right)
      +\ln\frac{\sigma}{\sigma'}
      +\frac12\left[\xi^2-
           \left(\frac{z-a'z'}{\sigma'}\right)^2\right].
$$

$a',\sigma'$ are reverse coefficients calculated **from the proposed heats**. Accept with probability $\min(1,R)$ and simultaneously update $v\leftarrow v+M^{-1}b(z'-z)/\sqrt{\nu}$ and all three heats. Rejection retains both. The finite-bath correction holds for this conditional distribution of one row. Conduction, exchange with the environment, optical absorption and viscosity and spring relaxation remain deterministic. Exact sampling of a thermal equilibrium distribution for the entire sheet remains unestablished.

- For `k=0` or zero in-plane viscosity throughout, use the previous deterministic procedure. Where fluctuations are active, the stochastic row handles viscosity in its own direction. Applying ordinary resistance again would count it twice.
- Use SplitMix64 and a Box–Muller transform with separate state per trajectory. Reserve three uniform draws per triangle row in each half step. Advance inactive rows by the same amount to avoid shifting the sequence elsewhere after a rejection or a remote change to zero viscosity. `proposals` counts only positive-viscosity rows. A failed full step advances neither state, heat, counters nor random sequence. Results repeat for the same executable, settings and initial conditions. Math libraries can differ at the bit level.
- Light remains coherent information-bearing transverse motion. In-plane motion changes propagation via deformation, density and temperature-dependent material properties. Exactly zero transverse oscillation stays zero. The model omits thermal production of photons and detector dark counts. Unlit controls check this design in both numerical integration and decoding.
- `Balance::generated` accumulates positive transfers to heat. `fluctuations.to_motion` accumulates the reverse. `net_heating()` gives their difference, excluding adiabatic changes and heat exchange with the exterior. Neither cumulative value is added to total energy again. With reversible transfers, `total_entropy_change()` need not increase at every step of a single trajectory.
- When fluctuations are active, current available energy alone no longer bounds future amplitude. `signal_speed_bound()` and `SpatialAether::level_bound()` therefore return positive infinity and `reclaim_if_quiet()` releases no slot. `absorb()` remains available for explicit extraction of light.

### Weak light and integration error

Even with exact agreement between heat removed and motion gained on one row, finite-step integration of elastic motion leaves error. With weak light a small error relative to the entire sheet can exceed the work of a request. We therefore record

$$
\epsilon(t)=E_{\rm sheet}(t)+Q_{\rm bath,out}(t)-Q_{\rm bath,in}(t)-W_{\rm input}(t)
$$

in **absolute units**. Set the reference state to zero and include the thermoelastic correction in $E_{\rm sheet}$. We also examine $\epsilon_{\rm light}-\epsilon_{\rm dark}$ with common random sequences and only the presence of light varied. Since decisions to reject and states can diverge during evolution, a small difference alone cannot establish accuracy.

[Elastic integration](../../research/aether-optics/src/elastic.rs) defaults to velocity Verlet. `with_two_stage_integrator()` puts two drifts between the same thermal half steps. Write $K_b$ for an impulse over $b\Delta t$ and $D_c$ for drift at constant velocity over $c\Delta t$. The sequence is

$$
K_\lambda,\ D_{1/2},\ K_{1-2\lambda},\ D_{1/2},\ K_\lambda,\qquad
\lambda=\frac{3-\sqrt{5}}4.
$$

Use the two-stage splitting of [Blanes, Casas & Sanz-Serna, Numerical integrators for the Hybrid Monte Carlo method, equation 39 and section 6](https://arxiv.org/pdf/1405.3153). Here we choose the root canceling the leading energy-error term $4\lambda^2-6\lambda+1$ for small harmonic oscillations. Nonlinear trajectories and phases retain second-order accuracy. This costs one additional intermediate force evaluation. Check triangle inversion at each drift. Both adiabatic temperatures use entropy immediately after the first heat exchange. Random draw count, heat exchange frequency and reception time resolution are unchanged.

## Accuracy and controls that can falsify the model

### Isolating one viscous component

Couple three vertices of equal heat capacity $C$ to one fixed stress component only. For initial temperature 1, initial speed zero, $U=3C$ and $p=3C/k$ we can derive the conditional density and moments for this row.

$$
\pi(z)\propto (1-z^2/(2U))^p,\quad
|z|<\sqrt{2U},\qquad
\langle z^2\rangle=\frac{2U}{2p+3},\qquad
\langle z^4\rangle=\frac{3(2U)^2}{(2p+3)(2p+5)}.
$$

The [single-component test](../../research/aether-optics/src/elastic/fluctuations.rs) uses $C=0.25$ and $k=0.2$ for a substantial finite-capacity effect. Discard 256 samples and measure 40,000. The mean is −0.004070, second moment 0.143512 (theory 0.142857) and fourth moment 0.051595 (theory 0.051429). Of 40,256 proposals including preparation, 1,740 are rejected, 148 for insufficient heat. There is no clamping to a temperature floor.

Alongside motion amplitude test **how quickly the preceding motion is forgotten**. Use heat capacity $C=1000$, $k=0.01$, log viscosity slope 1 and reference damping exponent 0.36. For a sufficiently large bath the second moment approaches $kT$ and one-step correlation $\langle z_n z_{n+1}\rangle/\langle z_n^2\rangle$ approaches viscous damping factor $a=\exp[-0.36\exp(T-1)]$. The table uses 32,768 samples per temperature.

| Absolute temperature | Second moment (computed / limit) | One-step correlation (computed / limit) |
|---:|---:|---:|
| 0.75 | 0.007678 / 0.007500 | 0.7625 / 0.7555 |
| 1.50 | 0.015151 / 0.015000 | 0.5597 / 0.5524 |

Under this viscosity law higher temperature gives larger motion and a faster loss of correlation with the previous velocity. This tests one local stress component. Optical lifetime and message expiry require separate measurements.

[Whole-sheet tests](../../research/aether-optics/tests/fluctuations.rs) cover translation and angular momentum, heat exchange in both directions, darkness, different materials, relaxation springs with cooling and retry after failure. Changing distant viscosity leaves the measured local state identical until the disturbance can arrive. All three viscous components are positive in every cell of the older runs. Reserving draws for inactive rows preserves those results.

In [communication tests](../../prototype/aether-core/tests/thermal.rs) a preexisting and a late probe each decode the same light once. A separate [basis compression check](../../prototype/aether-core/src/spatial.rs) compares six optical components integrated directly with a reduction to two under the same random sequence. All communication inputs are synthetic. The experiments assess neither cryptographic strength nor confidentiality.

### Step, grid and dark controls

Take $k=10^{-4}$. Read temperature and energy at cycle ends. Report mean error over the whole illuminated sheet separately from the difference relative to a dark sheet with the same random sequence. One request uses work $1.7\times10^{-4}$.

| Velocity Verlet step | Single reception | $\operatorname{mean}\lvert\epsilon\rvert$ | Lit and dark pairs | $\max\lvert\epsilon_{\rm light}-\epsilon_{\rm dark}\rvert$ |
|---:|---:|---:|---:|---:|
| 0.08 | 67 / 256 | $7.82\times10^{-4}$ | 128 | $7.16\times10^{-9}$ |
| 0.04 | 31 / 128 | $1.92\times10^{-4}$ | 64 | $1.43\times10^{-9}$ |
| 0.02 | 13 / 64 | $4.76\times10^{-5}$ | 32 | $3.50\times10^{-10}$ |

Halving the step reduces whole-sheet mean absolute error to about one quarter. The difference with common random sequences stays small at each step. In four trajectories over 16 dark periods the maximum absolute velocity Verlet error reaches 0.00538. Weak inputs to an evolved system warrant a new check of integration effects.

With two stages at step 0.08 and the same 256 seeds, mean absolute error falls by a factor of about 404 to $1.94\times10^{-6}$. **All 256 first-window classifications agree with the original four-way decisions.** Across 128 pairs with darkness, the maximum error difference is $3.54\times10^{-10}$. At two-stage step 0.04, 64 trials give 16 singles and mean absolute error $2.18\times10^{-7}$. The maximum absolute error over eight trajectories of 16 dark periods is $1.65\times10^{-5}$. Across all 544 dark windows of both methods, optical energy and received levels are exactly zero.

On a 49×29 grid the fluctuation-free peaks are 0.16694821 at A and 0.16695678 at B. At sensitivity 0.16815162 from [the previous calibration](THERMAL_EQUILIBRIUM.md), 48 trials give one A only, five B only, three duplicates and 39 misses. Single reception is 12.5% with Wilson interval 5.9–24.7%. At coordinate scale $s=2$, multiply work by $s^2$ and the step by $1/s$. Hold $k$ fixed per degree of freedom in grid units. Refinement adds short-wavelength fluctuating degrees of freedom, leaving physical spatial averaging scales unmatched. Grid convergence of reception rates remains open.

## Replication

### Short smoke tests

Run at the repository root. Using `rustc` avoids building communication packages. All inputs are synthetic. Use external CPUs for long sequences and large seed sets.

```sh
out=$(mktemp -d)
rustc --edition=2021 -Funsafe_code -Copt-level=3 -Ccodegen-units=1 --crate-type lib \
  --crate-name aether_optics research/aether-optics/src/lib.rs -o "$out/libaether_optics.rlib"
rustc --edition=2021 -Funsafe_code -Copt-level=3 -Ccodegen-units=1 \
  --extern aether_optics="$out/libaether_optics.rlib" \
  research/aether-optics/examples/thermal_motion.rs -o "$out/motion"
rustc --edition=2021 -Funsafe_code -Copt-level=3 -Ccodegen-units=1 \
  --extern aether_optics="$out/libaether_optics.rlib" \
  prototype/aether-core/examples/thermal_fluctuations.rs -o "$out/lab"
rustc --edition=2021 -Funsafe_code \
  prototype/aether-core/examples/fluctuation_summary.rs -o "$out/stats"

"$out/motion" 42
"$out/lab" --k 0 --two-stage > "$out/still.csv"
"$out/lab" --k 0.0001 --seed 1 --two-stage > "$out/pulse.csv"
"$out/lab" --k 0.0001 --seed 1 --two-stage --blank > "$out/dark.csv"
"$out/stats" "$out/still.csv" "$out/pulse.csv" "$out/dark.csv"
"$out/stats" --pair "$out/dark.csv" "$out/pulse.csv"
```

`--pair` matches each seed in the first CSV with the second for the first window only. `same_outcome` counts matching four-way classifications, miss, A, B or both. The main lit versus dark comparisons are `mean_abs_error_difference` and `max_abs_error_difference`.

### Decoding synthetic Wave frames

Reproduce one request as follows, without sending any packets externally. `thermal_routing` uses the earlier initial conditions, so pass `--cold` explicitly and match `--conductivity` and `--surface` to the numerical runs above. The two arguments following `--fluctuations` are $k$ and seed. `--two-stage` is optional.

```sh
cargo run --locked --offline -j 1 --manifest-path prototype/Cargo.toml -p aether-core --example thermal_routing -- \
  --local 0.18 --cold --conductivity 0.05 --surface 0.002 \
  --fluctuations 0.0001 10007 --rounds 1
```

For three successive requests these settings reproduce a miss, A only and B only. Changing seed to 30005 gives three duplicates. Encoding and decoding frames in addition to optical integration costs more than `thermal_motion` even on short examples. This assumes optimized binaries are available.

```sh
cargo run --release --locked --offline -j 1 --manifest-path prototype/Cargo.toml -p aether-core --example thermal_routing -- \
  --local 0.179 --cold --conductivity 0.05 --surface 0.002 \
  --fluctuations 0.00001 30002 --rounds 3 --two-stage
```

In `thermal_routing`, `peak_energy_error` is maximum **relative** error after input work becomes positive. It can exceed 1 for a single tiny request on a moving sheet. In `thermal_fluctuations`, `energy_error` is the **signed error in absolute units** at cycle end. The accuracy comparison above uses the latter.

### Input and output conventions

- `--seed S --trials N` uses consecutive seeds $S$ through $S+N-1$ once each. Each trial starts with a fresh sheet and reuses that sheet for the number of rounds set by `--rounds`. Defaults are seed 1, one trial, one request, $k=10^{-4}$ and sensitivity 0.180. Library fluctuations default to zero.
- `--warmup TIME` advances without illumination before the first period. `--pause N TIME` pauses after observation N. Both durations are integer multiples of the step. `--blank` suppresses all illumination and `--omit N` removes only the specified request. `--primed` primes B locally only at the start.
- `--fresh N` moves only that request's emission and observation to an unused independent component. Earlier light, heating and emission history persist. Response bands are unchanged. Use separately from `--blank` and `--omit`. Zero in `fresh_round` denotes normal rotation among eight groups.
- `--invert N` reverses the velocity waveform of just that request. It can accompany `--fresh`. Zero in `invert_round` gives the ordinary direction in every cycle. `probe_gain` is the signed coefficient actually injected, zero for unsent requests. Recording began with the last six `phase_*` runs. Earlier values remain blank, and reruns with the current version populate this column too.
- `--work W` changes work per response from the default 0.24. With `--work 0` receivers still detect but emit no response next cycle. Request work stays fixed. `response_work` is the configured value. `prior_A/B` records who actually emitted.
- `--passive` suppresses thermal feedback on material properties. `--right` reverses illumination direction. `--grid` doubles divisions along both axes. Each `--refine` halves the time step, up to three times. `--threshold L` overrides grid-specific default sensitivity.
- In time series `round` starts at one. `time` marks the end of the period. `prior_A/B` records sites emitting at its start. `probe` indicates whether a request was sent. `residual_A/B` gives instantaneous levels in the same band just before request emission. `first_A/B` measures time from emission to first crossing, blank if none. `level_A/B` gives window maxima. `accepted_A/B` records independent detection decisions.
- `input` gives cumulative work. `thermal` gives heat relative to reference and `thermoelastic` the thermoelastic correction. `generated` and `to_motion` accumulate transfers in each direction. `min_T` and `max_T` give minimum and maximum absolute nodal temperature at cycle end. `proposals`, `rejected` and `exhausted` are cumulative within a trial. Sum final values only.
- In the summary CSV `first_*` refers to the first window and `restart_*` the first window after a pause. `none,A,B,both` counts **only windows where a request was sent**, including immediately after restart. `first_single` is the initial single reception rate and `lower_95,upper_95` the 95% interval. Fields are blank for no first request or just one trial. `silent_hits` counts unsent windows where at least one site crosses sensitivity.
- `single_by_four` counts trials with a single by round 4 and `ever_single` those with one at any point. `fully_alternating` requires alternating singles for all of at least two requests. `started_and_alternated` counts uninterrupted series of at least four with the first single by request 4, only prior misses and subsequent alternation to the end. `longest_alternation` is the longest run of alternating receptions across trials. A pause breaks a run.

### Reading a sequence between pauses

The [sequence list](../records/thermal_fluctuation_paths.csv) summarizes every condition with at least two observations using `--paths`. Each seed has one row per uninterrupted segment. For input CSVs under `data` the following example regenerates a summary.

```sh
"$out/stats" --paths data/holdout.csv data/holdout_restart.csv data/double_*_30005.csv
"$out/stats" --paths data/memory_*.csv data/phase_*.csv
```

- `start` and `end` give observation numbers across the whole trial. `pause` is the rest time immediately before that segment. In `trace`, `.` means a miss, `A` and `B` singles and `*` a duplicate. For unsent requests the corresponding outcomes use `n`, `a`, `b` and `d` respectively.
- `first_single_round` is the first singly received request in the segment. `first_break` is the first subsequent observation to break alternation by duplication, miss, repeated side or omission. Leave blank where inapplicable. Both use whole-trial numbers.
- `longest_alternation` is the longest alternation in a segment and `alternating_tail` the length continuing to the segment end. A lone single at the end counts as one.
- `final_thermal` gives heat at segment end. Divide it by total heat capacity 33.6 for the heat-capacity-weighted mean temperature rise. `tail32_net_over_work` divides net heat released in the final 32 periods by total input over those periods. Leave blank if no two observations 32 periods apart exist in the segment or if the denominator is zero. `max_error_change` is the maximum absolute change in `energy_error` between adjacent observations within the segment.

### Numerical checks

```sh
cargo test --locked --offline -j 1 -p aether-optics --lib fluctuations -- --nocapture --test-threads=1
cargo test --locked --offline -j 1 -p aether-optics --test fluctuations --example thermal_motion -- --test-threads=1
cargo test --locked --offline -j 1 --manifest-path prototype/Cargo.toml -p aether-core --lib --test thermal -- --test-threads=1
cargo test --locked --offline -j 1 --manifest-path prototype/Cargo.toml -p aether-core --example thermal_fluctuations \
  --example fluctuation_summary --example thermal_routing -- --test-threads=1
```

The [aggregator](../../prototype/aether-core/examples/fluctuation_summary.rs) also checks per-seed order, detection, next emission, heat limits and rejection counts. Combine each condition into one CSV. Keep steps, sensitivities, pause times and durations separate.
