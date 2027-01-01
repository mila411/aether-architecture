# The date the reader chose

[Construction 48](README.md) · [Play a single pulse](index.html#passage) · [Compare the tests](index.html#reader) · [Rules fixed before new seeds](READER.md)

We gave a second process twelve rows of four numbers. Its input contained no seed, expected sign, address, midpoint or other history. It still knew the equations, material order and cadence. It could survey the whole line and retain observations. Its external memory remains a cost to confront.

~~~sh
cargo build --release --offline --locked -p aether-loom -j 1
target/release/loom emit 12331 256 + | target/release/loom run
target/release/loom emit 12331 256 - | target/release/loom run
~~~

`emit` supplies one local velocity preparation on a warm background. `prepare` instead constructs a past around a specified middle. Each prints only x, y, a and b in material order. `run` evolves the line and prints confirmations to standard output, including other events after the scored ones. A row with `none` marks the end of the first half unit of a run with no place anywhere. The summary goes to standard error. In this command time begins at release.

## Commit to the first two

For 48 units take exactly the first two one-unit confirmations, even if one is a return to the same site. Refuse ties and overlapping triples. Require an intervening half unit with no place, use the **first** such gap, check its drift bound and require the old site to be single at the second confirmation. Require at least 0.5 gain on the future triple from the end of that gap.

The two readers work separately. Afterwards the laboratory asks if their locations agree in order, their first signs differ, and both later signs repeat or both reverse. The dates may differ. [The single-line reader](../../research/aether-loom/src/reader.rs) receives no hints from this comparison.

The new seeds are 12288–12543, with their spatial origin rotated by the seed modulo twelve. Each warm row uses 256 pairs per preparation. The cold row uses one. All temperatures refer to the background before the 48-unit dose. [All 6,150 lines](blind.csv)

| T | Prepared repeats | Local repeats | Local reversals | Unlit repeats or reversals |
|---|---:|---:|---:|---:|
| Cold | 0 | 0 | 0 | 0 |
| 1/65,536 | 0 | 0 | 0 | 0 |
| 1/4,096 | 0 | 0 | 0 | 0 |
| 1/256 | 0 | 2 | 1 | 0 |
| 1 | 0 | 0 | 0 | 0 |

No prepared pair reverses either. In nine prepared pairs both individual lines succeed but their locations differ. In twelve local pairs the locations differ and in another the two answers coincide. Unlit copies start identical. They provide a check against scoring a common accident as a distinction.

## One motion, two accounts

In the cold prepared line both readers see the first confirmation at 245/16 at site 5 and the second at 529/16 at site 8. The prescribed middle is at 384/16. The first qualifying gap ends at 264/16.

| At the future triple | Date from release | Energy |
|---|---:|---:|
| First gap ends | 16.5 | 12.786102 |
| Specified middle | 24 | 0 |
| Later confirmation | 33.0625 | 9.938183 |

The same final event gives **+9.938183** or **−2.847919** depending on the beginning of the account. Both are true work differences for their respective intervals. A line can have no two-minimum structure and still store more energy near the future site than at the later confirmation. Absence of a place supplies no universal zero for the account.

The broader timed and blind populations use different seeds, windows and acceptance rules. The cold trajectory isolates the accounting change because both final dates coincide. Comparing the warm rates alone would conflate these changes.

## Three exceptions without a prepared past

The single local launch offers no earlier arm. Initially A and B have identical geometry and differ only in the relative transverse speed of two adjacent points. In all six histories the two confirmed sites are different and the first gap passes a drift check. The first sign can be compared with the second one on the same line even when the other reader is still waiting.

| Seed | Sites A and B | Signs A / B | First ticks A / B | Gap end A / B | Second ticks A / B | Gains A / B |
|---|---|---|---|---|---|---|
| 12331 | 3 → 9 | −→− / +→+ | 147 / 145 | 179 / 164 | 260 / 262 | 1.379 / 3.337 |
| 12393 | 5 → 0 | −→+ / +→− | 144 / 148 | 184 / 160 | 481 / 532 | 2.675 / 3.507 |
| 12402 | 2 → 7 | −→− / +→+ | 145 / 146 | 168 / 199 | 736 / 279 | 3.028 / 3.640 |

Dates count sixteenths. In seed 12402 the second confirmations differ by **28.5625** time units. A shared deadline would change the conclusion. The test only requires disjoint old and new triples. It does not exclude the pulse neighbourhood. In 12331, site 9 is itself part of the four-site axial preparation, with no initial difference there. The initial light and other unobserved motion could affect both records. These pairs alone do not prove that a later observer recovered a message by reading the old bend.

### Interrupt each of the six first records

In a separate copy cancel the axial contribution for ¼ unit from that line's own first confirmation. Preserve the original reading window and compare the natural and controlled lines. All six natural records pass at 32, 64, 128 and 256 integration steps per unit. The controlled runs all miss the original window at all four resolutions. In 12402 A, a hold of the expected sign at the destination still lasts at least a unit at a different time. In three of the six interrupted lines the original gap also loses its positive bound. The reference for the controlled gain remains the original gap date even then.

At rate 64 in 12331 A the old double minimum disappears after 56 ticks with natural reaction, after 58 in the controlled copy. The counterforce adds 3.031 units of work. In B it adds 2.830, and the measured gain on the later triple rises from 3.337 to 6.463. Yet the longest subsequent hold of the expected sign is only 55/64 unit in that interrupted B. More arriving energy is compatible with worse retention.

[Initial states](pulses.csv) · [Time series](orbits.csv) · [Both reactions at four resolutions](receivers.csv) · [Independent event detection](CHECKS.md)

One finite system capable of carrying a distinction remains. A repeatable address, a guaranteed memory of its origin and an internal reader able to recognise success have yet to be supplied by the motion.
