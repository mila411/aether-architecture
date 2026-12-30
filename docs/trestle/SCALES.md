# Which spring forgot?

[Notebook](README.md) · [Calibrator](../../research/aether-trestle/src/scale.rs) · [All settings](twins.csv) · [Paired traces](scale.csv)

## A stronger test than translating the room

Let H be a hand, R the engraved mark on a second moving mass and P their common foot. The instrument reads only

$$
g=H-R=x-y,\qquad x=H-P,\qquad y=R-P.
$$

Take two copies of the same free instrument with no attached lines. These are calibration experiments. Their [preparation energies](twins.csv) at equal stiffness are $1.84812\times 10^{-10}$ for rise and $3.89058\times 10^{-10}$ for fall. Neither receives the optical stroke used on the long line. Give H and R unit mass each, P mass 8, the two foot springs stiffness 1 and the link stiffness $1/8$. Use the same dry limit on the two feet of the indicators. The measured unit is $\theta=10^{-5}$.

The starting positions are identical in the two copies. Choose $x=-y$ and set the initial velocities in H, R, P order to

$$
(9u,-u,-u)\quad\text{or}\quad(u,-9u,u).
$$

Each has exactly zero momentum and kinetic energy $45u^2$. The first copy puts the relative velocity on the hand, the second on the scale. Their accelerations, friction and changed spring strains can all be real. No uniform drift can move one copy into the other.

| Preparation | Initial $x/\theta$ | $u$ | Dry limit | Source |
|---|---:|---:|---:|---|
| Rise | 0 | $17/2^{23}$ | $\theta$ | Initial motion alone |
| Fall | 1.125 | $-19/2^{23}$ | $2\theta$ | Initial motion and two opposed offsets with a strained link |

## The symmetry

Exchange H with R and reverse every displacement and velocity. This maps the entire initial state of copy 1 to copy 2. Spring forces and the dry graph respect this operation. The simultaneous contact update has a unique solution at each step. By induction the two trajectories remain related by this same operation. It fixes both $g$ and its rate, and preserves total heat at every step. Observing these quantities with arbitrarily fine precision within the model cannot break the symmetry.

In the first copy the second indicator stays fixed relative to P. While that constraint holds, conservation of momentum gives $v_P=-\dot x/10$. Reducing the hand equation gives an effective mass $9/10$, a restoring force $(9x-y)/8$ and the signed dry reaction $F_H$. With midpoint strains, the required dry force on R is

$$
F_R=-\frac{10}{9}y-\frac{1}{9}F_H .
$$

The coefficient of $x$ cancels for this link stiffness. In rise the required magnitude is at most $\theta/9$. In fall it is at most $(1.25+2/9)\theta$. Both lie inside the supplied limits. Thus the constraint is admissible throughout. Its mirror holds the hand fixed to the foot in the second copy. The independent reader can integrate a single relative coordinate to check the two measured trajectories.

## A hand that still carries the original strain

At four time steps per section in fall, the two gauges start at 2.25 marks, go blank on tick 175 and end at the same 0.68786. Both underlying hands started at 1.125 relative to the foot. The hand spring in copy 1 goes blank on tick **15**, a full 160 ticks before the two matching gap readings go blank.

| Quantity at the end, in marks | Hand moved relative to P | Ruler moved relative to P |
|---|---:|---:|
| Hand spring $x$ | −0.43714 | **1.12500** |
| Scale spring $y$ | −1.12500 | 0.43714 |
| Reading $x-y$ | 0.68786 | 0.68786 |

In the second copy the entire original hand offset survives the apparent loss. The hand can still move in the laboratory with its foot. An instrument able to read $x$ as well as $g$ distinguishes the copies locally, without access to an external origin. This extra reading is a diagnostic of the model. No independent physical detector for it is included.

## Can the apparent past be born this way too?

Start both hands and both scales unstrained. On the same mesh a mark appears on 174, reaches 1.12662 and vanishes on 504. Both copies finish at 0.65197. In one copy the hand spring has never changed length. It has acquired and lost a readable past entirely through motion of its ruler.

## Breaking the equality

Keep the very same initial positions and velocities in both copies and multiply only the stiffness of R by the table factor. At 1.05 the two rise histories have 38 different three-state readings. The loaded pair has two. At 1.001 the rise displacements are already unequal at the first update but the three-state recordings still agree through the six-unit run. Equality of coarse histories can survive the loss of exact symmetry. A discrepancy between a sign and a spring length depends on which degree of freedom was available to the reader.

Both launches have zero total momentum even with unequal stiffness. Equality of the gap records follows from the exchange symmetry. The connected apparatus admits a different test.

## The same light on a connected apparatus

The exchange argument uses a deliberately loaded instrument. Can a zero reading hide different outcomes when both indicators start unstrained **and** at rest?

Start with [the circuit with a free direct terminal](TRANSFER.md). Give C three equal masses $1/32$, two foot springs of stiffness $1/16$, the existing link of stiffness $1/8$, and equal dry limits $0.75\theta$ in force units. Use the same strike and the same two disconnection times as before. The first incident direct wave arrives long after that terminal has released. Up to release the entire C triple is stationary.

From release onward the support drives P. H and R have identical equations and no other input. Exchanging H and R preserves this initial state and every possible future foot input. Uniqueness of the update forces $x=y$ at each tick. Thus $g$ and its rate remain identically zero even if the support still carries motion. This symmetry applies to any incident support wave on that contact, including later echoes.

The [zero display](index.html#zero) uses the actual emissions from the first retreat of B. Each copy sees the same load at B during emission. Vary what is allowed through to C.

| Case at nominal resolution | C hand enters | First blank afterwards | Hand after settling, marks | Sufficient test first sampled at time |
|---|---:|---:|---:|---|
| `level_omit` | never | — | −0.49790 | 896, joint velocity box |
| `level_cut` | 2788 | 2884 | −0.24715 | 2112, joint velocity box |
| `level_only` | 2799 | never | −1.37302 | 64, continued collection |
| `level_split` | never | — | 0 | Unexcited component from the start |

The entire wave can give a **smaller** surviving strain than the isolated retreat. The gap has the same zero history for a mark that never existed, one that disappeared, and one that persisted. All seven meshes have the same three outcomes, including a single entry and loss on the unfiltered route. See [first arrival](hidden.csv), [all later tests](common.csv) and [conditions on the future](MECHANISM.md#what-can-be-known-about-later-waves). A blank does not require zero strain.

Raise only the ruler mass by 5% (`tilt_cut`). The gap now reaches 0.11790 marks in magnitude through time 64. Every sampled gap sign stays blank. The measured trajectories are different even though the threshold still hides the motion. The four `tilt_cut` rows retain an open future at their horizon.

### Leave every remaining joint attached

`level` uses the same equal receiver. Remove the direct line from the beginning and leave the primary intact. There is one optical preparation and no filter, pulse schedule or removal after the launch. All four histories have the same gap and gap rate, exactly zero.

| Optical preparation | First hand mark | First loss | Entries through time 512 | Final hand spring in marks |
|---|---:|---:|---:|---:|
| `late` | none | — | 0 | −0.26688 |
| `bare` | 2788 | none | 1 | −1.78346 |
| `once` | 2739 | 3110 | 47 | +0.27799 |
| `live` | 2739 | 3110 | 47 | +0.27798 |

At nominal resolution the last marked tick for `live` and `once` is 48,126. The C dry-force bound passes by time 320. In `live` the entry count ranges from 36 to 54 across the tested meshes. Even the sign of the small residual displacement changes. The measured repetition count is resolution sensitive. The outcome for both strong launches is blank in the seven tests. The **symmetry** of the two indicators does not require numerical convergence of the number of entries. With unequal masses (`tilt`), the nominal `live` run reaches a gap magnitude above five marks. [Survey of equal pairs](pairs.csv)

## Changing the room around a hand

For the original `cut` instrument add the same transverse velocity $U$ to every mass and $U/2$ to each component in both directions on every span. Spring extensions, relative velocities and slip speeds stay unchanged. The free reflection and the two equal joins also preserve the shift. The absolute displacement of each mass changes by $U t$. The added initial momentum and energy belong to the new preparation.

Set $U$ to cancel either the hand travel or the foot travel between the peak and the first blank. This cancels the net travel over the interval. Neither trajectory needs to be stationary between those two instants. A third setting uses $1/4096$. In [21 comparisons](boost.csv) no sign of either local reading changed through time 64. The maximum difference in a relative extension was below $9.8\times10^{-18}$.

This experiment moves the supporting medium along with the apparatus. It tests a common transverse boost of the supplied equations. It leaves the longitudinal lattice, wave speed, laboratory releases and time step intact. A test for a privileged rest frame of the entire optical medium would require varying that relative motion as well.
