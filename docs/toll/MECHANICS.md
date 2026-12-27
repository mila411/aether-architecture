# The missing register

[Toll](README.md) · [Return](index.html#return) · [Alarm](index.html#alarm) · [Protocol](PROTOCOL.md)

## Which part knows the ordinal?

In [Chime](../../research/aether-chime/src/duet.rs), `Catch::hear` accumulates work until a purchase crosses a price. The counter can outlive the motion that made the purchase. In [Toll](../../research/aether-toll/src/contact.rs), the entire moving body is

```rust
pub struct Motion {
    pub x: f64,
    pub v: f64,
}
```

Its dynamics take that pair, the two waves arriving **now** and the strip width. The [circuit](../../research/aether-toll/src/loopback.rs) also has two finite lines of travelling light. Each line reads a cell, replaces it and advances its cursor. No latch, completed flag, cooldown, price, event time or stored work goes back to the body. The seat, die and remote load have no internal state. A new blow is possible on the same terms as the first.

A [laboratory](../../research/aether-toll/src/lab.rs) can integrate energy, annotate contacts and name them first and second. Unplugging that recorder leaves the step unchanged. The `strike` stream emits on every positive die impact. The `field` stream has exactly the same mechanics and sends only amplitudes. A [reader](WITNESS.md) can have its own short optical delay. A comparison service can keep a decision. Neither receives the laboratory log.

## A proposed collision law

Take a mass $m=1/8$ moving from the seat at $x=0$ to the die at $L=1/16$. A spring of stiffness $k=1$ has preload $F=1/8$. The potential relative to the seat is $U(x)=Fx+kx^2/2$. There is no local viscous drag in the main trials, $d=0$. The fixed supports can take momentum. A die absorbs positive incident kinetic energy as useful work. A seat absorbs it as heat. Neither bath gives it back. This is a deliberately open boundary.

In the unit guide convention of the [protocol](PROTOCOL.md), light has signed amplitude and power equal to its square. For incident amplitudes $a,r$ and side coupling $g$ the outgoing amplitudes before averaging are

$$
b=v-a,\qquad s=gv-r.
$$

For each port the sum of incident and returned amplitudes is the port velocity. The difference produces force. Substitution gives

$$
m\dot v=2(a+gr)-(1+g^2+d)v-F-kx,\qquad \dot x=v .
$$

Multiplying by $v$ gives the energy test

$$
a^2+r^2-b^2-s^2=\frac{d}{dt}\left(mv^2/2+U(x)\right)+dv^2 .
$$

At either stop a perfectly inelastic impact removes $m(v^-)^2/2$ and sets $v=0$. At the die this counts once if $v^->0$. Sustained pressure, a grazing touch and travel back to the seat never count. The force decides whether the body holds or leaves, including during the remainder of that same strip. There is no separately emitted confirmation flash. The velocity change alters both outputs.

### What the strip costs

Use $h=1/n$. The input is constant on a strip. In free flight the velocity is a sum of two decaying exponentials, with a constant term allowed for free translation. We restrict the material to separated real poles. There is at most one interior reversal per flight. Split there, bracket the first contact, bisect, transfer kinetic energy and continue. An unresolved repeat at one stop within a strip fails the step.

A line carries the **mean** output computed from $\bar v=\Delta x/h$. Integrate $v^2$ analytically on the flight pieces. The energy absent from the two output means is

$$
E_{\rm spread}=(1+g^2)\left(\int_0^h v^2\,dt-h\bar v^2\right).
$$

This nonnegative projection loss is recorded separately. The implementation clips negative roundoff to zero and checks the signed residual. At the remote end an arriving wave $w$ sees a load $Z$ with velocity $2w/(1+Z)$, reflection $(1-Z)w/(1+Z)$ and loss rate $Z[2w/(1+Z)]^2$. A clamp returns $-w$ exactly. A matched end ($Z=1$) absorbs everything incident there.

In a closed trial the front input must cover the front output, both stops, drag, projection loss, heat at the remote end, any diverted side wave and the energy still moving or stored. After the lamps are exhausted, a sufficient condition for **no further die impact** is total live energy below $U(L)=5/512$, including an allowance for error. The lift is a bound on energy needed to reach a location. It is never debited as a second fee. A strike can deliver much less than the lift.

## What survives replacing Chime?

Keep Chime's [two sign pairs on the rocker](../../research/aether-chime/src/duet.rs), gap 9/4, gain 1, paths 9/8 and 3/8. Try both orientations of a single front guide. Keep the old mass 1/8, spring 1/4 and drag 2. Use $L=1/16$, $F=15/128$ so the lift equals the old unit price 1/128. Equating these energy scales is a comparison choice. The old device could spend that much over many small excursions.

| Signs | Former purchases on long / short | New impacts on long / short, either facing |
|---|---:|---:|
| `++` | 2 / 1 | 0 / 0 |
| `+-` | 1 / 2 | 0 / 0 |
| `-+` | 1 / 2 | 0 / 0 |
| `--` | 2 / 1 | 0 / 0 |

The first cut at 12 settles only 12 of 16 counts. The remaining two pairs are bounded by 48 and 384. The three resolutions agree. A shorter run alone would have left the fate of four cases open. See [chime.csv](chime.csv), which retains each intermediate cut. Chime's sign reader does not survive this replacement.

## A second pulse in an open guide

Use $g=1$, matched end, one-way flight 1/2. The first pulse is +1/2 for 1/4. The second lasts just as long. Times below are measured from the first leading edge. See [recovery.csv](recovery.csv).

* A free slider stays pressed at the die. Even another +1/2 at 1.25 supplies no new impact. A linear spring without preload approaches its seat asymptotically in these trials. At 1.25 its residual deformation still lets +1/4 strike.
* With preload, +1/4 can strike again at gaps 0.375 and 0.5. On a fresh receiver it misses. Without a second drive the seat is reached at 1.100431.
* At gap 1.25, $x=v=0$ exactly before the next drive. Now +1/4 fails and +1/2 succeeds at 1.456163. Those are the outcomes on a fresh mass. The return to zero follows from contact with the seat. No tolerance is used to declare the body recovered.

## One exposure, two impacts

Change to $g=2$, a side flight of 2 each way, $Z=1/7$ and a single front pulse of amplitude 1 lasting 1/4. The first hit at **0.193834210** delivers **0.008288401**. The mass reaches its seat at **2.292327649**. At 4 its energy is zero and the two guide legs carry **0.052840885**. At **4.204013913** the die takes **0.004084925** more. The only external deposit was 0.25.

| Account through 32 | Energy |
|---|---:|
| Escaped at front | 0.179178606097 |
| Two impacts | 0.012373326024 |
| Seat heat | 0.001586365009 |
| Far load | 0.056671761287 |
| Lost to strip means | 0.000043123794 |
| Still live | 0.000146817789 |

For the [screen experiments](returns.csv), a separate full run supplies the first impact strip. A screen on **emission** diverts rejected light to an accounted load. This is a laboratory intervention. The ordinary circuit never knows this strip. The two strict cuts both exclude it.

| Change | Total by 32 | Second time | Further hits excluded by energy? |
|---|---:|---:|---|
| None | 2 | 4.204014 | yes |
| Pass only earlier strips | 2 | 4.204298 | yes |
| Pass only the crossing strip | 1 | — | yes |
| Pass only later strips | 1 | — | yes |
| Divert everything or match the far end | 1 | — | yes |
| Reverse the reflection, $Z=7$ | 1 | — | yes |
| Shorten one-way flight to 0.25 | 2 | 0.565175 | yes |
| Lengthen one-way flight to 3 | 2 | 6.204014 | yes |
| Clamp / free end | 1 / 2 | — / 4.161268 | no / no |

The short road strikes before reseating. The reversed return has the same energy before arrival as the ordinary one. Timing, sign and the state they encounter matter. In a final control a cold body receives both incident sequences from t = 4 onward. At all six spacings the maximum difference in position, velocity and both outgoing means is zero. It strikes **once**. The consecutive number belongs to the history chosen by the laboratory.

The earlier strips already suffice. Calling the returning wave a receipt for the first successful blow would put the receipt before the event.

## A use for the missing count

At $Z=1/16$ prime with +21/32 for 1/4. The original push misses. The unattended return strikes at 4.261117. Another pulse of **−1/4** for 1/4 at time 4 inhibits the stroke. Move it to 3 or 4.25, or reverse its sign, and the stroke survives. This passive alarm has no software deadline. The guide provides its opportunity to ring.

In the [429-point grid](alarm.csv) at each of two resolutions, 86 cases give zero blows, 342 give one and one gives two. A positive pulse at 4.3125 makes the pair. All counts are energy bounded at 20. The alarm has an output capable of doing work. Missing, mistimed and wrongly signed light can produce the same alarm. Inferring a dead sender would require more evidence.

[Watch the alarm](index.html#alarm) · [Move the listener](WITNESS.md) · [Retain the returning light](CAVITY.md)
