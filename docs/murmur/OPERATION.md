# Two masses waiting in the dark

[Murmur](README.md) · [Departure](index.html#output) · [Change the hardware](index.html#depth) · [Rearm](index.html#reset) · [Contact law](../../research/aether-murmur/src/output.rs)

A spring can cross a line on a graph without leaving an object on the other side. Make the next crossing push something.

## What survived the first attempt

We started with [a unit mark](PROTOCOL.md) on the load. A **single** ten-unit writer reaches 1.147258 in magnitude by 256. Even after clearing at 32 it reaches 1.015003. At unit clearance it moves both output masses in the intact trial. That is a failed test for a pair.

[After the first trace](SETTING.md) we chose a gap of 1.5 and a one-unit mass at either end. The device has a restricted use. With the given cold chamber and the alphabet of two ten-unit end kicks, a like pair can send out two travelling bodies after the central motion goes quiet. An opposite pair, either missing end and an empty launch send out none in the 256-unit trial. Negating both writers swaps the two departures. The medium performs the delay, comparison and displacement. It contains no instruction to wait for quiet and no record of the input alphabet.

There is a second use after a cut. Under [the precise preparation conditions](BOUND.md), at least one motion reports the **present relative signs of two internal columns**, even if the seven others have unknown signs. The mechanism can act on a relation that the thermal totals and directional powers omit. Those signs need not be the signs once written.

## What a stroke costs

Let $X$ be the ordinary load extension relative to B. For each $\sigma\in\{-1,+1\}$ let $q_\sigma$ denote distance outwards along a guide. At installation $q_\sigma=1.5$, $\dot q_\sigma=0$. The spring of stiffness $k=4$ acts only in compression $d_\sigma=\sigma X-q_\sigma>0$. The code rejects preloaded initial conditions. At all times the energy is

$$
E_{\rm chamber}+
\sum_{\sigma}\left(\tfrac12 m\dot q_\sigma^2+\tfrac12 k[d_\sigma]_+^2\right),\qquad m=1.
$$

The load and B feel opposite forces. A freely travelling receiver can only accelerate outwards. The geometry of the guides and the fixed reference are supplied. We carry the energy of both masses even when neither can be reached again.

Use the secant of $V(d)=k[d]_+^2/2$ between the old and proposed compressions. For equal endpoints use $V'(d)$. This force times the change in compression gives the spring's change in energy, including when just one endpoint is in contact. During a local turn the extra constant force $f$ changes that mass's displacement by $(1-\cos\alpha) f/K$ and its scaled speed by $\sin\alpha\, f/\sqrt K$. Charge **every** incident spring for that displacement. A unique scalar root gives the consistent compression. The net force in the relative coordinate is nonincreasing. The free trial and one force correction bracket the root. The [independent replay](../../tools/murmur/replay.rs) uses unscaled elongations, velocities and fixed-point iteration instead.

Advance each receiver by half a step on either side of the chamber update. Solve the same secant law with midpoint displacement $h(v+v')/2$. A contact date is the first tick containing positive compression at a completed substep. There is no interpolation of continuous collision time. The kinetic energy reported at the end is separate from the contact date.

A body with positive velocity is certainly beyond reach when

$$
q_\sigma>\sqrt{2(E_{\rm chamber}+E_{\rm contact})/k_{\rm load}} .
$$

Even moving every remaining unit into the load spring cannot reach it. Receiver kinetic energy cannot decrease. This criterion is sufficient and can be late. In the main table we test it every eighth of a unit.

## First departures

[Measurements](output.csv) · [Trajectories](flight.csv) · [Signs after the cut](phases.csv)

| Launch | First − | First + | Kinetic − | Kinetic + |
|---|---:|---:|---:|---:|
| Like, intact | 45.125 | 47.6875 | 0.02112746 | 0.09164958 |
| Both negative, intact | 47.6875 | 45.125 | 0.09164958 | 0.02112746 |
| Opposite or either end alone at ten | — | — | 0 | 0 |
| A alone at twenty | 178.125 | — | 0.01061091 | 0 |
| Like, cleared at 32 | 13.09375 | 15.625 | 0.03067709 | 0.11485898 |
| A alone at twenty, cleared at 32 | — | — | 0 | 0 |

Intact rows run to 256. A cleared experiment starts its clock at the cut and runs another 128. Dashes mean no contact in that window. In the intact like case the load first marks at 5.125, falls quiet by 35.6875 and marks again at 42.03125. The gap is still empty. The first mass leaves on a later swing. The positive mass clears at 59.375 and the negative one at 68.875. In the cleared case the corresponding dates are 26 and 32.625.

A lone writer given the whole budget defeats an interpretation of **one** touch as coincidence. A [suitably chosen unwritten chamber](EQUILIBRIUM.md) defeats the inference from **two**. The spring could be a local actuator for a relation under fixed preparations. A second departure cannot certify a second request, a unique sender, or a retry that was due.

## What changed the answer?

- **Thermal signs.** Among 512 column flips of the cleared like state, 242 move both masses, 14 move only one and 256 touch neither. For opposite ends the counts are 256, 0 and 256. In each family negating only A exchanges active and silent. The smallest observed nonzero total kinetic works are 0.003194 and 0.117860. The [all-time argument](BOUND.md) concerns first contact alone.
- **Clearance.** At 1 the positive mass moves first in the like trial. At 1.5 the negative moves first. At 1.75 the positive is first again. At 2.5 neither moves by 256. A threshold selects a part of the motion.
- **One reflecting boundary.** Hold A and B at depth 72. At C = 64, like writers miss both and opposite writers launch the negative mass at 45.0625. At C = 80, opposite writers launch the positive one at 49.09375. This breaks the mirror cancellation. The aperture can appear to change its mind about the same two writers.
- **All three boundaries.** At depth 576 no contact occurs by 256. At 2,304 and 3,072 the intact like load peaks at 1.487704 through 64 in both. The deep ends cannot yet explain a returning wave. Adjacent even half passes at a step boundary do not communicate between distinct even masses. In 2,048 ticks a disturbance has at most 4,097 alternating passes. A round trip through 2,304 initially cold links needs more. The standard delayed stroke depends on a finite bath.
- **Zero long branches.** With A, B and C at zero depth the six small branches still exist. The like launch touches + at 5.375 and − at 8.15625. Remove all nine branches (`bare`) and the contacts come at 5.21875 and 7.75. The initial light can pay directly in both trials. Two departures on their own cannot identify the source of the energy.
- **One mass.** Raising the right writer mass from 1 to 1.1 advances the first negative contact to 8.84375. Lowering the receiver mass to 0.5 leaves the first contact tick unchanged but moves the second from 1,526 to 1,527. The receivers can affect the next stroke.

## Change the time grid

First **negative** contact in the intact like apparatus and total kinetic work by 256. Both orderings keep each local energy account. At eight steps per unit they disagree about which swing does the work.

| Steps per unit | B half first | B full in middle | Work, first order | Work, other order |
|---:|---:|---:|---:|---:|
| 8 | 8.875 | 44.875 | 0.157380 | 0.099067 |
| 16 | 45.0625 | 45.0625 | 0.115900 | 0.108851 |
| 32 | 45.125 | 45.125 | 0.112777 | 0.110990 |
| 64 | 45.140625 | 45.140625 | 0.111948 | 0.111509 |
| 128 | 45.148438 | 45.148438 | 0.111766 | 0.111652 |
| 256 | 45.148438 | 45.148438 | 0.111713 | 0.111684 |
| 512 | 45.146484 | 45.146484 | 0.111699 | 0.111692 |

At 512 the positive contact is at 47.708984 for either order. In the post-cut free experiment, rebuilding at 256 moves the first two unit marks from 8 and 10 to 8.015625 and 9.996094. See [the histories](history.csv). Small energy error alone cannot validate a contact date.

## Charge the next use

The autonomous device has **one pair** of sliders. To ask about use over 2,048 units a separate bench can offer cold replacements. At a scheduled inspection with nonzero kinetic output require every moving mass to be beyond reach and the load to lie within the initial gap. Otherwise leave the apparatus alone. No inspection exchanges anything at the last date. Only the sliders change. Their exported kinetic energy stays on the ledger.

| Inspection interval | Replacements | Refused | Idle | Retired plus installed kinetic energy |
|---|---:|---:|---:|---:|
| Never | 0 | 0 | 0 | 0.112777 |
| 32 | 4 | 56 | 3 | 0.597339 |
| 64 | 12 | 18 | 1 | 0.729764 |
| 128 | 11 | 2 | 2 | 0.824817 |
| 256 | 6 | 1 | 0 | 0.532333 |
| 512 | 3 | 0 | 0 | 0.223739 |

These runs start with the intact like pair at 32 steps per unit. At interval 128 the total comprises 0.784256 retired and 0.040561 still installed. At 64 and 128 steps per unit the total drops to 0.690711 and 0.677439 with eight replacements each. Long-run yield is phase sensitive. [Every inspection](reset.csv) · [All policies and preparations](cost.csv)

The clock, judgement of safe distance, supply of cold receivers and removal machinery belong to the laboratory. We do not charge a thermodynamic price for manufacturing that supply or resetting the bench. Reuse draws on the original finite motion and the prepared apparatus. There is no closed work-producing cycle here.
