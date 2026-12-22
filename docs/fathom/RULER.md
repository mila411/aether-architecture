# A ruler that uses the interruptions

After [the first sweeps](PROTOCOL.md), before testing the far stations. [The screens](grid.csv) used tilt. Two flashes with no initial twist [also worked](taper.csv). Try to use the gaps where the material disappears.

## What the near stations gave us

The [near records](calibration.csv) cover positions 7 through 15. We tried eighteen sources on separate resting lines. Each makes two deposits at a known offset and delay. Each costs twice 7 or 7.5 units of mechanical energy. The first entry into a neighbouring well has a sign. In space the sign alternates in bands, even though simultaneous snapshots often show just one island anywhere. There are also repeated entries at a single tap.

At the first entry, interpolate rate p and half the neighbouring twist difference b between the preceding and current samples, to the instant of the ridge. Let s be the sign of the twist there. The angle

    a = atan2(−10 s b, s p)

increases fairly steadily across each band. The factor 10 is an instrument gain at pitch 0.1. Both p and b are local readings. On the near grid only, number the bands from zero by counting sign changes in space. Fit

    x ≈ intercept + k P + G(a),       G(a) = u a + v a²

by ordinary least squares on the 81 taps of each line. Keep lanes 0, 1, 3, 9, 11. They give well separated pitches, with low near errors. This is selection on calibration data. Retain every other line in the fit table.

## What we will hand to the reader

Supply two stations on the same side of the drive. No positions, propagation times, sequence numbers or island counts. Give the receiver only two local marks per lane, the sign and the angle rounded in units of 1/64 radian. Neither station needs to know the first station's orientation relative to the source **in position order**. They must agree which neighbour is on the positive side, and which physical channel is which. First arrival requires an unused latch. Silence cannot fill it.

For each line, the possible signed displacement is near

    G(a₂) − G(a₁) + m P.

Use even m when the two signs agree and odd m when they differ. The integer is unknown. Intersect the intervals within ±0.20 of all such candidates for signed separations between −12 and 12. Then fold to absolute distance. Report all components. One connected result is a reading, empty is inconsistent, multiple is ambiguous, missing is pending. Also count whether the actual separation belongs to the result, including wrong single readings. The tolerance is a hypothesis based on the near residuals, not a bound on the distant field.

## Blind grid and ways to break the ruler

* Put A at 16, 16.5, …, 20. Put B 0.1 through 12 farther out, by tenths. These 1,080 pairs share fields. Keep the far records out of calibration. Give them through time 210, with fixed ends at ±224, h = 0.1, dt = 0.025. Never infer a value from the end of the recording. Predict that at least nine tenths get one interval containing the correct distance. Report coverage, width and worst failures. Check order reversal.
* Compare one lane, three and five. Remove sign, remove the within-band reading, vary tolerance and test a longer permitted baseline. Try a second sample, or the same sign conventions reversed at only one station. Compare arrival time to distance for the old timing idea. Light changing face, load, damping, scale and resolution can invalidate a calibration. Record failures. If a calibration fails, preserve the first result before offering a new instrument.
* Charge the first station for an actual measurement. Check how the second station changes on that same line. Do not subsample a passive run for this test. Contrast taking work with disconnecting the reader. Include the cost of preparing fresh lines.
* On the failure side ask whether a single stimulus can make two independent paid consumers at one place. Test actual Rust processes, include a replacement and specify exactly which data reach them. Also look for a silent or identical consumer history following a different source history. Treat silence as a finite prefix. Priority is the evidence about the medium.

The old rule that every fragment has a velocity is gone. The new device still comes with calibration lengths, signed taps, several media, a first-use register and a preparation delay. A result here is an operational distance inside those assumptions.
