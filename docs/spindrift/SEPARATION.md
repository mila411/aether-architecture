# A second prediction after the eight-place ring

[First ring](masks.csv) · [Original plan](OPERATION.md)

For eight positions at pitch 32 with one binary stock pattern `a` and one simultaneous amplitude-4 flash on every position, all 256 words gave the expected adjacent conjunction at the first midpoints. I had expected iterated conjunction to select contiguous runs at the later meetings. With spreading zero it already failed on 166 words at the second meeting. Positions 0 and 2 can both send a half to 1 through an empty gap. If 1 was paid, each half encountered an opposing one earlier. A fresh launch there happens to replace both directions.

## Hold the new rule to a different test

Predict that in the clear sheet at stage k, place j + k/2 in units of input spacing, the load pays when

    B(k,j) = a[j] AND a[(j+k) mod count].

Summing over j measures the circular autocorrelation of the binary supply at lag k. A physical launch has to reproduce both outgoing halves at the same meeting for this to continue. No rule in a site computes a lag or looks up a bit. The laboratory translates observations back to this moving index only for comparison.

1. Keep the speed at 2 and test all words at 5, 7, 9 and 10 places with different pitches divisible by four. Predict exact agreement for stages 1 through 4. Continue past this window, including one circuit in lag. Record the first departures, side jobs and offer margins. Include positive spreading and a missing lamp. Report false positives separately.
2. Test two different eight-place patterns, {0, 1, 3, 4} and {0, 1, 2, 5}. By direct enumeration their circular totals are both 4, 2, 1, 2, 2, 2, 1, 2. Compare the paid positions, the sums and any divergence at exhaustion. These patterns were selected after the first run. A count-only observer does not acquire a spatial record.
3. Seek a preparation that pays all the way to the full-turn lag. Show what supplies its energy, the limits of re-use and any way the source can be mistaken for a different one. Leave the failure on the original preparation in the record.
