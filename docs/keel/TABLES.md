# Keel · Record of measurements

[Reproduction](README.md#reproduction) · [Checks](CHECKS.md) · [Generation code](../../research/aether-keel/examples/keel_measure/main.rs)

Twenty-four tables contain 9,709 data rows. All units are dimensionless. `n` is samples per unit for the wave ports and steps per unit in the independent audit. `NA` denotes an absent event, a quantity outside the indicated branch or a result the law could not supply. It never awards a zero. Work counts use positive-energy die contacts. Seat landings count separately. A time measured from emission has no encoded wall-clock latency.

## Lost records and returning motion

[Generator](../../research/aether-keel/examples/keel_measure/memory.rs) · [Derivation](MEMORY.md)

| Table | Rows | Reading |
|---|---:|---|
| [control](control.csv) | 12 | Original closed and dumped Toll, carried and free dies. Respect each cut. Unequal counts compare A with B on all four channels. |
| [weld](weld.csv) | 14 | [Join the same masses](../../research/aether-keel/examples/keel_measure/controls.rs). Match the initial energy by adjusting relative speed. `unequal` on the Away row compares with Toward. |
| [dark](dark.csv) | 28 | Four initial histories at seven resolutions. `initial_v` is center drift, `initial_u` is die speed. `energy` is mechanical energy left at 1/64. |
| [strips](strips.csv) | 508 | Complete sampled streams. Slot zero starts the common exposure. |
| [masses](masses.csv) | 40 | Vary seat and die masses at fixed reduced mass. `gain` is returned over incident energy in an immediate weak inquiry. |
| [probe](probe.csv) | 336 | Seven waits and twelve energies on each preparation. Flight ends at absorption by the moving lamp. `work` counts die contacts during that inquiry. |
| [precision](precision.csv) | 84 | Weak shot at wait 0.5. Bin width $2^{-b}$, nearest nonnegative integer, ties up. `T` includes equality. |
| [release](release.csv) | 96 | Four units after dark, two end positions and twelve rates. No ray is launched. `length_setting` is minus the initial end coordinate. |
| [wave](wave.csv) | 4,064 | Both ports on time $[2.5,3)$ after exposure at rates 8 through 512. Slot indices remain relative to the exposure end. |

## Work on a moving path

[Generator](../../research/aether-keel/examples/keel_measure/flight.rs) · [Derivation](FLIGHT.md) · [Controls](../../research/aether-keel/examples/keel_measure/controls.rs) · [Repeated flight](CIRCUIT.md)

| Table | Rows | Reading |
|---|---:|---|
| [length](length.csv) | 1,152 | Energy 0.72, lengths `l`/64 and six treatments. The clock starts at emission. The tail lasts 1.5 after the reference intersection. |
| [power](power.csv) | 1,152 | The same grid at energy 0.88. |
| [path](path.csv) | 1,047 | Four free launches at 1/128 intervals through time 2 plus exact event times, including later seat landings. Contact velocities are taken after impact. Light leaves at the return. |
| [mirrors](mirrors.csv) | 132 | Four lengths, eleven end masses and three initial velocities. A later pilot starts one unit left of the coasting reflector. |
| [tail](tail.csv) | 130 | Earlier material, lengths `l`/32, two routes and five observation cuts. Only `clear=1` certifies separation after the cut. |
| [translation](translation.csv) | 54 | Two lengths and nine shifts. `position` moves the origin. `energy` and `price` add a common velocity holding emitted energy or lamp cost fixed. |
| [crossed](crossed.csv) | 6 | Four span and gap combinations at the start of lap two and two mirror positions tuned to match one reading. `source` supplies the section and `die` the gap, in original length indices. `incoming_v` is the hammer speed with sign just before reflection. |
| [orbit](orbit.csv) | 77 | Toll and the remote die each supply 32 laps. The near die reaches its contact limit on lap five. Both strong launches reach it on lap four. `time` is cumulative, `period` is local. Energy and momentum errors include all preceding laps. |
| [audit](audit.csv) | 42 | Independent [RK4 generator](../../research/aether-keel/examples/keel_audit.rs). Impact times start at preparation. `arrival` is measured from ray emission. |

For the length sweeps, `return_energy` has left the far end. `escaped` leaves the experiment. `emitted` is the differential output including within-strip variation. `price` includes emission recoil. `heat` includes seat landings and any absorbed return. `final_energy` excludes the escaped ray. `margin` and `critical` are diagnostics for a seated launch with the die faster than the kicked pair. `recession` is final die velocity less pair drift. `clamp_p` is the signed momentum transferred to an external clamp.

## A reader and a client

[Reader](../../research/aether-keel/examples/keel_measure/reader.rs) · [Pipes](../../research/aether-keel/examples/keel_measure/process.rs) · [Interpretation](BALANCE.md)

| Table | Rows | Reading |
|---|---:|---|
| [scale](scale.csv) | 176 | Sixteen ordered pairs, eleven left placements. The right placement is one. `x,v` describe the reader at final receipt. A subsequent pilot has its own cost. |
| [bias](bias.csv) | 144 | Same ordered pairs with nine source skews at equal placement and fixed total emitted energy. |
| [pilots](pilots.csv) | 144 | Same ordered pairs, two successive questions from the same free lamp, each at one arm energy divided by `divisor`. The second time is the duration of that second trip. |
| [relay](relay.csv) | 210 | [Four rays](RELAY.md) with two free mirrors. `span` is the initial half span and `shift` the mirror midpoint. `base_*` describes the write pair alone. `x,v` are sampled at the last absorption of the full run. `left,right` are the outgoing energies. |
| [price](price.csv) | 56 | Four histories, fourteen probe energies. `probe` and `after` in the status identify the failure stage. `stable` checks separation of the die and seated pair only. |
| [standby](standby.csv) | 5 | A live rig and two separate client processes. `prior`, `probe`, `copy` and `tail` are physical counts. `extra_cost` is the price of the copy only. |

For `relay` the `shift` series has 100 rows. The 64 `limit` placements differ from one by $2^{-k}$. The 14 `power` runs use $2^{-k}$ per read packet. The 14 `delay` runs change the mirror half span. In 18 `overlap` runs the reflections are between the writes, straddle the last write or follow both for `k` of 0, 1 or 2 respectively. In other series `k` defaults to zero. The 17 undefined coincidences preserve the separate write-only result.

The 336 inquiry attempts include 254 successful evaluations, 39 sustained contacts, 36 exhausted guide intervals and seven cases outside the subluminal pulse sector. Of 56 price trials, 20 reach the final cut. The 36 unresolved prices carry no total. Even when a follow-up fails, a completed first reading remains in the table.
