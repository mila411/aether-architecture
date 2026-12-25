# A boundary moved by its own illumination

[Crease](README.md) · [Compare the arms](index.html#arms) · [Guide law](../../research/aether-crease/src/guide.rs) · [Moving arms](../../research/aether-crease/src/arms.rs)

## The three ages of a ray

On a line of unit speed and impedance, write the transverse displacement as F(t−x) + G(t+x). A travelling velocity amplitude a = F′ carries power a². The two components may also be vectors. Use their squared norms for power.

The end lies at L(τ) = L₀ + x(τ) at contact time τ. It can slide along the guide, while the transverse displacement there vanishes. Use s for the launch coordinate and r for the coordinate at which the reflected ray reaches the entrance again.

```text
s = τ − L(τ)             r = τ + L(τ)             v = dL/dτ
K = ds/dr = (1−v)/(1+v)
G′(r) = −K F′(s)         d(r−s)/ds = 2v/(1−v)
```

The last two relations follow by differentiation, including the displacement condition F(s)+G(r)=0. Subsonic motion keeps both maps increasing. Here and in the data, **path** or **delay** means the round trip r−s. A one-way extension is half the added delay. The quantity measured at a wall at time t and the delay of the ray arriving home at time t can be different.

The energy ledger fixes the mechanical power. For I = |a|², the difference of incoming and outgoing powers across the moving end per unit τ is

```text
(1−v) I − (1+v) K² I = 2 K I v .
```

Take the force to be 2KI, with its continuous value at v = 0. The material law is

```text
M dv/dτ + γv + κx = 2 K I             dx/dτ = v .
```

Heat accrues at γv². The end stores Mv²/2 + κx²/2. For a retreating wall, returned power per unit receipt time is K²I. The energy returned **per unit launch time** is KI. Permitting a changed delay and leaving amplitude unchanged would create energy in this example. The dissipated work goes to unresolved internal modes. The present constitutive law gives those modes no subsequent coherent output.

The guide is an ideal one-dimensional boundary model. Extending it assumes a surrounding medium available at the end, with no independent cost per unit of new length. Permanent displacement in the purely viscous case stores history with zero static potential energy. Providing a spring puts a price on extension and changes what the line can remember. No simulation of a deforming three-dimensional material is implied.

## Two useful checks

For a massless end with no spring, define z = 2I/γ and g = d(r−s)/ds. The solution is

```text
v = 2z / (1+z+√(1+6z+z²))         K = (1−v)/(1+v)
g = (z−1+√(1+6z+z²))/2           g = z(1+K).
```

For any bundle of rays from the start through a launch label s, write E for energy incident on the wall and R for returned energy on those rays. Integration gives

```text
γ x(s) = E + R                  drag work = E − R .
```

The position here is at contact with that last ray. The [shaft ledger](WORK.md#which-time-is-being-tabulated) separately evaluates the two parts of the field in flight at a common laboratory time. For a pinned end K is exactly one. For a retracting spring K may exceed one. Recovered mechanical energy then has to be included.

## The two arms of Swell

Use the decaying antisymmetric mode of [Swell](../swell/READING.md#give-the-difference-to-a-reader) with a tap η = 3/4, unit initial amplitude and both arms initially empty. The common junction remains unchanged. Each extracted arm has

```text
a(s) = √η exp(−λs/2) (cos ms, sin ms)          λ = log(2)/π
m = 2 for the old one-crest preparation, 1 for the two-crest one.
```

Both arms have finite positive lengths. Their initial round trips are 1 and 1+π/3. With both ends pinned this adds one common unit of flight to the previous instrument. The [comparison to the earlier Rust code](pinned.csv) accounts for that common journey. This experiment replaces the two comparison arms. The ring supplying the original mode keeps its original circumference.

For this exponential input the integrated delay requires no time stepping. Set J(v) = 2/(1−v) − log(1−v²). Substitute I = γv(1+v)/(2(1−v)) into the equation for g. Since d log I/ds = −λ,

```text
d(s) = d₀ + [J(v(0))−J(v(s))]/λ .
```

At receiver age r invert r = s + d(s) separately in each arm. Before the front there is no returning field. After both fronts, the difference between powers at the two ports of a balanced combiner is

```text
P₊ − P₋ = 2 √(P₁ P₂) cos(m(s₁−s₂))       Pⱼ = Kⱼ² |a(sⱼ)|² .
```

Each power charges a separate store with Q′ = P − Q/4. Opposed drives spend Q/4 against unit torque. [Records](responses.csv) give the power differences, differences of stored energy, and net travel for each m. The `lag` column is s₁−s₂, measured at one receipt time. The two delay columns refer to the rays being received. The retained energy budget is 2η/λ for this part of the field. `pending` is the energy on launch labels later than the two labels already accounted for. It bounds further incoming energy in this non-retracting experiment. It includes energy still on the ring.

## Equal wear, different comparison

| Drag of the short and long ends | Final short path | Final long path | Lag at first overlap | One, net travel | Two, net travel |
| --- | ---: | ---: | ---: | ---: | ---: |
| Pinned | 1.00000 | 2.04720 | 1.04720 | −3.02841 | +3.02841 |
| 20, 20 | 1.65755 | 2.70475 | 0.92843 | −2.24190 | +3.18405 |
| 4, 4 | 4.00990 | 5.05710 | 0.66673 | −0.44908 | +3.30271 |
| 2, 2 | 6.62789 | 7.67508 | 0.50970 | +0.48435 | +3.15943 |
| 1, 1 | 11.36860 | 12.41580 | 0.35691 | +1.11928 | +2.79949 |

With equal drag, d₂(s)−d₁(s) = π/3 at **every common launch label**. Yet on reception,

```text
s₁ − s₂ = π/3 − [d₁(s₁)−d₁(s₂)] .
```

Both arms stretch. The difference of the two launch labels lies between zero and π/3. While it is below π/4, both m values give positive contrast. A long enough period with this sign can determine the final direction even though the later contrast turns negative for m = 2. The common-mode error cancellation one might have expected fails.

The [drag sweep](drag.csv) puts one sign change between 2.9 and 3.0. It does not establish uniqueness. The [refinements](lengths.csv) integrate for 128 time units beyond the second front. The store difference at the endpoint and the remaining energy are reported separately from numerical error. A [second program](../../tools/check_crease.rs) reconstructs both launch ages by integrating ds/dr = K directly.

The failure at drag 2 concerns a reader reporting direction only. The amounts of travel remain different. Recording them with a calibrated scale would be a different observation. The [next example](READER.md) makes the complete field of a single port identical.
