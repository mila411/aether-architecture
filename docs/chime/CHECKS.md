# Visibility, selection and independent checks

[Notebook](README.md) · [Protocol before the runs](PROTOCOL.md) · [All tables](TABLES.md)

The question and controls preceded the experiments. The settings with large effects were found by exploration. The search scores measure clearance from price thresholds. The observed fraction of a grid is not a probability about arbitrary media.

## Selection log

* [Transmission](projection.csv). With the spring load fixed at (1/8,1/4,2), varying 420 report terminations on the original bearing produced 331 definite strokes. Among 1,000 combinations of bearing parameters and report resistance at fixed report mass and stiffness, 243 gave a definite stroke. For each success also run the clutch. Rank the minimum of |sin θ| and |cos θ| over the two trajectories, sampled at strip ends. The largest minimum was about 0.09684 at 128 strips per unit. This criterion avoids a singular inverse. It does not optimize throughput or measure uniqueness.
* [Reversal](reversal.csv). Try 1,728 settings at 128 strips. Require a first payment before the return and before the second exposure. Require the bounded counts to be 2,1,1,2 for ++ connected, ++ diverted, +− connected, +− diverted. Twenty-nine settings pass. Rank the smallest margin over the four runs. For target j and price P, that margin is `min(W−jP, (j+1)P−W−live)`.
* [Two catches](selection.csv). For each of 600 material and gap groups try 14 flights from 6/16 through 19/16. Before admitting a pair of outcomes apply the first-payment condition. Keep the best flight for each direction of separation. Rank the lesser clearance of the two. Sixty-five groups supply both. At the winner one flight favours same signs and four favour different signs.
* [Unforced light](dark-grid.csv). Repeat the first grid with the incident line screened as well. Require the dark interval to begin before the next drive and the earliest unscreened return, with emitted energy at least 10⁻⁵. The strongest positive result at unchanged amplitude had k = 2, d = 1 and gap 2. For this setting and the original reversal, [sweep only the second gain](dark-gain.csv) from 32/64 to 96/64, at 512 strips per unit. Keep the strongest joint margin and repeat across meshes. This instrumentation knows the payment boundary. Chime runs without it.

## Where one numerical method fails

[The audit](../../research/aether-chime/examples/audit.rs) uses the same matched lamp increments or the same prepared pulse timings. It integrates the continuous force equations using classical fourth-order Runge–Kutta and indexes stored histories directly. It uses no Chime step, contact, delay queue, shutter or inverse to advance the field. At each strip it sends the endpoint displacement increment divided by strip width, less the incident velocity. The cost of representing a varying velocity by its mean is visible in `defect`, the accumulated absolute discrepancies of local energy balances. It includes integration and arithmetic error. No residual energy is put back.

With two mechanical substeps per strip at n = 256 the [light bearing destabilizes](stress.csv). In the quiet shaft run the sum of absolute defects first exceeds 0.05 on zero-based strip 3,594. The dimensionless local decay rate `(drag + ΣX²) Δt / I` is then 2.819. The explicit step is unreliable at that setting. We stop that negative control. The main audit uses at least two substeps with mechanical width at most 1/4096. The optical strip is unchanged.

Across [155 independent comparisons](audit.csv), absent crossings stayed absent and recorded first and second crossings agreed in presence. At n = 2,048 the maximum absolute difference in reported final work across the 31 corresponding runs was below 4 × 10⁻⁷. The largest difference in event labels was below 1.5 × 10⁻⁵. Both calculations share the delay grid, illumination preparation, shutter convention and finite observation cuts. Agreement at one spacing cannot establish a continuum limit.

| Strips per unit | Tuned left stroke | Unscreened ++ with return, second stroke |
|---:|---:|---:|
| 128 | 11.963715 | 5.014073 |
| 256 | 11.995102 | 5.014062 |
| 512 | 12.053705 | 5.014057 |
| 1,024 | 12.109382 | 5.014056 |
| 2,048 | 12.134770 | 5.014056 |
| 4,096 | 12.141361 | 5.014056 |

The date of the tuned stroke moves appreciably. We report fixed-grid events at enough digits to locate the strip. Those digits do not specify physical accuracy.

## Can either observer read another solver’s light?

After the independent run, [replay](replay.csv) its six right channels into the original observer. At n = 2,048 the bill crosses on strip 27,925 in both integrations. The instantaneous defect in the two report meters peaks at about 4.51 × 10⁻⁶ on the independent shaft trace. The original `need` rule rejects its receipt at all five spacings. Keep this failure.

The second `budget` test is exploratory. At each step accumulate `G = (S/C) Σ h |a₀ − (a₀²+a₁²)|`. Account for disagreement as a cost in shaft units. Require G below 10⁻⁵, the lower of the two shaft estimates less G at least S, and the estimated no-discharge shaft in `[G, S−10⁻⁵−G)`. Require positive aligned extraction and actual release. The test acts on a prefix. At n = 1,024 the decision can precede the eventual exhaustion of this budget. It is a consistency check and gives no bound on a bias common to both meters.

At 1,024, 2,048 and 4,096 the second test accepts the independent shaft, clutch **and idle** runs. At 256 and 512 it abstains. In the independent shaft trial at 2,048 the estimated withheld work is 0.37441217. The primary calculation gives 0.37440584. Both are below price. Only the assumed wiring connects either estimate to the actual job.

## Other ways of losing the reading

The [perturbation trials](perturb.csv) keep the forward trajectory fixed. At n = 2,048 on the tuned shaft run the strict rule survives rounding all six fields to eight decimal places and abstains at seven. The integrated check survives seven and abstains at six. At three digits a false change appears. Shifting the assumed right round trip by **one strip** also produces a change alarm without a clutch. Some poor calibrations even infer negative extraction. We record that diagnostic without interpreting it as physical generation. The change alarm measures disagreement with a model, and the bill checks measure a different observable.

[Optical derivation](OBSERVER.md) · [Standalone checker](../../tools/check_chime.rs) · [Audit rows](audit.csv)
