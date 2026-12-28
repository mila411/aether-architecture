# A wave can stop inside the mirror

[Bellows](README.md) · [Before the measurements](PROTOCOL.md) · [Cartesian Rust](../../research/aether-bellows/src/motion.rs) · [Polar Rust](../../research/aether-bellows/examples/bellows_audit.rs)

[Huygens, chapter I, pp. 13–15](https://www.gutenberg.org/files/14725/14725-h/14725-h.htm) considers why transmission along a row of very hard bodies can look instantaneous. His argument still requires successive displacements. [Maxwell, articles 792–793](https://en.wikisource.org/wiki/A_Treatise_on_Electricity_and_Magnetism/Part_IV/Chapter_XX) gives a reason to ask what pressure a reflecting surface has to carry. The use of compliant contact is a later [mechanical modelling technique](https://underactuated.mit.edu/multibody.html).

Here we choose a new energy function for a guided mode. The historical sources do not prescribe this function. All quantities are dimensionless.

## What persists

The state in [motion.rs](../../research/aether-bellows/src/motion.rs) contains pairs $(x,v)$ for the bodies and $(y,p)$ for the light. Each guide has up to two moving ends. A missing end lets light escape. Body masses, guide attachments, propagation speed $c$ and force scales $F$ belong to the material.

Every gradient is evaluated on the same stage of the same motion. A laboratory record receives energies, forces, the times at which surfaces are crossed and the integral of load power. None of these records drives the next step. A client allowed to supply another pair is a separate external experiment.

## The turn

Let $d=+1$ at a face approached from the left and $d=-1$ at a face approached from the right. This is the orientation of the **surface**. It stays fixed when the ray turns. Put $s=d(y-x)$ and $s_+=\max(s,0)$. For a guide with ordered ends only one penetration can be positive. Our proposed energy is

$$
H=\sqrt{c^2p^2+F^2 s_+^2}.
$$

In the open guide $H=c|p|$. The pressure term shares the same energy budget as the travelling mode. We do not add a second spring energy for $s$. The actual bond between two faces will have its own energy. For a nonzero mode write $f=F^2s_+/H$. Then

$$
\dot y=c^2p/H,\qquad \dot p=-d f,\qquad
m\dot v=d f + f_{\rm other},\qquad \dot H=-d f v .
$$

At entry the pressure is zero. As momentum crosses zero the ray slows to rest and reverses with finite force. At that instant $H=F s$ and $f=F$. If the face is moving, the deepest penetration can occur at a different instant, where $\dot y=v$. No instruction flips the ray and no dwell timer holds it. A detached outgoing ray again has speed $c$.

On a stationary surface with incoming energy $E$, let $u=cFt/E$ measured from first touch. Through contact,

$$
c\,d\,p=E\cos u,\qquad Fs=E\sin u,\qquad
f=F\sin u,\qquad 0\le u\le\pi.
$$

The fixed-face reference time is $\tau=\pi E/(cF)$. Its use as a unit in the tables never schedules the exit. A mobile face pays for its change of kinetic energy out of $H$ or gives energy back to the ray.

## Two surfaces

The [reader](../../research/aether-bellows/src/optics.rs) has either one mobile body of mass $b$ or two of mass $b/2$. Positions are displacements from the respective resting surfaces, measured along parallel guides. The two coordinates can cross zero freely. Let $q=x_L-x_R$, positive in compression. A spring with stiffness $k$ and a viscous element with coefficient $\eta$ produce equal and opposite forces. With a load force $D$,

$$
f_L=-kq-\eta\dot q-D,\qquad f_R=-f_L.
$$

The optical forces are then added. For the unloaded undamped bond, $\omega^2=4k/b$. Set $\alpha=\omega\tau/\pi$ and $\eta=\zeta b\omega/2$. At $\alpha=1$ the spring period is $2\tau$. The internal energy and the energy carried by the centre are

$$
I=\frac{b}{8}\dot q^2+\frac{k}{2}q^2,\qquad
K_{\rm centre}=\frac{b}{2}\left(\frac{v_L+v_R}{2}\right)^2.
$$

The two free faces have $k=\eta=0$. A single mass gives the point control. Equal channel energies in a point tie produce opposite forces at every stage. A tie on a bond can excite $q$ even though the centre stays at rest. The spring acts on a pair of lumped coordinates. It supplies an internal time scale but no resolved wave travel along a rod.

## Paying for work

A load starts at recess $a$. For a compression $z$ use the same [one-way resistance](../../research/aether-bellows/src/load.rs) on either bench,

$$
D(z,\dot z)=\gamma[z-a]_+[\dot z]_+,\qquad
P_{\rm load}=D\dot z\ge 0.
$$

On the [press](PRESS.md), $z=q$. On the [anvil](CONTACT.md), $z=x_H-x_D$ is striker penetration into the die. The resistance acts against closing on both participants. When they open, the load cannot pull. Energy delivered to this matched passive load is called **work**. It leaves the mechanical and optical subsystem. The model supplies the recess, the rectifying material and this exit. It contains no downstream device that can return the energy or certify a finished job.

Above-depth engagement, positive power and contact with the die are three different conditions. The integral $W=\int P_{\rm load}\,dt$ exists only in the laboratory. An interval of work means a connected interval of positive load power. The external client can neither read $W$ nor use it to choose a copy.

## Accounting

With the appropriate elastic potential $U$ and passive loss rate $P_{\rm loss}$, the balances during motion are

$$
\frac{d}{dt}\left(\sum_i m_i v_i+\sum_j p_j\right)=0,\qquad
\frac{d}{dt}\left(\sum_i m_i v_i^2/2 + U +\sum_j H_j\right)
=-P_{\rm loss}-P_{\rm load}.
$$

The outgoing ports tied to relative motion remove energy without net axial thrust. We continue to track free light even when it leaves the active region. The cost of preparing a packet is separate from the subsequent conservation test. A single launch from the moving circuit gives a recoil. An opposing pair on the press is supplied at equal energies with zero total momentum.

All positions share a coordinate. All guides share a rest-frame speed. The assignment of one independent mode to each input, one local force scale to each guide and a known orientation to each port is part of the hypothesis. No field interference between independent optical modes is assumed. The motion is deterministic. This is a particular mechanical realization of light in a digital medium.
