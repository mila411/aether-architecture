# A contact that can take back its output

[Operate it](index.html#work) · [Clock experiment](TWINS.md) · [Contact solver](../../research/aether-undertow/src/mouth.rs) · [Independent current](../../research/aether-undertow/src/current.rs)

## A new operation

One cold preparation may send a packet into an empty degree of freedom **after** all the light disappears. A second preparation with the same energy and histogram should leave that degree empty. Give the product the same rights of motion as the original. A later visit may put some of it back.

At one fixed section put three polarizations, clear, clock and load. They stream at the same speeds. Every direction starts in clear motion. Read the angular average of the **sum**. While it is below −g exchange clear and load in every incoming direction. Above a positive clock threshold exchange clear and clock. At other pressures do nothing. Threshold equality has zero duration in the witnesses. A momentary touch does not separate two open intervals.

Each exchange is its own inverse and preserves the sum and sum of squares pointwise, including the factor |c| in the incident energy. With this preparation each ray occupies only one channel. The sum f therefore has exactly the same excitation density and optical history as the free field. The mechanism can change future deliveries. It cannot change the pressure that operates it. This is a substantial concession. [Coupled rotors](ROTOR.md) remove it.

The instrument assigns one symbol, T or W, to a closing if the increase of energy in the selected channel during the opening reaches a positive price. Net means what entered less what returned to clear. This is a test on a real transfer. The price is not debited a second time. The product continues circulating. The comparator, its integral over the opening, the serial line and the external process are ideal laboratory readouts. The medium contains no application record. Counting symbols does not measure permanently extracted work.

## One opening

Use [P and Q](FIELD.md) with one contact at x = 2, g = 1/6 and the clock disconnected. Q is odd about two. The pressure there stays zero. P first loses all light at four. Its local pressure was nonnegative until then. Between four and five it is −(t−4)²/(2t). Between five and seven it is

```text
U(2,t) = −[1−(t−6)²/2]/t .
```

Its greatest negative magnitude is 6−√34 at √34. Solving the threshold equation gives **17/3 to 6**. The bound 1/t for this profile and the sign of the next lobe exclude further openings. Every g from 1/12 up to, but excluding, 6−√34 produces a single opening. At 0.17 even P is silent. Moving the contact to six gives a payment before the dark frame. [Sweep the contact](surface.csv)

No ray can have made a circuit inside the first opening. For q = 6−t the total incoming energy rate is

```text
¼ ∫₋₁¹ |c| f(c)² dc = [6−2q³+q⁴/4] / (2t²).
```

Integrate from 17/3 to 6. The primitive is (102/t +18t−2t²+t³/12)/2. The transfer is **19/648**. The product alone now carries 19/864 of the original energy. The other polarization keeps the rest.

## How much of that was aligned?

The threshold uses a density measurement. A crossing samples a different distribution. Put β(f) = ∫ |c|f(c) dc over [−1,1]. The constant angular component in this flux norm is β since ∫ |c| dc = 1. An alternative contact swaps only these constants between the two polarizations, preserving the orthogonal residuals. The swap still conserves integrated energy flux and the sum. Test a first isolated opening before a returning ray can interfere.

During P’s opening β = 2(29−3t²+t³/3)/t². The coherent transfer is the integral of β²/4. It is **0.01368947498**. The full transfer 0.02932098765 clears a price of 0.025. The constant component alone fails that price. Lowering the price to 1/128 admits both. The returning light selected the interval in which even disordered motion could be carried into the output. [Current comparison](coherent.csv)

## What a clock does to a repeat

Set g = 1/16 for P. One cold launch produces two separate pressure excursions. Choose price 1/32. Add a positive clock with threshold 0.4 to an otherwise identical copy. Its first opening is early enough for some of the product to reach the contact again.

| Transfer | Clock disconnected | Clock connected |
| --- | ---: | ---: |
| Into clock | 0 | 0.17031646 |
| Into load on first opening | 0.19217181 | 0.19217181 |
| Into load on second opening | 0.06249301 | 0.04821436 |
| Returned from load on second opening | 0.02214495 | 0.02214495 |
| Net on second opening | **0.04034807** | **0.02606941** |
| Letters | WW | TW |

The second opening lasts from 13.43360889 to 14.44139111 in **both** worlds. Motion that carries the clock is unavailable to the second transfer. Clock and job compete even though the literal light signal stays unchanged. At price 1/64 the clocked sequence becomes TWW. The threshold sweep finds TW at price 1/32 at each tested positive threshold from 0.08 to 0.54 in steps of 0.01. [Clock sweep](clock.csv)

The unclocked P sends WW to a continuous process. It returns `original` then `duplicate`. Its replacement, started after the first delivery, gets only W and returns `original`. In [Ebb](../ebb/STAMP.md) this experiment replayed the launch. There is no replay here. Receiver replacement is a laboratory intervention and the meaning of a duplicate comes from the one-job policy.

## Follow the whole product

The straight moving integral bounds |U| by the positive area divided by 2t. For zero-mean unit-spaced polygons the sum of absolute knot values divided by 4t suffices. This bounds the last possible opening. Between passage of successive corners, t(U−g) and t(−U−g) are quadratic. Split at any internal extremum and bisect each monotone part. The solver rejects an excessive number of possible turns, openings or partition lines. It has no silent timeout.

Represent an incident direction by speed magnitude v and initial distance y from the mouth. It crosses at (y+kL)/v. An endpoint e of an opening cuts this plane along v = (y+kL)/e. Partition at all changes of order of these lines and all initial corners. Throughout a cell the same sequence of exchanges occurs. The energy density in the two directions is [u(x+y)²+u(x−y)²]/4. A cell’s width is affine and the density quadratic. Simpson integration is exact on each cell in real arithmetic. The output balance is checked against an independent sum of final polarizations.

[Direct flight](geometry.csv) instead tests each ray against the pressure as it passes. The 512 by 512 midpoint grids for the two signs differ from the analytic partition by at most 0.000157 per final channel over the five selected cases. See the [full transfers](flows.csv), [final accounts](contact.csv) and [separate channel probes](routed.csv).
