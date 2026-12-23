# A mill with no opening signal

[Try the two pasts](index.html#mill) · [Predictions](YIELD.md) · [Order test](ORDER.md) · [Rust](../../research/aether-ebb/src/mill.rs)

A positive deformation can be useful even where waiting for a receipt fails. Give every shock a material with the same yield parameter g > 0. Define useful power, in units where work equals deformation, by

```text
P = max(0, J³ − g³) / 12.
```

The rest of J³/12 becomes heat. No work is put in reserve for a later opportunity. The gradient and the jump change as the light evolves. Each shock operates independently. The laboratory adds the work done in different places. This is an extensive observable. A mechanism for transporting all that work to one address has not been supplied.

During a flight the productive set is given by `(1+m t)(1+n t) < (J₀/g)²`. The quadratic has at most one interior extremum. Splitting there and solving monotone crossings captures even a short productive interval. On each interval integrate the [loss](FIELD.md) and subtract the yield cost times its duration. A drawing corner may subdivide an active interval. The number of integrations is not a physical count.

## Start with separated light

On period ten make a positive triangular pulse of height one and width two. Leave an empty gap d, then make the opposite pulse. Leave the remaining `6−d` empty. Their combined energy is 2/3 and is independent of d. There is no later delivery. Neither pulse alone can move a load at g = 1.5.

Both downward limbs focus at one. The positive leading edge is now at `√(2(1+t))` measured from its foot. Its opposite approaches symmetrically. Put `a=2+d/2`. They meet at `a²/2−1`, when the combined jump is `4/a`. It subsequently falls as `2a/(1+t)`. The mill turns exactly for d < 4/3. With d = 1/2 it starts at 1.53125, stops at two and takes 0.03888166. At d = 5.5 the light still meets, at 10.28125, and the mill stays still. [Fifty gaps](separation.csv)

## One input distribution, different arrangements

On period 2π compare the two smooth launches

```text
minus    −sin x − sin 2x
plus     −sin x + sin 2x.
```

They have the same mean, kinetic energy π and entire velocity distribution. The plus profile is the minus profile at π−x. This reflection reverses the order of velocities while keeping their sign. A reversal of the physical coordinate would also reverse velocity. Each harmonic alone spans only two units of velocity.

Set g = 13/4. The most negative initial slope gives first focus at 1/3 for minus and 16/33 for plus. The latter comes from maximizing `cos x − 2 cos 2x` at `cos x = 1/8`. None of these dates is supplied to the solver.

### Exclude the other shocks

Both potentials are even about 0 and π. For an observation phase strictly inside one half of the circle, a minimizing initial label can be reflected into that half at the same potential and a shorter distance. The velocities there lie between −2 and 1 or between −1 and 2. A shock away from the symmetry axes has a jump of at most three.

At π a label approaching from below needs a positive velocity. In either launch this velocity is at most one. Symmetry bounds the jump by two. Only zero is left.

### The minus history

Let `v(a)=sin a+sin 2a`. Minimize the action at x = 0 over `0 ≤ a ≤ π`. Its derivative is `a/t−v(a)`. The quotient `v(a)/a=(sin a/a)(1+2 cos a)` decreases strictly to zero on (0,2π/3). Beyond that interval v is nonpositive. Thus after the focus the two minimizing labels ±a have `t=a/v(a)`. The jump is 2v(a).

Its maximum is 3.52034519 at `a=acos((√33−1)/8)`. Put q = 13/8. Let l and r be the two roots of v(a) = q in the positive lobe. The actuator turns from l/q to r/q. Integrate `(2/3)(v³−q³) dt` by parts. The endpoint term vanishes because the excess is zero. What remains is `−2∫a v v′ da`, giving

```text
I(a) = a − sin(2a)/4 − sin(4a)/8 + sin a − sin(3a)/3
W    = I(r) − I(l) − q²(r−l).
```

The [smooth result](smooth.csv) is **0.14712843** over laboratory times 0.42819177 to 0.72851738. The [checker](../../tools/check_ebb.rs) integrates the power separately by quadrature.

### The plus history

Here `v(a)=sin a−sin 2a` and the primitive is `cos a−cos(2a)/2`. A nonzero minimizer at zero must beat the label at zero. Substitute `t=a/v(a)` to obtain

```text
a v(a)/2 ≤ cos²a − cos a.
```

A positive incident velocity cannot satisfy this for 0 < a ≤ π/2. From π/2 to 2π/3 the right side is at most 3/4, hence v ≤ 3/π. From 2π/3 to 5π/6 it is at most 3/4 + √3/2, so v ≤ 1.54320. From 5π/6 to π `sin a ≤ 1/2` and `1−2 cos a ≤ 3`. All bounds are strictly below q. The smooth plus history supplies **zero work** at every time.

## Try to destroy the distinction

[Seven resolutions](spectrum.csv) use continuous linear interpolants. At 512 knots the minus profile does 0.14703490 and plus does zero. At 128 knots the [stress sweep](stress.csv) has both working at 2.5, only minus working from 2.5625 through 3.5, and neither at 3.5625. These are sample values. The full [phase sweep](phase.csv) rotates the second harmonic through one turn. Of 64 distinct shifts, 27 operate at g = 3.25. The 65th row closes the plot.

Now launch the second harmonic alone and give it time s < 1/2 to evolve, before its first shock. Invert `x=b+s u₀(b)` and sample the resulting velocity at 256 phases. Add the same `−sin x`, then start the free experiment. The old field is π-periodic. The new probe changes sign over π. Their energy cross term integrates to zero. The signs of the old wave differ by a translation, so the continuous preparations still have equal energy. Small changes across ages in the table come from the sampling of a progressively steeper profile.

At s = 0.1 the [minus launch](memory.csv) does 0.06724459. At 0.22 it does about 0.00020243. At 0.23 neither sign works. There was no loss of energy in the smooth ageing law. The arrangement capable of concentrating the loss at one shock deteriorated. The laboratory supplied this later question and the preparation age. The separated pulses above require neither intervention.

## When can we forget the ordering?

Subtract uniform drift. Put `c=g/2`. On smooth portions the density `(u²−c²)₊/2` has flux `sign(u)(|u|³−c³)₊/3`. This follows by differentiating the flux and multiplying the slope of the density by u on either side of the threshold. Across a standing symmetric shock the difference of fluxes is exactly the mill power. If every shock has this symmetry in one common frame and the velocity tends to zero there, the integral of the initial density gives all the work.

One consequence is a machine that ignores subdivision. A symmetric triangle through `0,A,−A,0` on widths `w/4,w/2,w/4` contributes `w A²(1−z)²(1+2z)/6` for `z=g/(2A)<1`, zero otherwise. Rearrange those triangles or split one into more of the same height. Their primitive minima stay at the seams. The work is unchanged.

On a period of six with unit height, [one tooth and 1,024 teeth](order.csv) both supply 1/2 at g = 1. The first focus moves from 1.5 to 0.00146484375. A separate fixed-price job of 3/4 can be paid by the single tooth. None of the 1,024 can afford it. The analogue sum remembers no count.

The two smooth histories above show the limit of the calculation. A moving shock also transports the clipped energy. The same histogram no longer determines the work. We can forget the ordering in the symmetric family. We cannot drop it from this law of motion.
