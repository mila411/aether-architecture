# Which parts survive another calculation?

[Toll](README.md) · [Reproduce](README.md#reproduction) · [Table guide](TABLES.md) · [Protocol](PROTOCOL.md)

## Independence and scope

The protocol fixed the questions, the exclusion of a register and the kinds of controls before the trials. The numbers, alphabet, screens and queries are exploratory. The closed [twin experiment](TWINS.md) followed the open averaging counterexample. No confidence intervals apply to these deterministic fixtures. A parameter grid counts cases, without estimating a population.

The [main solver](../../research/aether-toll/src/contact.rs) solves the continuous constant-input motion between contacts. A [second solver](../../research/aether-toll/examples/toll_audit.rs) integrates the differential equations using classical fourth-order Runge–Kutta. It finds reversals and impacts by repeated integrations to trial times. It computes the remote reflection directly and reads an indexed history with a round-trip offset. It uses no delay queue, orbit reduction, analytic flight or collision routine from the main integrator. Both use the same material, launch fixtures, impact convention and mean-wave representation.

The question “did a second blow occur?” has three separate checks.

1. Compare **counts** before pairing event times. A maximum error over matched events alone could hide a missing event.
2. Keep the optical strip width fixed and change the mechanical integration. Then change the strip width itself. Those tests measure different errors.
3. If later work matters, check a sufficient energy bound or an invariant at the end of the run. Agreement to a finite cut is weaker.

## Direct comparison

[The main audit](audit.csv) contains 46 fixtures at six optical resolutions, 128 through 4,096 strips per time unit. Each is compared to Runge–Kutta with 8,192 mechanical steps per unit on the same optical grid and again with 8,192 optical strips. The 276 triples have equal counts through their stated cuts.

| Maximum absolute discrepancy | Value below |
|---|---:|
| Hit time at matched optical spacing | 6.7 × 10⁻¹⁴ |
| Total die energy at matched spacing | 1.4 × 10⁻¹⁴ |
| Total seat energy at matched spacing | 7.6 × 10⁻¹⁵ |
| Front waveform, square root of integrated squared difference | 2.5 × 10⁻¹² |
| Hit time against finer optical spacing | 0.000269 |
| Total die energy against finer optical spacing | 0.000088 |

The checks span three returns, three alarm settings, 24 selected queries, 12 repeated fixed queries, two empty guides and the two nominal open drives. The last pair uses one equivalent summed force and tests contact timing through 4. It does not reproduce the two separate optical channels of the [live service](WITNESS.md). The empty trials run to 20, the other 42 to 16. The fine grid also carries finite strip means.

For [weak reads](weak-audit.csv) the audit evaluates both offsets after 0, 4, 13 and 32 prior questions. The 144 matched comparisons all agree on visibility and the number of upward threshold crossings, with peak-speed errors below $5\times10^{-14}$. A further 24 rows use 8,192 optical strips and have no matched analytic entry. All are free of new strikes. The number of successful early reads remains sensitive to resolution.

For the [56 prepared motions](twins.csv) hold each optical spacing fixed and use 65,536 mechanical steps per unit. Both methods agree on the count through 128. Maximum discrepancy in strike time is below $2.8\times10^{-13}$ and in total die energy below $4\times10^{-13}$. The full front waveform error is below $2.3\times10^{-11}$. The loss of the first event from the optical record at 128 strips disappears at 256. The return reversals on the weaker and opposite loads depend on resolution too.

## What could still be fabricated by the apparatus?

* **Averaging.** A line communicates displacement change per strip. A forward and a backward motion can have the same mean. The integral of squared velocity need not agree. The [two histories](TWINS.md) identify where the energy went.
* **Timing.** The observer has no access to a simulation index. The launcher supplies timing, the laboratory chooses the acquisition window and all guide elements share a strip width. These constraints are visible in the source. A different optical clock is a different experiment.
* **A forgotten bath.** The seat and die take impulses at fixed locations. Lost variation, exported light and heat cannot later move them. Only explicitly connected modes can carry a difference into the future.
* **A false receipt.** Dummy destinations have the same impedance. `edge`, `coast`, the fourth signed preparation, the broader switch sweep and the adjacent query controls all remain in the archive.
* **An arbitrary stop.** A negative result in an unbounded trial means no contact by the stated cut. A clamped idle orbit can persist even when a total-energy estimate alone is inconclusive. The proof requires a seated body and the force inequality on **every** returning strip.

## Reproduction contract

[The archive checker](../../tools/check_toll.rs) links no simulator. It compares every cell in order with the committed tables, checks headers, row counts, finite numeric values and exact labels, and recomputes balances, selections, bounds, visibility and process outcomes. Changed integer fields and event presence fail. Specified sweep coordinates have zero tolerance. Balance errors and replay errors allow $10^{-10}$ and other changed decimal values allow $10^{-9}$ absolute difference. This file comparison is separate from bitwise optical equality measured inside a run.

The unit and process tests exercise invalid states and input, contact within a strip, sticking, reversal, cold replay, screened returns, history equality, clamped sections, intervention, light-only streams, output before EOF and the twin preparations. The [room verifier](../../tools/toll_room.rs) rebuilds 14 extracts from checked CSVs in memory and rejects stale embedded data. Its script draws samples. It does not integrate the mechanics.
