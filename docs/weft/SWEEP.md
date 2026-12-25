# Spending a travelling crest

[Guide](README.md) · [Choose the receptive sites](index.html#pool) · [Rust](../../research/aether-weft/src/harvest.rs) · [Measurement](../../research/aether-weft/examples/serving.rs)

## Where a direction came from

Write a word of `a` and `b`. At every site the initial signed light and longitudinal current are zero and the energy is three. A difference in the third moment remains. Use simultaneous [free flights](MOTION.md). Store complete states outside the experiment until one repeats. An exhausted search budget is an error. Let X be the first state on the eventual cycle.

Look for a later state in the same cycle equal to a nonzero rotation of X. Count it as drift only if the opposite rotation gives a different result. This eliminates uniform, half-turn and other ambiguous shifts. Test entire populations. A single moving maximum would be insufficient. Translation symmetry continues a match through all later flights.

A reflected word that equals a rotation of itself retains a reflection axis under the update. If a later state is a translate of an earlier one with that axis, reflection also makes it the opposite translate. The drift test must reject it. **Loss of reflection symmetry in the preparation is necessary.** Whether it suffices depends on the medium and circumference.

| Sites | Dark words | No reflection up to rotation | Drift toward increasing index | Drift toward decreasing index |
| ---: | ---: | ---: | ---: | ---: |
| 3–5 | 56 | 0 | 0 | 0 |
| 6 | 64 | 12 | 0 | 0 |
| 7 | 128 | 28 | 14 | 14 |
| 8 | 256 | 96 | 0 | 0 |
| 9 | 512 | 252 | 54 | 54 |
| 10 | 1,024 | 600 | 40 | 40 |
| 11 | 2,048 | 1,364 | 242 | 242 |

[Full census](scales.csv). With the exchange disabled, the same equal departures give no drift at any of these sizes. We enumerated both orientations equally. Giving a word by hand can select its direction. A symmetric preparation in this deterministic system cannot spontaneously choose a side.

## A system with one expenditure

In the [seven-site census](sevens.csv) all 28 drifting words enter a cycle after two flights. Their populations translate one place in three flights and repeat in 21. In each case a crest at +4 visits all seven sites. Record `t.i` means flight t, site i. The table lists passive visits through flight 21 and, separately, every transfer before the paid orbit repeats.

In `aaabbab` the passive order is

```text
flight     1   4   7  10  13  16  19  22
site       5   6   0   1   2   3   4   5
```

Let an open site bind one +1 component whenever the arriving level is exactly +4 and such a component is present. One half unit of energy is immobilized in the product. There is no rule disabling a used site, informing another site of a transfer, or even checking how many products exist. The threshold and the sign are properties of this instrument, selected after exploratory work. A positive transverse sign has no privileged direction around the ring.

* **Every nonempty static placement.** For each of 28 starts, try all 127 nonempty masks, with the leftmost bit at site zero. In [3,556 cases](masks.csv) the first open site in the passive order takes one unit. No +4 ever follows. The entire population becomes fixed 18 or 22 flights after the transfer, 1,778 cases each. A first site absent at preparation lets the next one act. With every site absent the crest continues to circulate.
* **Late intervention.** Inspect every +4 on the transient and one whole cycle, eight opportunities per word including flight 22. In [224 separate trials](waited.csv), remove one +1 at that instant, leave it in the product and freely evolve the mobile part. No site regains +4 through the next transient and cycle. Installation time is supplied only in this control.
* **Outside the selected set.** Open every mouth in each of the 128 words. The counts for zero, one, two and three transfers are 16, 70, 28 and 14. In [the recorded trials](panels.csv) `aaaaaaa` never pays and `abababa` pays twice. The initial word, exact cost and common flights matter.

The half unit is a change to the future motion. It is enough here to remove every later opportunity. The system buys no guarantee of delivery, recovery, or a second chance after a real transfer.

## A receipt with a missing hypothesis

If a simultaneous mobile field M comes from a dark start with only those positive withdrawals, conservation of signed motion and of its first moment implies

```text
number of transfers      = −Σ Mᵢ
sum of their locations   ≡ −Σ i Mᵢ    mod N.
```

The second number is an address only for one payment. `receipt` checks simple balance conditions. It has no access to simultaneity or reachability.

In `aaabbab` with all open the crest pays at 5 on flight 1. From flight 19 on, the mobile reading is `2 −2 −2 2 −2 3 −2`. The unspent orbit produces exactly this list if one visits sites 0 through 6 at flights `2 6 9 11 15 16 17`. Add 21k to every date. For **every k ≥ 1**, even the visits at the same dates in the paid world now agree, since it has become fixed and the unspent one has period 21. [Compare the walks](walks.csv). Arbitrarily many repetitions of this audit leave the error intact.

## A worker is a poor witness

Only `W` reaches a separate [Ebb standby](../../research/aether-ebb/). In [the process experiment](standby.csv), one transfer reported twice and two genuine transfers each produce `original duplicate`. Replace the listener between the genuine ones and both receive `original`. A lost notification and a ring with no open sites both produce silence. `silent` is the laboratory description of an empty output stream. No process learned how long to wait. The laboratory can see exactly what was spent, the recipient cannot infer it from the pipe.
