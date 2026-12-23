# One contact, two ways of returning light

[Knock](README.md) · [The question before the runs](PROTOCOL.md) · [Contact law](../../research/aether-knock/src/medium.rs) · [Closed ring](../../research/aether-knock/src/closed.rs)

## What came from the older literature

In chapter I of [Huygens, *Treatise on Light*](https://www.gutenberg.org/files/14725/14725-h/14725-h.htm), a point reached by a wave becomes the centre of a partial wave. In the speculative discussion of [Stokes, *On the Change of Refrangibility of Light* (1852)](https://doi.org/10.1098/rstl.1852.0022), absorbed light can disturb matter and molecular vibrations can in turn disturb the ether. See the [discussion of the return of motion, p. 555](https://upload.wikimedia.org/wikipedia/commons/b/bc/On_the_Change_of_Refrangibility_of_Light_%28IA_jstor-108550%29.pdf#page=93).

Here we ask whether both the disturbed matter and the later source can be motions of one medium. We invented the rotor, its coupling, the two optical channels and the test for a complete turn. Huygens supplies no such contact law. We do not model a fluorescence spectrum or claim that a luminiferous medium exists in nature. This world is independent of [Span](../span/FIELD.md). It gives up the spring ruler along with the two appointed sites.

## Bookkeeping

Every contact has an unwrapped angle q and rate p. Two signed real amplitudes a and b arrive along the ordered line. Their signs carry phase in a two-sign convention. The amplitudes are dimensionless. One site stores

    E = p² + k sin²(q/2)
    L = (a² + b²)/2 = u² + w²
    u = (a+b)/2       w = (a−b)/2.

At each meeting, compose two rotations. The first has cosine c₀ = 1 − η(1 − cos q) and nonnegative sine. The second has angle 2 atan(χab). Write c and s for the cosine and sine of their sum. The new amplitudes and rate are

    u′ = cu − sp       p′ = su + cp
    a′ = u′ + w        b′ = u′ − w.

The odd component w passes through. The angle q stays fixed during the meeting. Orthogonality preserves u² + p². Local optical work into motion is L(in) − L(out), which equals p′² − p². In a mixed return, squaring the prompt term and the old-motion term separately would lose the interference term −2cusp. A question may determine a change of sign without supplying the outgoing energy.

The default is k = 1, flight interval h = 1, four free substeps, η = 1/32 and χ = 1/4. Individual experiments change these. Every contact in a given line uses the same law. At rest a lone ray passes unhindered. With simultaneous equal rays x at rest,

    p′ = 2χx³ / (1 + χ²x⁴).

At x = 2 and χ = 1/4, p′ = 2 and both departures are zero. All four units reside at one contact. The same total energy in one beam or in opposite signs leaves no motion on a dark line. Setting χ = 0 removes this particular way of making a source. This dependence on overlap is an explicit hypothesis. It is a major reason why the result can occur.

## Between meetings

Integrate q̇ = p and ṗ = −k sin(q)/4. For each interval δ = h/subdivisions the implicit discrete gradient is

    d = q₁ − q₀ = δ(p₁+p₀)/2
    p₁ − p₀ = −kδ sin(q₀+d/2) sinc(d/2)/4
    sinc(z) = sin(z)/z       sinc(0) = 1.

Multiplication by p₁+p₀ cancels the change in k sin²(q/2). The average sine along the angular step equals the integral of sin(q₀+sd) from s = 0 to 1. Its derivative with respect to d has magnitude at most 1/2. The fixed point map for d thus has slope bounded by kδ²/16. We enforce kδ² ≤ 1. A rounding tie in the midpoint can be re-evaluated by angle addition. Failure to converge stops the trial.

Preserving energy does not settle timing. [Cieśliński and Ratkiewicz, *Long-time behaviour of discretizations of the simple pendulum equation*](https://arxiv.org/abs/0810.1378) compare period and amplitude errors for several schemes. We change the number of free substeps separately from changing h. A second [implementation](../../tools/check_knock.rs) uses direct angles, six-point Gaussian quadrature of the restoring force, a fixed iteration count and modular indexing. It checks both endpoint traces of nine interventions, then scores 162 motion and 40 ray trials. This tests the same discrete model. It gives no continuum limit.

## The distinction a reader might want to make

A free rotor with E greater than k can pass every potential maximum. Below k it can librate and radiate. A contact with a history of rotation can have as much optical influence after that episode ends as during it. We use three different observations.

1. An episode begins above k and ends at the first post-meeting energy at or below k. The equality case is excluded.
2. A completed turn needs net angular displacement of magnitude at least 2π within an episode. A sign reversal subtracts from accumulated travel. A jump imposed by an experimental intervention cannot count. In the open line we normally follow the first episode at the first paid site. In the ring a later episode can qualify after a short failed one.
3. A return attributable to the motion requires a comparison, such as clearing that motion in a copy while retaining all flying light. A full turn alone implies no such return. A structure in this study is a rotating episode. Every contact retains its underlying oscillator even when no structure is present.

There is no field for a target, role, address, age, life, or a pending reply. The verdict on a rotation never enters the equations. Fixed contacts, their neighbours, the orientation of both channels, the coupling, and a synchronous flight step all remain.

## Two experimental boundaries

**Open.** Cut a loop of N bonds at a single instrument. It sends into contacts 1 and N−1 and absorbs both returns. Offer at slot 0 reaches the near contact d in slot d−1. The earliest return from that meeting is in slot 2d−2. Free passage to the opposite mouth takes until N−2. At d = 1, transmission and reception can occur in one slot. Decisions can affect only the next offer. The reader can retain local order, including zero samples. It receives neither the slot number nor the site. Each input is the two outgoing and two incoming signed amplitudes rounded after multiplication by the gain. The code stream does not expose the energy or age of the old motion.

**Closed.** Install another identical contact in the cut, with a full flight on each adjacent bond. There are now N motions and no absorbing instrument. Only contact 0 starts excited. Two currents return there after N steps. A free laboratory tap records the four light values there. The ring has no component that performs an inference from them. This last distinction matters when the first rotation has ended before the light comes home.
