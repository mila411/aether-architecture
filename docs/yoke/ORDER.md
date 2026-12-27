# The load on the brake

[Try the two orders](index.html#order) · [Source and receiver](../../research/aether-yoke/src/order.rs) · [Question before connecting the line](TESTS.md#a-load-that-runs-on-disagreement)

The right spring can send its own evidence back to the sender. That failure suggests a place to put a different machine. A reader at either optical end needs to know where a wave came from. A load on the bearing can use the work of the comparison itself.

## Spend it once

Keep the [moving constraint](JOINT.md), now in isolation. Use I = μ = 0.01. Replace the brake with a matched line of the same input resistance. Its outgoing velocity is √μ Ω. With no reflection the torque on the bearing is still −μ Ω. The line carries exactly the work that used to become brake heat. It takes a quarter unit to reach a load.

The load stores the first 1/128 of absorbed work, issues one W on reaching that price and dissipates the rest. It has no clock, source name, program counter or signal for the end of an exposure. It sees each strip's duration and signed velocity. The signed travel is a position reading on the same matched load. It is not another store. The first test at a separate process boundary uses a one-shot catch. Reset is a new preparation.

## Same power on every input, in every interval

Drive each symbol for half a time unit. Wait a quarter unit between symbols. Put the other transverse components at zero. The experimenter supplies the envelopes, amplitudes and relative signs.

| Symbol | Left velocity | Right velocity | Effect at a fresh joint |
| --- | ---: | ---: | --- |
| A | +1/2 | +1/2 | Moves the slider along the constraint |
| B | +1/2 | −1/2 | Presses across it with no lever arm |

At θ = π/4, A has zero normal drive. It leaves X = 1/√2 with no kinetic energy. B on its own has zero tangential drive, so X remains zero. Apply B after A and the product of the saved position and the current normal force supplies a torque. The second wave pays for the motion. In the other order neither wave turns the joint. The two tests have identical power histories on both arms.

| Preparation | Energy arriving on the line by 4 | Signed travel | Catch |
| --- | ---: | ---: | --- |
| A then B | 0.01233554 | −0.07776015 | Paid at 2.256232 |
| B then A | 0 | 0 | Waiting |
| A then reversed B | 0.01233554 | +0.07776015 | Paid |
| A then B in an orthogonal mode | 0 | 0 | Waiting |
| A then a cancelling −A then B | 0 | 0 | Waiting |
| An earlier A before B then A | 0.01450075 | −0.04580343 | Paid |

[Orders](orders.csv), n = 2,048. Moving the two symbols apart to leave 2.5 units of darkness preserves the work in the displayed precision. Nothing in this law restores the slider in the dark. Time alone does not clear the position. The catch engages just after the second illumination has ended in the standard trial. Some of the work is still in flight. The line, the drive and the [stored motion](motion.csv) have separate accounts.

## Lose the interpretation

* Start B a quarter unit before A. They overlap and the [load receives 0.00876752](lags.csv), enough to operate in the wrong order. Giving B a lead of 5/16 leaves only 0.00494866.
* Send A and B at the same instant. The two velocities add at one end and cancel at the other. A single beam of velocity one on the left supplies exactly the same input to the joint. The entire outgoing line agrees. Neither a count of sources nor a count of events follows from W.
* Sweep the [relative orientation](turn.csv) of the second symbol. A rotation of π/4 still operates the load. At 9π/32 it waits. Rotation can put a history out of reach without removing it.
* Start with a used slider. A prior A changes what B then A will do. No reset is free in the demonstration. The cancelling exposure costs another 1/4. Its ability to undo the preparation is specific to the unturned slider.

## One pulse per arm

A different test gives the left and the right a single pulse of magnitude 1/2 each. The total dose is 1/4. It is 1/2 for an A and B pair. In [this timing sweep](arms.csv) simultaneous equal pulses and simultaneous opposite pulses both leave the fresh bearing still. Delay the right by 3/4. Equal polarities send 0.01681028 to the load and opposite polarities send 0.02730868. After both sources stop, the two main ports radiate another 0.00370158 and 0.01265418 respectively. This light and the tail of the brake line come out of remaining rotation. Reversing the arrival order reverses the sign of the load travel while preserving its energy.

## Operate the load

~~~sh
cargo build --release --locked --offline -j 1 -p aether-yoke --bin yoke
bin=target/release/yoke
"$bin" line AB 256 | "$bin" trip
"$bin" line BA 256 | "$bin" trip
"$bin" line single 256 | "$bin" catch
~~~

The first pipe emits W. The second emits nothing. The third prints a payment even though the right source was dark. The [receiver test](../../research/aether-yoke/tests/cli.rs) holds stdin open to check that the catch fires on arrival. [Measured streams](outlet.csv) compare that receiver with a second process that summarizes the whole line. The command-line source can generate its whole finite tape before writing. The constitutive step and the receiver have no need to know its end.
