# Let preparation be work

[Initial design](CLOSED.md) · [Five-front design](FIVE.md) · [Watch the strokes](index.html#five)

The [first collector](LOAD.md#a-complete-old-turn-as-supplier) failed when its unused light was allowed to stay. Change the initial excitation. Keep every travelling exit. Let the medium spend excess motion on preparatory strokes.

## Four fronts

An inverse calculation gives `(0.01387116…, 1.34927153…, 1.34927153…, 1.83677442…)`. The [launch program](../../research/aether-landfall/src/optics.rs) generates full precision. Begin the active gas with those values. Do not inject any further light for four opportunities.

| Encounter | First strokes | Complete turns | Energy left |
| ---: | ---: | ---: | ---: |
| Start | 0 | 0 | 7.015 |
| 1 | 1 | 1 | 5.9525 |
| 2 | 3 | 0 | 2.7650 |
| 3 | 1 | 0 | 1.7025 |
| 4 | 1 | 0 | 0.6400 |

Four nearly equal 0.4 fronts remain. Six payments account for the difference. The [closed history](closed.csv) gives them four more opportunities before a unit flash. The aligned flash produces no additional stroke. The opposed one produces one positive stroke. Reversing all the signs reverses the active response.

This preparation trades an optical drain for a **client problem**. Six actual jobs have already reached the same output. A client that regards every positive stroke as an instruction has acted six times before the illumination it meant to answer. The instrument has no internal distinction between preparation and use. All timing and accounting here belong to the laboratory.

With four fronts every possible meeting contains all of them. They have only one company to keep. In the [precision trial](tolerance.csv), rounding the launch to the nearest 1/64 still passes the sufficient test. At 1/32 the smallest front vanishes and the first quartet cannot meet. At each perturbation scale we added every combination of minus the scale, zero and plus the scale to the four inputs. All 81 cases at 0.005 meet the sufficient test. At 0.02, 62 meet it and all 81 pass a finite pair of probes. At 0.05, 26 meet it and 60 pass the finite pair. A passing sample and an all-order bound say different things.

## Invite a fifth

Supply a fifth light of +0.4 from the outset. At four opportunities the [128 sampled trials](trials.csv) have no old turn. Yet 29 show the desired two later responses. The light can look ready without any rotation having completed. This also suggested a better question. Could five fronts produce the working preparation through four meetings **with different participants every time**?

Keep total energy 7.175. Compare three ways of distributing it. The first adds the 0.4. The other two use the same inverse masks and vary which value is held aside in each inverse step. These ranks belong only to the [design calculation](FIVE.md). Forward motion gets the five amplitudes alone. At each opportunity four participate, one stays in flight. There are `5⁴ = 625` ranked paths in the first four opportunities. None of these paths loses a front. The probability of omitting entry `i` is proportional to `1/xᵢ²`, since the product of all five energies is common to the five candidate weights.

| Preparation | Probability of a turn by four | Paths with a turn and sufficient bounds at four | Combined probability of those paths | Among them, changed quartet on all three transitions |
| --- | ---: | ---: | ---: | ---: |
| Add 0.4 | 0.120079% | 2 | 0.00007247% | 0 |
| Inverse ranks 4, 0, 0, 0 | 99.731156% | 1 | 1.221488% | 0 |
| Inverse ranks 4, 0, 1, 3 | 11.934622% | 1 | 0.096092% | 1 |

[All 1,875 paths](five.csv). The bounds are the four inequalities in [the load study](LOAD.md#how-far-can-the-light-move-from-this-example). A path may miss them and still act once. This calculation sums all paths that meet the criterion. The criterion does not measure the total probability of every useful behaviour.

## A quartet that never repeats on the way in

Seed **873** is the first searched witness of the last row with the supplied generator. The excluded velocity at each meeting is 0.811157, 0.314622, 0.047166 and 0.400000 in order. The one unselected front stays unchanged in flight. A different omitted value therefore proves that the previous unselected front has now participated. Equal omitted values could be inconclusive. The table records that ambiguity separately.

The same six payments take the field from 7.175 to 0.8. Five amplitudes close to 0.4 remain. There is no surviving receiver, map of donors or discarded optical exit. In the [actual run](company.csv), a negative unit pays on the next opportunity. Only 0.7375 energy remains. A positive unit leaves 1.8, and the conserved sum forbids an act. The response to the flash is a partial rotation in this construction. This apparatus can do work after the old observer is gone without producing another complete observer.

```sh
bin=target/release/landfall
for flash in 1 -1
do
    ("$bin" five && printf '\n\n\n%s\n\n\n\n\n\n\n\n' "$flash") | "$bin" live 873
done
```

Each line of input to `live` adds any supplied amplitudes and offers one meeting, even on an empty line. The launch line and three empty lines give the four preparation opportunities. Eight more start with the flash. The two runs produce six and seven positive signs. No instructions change at the flash. There is no output for a lost opportunity.

The selected witnesses were obtained by working backwards from a desired operation and testing the forward gas. They are existence results for a medium with deliberately chosen preparations. The sample and the complete short-path calculation both expose how much the choice matters. There is no evidence that a generic gas is likely to assemble this instrument on its own.
