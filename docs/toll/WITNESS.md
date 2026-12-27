# How late is too late?

[Toll](README.md) · [Move the listener](index.html#witness) · [Contact](MECHANICS.md) · [Source](../../research/aether-toll/src/observer.rs)

A witness can fail three different ways. Its rule may throw away a distinction. The distinction may have passed its port. Or the light at that port may never have contained the distinction at the available resolution.

## Two equal deposits

Open both lines. The mass has side ratio 1. The observer launches +5/16 for a quarter unit at the front. A second lamp launches either +1/8 or −1/8 for the same duration. The experimenter chooses the relative sign. Neither source alone is strong enough to reach the die. The second lamp's return escapes. The observer receives only its own outgoing front light and what comes back along that line. All flights here take 1.25 one way.

| Trial | Early energy supplied | Peak travel | Strike | Back at seat | Die energy |
|---|---:|---:|---:|---:|---:|
| A · `together` | 29/1024 | 0.062500 | 1.482087 | 2.350431 | 0.00742025 |
| B · `opposed` | 29/1024 | 0.025712 | — | 1.985580 | 0 |

The early waveforms have equal power at each instant. The sign changes how the forces add. Later, at time 4, the observer launches a **separate** inquiry, −1/2 for 1/4, at a cost of 1/16. [observer.csv](observer.csv) includes that cost. The inquiry presses both masses into their seats and produces a return in both worlds.

### The body forgets before the observer can see

At 2.375 both masses have settled. The first differing return is still in flight. For $n=2048$ the differing strips run from index 5120 to 7373 inclusive. In model time that is $[2.5,3.6005859375)$. The last strip ends slightly after the last continuous motion reaches the observer because the line carries strip means.

| Acquisition starts | Pairs compared to time 12 | Unequal pairs | Reader A / B | Live action A / B | Useful blows after action A / B |
|---:|---:|---:|---|---|---|
| 0 | 24,576 | 2,254 | WT / T | wait / copy | 1 / 1 |
| 2.375 | 19,712 | 2,254 | WT / T | wait / copy | 1 / 1 |
| 2.75 | 18,944 | 1,742 | T / T | copy / copy | 2 / 1 |
| 4 | 16,384 | 0 | T / T | copy / copy | 2 / 1 |

The comparisons use the passive recordings, before any copy is sent. `Light::same` checks both floating-point bit patterns. The separate process also compares the bytes of the two streams. A late listener starts empty. An observer who kept W before the cut is a different experiment.

* At **2.75** a different reader could still tell these candidate histories apart. For example, compare the returned waveform against a known calibration for A. This would require that prior knowledge.
* From **3.6005859375** the two passive records coincide. Moving the one-way flight from 0.25 to 1.5 moves this boundary from 1.6005859375 to 4.1005859375. A listener starting at 4 on the longest line still has 206 differing strips. The [acquisition sweep](windows.csv) includes the last unequal strip and both neighbours of the boundary.
* At **4** on the nominal line, the mass is at $(0,0)$, the lines are empty, and the two preparations have ended. A third, unilluminated world also has this state. Prior work, exported light and heat differ outside the coupled system.

This last statement permits an induction. Start the same deterministic listener with the same state in each world. Its next drive is identical. The same body and guide states then give the same outgoing light and the same new states. Repeat. No common adaptive experiment at this port can recover the old difference while the other inputs remain identical. An inaccessible bath, a recorder or a third channel that later feeds back would change the premise. The argument concerns this specified state and boundary.

We tested 97 quarter-unit probes, from −1/2 to +1 in increments of 1/64, at two spacings. The late records agree for all three pasts in every [trial](inquiry.csv). The first tested positive amplitude producing another stroke is 23/64. The inquiry can do the job it is trying to verify.

## A reader with two cells

`Eye` retains only the last two returned amplitudes. A drop from at least −1/8 to below −1/8 with either prior sample above 1/64 gives W. An upward crossing of 3/8 gives T. No time, sign of the hidden source, work or impact passes to the reader. In this fixture T comes from the later probe. Its timing is supplied by the observer's experiment.

The [standby process](../../research/aether-ebb/src) receives W and T on a pipe. It remembers an earlier W while connected. The live harness injects +1/2 for 1/4 on the strip after `copy`, spending another 1/16. The result is counted from new motion, even if the first work already happened. This is the failure of a **particular service**. The separate process and its retained decision are explicit infrastructure outside the mass. `toll run repeat` and the clamped [instrument](CAVITY.md) run without either.

```sh
t=target/release/toll
"$t" expose together 2048 2.375 | "$t" listen | target/release/ebb standby 1
"$t" retry together 2048 2.375
"$t" retry together 2048 4
"$t" retry opposed 2048 4
```

The early call returns `W original` and `T wait`. Both late calls return `T copy`. Only the final, explicitly labelled laboratory line reveals that one world has two useful impacts and the other has one. See [standby.csv](standby.csv) for all 32 live trials.

### A convincing W can be wrong

* `coast` uses +1/4 and +1/8. The die takes a blow just after the pulse ends. W is missed. An early copy produces two useful blows.
* `edge` first uses the side guide alone, then a short front drive. It creates W without a blow. The early service waits and gets zero.
* `dummy` discards the same kinetic energy at a mechanically identical destination. We assign no useful output to this sink. From the start its optics are identical to A. The destination label is a laboratory distinction with no dynamical consequence.
* Rounding amplitudes to multiples of 1/4 or 1/8 removes W in A at the nominal spacing. Even then the full rounded records differ. [precision.csv](precision.csv) gives the reader and the surviving sample range separately.

## Even an early listener can lose the motion inside one strip

For a controlled initial-state test set $m=1/64$, $L=1/128$, $g=0$, $x=1/256$, $v=\pm4$. Both states have equal energy. Hold $a=-8$ through 1/64. The positive start hits the die at 0.001204208 and returns to the seat at 0.005262873. The negative start goes straight to the seat. Both are stationary by 1/128.

At 64 and 128 strips per unit each acquired displacement change is the same in both runs. So are **all** the front means $\Delta x/h-a$, even from the first sample. The hidden histories have different partitions of heat, useful impact and discarded variance. At 256 strips per unit two samples distinguish them. At 4096 there are 22. See [alias.csv](alias.csv). A failure caused by averaging must be kept separate from the late equality of two fully settled circuits.

[Back to the notebook](README.md) · [Try a different boundary](CAVITY.md)
