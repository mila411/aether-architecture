# A process at the place where the halves meet

[Room](index.html#meeting) · [Native pipes](../../research/aether-spindrift/src/native.rs) · [Router](../../research/aether-spindrift/src/process.rs) · [Measurements](processes.csv)

## What crosses a boundary

Three Rust children run three contiguous strips of a periodic sheet. The parent starts the same executable with anonymous blocking pipes and an empty environment. A preparation supplies each strip's local field, loose material, heat, moving populations, size and optical and flight settings. The wire format accepts the fixed optical law of this experiment with variable spreading. The parent rejects an unsupported optical material. The children receive no global coordinates, step number, source mask or record of earlier work.

1. Supply a beam and a load connection at each local site. The strip illuminates its own field, spends local material and reports the characteristic amplitudes approaching the boundaries.
2. Exchange three right-going and three left-going samples across each cut once per contact. A stride of two followed by smoothing requires the third sample. On every quarter-site hop exchange the two approaching mass counts across each cut. The two workers use the same opposed count. The western end owns the deposit on a shared bond.
3. Pass the part of the last fractional deposit belonging to the next strip eastward. The receiving site combines these parts with all its other arrivals and settles once.

The parent uses the **actual replies** to route the next exchange. A separate flat sheet checks the entire local optical record, work, impact state, both travelling components, loose material, heat and flying counts. The children do send the parent audit data. Those data do not drive the next strip. Each comparison uses the binary representation of the numbers. The CSV is a compact view of checked rounds. The parent checks energy, total material and axial momentum every round.

## Change the cuts

The main world has 96 sites with lamps at 32 and 64. For the principal test the middle consists of sites 40 through 55 inclusive. The other two layouts use [48, 64) and [33, 49). They place a cut at 48 or 49. The short return test uses 32 sites with [12, 20), [16, 24) and [9, 17). Cases run from contact 0 through 24. Three workers are reused after each reset. The replacement trial adds one new process. In total the bench produces 43 trials and 1,075 checked rounds.

- **Replace a witness.** At contact 2 of `newborn`, before illumination, the middle is still exactly virgin. Check this, stop the worker, reap it and start an empty one. It receives no old checkpoint. It pays at 48 on contact 8. The guard forbids discarding a changed field. This is a clean process replacement and tests no crash recovery.
- **Change the prehistory.** In `warm` each source begins with one loose dose and extra passive heat W. In `substitute` it begins with two moving halves and no loose stock. Both get the same beams. The two launches in the first case and the pre-existing streams in the second agree on the later job. The middle settings and physical initialization match. Its entire per-round input and reply sequence matches the ordinary pair for both preparations.
- **Cross the seam.** With the right lamp one site farther away the collision falls between sites 48 and 49. Four parts cross the cut as loose matter. In `seam` a deliberately prepared pair meets at 47⅞, sending seven parts over the cut at 48. In `skew` two right-going halves face one left-going half. An unpaired half continues. The guide retains initial momentum 0.25.
- **Try other work.** `loop` repeats the home-site launch at step 16. `lag` supplies the eight-place input 11011000 to the same three workers. The clauses above are unchanged.

## How to read the file

`left` and `right` are the endpoints of the half-open middle strip. `spawn` marks the replacement and `joined` stays set afterwards in that trial. `inward` sums the counts offered to the middle at both seams over the hops. Opposing cancellation can occur on the bond. `spill` is the sum of parts handed over all cuts. `here`, `offer` and `hit` use site 48 or site 0 on the short ring. `received` totals material landing by the next contact. `paid` counts launches in this round and `jobs` is cumulative.

`middle_same` means that the complete sequence of ordinary middle-strip transactions so far agrees with the pair case under the same cuts. This equality includes local illumination and load settings, incoming seams, outgoing replies and audit values. It excludes reset commands, process identity, pauses, shutdown, wall time and the other strips. The short ring has a different layout. Its comparison bit carries no inference about provenance.

The barrier, orientation, membership and delivery of physical samples are supplied. No claim about consensus, network partitions, reliability or exactly-once execution follows from matching these runs.
