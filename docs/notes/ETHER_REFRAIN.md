# Refrain · The pause that travelled in two pieces

**Construction 01** · [Try the two routes](../refrain/README.md) · [Offline observatory](../refrain/index.html) · [Initial question](../refrain/PROTOCOL.md) · [Calibration](../refrain/FOLLOWUP.md) · [Later questions](../refrain/TRANSFER.md)

We asked a piece of aether to pass thirteen contacts of silence to its successor. After 32 transfers the strongest return came just three contacts after the flash that prompted it. The answer at thirteen had almost disappeared.

We then asked two pieces to carry six contacts each. We put one contact of empty flight between them at the destination. Light left the second piece thirteen contacts after entering the first. On all 256 eight-bit beams the entire delayed pattern came back.

Each piece made its own journey. We paid twice.

## Two ways to question a medium

In [the stopped ring](ETHER_FRAMES.md#clocks), the material withdraws the means of asking a second question. We keep that line of inquiry. Here we start a second one. What operation becomes possible **because** the medium has precisely the inconvenient properties we have measured?

Three observations informed the first attempt.

* [A warm region changes later transmission](THERMAL_FEEDBACK.md). Leave heat behind deliberately and let it choose a future coupling.
* [Absorption changes the event being observed](ETHER_BACKACTION.md). Spend a later pulse to consult the material and let that pulse change it again.
* [Equal local energies can hide different motions](ETHER_AFTERLIGHT.md). [Two motions can share one optical exit](ETHER_RECALL.md). Keep signed amplitudes all the way to the next piece. Square them only at a terminal that absorbs them.

These are design clues from different discrete worlds. The code below starts from zero. It discards the sheet, identity of an observer, spatial motion and any service protocol. It supplies two arms, a common step, a frequency spectrum, a source and optical paths. It gives a slow thermal variable to **each frequency band**. That last assumption is new. Remove it and the main result fails.

## Why try this law?

[Huygens, *Treatise on Light*, chapter I](https://www.gutenberg.org/files/14725/14725-h/14725-h.htm) suggests following a disturbance through successive motions of a medium. A closer experimental relative is the frequency-dependent population pattern written by pulses in stimulated photon echoes. A later pulse can recover an earlier spacing. See [Staudt and colleagues, *Fidelity of an optical memory based on stimulated photon echoes*, pp. 1–2](https://arxiv.org/pdf/quant-ph/0609201).

We use neither an atomic population law nor a quantum state. The spectrum, how it heats, the projection that selects a displacement and the rate of cooling are our choices. The optical precedent prevents a claim of priority for writing an interval with light. The question here is which responses this particular dissipative law can support and pass on.

## The material at one contact

The [step](../../research/aether-refrain/src/lib.rs) takes two signed amplitudes X and Y. A balanced junction sends `(X+Y)/√2` and `(X−Y)/√2` to two identical arms. The same junction recombines their exits. Each arm has `N` modes with displacement `q`, a second quadrature `p` and heat `h ≥ 0`. In these units motion costs `q²+p²`. All contacts use the same rule, including the quiet ones.

For each arm, with incident amplitude `u`, form a unit vector `g` and project the displacement onto it. Let `s²` be the exchange fraction and `c = √(1−s²)`.

```text
w_i = √(1 + response · N · h_i)
g_i = w_i / ‖w‖
b   = Σ g_i q_i
out = s b − c u
Q_i = q_i + g_i [s u + (c−1)b]
```

Only the component parallel to `g` exchanges energy with the incident field. Its new value is `s u + c b`. The map of that component and `u` is orthogonal. The other components of displacement and all the `p` survive the junction. Then the band pays loss `ℓ` and the old heat exports fraction `κ` to a bath.

```text
h_i'         = (1−κ) h_i + ℓ (Q_i² + p_i²)
q_i' + j p_i' = √(1−ℓ) exp(−j ω_i) (Q_i + j p_i)
ω_i          = π (i + 1/2) / N   for i = 0 … N−1 in the regular material
```

Here `i` indexes the band and `j² = −1`. In Rust the rotation uses real sines and cosines. Heat changes the direction of the projection. It cannot perform work. For both arms together, at **each** contact,

```text
old motion + old heat + X² + Y²
    = new motion + new heat + X_out² + Y_out² + κ Σ old heat.
```

[Four continuous runs](../refrain/ledger.csv) account for the whole exposure and the later beam. The largest absolute cumulative residual is `4.67 × 10⁻¹⁵` or less. The [serial connection and split flash](../../research/aether-refrain/tests/laws.rs) count energy in flight. A disconnected exit and the cooling bath are sinks. The costs of computing this law, setting the source, building a guide, duplicating a trial and recording a reading are outside that identity.

### How an interval can enter the heat

Consider just two flashes. X starts the arms with equal signs. Y follows after `d` contacts and enters the arms with opposite signs. The cross term in the deposited heat then has opposite signs in the arms. With free rotation between flashes and weak changes of coupling it contains a factor `cos(d ω_i)`. Ignore leakage and higher-order terms for this argument. The return at contact `k` of a later weak X probe samples a second cosine. On the regular band,

```text
(1/N) Σ cos(d ω_i) cos(k ω_i) = 1/2  if k = d
                              = 0    otherwise, for 1 ≤ k,d < N.
```

This finite sum explains where to look. The full material continually changes its own weights, loses heat and scatters during the intervening contacts. It has other returns. No step evaluates the sum over a proposed lag, and no variable stores `d`. The frequency comb supplies a time scale and can manufacture recurrences. A one-contact guide in a pair is a real delay supplied by us.

## What can be written?

In the [first pilot](../refrain/FOLLOWUP.md) the single return appeared and the two adjacent taps were unequal. We then optimized the separation of desired and undesired receipts on eight short beams. The material, example ratios and **one common eye** for the four preparations were fixed before the eight-bit trials. The finite [search](../refrain/scan.csv) found positive separation in 438 of 648 rows. Row 204 had the greatest separation in this grid and touched four range limits. Its parameters are `N = 96` per arm, `ℓ = 0.08`, `κ = 1/4096`, response 12 and exchange 0.75.

Spend two units per exposure. X arrives at zero. Y arrives at six and possibly seven. For a pair, the second Y has 1.30 times the magnitude of the first. Give X half the energy, except for the faint pair where it receives 97%. Leave 320 empty contacts after step seven. Later, put an eight-contact beam of zeros and positive amplitudes 1/8 into X, then darkness. The eye sees only Y energy. Count an input as correct only if **all 64 contacts** agree. The scorer treats missing input bits as zero, including the one before the start.

| Earlier light | Answer at k in terms of the new beam | Pilot | Selected |
| --- | --- | ---: | ---: |
| One Y pulse | Bit at k−6 | 256 | 256 |
| Opposite Y signs | Exclusive OR of k−6 and k−7 | 98 | 256 |
| Like Y signs | OR of k−6 and k−7 | 55 | 256 |
| Faint like signs | AND of k−6 and k−7 | 1 | 256 |

[All masks](../refrain/words.csv) include misses and extra flashes. At the selected setting the largest unwanted receipt was `4.061 × 10⁻⁵` or less and the smallest wanted receipt was above `1.123 × 10⁻⁴`. The fixed eye at `8.032 × 10⁻⁵` lies between them. These are finite numerical decisions on independently reopened states. The short calibration beams also occur as zero-padded eight-bit beams.

Put a like pair and an opposite pair in series. The first output is a signed field. No detector touches it on the way. In a linear approximation with one-contact shift `S` the middle terms in `(1+S)(1−S)` cancel. At a separate sensitivity calibrated on short examples in one order, **both orders** give 256/256 for the difference between contacts 13 and 15 ago. The fields and unwanted receipts remain finite.

For a [signed challenge](../refrain/echoes.csv) use `[1, −0.5, 0, 0.25, −1, 1, 0.375, 0] / 8`. At gaps 3, 6, 9 and 12 and either teaching sign, cosine with the specified delayed, signed waveform exceeds 0.9991. Total Y energy falls from about 0.00336 at gap 3 to 0.000772 at 12. A good shape can be too faint for an eye. No best-shift fit is used. With no prompt some residual motion still escapes. Removing the motion makes an unprompted return impossible in this law.

## Where is the response?

After the opposed exposure the remaining motion is `5.08 × 10⁻¹³` and the heat is about 1.38233. A laboratory intervention can remove exactly one kind of stock before the beam arrives. [The controls](../refrain/controls.csv) also challenge the frequency comb, duration, strength and relative phase.

| Intervention | Exact words, in order copy / change / either / both |
| --- | --- |
| Stop all motion after the wait | 256 / 256 / 256 / 256 |
| Rotate remaining motion after the wait | 256 / 256 / 256 / 256 |
| Empty the heat, flatten each arm at fixed heat, or balance the arms at each frequency | 1 / 1 / 1 / 55 in each test |
| Permute the heat bands identically in both arms | 1 / 1 / 1 / 55 |
| Let the example pass without dissipation | 0 / 0 / 0 / 0 |
| Give both arms the same single frequency | 1 / 1 / 1 / 55 |
| Keep 16 distinct bands per arm | 1 / 256 / 55 / 256 |
| Use 32, 64, 96 or 192 bands per arm | 256 / 256 / 256 / 256 at each setting |
| Displace each frequency within its bin, strongest perturbation | 256 / 256 / 256 / 256 |
| Narrow the band to 95% | 256 / 169 / 256 / 256 |
| No wait after step seven | 143 / 0 / 0 / 222 |
| Wait 8,192 contacts | 256 / 105 / 28 / 55 |
| Wait 16,384 contacts | 1 / 1 / 1 / 55 |

A silent instrument gets 55 “both” words right. They have no adjacent ones. The same score can hide a different mechanism. On the change task the flattened case misses all 1,152 target flashes without a single false one. Shuffling misses 1,112 and adds seven. Removing dissipation leaves a coherent return strong enough to fail even on the blank input.

On a [single continuously used sample](../refrain/wear.csv), repeat `00111010` every 64 contacts. A dark twin has the same age and gets no earlier queries. At each age the laboratory tests a disposable copy of the twin.

| Preparation | First wrong round in use | First wrong round after quiet ageing |
| --- | ---: | ---: |
| Single | 56 | None by 128 |
| Opposed | 8 | 85 |
| Aligned | 10 | 105 |
| Faint | 17 | 85 |

On the eighth opposed trial, the flash at step 12 is missing. The stock of heat before that trial has *increased* to about 1.51687. The later light is changing the material that answers it.

## Can a response travel between pieces?

[One flash](../../research/aether-refrain/src/relay.rs) is split. A fraction of its energy goes to the new sample's X as a reference. The remainder drives the parent at X. All of the parent's Y field enters the new Y, signs intact, over an equal one-contact path. There is no measurement, threshold or gain on this path. The laboratory takes the child away after 329 contacts. Any last field still in flight stays in the parent's account. It tests the child by itself.

The [short calibration](../refrain/splits.csv) selected 32 units and a reference share of 1/8, the largest energy tried. Four units take the reference path. Twenty-eight drive the parent. For either the opposed or aligned parent only about 0.8205923 units reach Y at the child. Each additional transfer requires a fresh flash and a cold medium.

[Transfer results](../refrain/transfer.csv) include both the original eye and one common student eye set from the same eight short beams. No setting of the 36 tried gives all 1,024 eight-bit answers with the original eye. Seventeen do with their respective short-calibrated student eyes.

| Exposure received as light | Copy | Change | Either | Both |
| --- | ---: | ---: | ---: | ---: |
| First child, original eye | 256 | 256 | 127 | 256 |
| First child, student eye | 256 | 256 | 256 | 256 |
| First child, student eye, ten bits | 1,024 | 1,024 | 1,024 | 1,024 |
| Second child, same student eye, eight bits | 256 | 256 | 141 | 256 |
| First child of a heat-balanced parent, student eye | 1 | 1 | 1 | 55 |

Of the ten-bit beams, 768 per preparation add new waveforms. The others duplicate the eight-bit set with quiet padding. At the second transfer the smallest required bright receipt for “either” is `3.7724 × 10⁻⁵`. The largest receipt that must stay dark for “both” is `4.1402 × 10⁻⁵`. No shared energy threshold can perform all four operations on these measured records. This is a limit of this readout.

### What passed the eye without being seen?

The [opposed and aligned incoming records](../refrain/arrivals.csv) differ at every second Y sign up to roundoff. The greatest absolute difference of their **squared** Y fields over 329 contacts is `3.33 × 10⁻¹⁶`. At contact eight the two amplitudes are about −0.63110 and +0.63110. [Reverse every other sign](../refrain/phase.csv) relative to the reference. The two roles exchange. On all 256 beams, one child now answers “either” and the other “change”. Rectifying both arrivals gives two “either” responses. The laboratory performs these sign changes with knowledge of the order of arrival.

The underlying symmetry can be checked without fitting a waveform. Pair each regular frequency with `π−ω`. In complex notation, let `z=q+j p`. Multiply the incident wave at contact `k` by `(−1)^k`. From cold, the corresponding transformed state at the reflected frequency is `(−1)^k conjugate(z)` with its heat unchanged. The projection before rotation preserves this relation. Rotation at `π−ω` contributes the extra minus sign for the next step. Deposit and cooling see the same energy. Both exits acquire the alternating sign. The single X drive follows an even-length preparation and the guide adds one contact. Thus the Y sign flips on even arrival indices relative to a reference at index one. The exposure pair at six and seven is exactly the pair exchanged by this symmetry.

The conclusion depends on the illumination. A second X drive at 1% of the first amplitude one contact later adds 0.0028 units. It increases the maximum energy difference to about 0.01295. Detuning the bands alone increases it to 0.00025035. The initially cold material retained a distinction that one specified *intensity experiment* could not resolve.

## What the repeated journey selected

The [32 transfers](../refrain/lineage.csv) reuse the same preparation only at the start. At each stage the laboratory takes a separate copy to challenge with all 256 beams. Only the untested state makes the next transfer. A generation is a supplied replacement of material. The apparatus has no mechanism for producing its own successor.

* The original delay answers exactly for all 32 generations.
* The change and both responses first fail at generation four. The either response first fails at generation two.
* At generations **8 through 15 inclusive** all four origins give the same complete delayed records. At generation eight the opposed and aligned lines still have opposite amplitudes of about 0.004905 at step seven after an isolated prompt. The eye has lost a distinction the field retains.
* At generation 16 the opposed and aligned lines give only 252 of 256 correct delayed words. By 32 their strongest single-pulse returns have moved to step one. The temporary agreement gives no evidence for an asymptotically stable delay.

### Build with the part that survived

The [interval sweep](../refrain/intervals.csv) changes the teaching gap from 1 through 24 while keeping the preparation at 328 contacts, even when the gap is short. One X pulse at 0, one Y pulse at the gap, two units throughout. A clock cannot read the taught interval from the length of the input. All handoffs keep the same duration too.

| Transfers | Gaps with a correctly placed largest pulse out of 24 | Gaps giving all 256 records at the stage eye | Same test with the tandem eye throughout |
| ---: | ---: | --- | --- |
| 0 | 24 | 1–18 | 4–24 |
| 1 | 24 | 1–13 | 4–23 |
| 8 | 24 | 1–8 | 5–10 |
| 16 | 19 | 1–7 | 5–9 |
| 32 | 12 | 1–7 | 5–8 |

The stage eye changes once from the original to the student eye. The last column was added after the first comparison to remove this sensitivity difference. A more sensitive eye also admits unwanted light. Correct peak time alone is insufficient.

Take two pieces from separate lines and join them after travel. At generation zero all 16 ordered pairs of gaps 3, 6, 9 and 12 give the complete sum plus a single flight contact. Inverting one teaching Y sign reverses the main field and preserves every one of the 256 energy answers in each case. At generation 32 only the four ordered pairs from 3 and 6 still do so, under either sign.

| Intended delay 13, 32 transfers | Strongest field at | Amplitude there | Cosine on the signed challenge | Exact words at the **same** tandem eye |
| --- | ---: | ---: | ---: | ---: |
| One interval of 13 | 3 | `8.2076 × 10⁻⁹` | 0.58803 | 1 / 256 |
| 6, flight, 6 | 13 | `2.3534 × 10⁻³` | 0.99936 | 256 / 256 |

Both were 256/256 before travel. In the single case after travel the field at 13 is only `5.9603 × 10⁻⁹`. Lowering a simple threshold until that flash appears would admit the larger one at three. The two-piece route spends 2,048 units of transfer light against 1,024 for one piece, in addition to four versus two units at the start. There is no equal-budget advantage implied by the comparison.

## Spend the same amount and leave the light on

The single-piece comparison changes both geometry and expenditure. In a final [equal-cost check](../refrain/budget.csv) keep two pieces, two exposures, a single contact of flight and the same receiver. Try every ordered division `a + 1 + b = 13` with positive integer intervals. The existing data had already shown three of those cases. We added the others and removed the gaps between separate questions.

Before travel all eleven divisions give the complete 256 delayed answers on separate copies. After 32 transfers only **5 + 1 + 7**, **6 + 1 + 6** and **7 + 1 + 5** still do. Each consumes the same 2,048 transfer units. Among these partitions the one with the largest minimum distance from the eye on the eight short beams is 8 + 1 + 4 before travel and 6 + 1 + 6 after travel. This ranking uses the fixed tandem threshold.

Now leave one pair in place for all 256 words. Send the eight bits of `(73i + 58) mod 256`, most significant first, as `i` runs from 0 through 255. Reverse only the word order for a second experiment. Both incident trains cost 16 units and end with 64 dark contacts. All 2,112 readings count. The [stream generator](../../research/aether-refrain/src/source.rs) is external to the [two samples](../../research/aether-refrain/src/lib.rs).

| Age and division | First wrong contact, forward / reverse | Missed flashes, forward / reverse | Extra flashes, forward / reverse |
| --- | ---: | ---: | ---: |
| Before travel, 8 + 1 + 4 | 57 / 134 | 598 / 617 | 221 / 232 |
| Before travel, 6 + 1 + 6 | 130 / 136 | 607 / 627 | 278 / 274 |
| After 32 transfers, 6 + 1 + 6 | 178 / 182 | 909 / 912 | 1 / 1 |

Every division eventually fails in both orders. The later pair gives the longest correct prefix in both orders, then misses most of the 1,024 wanted flashes. The short calibration margin, the length of a correct prefix and the number of correct receipts over an entire life are different objectives. None of these tests search for the best answer over arbitrary media or workloads.

## What remains

The first construction therefore stores something quite specific. A preparation can leave a response to **other** light, a response can travel without the original state, and an interval that fails the journey in one piece can still arrive in two. Its life depends on resolution, light, repeated use and the way it is carried. The next construction should have to earn its frequency bands and its reference path again.
