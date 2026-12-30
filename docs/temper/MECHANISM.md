# A surface that spends its load

[Temper](README.md) · [Contact update](../../research/aether-temper/src/contact.rs) · [Line update](../../research/aether-temper/src/lib.rs) · [Long time](BUDGET.md)

## What we borrowed

The question comes from [Huygens, chapter I](https://www.gutenberg.org/cache/epub/14725/pg14725-images.html). What can one part of a medium transmit to the next? The contact law is a later mechanical hypothesis. [Maxwell, *On the Dynamical Theory of Gases*, 1867, p. 53](https://gilles.montambaux.com/files/histoire-physique/Maxwell-1867.pdf#page=6) relates viscosity, elasticity and a time of relaxation. The separate tests of creep and stress relaxation follow the familiar series spring and dashpot in [Roylance, *Linear Viscoelasticity*](https://eng.libretexts.org/Bookshelves/Mechanical_Engineering/Mechanics_of_Materials_%28Roylance%29/05%3A_General_Stress_Analysis/5.04%3A_Linear_Viscoelasticity). For the importance of heat sources and sinks in a real sliding contact see [Nielsen et al., *Thermal Weakening Friction During Seismic Slip*](https://agupubs.onlinelibrary.wiley.com/doi/10.1029/2020JB020652).

These sources supply questions and analogies. The two temperature laws, dimensionless constants, cap, three heads, line coupling and sign test below are inventions for this computational medium. There is no material calibration or historical assertion that light obeys them.

## Two experiments

1. [Put the surface back into Lamella](#the-old-pad). Keep all three old roads, their differential pair and their replies. Replace only the last pad law.
2. Build a shorter apparatus from moving contacts. B connects to A and C by two lossless delay lines. No other body reads a packet, supplies a clock pulse or posts an acknowledgement. Every incoming wave has an earlier mechanical departure. A fixed mesh and a common integration step are still supplied by the laboratory.

One unit of displacement is the old mark $\theta=10^{-5}$. One chamber unit of time is one eighth of a unit in the optical preparation. The initial speed `optical()` is `Launch::prepare()?.bare / (8 * MARK)`, approximately 7.212178426. This carries over a velocity scale. Changing a mass changes the prepared energy. The optical experiment does not supply that energy for free. The budget starts at the prepared state and includes that kinetic energy. No new light arrives.

### The contact

A head stands for opposite motions of two equal masses $2m$ with relative coordinate $y$, relative speed $v$ and reduced mass $m$. Each force acts in an opposing pair. Common translation is absent. The linear spring $k$, drag $d$ and a contact act in parallel. Within the contact the shear spring $K$, viscous flow and gross slider act in series. Only the elastic part $e$ stores contact energy. The material offset is $p=y-e$. It can change even when the slider never moves. Only $y,v,e$ and the two heat contents are stored per head.

| Ordinary value | Meaning |
|---|---|
| $m=1,\ k=1,\ d=1/2$ | Reduced mass, return spring, drag |
| $K=4,\ Y_0=16,\ r_0=1/2$ | Contact stiffness, cold force cap, cold inverse relaxation time |
| $C_s=8,\ C_b=64,\ g=1$ | Skin and backing capacities, conductance |
| $Z=2,\ L_A=L_C=4$ | Line impedance and one-way flight times |
| $h=1/(64q)$ | Step at mesh $q$ from 2 to 128 in powers of two |

Read last step's skin heat $S$, set $\phi=S/(C_s+S)$, and take

$$
r=r_0(1+15\phi),\qquad Y=Y_0/(1+3\phi).
$$

A warm contact flows faster and sustains less force before gross sliding. Keeping $K$ constant makes the cost explicit. The two sensitivities can each be set to zero while heat still accumulates. A hot, unstressed pad with no drive stays still.

Given an incident drive $D$ and a port resistance $R$, solve for the new speed $v'$ and $y'=y+hv'$ with

$$
m(v'-v)=h\{D-(R+d)v'-k(y+y')/2-Ke'\},\quad
e'=\operatorname{clamp}\left(\frac{e+hv'}{1+hr},-\frac{Y}{K},\frac{Y}{K}\right).
$$

The no-slide branch is linear. If its force exceeds the cap, repeat the linear solve with the signed cap as the force. Both branches agree on their boundary. Flow contributes $\delta_f=hr e'$. Gross slide contributes $\delta_s=e+hv'-(1+hr)e'$ in the capped branch and zero otherwise. Thus $\Delta p=\delta_f+\delta_s$.

Two [isolated coupon tests](../../research/aether-temper/tests/contact.rs) separate mechanisms. With thermal feedback off and constant total displacement below the cap, $e_n=e_0/(1+hr)^n$ and applied work vanishes. At fixed force $F$, maintain $e=F/K$ by imposing travel $hrF/K$ each step. The imposed work becomes heat. The chamber imposes neither history.

### Where the energy goes

Let $H$ be the backing heat. Add $Ke'\delta_f+Y|\delta_s|$ to $S$ and $hd(v')^2$ to $H$. Exchange $Q=hg(S'/C_s-H'/C_b)$ from skin to backing using the **final** temperatures. This implicit two-body exchange conserves heat and cannot reverse the pre-exchange temperature order. Heat stays in that head. It affects resistance but never appears as mechanical input.

Write $E=(mv^2+ky^2+Ke^2)/2$. Multiply the momentum relation by $v'$ to obtain

$$
h(D-Rv')v'=\Delta E+\Delta(S+H)+
\tfrac12 m(\Delta v)^2+\tfrac12 K(\Delta e)^2.
$$

The last two terms are numerical loss. They never warm the surface. A full ledger therefore distinguishes mechanical energy, physical heat and the stepper's loss. Mesh sensitivity is consequential in [the narrow crossing](SEARCH.md) and [the late budget](BUDGET.md).

### How the lines pay

Use $AB,BA,CB,BC$ for the incident values at their **destinations**. Each line holds a pair of amplitudes per cell, with energy $2hZ$ times their squared norm. A step pops the oldest pair, advances all heads from those old inputs, and replaces each popped pair with new departures.

| Site | Drive $D$ | $R$ | Outgoing wave or waves |
|---|---|---|---|
| A | $2Z\,BA$ | $Z/2$ | $AB'=v'_A/2-BA$ |
| B | $2Z(AB-CB)$ | $Z$ | $BA'=CB+v'_B/2$, $BC'=AB-v'_B/2$ |
| C | $2Z\,BC$ | $Z/2$ | $CB'=v'_C/2-BC$ |

At every port the energy removed from the lines is exactly the left side of the work identity in real arithmetic. Each departure at update $n$ first acts at $n+L/h$. The opposing components are a construction with zero common momentum. They leave a signed integrated strain even at rest. The [budget](BUDGET.md) accounts for its cost.

### The old pad

[Lamella's world](../../research/aether-lamella/src/world.rs) exposes the step at the distant receiver. [The adapter](../../research/aether-temper/src/predecessor.rs) retains the two active strands and reflects the third. It uses the old mass, pad, force cap, damping and time units. Its heat capacities are $\theta^2/8192$ and eight times that, with $g=C_s/8$. The dry limit is checked against the original trajectories, including replies. The work book also accepts a restart with an already moving pad and energy in the arms.

At `firm`, $q=16$, time 800 and no added return spring, the dry offset is −0.00324928 marks. With $r_0=1/8$ and both temperature responses it is −0.00424472 while the elastic part has fallen to −4.13 × 10⁻¹⁰ marks. This small impression is below the hand threshold throughout the comparison of these terminal values. [The 160 old-world rows](lamella.csv) retain the other settings too.

Lamella charged at least the yield force per unit of permanent travel. Here sub-yield work per unit of flow can approach zero. The old argument for a protected offset no longer applies. This does not force the offset to vanish. At $e=0$ and zero load there is no agent left to move it.
