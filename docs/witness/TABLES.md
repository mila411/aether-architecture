# Witness measurement index

[Experiment](README.md) · [Reproduction](CHECKS.md) · [Independent checks](../../tools/check_witness.rs)

The 19 tables contain 33,622 data rows. Decimal fields are dimensionless. The hex fields preserve binary64 values. A section $k$ ends at time $k/n$. The elapsed time within an impact section is in time units, giving time $(k-1)/n+\text{offset}$. Zero in an event column means the event was absent through the cut. Empty margins mean there was no throw. The full run ends at $48n$.

## Optical boundary

[The Rust road generator](../../research/aether-witness/examples/witness_roads.rs) runs one paid observer per history. The names are `live`, `once`, `late` and `bare` in that order. A setting contains four histories. Only the bench knows their names. Other instruments can replay the same absorbed energy because the rotor load has no path back to the tap.

| File | Rows | Contents |
|---|---:|---|
| [roads](roads.csv) | 284 | 71 settings. Exact preparation, two-drive controls, first compression, change of spring, first energy difference from bare, ideal report, paid stop, exit, lamp and accounting checks. |
| [planes](planes.csv) | 15,349 | For each illuminated section, the compensated sum of absorbed energy in each history as sixteen hex digits. A missing section has four zero inputs. |
| [reserve/roads](reserve/roads.csv) | 48 | Twelve settings reserved for the carriage. The direct run still uses the original pointer. |
| [reserve/planes](reserve/planes.csv) | 5,067 | The same optical boundary for the reserve. |

`base` varies mesh only. `narrow` has a 0.012 opening instead of 0.23. The suffixes 0 through 5 on `dose` and `tap` select factors 0.99, 0.999, 0.9999, 1.0001, 1.001 and 1.01 respectively. `fine` extends the mesh. `left1`, `left10`, `right1` and `right10` use signed imbalance −0.001, −0.01, +0.001 and +0.01. The modified generator uses the mirrored energy profile in Harp.

`valid` records two distinct drives straddling the cut at 6, positive deposits, early engagement during the second, the isolated displacement bounds below clearance, and the timing and presence of the control interventions. `qualified` also requires exhaustion of light. `difference` is a difference in the energy the lamp can actually take. It is zero on the bare reference. The bench never sends these flags to a detector.

## Pointer and carriage

[The meter program](../../research/aether-witness/examples/witness_measure.rs) restores all dark intervals and tests the local alternatives. Unless a column explicitly describes the whole apparatus, a throw or strike energy is per pointer. Stored energy, total heat and signed payments combine all copies.

| File | Rows | Contents |
|---|---:|---|
| [throws](throws.csv) | 2,272 | Eight instruments on each road. `unpaid` restores both speeds after each mechanical step. Its balance column records the largest budget deficit. `retimed` moves before absorbing. `light` and `heavy` change mass. |
| [votes](votes.csv) | 71 | Success per four histories, with the gap and signed margins for a solo pointer. Positive lower and upper margins mean the fixed roof fits. |
| [paths](paths.csv) | 1,504 | Single and double loads, both time-limited histories, 1435 through 1810. The combined heat is for both copies on the double load. |
| [sharing](sharing.csv) | 129 | Per-unit-material energy above the original roof cost at 64. Negative selects the lip. |
| [bounds](bounds.csv) | 128 | Local sign brackets on 32 nominal meshes in four histories. |
| [carriage](carriage.csv) | 996 | All 332 roads, each with parked roof, moving roof and reversed order. The moving slide pays even with a parked roof. |
| [standards](standards.csv) | 83 | Four-history score including all reserved settings. |
| [slide](slide.csv) | 308 | Moving stop on the lifted road at 64. Every eighth section through 1840 plus the neighborhood of release. |

## Contact and loss

The lifetime records under continuous pressure describe only `once` and `late`. Both contacts are present from birth. `first` absorbs before rubbing. `last` absorbs after rubbing. Substeps divide only the mechanical update.

| File | Rows | Contents |
|---|---:|---|
| [hands](hands.csv) | 830 | Five friction limits, both histories, plus order and subdivision controls. Starts count charged transitions onto the second shaft. Drain and seat sections are the last ones for each shaft and hand. |
| [loss](loss.csv) | 415 | First and peak hand difference, number of differing sections, joint rest, recurrence and final rest. Peak is the maximum absolute difference of a hand coordinate or speed. Slack is the smallest excess impulse capacity at a spin stop, or zero when none occurred. |
| [trace](trace.csv) | 2,884 | Both histories at 64, pressure 0.01 or 1, sections 1440 through 2160. |

The remaining experiments engage friction during the free throw. `start` and `end` refer to the point within a mechanical interval at which the clutch tests flight. Neither is an externally scheduled engagement. Motion on the return guide starts at the actual impact.

| File | Rows | Contents |
|---|---:|---|
| [words](words.csv) | 1,456 | First release, strike and heat, first slide of a rubbing hand, first drain and seat for each, all collisions and final balances. A period separates impacts, L is the lip and R the roof. |
| [flight](flight.csv) | 364 | Compare `once` and `late` for complete local rest and renewed differences. The last three counts before errors aggregate all four histories. |
| [guide](guide.csv) | 1,162 | All local state coordinates in the two histories at 64 under pressure 1. Every section from 1440 through 2020 also carries the separately observed heat and recoil. |
| [cross](cross.csv) | 272 | Two bodies crossed with two remaining optical suffixes after rest in each of 68 wide settings. The energy sums are for the incoming suffix only. |

In both loss experiments, the gap begins after the first differing burst. The next different absorption must be preceded by an uninterrupted dark gap. All comparisons use exact stored states for rest. The columns for heat, error, contact count and history are external evidence.
