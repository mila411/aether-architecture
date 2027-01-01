# The warm chamber

[Cradle](README.md) · [Preliminary tests](PROTOCOL.md) · [Rust](../../research/aether-cradle/src/lib.rs)

## A question borrowed from the nineteenth century

On [page 572 of *Ether*](https://ether-wind.narod.ru/Maxwell_Britannica_Ether_1878/Maxwell_Britannica_Ether_1878.pdf#page=6), Maxwell considers how the breaking up of molecular groupings could carry regular vibration into thermal agitation. What would become of a receipt if its bearer were already part of that agitation?

Here the medium has one transverse displacement per site and a finite number of internal oscillations. A pulse in that line is our light. These choices belong to the experiment. The chamber contains no molecular regrouping law. [Ford, Kac and Mazur](https://doi.org/10.1063/1.1704304) study how coupled oscillators can represent a bath in an appropriate limit. We keep every oscillator and every end reflection. No Brownian limit, equipartition along one orbit or approach to equilibrium is assumed.

## The hardware change comes first

~~~text
     A — o — o — o — B — o — o — o — C       nine transverse sites
     |   |   |   |   |   |   |   |   |
    72   1   1   1  72   1   1   1  72       internal masses in each column

     B carries a mass L on a unit spring. Its extension is X = L − B.

                 X                    X
                 | 4                  | 4
                 U · · · midpoint · · V
                            |
                         [ 1/2 ]               fitted chamber only
                            F
~~~

[Murmur](../murmur/OPERATION.md) left two cold bodies on open guides. In the intact like trial the first contacts were at ticks 1,444 and 1,526. The two bodies carried away 0.021127 and 0.091650 units by time 256. The [replay](previous.csv) repeats this control at three resolutions. A free position arbitrarily far down a guide admits no uniform probability distribution. We change the hardware and repeat the cold test before warming the receivers.

The replacement bodies U and V each have mass one and a two-sided attachment. Each can push first. Each can get its energy back. The two positions are measured relative to a **fixed** bench. The strain in link `i` is `y_i − λ_i X`, where `λ` is normally one. Moving B, L or a receiver changes the force on the others. This is a three-body coupling through relative extension. Temperature characterizes the preparation. There is no thermal variable to update at a site.

| Part | Mass | Potential energy |
|---|---:|---|
| B | 8 | `B²/2` against the bench |
| Remaining eight road sites | 1 each | `k(q_child − q_parent)²/2`, parent toward B, `k = 8, 4, 4, 8` from B out on either side |
| First mass of each column, then its descendants | 1/4 each | `2(q_child − q_parent)²`, first parent on the road |
| L | 1 | `X²/2` |
| U and V | 1 each | `k_i (y_i − λ_i X)²/2`, normally `k_i = 4` |
| Optional F | 1 | `κ(z − a y_U − (1−a)y_V)²/2`, normally `a = 1/2` |

There are 234 masses in the basic chamber and 235 with F. The 222 column masses move in **both**. Units are dimensionless. The bench fixes an origin and can take momentum. The conservation test is for the energy of the listed degrees of freedom. The line is a designed system with prescribed geometry and rates.

## One local move

Write each spring extension multiplied by `√k` as `s`, each velocity multiplied by `√m` as `p`. Store adjacent pairs `s_i, p_i` in road order (0–8), then L, U, V, optional F and the nine columns in order. At B, `s_B = B`. The change of coordinates is invertible. Total energy is half the squared Euclidean norm.

For a unit direction in the scaled velocity space, let `g` be the negative derivative of the incident spring coordinates along the corresponding displacement. Put `ω = ||g||`. During that move only the projected momentum `P` and the projected strain `S = g·s/ω` turn.

~~~text
P' = P cos(ωh) + S sin(ωh)
S' = S cos(ωh) − P sin(ωh)
~~~

All other components are carried along unchanged in this basis. The solver uses `−2 sin²(ωh/2)` for `cos(ωh)−1`. A star move is an exact local evolution with the other positions held. The complete composition is the **specified discrete law**. Its relation to simultaneous motion of all masses is a numerical approximation.

One tick of duration `h` is palindromic. Normally `h = 1/32`.

1. Move the receiver side for half a tick.
2. Move the even road and column sites for half a tick, the odd sites for a whole tick and the even sites for half a tick. B is even, L odd. Adjacent sites have opposite colours. Swapping exchanges the two colours throughout this step.
3. Repeat the receiver half tick.

Without F, U and V can move independently in their half tick. With F present, one half tick consists of F for `h/4`, the normalized difference of U and V for `h/4`, their normalized sum for `h/2`, their difference for `h/4` and F for `h/4`. This keeps the interchange symmetry of equal supports. Reversing all speeds, evolving the same number of ticks and reversing again inverts a fixed schedule. To invert a changing schedule also reverse its order.

## What we book as work

Let `P` now denote the projection onto the receiver coordinates. In the basic chamber these are the two link strains and two speeds. With F present its link and speed join them. At the boundary of this set,

~~~text
W[a,b] = E_R(b) − E_R(a),     E_R = ||P x||²/2
~~~

Positive work goes from the central port to the receiver side. For a submove changing `X` by `d` with receiver positions fixed, put `F₀ = Σ λ_i k_i(y_i − λ_i X)` and `K = Σ λ_i² k_i`. Integrating the force gives

~~~text
payment = −F₀ d + K d²/2
F₁      =  F₀ − K d
~~~

The program also computes that payment independently as the change in the two link energies. Sum positive and negative **submove totals** separately. The gross columns depend on the split. Their difference telescopes. Motion within the receiver side redistributes energy without crossing this cut. At the next cut, F and its spring gain or return energy as their support moves. The two entries per receiver in [path.csv](path.csv) let a reader move the cut again, excluding the attachment and looking at kinetic energy alone.

In [seed 0](accounts.csv), like light at time 10 gives +0.020362 including the springs, while the two kinetic energies change by −0.023705 in total. Adding +0.044068 in the attachments resolves the apparent disagreement to rounding. By 128 the port has delivered 31.508129 and received 31.373556 back. The net is +0.134574.

A mechanical account needs a declared boundary. [Jarzynski on strong coupling](https://journals.aps.org/prx/abstract/10.1103/PhysRevX.7.011008) gives a wider thermodynamic context. Here the term *work* always refers to this mechanical transfer. No cycle, external extraction, information erasure cost or net work from a single equilibrium reservoir has been established.

[Equilibrium and writing](EQUILIBRIUM.md) · [Reading the cut from inside](SIGHT.md) · [When a spring changes stiffness](MIXING.md)
