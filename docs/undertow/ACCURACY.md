# When the arithmetic changed the story

[Precision experiment](index.html#precision) · [Reproduction](README.md) · [Archive verifier](../../tools/check_undertow.rs)

Dates and amplitudes are dimensionless. A zero from symmetry, a zero in a printed row and a sample below a working threshold are different observations. The proofs in the notes use real arithmetic. The solver uses binary64. No display threshold supplies a physical event.

## One subtraction lost the future

At 8+s the [matched clock pair](TWINS.md) separates in total optical energy by 8s⁵/[15(8+s)²] for 0 < s ≤ ½. Subtracting two separately computed energies loses a small positive difference between quantities of order s².

| s | Derived gap | Two energy readings subtracted |
| --- | ---: | ---: |
| 2⁻¹ | 2.306805 × 10⁻⁴ | 2.306805 × 10⁻⁴ |
| 2⁻¹⁷ | 2.154112 × 10⁻²⁸ | 0 |
| 2⁻²⁸ | 5.978873 × 10⁻⁴⁵ | −7.180387 × 10⁻²⁹ |
| 2⁻⁵⁰ | 4.605957 × 10⁻⁷⁸ | 0 |

The first zero in this halving experiment occurs at 17 and the first wrong sign at 28. At 50, 8+s itself rounds to eight. The [corner calculation](../../research/aether-undertow/src/field.rs) takes the **elapsed** s separately. It verifies balanced integer profiles of the same period and pointwise magnitude, checks the half-cell bound and uses the change of adjacent products at the zeroes. It declines a nonzero result outside the normal range. All 54 gaps stay positive. All 70 balanced orders of eight unit triangles are tested at four wider separations. [Keep both readings](separation.csv)

There is no way for this calculation to recover s from a clock that has already rounded the two dates to the same value. A single local reading at x = 3 separates the example much more easily. A different position, the actual mouth at zero, stays blind for two full time units.

## Checks on transport

The primitive calculation and independent angular section integration use different partitions. Optical energy and distance split at each translated corner and use a degree-four exact rule. The centrally weighted control also splits at unshifted corners and uses six-point Gauss integration. These degree arguments apply in exact arithmetic. Total internal energy in a frame is the complement of optical energy. Independent local energy and energy flux integrals, the transport tests and the rotor balances check more than that subtraction.

### A turn the code added at the seam

A constant unit wave of period four should have light one everywhere. Set t = ¼ and choose the binary64 position immediately below ¼. The tiny negative left endpoint reduced modulo four rounded up to four. The primitive treated it as zero while the wrap test charged an extra turn. The observed amplitude was **9**. Representing both ends of the seam by zero restores one. The [regression test](../../research/aether-undertow/tests/flight.rs) checks both sides of five dates on a constant and a nonconstant launch against the independent angular integral. The balanced reference launches would hide a spurious complete turn. All 28 archived tables reproduced byte for byte after the change.

### Independent readings

The [restart](restart.csv) uses 97 sites per row and 13 angular probes per site. The largest raw amplitude discrepancy is below 2.2 × 10⁻¹⁴. The largest light discrepancy is below 1.4 × 10⁻¹⁵. The constant-column intervention remains dark by spatial uniformity. A [fresh process](passages.csv) verifies that the representation crosses a process boundary.

The sphere check failed at the first attempted resolution of 160 axial rows with 320 azimuths. For straight travel at t = 4π on P at x = 1.375, direct quadrature and projection differ in light by 0.00126936. The tolerance was 0.0006. The same tolerance admits all fifteen cases at 320 rows. [Retain the five resolutions](sphere.csv). Most of the comparison measures quadrature error of an independently sampled, piecewise linear shape. No recurrence is inferred from the grid. The [rate spread](spread.csv) compares 512 and 1,024 integration panels.

## Two kinds of numerical return

A midpoint comb supplies a complete return of its own. [The proof](RETURN.md) gives its date. There is a second, subtler problem. At a nominal zero of the rotor launch, the equally spaced average of a harmonic can see a constant when its angular oscillations are a multiple of N.

At t = 1 the signed fundamental and both small harmonics average away for N ≥ 4. Squaring the signal creates frequencies through six. With just four directions the product of the first and third harmonics can leave an energy-density gap of 1/1024 between the two worlds. At two, four and six directions can alias a small input harmonic directly back into light, even with zero coupling. For N ≥ 7 these particular aliases are absent at the two dates in free flight. New harmonics are possible under coupling.

[Measure both laws on the same mesh](aliases.csv). At N = 32, r = 64 the second-frame free peak is below 3 × 10⁻¹⁶. The coupled peak is 3.07 × 10⁻⁶. The two coupled light fields differ by 2.79 × 10⁻⁶ in the maximum norm. Varying N at a fixed step changes the estimate appreciably. We do not report a continuum decimal or infer an exact nonzero limit solely from a refinement trend. The [26 mesh runs](convergence.csv) keep peak integrated energy drift below 3.5 × 10⁻¹⁵.

## A contact has two independently testable boundaries

The pressure thresholds set the openings. A separate transfer price determines whether each closing is reported. A comparison of nearly equal binary64 values at either boundary is provisional. Test the opening in real arithmetic where possible. For P, 1/6 is strictly inside the continuous one-opening band. The payments in [the matched clock pair](TWINS.md) have lower bounds strictly above 1/16. [Other positions](surface.csv) are a finite scan, including the repeated endpoint.

The [ray trace](geometry.csv) evaluates the instantaneous pressure on a midpoint grid directly at each encounter, without the analytic partition’s event times. Its point count includes both signs of velocity. A finite sample can miss a thin opening. The [current integral](coherent.csv) checks first transfers independently. The table uses two Simpson panels per slice on each smooth piece. Repeated transfers require following the output back to the contact.

## Archive integrity

The stand-alone verifier checks the file set, schemas, reviewed byte checksums, finiteness and physical identities. It walks the initial polygons directly for every displayed optical sample and checks analytic moments, lifetimes, process replies and explicit failure rows. The optional second directory must match every CSV byte. The independent site verifier compares the embedded views against the same archive. Investigate a compiler or math-library difference before updating a reference. Never treat a failed calculation as a quiet world.
