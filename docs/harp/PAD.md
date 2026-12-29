# The operation has to happen first

[Harp](README.md) · [Plan](PAD_PLAN.md) · [All 368 comparisons](pad.csv) · [Trajectories](pad_trace.csv) · [Incoming planes](pad_planes.csv) · [Rust](../../research/aether-harp/examples/harp_pad.rs)

In the [first port trials](PORT.md) a reader sometimes knew that the recipient had reached a mark before news of that crossing could reach the port. It could project earlier motion forward. To require a physical consequence, give the receiver an internal stop whose force is exactly zero up to contact.

## Two replicas

The load of `bare` is a free pair at every site. In `pad` the displacement $q$ can compress a spring beyond $b=0.04$. The operation is positive stored energy anywhere in these extra springs,

$$
U=h\sum_i \mu\omega^2 (q_i-b)_+^2/2>0.
$$

Use $\mu=\omega=g=1$, yield $1/8$, dose $1/4$, tap 1% and an entrance of half-width 0.22 with edge 0.002. All pairs in both copies begin at rest. The [secant force](MEDIUM.md) is zero on an entirely slack step. Thus the two machines agree up to the step of first compression. No material can reveal the extra spring through the light before it exerts a force in this model.

At $n=64$ the primary pair of roads produced the following sections.

| Section | Evidence available to the laboratory |
|---:|---|
| 1333 | The first pad compresses at site 63. A receiver state first differs |
| 1546 | An impulse given back to the skins first differs |
| 1900 | Energy launched across the span first differs |
| 1975 | A plane taken by the lamp first differs. Its axial momentum and spin differ too |
| 2010 | The lamp with the pad reaches the selected mark. The pad still contains $5.06\times10^{-5}$ |
| 2168 | No pad is compressed for the first time since 1333 |
| 2190 | Both roads are optically empty |

The first changed reading is the first plane of the fourth detected return, the 109th illuminated plane overall. The motion of the source already differs before the remaining share of that plane reaches the face. No second light is emitted.

## A very poor measuring instrument

After a pilot, we placed a mark at axial momentum $-0.03016342$. The two final momenta are $-0.0301633937044$ and $-0.0301634500260$. A mark between these values can discriminate one illuminated case at the cost of calibration. Try the [actual client](../../research/aether-harp/src/main.rs) on these alternatives.

| Road at 64 | Live, bare | Why it matters |
|---|---|---|
| `pad` and `bare` | 2010, silent | One calibrated positive reading |
| Unbounded opening | 2010, 2498 | The other lamp eventually catches up |
| Narrow opening 0.012 | Both silent | Optical field gone at 641. The pad compresses at 1190. Even the changed reaction at 1297 cannot report it |
| Entire return taken | Both 437 | By 465 there is no light left inside. No compression by the cut |
| Dose 0.24999 | Both 2007 | An unguarded pair can look successful |
| Dose 0.25001 | Both silent | A compressed pad can go unreported |

Changing the dose alters the initial recoil as well as every later plane. A brighter lamp starts further from the axial mark. The fitted pair discriminates at **one of eleven grids**. Both lamps fire on all five coarser grids. Both stay below the line on the five finer ones. Testing a single word eliminates a reference simulation. It keeps the calibration of the instrument.

Across 368 designed comparisons, 336 compressed a pad. All 336 changed a reaction on the skins. In 253 a difference reached the absorbed light by the cut. In just 66 the fitted mark tripped only on the live lamp. A sensitivity of the light, arrival of news and a correct decision by this instrument are different events. The subset is a parameter sweep, with repeated settings. The fractions have no population interpretation.

~~~sh
h=target/release/harp
"$h" lamp pad 48 | "$h" read
"$h" lamp bare 48 | "$h" read
"$h" lamp dim 48 | "$h" read
"$h" run narrow 48
~~~

`dim` in this CLI is the unguarded dose 0.24999. The [port study](PORT.md) uses its own dose names. The next [rotor](BALANCE.md) keeps the same source but changes the material, the opening, the tap and what the lamp reads. [Combining the springs](DUET.md) changes the sign of the news.
