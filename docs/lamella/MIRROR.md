# A difference without a name

[Lamella](README.md) · [Compare the worlds](index.html#mirror) · [Every count](mirror.csv) · [Experiment](../../research/aether-lamella/examples/lamella_mirror.rs) · [Wiring](BRIDGE.md)

## What the receiver has

Only relative position $y$, relative speed $v$ and elastic strain $e_r$ evolve in the receiving pair. Its pad offset is $p_r=y-e_r$. The two incident components $u_0,u_1$ live on different strands. The pair is driven by their **difference**. Giving it either incoming component as an extra record would be a second observation.

The following are comparisons of complete sampled histories through time 32. There are five instruments on seven meshes, or 2,600,960 updates per comparison. The comparisons use numerical equality of finite Rust `f64` values with no tolerance. Positive and negative zero compare equal.

| Two preparations | Steps with unequal ordered inputs | Unequal differential drive | Unequal receiver state | Unequal cost | Unequal ordered hand bands |
|---|---:|---:|---:|---:|---:|
| Mixed and its mirror | 1,734,820 | 0 | 0 | 0 | 97,876 |
| Three equal strikes and no strikes | 1,734,820 | 0 | 0 | 0 | 97,911 |
| Mixed and reversed wiring alone | 434,339 | 434,339 | 434,339 | 0 | 76,712 |
| Three equal strikes, one arm lengthened in one copy | 1,734,820 | 1,734,820 | 1,734,820 | 1,734,820 | 79,704 |

The cost column compares work, viscous loss, plastic heat and integration loss at the receiving pair on each step. Comparing only cumulative work would discard still more information.

## A nonzero record with two owners

Reverse the ring connections and reverse **all three** launch velocities. This operation exchanges stations 0 and 1 and negates their motion. The incidence transforms as
$$
(u_0,u_1)\longmapsto(-u_1,-u_0).
$$
Its difference is unchanged. The symmetric jaw, spring and slider laws reverse sign. The differential pair keeps its motion. Its replies transform by the same exchange and sign change, so each subsequent delay cell has a consistent partner. Starting with empty lines gives the induction step. This is a symmetry of the chosen circuit.

In `soft` at $q=16$ the separate inputs differ on 21,872 of 32,768 steps. The receiver records a peak plastic offset of 0.154837 marks in each world. The original negative mark returns to hand 1 in the first world. A positive mark returns to hand 0 in the second, on the same update 27,549. Even the complete internal motion of the receiving pair fails to assign a unique name and sign. A calibrated observer who also knows the launch direction and wiring can exclude the mirror.

Exchange the connections **alone**. The pad reverses its sign while the cost is unchanged. With known orientation and a restricted set of preparations, this is a working mechanical comparator. It can transmit a difference at the expense of the phenomenon being compared.

## Silence, and the price of equal paths

In `soft` at $q=16$, three equal strikes cause both hands to recover. Without any strikes neither ever carries a mark. Both receiver histories are identically zero. Silence cannot certify either absence of motion or agreement about a past.

Give three equal strikes again. Add $1/64$ time unit to one measuring arm. The receiver takes work at 10,897 and writes at 10,950, long before the nominal 27,265 return from a different station could arrive. The reading sends a real asymmetry back into the apparatus. The actual two support inputs now differ at 27,297.

In the [detailed controls](events.csv), all 15 equal histories with matched paths write nothing. All 30 one-sided changes write before the first unequal support input. Lengthening arm 0 writes positive first, lengthening arm 1 negative. Only the geometry changed. An internal comparator that assumes its calibration survived has no way here to test that assumption for free.

[The two signs of backreaction](REACTION.md) · [All failures and material choices](SEARCH.md)
