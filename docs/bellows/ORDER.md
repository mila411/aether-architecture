# What the brighter side can tell

[Bellows](README.md) · [Instrument](index.html#order) · [The turn](MEDIUM.md#the-turn) · [Previous Relay](../keel/RELAY.md)

## The observer's record

The reader gets $(E_L,E_R)$, the energies leaving on the left and right guides. It knows the orientation of the ports. It gets no time of emission, time of arrival, packet identity, velocity or depth. Each energy can also be rounded independently to its nearest multiple of a bin width. The laboratory can see the bodies.

Start with $b=1/128$, $c=8$ and $F=1/2$. Each incident energy $E=0.00024413689976654387$ is what remains of a Keel ray launched at $1/4096$ after reflection from a free mass of $1/2$. Then $\tau=\pi E/(cF)=0.000191744673$. Use signed initial gap $g$. At $g>0$ the right ray is on its surface and the left is $gc\tau$ away. For $g<0$ exchange the two. A unit gap would take one fixed-face contact time to cross. The second face need not stay still.

## During recovery

Write $\Delta=E_L-E_R$. These rows of [order.csv](order.csv) use a motionless preparation and equal energies. The two-face column uses an undamped bond with $\omega\tau=\pi$. The rate measures first penetration at second entry on that bond.

| $g$ | First penetration rate | Time shared inside | Point $\Delta$ | Two-face $\Delta$ |
|---:|---:|---:|---:|---:|
| 0 | 8.000 | 1.9162e−4 | 0 | 0 |
| 0.125 | +7.390 | 1.6763e−4 | 1.4350e−7 | 1.1100e−7 |
| 0.5 | −0.006 | 9.5698e−5 | 4.2532e−7 | 4.7192e−7 |
| 0.875 | −7.405 | 2.3816e−5 | 4.7612e−7 | 7.4770e−7 |
| 1 | — | 0 | 4.7636e−7 | 7.6999e−7 |
| 1.5 | — | 0 | 4.7636e−7 | 4.7669e−7 |
| 2 | — | 0 | 4.7636e−7 | 1.8205e−7 |
| 3 | — | 0 | 4.7636e−7 | 7.6998e−7 |

The later ray is brighter even when the first is still pushing inward, and also when it is on its way out. Exchanging the initial gaps exchanges the two energies. This held for the point and four coupled readers across all 96 nonzero settings per material at the numerical precision of this grid. A detector with a finite bin can lose that distinction.

On **disconnected faces**, each front sees the same one-body problem at a different time. There is no path for the first to affect the second. The exact energies coincide for any gap. The largest numerical difference on this grid is $2.38\times10^{-15}$. For a resting coupled apparatus the incoming momenta cancel and $\Delta=bc V_{\rm final}$. The signal is also a small drift of the whole reader.

## A displaced Relay

[relay.csv](relay.csv) runs the old absorption pair and the singular optical calculation. It uses the resting displacement $x$ after the two writes. If the mirror pair has been offset by $z$, the incoming lead in length units is $2(x-2z)$. We translate that section to the new reader, with the actual incident energy after remote recoil. No further Keel impulse is applied. This isolates the reflecting port. It does not give finite duration to the earlier absorptions.

At placement 0.5 with centred mirrors, $x=0.000487864374$. The old contrast is $4.7635731\times10^{-7}$. A point with finite reflection gives $4.6086194\times10^{-7}$, a bound reader $5.9745588\times10^{-7}$. Changing $z$ to $1/2048$ reverses the latter to $-5.9838044\times10^{-7}$ without changing either write.

At placement $1-2^{-k}$, the old solver assigns the same finite contrast through $k=27$, then leaves $k=28,\ldots,32$ unresolved. With finite reflection on a point, a $2^{-24}$ detector first reads a tie at $k=5$ and a $2^{-32}$ detector at $k=13$. The bound reader reaches these ties at 5 and 16. Those cutoffs depend on bin alignment. We retain the tiny raw differences beyond them, including values on the scale of numerical error. They carry no reliable numerical order claim.

## Which limit comes first?

For a mobile point hit by a single ray of fixed energy, rescaling $F$ rescales the penetration and the contact duration as $1/F$. It leaves the total recoil fixed. At a fixed nonzero lead sufficiently hard contact eventually gives two separated reflections and the old finite contrast. At a fixed finite stiffness the solution is continuous through a simultaneous entry. The perfectly balanced point stays at rest for equal simultaneous rays. Thus the one-sided limits of infinite force and zero gap do not commute in this model.

[limits.csv](limits.csv) contains a common length lead of $2.9960105\times10^{-6}$. At $F=0.5$ it produces $\Delta=2.2973\times10^{-9}$. At $F=512$ it produces $4.7636\times10^{-7}$. The old step at zero depended on having taken a limit.

### A weak-light check

At leading order in $\beta=E/(bc^2)$ the pressure is a half sine. In units of $\tau$ its normalized impulse density is $w(t)=(\pi/2)\sin(\pi t)$ for $0<t<1$, zero elsewhere. Let $A$ be its cumulative integral. For $g\ge0$, the initial right push makes the point velocity approximately $2E[A(t-g)-A(t)]/(bc)$. The two self terms cancel in the energy difference. Integrating the cross terms gives

$$
\frac{\Delta}{4E\beta}\ \longrightarrow\
\int (w(t-g)+w(t))(A(t)-A(t-g))\,dt
=\frac{1-\cos(\pi g)}{2}+\frac{\pi}{4}(1-g)\sin(\pi g)
$$

for $0\le g\le1$, and 1 for $g\ge1$. The derivative at zero is $\pi^2/4$. This is a small-recoil approximation. At one sixteenth of the reference dose the largest error in the normalized difference on the six sampled gaps is $6.11\times10^{-5}$.

For the undamped reader with period $2\tau$, an impulse delivered to one face produces velocity at the other proportional to $1-\cos(\pi t)$ in the same units. For separated pushes $g>1$, averaging this response over the two half sines gives $1-(\pi^2/16)\cos(\pi g)$. The coefficient is the squared magnitude of $\int_0^1 w(t)e^{i\pi t}dt$. Scale $E$ and $F$ down together so the bond keeps its period relative to contact. At $g=2,3$ the smallest tested dose gives 0.383064 and 1.616724 against 0.383150 and 1.616850. The first push can modulate a later reflection across empty flight.

## The same beginning, opposite order

Keep $g=\pm 0.5$ and the undamped reader with period $2\tau$. At zero displacement set $(v_L,v_R)=(u,-u)$. Use **the same** $u$ in both worlds. This fixes initial positions, internal energy, total momentum and the two incoming energies. Only the assignment of the longer optical approach changes. Spatial reflection interchanges the two outputs and maps this mechanical preparation onto itself.

In [bias.csv](bias.csv) the contrast for positive $g$ changes sign between $u=-0.011$ and $-0.009$. The contact equations are continuous here and both rays leave transversely in the observed sector. A crossing therefore explains why the two orderings can give the same oriented pair. [mask.csv](mask.csv) locates a numerical zero near $-0.00982848469$ at 512 steps per $\tau$. With the fixed decimal $-0.009828485$ the raw difference has magnitude about $1.48\times10^{-14}$. Both orders give the bin pair **(16750694, 16750694)** at width $2^{-36}$. This last statement is a finite detector result.

The search uses $[-0.05,0.05]$. At damping ratio 0.2 and gap 0.875 there is no sign bracket at any of the three resolutions. The row keeps the midpoint control. The search makes no claim of uniqueness or absence of roots elsewhere. Changing the initial drift or unbalancing the two rays also affects the signal. A receiver that can time the leading edge has another record.

## One mode and two

Give a reader initial centre velocity $v$ with no internal excitation. After any collection of right-going inputs with total energy $S$ has reflected left, let $Q$ include final vibration, loss and load output. Conservation of momentum and energy gives

$$
(c+v_f)^2-(c+v)^2=(4S-2Q)/b.
$$

On a free point $Q=0$. This recovers [Keel's velocity identity](../keel/BALANCE.md#one-shot-and-two-half-shots) even during overlap. In [split.csv](split.csv) the largest point velocity difference between one input of $2E$ and two inputs of $E$ is $3.48\times10^{-14}$. The resonant reader reaches $7.71\times10^{-6}$. A spring can keep a record of the push in a mode the centre does not count.

Two coincident inputs in independent guides on **the same face** remain identical. The [energy function](MEDIUM.md#the-turn) satisfies $2H_F(p,s)=H_{2F}(2p,s)$. The combined force and speed then agree with those for one input at twice the energy **and twice the force scale**. In [merged.csv](merged.csv) the largest matched velocity discrepancy is below $4\times10^{-18}$. At the original force scale the merged pulse lasts longer. This control exposes what is supplied by the choice of independent guides. It is no argument that an arbitrary wave can be partitioned into packets free of consequences.
