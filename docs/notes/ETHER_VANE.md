# Vane · Which side remembers?

[Observatory 16](../vane/index.html) · [Construction 08](../vane/README.md) · [Initial protocol](../vane/PROTOCOL.md) · [The previous instrument](ETHER_ACCORD.md)

The instrument can lose the difference between its two sides and continue to act on the difference between two days.

In one preparation we sent four flashes into a junction, two through each of two openings. The second pair could repeat the first order or reverse it. At a third opening, the first inquiry returned 36.28% of its energy after a repetition and 88.11% after a reversal. Exchange both pairs. The sign of the internal displacement changes. Every reading at the third opening survives.

Here a *reading* means motion of a local piece of material or signed light escaping from it. A *comparison* means that two supplies of the same energy have different physical consequences depending on a relation between them. The words same and reversed belong to the laboratory. There is no comparison instruction in the junction.

## What we took away

[Accord's hybrid](../../research/aether-accord/src/circuit.rs) used equal taps, a quarter turn and an assignment of outgoing light to actuators. Its [writer](../../research/aether-accord/src/register.rs) took the surplus from a particular difference port. It had already forgotten how the reference became a reference.

We kept the section that light can move. We built a new [body](../../research/aether-vane/src/lib.rs) out of three such sections. Each opening, here called a mouth, can receive, release, hold and turn light. With empty neighbouring space, an exit is lost to the world. With a lead attached, its light travels to the other end. The body at that end can scatter some of it back.

For a single light supply, the apparatus has three ways out including reflection. Nothing selects a pair for comparison, supplies a relative quarter turn or directs a chosen fraction towards a chosen neighbour. There is still exact mathematics in this world. We supply three mouths, a rule for scattering, two polarizations, incident light, finite links and a contact schedule. The equality of two untouched mouths follows from exchange symmetry. We have yet to grow the openings themselves.

## What the light moves

[Maxwell, article 792](https://en.wikisource.org/wiki/A_Treatise_on_Electricity_and_Magnetism/Part_IV/Chapter_XX) relates the propagation of a wave to pressure. [Julius O. Smith III, Digital Waveguide Theory, equation C.123](https://www.dsprelated.com/freebooks/pasp/Digital_Waveguide_Theory.html) gives the normalized scattering matrix used here. [Del Bino and colleagues](https://arxiv.org/abs/1607.01194) report symmetry breaking in counter-propagating light in a nonlinear resonator. Their experiment gives us a reason to ask what a small imbalance can do. The mechanism here is a different, invented material.

Each signed field consists of two complex amplitudes. Its squared norm is energy. At a mouth let $q$ denote displacement, $p$ momentum and $h$ the held field. Let the three incoming fields be $u_i$. During one collision set

$$
w_i=\exp(gq_i), \qquad
v_i=2w_i\frac{\sum_j w_j u_j}{\sum_j w_j^2}-u_i.
$$

A common factor in the weights cancels. Rust subtracts the largest log weight before exponentiation. The bench supplies a common response $g$. Positive response allows an illuminated exit to win more light. Negative response lets a mouth lose weight as it moves. Zero response keeps the weights fixed while the phases and tails still move.

The scattering matrix is $2P-I$ for the orthogonal projection onto $w$. It is symmetric and squares to the identity. The common mode and its complement have opposite signs. This exact sign relation is still a constitutive assumption. The three outgoing powers sum to the incident power. A single input at equal weights reflects one ninth of its power and sends four ninths to each other mouth **before** work and storage. These numbers follow from the three-way boundary condition. The full apparatus includes different moving sections on the exits, so the symmetry of this matrix alone establishes no reciprocity theorem for the whole instrument.

Pass each $v_i$ through its own [Accord section](../../research/aether-accord/src/lib.rs) with no side drive. Write $E=\lVert v_i\rVert^2$ and $\lambda=1/256$. The instantaneous impulse is

$$
c=\frac{1-\lambda^2 E}{1+\lambda^2 E},\quad
k=\frac{2\lambda}{1+\lambda^2 E},\quad
v'=(c-kp)v_i,\quad p'=cp+kE.
$$

Use the old $p$ in both expressions. The section mixes the resulting light with $h$ at power fraction $1/4+\cos(q/2)/8$ and turns the emerging field by $q$. This inherited cavity law still assigns a local storage fraction. It does not divide the beam between two paths. Advance $q$ by $p'$, retain $3p'/4$ and export $7(p')^2/16$ as heat. The work step conserves $\lVert v_i\rVert^2+p^2$. The accounts also include held and travelling light. A resting position carries no potential energy. Changing a weight has no additional thermodynamic cost in this model.

## A side can win

Illuminate B once with amplitude $10^{-4}$. Only A shines thereafter. In the [single body](../vane/choices.csv) at $g=1$, the opening front sends more energy to C than back to B. After four further contacts the difference $q_B-q_C$ is approximately $-8.19\times10^{-11}$. For A alone, the ratio of the next scattered powers at B and C is $\exp(2g(q_B-q_C))$. It acts on the same mouths that set it.

After 1,194 common fronts, C would for the first time take over 90% of the next side power from A alone, before the moving sections. After 4,096 common fronts and 1,024 dark contacts, the gap is about −46.48. The opening cost $10^{-8}$ units. The subsequent illumination cost 4,096. The tiny asymmetry is a seed. It does not supply the work of amplification.

- [With equal opening flashes](../vane/index.html#lean) the two sides stay tied. At zero gain they retain a tiny displacement with equal scattering weights. At gain −1 the small gap in this run closes in floating point.
- Let the weak flash overlap A. Reversing the sign of that flash reverses the preferred side. Give it an orthogonal polarization and it loses this first-order interference effect. Pulses of equal energy can leave different histories.
- [In a triangle](../vane/triangles.csv), lengths 2, 2, 2 and a single illuminated exterior give no preference. With lengths 2, 3, 2 the local weights first predict over 90% for one side after contact 1,686, then retreat. Actual arriving waves can interfere at that junction. A lead can supply an apparent direction.
- The two smallest isolated seeds, of amplitudes $10^{-10}$ and $10^{-8}$, leave no resolved gap by contact four. We make no small-noise limit claim from those rows.

A rounding error can also serve as an uninvited source. In binary64, sum $2^{-53},1,-1$ from the left and then exchange the last two terms. The first sum is zero and the second is $2^{-53}$. Sorting by magnitude alone left that tie unresolved. The junction now cancels a tied, opposite leading pair first. [The regression](../../research/aether-vane/src/lib.rs) exercises all permutations and both signs. The original measured sweeps were unchanged by this correction.

## An observer has no permanent left

Let $S$ exchange B and C, their motion, their incident light and any corresponding flights and neighbours. Both the projection and the three local work updates commute with $S$. The local record at A is invariant. Starting from exchanged worlds and giving A the same input therefore produces the same next record at A. Any policy that selects the next common question from that record selects the same question again. Induction gives equality at every encounter.

This argument survives an observer that can see the full phase of its own outgoing light and the entire state of its mouth. It fails if the observer can address an individual side, receive a side label, or consult a second asymmetry that was held fixed when the world was exchanged. It also shows why exact symmetric rest cannot manufacture an unaided first choice. [An adaptive sequence](../../research/aether-vane/tests/relations.rs) tests the induction in Rust.

The useful question is whether one asymmetry can encounter another. Their relation can survive the exchange even though the sign of each one changes.

## Give the old instrument another past

[Recreate the opposed illuminations](../../research/aether-vane/examples/testbed/past.rs) of [Accord](../accord/orientation.csv). In one preparation a single front is displaced by $10^{-8}$ of a turn after 128 opposed inputs. In the other, exchange the two inputs and negate both. Count 512 contacts including the changed front, then 1,024 dark contacts. The old paths rest at 61.45754 and 58.31595 in one order or the other. Both writers read 8.67221.

First put the writer and both paths on the same body. A common light fails to label the two pasts. Now construct a bridge. Seat the writer at A's exterior. Mount the two old paths on the neighbouring bodies at their mouths facing A. The remaining two mouths at A have already met two unit flashes one contact apart and 640 more unit fronts at the common opening. Reverse the order of those first flashes, or send them together. The three leads have length two.

This is a **laboratory transplant**. We count the old illumination, the new preparation, the energy discarded when mounting the pieces, and one unit of inquiry. Together they cost 1,923. The [drained control](../vane/legacy.csv) removes the remaining momentum and held light, conserving the positions. Removing this energy costs less than $3\times10^{-82}$ in either ordered bridge and about $7.36\times10^{-61}$ for simultaneous preparation. The old calibrated apparatus is used only to prepare the old material.

| Preparation of the bridge | Energy out of A for the positive old gap | Energy out of A for the negative old gap |
| --- | ---: | ---: |
| B then C | 0.485024 | 0.301426 |
| C then B | 0.301426 | 0.485024 |
| Together | 0.018749 | 0.018749 |

These are the [first possible remote returns](../vane/index.html#past), four contacts after the inquiry. They include any local tail. Before that return both ordered cases have emitted 0.095002 at A. The writer's own momenta at the first return differ too, 0.003394 and 0.002716 for the first row. Wait through contact 256 and the total common energies are 0.9995974 and 0.9995981. Measuring only the totals can nearly lose the distinction.

Increase the old dwell to 544. Both gaps are still very close to ±π. The [first row changes](../vane/drift.csv) to 0.29977 and 0.39791. Even an observer granted an instant of measurement could get the orientation wrong by carrying the earlier rule into this history. The time and common displacement of the old apparatus mattered.

## Build again without the transplant

Use one continuously exposed Vane. Put two flashes of amplitude 8 at the side mouths, one at each, eight contacts apart. Leave the supply dark for 1,024 contacts. Give the body a second pair. Leave it in the dark again. Then send one unit through A. In the [working example](../vane/alone.csv) $g=-1$. This choice followed a sweep. The [scoring rules](../vane/OPERATION.md) were written before the follow-up trials.

| Earlier | Later | First $q_B-q_C$ | Travel of A during second pair and rest | Second output at A | Next unit returned to A |
| --- | --- | ---: | ---: | ---: | ---: |
| B C | B C | −0.50623 | 1.49086 | 47.6113 | 0.36279 |
| C B | C B | +0.50623 | 1.49086 | 47.6113 | 0.36279 |
| B C | C B | −0.50623 | 2.21516 | 70.7293 | 0.88113 |
| C B | B C | +0.50623 | 2.21516 | 70.7293 | 0.88113 |

This time the bodies never stop to be mounted, drained or reoriented. The first pair leaves about $8.38\times10^{-181}$ of kinetic and optical energy. Position remains. The second pair already sends most of its 128 units to different destinations in the two cases. The last unit of light makes the distribution available to a subsequent user of the junction. All four side flashes cost 256. The meaning assigned to a majority and the grouping into pairs are laboratory choices. The body has neither a majority detector nor a signal that the past has ended.

In one isolated body hit at only one mouth per contact, the power sent to each exit is a squared real coefficient times the incident energy. The work step acts **before** the held field is mixed in. Hence the mechanical history depends only on incident powers and the sequence of mouths in this case. Arbitrary carrier phases can still change signed outputs. Over a finite interval they can change how much optical energy remains held. The argument does not apply to coherent simultaneous inputs or to light returning over other paths.

| New paired histories | Majority during the second pair | Majority on a later inquiry |
| --- | ---: | ---: |
| Independent carrier phases and polarizations | 128 / 128 | 128 / 128 |
| Also change both separations and waits | 128 / 128 | 128 / 128 |
| Also vary both amplitudes and gain by up to 5% | 117 / 128 | 119 / 128 |
| Wider changes and short waits | 61 / 128 | 40 / 128 |

A success requires both orders to send a majority the expected way. [This is a finite challenge set](../vane/range.csv), with a deterministic supply generator. These counts are not probabilities of success. In the widest set old light may still be present. Some common totals then exceed the energy of a new inquiry. Make either pair simultaneous with identical carriers and the two labels no longer produce different outcomes.

### A distinction strengthened by use

The [read sequence](../vane/index.html#read) costs one more unit each time. In one fork we preserve the original positions. In another we equalize the side positions while preserving the sum of their optical admittances. Both forks start at rest and receive light only at A. The first common field traces agree within $1.3\times10^{-16}$. With all else equal the second trace already differs. On read 52 the majority destinations disagree. On read 512 the returned energies are 0.333327 and 0.999939. Simply exchanging the sides instead gives zero field difference throughout.

[The calculation](../vane/RETURN.md) explains the two limiting distributions in a fully relaxed material. For the intact repetition, the gap before read 512 is only $-1.92\times10^{-5}$. For the intact reversal the corresponding gap is −1.14555. The latter has a substantial internal difference even as almost no common light reaches either side. A memory can fade in the material or lose its optical access.

There are limits to both statements. With [larger inquiries](../vane/wear.csv) the first gap can become exactly zero in the machine. A finite fully relaxed unit inquiry preserves the sign in the real-valued equations. Moving from an unbounded log weight to $L\tanh(gq/L)$ [spoils the operation](../vane/saturation.csv) even though the initial slope is the same. At $L=3$ the two first returns are 0.17538 and 0.44321. Both now send most light to the sides. At $L=4$ the reversal returns 0.62616.

## When another body listens

Join the common openings of two bodies with one [bidirectional lead](../../research/aether-vane/src/bond.rs). Supply the same two pairs to the near body. The far body has no separate source and no start instruction. With both responses negative and a flight of two contacts, its two exterior mouths together release 44.012 units on repetition and 66.598 on reversal during the second episode. One of its own exterior displacements advances by 0.68816 or 1.0412. It can receive a distinction without receiving a name for either side.

It also sends back 3.9172 or 13.609 units. The near mouth's travel changes from 1.49086 to 1.5019 in one history and from 2.21516 to 2.5130 in the other. At the twelve [tested lengths](../vane/paired.csv) with amplitude 8 and separation 8 the far majority test succeeds twelve times with the same material. It requires the two far exits together to release less than 64 units on repetition and more than 64 on reversal, measured against the 128 units supplied at the near end. Change only the far gain to +1 and four of those twelve fail. In each case light is counted at each crossing of the lead. Crossings are internal transfers and cannot be added to the external dose.

### The observer can disagree with its surroundings

In the [triangle](../../research/aether-vane/src/triangle.rs), the two other bodies receive the flashes on their exterior mouths and send light to one another as well as to A. Take gain +1, amplitude 4, separation 2, equal two-cell leads and 1,024 dark contacts between episodes. Compare the travel of A's free mouth during the second episode, including 512 dark contacts. The following [interventions](../vane/orders.csv) act at the boundary between episodes. The first row runs uninterrupted.

| What can retain a difference under exchange? | Repeated | Reversed | Repeated minus reversed |
| --- | ---: | ---: | ---: |
| Everything | 0.47504 | 0.39668 | +0.07836 |
| Resting positions only | 0.47504 | 0.39668 | +0.07836 |
| Only the observer's two side positions | 0.41078 | 0.44707 | −0.03629 |
| Only the neighbours' positions | 0.49059 | 0.38597 | +0.10462 |
| No odd position | 0.42723 | 0.42723 | 0 |

To suppress the part of a position history that changes on exchange, replace each coordinate and its exchanged mate by their mean. The symmetric parts remain. This intervention is external. A acts in opposite senses depending on where we allow the difference to remain. The sign in the intact network need not be the sign that the observer's own history would have supplied.

Darkness at the boundary can also conceal continuing motion. After 4,096 common inputs to a positive-response triangle, 16,384 dark steps still leave 2.5434 units inside. About 0.727 is in flight and 1.817 is held. With bounded log weights of width 4, less than $10^{-290}$ remains at that time. [These are observations at a finite horizon](../vane/darkness.csv). They establish neither perfect trapping nor exact extinction.

## Give the light a job

[Three processes](../vane/PROCESS.md) use a triangle to allocate one action. Out of 810 positive test offers on a coarse grid, 458 buy no action at either worker, 344 buy several and eight buy one. Every one of the eight also has an earlier unsolicited action. A finer grid finds clean single actions in a narrow interval. Let the successful worker stop just before delivery, or let it act while all its outward light is absorbed. For the specified cut the remaining processes receive the same record. A retry that repairs the loss in the first world duplicates the effect in the second.

Even the retry that buys nothing can change the next job. This is the same property for which we kept the junction. An encounter can matter after the light and its momentum have gone.

## What remains to take away

The common observer has a physical mouth. It need not know the order of two arrivals. We still know that a later flash entered the same mouth as an earlier flash. The next experiment can let the contacts themselves come apart and re-form. Would the medium then compare two histories, or would the experimenter be the only thing holding the two occasions together?
