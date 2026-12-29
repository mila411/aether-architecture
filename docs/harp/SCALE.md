# How far did the same work move the load?

[Harp protocol](PROTOCOL.md) · [Receiver law](../../research/aether-harp/src/receiver.rs) · [Absorbed light](PORT.md) · [Paired runs](scale.csv) · [Lamp readings](carriage.csv) · [Rust](../../research/aether-harp/examples/harp_scale.rs)

At the 71st change in its own motion the lamp could establish that the central pair had received energy. Three receivers still fitted the reading. Two had moved at least 0.04. At the 109th change the lamp could establish that the pair had moved that far. **The same three receivers still fitted the reading.**

This is the free pair on the open road under the calibration called `wide`. The laboratory followed the experiment to time 32. The lamp had no clock. It could count changes of its axial momentum and spin.

## The first attempt failed

Keep the direction of the gear fixed. Illuminate the apparatus once with energy $1/4$. Use two arms of length 10, guide masses of 16, open entrances, a 1% tap and $n=64$ sites per unit. Ask whether the relative displacement $q$ of the left central pair at strip site $n-1$ has **ever** reached $+0.04$. The threshold stays fixed in the laboratory's length units. Each section follows a step of duration $1/n$.

We tried multiplying the reduced mass density $\mu$ by four and the gear $g$ by two. The displacement halved. Both free pairs still crossed before the third return reached the lamp at section 1458. The planned counterexample had failed by the cut at time 24.

Two follow-ups were chosen after seeing those crossings. We examined the same runs at time 22 and applied the transformation a second time to make a third receiver.

| Free receiver | $(\mu,g)$ | Largest $q$ by 22 | Largest $q$ by 24 | First crossing through time 32 |
| --- | --- | --- | --- | --- |
| `forward` | $(1,1)$ | 0.070858 | 0.122901 | Section 1333 |
| `scaled` | $(4,2)$ | 0.035429 | 0.061450 | Section 1431 |
| `quarter` | $(16,4)$ | 0.017714 | 0.030725 | Section 1843 |

At 22 only the first had crossed. The lamp had undergone 70 changes. At 24 the second and third gave opposite answers to the distance question despite an identical history of the lamp. Each receiver held $7.9358723\times10^{-5}$ units of energy across the strip. Even taking the absolute value of $q$ leaves this ambiguity.

The harmonic pair gives a counterexample in a single scaling at the original cut. With $\omega=\pi/4$ the two maxima are 0.047492 and 0.023746. The first crosses at section 1386 and ends at 0.013531. A final photograph would miss the crossing.

## A change of scale invisible at the skin

Compare receivers A and B at the same skin speed difference $u$. Choose $r>0$ and set

$$
\mu_B=r^2\mu_A,\quad g_B=r g_A,\quad
q_B=q_A/r,\quad p_B=r p_A,\quad V_B(s)=V_A(rs).
$$

Here $p$ is relative momentum per unit length. The free pair has $V=0$. For the harmonic potential $V(q)=\mu\omega^2 q^2/2$, keep $\omega$ fixed. For the two wells,

$$
V(q)=\frac{\mu\omega^2}{8d^2}(q^2-d^2)^2,
$$

also set $d_B=d_A/r$. Both start in their negative minimum. The tests use $d_A=0.01$ and $\omega=1$. The barrier height stays fixed.

In [one contact](../../research/aether-harp/src/receiver.rs) of duration $h$, the gain $a$ is proportional to $g$ at fixed $u$ and yield speed. Let $D_V$ denote the divided difference of $V$ at $q,q'$, extended by the derivative at equality. The update is

$$
v=\frac{p+p'}{2\mu},\qquad q'=q+hv,\qquad
j=hav,\qquad p'=p+h\left[a(u-j)-D_V(q,q')\right].
$$

Under the transformation, $a_B=r a_A$, $v_B=v_A/r$ and $D_{V_B}(q_B,q'_B)=rD_{V_A}(q_A,q'_A)$. Substitution gives $j_B=j_A$, $q'_B=q'_A/r$ and $p'_B=r p'_A$. The [root condition](CONE.md#the-replacement-test) ensures a unique solution in the admitted range. Both the stored density $p^2/(2\mu)+V(q)$ and the energy exchanged with a cell $h j(u-j)$ are invariant.

Start with the same light, skins, guides and lamp. Every strip site gives the same reaction to its skins. Equal skin motions give the same optical update and the same next input to the strip. Induction preserves the relation throughout the discrete evolution in exact arithmetic. The external threshold stays at 0.04 in both worlds. Its value relative to the pair's excursion has changed.

## What matched on the machine

The [paired table](scale.csv) contains four positive scale comparisons on each of 13 road and cut settings, including the two successive free scalings. Over **81,408 paired sections** all eight first-difference columns stayed zero. The measured maxima of the scaling errors in $q,p$ and the differences in impulse, work and energy density were zero at every tested site. The mesh controls used $n=56$ and $72$ alongside $64$. The separate 13 free gear reversals gave the [direction ambiguity](PORT.md#why-the-direction-stays-hidden).

The bit comparisons cover both travelling characteristics of both skins, optical inventories and momenta, guide states, sampled port fluxes, the returned plane and its total, lamp motion and energy accounts. Equality of the private optical cells follows from identical initial fields and identical deterministic updates. The audit directly compares the exposed quantities. The exact arithmetic argument allows general positive $r$. The numerical tests used powers of two, which preserve binary scaling within the normal range.

Equality between copies can coexist with error in each copy. The [laboratory](../../research/aether-harp/src/lab.rs) audited every section. Over all 130 comparisons the largest absolute total energy and momentum component errors were below $2.9\times10^{-16}$. The largest receiver work balance error was below $7.4\times10^{-17}$.

## What the lamp can establish

The [optical reader](PORT.md) used one absorbed energy per illuminated plane. Here the laboratory replays only the lamp's motion. It retains the initial values of axial momentum $P$ and spin $S$. It presents $(P-P_0,S-S_0)$ whenever the displayed pair changes. The reader sees the order of those changes. Section numbers, elapsed time, silent intervals and the optical field stay in the laboratory.

For each new pair, compare the prefix with each candidate's own sequence of changes. A mismatch eliminates the candidate. A matching prefix that runs out at a numerical cut remains possible and blocks a decision. A statement becomes justified when every surviving candidate has matched that many changes and the statement already holds at its own corresponding section. This is an inference from calibrated trajectories. The [time needed to carry a reaction](PORT.md#the-first-word-that-differs) can exceed the time needed to make that inference.

The five aligned instruments here include the two-well load. This adds one candidate to the aligned family in the optical experiment. The other four are a disconnected free pair, free gears $1/4$ and $1$, and the harmonic pair. The table follows `forward` on the open road with unrounded readings through time 24.

| Family | Calibration supplied | Compatible at the cut | What change 71 establishes |
| --- | --- | --- | --- |
| `aligned` | Five instruments with known scale | Forward | Energy in the strip and at the centre, both distance tests |
| `signed` | Also allow free gear $-1$ | Forward, reverse | Both energy tests and $\lvert q\rvert\ge0.04$ sometime in the past |
| `scaled` | Add the three doubled gears with quadrupled masses to the aligned family | Forward, scaled | Both energy tests and both distance tests |
| `wide` | Also allow the quarter excursion | Forward, scaled, quarter | Both energy tests |
| `uncertain` | Five aligned loads on five specified roads | Forward on the open road | Both energy tests and both distance tests |

The five roads vary the dose alone to 0.24 or 0.26, the tap alone to 0.009 or 0.011, or neither. This last comparison still assumes a finite list of 25 preparations. The reader also assumes the update law, initial receiver states, grid and display convention. The laboratory supplies the candidate histories and their crossing dates for this comparison. Arbitrary illumination, unknown initial motion and noise lie outside the test.

At time 32 the `wide` reader has seen 148 changes. The quarter excursion first crossed at 1843. At change 109, section 1975, all three surviving free receivers had crossed. The uncertainty about the gear remained intact.

### Rounding and the price of a reading

For `open/forward` with aligned calibration, raw binary64 and rounding each displayed coordinate to 14 or 12 decimal places all yield the first positive distance decision at change 71, section 1458. At ten places the decision moves to change 73 at 1460. At eight it moves to change 74 at 1463. Six places leave 101 changes and three candidates, including the disconnected receiver. Even the energy question stays open.

A difference can also disappear in the lamp's own arithmetic. Compare the forward and disconnected loads on the `half` road, where the lamp takes 50% of each return. The received planes and their totals first differ at section 1458. The stored axial momentum and spin first differ at 1459. The forward pair took energy at the centre but reached only 0.01073 by time 24.

The tap also changes the motion being measured. With the tap sealed, the forward pair crosses at 1330 and the lamp gives no reading. Taking 1% delays the crossing to 1333 and lowers the energy held by the strip at 24 from $8.488\times10^{-5}$ to $7.936\times10^{-5}$. Taking the whole return leaves every receiver pair at rest through the cut. On the narrow road the lamp changes 34 times, the last circulating light disappears at 641 and the pair crosses at 1190. The light updates have no emission term at zero field. Waiting longer cannot supply a further reading there.

## Reading the archive

* In [scale.csv](scale.csv), divide section numbers and `cut` by `n` to get time. Columns ending in `_a` and `_b` describe the two runs. `factor` gives $r$ in $q_A=rq_B$. Zero marks ordinary controls with scaling errors set to $-1$. `blind` closes the tap on a copy of the forward run. The eight columns from `skin_diff` through `energy_diff` give first differences. Later columns report maxima. `left_in` and `left_out` include the cell width. The strip columns sum deposits and refunds over the whole receiver.
* In both tables `strip` and `centre` give the first positive stored energy anywhere in the strip and at its left central site. `positive` and `either` give first crossings of $q\ge0.04$ and $\lvert q\rvert\ge0.04$ there. A zero event index means no event observed through the cut.
* The 486 rows of [carriage.csv](carriage.csv) reuse the same preparations. `changes` counts displayed changes after rounding. `_word` counts changes up to the first justified statement. `_section` gives its laboratory date. `compatible` lists candidates remaining at the cut. A zero decision leaves the question open.

From the repository root, run the short free-pair test or repeat the full comparison in a fresh directory.

~~~sh
cargo test --release --offline --locked -j 1 -p aether-harp --example harp_scale
out=$(mktemp -d)
cargo run --release --offline --locked -j 1 -p aether-harp --example harp_scale -- "$out/scale"
~~~
