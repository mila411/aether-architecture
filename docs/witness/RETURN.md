# The hand and the memory it spends

[Witness](README.md) · [Flight plan](FLIGHT_PLAN.md) · [Watch the return](index.html#flight) · [Listen to the pipe](index.html#wire)

A rotor can lose a distinction because the observer never let it acquire the distinction. This makes a poor test of forgetting. We tried contact from birth, then made the pointer engage the same contact only on its way to a stop.

## Rubbing from birth

Let a hand of effective mass 1 move against a spring of stiffness 4. Put one hand on each balanced pair. The current shaft speed is $W$, the hand speed $u$, and the friction limit $f$. Over a step $h$ apply a one-way impulse

$$
J=\min\left(fh,2W,\frac{\max(0,W-u)}{1/2+1}\right).
$$

Apply $W'=W-J/2$ and $u'=u+J$. The shaft loses $J(W-J/4)$. The hand gains kinetic energy $J(u+J/2)$. The rest, $J(W-u-3J/4)$, becomes heat. A return to the seat dissipates the hand's remaining mechanical energy. Between impulses the hand follows its harmonic arc.

The finite stop is important. When $2W$ is strictly the active bound the pair reaches zero by exhausting the available impulse. At this point $u+2W<0$. In the absence of further input the hand seats within a quarter-period. No tolerance test turns a small speed into zero. The [tests](../../research/aether-witness/tests/contact.rs) include a speed of $10^{-36}$ that must survive a fractional payment.

Compare the early-only and late-only preparations at 64. The [records](loss.csv) count different hand states after each interval through section 3072.

| Friction limit | First hand difference | Different sections | Both ports quiet | Difference returns to a hand | Last joint rest begins |
|---|---:|---:|---:|---:|---:|
| 0 | None | 0 | — | — | — |
| 0.001 | 1495 | 273 | — | — | — |
| 0.01 | None | 0 | — | — | — |
| 0.1 | 1458 | 684 | 1803 | 1974 | 2313 |
| 1 | 1458 | 303 | 1609 | 1974 | 2126 |

At 0.01 the first hand moves almost 0.005 in each run. When the incident histories differ, both first shafts are comfortably above the friction bound and deliver the same capped impulse. The second pair never starts. The final first speeds differ by nearly 0.000119. There is motion without any difference in the two hands' records. At 0.001, the second pair starts three times on each road. Emptying it changes where subsequent light is stored.

At 0.1 and 1 the moving hands, both shafts and their later return to exact rest differ from the zero-friction control. In all 68 preparations with distinguishing light, the hands differ, reach joint rest, differ again and finally seat by the cut. At 1 the uninterrupted quiet stretch at 64 is 1609–1973. These stronger contacts both prevent the original switch to the second pair. We cannot attribute the loss to reading a completed two-shaft record on those runs.

## A brake that waits for evidence

[Flyback](../../research/aether-witness/src/flyback.rs) starts with the [original pointer](POINTER.md). Neither shaft rubs against a hand while the pointer is on its first drive. Once the pointer leaves the lip it flies under its own spring. Its flight opens the rubbing contact. The wheel motion can now be spent without changing that throw. At either stop the striking energy becomes heat. The pointer releases its strain down the same return guide from either height. Its remaining energy goes to heat at zero. The mechanism is then ready for another stroke.

For the primary split, the guide at the beginning of each mechanical interval controls the rubbing pressure. The opposite convention samples it at the end. Disconnected hands continue moving under their own springs. The experiment compares the first release, contact time, site and dissipated energy against a simultaneous unbraked calculation on the same light. The unbraked copy is outside the apparatus.

| Section at 64 | Removed after the first compression | Fitted after the gap closed |
|---:|---|---|
| 1458 | First changed absorption | First changed absorption |
| 1495 | Last sample of that burst | Last sample of that burst |
| 1536 | Pointer leaves the lip | Pointer leaves the lip |
| 1537 | First friction transfer | First friction transfer |
| 1628, 1632 | T empties, then R | T empties, then R |
| 1665 | Still flying | Hits the roof |
| 1677, 1681 | T hand seats, then R hand | Same seats |
| 1797 | Hits the lip | On the return guide |
| **1956–1973** | **Seated, both shafts and hands at rest** | **Same local state** |
| 1974 | R turns again | R turns differently |

At pressure 1 the two outputs differ **before** the mechanical state coincides. Check all eight numerical entries in [the guide trace](guide.csv) at every common section. They are the two spins, position and velocity of the pointer, and position and velocity of each hand. All eight are positive binary zeros in both histories. Both guides are in drive, the friction contact is disengaged, the constants agree, and neither incoming plane carries energy. There is no memory of the last stop in the returning arm. The two different earlier impacts are present only in the external record and the other physical degrees of freedom.

An observer first admitted to this contact during those 18 samples has the same input in either history. Any rule of those local values must choose the same answer for both. A witness that kept the first impact has different information. The distinction depends on what survived the act of reading and who could keep it.

A return from rest at either stop takes $\pi/(2\sqrt{0.4})$ time units. The later impact at $1796+64(0.01423077)$ in section units gives a seating time just inside section 1956. The first common state lasts 18 sampled sections. Both clutch orderings and one, two and eight mechanical subdivisions give the same first contacts and shared interval at 64. The optical discretization is held fixed in this test.

All 68 wide settings reach common rest before the next light at pressure 1. This count includes settings where the two initial words already agree. The 18-section example is a stronger case because the two actual first words differ. At 0, 0.01 and 0.1 none of these 68 reaches this complete common rest in the gap. The narrow histories have no distinguishable burst.

## One light, two recoils

In the quiet interval, subtract the late history from the early-only one. The lamp's axial momentum differs by $-4.70416\times10^{-7}$ and the heat by $-3.76417\times10^{-6}$. Heat has no route back to the hand in this construction. Translation does.

At the end of that interval keep each lamp's body in place and exchange the [absorbed suffixes](cross.csv) between two copies. There is still only one original emission per history. This is a boundary intervention by the bench. No mechanical observer can order the exchange.

| Body | First R with early-only light | First R with later-only light |
|---|---:|---:|
| Early-only | 0.0002490614112454261 | 0.0002487807328413834 |
| Later-only | 0.0002490614103302993 | 0.0002487807319272878 |

From rest, the first plane of energy $e$ yields $R^2=e-e(P+e/16)/64$. For identical incoming energy,

$$\Delta(R^2)=-e\,\Delta P/64.$$

At 1974, matching the early-only light still leaves a speed difference of about $9.15\times10^{-13}$. Equalize the translation as well in a test copy and the first speeds agree exactly. In all 272 combinations the peak first speed stays below 0.15, far from the 0.32 switch. The second pair remains empty and the pointer stays seated. A difference in the lamp can become measurable by the laboratory without supplying the observer a second experience.

## What reaches another process?

A `LIP` contact emits one `PRESS` in the reader. A `ROOF` contact emits none. No timestamps, identities, counter, timeout or final status reach that process. The physical strike and the work of interpreting a word are distinct. We charge the strike. The external pipe, translation into text and retention of a log sit outside the medium.

| Road and pressure | Strikes through 3072 at 64, L for lip and R for roof |
|---|---|
| Bare, 0 | 1664R · **2138L** · 2380R · 2626R · 2878R |
| Bare, 1 | 1664R |
| Removed, 0.1 | **1797L** · 2065R · 2312R · 2596R · **3055L** |
| Removed, 1 | **1797L** |

A spring that was never fitted gets credit. A spring that is gone gets credit twice. Increasing the load can suppress both errors in these preparations. The same change removes the motion that might have told a later witness what happened. The [complete sequences](words.csv) describe a finite laboratory run. They give no guarantee of exactly-once delivery.

## The same word from every past

We noticed a regularity after the runs. Take the 68 settings with a distinguishing optical burst, all four histories in each, the original order of contact and one mechanical step. This makes 272 histories per pressure. Through time 48, the first stop and the friction setting suffice to reconstruct every subsequent stop **in order**, with the dates left out. The first release, impact section, side and heat agree across pressures within every history. A further 80 histories with different orders or subdivisions follow the same two sequences per pressure. They are controls on the same roads.

| Pressure during flight | First lip, 143 runs | First roof, 129 runs | False report on bare, out of 68 | Two reports on removed, out of 68 | All four counts correct, out of 68 |
|---:|---|---|---:|---:|---:|
| 0 | `LRRRRR` | `RLRRR` | 68 | 0 | 0 |
| 0.01 | `LRRRR` | `RLRRR` | 68 | 0 | 0 |
| 0.1 | `LRRRL` | `RRR` | 9 | 46 | 0 |
| 1 | `L` | `R` | 9 | 0 | 9 |

Here `L` and `R` name the positive-energy strikes at lip and roof. A correct set of counts is one `PRESS` each for the permanent and removed springs, zero each for the fitted and absent springs. The lab can count to the cut. The mechanism has no such counter.

At pressure zero **every one of the 272 histories sends the same six bytes** through the positive reader, `PRESS` followed by a newline. In 59 of the 68 bare runs the roof was struck first. That correct first answer became a false positive on the next contact. An observer that retained the full sequence could still tell the two initial outcomes apart. The positive stream alone cannot do that. Interarrival times and the instant of arrival lie outside this comparison.

At pressure one the removed and fitted springs hit opposite stops in nine settings. They both hit the lip in 37 and the roof in 22. All 68 pairs reach the common mechanical rest described above. Only nine lose a distinction that had actually left as two different words. Braking stops the second attempt even when the first was wrong.

[Try all 1,088 primary sequences](index.html#wire) · [Recompute from contacts](../../tools/witness/claims.rs) · [Run the pipes](../../research/aether-witness/tests/wire.rs)

[Exact intervals](flight.csv) · [Rubbing motion](trace.csv) · [Lifetime of the hands](hands.csv) · [Check the numbers](CHECKS.md)
