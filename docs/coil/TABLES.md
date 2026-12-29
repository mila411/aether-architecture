# The thirty measurement tables

[Coil](README.md) · [Checks and reproduction](CHECKS.md) · [Law and units](MEDIUM.md)

16,552 rows. The grid has `n` sites per elastic length and `n` samples per time unit. Optical cells span `8/n` in material coordinates. Tick `j` covers `[j/n,(j+1)/n)`. The initial condition is section 0. A transfer on tick 640 is included at section 641. Start and end fields for contacts, visits and strokes are ticks, with exclusive ends. Cuts, flight, length, centroids of visits and the saved time in the continuation studies use model units. Work centroids use signed material positions.

A shared strip includes positions in $(-1,1)$. The two middle cells are at $\pm 1/(2n)$. Core work is summed over $|x|<1/8$. A closed stroke needs a subsequent idle step. `visits` counts the beginnings of intervals of positive incident light at either face. `ended` and `seal` are sufficient results, never promises of new activity when zero.

Missing tick, limit, time, estimate, peak for an uncertified quiet period, and inapplicable horizontal lower bounds are encoded by −1. Missing work centroids, unavailable gauge errors and unknown quiet margins use −2. Missing energy and work use zero. In the echo tables `returned` is the **fraction** of the first loss taken back at the other face. `k_e4` is the remaining energy divided by the fourth power of the dose. The open rows have no B. The material fit uses zero as its reference delay.

`direct`, `flipped` and `paired` in the orbit study count unequal local samples, reflected samples and sums of opposite sites in the two fixed comparison windows. In the aperture sweep the comparison uses the common length of the first two active episodes. Its `mirror` flag additionally requires two complete episodes of equal duration. `complete_same` there requires identical external light through the cut and both optical fields empty. The client table instead distinguishes a matching finite prefix and exhaustion. Every formula for work uses the nominal local update. See [the rounding test](TAIL.md) before interpreting a very small payment.

## One optical return

| Data | Rows | Contents |
|---|---:|---|
| [material.csv](material.csv) | 6 | Independent weak-field integrals on a material road. The cross and square columns multiply inverse mass and its square. |
| [moving.csv](moving.csv) | 6 | Free-span quadrature with the delay moment, its end-to-end change and the even-profile lower bound. |
| [recovery.csv](recovery.csv) | 153 | Open and opposite exits. Includes the first charge, both face outputs, two-body cost, centroid and variance of the returning flux, and residual tests. |
| [fits.csv](fits.csv) | 42 | Inverse-mass coefficients from ideal, 1 and 2. Mass 16 is held out. The three delay columns are differences from the material path scaled by mass over dose. |
| [registration.csv](registration.csv) | 150 | Change a single flight cell, sweep the offset at 32 and redistribute a fixed total length between the arms. Several settings deliberately recur. |
| [masses.csv](masses.csv) | 165 | Mass and dose controls at 64, including unequal inertias. The fixed support mass fields are unused. |
| [yielding.csv](yielding.csv) | 28 | Reinstate the dark load at seven incident energies. Each dose has four rows in the order open and free at drag 0, then open and free at drag 4. The cut is 11. |
| [frontier.csv](frontier.csv) | 8 | Small free cross term past the initial sweep. The focus is on its sign under mesh refinement. |
| [refined.csv](refined.csv) | 24 | All three direct paths per point used in the fine cross-term calculation. |

## Further travel and work

| Data | Rows | Contents |
|---|---:|---|
| [states.csv](states.csv) | 272 | The laboratory at seven cuts, with a shorter fine-grid series. Includes incomplete strokes, the first two marks, the two-centre estimate and the trip budget. |
| [visits.csv](visits.csv) | 655 | Completed positive face-entry intervals at the last cut for each case. Ports 0 and 1 mean A and B. Times of centroid and standard deviation are in physical units. |
| [marks.csv](marks.csv) | 936 | Every closed stroke in those cases. Includes central work, two individual cells, sum of absolute impulses, number of active space-time cells and peak work per length and time. |
| [captures.csv](captures.csv) | 76 | Requested collection time, actual tick, work before and after collection, energy and both momentum components removed, and whether a silent full circuit has been observed. |
| [after.csv](after.csv) | 108 | Individual marks through 35 on the intercepted branches. Join by resolution and requested collection time. |
| [duration.csv](duration.csv) | 210 | Longer cuts, including partial visits. The horizontal lower bound applies at complete crossings. The late counts are nominal. |
| [gauge.csv](gauge.csv) | 754 | Changing the resting length, mass, light, tap and road. Only the first two completed opposite transfers can give an estimate. The cut is 19. |
| [aperture.csv](aperture.csv) | 261 | Opening, mass, width, dose, arm, yield, drag and mesh controls. Compares all illuminated and dark steps against the bare strip, and the first two occupied work windows. |
| [quiet.csv](quiet.csv) | 199 | Terminal tests at a range of drag coefficients and small changes to flight, width clearance, dose and yield. The first cut is 24. The independent full-period test ends at 40. |
| [symmetry.csv](symmetry.csv) | 136 | Same two windows with separately sampled, exactly paired and deliberately biased spatial profiles, at two drag coefficients. |
| [brackets.csv](brackets.csv) | 14 | Adjacent tested fractions with and without each stroke. Reversals are counted on the measured set. |
| [taps.csv](taps.csv) | 395 | Every tested point in the finer tap study. Peak relative speeds are oriented along the anticipated impulse. The stored site is a full-ring index. |

## What can be read

| Data | Rows | Contents |
|---|---:|---|
| [clients.csv](clients.csv) | 30 | Restricted readers on native child-process output. Prefix and octets count serialized bytes. Load zero means no coupling. Exhausted means zero light inside. |
| [sections.csv](sections.csv) | 1,061 | One row every eight steps at 64. The last three activity columns sum incoming A, incoming B and work over the preceding eight steps, initially zero. |
| [field.csv](field.csv) | 1,061 | The corresponding 128 position bins. Each integer is 100,000 times the mean front-minus-back speed over eight consecutive sites, rounded to nearest. Only the display uses this quantization. |
| [pixels.csv](pixels.csv) | 226 | The two strong strokes. Every positive local transfer, without spatial or temporal binning, with strip index 0 through 127 and incident tick. |
| [budgets.csv](budgets.csv) | 154 | Cross-sections of the displayed cases. Errors are running maxima over every step. The active case may include escapes at taps as well as misses. |

## The dark continuation

| Data | Rows | Contents |
|---|---:|---|
| [tail_inputs.csv](tail_inputs.csv) | 7,680 | Unsigned hexadecimal binary64 bits, ordered by section then elastic site. R and L are retained separately on both skins. |
| [certificates.csv](certificates.csv) | 9 | Exact integer decisions on the saved states. Upper, lower and excess are scaled slack values. The decimal future bill is an estimate only for an isolated infinite continuation. |
| [cycles.csv](cycles.csv) | 5 | End of the search for a repeated binary64 section. Each threshold count is inclusive. The last two columns cover a replayed circuit after repetition. |
| [decay.csv](decay.csv) | 1,728 | All nominal closed work episodes up to the respective comparison cuts, including the unresolved tail. |
