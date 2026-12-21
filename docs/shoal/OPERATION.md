# Shoal · A comparison in the light that gets through

[Protocol](PROTOCOL.md) · [Unloaded traces](pulse.csv)

## Choice after the first four traces

The open sheet with two preparations gives two separate late pulses of transmission capacity for equal orders. Reversing just one order gives a single late pulse with two spatial components. A camera knows where to look and a replay knows when to start. Can we remove both advantages?

Before running with a continuing load, adopt the following operation. Supply one weak uniform plane front on the same face at **every contact from the start**, including at the old sites. A preparation replaces that front at its own sites on its own contact. Use pilot amplitude 1/32, a horizontal carrier, a sheet initially at rest and the two ordinary preparations in the protocol. Collect **all** transmitted energy over the whole line. Do not use reflected light, a site mask, a reference trace, a history label, a contact index or a selected late reading. Pay every kick. Follow through contact 52 inclusive.

Count the number of transitions from no output to positive output in this one stream, initially dark. Ask for four pulses for equal orders and three for opposite orders. All other counts abstain. First test all four sign combinations. A useful comparison must also have a real gap after preparation, a new opening away from both old regions and a dark output at the end. Report wrong calls separately from silence or abstention. Those last checks need a laboratory. A counter and the decision to end the trial are external. No timeout, trigger or counter enters the sheet.

Try this unchanged rule under shifts in launch time and separation, changes of dose, footprint, gap, spreading, yield, pilot strength, face and detector floor. Preserve the one-source and absent-source cases. Check longer runs. A source that never turns off can eventually write its own answer. This operation assumes a finite experiment with two preparations. It has no way to learn that premise from a pulse count.

## What a comparison would mean

Also test longer words of equal dose with identical endpoints. Try a later pair at the original patch **after** global closure. Compare transmission and reflection. The two optical faces are a supplied reference for pressure. Invariance of transmission under a simultaneous reversal of all motion does not imply invariance of reflection to a fixed probe. Store all interventions in the bench. The material sees only local incident light and motion.

## What the receiver counted

The [four loaded traces](loaded.csv) give 1, 9, 29, 39 for matching orders and 1, 9, 34 for opposite orders. The launch record is common through contact 11 in the sense of pulse starts. Their full powers can differ. The four calls pass the old-site separation and terminal darkness checks. An independent copy of the construction can also start its pilot at 14 with the footprints 80 samples apart. The later light alone gives two pulses or one on [this line](virgin.csv). That version requires the laboratory to choose the start.

Keep the original count on a [one-at-a-time challenge](challenge.csv). There are 511 rows, including the four reference trials and three trials with zero or one source. Each row changes just the named setting. Negative delay shifts the left source later. Positive delay shifts the right one later. Separation moves the right source, shift moves both, and width changes the full odd footprint. Second amplitude changes both flashes of the right source. The face control reverses only the pilot.

| Sets of trials | Correct and qualified | Wrong | Abstained | Right label without all checks |
| --- | ---: | ---: | ---: | ---: |
| Reference · 4 | 4 | 0 | 0 | 0 |
| Changes with two sources · 504 | 324 | 20 | 152 | 8 |
| Fewer than two sources · 3 | 0 | 0 | 3 | 0 |

An abstention takes precedence over all other labels. A wrong answer stays wrong even if there was no disjoint birth or the run ended lit. **Seventeen of the twenty errors occur with a qualifying gap, a new location and a dark ending.** Counts here describe the selected cases. They are no estimate of an error rate in nature or in service.

- With a delay of one to three contacts in either direction all four order choices still pass. Delays of six or eight can turn an opposite order into a four-pulse record.
- Translation by up to 80 samples in either direction passes in all 24 tested cases. At separation 96 two runs report the wrong answer within the fixed horizon. Extending the horizon would change the operation.
- Each of the 20 positive leakage cases keeps some output throughout. All abstain under an exact-zero detector. Raising a detector floor is a distinct intervention. A floor of 0.002 gives a wrong answer in one trial.
- [A single source](impostors.csv) can write the same pulse starts with three or four flashes, all on the front face. The rest of the waveforms differ. The counter discards precisely that information.
- In a [long run](pilot.csv) on the initially empty 321-site ring, the standard pilot alone first opens the sheet at 2,115. A 321-site open line stays dark through 2,304 under that pilot. At amplitude 1/8 the line first opens at 133. A reader can write its own future input.

## Which light reaches the detector?

The original through channel sums transmission at both faces while excluding reflections. The simulation can separate those channels. A single detector on the far side of the pilot collects the reflection of every back-face writing flash too. It can see light at 0 even though nothing transmits. We repeated all 511 trials with horizontal writes and a vertical pilot. Each contact has only one incident field at each site. The pressure is polarization independent. The fields leave with their original polarization.

[Receiver records](buckets.csv) compare the same pulse counter on four channels. The raw bucket counts all energy on the far side. The selected bucket counts vertical energy there. The spill control additionally admits one millionth of the rejected horizontal power.

| Channel | Counts different from the original through channel |
| --- | ---: |
| Raw far side | 34 |
| Selected pilot | 4 |
| Selected plus spill | 30 |

All four nominal counts survive. The selected channel disagrees in all four cases with a gap of three. At that gap a writing flash can itself transmit. The demo uses this selected pilot. The streaming interface reports both directions of transmission together. Neither receiver observes the missing history of a real job.

The pulse count has an appealing feature. Time intervals can stretch arbitrarily in an already recorded stream if no contact changes between dark and bright. Delaying a source in the material is a different operation. It changes which motions can meet.
