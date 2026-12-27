# Four rays leave together

[Keel](README.md) · [Relay instrument](index.html#relay) · [The free reader](BALANCE.md) · [Rust](../../research/aether-keel/src/relay.rs) · [Tests](../../research/aether-keel/tests/relay.rs) · [210 trials](relay.csv)

The [balance](BALANCE.md#keel) can stop in two places. We could tell them apart. We knew where the origin was.

Can the position put the order of two arrivals back into light? Can it do this if the light to read the result has already left?

## One launch

Start a reader of mass $b=1/128$ at rest at the origin. It emits four rays at one event. Each pair is balanced, so the reader takes no launch impulse. Each ray normally costs 1/4096, giving a total launch cost of 1/1024. All travel at $c=8$ in the medium.

* On two arms, light travels to the two [prepared hammers](MEMORY.md#two-histories) and returns to an absorbing port on the reader. Call these returns the **write** pair. Each arm gets the same preparation. The left placement varies and the right placement is one.
* On a second pair of arms, light travels to free mirrors of equal mass $R$ initially at $z-a$ and $z+a$. They recoil and send the rays to a reflecting port on that same reader. Call these returns the **read** pair. Usually $R=1/2$, $a=2$ and $z=0$.
* The four arms are independent until they meet the reader. The physical port determines the interaction. Neither the old order nor the moment at which writing finishes is sent down a guide. Only the laboratory calls these events writes and reads.

All four outgoing trips are independent. The solver advances through their turns and the earliest actual incidence on the reader, computing every outstanding intersection again after each impulse. It allows a reflection before the last absorption. The short arms continue to move and radiate. Two simultaneous absorptions deposit their combined impulse. An unresolved tie involving reflection has no assigned continuation.

The cut is just after all four packets have met the reader. Both reflected outputs are still travelling. Account for their energy and signed momentum, the moving mirrors, both rigs, the reader, the light leaving the differential ports, heat and contact losses. The cost here starts at the common launch with the two rigs already prepared. Their initial energies enter the balance separately.

```sh
k=target/release/keel
"$k" relay away 0.5 0 light
"$k" relay away 1.5 0 light
"$k" relay away 0.5 0.00048828125 light
```

The two columns are energies travelling out to the left and right. Omit `light` for the laboratory trace. With identical Away preparations we obtain the following readings.

| Left placement | First absorption | Resting position | First reflection at reader | Light going left | Light going right |
|---:|---|---:|---|---:|---:|
| 0.5 | Left | +0.000487864374 | Right | 0.000244375078 | 0.000243898721 |
| 1.5 | Right | −0.000487864374 | Left | 0.000243898721 | 0.000244375078 |

The two orders survive in the brighter side. In the third command both mirrors start a little further right. This exchanges the two outputs without changing the earlier absorptions.

## How the mirrors change the order

Suppose the writes have finished and the reader is resting at $x$. The left and right returns, extrapolated to a stationary target, arrive at

$$
t_L=\frac{2(a-z)+x}{c},\qquad t_R=\frac{2(a+z)-x}{c}.
$$

The first reflection starts the reader moving towards the other incoming ray. With $u$ the magnitude of the velocity after that first reflection, the actual interval is

$$
\Delta t=\frac{2|x-2z|}{c+u}.
$$

For $x>2z$ the right ray arrives first. Its momentum starts the reader moving left. The left ray then meets an approaching surface and leaves with more energy. For $x<2z$ the roles exchange. The factor of two on $z$ comes from the two legs to a mirror. The turn uses the mirror position at incidence. Its later recoil changes the energy of the returning light.

The `shift` series crosses four histories, five placements and five mirror shifts. Among 80 trials with an order to remember, the brighter side points to the earlier source in **62** and to the later source in **18**. All 16 ordered trials with centered mirrors agree. Among 20 simultaneous writes a mirror shift makes one side brighter in 16. The other four reach the reflection tie. These are counts on this grid.

## What sets the strength

Both read packets reach the receiver with the same energy $e$. The [free reflection law](FLIGHT.md#what-one-ray-costs) gives

$$
(c+u)^2=c^2+4e/b,\qquad
(c+|v_f|)^2=(c-u)^2+4e/b=c^2+2u^2.
$$

The final reader velocity $v_f$ has the opposite direction to the first kick. The incoming momenta cancel. If the write pair has already stopped the reader,

$$
E_L-E_R=bcv_f,\qquad |v_f|=\frac{2u^2}{c+\sqrt{c^2+2u^2}}.
$$

The strength has **no interval** in it. At the usual energy the difference is $4.763573074\times10^{-7}$ for all resolved centered Away trials in the `limit` series. At placement $1-2^{-27}$ the resting displacement is only $7.27\times10^{-12}$ and the two reflections are about $1.82\times10^{-12}$ apart. For $1\pm2^{-k}$ with $k=28,\ldots,32$ the gap falls inside the solver's $10^{-12}$ tolerance. These ten pairs of returns have no numerical order assigned. The two one-sided predictions disagree at zero. That discontinuity comes from treating impacts as instantaneous. No finite-duration test has established it.

At low energy $|E_L-E_R|$ approaches $4e^2/(bc^2)$. To leading order the returning and launched energies agree. In `power`, as the launched dose per mirror falls from $2^{-6}$ to $2^{-18}$, the absolute difference divided by the **square of that dose** rises from 7.5079 to 7.99987. The limit at this mass and speed is 8. An arbitrarily cheap read would demand arbitrarily fine energy resolution.

## Reading during the write

The `delay` series varies the half span from 0.5 to 32. At the shortest spans the pair can return before either absorption, reaching an undefined simultaneous reflection. Eleven of fourteen cases resolve. Longer delays leave the same directional answer after both writes. Two shorter delays place both reflections **between** absorptions.

Now vary the mirror mass, keeping both short arms in Away. Put the left arm at 0.5. The first write comes from the left. Set $a=1$ for two reflections between the writes, $a=1+5/4096$ for a write between the reflections, and $a=2$ for two late reflections. These are prepared lengths selected to examine each event order.

| Mirror mass | Between writes, $E_L-E_R$ | Straddling last write | After both writes |
|---:|---:|---:|---:|
| 1/128 | −2.90081e−10 | +2.37809e−7 | +4.75443e−7 |
| 1/48 | 0 | +2.38244e−7 | +4.76023e−7 |
| 1/2 | +1.67117e−10 | +2.38495e−7 | +4.76357e−7 |

```sh
"$k" relay away 0.5 0 1 0.020833333333333332
"$k" relay away 0.5 0 1.001220703125 0.020833333333333332
```

At $R=1/48$ both mirrors have the mass of the initially resting hammers. Their returned energies all equal $e=0.00024405125076$. A left absorption gives the reader momentum $+e/c$. The ray from the right can reverse that momentum with an impulse $-2e/c$ while keeping its own energy unchanged. The next ray reverses it again. The final right absorption brings the reader to rest. This is the positive solution of the same reflection equation used everywhere else.

The two outgoing energies agree exactly on our build. The trajectory changed. The last write moves from 0.250305227891 to 0.250305346490. The resting position changes from 0.000487864374 to 0.000486915579. The question has altered the position it would have read. Moving each mirror out by 5/4096 places the second absorption between the two reflections. The energy difference returns.

The second set of nine `overlap` runs starts with a right absorption at left placement 1.5. Use $a=1.5$, $1.5+5/4096$ and 2 respectively. The differences have the opposite signs.

## What the apparatus borrows

The output has no timestamp. It does have two oriented channels. We supplied their orientation, the two kinds of port, the balanced launch and a pair of initially resting mirrors. Even the location of the reference center is a preparation. An error in it can give a perfectly balanced write a direction of its own. The equations use the medium frame to locate events.

Of the [210 rows](relay.csv), 193 give both outputs and 17 reach an unresolved coincidence. An equal pair of measured energies, a tie in the original writes and an undefined optical collision are three different records. The emitted pair has not been delivered to a second instrument. What happens if the surfaces are still compressed when the next wave arrives is [open](../../ROADMAP.md).
