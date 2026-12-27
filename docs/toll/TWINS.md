# One impact, two ordinals

[Toll](README.md) · [Twins](index.html#twins) · [56 trials](twins.csv) · [Rust fixture](../../research/aether-toll/src/instrument.rs) · [Independent integration](../../research/aether-toll/examples/probes/twins.rs)

The [open trial](WITNESS.md) needed a late listener. The [cold control](MECHANICS.md) gave a new mass a recording. We asked a further question after seeing both results. Could two continuously running circuits give exactly the same light **from the first strip**, and later perform identical work that was the second stroke in only one circuit?

This exploratory construction uses the averaging limit discovered in the open trial. We varied the initial displacement, side coupling and return strength to obtain the example. It is a witness to possibility in the digital model. It does not estimate how often this happens.

## The experiment

Take $m=1/64$, $L=1/128$, $F=1/8$, $k=1$, $g=2$ and $d=0$. Both masses start three quarters of the way to the die at $x=3/512$. One velocity is +4, the other −4. Each initial energy is 0.125749588013. The two guide legs start empty. A common front amplitude of −8 acts for 1/64, supplying one more energy unit. Flight is 2 each way. A far load of 31 gives a signed reflection of −15/16.

At 128 optical strips per unit we observe the following events.

| Event | A · towards the die | B · away from the die |
|---|---:|---:|
| Early die contact | 0.000579671340 | — |
| Return to seat | 0.005473528574 | 0.001526569517 |
| First optical strip ends | 0.0078125 | 0.0078125 |
| Motion just before t = 4 | (0, 0) | (0, 0) |
| Energy on the road at 4 | 0.015449523926 | 0.015449523926 |
| Later die contact | 4.012428585431 | 4.012428585431 |
| Kinetic energy delivered then | 0.000344419387 | 0.000344419387 |
| Total blows | **2** | **1** |

There is no replay or intervention after launch. The guide records in both directions on both ports are bitwise equal across 16,384 strips. All later mechanical states coincide once the first strip ends. In particular the later strike has the same time and incident speed. Its ordinal cannot be a function of these optical data.

## Where the equality comes from

The two first paths differ. Both nevertheless finish the first strip on the seat. The integral of velocity on either path is exactly $-3/512$. At $h=1/128$ the mean velocity is $-3/4$. The [port law](MECHANICS.md) gives the same first outgoing pair $(7.25,-1.5)$ in both cases. The next state of each line is the same. Induction carries equality through every future step with a common drive. In this case the common drive ends on the following strip.

The far reflection returns a positive wave of amplitude 1.40625. Its energy is $1.40625^2/128$. The wave can lift the mass even though no component has kept the fact of the first success.

| Energy through t = 128 | A | B |
|---|---:|---:|
| Die | 0.060571623119 | 0.000344419387 |
| Seat heat | 0.050905124282 | 0.107018452226 |
| Lost variation within strips | 0.093254065561 | 0.097367941349 |
| Front escape | 0.915582347059 | 0.915582347059 |
| Far heat | 0.005377382890 | 0.005377382890 |
| Live | 0.000059045100 | 0.000059045100 |

The sum of the first three rows agrees to rounding. Its partition does not. A calorimeter on the seat, access to the initial velocity, a permanent mark on the die or an instrument inside a strip would change the question. At time 32 the energy bound was still open for this pair. At 128 every case in the table has less live energy than the lift $33/32768$.

## Two different refinements

Hold the optical strip width fixed and refine the mechanics. A separate Runge–Kutta solver takes 65,536 mechanical steps per model unit, subdividing an optical strip into 512 steps at $n=128$. It finds the same counts in all 56 trials. This checks that the early contact was actually located.

Now allow the guides to carry more of the motion. At $n=256$, A is still moving at the first boundary while B is seated. The following are separate runs at the same load 31. The difference counts include either incident or outgoing light on either port.

| Strips per unit | Unequal strips through 128 | Later hit A | Later hit B |
|---:|---:|---:|---:|
| 64 | 0 | 4.019145 | 4.019145 |
| 128 | 0 | 4.012429 | 4.012429 |
| 256 | 4,850 | 4.012895 | 4.009620 |
| 2,048 | 38,544 | 4.007474 | 4.008128 |
| 4,096 | 77,083 | 4.007400 | 4.008120 |

The counts at 31 persist across this sweep. The indistinguishability does not. With the matched load the common late impact disappears. At load 15 both miss the return on the coarse pair. At 2,048 only A can strike again. At 1/31 the return reverses sign at equal reflected power. Some fine runs then strike after a further circuit. The archive keeps these cases and reports the **first** late strike and the **total** count separately.

## Compare the pipes

Run from the root after [building](README.md). The light stream has four columns in order $a,r,b,s$. The blows stream is a separate laboratory instrument. Neither reads an event log.

```sh
set -eu
t=target/release/toll
d="$(mktemp -d)"
"$t" twin toward 128 light > "$d/a"
"$t" twin away   128 light > "$d/b"
cmp "$d/a" "$d/b"
wc -l "$d/a" "$d/b"
"$t" twin toward 128 blows
"$t" twin away   128 blows
```

Try 256 for the two light streams. The first lines already differ. The [process test](../../research/aether-toll/tests/pipes.rs) checks both resolutions. The [state tests](../../research/aether-toll/tests/twins.rs) also reverse and drain the return.

[What can a weaker question preserve?](CAVITY.md)
