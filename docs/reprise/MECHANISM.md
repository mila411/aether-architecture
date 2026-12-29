# One recipient, two contacts

[Reprise](README.md) · [Design before measurement](PROTOCOL.md) · [Motion in Rust](../../research/aether-reprise/src/lib.rs) · [First return](RETURN.md) · [Static residue](RESIDUE.md)

## What can touch what

~~~text
one optical preparation ─→ elastic road and guarded strip
                                │
                         returning light
                                ↓
                           lamp clutch
                                ↓
                         two rotor pairs ⇄ pointer at the drive
                              │                    │
                        rubbing hands         free flight
                                                   ↓
                                    lip or roof ⇄ receiving mass
                                         │              │
                                    return guide        spring
                                         ↓              │
                                  seated pointer ← centre crossing
                                         │
                                    return guide
~~~

The arrows describe available contacts. There is no command to wait for a dark interval. A blow on either face operates the same mass. A hit at the seat drives the pointer along the signed guide. It does not spin up a depleted shaft or launch more light.

### Before the strike

Use the two skins, returning optical road and turning bodies of [Harp](../harp/MEDIUM.md). At the original setting the lamp has mass 8, emits a single train of energy $D=1/4$ at speed 8, and takes a quarter of returning light at the tap. The state of its rotors does not steer that tap. Its incoming optical sequence can therefore be regenerated once for several mechanical experiments. [The CLI](../../research/aether-reprise/src/main.rs) advances the actual road on every run.

The operation on the road is compression of the [extra spring](../harp/DUET.md) beyond a gap. The laboratory keeps the spring, lifts it when slack after the first press, fits it later when slack, or omits it throughout. The lamp receives only the motion carried back by the optical field. Its axial recoil and two counter-rotating pairs are [the ones in Witness](../witness/POINTER.md). While engaged, a unit pointer on a spring of stiffness 0.4 changes both shaft speeds. It lifts at the lip $x=0.01$. During free flight only, two [rubbing hands](../witness/RETURN.md) under unit pressure can spend the remaining shaft motion. They keep their own velocities and displacements. No hand is zeroed on release.

The free pointer strikes the roof at $x=0.03652916731650427$ on the way up if it can reach it. Otherwise it lands back at the lip. The [new arm](../../research/aether-reprise/src/arm.rs) takes over at release so we can contact the incoming mass **before** a fixed stop would convert kinetic energy into heat. No stop name or amount of earlier heat is fed into the recipient.

### At either face

Supply a balanced, massless fork with unit ratio and a common orientation. Its two incoming faces can touch the recipient only at its resting centre. The contact law sees only signed velocities. Opposed parts may realize each relative coordinate, as in the loaded pointer. The fork, seat and guides are supplied geometry. Their inertia and elasticity remain open questions.

For pointer velocity $v$, recipient velocity $u$, recipient mass $M$ and restitution $e$, use the same collision in both directions.

$$
v'=\frac{(1-eM)v+(1+e)Mu}{1+M},\qquad
u'=\frac{(M-e)u+(1+e)v}{1+M}.
$$

Thus $v'+Mu'=v+Mu$ in the common coordinate, and the heat is

$$
Q=\frac{M(1-e^2)}{2(1+M)}(v-u)^2.
$$

At the incoming face $u=0$. The mass receives $Mu'^2/2$. The pointer retains both its spring energy and any remaining kinetic energy. The free guide carries it to the seat where its remaining energy becomes heat. Contact with a displaced or moving recipient would find the incoming fork empty. Each measured road produces at most one incident throw.

At a nonzero-speed centre crossing from the recipient, the seat can transmit work only to a ready pointer. A ready pointer is in the driven phase at zero position and velocity. Put $v=0$ into the same law. The pointer receives $v'^2/2$, travels on the free guide in the signed direction and seats again. This stroke cannot strike one of the incoming faces. It takes $\pi/\sqrt{0.4}$ time units to return to the seat. That time is an oscillator half-period. An occupied or disconnected seat leaves the mass untouched. It passes through and can approach from the other side.

## Between contacts

The [recipient](../../research/aether-reprise/src/bob.rs) begins at $(y,u)=(0,0)$. Those two real coordinates are its entire changing state. Its elastic energy and equation in motion are

$$
U(y)=ky^2/2+by^4/4,\qquad M\dot u=-U'(y)-F\,\mathrm{sgn}(u),\qquad \dot y=u.
$$

At zero speed a static friction force of up to $F$ can balance $U'$. Otherwise motion starts downhill. There is no velocity tolerance, latch or decay date. The displacement can store energy indefinitely under this ideal static law. Real vibration, creep or heat flowing back into the motion are outside the model.

For a monotone part of duration $h$ ending at $(z,u')$, put $g=(U(z)-U(y))/(z-y)$. Evaluate the continuous extension as a polynomial, even when $z=y$.

$$
g=(y+z)\left(\frac{k}{2}+\frac{b}{4}(y^2+z^2)\right),\qquad
z-y=h(u+u')/2,\qquad M(u'-u)=-h(g+F\,s).
$$

Here $s$ is the direction on the segment. Multiplying the last equation by the mean velocity gives

$$
M(u'^2-u^2)/2+U(z)-U(y)=-F|z-y|.
$$

Solve for the travel with a scalar Newton iteration and split the step at turns, centre crossings and guide boundaries. A trial ending with reversed speed may have passed the centre first. Test for the centre **before** bisection of a turn. On an inward segment its available kinetic energy is $K=M u^2/2+U(y)-F|y|$. If $K>0$, the speed there is $\sqrt{2K/M}$, with the sign of travel. The discrete travel time is $-2y/(u+u')$. A grazing stop with zero kinetic energy pays nothing. The [boundary tests](../../research/aether-reprise/src/bob.rs) use binary-exact data on both sides of grazing and a pass and turn inside one step.

The pointer follows harmonic arcs after release. Contact time within a section can change which event occurs first. Simultaneous independent edges without a joint contact law stop the run with an error. The solver also rejects an unresolved segment or too many contacts in one step. The rubbing hands sample flight at the start of the mechanical step by default. The end convention is a control.

## What remains outside

The integrated lamp account is

$$
P^2/16+R^2+T^2+E_{\rm pointer}+E_{\rm hands}+Mu^2/2+U(y)
  + Q_{\rm contact}+Q_{\rm seat}+Q_{\rm rub}+Q_{\rm drag}
= D^2/1024+\sum E_{\rm tap}.
$$

The [independent ledger](../../tools/reprise/ledger.rs) reconstructs the right side from optical planes, and the transfers from the contact series. Heat cannot operate another part here. The fork has no flight length. The contact impulse is checked in one common coordinate. No three-dimensional momentum law for a free mounting is asserted.

The bench supplies geometry, the initial preparation, numerical steps, a finite run, the spring interventions and the threshold used to read the graph. It stores traces and runs the swaps on copies. The sign sequence is written by [the recorder](../../research/aether-reprise/examples/book/run.rs) after a transfer. Neither oscillator reads it. The distinction between motion and an account of motion is essential to this experiment.
