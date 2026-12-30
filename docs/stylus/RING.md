# A blind spot inside one medium

[Stylus](README.md) · [Reveal the hands](index.html#ring) · [Permanent wiring](../../research/aether-stylus/src/circuit.rs) · [Observer comparison](../../research/aether-stylus/src/ring.rs)

Two instruments have the same mass, the same lighting history up to the first return, and the same full record of two relative displacements and two relative velocities. One hand recovers. Its neighbour stays blank.

## Put the two observations in the same world

Connect three [level roads](LIGHT.md) of row 3327 in a cycle. The reader has mass $6/256$, spring $1/2$, dry limit $1.5\theta$, stop stiffness 32 and play $\theta/4$. The hand and ruler on each C are identical and the reader sits on their midpoint. The lever cannot break their equality.

* Each A exchanges motion with its B along the original feed.
* The outgoing B component travels to C in the same station. The returning C component travels to B in the **next** station. All three legs have the same impedance and flight time. The junction permutes travelling components. Every component pays for its flight once.
* Prepare stations 0 and 1 with `bare` and station 2 with `late`. Take only the first mechanical strike from each independently run optical preparation. The three mechanical launches share a chosen origin. There is no later injection or switch.

The two measured locations share one global energy and momentum ledger. Neither has access to a different set of global initial conditions. The directional wiring, aligned launches, symmetric springs and initial distribution of motion are supplied. Which station gets the strong return follows from that wiring.

## What was measured

The available record is $O=(H-R,D-P,v_H-v_R,v_D-v_P)$. The first display sees the old gap, the second the new mass. The laboratory compares all four floating-point bit patterns on every update. It also sees the true hand extension $x$ and the force necessary to hold the second mass. No rounding to a mark, interpolation or tolerance is used for the equality test.

| Nominal tick | Measurement |
|---:|---|
| 2,721 | First wave reaches both C feet. |
| 2,768–2,789 | The tips transfer impulse. |
| 2,796 | Both hand strains reach a negative mark. |
| 2,808 | Last nonzero reader slip. Both have zero relative velocity at 2,809. |
| 2,861 | Both hands become blank. |
| 4,769 | Different returns arrive at the two B feet. |
| 6,817 | Different waves reach C. The necessary dry reactions and the outgoing waves differ immediately. |
| 6,852 | The hand extensions first differ. |
| 6,877 | Hand 1 recovers. Hand 0 never does in the record. |
| 81,920 | Both old gaps are zero and both readers show −0.954696. Hand 0 shows −0.892521 and hand 1 shows −1.123025. |

All displacements are in marks. See [selected samples](pairing.csv), [full comparisons](ring.csv) and [three ledgers per run](seats.csv). The ordinary case has 81,921 observations including the common initial display. The 7 separate meshes give **5,201,927 equal observations** in total. Equality holds within each mesh. The common detector reading itself crosses −1 on the finer meshes. At $q=128$ the first unequal incoming samples precede the first unequal recorded dry reactions by one step.

For any deterministic rule receiving only $O$ and starting in the same state, identical prefixes imply identical outputs. The correct answers to “has this hand recovered?” disagree. More precise reading of those four quantities cannot cure the ambiguity in this example. A force sensor, access to the outgoing support wave, knowledge of location, or a new probe would change the experiment.

## Where the distinction went

The split reaches C after $168q+3(512q)+1$ steps. At that time D is stuck and both tips are open. With $a=1/2$ the differential gap remains exactly zero by exchange symmetry. A common change in $x$ and $y$ can then occur while D stays at the same displacement. The signed resistance needed at D on a step is

$$
F_{\rm req}=(J-m_D\Delta v_D)/h-k_D(d+d')/2.
$$

After the return starts, the nominal minimum remaining travel to contact is $0.075970\theta$. The smallest remaining dry-force allowance is $0.375646\theta$. Both are strictly positive. The greatest difference in required dry force is $0.825338\theta$. Static friction can transmit a different force at zero relative velocity. Its power there is zero. An instrument reading only displacements can miss that difference. [The separate checker](../../tools/stylus/medium.rs) reconstructs the resistance in the dense return window.

## What prevents a late disclosure?

Take the momentum of the whole connected system divided by its effective mass as comparison speed $U$. A line cell contributes $hZ$ to that mass. Its difference energy is $hZ[(A-U/2)^2+(B-U/2)^2]$ for the two components. Use relative kinetic energy about $U$ on all masses. At A and B take the spring energy of the difference from a statically admissible reference strain, using zero where the current strain is inadmissible. At each C propose the **current** extensions as reference and first require all three relative speeds to vanish and static loads to fit inside the dry limits.

Call the resulting global difference energy $D_0$. The calculation uses $D= D_0(1+10^{-8})+10^{-30}$. While C stays fixed in extension, its relative spring energy is zero. On the other sites the difference equation tested against relative velocity dissipates energy because the dry graph is monotone and the springs are linear. Translation of components and the permutation preserve their sum. This supplies a one-step induction.

For a particular C, bound all future incident deviations from $U/2$ by

$$
A_*=\max\left(\max_{\rm in\ flight}|A-U/2|,\sqrt{D/(2M_{B,\rm foot})}\right).
$$

The first term covers the forward components of **both** half spans. Later components are half the velocity of B's foot. With total C mass $M_C$ the acceleration needed to translate all four bodies together satisfies

$$
a_*=\frac{Z}{M_C+hZ/2}\left(A_*+\sqrt{D/(2M_C)}+10^{-14}\right).
$$

At each of H, R and D subtract the absolute static load, $m_i a_*$, and a further $10^{-14}$ from the dry limit. Include the current stop load even if compressed. Positive slack for **every** body at **every** station makes sticking admissible on the next step. Uniqueness selects that solution. Its difference energy cannot increase, so the argument repeats. Each level station contributes 56.46875 units of effective mass, including the medium. At $q=4$ the smallest station margin at time 320 is $0.519465\theta$. The single-road variant in [support.csv](support.csv) uses its own connected component after collection has ended.

This sufficient result assumes the same discrete equations with unchanged connections and no further input. It extends the rest conclusion in exact arithmetic under the stated bounds. An interval proof of all future floating-point executions remains open. The observed bitwise comparisons end at time 320.

## Defeat the example

* Three equal strokes give both hands the return. A dark third station gives the selected split again.
* A reversed full third stroke breaks the detector equality at tick 6,857. The old gap remains zero.
* Remove all three sensing contacts. Both hands keep their first marks. The sensing contact helped create the very loss it later failed to distinguish.
* Among 224 nominal settings with the same mass and reader spring, 60 retain equal displays throughout. Eleven of these have just one hand recover. Eight have different final hand bands as well, with positive rest margins. The other settings are in the same [table](ring.csv).

A station restricted to the two displays can therefore be wrong about whether its own earlier event has happened again. The reaction remains in the medium even when both displays agree.
