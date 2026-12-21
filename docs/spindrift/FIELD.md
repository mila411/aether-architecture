# The material in Spindrift

[Read the experiment](../notes/ETHER_SPINDRIFT.md) · [Run the bench](README.md) · [Local law](../../research/aether-spindrift/src/lib.rs) · [Transport](../../research/aether-spindrift/src/transport.rs) · [Separation proof](CONE.md)

A job is an event. One dose of loose matter binds into a pair moving at equal and opposite speeds. The load has to pay the full price on the spot. There is no unique individual to follow. Passing a second time through the same state change, at the same site and price with the same outgoing masses, is the strongest notion of recurrence used here.

## What the model supplies

Huygens used a row of hard spheres to reason about the time taken by a disturbance to propagate in [Chapter I of *Treatise on Light*](https://www.gutenberg.org/files/14725/14725-h/14725-h.htm). We borrow the distinction between conveying motion and transporting a body. The directed internal modes, binding threshold, moving stock, capture angle and return into heat below are choices for this program. The construction belongs to an invented medium.

The host provides a periodic guide, left and right, one contact per tick and simultaneous local updates. Two travelling characteristics per site describe **internal motion**. Their velocity coordinate is a mode amplitude. Loose material has no translational energy. The sheet has no temperature feedback. Each site permanently has a loading mechanism that needs an overlap of the two characteristics to act. We have not derived that ability, its price, or matter itself. We specify no continuing receiver, counter, request identifier, launch clock, destination or memory in a packet.

| State | Representation | Can affect another job? |
| --- | --- | --- |
| Motion | Two signed amplitudes r and l per site | Yes |
| Loose material | Integer eighths of a dose | Yes, at least eight parts are required |
| Moving product | Number of halves in each direction at each quarter site | Yes, after opposing halves meet |
| Heat | Nonnegative scalar at each site | No, retained for measurement |
| Light | Supplied locally or emitted to either exterior optical exit | Outgoing light leaves this sheet |
| Witnesses | External tables of offers, impacts and paid events | No |

The world is closed to matter. Light and energy can cross the optical boundary. Units are dimensionless.

## One contact

### 1 · Pressure and overlap

Use [Foam's pressure and two-mode load](../../research/aether-foam/src/lib.rs). Before contact let v = r + l and s = r − l. Mechanical energy is v² + s². Incident ray X has energy E = |X|². With signed pressure p = ±1/8 the contact produces

```text
c = (1 − p² E) / (1 + p² E)
k = 2p / (1 + p² E)
v1 = c v + k E                     s1 = s
reflection = (c − k v) X
r1 = (v1 + s1)/2                    l1 = (v1 − s1)/2
g = 2 r1 l1 / (r1² + l1²)           g = 0 at rest
Y = g (v1, s1) / 2                  P = |Y|²
```

The pressure step preserves |X|² + v² + s² including reflection. A free ray carries P away. The load side receives another P. A working, connected load with stock ≥ 8 and P ≥ W spends W = 1/8. Otherwise it spends zero. Call the amount spent J. The immediate restitution R is zero except for an explicit Foam comparison, where R = P − W on a paid load. The load heats the site by P − J − R. The remaining wave preserves both signs and has energy v1² + s1² − 2P + R.

On payment, remove eight parts at the site and add a half moving each way. [Foam](../foam/FIELD.md) exported one unit mass with a two-component velocity. Here the same work drives a symmetric pair along the guide. We give up the direction of that older ejection. There is no source of loose material at the next step.

### 2 · The wave and the bodies travel

The internal modes stream by ±2 sites, then each undergoes the same local averaging with weights d, 1 − 2d, d. Each site takes the difference between the weighted incident energies and the energy of its average as heat. For a periodic ring those local variances sum to the lost mechanical energy. The code reuses [Shoal's smoothing and dissipation](../../research/aether-shoal/src/lib.rs). The baseline d is 1/8. At zero the modes travel without this loss.

There are h quarter-site flights per contact, h in 1 through 8. Let u = h/4, and m be the mass of a full dose. We hold W fixed, hence

```text
m = 2W/u²              K per half = (m/2) u²/2 = W/2
u = 1/2 gives m = 1    u = 2 gives m = 1/16
```

A sweep over h therefore changes speed and mass together. It is a comparison at constant price. For a fixed law, the mass of each part stays fixed.

Opposed packets cancel in pairs. First handle crossings halfway along a quarter-site bond. Next handle the surviving packets that arrive at the same point. Take the smaller count on each side. Surplus packets keep their speed and direction. At position i + b/8 deposit 8 − b parts per pair at i and b at i + 1, with periodic wrap. Even an impact between two samples has a mass budget. Co-moving halves never dissolve from age. In the pass-through control nothing dissolves.

An opposed pair deposits zero net translational momentum and its full kinetic energy K. This follows the bookkeeping of [an inelastic collision](https://openstax.org/books/university-physics-volume-1/pages/9-4-types-of-collisions). The split into internal wave and heat is a further hypothesis. We account for **axial momentum of moving material only**. No axial impulse has been assigned to the ray, the internal modes or the support of the guide.

### 3 · Conversion at the destination of an impact

Pool all deposits reaching one site during this step. If A parts arrive, the available energy is K = AW/8. For A > 0 take the post-transport internal velocity v, retain strain s and perform

```text
c = sqrt(1 − z²)
v2 = c v + z sqrt(K)
Q  = (c sqrt(K) − z v)²
v2² + Q = v² + K
```

We use the square root of energy as a coordinate, related to the use of squared amplitudes in [Smith's discussion of normalized scattering](https://www.dsprelated.com/freebooks/pasp/Normalized_Scattering.html). The signed rotation is ours. The sign is supplied by the material. Opposite translational impulses provide no preferred sign. Pooling also assumes that arrivals share a phase within a contact. The travelling halves carry no optical phase.

Add Q to heat and A to loose material. Reconstruct r and l from v2 and s. The change in motion can be **negative**. With z = 0, the entire K goes to heat. The matched control applies the same attenuation c to v and puts K + z²v² into heat. It holds the braking fixed while removing the coherent return. At A = 0 neither operation runs. Transport ends before the next contact can pay.

At z = 1 the old velocity is entirely removed. Adding a small difference to each old characteristic once gave 0.12499999999999997 at the four-pair threshold. Direct reconstruction gives 0.12500000000000003. [Both evaluations](focus.csv) are recorded with the same incident values. The code compares the result to W directly. Use the flanking rows as controls for a claim at equality.

## Three audits and a bound

Let B be loose parts, F the number of flying halves, M the total energy in the internal modes and H the accumulated heat. Between consecutive observations,

```text
B + 4F                                              constant
(m u/2) (number moving right − number moving left)   constant
M + FW/2 + H + escaped optical energy                initial energy + input light
```

Here escaped optical energy includes both reflection and the free ray. The work J has already become moving stock. Counting it again as expenditure would give a spurious loss. When every launch starts two halves and a landing dissolves two, the number of jobs times eight is the change in flying parts plus the number of deposited parts. Thus with no initial or final flight, a complete history of deposits counts the jobs exactly. A pile of loose material has no such clock.

Since |g| ≤ 1, no load can offer more than one quarter of its local mechanical energy. Once the last light has arrived, U = M + FW/2 cannot increase. Each later job sends at least W out of the free optical exit. So the number of later jobs is bounded by floor(U/W). If U/4 < W there can be no later job even if every remaining fragment returns. One dose carrying W into a motionless sheet falls short by at least a factor of four. For a simultaneous arrival on that sheet the actual offer is z²K/4.

All inequalities here use the two-mode half-conversion load. A surviving directed stream can carry energy indefinitely. The bound limits work. It does not require flight to stop.
