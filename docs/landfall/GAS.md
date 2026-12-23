# A return without an appointment

[Field](FIELD.md) · [What counts as a return](RETURN.md) · [Sampler design](MIXING.md) · [Selected trajectory](index.html#return)

## How expensive was the aiming?

First loosen the [folded construction](RETURN.md) by one step. Place six negative signs among 16 halves. Each of the `C(16,6) = 8,008` placements has the same weight. Give every group of four its own reflection. None can pay. From the 16 outgoing fronts take any three distinct entries, including zeros, in `C(16,3) = 560` ways. Ask with −3/2. This is still an appointed question. The [five classes of exits](focus.csv) allow an exact census of 4,484,480 weighted outcomes with only 32 kinds of triple.

| Observation under the positive preparation | Weight in that census |
| --- | ---: |
| The old neighbourhood recurs | 1,024 |
| A complete turn occurs | 1,024 |
| Some outlet delivers a positive stroke | 1,452,736 |
| More than one stroke is delivered | 641,472 |
| A positive stroke remains if the question is replaced by zero | 47,104 |

The first two events coincide in this particular question and preparation. The chance of the old pattern under this law is 8/35,035. Reverse the old preparation only and **3,072** weighted outcomes now complete a turn. None is on the queried mode. [Full census](census.csv)

An ideal external experimenter might try a better question. For each of 97 amplitudes from −3 to 3 in steps of 1/16, ask which triples could produce at least one of the same paid signs as the target. When the target pays, **at least five** of the 32 triple types can do so. An observer receiving a single stroke has no vote on the others. Silence provides no paid sign at all. This finite scan leaves other questions and protocols open. [Question scan](questions.csv)

## Let the flash find its own encounter

Mix the 16 moving halves and 12 moving eighths together. Admit the question as another moving front. Four current fronts can meet at a time. Unselected light stays in flight. No group is nominated as receiver. An unplanned group can also turn or pay.

In the [uniform trials](gas.csv), seeds 0–255 with no prior stirring and all 29 entries gave 242 runs with at least one positive stroke and 151 with more than one positive stroke in the next 256 meetings. Replacing the question by a vacant entry still gave 210 runs with a positive stroke. A service listening for a positive receipt would be busy. There was no full turn in any of the 4,608 runs in that table. No observed quartet even came within 1/16 of the signed pattern in maximum absolute error. The [active trials](drift.csv) also found no turns in their sampled windows.

That omission led to the [short-path test](EARLY.md).

## The first chance is the fourth encounter

Let the question be present from the start. For the first three meetings take three positive halves and one negative half. Each such meeting makes a positive unit and three zeros. There are 720 choices the first time, 175 the second and 16 the third. Take the three resulting units together with the question. There is one such choice. The new quartet is exactly `(−1.5, 1, 1, 1)`. Every ingredient was available. **2,016,000** histories of unordered draws realize this construction.

Can anything else turn so soon? [Enumerate](../../research/aether-landfall/examples/early.rs) all choices recursively, grouping identical velocities with their binomial multiplicities. For the final meeting the speed of any outlet is bounded by half the sum of the four largest absolute inputs. Skip if this bound is below 2.1. That is safely below the full-turn speed. Count all skipped draws in the denominator. For 17 fronts we also evaluated every final quartet without the bound and every choice of final ranks without grouping equal entries. All three counts coincide.

| Starting fronts | Uniform choices at each meeting | Weight through four meetings | Turns at four | Largest non-turning speed or bound |
| ---: | ---: | ---: | ---: | ---: |
| 17 | 2,380 | 32,085,427,360,000 | 2,016,000 | 2.125 |
| 29 | 23,751 | 318,220,093,228,220,001 | 2,016,000 | 2.15625 |

There are no earlier turns. Every turn at four is positive, has exactly the original inputs, and has no previous payment since dispersion. Thus the explicit construction exhausts the turning paths. These are integer counts for the stated binary64 dynamics. The least checked distance to the first speed threshold exceeds 0.0004. The larger enumeration uses the final-step bound. The [counts and numerical margins](early.csv) distinguish checked contacts from skipped ones.

The other two laws only remove paths with vacant participants or reweight existing paths. Until a positive quartet is chosen, renumbering after removal of a zero leaves all moving values unchanged. So the same list of successful choices suffices. Multiply their conditional weights along the four steps. For the energy-weighted process each weight is the multiplicity times the product of the four energies divided by the sum of such products over all eligible quartets.

| Start | Uniform, keep zeros | Uniform, drop zeros | Drop zeros and weight by energy product |
| ---: | ---: | ---: | ---: |
| 17 | 6.283226 × 10⁻⁸ | 3.663258 × 10⁻⁵ | 1.778375 × 10⁻⁶ |
| 29 | 6.335238 × 10⁻¹² | 1.323382 × 10⁻¹⁰ | 7.805474 × 10⁻⁷ |

[Four factors for each law](chances.csv). The probability refers to the first possible return at four, **conditional on the preparation**. The active law favours the strong flash early. That can hurt the 17-front path, whose first three encounters must all leave the flash alone. A claim about eventual return would need a much longer argument.

## The motion that never turned

The earlier observer starts with energy 5.25 and pays 1.0625. Prepare a second world from four independent unit fronts, one negative, and three independent negative quarters. Each scatters against three empty arms. It has spent 4.1875 in initial light and paid nothing. The resulting 28 moving amplitudes are exactly equal as multisets. In the first case the unobserved work has already left.

For an old observer paying a second price `F` at completion, use independent unit magnitudes `√(4−F)/2` instead. This compensating preparation is deliberate. It proves existence of two different histories with identical accessible state. It is no estimate of how likely strangers are to prepare that state.

From equal multisets and identical subsequent illumination, both meeting laws give equal distributions of the next encounter. Couple the opportunity draws and the two selected quartets agree. The next payments, outgoing light and whole remaining multiset therefore agree. Iterate. Even an active reader that chooses new questions from its own earlier observations starts with the same information in the two worlds. Giving it the same internal random draws extends the argument. A separate ledger of previous work or an external mark on the original body would change the question.

The [fixed-capacity](gas.csv) and [active](drift.csv) full trials each checked 233,472 paired meetings, including the pre-flash meetings. The equalities are also checked in the [selected replay](trace.csv). A positive contribution of the old departure in the first preparation and the existence of an indistinguishable past without that departure can both be true.
