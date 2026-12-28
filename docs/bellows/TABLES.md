# Bellows measurement index

[Overview](README.md) · [Reproduce](README.md#reproduction) · [Bounds and tolerances](CHECKS.md) · [Generator](../../research/aether-bellows/examples/bellows_measure/main.rs)

There are 7,618 data rows in 26 files. Each CSV has a header. `none` means a missing or inapplicable measurement. A zero means a measured or computed zero. Dates and positions are in the dimensionless units of the calculation. Dates restart at each preparation. The reference time $\tau$ is used to display intervals and prepare gaps. Divide raw optical times by $\tau$ to compare them with the [observatory](index.html).

## The returning light

[Optical sweep](../../research/aether-bellows/examples/bellows_measure/light.rs) · [Interpretation](ORDER.md)

Here `gap` is a signed initial distance in units of $c\tau$. In opposed pairs positive means right first. `lead` is a distance in the laboratory units. `interval` is the actual wait between entries. `delta` is left energy less right energy. `bin24`, `bin32` and `bin36` compare separately rounded energies at widths $2^{-24}$, $2^{-32}$ and $2^{-36}$. The labels `L` and `R` name the brighter exit. No other column goes to this reader.

| Table | Rows | What varies and what is recorded |
|---|---:|---|
| [order](order.csv) | 582 | Six readers at 97 gaps. First penetration and its rate at second entry, compression, simultaneous pressure duration, contrast and residual motion. |
| [relay](relay.csv) | 142 | Two finite readers on 71 Keel sections. Old status, interval and contrast, including unresolved old entries. |
| [limits](limits.csv) | 64 | Dose, fixed length and rising force, falling gap at fixed force, or coupled faces at fixed period. `scaled` divides contrast by $4E^2/(bc^2)$ at the incident dose. `weak` gives the leading term. |
| [bias](bias.csv) | 56 | Seven gaps and eight preparations. Drift moves both faces. `half_speed` adds opposite speeds. `skew` multiplies the inputs by $1\pm\mathrm{skew}$. |
| [mask](mask.csv) | 24 | Four gaps, two damping ratios and three grids. Contrast at the two ends of the speed bracket and outputs in both orders at the selected speed. When the bracket fails, `u` is the midpoint control. |
| [split](split.csv) | 126 | Compare a single dose with two half doses on one face. Six readers, three drifts and seven separations. Centre speed, light, internal budget and identity residual. |
| [merged](merged.csv) | 18 | Coincident inputs. Double the dose alone or double both dose and force scale. Compare speed, release time and light. |
| [cartesian](cartesian.csv) | 96 | Four readers, six spacings and four grids with the production energy gradient. |
| [audit](audit.csv) | 72 | The same 24 preparations on three grids in [independent polar coordinates](../../research/aether-bellows/examples/bellows_audit.rs). |

Here and on the press, `n` counts nominal steps per $\tau$. `alpha_pi` is $\omega\tau/\pi$. Slow, resonant and fast bonds use 0.5, 1 and 2. The damped bond uses 1 and $\zeta=0.2$. Free faces have no bond. A point has no internal mode.

## The three bodies and the road

[Mechanical sweep](../../research/aether-bellows/examples/bellows_measure/contacts.rs) · [Keel section](../../research/aether-bellows/controls/keel.rs) · [Interpretation](CONTACT.md)

Here `n` counts nominal steps per unit time. `span` stores the numerator of the initial distance in sixty-fourths. `third` begins at the exit of Keel's third return, `launch` at a fresh emission. `contacts` counts front contacts, `engagements` excursions beyond the recess and `deliveries` intervals of positive load power. `work` is their energy. `loss` is the energy in the passive differential exit. `remaining` already includes the ray.

| Table | Rows | What varies and what is recorded |
|---|---:|---|
| [trio](trio.csv) | 108 | Six rear stiffnesses, nine signed gaps and two grids. Positive `lead` delays the rear contact. `s,h,d` give the three outgoing velocities. |
| [serial](serial.csv) | 4 | Artificially isolate the back or the front pair first, with and without the recessed load. |
| [onset](onset.csv) | 30 | Ten stiffnesses at three resolutions. Compare the first maximum of the analytic unloaded motion with the loaded motion. |
| [sections](sections.csv) | 2 | Reconstruct the two singular preparations. `first_possible` is a lower bound on the time from touch to renewed optical input. |
| [seated](seated.csv) | 240 | Two landings, four seat stiffnesses, five recesses, two drag values and three grids. Stop half a unit after contact. |
| [circuit](circuit.csv) | 80 | Both starting sections and spans. Open or closed far end, five optical force scales and two grids. Cut at 4.5 or 10. |
| [intervals](intervals.csv) | 84 | Each positive interval in `circuit` with its begin, end and energy. Trials that produce no work have no entry here. |
| [flight](flight.csv) | 40 | Returns to the hammer in the finer closed circuits. `before` and `after` are total output at optical entry and departure. An unfinished reflection has no departure. |
| [stroke](stroke.csv) | 2,000 | Samples of four closed trajectories at $F=1$ from the third return and $F=2$ from launch. |
| [engage](engage.csv) | 24 | Open far end at span 112, from the third return. Six depths in units of $1/8192$ on four grids. Engagements and power intervals are timed separately. |
| [horizon](horizon.csv) | 40 | Repeat 20 closed preparations through 24 and 48. `die` is the free die speed, `speed` the auxiliary speed $\xi$, `required` the energy for catching up and `gap` the distance from the pair centre. `excluded` tests both inequalities for escape. |

## The press and the client

[Physical load](../../research/aether-bellows/examples/bellows_measure/load.rs) · [Process trial](../../research/aether-bellows/examples/bellows_measure/process.rs) · [Interpretation](PRESS.md)

| Table | Rows | What varies and what is recorded |
|---|---:|---|
| [single](single.csv) | 12 | One ray of energy $E$ or $2E$, three damping ratios and two recesses. Peak, internal energy and barrier through $8\tau$. |
| [press](press.csv) | 390 | Opposed inputs at 65 gaps for each of six presses. Work by last release and by $8\tau$. |
| [breath](breath.csv) | 3,078 | Six undamped trajectories. Signed penetrations, optical speeds, forces, relative motion and output. |
| [after](after.csv) | 8 | Two depths on four grids. Both optical tap dates, the last free section, predicted unloaded reach and first output through $4\tau$. |
| [path](path.csv) | 288 | Three spacing and damping preparations at two depths, three resolutions and 16 extra path lengths. Compare a forced copy with the undriven control and bound their remaining outputs. |
| [standby](standby.csv) | 10 | Run the press, listener and Ebb standby as separate processes. Keep the energies, decision, cost and a quiet continuation of each preparation. |

`path` is the extra length per arm in units of $c\tau$. The press pauses at $4\tau$. `before` in the path sweep and `first` in the process trials give work up to that cut. `quiet` and `extra` are further energies delivered through $12\tau$, with no new input and with the selected continuation respectively. The latter includes the full response to any copy within the window. The two columns are alternatives. Do not add them. A zero future bound assumes no new input.

Where present, `de` and `dp` monitor imbalance in energy and momentum. The Cartesian integrator tracks maximum absolute residuals over accepted states. In the serial control and polar audit these columns report final residuals. Copy and standby rows report the continuation separately from the first exposure. The [checker](../../tools/check_bellows.rs) tests both archives.
