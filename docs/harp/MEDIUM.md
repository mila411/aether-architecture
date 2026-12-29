# A recipient that can pay the road back

[Harp](README.md) · [Initial question](PROTOCOL.md) · [Full step](../../research/aether-harp/src/lib.rs) · [Contact law](../../research/aether-harp/src/receiver.rs) · [Accounts](../../research/aether-harp/src/lab.rs)

At the end of [Coil](../coil/MEDIUM.md) the road had paid a bill. There was no physical answer to the question *who got the money?* Here the recipient can run backwards through a contact and the road can leave richer.

## Where the historical model stops

William Thomson's [1891 account of a mechanical ether](https://www.cambridge.org/core/journals/proceedings-of-the-royal-society-of-edinburgh/article/abs/on-a-mechanism-for-the-constitution-of-ether/C2DB3A87F0C97619367FFAD47A35845D) describes a jointed mechanism under gyrostatic constraints. It suggests looking for a material response in internal motion. He did not specify the springs below. Our velocity coupling, yield rule, optical circuit and lamp are hypotheses in a discrete mechanical world. For the numerical device of dividing a potential difference by a displacement, see [McLachlan and Quispel on discrete gradients](https://www.aimsciences.org/article/doi/10.3934/dcds.2014.34.1099). Here we can derive the work identity directly.

## One initial condition

Use [the four unchanged propagation kernels](../coil/MEDIUM.md) of the previous construction. Two elastic skins each form a ring of circumference 16. Waves on them travel at unit speed. There are $n$ cells per unit. One step has duration $h=1/n$. A section $k$ is the state after $k$ steps. A tick $k$ advances section $k$ to $k+1$. Optical planes move a distance $ch$ at $c=8$.

A single light of energy $D=1/4$ occupies the entrance to face A and the adjoining half unit of optical time. It has a finite extent across the road and along it. No later plane is prepared. The two illuminated patches of the front skin are centred on $-4,+4$. The light turns over a finite time at a patch. It can move through two arms of resting length 10, two turning bodies of mass 16 and a span initially 8 wide. The turns recoil. This changes the span and the overlap with the entrances. The back skin sees the front only through a strip at $|x|<1$.

The entering fraction at a bend with lateral slip $s$ is $1-\mathrm{clamp}((|s|-a_0)/e,0,1)$. A missing plane coasts along its old axis and never returns. A narrow entrance uses $a_0=0.012$, $e=0.002$. An unbounded entrance never misses. Changing this geometry can change which later contacts are possible. The ring itself, the two arm lengths in material coordinates, the directions through the turns and the mesh are supplied.

## Delete the external work term

At each of the $2n$ sites install two masses $2\mu h$ with opposite velocities. Translation starts at rest and receives zero net impulse. Write $q$ for their relative displacement, $p$ for the relative momentum per unit length. The separate speeds are $\pm p/(2\mu)$. Their combined energy per unit length is

$$H(q,p)=p^2/(2\mu)+V(q).$$

| Spring | $V(q)$ | Initial $q$ |
|---|---|---:|
| Free | $0$ | 0 |
| Harmonic | $\mu\omega^2q^2/2$ | 0 |
| [Two wells](WELLS.md) | $B[(q/d)^2-1]^2$ with $B=\mu(\omega d)^2/8$ | $-d$ |
| [Slack pad](PAD.md) | $\mu\omega^2(q-b)_+^2/2$ | 0 |
| [Guarded spring](DUET.md) | $\mu[\omega^2q^2+\omega_p^2(q-b)_+^2]/2$ | 0 |

All momenta start at zero in the strip. There is no wire between pairs. A disturbance can reach a neighbour through a skin. Let $u$ be the front speed minus the back speed. Freeze the gain $a=g(1-y/|u|)_+$ for this step, with zero gain for $|u|\le y$ if $y>0$. For $y=0$ use $a=g$ even at rest. Reversing the gear reverses the internal orientation. A positive yield gates the coupling. It does not dissipate the motion of a free pair.

Solve for midpoint speed $v$, back impulse density $j$ and internal drive density $I$ together.

$$
q'=q+hv,\quad p'=2\mu v-p,\quad
j=hav,\quad I=ha(u-j),\quad p'-p=I-h\,D V(q,q').
$$

Here $D V$ is the secant of $V$, with derivative at equal arguments. Apply $-j,+j$ to the front and back skin velocities. Their midpoint difference is $u-j$. The cross coupling is skew in these two velocities. It is a constitutive choice which makes the powers cancel. Multiplying the last equation by $v$ gives

$$H'-H=v I=j(u-j),\qquad
\Delta E_{\rm strip}=h\sum_i j_i(u_i-j_i)=-\Delta E_{\rm skins,contact}.$$

A free change in $q$ can store more *elastic* energy while $H$ stays constant. A negative transfer returns energy to the skins. The work of a stroke is the signed sum over its contacts. We separately test a material event such as compression of a previously slack pad, and a retained state such as confinement in the other well. The [laboratory](../../research/aether-harp/src/lab.rs) keeps accounts. None of the sums, labels or dates is an argument to `Harp::step`.

## Existence of the step

Solve $[2\mu+(ha)^2]v+h\,DV(q,q+hv)=2p+hau$. The free and harmonic equations are linear. For the wells the secant at $q,s$ equals

$$\frac{\mu\omega^2}{8d^2}(q+s)(q^2+s^2-2d^2).$$

Its derivative in $s$ is at least $-\mu\omega^2/4$. Thus the residual is strictly increasing with slope at least $2\mu-\mu(h\omega)^2/4$ on the allowed sector $h\omega\le1/2$. The cubic has one real root. Newton iteration is checked and may reject a step. [The rest calculation](REST.md) encloses this root independently.

For the pad, put $x=q-b$, $z=q'-b$. Its secant divided by stiffness is zero when both ends are slack, $(x+z)/2$ when both compress and $\max(x,z)^2/(2|x-z|)$ when the corner lies between them. As a function of $z$ it is nondecreasing and $1/2$-Lipschitz, including the corner at $x=z=0$. Including the ordinary spring in the linear solve gives a contraction factor no larger than $(h\omega_p)^2/4$. With both springs active the code requires $h\sqrt{\omega^2+\omega_p^2}\le1/2$. Before contact the guarded and bare harmonic updates agree down to their floating representation.

## Where the original light can speak

The emitter of mass 8 at the entrance of the final arm towards A starts with momentum $P=-D/c$ and two opposite spins of magnitude $S=0$, each of unit inertia. The launch costs $D+D^2/(16c^2)=0.25006103515625$. After the bend and before advancing the arm, take the configured fraction of each return. For absorbed energy $e$,

$$P'=P+e/c,\qquad S'^2=S^2+e-(P'^2-P^2)/16.$$

The return can brake the launch body. Some translation then becomes rotation. A plane is actually diminished before it can reach A. The new spin must be affordable. No outgoing light is created by the lamp or by a dark face. The mechanical coordinate of the port stays fixed on the arm despite the changing momentum. The rotor cannot leak and the ideal dial takes no energy. These three privileges remain visible in the result.

## Where the observer stops

* The source sees only its own absorption and motion. A native client gets the quantities selected by its pipe. It receives no world clock. A quiet interval never counts as an answer.
* The bench can branch the entire state, disconnect the coupling, lift a slack spring or set aside energy when removing a component. Such interventions are controls. The cost of performing them is outside the apparatus. No intervention occurs on an ordinary road.
* At each audit we sum the energies of both guides, both skins (including strain), the pairs, the lamp, the four parts of the optical path and coasting light. We check both components of momentum, the moving width, the two horizontal impulse identities from [Coil](../coil/CHECKS.md), the lamp's energy and recoil and the difference between signed work and energy retained or removed. Only the chosen cuts are audited globally. Every pair checks its local residual on every step. A nonzero payment which fails to change state or stored energy in binary64 is marked unresolved.

These experiments establish properties of a chosen discrete ether. Neither the launch profile nor the spring law follows uniquely from a historical proposal. The rising marks depend on calibration. Their occasional failure is a property of the experiment.
