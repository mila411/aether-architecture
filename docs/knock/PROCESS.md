# Two contracts for the same optical boundary

[Knock](README.md) · [Measurements](READING.md) · [Policy before the process run](SERVICE.md) · [Writer design](SUMMON.md)

## Keep the peer or replace it

A process sees four signed integers per line. They are the two offers and the two received amplitudes in the current slot at gain 4096. Input begins at admission. An old observer's drive, a clock value, position and all rotor coordinates stay in the parent. The [judge](../../research/aether-knock/src/protocol.rs) answers once per line. It can wait. It can decline. Its decision concerns whether the old site was already above one at admission. This label happens to separate the fitted histories.

On the [two histories](READING.md#the-answer-that-arrived-before-the-question), the available data through slot 2 are the same ordered input in both worlds. A deterministic judge that must decide at that point can only make the same decision. A randomized judge with independent randomness would have the same distribution of decisions. Neither can always choose correctly on that pair under this interface.

| Rule in the matched trial | Turning world | Residual world | Cost observed through slot 95 |
| --- | --- | --- | --- |
| Trust first light | Keep at 2 | Keep at 2 | In II neither site is above one for 96 slots. |
| Replace on first light | Replace at 2 | Replace at 2 | In I both are above one for slots 19 through 60. |
| Wait one more | Keep at 3 | Replace at 3 | Correct for the fitted pair, late for the original deadline. |
| Test the sign | Keep at 2 | Keep at 2 | Reverse the initial probe in a separate run and this rule separates the pair. |
| Abstain | Decline at 2 | Decline at 2 | No false assertion and no replacement. |

Replacement opens an independent empty 12-bond line at the next slot. The [standby](../../research/aether-knock/src/service.rs) first calibrates it. In I a second rotation begins at 19, completes a turn at 22 and falls below one at 61. The original continues. In II the standby leaves 54 slots without either motion above one. This overlap measures a physical price of a decision. The trial contains no shared resource, application transaction or consensus protocol.

The [32 interval controls](interval.csv) impose this same replacement schedule. All retain 42 simultaneous slots. An optical decision in another numerical representation can differ earlier. Holding the action fixed is essential to that comparison.

The [process table](processes.csv) has 40 judgments across two worlds, four modes and five rules. Fourteen trigger a separate writer and reader. Eight additional [fresh trials](fresh.csv) start two children each. The two commands therefore launch 84 children, one at a time within each role. The [pipe transport](../../research/aether-knock/src/peer.rs) clears the inherited environment. Parent and children still depend on ordinary process lifetime, a host, a shared stream convention, ordering and the laboratory's cap. The light-only interface is an experimental constraint.

## Leave someone able to answer

Replace the old service with a different operation. A writer chooses a sign. It gets no length, site, map or peer. It must leave before the response. A new reader gets only the later two-port samples. Both use the same [sign convention](../../research/aether-knock/src/aperture.rs).

1. On a dark line the writer sends +1/8 and −1/8. Opposite phases have no even component at a meeting. The pulses go through. The writer toggles one bit on each blank return. If the first nonblank return differs from −512, +512 it stops.
2. With an even number of toggles, send both writing beams simultaneously. Otherwise hold the second back one sample. Both amplitudes are +2 or both are −2. The local parity compensates for whether the fronts would cross between contacts.
3. End the writer with the last offer. Give the fresh reader only the later light. Read the opposite of the first nonzero sign. Conflicting signs are a failure. The sign follows the first post-deposit optical term −sp when the rate still carries the written orientation.
4. The [outside test](../../research/aether-knock/src/letter.rs) separately checks that the line was dark, only one site received work, the first deposit left **zero travelling light**, light emerged later, and a whole turn completed without further illumination by the time of the correct decision. The reader receives no flag when these checks pass.

On the 25-bond positive trial the writer exits at 25. In slot 36 all four writing units are bound at contact 13. Radiation starts at 37. A turn completes at 39. The new reader reports + at 48. The first rotation ends at 78. The question costs 0.015625 above the writing cost of 4. Every bond count 8 through 39, in both signs, [passes](letters.csv). Without calibration simultaneous timing passes 32 of 64 and a forced one-slot delay passes the other 32.

At a gain of 0.99 on the second arm, all eight [fault trials](faults.csv) for that perturbation miss the sign. At 1.01 all eight read it correctly. Neither group passes the zero-flight test. With previous disturbances in the medium none of [48 writers](prior.csv) makes the strong offer. A free one-bit memory, precise amplitudes, material parameters and a cold line are substantial gifts to this construction.

## Three media, one launch

In the [first direct relay](relay.csv) 58 of 198 cases on three equal 24-bond lines give three turns. The 18 in which all first paid sites turn without further illumination have η = 0. An escaping part of the original beam remains a possible explanation.

The [second family](HANDOFF.md) changes χ to 1/x² for all three lines at each chosen amplitude x. There is no further drive or decision between stages. In [990 trials](handoff.csv), 99 at x = 3.5 fail the strict floating zero for light in flight after the first deposit. Of 891 with a clean disappearance, 182 have three completed first-site turns. Require each to take more than its entry slot and 111 remain. Their signs are +, −, +. In 48, each of the first two rotating episodes has ended before the next begins.

For x = 2.5, η = 1/8, χ = 0.16 and h = 1, [compare the trajectories](index.html#relay). The three sets of entry, completion and exit slots are (5, 8, 16), (18, 23, 32) and (41, 47, 53). The first contact on B at 17 absorbs 0.762613 and passes on 1.334139. No claim of full absorption applies there.

* Clear B's local motion once at first deposit. C loses its turn. Collect only the scattered pair there instead. C also loses its turn.
* Clear all B motions after every meeting. C now turns **backwards** at 38. A continuing intervention changes what passes through the line.
* Invert A at first deposit without changing energy. All three turn signs reverse. Suppressing all motion in A prevents the handoff.

See [the seven controls on every qualifying trial](sever.csv), [the chosen paths](train_path.csv) and [balance and parity changes](balance.csv). These are observations of renewed motion in three prepared media. Ports, directions and connecting wires still come from outside.
