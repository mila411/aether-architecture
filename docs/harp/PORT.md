# What did the lamp learn?

[Harp](README.md) · [Protocol](PROTOCOL.md) · [Decisions](port.csv) · [Absorbed planes](returns.csv) · [Reader and emitter](../../research/aether-harp/examples/harp_port.rs)

The reader prints `REACHED 71`. Turn the gear over and it prints `REACHED 71` again. The second receiver has moved the wrong way. All 1,836 bytes agree.

## What counts as reaching?

Watch the left of the two central pairs, site 63 in the strip at $x=-1/128$. The question is whether its relative displacement $q$ **has ever reached** $+0.04$ by the observation. The apparatus has no switch at that position. The laboratory records the first section with $q\ge 0.04$. A section is the state after a step. At $n=64$ the cut at time 24 is section 1536. A zero in `hit` means no crossing observed by the cut.

The lamp sits at the entrance of the last arm leading to face A. It takes a fixed fraction of the light leaving the bend towards A. The absorbed light gives it momentum and energy and is unavailable for the next reflection. Light that misses an entrance flies away unseen. The reader receives one total absorbed energy per detected plane. It cannot see the spatial distribution, the strip, the driving force, the other exits or the time between detections.

A second question asks when the lamp has absorbed 0.002 in total. This is the laboratory's `wake` column, computed before rounding any observations. On the `open` road every load wakes it at section 453, including a disconnected one. This happens long before any crossing.

## A reader with five possible instruments

The reader knows the road, initial light, mesh, detector resolution and a list of possible receivers. All pairs start at rest with reduced mass density 1 and yield speed $1/8$. The `aligned` list contains a disconnected free pair (`off`), free pairs with gear $1/4$ (`weak`) and $1$ (`forward`), and a harmonic pair with gear 1 and period 8 (`spring`). The `signed` list adds a free pair with gear $-1$ (`reverse`). Even this larger list fixes the orientation of the spring.

The sender writes a 16-digit hexadecimal word and a newline for each positive reading. With `raw` the word holds the binary64 bits. With `p8` it holds the nearest count of $10^{-8}$ units, rounding ties upwards. The other numbered gauges work the same way. A reading rounded to zero sends nothing. No timestamps, addresses, packet separators or termination records travel with the words.

On each word the reader advances each surviving model to **its own** next detection. A different predicted word eliminates that model. A candidate that runs out of simulated time without a next word stays possible and blocks a decision. The reader speaks once, at the first prefix for which every survivor has matched the prefix and reached the target by its own corresponding section. Silence, elapsed wall time and EOF supply no evidence. The number printed counts words.

## The first word that differs

With two arms of length 10, steering masses of 16, dose $1/4$, open entrances and a 1% tap, the laboratory sees three returns. These packet numbers group consecutive illuminated steps in [the trace](returns.csv). The reader gets no such grouping.

| Sections, inclusive | Raw words | What changes |
| --- | --- | --- |
| 432–465 | 1–34 | All five displacements are zero at the observed site. |
| 944–979 | 35–70 | The forward displacement grows from 0.01532 to 0.01883. All five optical records still agree. |
| 1458–1495 | 71–108 | The first word separates the four aligned candidates. The free gears of opposite unit strength still agree. |

At section 1458 the measured energies for `off` and `forward` are $1.1648059916750426\times10^{-8}$ and $1.1648024669123802\times10^{-8}$. The difference is about $3.52\times10^{-14}$. The weak pair moves as far as 0.03105 by the cut. The forward pair crosses at section 1333. The spring crosses at 1386. Both crossings give `REACHED 71` in the aligned family.

**The decision comes too early to be a report from the crossing.** Across `dim`, `open` and `bright` the earliest crossing is at section 1317. From site 63 to the nearest illuminated site the skin must carry a disturbance 240 cells. Even an impulse during the crossing step could first affect a face update ending at section 1557, beyond the entire experiment. The reader infers the outcome from earlier motion and its calibration. In the dim spring run the pair crossed at 1413 and was already back at 0.03903 when the reader spoke at 1458.

## Why the direction stays hidden

Take the free pair and reverse the sign of its gear everywhere. Start both preparations at $q=p=0$. Suppose the skins agree and each pair has opposite $q,p$. For the same relative skin speed $u$, the gain $a$ changes sign. In the [free update](../../research/aether-harp/src/receiver.rs),

$$
v=\frac{2p+h a u}{2\mu+(h a)^2},\qquad j=h a v,\qquad
q'=q+h v,\qquad p'=2\mu v-p.
$$

The internal midpoint speed reverses. The reaction $j$ on the skins stays the same. The new displacements and momenta are again opposite. All optical contacts, guide motions and lamp observations therefore agree by induction for as long as both evolutions are defined. Even supplying the detection times would preserve this ambiguity.

On `open`, the forward run ends at $+0.12290054$. The reverse run never exceeds zero through the cut. The aligned reader eliminates every candidate except `forward` in both raw trials. The signed reader keeps both directions and says nothing. This proof concerns a signed displacement. Reversal preserves the energy of the pair.

## Changing the light or the detector

The table gives the first decision word on the aligned forward and spring trials. A dash means silence through the cut. Only the dose changes between these roads. The signed reader makes the same spring decisions and no forward decisions.

| Road | Dose | First crossing, forward / spring | Raw | p14 | p12 | p10 | p8 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| dim | 0.24 | 1351 / 1413 | 71 / 71 | 71 / 71 | 73 / 73 | 79 / 76 | — |
| open | 0.25 | 1333 / 1386 | 71 / 71 | 71 / 71 | 73 / 72 | 78 / 74 | — |
| bright | 0.26 | 1317 / 1372 | 71 / 71 | 71 / 71 | 72 / 73 | 76 / 75 | 81 / 80 |

The bright result at `p8` depends on a rounding boundary. At section 1470 the forward plane measures 9660.499758 units and the disconnected plane 9660.521625. One rounds down and the other up. This is plane 83 and word 81. Two earlier planes fell below detection. At the same resolution `open` delivers 104 words and leaves all five signed candidates possible. No trial gives a decision at `p6`, `p4` or `p2`.

Three further roads keep dose $1/4$.

| Road | Tap | Absorbed by 24 | Raw words | Forward result |
| --- | --- | --- | --- | --- |
| sealed | 0 | 0 | 0 | Crosses at 1330. The lamp receives nothing. |
| narrow | 1% | 0.00241966 | 34 | The road empties at 641. The pair crosses at 1190. |
| full | 100% | 0.24196630 | 34 | The road empties at 465. The pair stays at zero through the cut. |

On `narrow` the entrance slips out of reach with clearance 0.012 and edge width 0.002. The disconnected and forward loads give the same complete return. With no incident light the optical updates cannot generate another plane from the moving skins. Taking the full return on the open road prevents the later operation in this trial. Sealing the tap leaves about 0.212 in circulation in the forward run at the cut. An empty reading alone cannot establish darkness inside.

## What the calibration buys

The [Kaggle table](port.csv) contains six roads, five loads, eight gauges and two lists. The aligned reader speaks on 26 of 72 crossing rows inside its family and on none of the 120 other rows inside. It makes 13 false declarations on the 48 excluded reverse trials. The signed reader speaks on 13 of 72 crossing rows and on none of the 168 remaining rows. These are repeated views of 30 preparations. They give no error rate for an unknown population.

The native comparison replays each emitted byte stream through a separate process and checks the answer against stored prefixes. The five models share the sender's equations and numerical conventions. The trials cover one spring frequency and three known doses. They do not establish an inference over a continuous frequency range or robustness to unknown illumination, noise or changes of arithmetic. Agreement inside the list is conditional. A different optical word can identify a model without establishing that a threshold has been crossed.

## Try the pipe

Run from the repository root with the default Cargo target directory.

~~~sh
cargo build --release --offline --locked -j 1 -p aether-harp --example harp_port
p=target/release/examples/harp_port
"$p" emit open forward | "$p" listen open aligned
"$p" emit open reverse | "$p" listen open aligned
"$p" emit open reverse | "$p" listen open signed
"$p" emit bright spring p8 | "$p" listen bright signed p8
~~~

On the archived build the first two pipes print `REACHED 71`. The third is silent. The last prints `REACHED 80`. To repeat all comparisons, pass a fresh directory name to `"$p"` as its sole argument. It writes `port.csv` and `returns.csv` there.
