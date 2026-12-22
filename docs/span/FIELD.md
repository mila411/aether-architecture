# The length in the springs

[Span](README.md) · [Read a sample](READING.md) · [At the deadline](PROCESS.md) · [Experiment](../notes/ETHER_SPAN.md)

## What was borrowed

In Chapter I of his [*Treatise on Light*](https://www.gutenberg.org/files/14725/14725-h/14725-h.htm), Huygens uses a row of hard spheres to reason about successive transmission of motion through matter that yields. The general question of which lengths an inhabitant could notice also appears in Poincaré's [*Science and Method*, Book II, Chapter I](https://www.gutenberg.org/cache/epub/39713/pg39713-images.html). Neither source specifies this machine.

The later mathematical reference is the [elastically coupled pendulum model](https://courses.physics.ucsd.edu/2009/Spring/physics221a/LECTURES/CH10_SOLITONS.pdf#page=18), including its [standing sine-Gordon breather, equation 10.142](https://courses.physics.ucsd.edu/2009/Spring/physics221a/LECTURES/CH10_SOLITONS.pdf#page=21). We use only the resting family as a hypothesis for inversion. There is no prescribed contraction, velocity transformation or adjustment of an observer's clock. A radius, a width, the local gates, the record, its attenuation and the constitutive law for moving contacts are choices of this construction.

## No external length in the equations

Each [rotary field](../../research/aether-span/src/field.rs) has unwrapped twist q and rate p. Set inertia and the scale of the restoring potential to one. Fix the endpoints at zero. At interior contact i,

    V(q) = 1 − cos q
    K(p) = p²/2
    G(i) = C [(qᵢ₊₁ − qᵢ)² + (qᵢ − qᵢ₋₁)²] / 4
    q̇ᵢ = pᵢ
    ṗᵢ = C [(qᵢ₊₁ − qᵢ) + (qᵢ₋₁ − qᵢ)] − sin qᵢ.

Each end also owns half its adjacent bond energy. The second polarization b has the same law. For the one-reader coupling test add ρ(q − b)²/2 per contact, including equal and opposite torques. Otherwise ρ = 0. A third rotary component can carry the second endpoint in the [shared experiment](SHARED.md). The recording fields use V = q²/2.

C is a dimensionless stiffness ratio. Embedding adjacent contacts a distance h apart gives a continuum spatial term Ch² times the second derivative. Matching its coefficient to the restoring scale gives M = h√C. In the horizontal variable z = x/M, the continuum equation becomes q_tt = q_zz − sin q. The numerical evolution uses C directly. Its input contains no h. The [reader](../../research/aether-span/src/readout.rs) gets neither C nor the bond number. Elastic energy still encodes the springs.

Changing the embedding to ah multiplies M and all measured lengths by a. The contact equation, initial values at each index, gates, work and every sensor packet are unchanged by induction. A common dilation is invisible here. Changing C with h held fixed is a different experiment. A deformation of some of the contacts is another. No flag in the model calls two geometrically similar histories equal.

The chain, its one-dimensional order, pinned ends, inertia, torque law, relative clock step, distinction of polarizations, energy transduction and choice of a reference potential remain. The availability of this material law is itself a standard. The comparison cannot supply a metre or recover a change of an arbitrary common scale.

## How the points appear

The [bench](../../research/aether-span/src/bench.rs) uses 705 contacts, C = 64 and time step τ = 1/32 through step 1,024 unless a table specifies otherwise. Number the centre 352 in the laboratory. For signed offset j from the common launch point set y = j/R and f = cos²(πy/2) for |y| < 1, zero elsewhere. R = 32 by default.

    q = 0                         p = A f
    b = −bias y f                 ḃ = B f [1 + skew sin(πy)].

No initial twist crosses a ridge. One compact preparation can be asymmetric. It can already have a displaced energy centroid. The [odd drive](ENDPOINTS.md) supplies two opposite lobes. The [two-polarization version](SHARED.md) can reflect a preparation and reverse both twist and rate in the second one. These controls grant spatial information through preparation. Only [standing.csv](standing.csv) starts with the analytic profile at prescribed separations.

Integrate with half a velocity kick, a full position drift and a second half kick. At a candidate reader site the new magnitude must reach π and strictly exceed both neighbours. All three previous magnitudes must be below π. [Every site](../../research/aether-span/src/witness.rs) tests the same rule, using just the adjacent samples of the drift in progress. No timestamp, visit count, previous address, rendezvous or waiting period opens a gate. The code iterates over the array to collect these events. This supplies local comparators at all sites. An eye here means an event in that motion.

For scoring, locate connected runs of |q| ≥ π. Interpolate **the magnitude** linearly in each bond to get the two edge positions. A single interval whose peak stays below 3π gives a ruler. Its span W is the edge difference. In the first experiment D goes from the gate to the edge midpoint. The bench also requires one sensing island with its unique peak at the gate. Later tests measure between distinct simultaneous gates. A world with an existing sensing island and no new gate is different from a world without one. Changing the threshold, the interpolation or the coincidence rule changes the target.

## A whole blank

With acceleration a at the beginning of a drift, its quadratic interpolation departs from the chord by at most |a|τ²/8. Certify a whole step when the greater absolute endpoint value plus this margin is strictly below π at **every contact in every rotary field**. Linear interpolation in space cannot increase this bound. Only a positive margin is a certificate. A failed test can stop early. The recording modes can keep moving throughout. The surveys count full steps between births and exclude the initial quiet period from gap counts.

In [four complete runs](path.csv) a moving window of 49 contacts retained at least 67.81% of the two rotary energies at every sampled step. On samples starting a certified gap the minimum was 79.03%. The best window is chosen anew. This does not exhibit a single persistent carrier. It does leave open an account of matter in which organized motion persisted throughout. Blank refers to the excursion test. Neither energy nor the contact graph has dissolved.

The maximum absolute balance error sampled on those runs was below 0.052 in total energies above 207. The gap certificate applies to the discrete interpolant only. The energy estimates apply at samples. The [independent check](../../tools/check_span.rs) uses a position recurrence on both rotations, reconstructs rate changes from the recorded debit, rechecks every gate and sums each candidate energy window directly. Its input includes the price of writing. It does not independently predict that price.

## Moving the contacts

The [axial experiment](../../research/aether-span/src/stretch.rs) assigns a displacement u to every contact in multiples of its original unknown spacing. Let s = uᵢ₊₁ − uᵢ and λ = 1 + s. Each mass has kinetic energy u̇²/2. A bond with rotary jumps Δqₖ has energy

    U = H s²/2 + C exp(−βs) Σₖ(Δqₖ)² / 2
    ∂U/∂s = Hs − β C exp(−βs) Σₖ(Δqₖ)² / 2.

Apply this tension to the left mass and its negative to the right. The rotary stiffness on the bond is C exp(−βs). The [extra recorder modes](READING.md#writing-a-direction) stay in the contact graph and have no direct axial stress. The strain probe samples the actual adjacent rotary bond energies. Use H = C. The bench maps j to j + uⱼ and interpolates u on partial bonds. Lengths in these tests are relative to the **original** M₀. Time and inertia are unchanged. This is a choice of constitutive law, including the relative price of axial motion.

At rest initially, with β = 1 and no axial drive, the rotary fields alone push the smallest and largest spacings to 0.963227 and 1.039504 through the next measured birth after step 704. With β = 0 they stay at one. For a uniform frozen stretch the local material length becomes M₀ λ exp[−β(λ−1)/2]. A dynamic, nonuniform field need not follow this relation instantaneously.

### A strain sensor at one point

The [first drive](STRAIN_TEST.md) changes axial velocity in a blank after step 704 of run 71. Use a linear velocity gradient flow × 32/76 across offsets ±100, tapering the endpoint velocities linearly to zero at ±300. At β = 0 the fifth birth comes at 780. With flows −0.5 and +0.5, both inputs to the torsional reader match. The actual (D,W) are (1.438,1.418) and (4.313,4.253) against (2.125,2.880). Both lengths shrink or both grow. Each drive costs about 44,322 against an initial 227. These are severe external interventions. At β = 1, flow −0.5, the geometry fails at a nonpositive spacing on step 855, or 1,709 on halving τ. Both [folds](stretch.csv) are retained. These runs check spacing at samples and stop before reading a folded line.

Give the reader the mean λ of the two adjoining springs. The four record components now carry a reference and quantized estimates of D/M, W/M and λ. An unusable shape emits a zero triple and cannot be decoded as a positive span. Compare as read, multiply both lengths by λ, then in a **post hoc** check use the frozen material factor above. The angle and the number of recording components stay fixed. Their directions change, so the later motion can differ from the first instrument's.

| [At the original step](pressure.csv) | Cases | As read | Local stretch | Frozen material |
| --- | ---: | ---: | ---: | ---: |
| β = 0, broad flow | 5 | 1 | 5 | 5 |
| β = 0, local pulse | 14 | 4 | 2 | 2 |
| β = 1/2, broad flow | 5 | 0 | 4 | 2 |
| β = 1/2, local pulse | 14 | 2 | 2 | 2 |

Counts require both signs correct. For a pulse add ±6 cos²(πj/20) within ten contacts of a chosen offset. At offset −19 and β = 0 each sign costs 135. The old and current triples are identical across the two flows. Width grows to 3.304 or shrinks to 2.367. At β = 1/2 the answers depend on the step. In the local pulse trials, nine abstentions at the original step become two at half step. [Try the two signs](index.html#stretch).

## Both feet

[Keep the endpoints distinct from the ruler](PAIR_STRAIN.md). The common preparation is the mirrored pair of run 71 with the same drive sign. The contact count between the two births changes from 34 to 46. During a blank, deposit speed 3 on either side, ramping up over three bonds and down between offsets 44 and 60. Set both sides moving left, or the left half moving right. The two interventions put the same energy into each site. They supply a spatial profile from the laboratory. No later readout receives that profile.

With zero sensitivity the axis evolves independently. For parallel flow its displacement is even, so the displacements of symmetric points cancel in their separation. For inward flow it is odd. All [16 pairs](pair.csv) give different judgments on the two flows. The torsional record cannot respond to this axial change. The rounded foot stretches agree across flows in nine pairs. Earlier launches of the same wave can be distinguished. Every tested spacing in this free-axis trial has a positive lower bound through the interpolated drifts. The double-density control scales the axial velocities and support as well as H. Its energy budget in contact units is different.

[Restore reciprocal coupling](RECIPROCAL.md) from the beginning. For each affected contact with old velocity v and prescribed nonzero profile value a, use sign(a) √(v² + a²). The dose remains a²/2. The intervention is at step 722 or its half-step equivalent. The two readers still write into the same bank. Each flow costs 426.59375 against an initial energy of 337.01639. In [all 28 worlds](reciprocal.csv) both gates reopen simultaneously. At the original step the maximum absolute residual including the external work and heat is below 0.098. At half step it is below 0.025.

| Sensitivity β | End histories that differ across flows at the fifth birth | Stretch bins at 4,096 per unit | Actual changes in parallel / inward flow |
| --- | --- | --- | --- |
| 0, 1/65536, 1/4096, 1/256, 1/16 | Neither | Match | += / =− |
| 1/2 | Left | Match | += / =− |
| 1 | Both | Differ | += / −− |

The table holds at both time steps on this grid. It brackets no universal transition. The gap here is the distance between two actual gates. The laboratory adds a free sample of the two local stretches at the final visit. The torsional decision never sees that sample. All earlier axial histories are common within a pair.

At β = 1/16 and τ = 1/32, the left stretches are 1.000141452 and 1.000133957. Nearest rounding at 32,768 bins per unit yields 32,773 and 32,772. At 65,536 both are 65,545. At 131,072 they separate again. The middle merger disappears at half step. These are different roundings of raw values, with shifted cell boundaries. A sensor keeping the earlier bits could retain an earlier distinction. A local axial velocity, unquantized samples, additional readings or a later exchange change the question. [Inspect the resolutions](index.html#pair).
