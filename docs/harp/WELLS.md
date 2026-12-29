# A mark written by giving energy back

[Harp](README.md) · [Contact](MEDIUM.md) · [Nine grids](wells.csv) · [Local history](well_trace.csv) · [Search](WINDOW.md) · [Exact local rest](REST.md)

The first press puts the centre over a barrier. The second can keep it on the other side by taking almost everything back. The same two presses can also leave a different spring free to cross. It will need a third encounter to stay there.

## A read head with three answers

Take the left member of the central two sites, $i=n-1$. Every pair has the same law. Set the small-amplitude frequency $\omega=f/16$ and the half-spacing $d=w/(2000\omega)$, with $\mu=g=1$, yield $1/8$, dose $1/4$, no interception by the source and narrow entrances. The [first map](well_map.csv) varies both integer indices from 4 to 56. The [finer map](WINDOW.md) uses indices four times as large. The three cases below were chosen after inspection.

For $X=q/d$ and $Y=p/(\mu\omega d)$ the density in units of the barrier is

$$ H/B=4Y^2+(X^2-1)^2,\qquad B=\mu(\omega d)^2/8. $$

Below 1, the sign of $X$ gives `LEFT` or `RIGHT`. At or above the barrier report `UNBOUND`. In floating arithmetic require a relative margin of 32 machine epsilons for confinement. Zero in a side column means the instrument declines to name a well. A mobile pair can be bound. A pair with positive coordinate can be unbound. No stored bit records an earlier crossing.

Why is this meaningful even for the discrete law? With no drive, the [work identity](MEDIUM.md) preserves $H$. A subcritical endpoint obeys $|p|/\mu<\omega|q|/\sqrt{2}$. If a single step could jump between signs, its midpoint update would imply

$$
|q|+|q'|=h\,|p+p'|/(2\mu)<\frac{h\omega}{2\sqrt{2}}(|q|+|q'|).
$$

The permitted $h\omega\le1/2$ rules this out. The argument is for an undriven pair in real arithmetic. A later skin impulse can release it.

## Three springs on the same road

| Name | $(f,w)$ | $H/B$ at 13 | At 21 | At 29 | What happened at $n=64$ |
|---|---|---:|---:|---:|---|
| `catch` | 14, 22 | 1.438037 | **0.017440 R** | 1.644342 | First right at 956. Captured at 1300, released at 1819 |
| `assist` | 14, 40 | **0.434995 L** | 1.730721 | **0.763181 R** | First right at 1441. Captured at 1817, released at 3352 |
| `return` | 19, 19 | 1.924951 | **0.096125 L** | 2.016460 | First right at 886. Already back on the left before the second drive |

Divide the event sections by 64 for laboratory time. The first two drive intervals span ticks $[784,799)$ and $[1296,1311)$. The last internal light disappeared at section 641. There is no later flash. The two elastic skins, including the motion of the pairs they meet, provide the clocks.

In `catch`, $X=1.122771$ at time 20, but the pair could still return. During the second drive it gives up $1.420597B$ in density. Meanwhile the [strip as a whole](well_sites.csv) gains $1.65255\times10^{-6}$ in energy. A positive receipt for the strip would get the sign wrong at its centre. Copying the medium at time 16 and either disconnecting or replacing the pairs leaves that centre unbound at 21. With no intervention, `RIGHT` persists for 519 successive sections before further contact releases it.

In `assist`, disconnect at 16 and the original pair has $0.434995B$ at 28. Replace at 16 and the fresh pair has $0.433733B$ then. Both controls remain on the left. In the ordinary course of the experiment the second stroke adds $1.295726B$ to the first. It takes another 130 steps after the second interval to enter the right half. It takes a **withdrawal** in the next drive to confine it there. At time 45 it still reads right. At 53 confinement has gone. At the sampled times 61, 69 and 77 it reads left.

In `return` the original side comes back before the second contact. That contact lowers the energy by $1.828826B$. An observer who asks only which side may confuse this history with a pair that never moved. The position and momentum still disagree with a resting pair. [Another calculation](REST.md) asks what it takes to lose even those differences at one site.

## How stable is the construction?

The first 2,809 full roads gave 175 captures on the right and 154 returns from above the barrier to confinement on the left at time 21. For `catch` the right mark at 21 occurs on eight of nine grids. At 16 it is unbound. At 24 the residual ratio is 0.2840, at 48 it falls to 0.00680 and at 256 it rises to 0.04105. This is a poor basis for an extrapolation to zero. All nine `assist` cases cross by 28 and read right at 29 with the inherited motion. Their two controls stay confined on the left through 28.

In the [local perturbations](well_changes.csv) the 25 neighbouring settings centred on `catch` give 17, 16 and 16 right captures at 32, 64 and 128. At 64, increasing the reduced mass by 10%, decreasing the gain by 10%, or reducing the light by 2% each loses the capture at 21. Taking the entire optical return leaves the centre on the left. The selection favoured a strong demonstration. A different recipient's stiffness or a different question date changes the answer.

~~~sh
h=target/release/harp
"$h" mark catch 21
"$h" mark catch 29
"$h" mark assist 29
"$h" mark return 21
"$h" run assist 29 64 replace
"$h" run assist 29 64 loose
~~~

The first four answers are `RIGHT`, `UNBOUND`, `RIGHT` and `LEFT`. Only the last two commands intervene. The [measurement program](../../research/aether-harp/examples/harp_wells.rs) follows every branch to time 77.
