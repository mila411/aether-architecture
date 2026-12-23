# Returning all the light

[Initial tests and follow-up](TIDE.md) · [Watch an entire field](index.html#tide) · [Watch the extra work](index.html#dark) · [Forward and backward experiments](../../research/aether-landfall/examples/tide.rs)

The [first return](GAS.md) left sixteen bystanders. No member of the restored quartet could see them. They could affect the next meeting.

Here the test covers **every moving front**, including bystanders. All exits stay in the active gas. Three moving fronts can persist indefinitely. Four are needed to meet. Call the field restored when the signed multiset at the end is equal to the one at the beginning. This is a laboratory comparison. The next encounter gets neither set. The source, the schedule, the random generator and the work already extracted lie outside the comparison.

Any positive payment rules out exact restoration in an unpowered field. Try to give back exactly what a turn costs. Observe where the energy goes.

## Three units after one pulse

Leave `(1, 1, 1)` in flight. Add `(−1.5, 1/4, 1/4, 1/2, 3/4)` all at once. This is 3.1875 new units of energy, the price of three first strokes. No more light comes in.

[Route 0](tide.csv) begins with the original quartet in the earlier experiment. All three old units are consumed. The first departure of 2 is gone after the third encounter. At that moment **none of the eight moving fronts has unit amplitude**. The strongest remaining amplitude is 15/16. At the fourth meeting all three strokes have already been paid. It takes five more encounters to gather the remaining energy into the original form.

| After | Moving fronts | Largest absolute amplitude | Paid so far | Energy in flight |
| ---: | ---: | ---: | ---: | ---: |
| Before the pulse | 3 | 1 | 0 | 3 |
| 1 | 8 | 2 | 1.0625 | 5.125 |
| 3 | 8 | 0.9375 | 2.125 | 4.0625 |
| 4 | 8 | 0.9375 | 3.1875 | 3 |
| 7 | 7 | 1 | 3.1875 | 3 |
| 8 | 6 | 1 | 3.1875 | 3 |
| 9 | 3 | 1 | 3.1875 | 3 |

No instruction to stop has been issued. Three units are left. There is no fourth. A second identical pulse could now start with precisely the same optical possibilities. It would still have to find a route. An observer assembling in that next pulse would have the same information if three independently supplied units had just arrived.

### How the routes were found

Both the waiting field and the illumination were chosen. Search on amplitudes `k/16` with `|k| ≤ 32`, at most eight active fronts and at most three payments. This restriction is only for finding witnesses. Enumerate backwards from three units. Select one to four nonzero exits. Pad that meeting with zero exits. A nonzero exit of signed magnitude `r` in mesh units is compatible with a paid earlier velocity of the same sign only when `r² + 272` is a perfect square. A free velocity must have `r² < 272`. Exact zero after payment is impossible on this mesh. Reflect each candidate velocity quartet back into incident light. Reject zero inputs, nonintegral entries and any departure from the search bounds.

Breadth-first search keeps every shortest continuation from each distinct field. The energy fixes the number of previous payments in reverse. Equal incident quartets recovered in several ways from the same state describe only one transition. No first encounter is specified. Reaching the entire eight-front launch first takes nine steps. There are **16 shortest paths** in this box. Every one starts with the original quartet and makes exactly one full turn. On every path the maximum amplitude at some intermediate cut falls to 15/16 or 13/16. The paths disagree about *when* the two later strokes happen. Four paths pay them in the very same encounter.

Run all the contacts forwards in the unmodified material. For each choice, sum the products of energies of all indexed subsets giving those inputs. Divide by the corresponding sum for every possible quartet. Multiply down each path and sum the sixteen disjoint histories. The ideal mass is **6.81985254 × 10⁻²³**. It is a lower bound for the unrestricted real-valued gas with this pulse. The search box is finite. The paths are legitimate exact dyadic calculations. This mass is even less than the probability of one particular uniformly drawn 64-bit seed. We have no evidence that a seed for any of these paths exists in this generator.

The [unfiltered trial](renewals.csv) used the actual sampler, seeds 0–65,535. By nine opportunities **12,561** runs had made at least one turn. **Zero** had restored the entire field. We retain both results.

## A return the operating program can make

Begin with `(−2, 1/2, 1)`. Add one front at each of four opportunities. The first two additions are `+1` and `+1/4`. The next two reverse those signs. This timing is supplied. The material has no count.

* The first quartet must meet. One full turn emits `(2, −1/4, −3/4, −3/4)`.
* If the next draw omits the 2, the other four produce two zeroes, −1/2 and −1. With the 2 still flying we have the mirror of the original field.
* The opposite pair of flashes can do the same thing with all signs reversed. It returns **all** the light to its original form. A strong exit has endured for one encounter at a time.

With five moving fronts the chance of leaving the 2 out is its inverse squared speed divided by the sum of all five inverse squared speeds. This gives 9/1,289. The ideal probability of this four-step history is **81/1,661,521**. A separate [forward enumeration](../../research/aether-landfall/tests/return.rs) groups identical choices at every meeting. Of 1,098 quartet histories exactly this one restores the field. The two turns alone are more common, with probability 9/1,289. The other continuations can pay extra work.

### When verification changes the answer

| First positive quarter | Extra cost per turn | Same first payments and turns | Entire field restored | Further strokes in each matching run |
| --- | ---: | ---: | ---: | ---: |
| 1/4 | 0 | 3 | 3 | 0 |
| 15/64 | 0 | 5 | 0 | 4 |
| Absent | 0 | 0 | 0 | No matching run |
| 1/4 | 1/64 | 3 | 0 | 4 |

Each row uses the same 65,536 seeds. A match requires one positive payment at one, one negative payment at three, a full turn at each and no other payment through four. [Continue every matching run](dark.csv) for 16 opportunities with no incident supply. The whole and charged rows have exactly the same three matching seeds, 2130, 10377 and 57311. The smaller quarter produces five different matches. In the charged row the two extra reports cost 1/32. The illumination can no longer replenish all the work.

## Two small departures

Let `F` be the completion cost at **both** turns. Follow the chosen trajectory, leaving the strongest output out at meetings two and four. Put `b = √(4 − F)` and `d = (2 − b)/2`. After two meetings we have `(−1, −1/2, b)`. After the next negative unit joins, the three smaller exits are `3/4 − d` twice and `1/4 − d`. Combine them with a negative quarter. The next four releases are

```text
1 − 3ε,  1/2 − ε,  −ε,  −ε
ε = d/2 = F / (4(2 + √(4 − F)))
```

This holds near zero where the same modes pay. At zero the last two exits disappear. At 1/64 their magnitudes are about 0.000977518 each. A fifth meeting is now possible. In the limit from above the dominant choices use the three large fronts and one small front. The input tends to `(−2, 0, 1/2, 1)`. It pays twice. In the limiting field itself the zero has been removed.

The total weight of the possible fifth meetings behaves as `2ε² ~ F²/128`. At 1/64 it is roughly 1.88 × 10⁻⁶. **Conditional on a meeting**, the probability of two acts is 0.99999988. No elapsed time follows from those numbers. Any interpretation as a physical rate would require an additional law.

[Seed 2130 at 54 prices](vanishing.csv) gives four extra strokes for all 48 positive charges tested from 2⁻⁴ down to 2⁻⁵¹. From 2⁻⁵² through 2⁻⁵⁶ binary64 rounds the initial subtraction `4 − F` back to four. The archived gas returns to three fronts. The formula for ε is still positive. A numerical return has appeared.

### Listen after the fourth flash

From the repository root, after the [release build](README.md), use the same extra load for both readings.

```sh
for port in first turn
do
    printf '%s\n' '-2 0.5 1 1' '0.25' '-1' '-0.25' '' '' '' '' '' '' '' '' '' '' '' '' '' '' '' '' |
        target/release/landfall live 2130 "$port" 0.015625
done
```

The first load produces six signs, `+ − + − − +`. The completion load hears `+ −`. Remove the two arguments after the seed. Only two first strokes remain. The second listener obtained a truthful account of both turns. The act of obtaining it left four pieces of work out of that account.
