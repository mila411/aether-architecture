# The double stroke

[Coil](README.md) · [Replay](index.html#pair) · [Client](READERS.md) · [When does the work stop?](TAIL.md)

## A wave left at the place of work

The load occupies $|x|<1$. Light never goes there. At rest a trip from one face to the other takes four units in the default `loop` geometry. A press near A can send one elastic wave to the middle by the short arc of length four and another by the long arc of length twelve. A press near B does the same with the opposite normal.

From one initial illumination, the first three visits are near A at 0, B at 4 and A again at 8. The first long wave from A and the new short wave from A can reach the strip together near 12. They move it in the same sense. The first short wave already passed through the strip alone. It is still travelling. If we let it come round again, it can meet the long wave of the third visit near 20.

For a second sign at 16 the fourth visit near B at 12 matters. Is that visit necessary? Is the third one? The laboratory can branch the whole state and collect the light **already in flight**. This is an intervention on a copy. It also charges the light removed and its momentum to the collector. The ordinary apparatus never waits for a collector.

| Light through face visits | Intervention near | Closed strokes by 35 | Positive / negative | Total work |
|---|---:|---:|---:|---:|
| A | 1 | 0 | 0 / 0 | 0 |
| A B | 5 | 0 | 0 / 0 | 0 |
| A B A | 9 | 3 | 3 / 0 | 0.00076937 |
| A B A B | 13 | 6 | 3 / 3 | 0.00144863 |
| Uninterrupted, nine visits by the cut | none | 6 | 3 / 3 | 0.01200667 |

[Capture log](captures.csv) · [Individual effects](after.csv) · [Closed road](marks.csv). These rows use $n=64$, mass 16 on each turn, $\gamma=4$, yield $1/8$ and $E=1/4$. A nonzero impulse is counted as positive when the front transfers it to the back. The sign belongs to the relative velocity. The stroke counts on the uninterrupted road agree on the strip as a whole and independently at both middle sites $x=\pm 1/(2n)$. There is no cell at zero.

The third optical visit is needed for the first payment here. The fourth enables a payment with the other sign. It takes only three visits to make more than one positive payment in darkness. Once the first pair exists, counting strokes and counting optical returns give different histories. A long circuit without a single subsequent transfer certifies silence in the first two capture branches.

## Let the recoil cut the road

The intervention suggested [a change to the apparatus](APERTURE.md). Use equal clearances of 0.012, an edge of 0.002 and motion of the two steering bodies. At the first two approaches to an axial entrance the body can still turn the light. By the third approach it has slipped out of alignment. The entire reflected sheet escapes. The same equations apply on every step. The last recorded escape is on tick 640, at the end of which the field is empty. At section 641 the remaining $0.01116099$ on the skins and $0.00046557$ in the bends accompany $0.23837344$ outside.

Keep that opening and change the drag to 96 to make a **two-stroke actuator** at resolution 64. This setting was chosen after the first capture and load measurements. The first work begins on tick 784. The second begins on tick 1296. No optical energy remains for either.

| Transfer | Occupied interval | Centre | Impulse | Work |
|---|---|---:|---:|---:|
| First | $[12.25,12.484375)$ | $+0.00057863$ | $+0.00597500$ | 0.0007629446674 |
| Second | $[20.25,20.484375)$ | $-0.00057863$ | $+0.00597500$ | 0.0007629446674 |

Inspect the [113 occupied space-time cells per stroke](pixels.csv), the [energy sections](budgets.csv) and the [terminal certificate](certificates.csv). Each transfer includes a whole elastic cell. The table does not define a minimum acceptable payment. There is no request identifier or latch to clear between strokes.

For the signed impulse and the work the correspondence is $(j,i)\mapsto(j+512,127-i)$ in local strip indices. All 113 values match under this reflection. None of the 113 occupied pairs match at the unchanged indices. [The wider comparison](quiet.csv) includes unoccupied cells as well. It counts mismatched bit patterns, including opposite signs of zero. A centred, symmetric work port gets the same amount twice. A spatially resolving reader can tell the two impressions apart.

### Why reflection works here

The two face patches are fixed points of the same reflection of the ring. Before the strip yields, a spatially even press on either patch preserves that symmetry with right and left interchanged. A free half-circuit advances the two characteristics by the same half-circumference modulo 16. Combining the advance and reflection gives the reversed spatial profile at the load. The first impression has already sent its alteration away. Within eight time units it cannot travel from one site of this two-unit strip around the ring and back. The first change is near the opposite side when the second impression begins. There is no intervening yielding or new optical contact in this case. During each impression the symmetric load applies the same local law to these reflected inputs.

The numerical symmetry itself is a measured condition. In the [sampling experiment](symmetry.csv) the default independently evaluated profile gives bit-identical reflection in 12 of 34 grid and load pairs. At $n=24,\gamma=4$ the largest difference in an impulse or work cell is about $3.52\times10^{-19}$ on the archived machine. Sampling one half and reflecting it gives exact reflection in all 34. Moving one percent of the relative weight from one side to the other breaks the equality in every tested pair, for either sign. The original sampling remains the default.

### Why there is no third stroke in the strong example

From $t=24$ (section 1536) the strip remains below yield for a whole free acoustic circuit. At $t=40$ (section 2560) the elastic fields are bit-identical to those at 24. The same saved state passes an independent integer enclosure with a positive margin under **real** continuation. The guides can continue to coast. They cannot produce light from a zero field under these equations.

That is a specific operating point. Holding $\gamma=64$ fixed in [the grid sweep](quiet.csv) gives two complete strokes and silence at $n=16,32,64$. At 128 and 256 a third and fourth stroke have already arrived by 40. In one isolated meeting the excess relative velocity is multiplied by $(n-\gamma)/(n+\gamma)$. The number of sites a pulse can visit is also changing. These results establish a working finite apparatus. They do not establish a continuum switch.

## Reading the resting road

Keep the wide entrance so a fourth visit is possible. Near the centre the long path from A arrives moving left and has length $12-x$. The short path from A arrives moving right and has length $4+x$. Equating arrival times gives

$$
12-x_+ \simeq 2T_0+4+x_+,\qquad
12+x_- \simeq 2T_0+4-x_- .
$$

The second comparison uses time relative to the first B press. Thus $x_+\simeq4-T_0$ and $x_-\simeq T_0-4$. The process receives each active site's position, impulse and work, plus a separator at the first idle step. It reduces each episode to a work-weighted position and net impulse. Only the two positions and impulse signs enter the estimate. Its calibration is

$$
\widehat T=4+(x_- - x_+)/2.
$$

It requires a positive and then a negative stroke. Two positive impressions give no reading. The reader uses a calibrated spatial coordinate and the acoustic scale of this ring. The [native reader](READERS.md) receives no launch time or duration. It recovers a **resting** flight interval. Slip, nonlinear pressure, loss and the width of the marks all affect its bias.

In [the offset sweep](gauge.csv) we use this estimator inside the laboratory. The [separate client experiment](clients.csv) checks the transfer over a pipe on a subset of geometries. In the offset sweep, 25, 49, 97 and 9 free paths at resolutions 16, 32, 64 and 128 all round to the correct optical step. The first three sweeps cover $\pm 0.75$ and the last covers just four steps on either side. Across the 180 cases the maximum absolute bias is 0.002082 or less. Wider changes, masses, illumination and taps remain in the same table. A pulse can miss the strip or move it with a different pair of waves. The reading cannot name two independent arm lengths.

## What stops the circulating light?

Every completed horizontal traversal of energy $T$ gives the left bend $-T/c$ and the right bend $+T/c$ in horizontal momentum, even on the way back. Let $U$ sum those energies. For finite steering masses initially at rest, take sections with both bends and the horizontal span empty and no interception there. The steering energy then satisfies

$$
\frac{U^2}{2c^2}\left(\frac1{M_0}+\frac1{M_1}\right)\le D\le E.
$$

For $E=1/4$ and equal masses of 16 this gives $U\le16$. The ideal fixed supports have no such bound. At $n=32,t=2048$ the free loop has 163 face visits, 206 closed strip episodes and 87 and 90 at the left and right central sites respectively. The span has grown to 262.32. The fixed control has 512 visits. See [the long cuts](duration.csv). Some cuts leave work or a visit open. The counts include all nominal positive amounts, subject to [the resolution test](TAIL.md). The inequality bounds total throughput at completed trips. It cannot bound the number of arbitrarily weak attempts.
