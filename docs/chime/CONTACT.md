# A moving termination

[Notebook](README.md) · [Material plane](index.html#material) · [End](../../research/aether-chime/src/end.rs) · [Preparation](PROTOCOL.md)

## The boundary is part of the motion

On a line of unit impedance let `a` be the signed velocity incident on the end and `b` the velocity it emits. The end has velocity `u = a+b` and receives force `F = a−b`. Its mechanical energy is `H = (m v² + k x²)/2`. We install a mass m, a spring k and a resistance d. They start at rest.

```text
dx/dt = v
m dv/dt = 2a − (1+d)v − kx
b = v − a
a² − b² = dH/dt + d v²
```

A clamp gives `b = −a`. A massless, unstrained resistance d = 1 gives `b = 0`. A lossless end can radiate without buying a stroke. Even for d = 1 a massive contact initially answers a sudden illumination. In darkness its velocity is the outgoing light.

[The solver](../../research/aether-chime/src/end.rs) holds the incident wave constant over h and uses one mean velocity per strip.

```text
u  = [2m v + h(2a − kx)] / [2m + h(1 + d + hk/2)]
x' = x + h u                  v' = 2u − v
b  = u − a
h(a² − b²) = H' − H + h d u²
```

For the purely resistive case the speed is algebraic. The identity follows by multiplying the midpoint force by the displacement. We can charge `h d u²` to a shaft or heat bath once. Stored motion and energy in flight remain available. **A stroke is a threshold on extracted work.** A ratchet or a permanent written result has no dynamics of its own here.

## The two hands

[Arm](../../research/aether-chime/src/arm.rs) uses the [Yoke joint](../yoke/JOINT.md) with one angle for three sliders. Two polarizations carry the report. The third carries spring light. Light can exchange energy through the moving bearing. A slider with zero displacement and zero incident field on both sides stays dark. The right spring is the only source that can start the third slider.

| Path | Hand to bearing | Bearing to hand |
|---|---:|---:|
| Left | 5/8 | 3/8 |
| Right | 3/8 | 5/8 |

A new left report travels 1/8 to each of two identical terminations, one per component. Only their answer travels 1/8 back and enters the left outbound guide. At the left hand, incident **spring** light moves a separate mass. Its answer enters that guide immediately. There is one field per polarization at each port. [The delay queues](../../research/aether-chime/src/line.rs) contain the actual energy in flight.

Each hand keeps a fraction `S/(S+C)` of taxable power for its shaft, with stroke price `S = 0.375` and fee `C = 0.0095`. The fraction `C/(S+C)` buys a report. For a report power P the two incident components at its source are `[P, √(P(1−P))]`. Both its first component and its squared norm integrate to the cost. Saturation outside [0,1] rejects a run. This redundant encoding is supplied.

Right takes the arriving report into a matched meter. When its integrated energy reaches C, the shutter closes. Any right shaft surplus above S accumulated up to that instant was set aside. A released spring retains `exp(−2h)` of the remainder per strip, beginning on the following strip. The rest funds the outgoing third component. A held spring keeps its energy. The right spring receiver and the left inbound report meter still absorb perfectly. Left has no second discharging source in this experiment.

[The lamps](../../research/aether-chime/src/drive.rs) use the first unit crossings of the separate Yoke clock. Only those pitches set the origins of the matched Shuttle bridge. Its increments supply the two hands. The clock is read independently for the waiting process. We keep its initial charge outside the lamp account. Clock and report guides have no mechanical coupling after preparation. The observer receives none of the laboratory dates.

## Accounts and limits

At time 16 count the two shaft totals less the right surplus set aside, both inbound report meters, the right spring meter, diverted heat, bearing heat and report-termination heat. Add the still-held surplus, the bearing spin, all three masses’ motion and strain and the six directed queues. This must equal the two integrated lamp inputs. The left resistance is already accounted for in the shaft, fee or heat. The amount that travelled through a port may include the same energy on several visits.

For an upper bound give the left shaft all remaining reversible energy and the bridge reserve. If the discharge is held, the spring slider cannot light. If the shutter is still open, give the report meter everything except the locked spring. If that is short by more than `10⁻⁵`, the spring cannot release. In either case, or when the left load cannot feed the shaft, only the remaining lamp supply can help. A crossed price and an upper bound below price use the same margin. Otherwise the outcome stays open.

## Four preparations

The main load is `(m,k,d) = (1/8,1/4,2)` unless indicated. The first three settings retain bearing inertia and drag 0.001.

| Setting | Report end | Spring end | Right closes | Left stroke | Light leaving spring end |
|---|---|---|---:|---:|---:|
| matched | matched | matched | 8.429061 | 9.239305 | 0 |
| quiet | matched | moving | 8.429061 | 9.313070 | 0.000770 |
| sounding | same moving material | moving | 8.441775 | 9.229110 | 0.010701 |
| tuned | (1/8,1/4,12) | moving | 11.358139 | 12.134770 | 0.017433 |

The last row also changes inertia to 0.002 and drag to 0.1. It was [selected for visibility](CHECKS.md) after the light bearing passed through a blind orientation. Compare the first three for the effect of changing the loads alone. For the first row Yoke’s original event-resolved calculation gives 8.429100 and 9.239207. Averaging lamp increments and releasing on a strip boundary produce the [small difference](limit.csv).

In the [material sweep](materials.csv) all 200 loads per preparation give the same outcome on the two tested meshes, 256 and 512. With a quiet report, 142 turn the shaft, 34 are out of reach and 24 remain open. With the moving report the counts are 175, 25 and zero. These are counts on a chosen grid. The mass and stiffness of the report load remain fixed across each plane.

[Accounts](posts.csv) · [The optical inverse](OBSERVER.md) · [The second job](RETURN.md)
