# What can outlive a bend?

[Construction 49](README.md) · [Law in Rust](../../research/aether-purl/src/flow.rs) · [Observer](../../research/aether-purl/src/lib.rs) · [History test](PROTOCOL.md)

## A uniform material can have a history

Maxwell entertained the possibility that motion could make an initially homogeneous medium heterogeneous in his article [“Ether”, 1878, p. 572](https://ether-wind.narod.ru/Maxwell_Britannica_Ether_1878/Maxwell_Britannica_Ether_1878.pdf#page=6). We borrow that question. The following line, energy, velocity coupling and operational definition of an observer are our own choices. They are dimensionless. No historical theory specifies this law, and the third motion has no assigned counterpart in nature.

In [Loom](../loom/MODEL.md) transverse motion, our light, changes the elastic force on its neighbours. Here a compressed pair of supports can also exchange energy with a second transverse motion. We choose a conservative velocity coupling because a force that can leave a trace should also be able to take energy back from the trace. The wave starts warm. It can arrive well before the first record.

## Six numbers per point

Take periodic displacements `u,v,w` on a material line. With right differences `Δ` and speeds `ρ,c` use

~~~text
x = Δu       y = Δv       r = c Δw
a = u̇ / ρ    b = v̇        p = ẇ
e = x + y²/2
E = ½ Σ (a² + b² + p² + e² + y² + r²).
~~~

The ordinary longitudinal mass is `1/ρ²`. A chord labelled i spans i−1 and i+1. Only the current motion at these three points enters its extra force.

~~~text
s_i = 2 + x_{i−1} + x_i
P_i = (p_{i+1} − p_{i−1}) / √2

F(s) = (s² / (1 + s²))⁴   for s < 0
       0                   otherwise
L    = T − V + g Σ F(s_i) P_i
f_i  = g F′(s_i) P_i
D_i  = g F′(s_i) ρ (a_{i+1} − a_{i−1}) / √2
~~~

Here s measures signed axial separation in these coordinates. The two supports can exchange their order in axial projection. Transverse separation can remain nonzero. We call s < 0 compression throughout. This is a strong geometric idealisation. The exponent makes the join smooth through seven derivatives. The gate depends on s alone. It never tests for a record or even for a double minimum.

The equations in physical velocities are

~~~text
ẋ_i = ρ (a_{i+1} − a_i)       ẏ_i = b_{i+1} − b_i
ṙ_i = c (p_{i+1} − p_i)
ȧ_i = ρ (e_i − e_{i−1} + f_{i−1} − f_{i+1})
ḃ_i = (1 + e_i) y_i − (1 + e_{i−1}) y_{i−1}
ṗ_i = c (r_i − r_{i−1}) + D_{i+1} − D_{i−1}.
~~~

One chord pushes its right support by f and its left support by −f. Their combined power is `f ṡ`. It adds `+D` to the left third velocity derivative and `−D` to the right, giving `−f ṡ`. These cancel for each chord separately. A stationary compression can exert force without delivering work. A moving one can launch a wave without ever having a second minimum.

There is no omitted energy reservoir. The term linear in velocity cancels in the energy. The third canonical momentum is `p_i + g (F(s_{i−1}) − F(s_{i+1}))/√2`. Its sum is the sum of p. Periodicity preserves the sums of all three slopes and all three scaled speeds. The time reversal used here changes the signs of a, b and r, preserving x, y and p. It includes a reflection of w. Reversing just the three physical velocities would change the contact law.

## The observer that can disappear

Hold the instantaneous geometry of the two supports fixed. Vary only the transverse height of the middle point relative to their midpoint. Its conditional potential, after a constant is dropped, is unchanged by the new coupling.

~~~text
d = (y_L + y_R)/2              z = (y_L − y_R)/2
A = s + 3d²                    B = d (x_L − x_R)
U(z) = z⁴/4 + A z²/2 + B z
v_rel = b_C − (b_L + b_R)/2.
~~~

There is a **place** when `4A³ + 27B² < 0`. With σ the middle stationary height, the **held sign** is the side of σ when `U(σ) − U(z) − v_rel²/2 > 0`. Otherwise no sign is assigned. We let the supports move throughout. This instantaneous stability test cannot guarantee another moment of holding. It implies `s < 0` whenever a place exists. Compression alone is insufficient.

This exposes a geometric price. If both bonds had to preserve their axial order, `1+x_L ≥ 0` and `1+x_R ≥ 0` would imply `s ≥ 0`. Then `A ≥ 0` for every tilt. The double minimum and the extra force would both be impossible. We keep material neighbours even when their order in projection changes. A different physical geometry could change this conclusion.

A newly held bend is our minimal observer. The local input to [a fresh process](../../research/aether-purl/src/main.rs) is

~~~text
x_L y_L r_L   x_R y_R r_R   a_L b_L p_L   a_C b_C p_C   a_R b_R p_R
~~~

Its only current outputs are the held side or zero, f and `−f ṡ`. The supports physically feel f in addition to ordinary tension and the forces of other chords. The interpretation of the component, extraction of a triple and computation of the conditional sign are supplied by us. A place does not count its age, sense a laboratory unit or keep a report after it disappears. Neither a calibrated pointer nor an autonomous judge of an earlier life has been built.

## A step of the material

A drift in u and v keeps a and b fixed. Keeping the third canonical momentum fixed gives the exact increment to p from the two neighbouring changes of F. During a third kinetic step the current p moves w and exerts the extra force. A potential kick advances all ordinary momenta from the three elastic slopes. We place two half kinetic steps around each potential kick and combine their reaction using the mean of the two third speeds.

Compose seven symmetric second-order steps with coefficients `A B C D C B A` where `D = 1 − 2(A+B+C)`. The constants in [flow.rs](../../research/aether-purl/src/flow.rs) follow [Yoshida, 1990, Table 1, solution A](https://aiichironakano.github.io/phys516/Yoshida-symplectic-PLA00.pdf#page=6). This choice leaves eight drifts and seven combined kicks. A drift changes the source wave by a pair of equal and opposite increments. The dot product with the mean p before and after that drift assigns signed work to each source, including interference. [Controls and costs](RECOIL.md)

The solver advances a fixed periodic line with a global numerical step. The ordinary survey uses 16 points, `ρ = 1/4`, `c = 1`, `g = 2` and 64 steps per unit. The [long rings](HISTORIES.md#one-entire-life) use `ρ = 1`. The materials are classical, reversible and finite. There is no thermostat, random choice, external light or reset after release on a free line. The numerical split, finite precision, orientation, connectivity and initial ensemble all remain assumptions.
