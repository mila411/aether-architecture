# Can a difference do work?

[Lamella](README.md) · [Contact law](MECHANISM.md) · [Three roads](../../research/aether-lamella/src/world.rs) · [Differential termination](../../research/aether-lamella/src/bridge.rs)

## Two places to put the instrument

At each station the detector core D and its new surface S can move relative to the foot P. Attach two balanced strands to one of the following pairs.

* **Face** reads $S-P$. During an interval with no yield, changes in this displacement are entirely elastic. Once the plastic offset changes, the terminal also transmits slip.
* **Bond** reads $D-S$. This is the elastic and viscous bond between the two parts of the detector. Its motion can be driven by sliding elsewhere.

The pair carries components $a,-a$ in one direction and $b,-b$ in the other. A cell weighs $hZ_s$ per strand. The two components together have zero net momentum and energy $2hZ_sa^2$. If $w$ is the new relative velocity at the selected pickup, the outgoing component is $b=w/2-a$. The impulse on the first body is $hZ_s(a-b)$ and the other takes its opposite. Their work is exactly $2hZ_s(a^2-b^2)$. The impedance is present even when a distant readout is locked.

## A physical subtraction

Two equal arms meet at a pair of masses. Their incoming components are $u_0,u_1$. Let the masses have speeds $v/2,-v/2$ and mass $2\mu$ each. The relative kinetic energy is $\mu v^2/2$. Send back
$$
r_0=u_1+v/2,\qquad r_1=u_0-v/2.
$$
The impulse driving the relative coordinate is $I=hZ_s[2(u_0-u_1)-v]$. The balance is
$$
Iv=2hZ_s(u_0^2+u_1^2-r_0^2-r_1^2).
$$
Common motion reflects freely. At a locked pair the two components exchange arms without any net work. A free pair starts with the same zero velocity and zero strain. No comparison of labels or floating-point equality controls the reply. The third arm reflects its component unchanged so that three equal launches with identical lengths see identical terminations.

A spring of stiffness $k_r$, viscous resistance $\gamma$ and a yielding pad of stiffness $K_r$ oppose the relative motion. With extension $y$ and old elastic pad displacement $e$ use
$$
\mu(v-v_{\rm old})=I-h[k_r(y+hv/2)+\gamma v+K_r e'],\quad
e'=\operatorname{clamp}(e+hv,-Y_r/K_r,Y_r/K_r).
$$
The left side after moving the loads over is strictly increasing in $v$. Solve first on the unsaturated branch and then, if necessary, against the signed cap. The plastic motion is $\Delta p=e+hv-e'$. The output observable is the material offset $y'-e'$. The offset can change again. The first plastic increment, the largest offset, the final offset and the net work are reported separately.

For any prefix the work on the distant pair is its stored energy plus its viscous and dry heat and its two integration losses. Net work from the three pickups equals this work plus the energy **still travelling** in their six strands. A common wave can cost the sources while doing no work at the receiver. Locking the relative coordinate is a laboratory comparison. It charges exactly the incident and reflected waves.

## Causal clocks on the bench

In the level roads the launch travels $168q$ updates to B, then $512q$ to C. C sends to B in the next station. The return reaches a different C after two more flights. The first possibly unequal sample of the two C inputs is
$$
N=168q+3(512q)+1.
$$
This is 6,817 on the nominal mesh. An arm of length $\ell$ carries a departure in step $t$ to the far pair at $t+\ell q$. Even if the pair moves on arrival, the first change to a station from this motion is bounded below by $t+2\ell q$ for equal arms. These dates follow from moving components between cells. They are never timers for the contact law.

The bench advances the two circuits independently from launch, with the same initial data and lines. It compares returning components and full local mechanical states on every update. A claimed prevention requires the control hand to acquire, lose and re-enter its original band. The two live hands have to enter and lose on the same dates as their controls and make no later entry of either sign. A recovered mark that is simply missing at the end fails this test.

The readout is an instrument shared by the two sites. It has two matched paths and a prescribed orientation. Its output does not by itself name the site or diagnose why their motions differ. Numerical dates, currents, force margins and the final inspection of the offset remain laboratory information.
