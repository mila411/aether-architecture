# A return without another launch

[Temper](README.md) · [Replay](index.html#unwind) · [All meshes](unwind.csv) · [Recorded departures](release.csv) · [Preparation](../../research/aether-temper/src/cases.rs)

## Start without a loaded surface

Set every displacement, elastic strain, heat and wave cell to zero. Give C the one initial relative speed 7.212178426. Its reduced mass is 4, so the prepared energy is about 104.031. No other velocity is present. Use the [ordinary contact](MECHANISM.md) with these changes.

| Element | Change |
|---|---|
| A | Return spring 2, cold flow rate 2 |
| B | Return spring 2, cold flow rate 1 |
| C | Return spring 1/4, reduced mass 4 |
| Lines | Impedance 4, A to B flight 4, C to B flight 12 |

The free chamber runs continuously. A first wave from C reaches B, and B sends motion to A. When both B records are blank and A's positive offset is shrinking, take an exact copy. In the copy only, suppress **future sub-yield flow at A**. No mass is fixed. The velocities, loads, all waves, temperatures, cap and current energy match at the split. The laboratory chooses the split retrospectively. A never learns that it was copied.

### The chronology

One time unit is 1,024 updates at $q=16$. A mark is entry into $x\ge1$ or $x\le-1$, with $|x|<1$ blank. The hand reads $y$, the offset is $p=y-e$. A return requires a blank and re-entry with the original sign. There are no event labels in the dynamics.

| Update | What the record shows |
|---:|---|
| 441 | C slides. In a [constant-cap comparison](SEARCH.md) no head slides. |
| 12,657 / 12,917 | B writes negative hand and offset marks. |
| 17,045 | A's offset first enters the positive band. |
| 17,241 / 17,385 | B loses its hand and then its offset mark. |
| 19,968 | Copy at time 19.5. A has $p=2.328872$, $e=-0.029759$. B has $y=0.294684$, $p=0.252097$. |
| 19,969 | The first unequal departures leave A. |
| 21,402 / 21,611 | Departure updates for the two later B crossings. A still has $p=1.695241$ and $1.571943$. Both creep increments are negative. |
| 22,566 | A's free offset falls below +1. Its held counterpart stays at +2.328872. |
| 24,065 | The unequal departures first reach B after 4,096 steps. All B states were identical through 24,064. |
| 25,498 / 25,707 | Only the free B regains its negative hand and offset. |
| 26,663 | Earliest possible changed B motion if the copy were taken only at A's loss. |
| 27,095 | A enters the **negative** offset band. Its first loss did not clear every future mark. |
| 28,672 | End of the short comparison, immediately before the earliest second A loop from the original preparation. |

The free hand spends 1,437 steps back in its first sign, the offset 1,399. Peak hand displacement along the original negative sign after the earliest changed arrival is **1.050992** with A flowing and **0.880564** with its flow stopped. In the free chamber A and B reach at most 17.70% and 42.34% of their instantaneous caps through this window. The moving contact can lose its mark without gross sliding.

### The sign of the first difference

At the first affected step neither A contact reaches the cap. Write $M=m+h(R+d+hk/2)$, $P=mv+h(D-ky)$ and $u=K/(1+hr)$. Its departure depends on the speed

$$
v'(u)=\frac{P-hue}{M+h^2u},\qquad
\frac{d v'}{du}=-\frac{h(Me+hP)}{(M+h^2u)^2}.
$$

Here $Me+hP<0$. The flowing contact has the smaller $u$. Its velocity and departure are more negative. The chamber has no branch that detects an erasure, emits a notification or sends the old sign. The useful wave leaves **during** unloading. An intervention begun only once A is blank cannot affect these two returns in time.

B takes +0.738449 units of net port work between update 24,065 and its returning hand, including both endpoints. This is the net work through both ports. C's tail is still present and agrees between the copies over the short window. A's response is causally necessary in this comparison. The entire amount cannot be assigned to A. Physical heat stays local.

### Changing the question changes the answer

Extend both copies through time 96. The stopped copy first enters B's opposite hand band at 31,818. The free copy follows at 33,541. The stopped copy never recovers the original negative hand through this horizon. It **does** write again. Consequently the strict question “one original return versus no other entry at all” now has a negative answer. With zero initial line strain the flowing world's [long-time limit](BUDGET.md) is zero.

~~~sh
cargo run --release --offline --locked -j 1 -p aether-temper -- case unwind 16
cargo run --release --offline --locked -j 1 -p aether-temper -- case unwind 16 96
~~~

[Controls and failed candidates](SEARCH.md) · [What B can know](ORIGIN.md)
