# A receipt without a request

[Whorl](README.md) · [Read the receipt](index.html#receipt) · [Prepared fields](../../research/aether-whorl/src/late.rs) · [Age bracket](BOUNDS.md#a-dated-receipt) · [Separate processes](../../research/aether-whorl/examples/clients.rs)

## A generous reader

Give a single outside reader the identity and exact age of **every whole turn** on B, C, sum and difference, from birth through the indefinite future. It has no access to fractional travel, to a source log, to the incoming field or to the total energy supplied. A perfectly dated receipt still need not tell it that a later inquiry took place.

* In one world stop the original positive preparation after 1023/1024 of its length. No new input follows. At age 7.9921875 the two slides are still about −0.001051 and −0.000516 from the pivot in signed coordinates. The rotor is almost at speed 5. It drains through those small lever arms.
* In another world let the full preparation return both slides to the pivot. Follow it immediately with the [reversed axial inquiry](DARK.md#when-the-inquiry-passes). Choose the amplitude somewhere between 1/256 and 1/64.

The first world delivers exactly one whole turn to the sum exit. It occurs between ages 20,000 and 50,000. In the second world a sufficiently weak inquiry finishes later, a stronger one earlier. The [checked bracket and continuity argument](BOUNDS.md#a-dated-receipt) guarantee an amplitude with the same sole receipt at the same age. There is no ambiguity about what the reader saw. The extra inference about a request is the mistake.

An offline bisection over independent trials locates the amplitude at about 0.00905884408 and the common age at about **29,782.85436**. Only the laboratory performs the fit. The [three resolutions](receipts.csv) show the change in the age itself, as well as the much smaller mismatch inside each fit. Incoming energies differ, about 3.45933717 against 3.45973988. An observer given either input need not be fooled.

## Keep the duration of the old light

Instead rotate only the last eighth of the preparation by 0.001 radians and keep its power exactly unchanged. The difference exit receives the only turn at about age 3,195,497.15. The intact preparation followed by a level inquiry of amplitude about 0.00040170976 gives a numerical match. This is a second fitted example. The certificate above applies only to the truncated case.

The same tilt starting at age 2 makes the sum exit finish. Starting it at age 4 leaves both short. In all three trials no fresh light is needed. [Vary the location, size and sign of the tilt](errors.csv). Every altered trial uses the unmodified energy budget of the original preparation. A nonzero tilt is a physical change to the light. [Roundoff at the pivot](BOUNDS.md#numerical-limits) is a separate concern.

## Take information away

Now give the older [Ebb client](../../research/aether-ebb/src/client.rs) one anonymous W for each completed **radial** turn. Its input contains no site or age. In the [two races](JUNCTION.md#let-both-mounts-see-the-same-ray) the short message W could describe B or C. The long message W W could describe B then C or C then B. Ebb labels the latter pair original and duplicate. Both are real jobs at different loads.

Run another installation with **mixed** exits and one outside tick. The laboratory schedules this tick 60 units after the last ray of a 1/8 inquiry. Ebb is set to act at its first tick if it has heard no work. The extra timer is granted to this client alone. It is an observation of the numerical order, without sleeping for the simulated wait.

| Inquiry | Positive past | Negative past | Wire in either world | Standby decisions |
| --- | --- | --- | --- | --- |
| Level | Difference | Sum | W T | original, wait |
| Reversed | Sum | Difference | T W | copy, duplicate |

The inquiry energy and start time in these four runs coincide. One change in field sign delays the **only** completed job until after the standby has acted. The optical plant receives no feedback from that decision. A decision to copy records what this client would do. No second physical plant, service outage or network partition has been simulated.

The [process replay](delivery.csv) launches separate Whorl and Ebb binaries and checks the emitted lines against the library. The names come from another readout, never from the anonymous wire. For each finite tick delay a sufficiently weak inquiry outlasts it. At zero amplitude the ideal rotor turns indefinitely without ever advancing a load. Waiting without a timer protects this reader from premature action at the cost of an unbounded wait.
