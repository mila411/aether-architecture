# Which memory returned?

[Stylus](README.md) · [Replay the hand](index.html#recoil) · [Energy and direction](index.html#work) · [Source](../../research/aether-stylus/src/twins.rs)

## A subtraction that waits to touch

Take [Trestle's loaded pair](../trestle/SCALES.md). In the following calculations positions are in marks, forces in $\theta$, and energy in $\theta^2$. The hand and the ruler each have mass 1. The old foot has mass 8. Their springs have stiffness 1 with a link of stiffness $1/8$. Each original dry force limit is 2. Both copies start at $(x,y)=(9/8,-9/8)$. With $u=-19/2^{23}$ in **raw** velocity units the triples $(v_H,v_R,v_P)$ are $(9u,-u,-u)$ and $(u,-9u,u)$. Total momentum vanishes. Cut D from P at equal speed. Every result below uses $q=4$ unless stated otherwise.

For `listen` the hand tap has offset 1.125. The new spring and the jaw start unloaded. The hand strain becomes blank in copy A at tick 15. Copy B keeps its hand mark while its ruler moves. Both gaps become blank at 175. The first contact occurs at 189. Through 188 the original motions agree with the old apparatus. The stop opens at 271. The new reader first marks at 461.

| State at rest | A, hand initially moving relative to foot | B, ruler initially moving relative to foot |
|---|---:|---:|
| Hand $x$ | −0.393187 | +1.125000 |
| Gap $g$ | +0.731813 | +0.687861 |
| Reader $d$ | −1.857759 | 0 |

There is a price even for this late comparison. Every three-valued gap sample still agrees with its old counterpart. The continuous-valued gaps of the new pair differ by up to **0.043952 marks**. See [both copies](twins.csv), [disturbance](comparison.csv) and [all preparations](fixtures.csv).

Exchange the hand and ruler taps and the positive reading appears on B. Reverse motions, strains and mounting and the negative sign on A reverses. Centre this particular tap, or set its offset to zero on the hand, and neither reader marks. In `drift free` the reader moves by inertia alone. It ends at +1.39965 and −1.39965 even though the jaw stiffness is zero. The distinction requires a calibrated instrument.

## The second contact

Use identical masses in both copies. At the first step with zero compression after a contact, disable the stop on one copy. There is no change of speed, momentum, stored energy or dry state. The reader remains attached to the foot. No program in the ordinary copy watches for this event.

| Preparation | First blank $x$ | Touch / release / retouch | First recovered quantity after release | Hand and gap at rest | Hand and gap at rest with stop left open |
|---|---:|---|---|---|---|
| `near` | 15 | 29 / 54 / 218 | $x$ at 271 | +1.183, +2.297 | +0.773, +1.887 |
| `far` | 15 | 181 / 206 / 370 | $g$ at 416 | −0.067, +1.058 | −0.206, +0.919 |
| `give` | 8 | 76 / 101 / 344 | $g$ at 377, $x$ at 486 | +1.444, +2.519 | −0.348, +0.722 |

The first two readers differ only in their free travel. In `near` the hand bottoms at +0.772984. Its old gap never goes blank. In `far` the hand passes through natural length, and the gap alone recovers. The detector never acquires a full mark in either trial. A nominal clearance change from 1.28125 to 1.3125 (`edge`) makes even the gap result depend on resolution.

### Three blanks and a moving mass

In `give` use the long clearance, halve the detector stiffness from 16 to 8 and double all initial velocities. The initial energy rises from 3.890585 to 10.816245. The hand crosses to a nonpositive sample at 66. The gap goes blank at 74. The reader acquires a negative mark at 168 and loses it at 273. All three displays stay inside their blank bands at **273 through 376 inclusive**. At 320 the ruler still has −1.079870 marks of strain. Motion has survived.

* At 343 the two preparations with and without later contact still coincide. The original three bodies have 0.672180 units of internal energy. The detector has 5.543142, of which 5.394888 is relative kinetic energy.
* At 344 the two states first differ. By the first recovered hand sample at 486, the reader has given 5.135223 units through the tip and 0.022212 through the foot. The lower bound on the required net work at 343 was 3.371162.
* The ordinary hand stops at +1.443627. Its copy with the unloaded stop left open stops at −0.347827. A third copy with no sensing contact from the start finishes at −1.384243. That copy crosses into a negative mark of its own.

Thus the **positive** recovery in this comparison depends on a fresh encounter with the reader. No second launch supplies it. The [work table](work.csv) integrates only from the step before that encounter to the target. Over the entire trial the reader takes more work through the tip than it returns. No quantity measures a creation of energy.

## What the old assembly can afford

Remove the detector from the accounting group, leaving H, R and the reduced foot. Write $C$ for their centre speed. Their internal energy is the kinetic energy relative to $C$ plus

$$
U_3(x,y)=\tfrac12\big[x^2+y^2+(x-y)^2/8\big].
$$

The complementary energy assigned to the reader is $\tfrac12 m(1-m/10)(v_D-C)^2+k_D d^2/2+V$. Its first term can be nonzero even when D and P start together. Subtract the common translational energy only once. Charge each impulse on the old assembly at its new speed relative to the new $C$. The tip works on H and R. The detector spring and dry reaction work on P. This gives $\Delta E_3+Q_3+L_3=W_{\rm tip}+W_{\rm foot}$ in isolation, where $L_3$ uses increments of velocity relative to $C$.

From a blank $(x,y)$, the minimum required net transfer to reach $x'\ge1$ is bounded below by

$$
U_3(1,r)+2(1-x)+2|r-y|-E_3,\qquad
r=\operatorname{clamp}(y,-5/3,17/9).
$$

The clamp solves the convex minimization over final ruler positions. At $x'=1$ the derivative in the allowed hand direction, including dry cost, is nonnegative. The independent checker also evaluates this bound directly on archived positions.

For the original loaded release let $a<1$ be the lowest hand sample before returning to $+1$. Outward and return dry work on H costs at least $0.25+4(1-a)$. The cheapest final potential including the ruler's dry work is $U_3(1,-9/8)=1.4150390625$. Therefore

$$
3.890584598\ldots\ \ge\ 1.6650390625+4(1-a),
\qquad a\ge 0.4436136\ldots
$$

A passage to zero followed by a positive restoration is excluded at this energy. A negative mark would cost at least 4.25 in hand friction alone. These bounds assume no preload, extra input or change of the original dry laws.

There is a stricter obstruction if the reader must still show $d\le-1$ when the hand returns. Suppose a hand tap aligned at $9/8$ reaches the lower stop by moving the hand down at least $c$ before recovery. This condition needs checking when D slips independently. The extra lower bound beyond 1.6650390625 becomes

$$
4\max(0,c-1/8)+\tfrac K2\max(0,7/8-c)^2+F_D+k_D/2.
$$

For $K\ge16/3$ the first two terms minimize to $3-8/K$. Already $K=11$ would exceed the original budget even before adding the reader's losses. In `both` the higher drive, softer stop and a different mass permit both marks to survive. There is only one contact episode in that example.

## Energy leaves a choice of directions

At 320 on `give` copy the entire state and multiply $v_D-C$ by $\alpha$ while leaving all old internal velocities alone. Shift the three old velocities equally so total momentum is unchanged. Charge the kinetic reduction as heat. The 65 factors $-32/32$ through $32/32$ belong only to this intervention.

On the nominal mesh both $\alpha=\pm13/16$ copies retain 4.736610 units. The positive case stops at +1.04207 hand marks. The negative stops at +0.93573. Full reversal also recovers, 374 steps after the intervention, versus 166 for the unchanged velocity. Across [455 trials](direction.csv) the energy bound excludes 305 hand recoveries, correctly in all 305. Of the other 150, 113 recover. The old gap returns in all 455. Signs of motion and the choice of reading matter even after the energy budget is known.
