# Two strokes at one lamp

[Harp](README.md) · [Preparation](DUET_PLAN.md) · [Two-grid calibration](DUET_MARK.md) · [Rust](../../research/aether-harp/examples/harp_duet.rs) · [All conditions](duet.csv) · [All branches](duet_controls.csv)

The stop compressed on section 600. Take it away when it relaxes. The primary display stays silent through section 3072. On a fresh run, wait until the opportunity has passed before installing the stop. The same display says `TOUCH` at the very same section as in the original experiment.

## The recipient

Keep the finite [two-arm road](MEDIUM.md) and the same tap and opening as the [rotor trial](BALANCE.md). Use a gear of $-1$, yield $0.025$, mass density $\mu=1$, a spring with $\omega=\pi/4$ and a second spring in parallel. The second spring is slack until $q>0.024$. Its stiffness is $\mu(1.5)^2$. This extra compression is the operation. Only the light prepared at the beginning powers either spring.

For $n=64$ the first drive of the strip occupies ticks $[201,357)$, the second $[457,613)$. The signed work over all pairs is $+0.00021214110$ then $+0.00037950446$. Make four copies at the quiet section 384, time 6. Change no skin or optical plane. Energy taken with a component stays in the bench's accounts. Inspect through section 640, time 10.

| Copy | Highest recorded $q$ through 10 | First pad compression | Energy of the strip at 10 |
|---|---:|---:|---:|
| Undisturbed | 0.031139 | 600 | 0.000591646 |
| Disconnect after the first | 0.020687 | None | 0.000212141 |
| Replace the pairs at 6 | 0.020126 | None | 0.000201330 |
| Remove only $q$ | 0.019353 | None | 0.000210188 |
| Remove only $p$ | 0.030218 | 571 | 0.000572518 |

The four controls record maxima from section 385 through 640. The intact strip includes the common prefix, which has no compression. The maximum free amplitude $\sqrt{q^2+(p/\mu\omega)^2}$ at 10 is 0.0206872 or less in either of the first two interventions. The measured controls stop at 10. In real arithmetic, an undriven harmonic continuation of either measured state cannot reach the stop. The replacement leaves all waves from the first drive in the skins. It tests the need for the *recipient's* past. The time 6 cut matters. Free motion trades extension for momentum.

Removing extension at 6 takes away 0.000168493526, or 79.43% of the first payment. Removing momentum takes away 0.000043647574, or 20.57%. These controls change the energy as well as the orientation of the motion. The [sign experiment](TURN.md) keeps the energy of **every pair** unchanged.

At section 600 take the lowest index of the first compressed sites, 50. At section 384 it held $q=-0.0187641$, $p=-0.00172311$. Its first local energy density was $0.000110078$. A second $0.000220440$ came through the skins. The site's **last local drive ended at 563**. It took 37 more steps to touch the stop. At 600 the new pad contains only $3.98\times10^{-13}$ in density. Its first engagement grows to $6.6562\times10^{-5}$ integrated over the strip. [The local trace](duet_site.csv) separates the free flight of this one pair from a gain that is still nonzero elsewhere on the strip.

## When the contact can be known

The additional spring moves the pair at 600. The last pad relaxes at 686. The first change of reaction on the skins comes at 714. By then no pad is compressed. Motion in the ordinary springs and masses can outlast the very event that generated it. The first change of absorbed power and rotor spin is at 1458. Both optical paths empty at 2449.

Take two additional copies. In `once` lift the stops as soon as all relax, here at 686. In `late` start with unguarded springs. At the first section after that release when both strips fit under the clearance, here 728, fit the stops on the second copy. No pair changes position, momentum or stored energy at either intervention. These are laboratory controls. The two unmodified mechanisms are `live` and `bare` in these tables, called `duet` and `unguarded` on the command line.

The lamp reports spin $S$ and the power $P=nE_{\rm absorbed}$ of the current plane. The detector is calibrated per unit time using the fixed sampling width. It transmits no date or elapsed time. A positive reading of the indicated kind suffices. Duplicate messages are suppressed. No decision is made in darkness. The two marks test the following inequalities on a *single* illuminated sample.

| Client | Spin interval | Absorbed power | Calibration |
|---|---|---|---|
| `listen` | $[0.39640,0.39663)$ | $0<P\le0.0008$ | Fixed on the two pilot grids 32 and 64 before the sweep |
| `early` | $[0.36800,0.368021)$ | $0<P\le0.00001$ | Fitted afterwards on the four histories at 64 |

| $n=64$ | First, next engagement | Spin at 1494 | `early` | `listen` | Final spin |
|---|---|---:|---:|---:|---:|
| Throughout | 600, 1045 | 0.368006578 | 1494 | 2009 | 0.396533377 |
| Never | — | 0.368029045 | — | — | 0.396717606 |
| First engagement only | 600, then removed | 0.368018510 | 1494 | — | 0.396693796 |
| Later only | 1049, 1490 | 0.368023624 | — | 2009 | 0.396602552 |

Compare `once` against `bare`. Even the first engagement alone changes the returning light. At 64 sites per unit that difference first reaches the lamp on section 1458. So does the difference between `late` and `bare`. All six pairwise comparisons first differ there, in both power and spin. The corresponding sections are 728 at 32 and 2918 at 128. The arrival section alone cannot locate the cause.

The primary reader discards that distinction. It also cannot certify the present state of the stop. The earlier reader recovers the distinction in these four runs. At 32 it never speaks. At 128 it speaks at 2986 in *every case except the unmodified guarded strip*. Selection of a local observable matters as much as the presence of the signal. See the [actual light](duet_light.csv). In the original run at 64 the early condition holds at 1494, 1495 and 1974. Counting accepted samples as separate jobs would count one history several times.

## What remains under changes of resolution and apparatus?

The base mechanism required two strokes on all eleven grids. Removing $q$ prevented compression by time 10 and removing $p$ permitted it on every grid. The primary lamp separated the unmodified guarded and bare cases at $n=32,48,56,64,72,96,128,192,256$. It missed at 16 and 24. The first site to cross changed with resolution. The index 50 has no privileged role in the law.

For the full [113 settings](duet.csv) use the following three tests. These settings were deliberately chosen and are not random samples.

* **`both`, 101.** Two separated intervals of nonzero gain before time 10 straddle time 6. Both the strip and the first selected site gain energy twice. The stop first compresses during the second interval. The disconnect and fresh controls stay below clearance through 10 and have subcritical free amplitude then. In every passing setting the selected site had finished receiving local drive at least six steps before its stop compressed. Removing only deformation suppressed the early engagement in all 101. Removing momentum alone preserved it in all 101.
* **`linked`, 110.** A mechanical engagement is followed by a change in skin impulse, then a change in the absorbed power and spin relative to the unguarded copy. More than one engagement can contribute. In the three narrow roads the original light is gone before the change in skin impulse can reach it. At 64 it leaves on section 641. The stop has already been compressed, yet no report of that compression is possible.
* **`reads`, 55.** The causal sequence passes. The guarded lamp trips at or after the spin difference, the bare one stays silent and both roads have emptied by 48. This comparison only distinguishes the two unmodified instruments. At 64 a dose of 0.24975 instead of 0.25 makes *only the bare lamp* speak. At 0.25025 both stay silent.

**50** settings pass both the mechanical test and this reading test. On these same settings run the selected lamp against the two additional histories.

| `once` | `late` | Settings |
|---|---|---:|
| Silent | Silent | 15 |
| Silent | Speaks | 34 |
| Speaks | Speaks | 1 |
| Speaks | Silent | **0** |

No primary mark in this set discriminates the first engagement across all four histories. A client that needed an acknowledgement of the second stroke would be unsafe if it promoted this particular reading to such a certificate. Light can carry news of the stroke. A display that collapses the observation to one bit can lose it again.

## When there is nothing left to read

Use the narrow entrance of [Coil](../coil/README.md) with the same two springs and tap. This is `road1`. At 64 sites per unit the first compression still occurs at 600. The last travelling light leaves the instrument at 641. The two sets of skin impulses still agree until 714. Nothing in a dark optical update can put light back on this road. The 34 illuminated samples are identical even before rounding to a display. These 1,156 bytes are the entire output of this port in either history.

~~~sh
h=target/release/harp
"$h" run slipped 11
"$h" run slipped-bare 11
out=$(mktemp -d)
"$h" beam slipped 48 > "$out/with"
"$h" beam slipped-bare 48 > "$out/without"
wc -lc "$out/with"
cmp "$out/with" "$out/without"
~~~

Even an arbitrarily patient reader of this local stream cannot distinguish a real compression from its absence in these two instruments. The motions of the steering bodies and skins outside the port are inaccessible through this pipe.

## Listen to the same source twice

~~~sh
h=target/release/harp
"$h" beam duet 24 64 | "$h" early
"$h" beam duet 24 64 | "$h" listen
"$h" beam duet 48 64 | "$h" listen
"$h" beam unguarded 48 64 | "$h" listen
"$h" beam unguarded 48 128 | "$h" early
~~~

Expect `TOUCH`, silence, `TOUCH`, silence and an erroneous `TOUCH`. Each command starts from the same preparation for its chosen instrument. The [tests](../../research/aether-harp/tests/duet.rs) also expose the four histories to both readers. The [whole-road program](../../research/aether-harp/examples/harp_duet.rs) accepts `--sample NEW_DIRECTORY` for the one base case at 64.
