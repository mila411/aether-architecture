# One more lap

[Keel](README.md) · [Orbit](index.html#orbit) · [Closed-guide records](orbit.csv) · [Controls](../../research/aether-keel/examples/keel_measure/controls.rs)

The [main experiment](FLIGHT.md) lets the final reflection escape. What if that ray stays on the road?

## The outgoing ray is the next input

An emission costs the hammer 0.8496 as before. After every return, let the reflected packet continue towards the **same moving end**. Neither body nor lamp is reset. The [circuit](../../research/aether-keel/src/bench.rs) retains the rig, the end and the left-going packet at the hammer. Lap number, elapsed time and work are reported separately. The only active path closed here is axial. The two differential ports still have matched loads.

The outbound intersection on the next lap uses the new distance and end velocity. The returning intersection includes any contacts that intervene. This is the same flight routine as in the open run. In the closed case its energy account includes the remaining packet on the left-going section instead of charging it to an exit.

| Completed lap | Time on lap at 111/64 | Time on lap at 112/64 | Outgoing energy at 111/64 | Outgoing energy at 112/64 |
|---:|---:|---:|---:|---:|
| 1 | 0.877263 | 0.885161 | 0.379045226 | 0.379045226 |
| 2 | 1.101732 | 1.112487 | 0.230903751 | 0.230733444 |
| 3 | 1.576228 | 1.593617 | 0.132804267 | 0.132554825 |

At the end of lap one, the two outgoing packets agree in energy. They are at different positions and times. On lap two the shorter apparatus delivers the extra blow. Both hammers are still off their seats at the next reflection. Their different incoming velocities are visible in the outgoing energy. The timing difference is also present.

On lap four both pairs meet the die with the hammer seated. The two-body solver stops. In the open experiment all active light is gone and the gap grows forever within the stated dynamics. **The final counts apply only to the open experiment.**

```sh
k=target/release/keel
"$k" orbit 1.734375 3
"$k" orbit 1.75 3
"$k" orbit 1.734375 2 light
"$k" orbit 1.75 2 light
```

Each `light` line contains only incident energy, energy turned at the mirror and energy turned at the hammer. The last value becomes the first on the next line. Requesting a fourth lap in either example prints three completed lines and exits with a contact error.

## Move only one body

The first two trials varied both the distance to the mirror and the distance to the die. Which change are we reading in the second packet?

Take a copy of the state just after the first return. Keep the left-going light, positions of the hammer and seat, velocity of every body and all masses. Change only the coordinate of the die, so that its gap is the one found on the other road. The two diagonal entries in the table below are the uninterrupted runs. The other two are [laboratory interventions](crossed.csv). The apparatus has no way to do this itself. The die is free, so shifting it in the initial data changes neither kinetic nor elastic energy.

The energy on each section is 0.729718605 including 0.379045226 in the packet. Total momentum is zero to rounding. The light leaves the far reflector with 0.305358450 in all four continuations. It meets different hammer velocities.

| Span at start of lap two | Gap 0.166737518, hit | Gap 0.167783151, miss | Extra outgoing light with hit |
|---:|---:|---:|---:|
| 1.927790914 | 0.230903751 | 0.230898338 | +0.000005413 |
| 1.945135968 | 0.230741442 | 0.230733444 | +0.000007998 |

Hold the span fixed and a hit gives more outgoing light. Compare the off-diagonal pair and the miss gives more. The duration and the incoming hammer speed change with either distance. A reader that saw only the higher energy could get the order wrong.

Can a miss reproduce a hit exactly at this precision? Start with the missed case from the longer road. Move only its mirror, using bisection on the span over the interval from the shorter span minus 1/64 to the longer span. For the target take the original short hit. Each row begins with the already travelling packet.

| Target or preparation | Span | Period of lap two | Outgoing energy | Blows on lap two |
|---|---:|---:|---:|---:|
| Short hit | 1.927790914 | 1.101732009672 | 0.230903750911 | 1 |
| Match its energy | 1.927224208 | 1.102636765697 | 0.230903750911 | 0 |
| Match its time | 1.925578680 | 1.101732009672 | 0.230919478490 | 0 |

Both individual matches were within $10^{-13}$. The energy match leaves a time difference of 0.000904756. The time match leaves an energy difference of 0.000015728. These are **two different mirror positions**. A joint measurement separates the three prepared cases. Uniqueness outside them is open. Try **Swap gaps** in [Orbit](index.html#orbit).

## The idle control

We replay [Toll's silent orbit](../toll/CAVITY.md#a-silent-orbit) with `++`, optical resolution 2,048, a clamped end and no inquiry. Each of 32 further laps reproduces the incoming signed waveform exactly and takes four time units. The guide retains 0.007800306742 energy.

For the new branch we match that **stored energy** and the nominal round trip. We give one axial packet the energy of the entire waveform, take $c=4$, $L=8$ and set the hammer's side coupling to 1/2. The packet has directed momentum. Its launch also costs recoil energy. This changes mode, support and preparation at once. It tests whether the old idea of an idle record travels to the new apparatus. It cannot isolate the effect of freeing the reflector on the original signed waveform.

With the ordinary die at 1/16 we see four complete laps and a three-body contact on the fifth. Put the die at 4,096 and the first four laps agree. The apparatus now completes 32 measured laps without useful work.

| Lap | Duration | Span at return | Light remaining |
|---:|---:|---:|---:|
| 1 | 4.000918 | 8.011472 | 0.007728917 |
| 4 | 4.069800 | 8.183694 | 0.007396609 |
| 8 | 4.326053 | 8.744619 | 0.006729807 |
| 16 | 5.490495 | 11.195481 | 0.005016651 |
| 32 | 12.259223 | 25.252135 | 0.002106951 |

The hammer has reseated before every return. The seat keeps moving, the mirror retreats and the outgoing energy falls. Motion, waves leaving the matched ports and seat heat account for the change. No wave decay coefficient or lap-by-lap loss factor is supplied. The cut at 32 leaves a moving packet. No claim about infinite storage follows.

## Moving the whole experiment

Keep the two principal lengths and the open exit. [Translation controls](translation.csv) vary all four initial positions by a common offset or all four initial velocities by a common speed. A shift of origin between −0.5 and 0.5 preserves the outcome at both lengths. A common velocity can change it.

With the emitted energy fixed at 0.72, launch momentum has fixed magnitude $p=0.18$. The first impact is unchanged in relative coordinates. A common initial speed $u$ changes the lamp cost to $0.72+up+p^2/(2m)$. For the fixed-price control, solve $(c+u)p+p^2/(2m)=0.8496$ and emit $cp$. This time the first impulse can change too.

| Common initial speed | 111/64, fixed energy | 112/64, fixed energy | 111/64, fixed price | 112/64, fixed price |
|---:|---:|---:|---:|---:|
| −1/16 | 1 | 1 | 1 | 1 |
| 0 | 2 | 1 | 2 | 1 |
| +1/16 | 2 | 2 | 2 | 2 |

In this branch the pulse speed and pressure law explicitly use the medium frame. The table shows a sensitivity of the constructed apparatus. It does not prove that an observer with unknown initial motion, geometry and illumination could identify that frame uniquely.
