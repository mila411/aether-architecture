# A room with two pasts

Construction 47 · [Notch](README.md) · [Move away from the common date](index.html#twins) · [The 236 pairs](states.csv)

A false record might have different momentum, a different spring extension or a slightly different temperature. Give the investigator all the local coordinates at once. Can they still be mistaken?

## Make the last page first

1. Start with equilibrium seed 1206. The recorder is confined in the middle. Let the chamber run for 4,096 ticks without a writing. The spring visits its mark. The recorder finishes in the right well.
2. At that date keep every position. Keep the absolute value of every speed. Keep every visible velocity including the velocities of the hand, probe, receivers, spring and recorder. Reverse only selected **buried** momenta. This is the construction of an alternative terminal condition on the bench. No intervention occurs on either forward path.
3. Invert the steps from the alternative condition by reversing velocities, advancing the same number of ticks and reversing velocities again. Check the recovered start for a confined middle. Replay it forward from scratch. Require a final residual below 10⁻⁸ on every coordinate and the same outside record. Check for both a visit and a half-unit net gain through the full split path.

[All 512 choices](twins.csv) remain. Each block uses mask seeds 16384 through 16511. Allowing changes along the road except at B and in the columns gives four alternative histories passing both negative tests. Restricting changes to the columns gives three. Protecting the first twelve masses of each column gives four. Protecting the first 36 gives two. These counts are a search around one selected endpoint. They do not estimate how often a stranger will mistake an arbitrary thermal chamber.

## Keep 36, change 61

Use the last restriction and seed 16446. The [two histories](witness.csv) have energy 21.779889970771. Reversing a speed leaves the kinetic energy assigned to the terminal copy unchanged. A physical machine for reversing those speeds is outside this experiment.

| Quantity | Original | Recovered start |
|---|---:|---:|
| First arrival | 370 | none |
| Maximum magnitude on the split path | 1.175211 | 0.982987 |
| Largest net gain on F | +0.706389 | +0.175492 |
| Final net work on F | +0.046008 | −0.379973 |
| First ridge tick | 1,049 | 1,226 |
| Number of ridge crossings | 5 | 7 |
| Final x | +1.627615 | +1.627615 |
| Final p | −0.231236 | −0.231236 |

The constructed end states agree exactly in every local component by definition. In the Linux archive the second forward replay differs from its target by at most 5.52 × 10⁻¹⁴. A second solver in absolute coordinates returns both targets with maximum residual below 4 × 10⁻¹³ on the native check. The [initial and final values](states.csv) are supplied to full floating-point precision. The argument by itself concerns the specified reversible model. The two numerical replays check how closely that construction is realized.

## What can be learned by waiting

We allowed twelve readings. They are the strain and scaled speed at B, X, U, V, F and the recorder. For the [window test](windows.csv) start from the two explicitly constructed end states. Walk in either direction and stop at the first tick where the maximum absolute difference among the allowed readings **exceeds** a tolerance. A tolerance is a bound on the difference. It does not imply that a rounding bin contains both values.

| Allowed coordinates | Tolerance | First offset into past | First offset into future |
|---|---:|---:|---:|
| Entire chamber | 10⁻⁶ | 0 | 0 |
| All twelve local readings | 10⁻⁶ | 247 | 247 |
| F alone | 10⁻⁶ | 276 | 276 |
| Recorder alone | 10⁻⁶ | 281 | 281 |

At least a short window follows directly from locality. At the common date the first changed speed is at least 37 edges from the road. A road colour pass can carry a disturbance at most one column edge. There are three passes a tick. The extra bodies touch no column directly. Twelve ticks in either direction therefore leave every road reading identical in exact arithmetic. The much longer measured windows include small signals and finite precision. At zero tolerance even the first changed local bit going backwards moved from tick 168 on Linux to 167 on the native check.

A rule supplied only the common instantaneous readings must make the same decision in both histories. If it asserts that a visit occurred it fails in one. If it asserts that no visit occurred it fails in the other. Access to the buried momenta, earlier records or sufficiently long observation changes the question. See [the separation](distance.csv) and compare [Cradle's five dates](../cradle/BLIND.md).
