# The first return

[Tether](README.md) · [Replay](index.html#path) · [Mechanism](MECHANISM.md) · [All settings](index.html#atlas)

## One lamp and four roads

At mesh 64 the optical preparation `live` has an extra spring that first compresses at section 600. In `once` the laboratory removes it when slack at 686 after the same press. In `late` the spring is fitted when slack at 728 and first compresses at 1049. In `bare` it never exists. The laboratory checks the old event with the [optical road](../witness/roads.csv). The road never supplies a result code to either end.

A **negative** incoming velocity at the local strike represents early compression. A **positive** one represents the other two histories. A readable return is the first actual displacement of the pointer on its returning guide with $|x|\ge10^{-5}$. The original calibration assigns a positive mark to early compression and a negative mark to late or absent compression. It ignores the initial excursion on the outgoing guide. A smaller motion is a blank.

The main run uses four mechanical ticks per optical section. Times below label ends of sections or fractions of them. The bench records the instant of impact separately from the end of its containing tick. The first optical distinction ends at 1495. The next absorption begins in 1974.

## Follow the energy

Use `once echo`. The pointer hits the local striker at 1796.910769, in the interval ending at 1797. Its velocity of $-0.02221813$ puts about $2.46823\times10^{-4}$ units into the striker. The striker launches a wave and comes to an exact stop at 1835.25.

| Section | Event | Where the distinction can still live |
|---:|---|---|
| 1881.25 | The first incident sample reaches the join | A prompt reflection starts back. A second part proceeds to the far end. |
| 1913.25 | The far body receives its first sample | The body moves. A return is already travelling toward the observer. |
| 1954.50 | The far body crosses its centre freely and seats | Its displacement and velocity are both zero. |
| 1956 | The observer is ready | Both shafts, two hands and the pointer have eight zero coordinates. The striker is at rest. The string carries $8.71612\times10^{-5}$. |
| 1965.25 | First input at the near tip | The incoming wave pays for motion of the pointer. |
| 1965.75 | First clear stroke | $x=+1.14296\times10^{-5}$. The pointer has received $1.79830\times10^{-6}$ of work. |
| 1977.25 | The mass moves again | The receiver remained still through the entire reading. |
| 2029.25 | Earliest influence of the distant load on the observer | The first answer is already 63.5 sections old. |

The observer and recipient do not have equal *global* states. The lamp has recoil, heat has left and light can still travel elsewhere. The local claim is specific to the eight coordinates, the ready guide, a spent striker and a seated recipient. [Eight fields](waves.csv) and [independent samples](trace.csv) allow the [reader](../../tools/tether/fields.rs) to recompute the string energy and the motion paid for at each end.

Take [copies](rest.csv) at 1956. Withhold later incident light on each copy. The untouched string reproduces the entire ordinary pointer displacement through time 48. Erasing both travelling components removes $8.71612\times10^{-5}$ of energy and $0.0106621$ of signed momentum. There is no reading. Replacing the far end by a matched load at the cut leaves the first reading intact. Reversing both components preserves energy, changes momentum and reverses the reading. The string carries what the two bodies no longer retain in those coordinates.

## Two indistinguishable loads

Let the strike occupy mechanical tick $k$. Let the spans take $L$ and $R$ ticks. The first wave enters the near cell at $k+1$. The earliest prompt return is at $k+1+2L$ and the earliest response to the far load is at $k+1+2(L+R)$. On the original mesh, $L=336$ and $R=128$. These are support bounds. Motion can arrive before it becomes readable.

At the join $Z$ rises from 8 to 24. Its prompt reflection is $-a/2$. Put a matched sink at the far end. No wave comes back from that end, so the join returns exactly $-a/2$ for **every** incident sample. Now remove the second span and put a pinned mass behind a dashpot of resistance 24 at the old join. Here $g=3/4$, so the same boundary returns $(1-2g)a=-a/2$. The near port has the same input to output law in the two cases, including repeated reflections. Its reading alone cannot tell a longer line with a sink from this shorter pinned termination.

On the ordinary moving `echo` road the near states also agree with the sink and the short pinned end through tick 8116. [Fresh propagation](../../research/aether-tether/tests/flight.rs) first distinguishes the moving remote load at tick 8117. A correct early mark therefore cannot establish that a recipient accepted the report.

## A wave that really came from the recipient

Place the moving end at the old join. For `short` keep $G=24$. For `pure` change only the resistance to $G=8$. Both spans now have $Z=8$. In `pure` the only wave the end can emit is $s/2$, where $s$ is its mean velocity. A pinned mass emits nothing. The term in the incident velocity is exactly zero, and so is the reflection at the join.

| Apparatus on `once` | Far body stops | Both at rest | Line energy there | First clear | First displacement in marks |
|---|---:|---:|---:|---:|---:|
| `echo` | 1954.50 | 1956 | 8.71612e−5 | 1965.75 | +1.143 |
| `short` | 1921 | 1956 | 7.37665e−5 | 1965.75 | +1.059 |
| `pure` | 1920.50 | 1956 | 1.17490e−5 | 1967.50 | −1.118 |

In `pure` the string now carries the mass's own earlier motion. The far body remains seated until 2049.25. The pointer crosses the positive mark later, at 2001.25. The first stroke under the old convention was wrong. On `late` and `bare` the motion does not reach either mark by time 48. The old promise of a useful second report fails even when the path demonstrably carries motion back.

## The delay that cannot fit

Require a whole section of common rest **before the first return to any observer**, and a common section on the first correct clear excursion of all four pointers before the next light. These are four alternative histories compared by the laboratory. They have no clock by which to arrange this themselves.

At mesh 64 the earliest strike tick ends at section 1663.5. The last pointer only becomes ready at 1956. A common delay measured from the end of the strike tick must exceed $1956-1663.5=292.5$. The latest strike ends at 1797. The last whole dark sample is 1973, so that same delay cannot exceed $1973-1797=176$. This already fails before charging for the time to move one mark.

The [independent check](../../tools/tether/ledger.rs) compares these bounds on every one of the nine settings with all four incident directions correct. All nine intervals are empty. The proof concerns a common delay to a nonzero first front and the recorded resets. Variable delays, an empty leading reflection, a different release law or dropping the common-rest requirement change the question.

## Count the misses

The 83 preparations include the 12 additional optical settings retained by Witness. Three settings have no strike. Of 320 paid histories, 97 point in the wrong direction before the striker touches the string. On `echo`, 198 give a correct first mark, 94 a wrong mark and 28 a blank. A further 12 had no strike. The 198 correct marks include two that fail the stricter isolation test.

| Material | First marks | Correct | Clear while the recipient stays seated after joint rest | Correct and isolated before more light | Groups with four correct signs |
|---|---:|---:|---:|---:|---:|
| `echo` | 292 | 198 | 288 | 196 | 6 |
| `short` | 292 | 198 | 292 | 198 | 6 |
| `pure` | 209 | 70 | 209 | 0 | 0 |
| `sink` | 292 | 198 | 0 | 0 | 6 |
| `fixed` | 316 | 220 | 0 | 0 | 9 |
| `slow` | 292 | 198 | 113 | 0 | 6 |
| `short-sink` | 0 | 0 | 0 | 0 | 0 |

The sink and fixed end cannot pass a test that requires the body to have moved. `pure` can appear right after a misdirected incoming strike. “Isolated” also requires that incoming strike to be correct. See [all 15 controls](windows.csv).

On the original `echo` group a simultaneous reading exists at 1966–1973 even though there was no common prior rest. No apparatus in the 1,245 main groups or 140 refinement groups meets the complete requirement. [Reprise](../reprise/RETURN.md) had nine successful groups out of 83 with its matched mass. That was another mechanism with a different travel law.
