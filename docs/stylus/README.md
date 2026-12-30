# Stylus · A reading can write back

Construction 40 · [Open the observatory](https://mila411.github.io/aether-architecture/stylus/#twins) · [Offline](index.html) · [Research note](../notes/ETHER_STYLUS.md) · [Rust](../../research/aether-stylus/) · [Previous · Trestle](../trestle/README.md)

**Two readers agree at every step. One of the hands they watch has recovered its mark.**

Open [Blind spot](index.html#ring). The two hands diverge under a returning wave. Select **Readers**, then **Friction**. The difference reaches the force keeping the readers still before it reaches the springs they watch.

## Give the subtraction a body

In Trestle the observer lost a mark on a scale. Either the hand H or the ruler R could have moved. The laboratory settled the question by looking at the hand against the foot P. This time cut a mass D out of the foot. Attach it with a spring and a dry contact. Give it room to move before it touches anything. Whatever it learns has to move that mass.

| Quantity | Meaning | Who can use it |
|---|---|---|
| $g=H-R$ | Old gap | The old display |
| $d=D-P$ | Travel of the new reader | The second display and the transmission line |
| $x=H-P$ | Strain of the hand spring | The laboratory can check what really happened |
| $y=R-P$ | Strain of the ruler spring | The laboratory can see what else survived |

One mark is $\theta=10^{-5}$. A spring is blank when the magnitude of its extension is strictly less than one mark. Forgetting here means loss of a specified mark. There is no erasure operation. No spring can see the table, a threshold, the name of a preparation or a clock.

## What broke

* [The same two displays can conceal different hands](RING.md). Three stations form one passive circuit. The first two lose their hand marks together. Only the second gets its mark back. Their entire $g,d$ histories and both relative speeds match bit for bit at 5,201,927 sampled instants across seven meshes. The observations exclude friction force and motion against an outside frame.
* [A read can undo the loss](RECOVERY.md). In the stronger preparation the old gap, hand strain and reader travel are all blank for 104 consecutive samples. The reader is moving. When it touches the hand again, the gap recovers first and the hand follows. On a copy that misses just the later contact, neither recovers by rest.
* [A read can undo the answer](LIGHT.md). Trestle's third-flight gap reaches −1.05026 marks in a free-reader control. A sensing contact keeps it inside one mark. The new reader ends at −2.163 marks.

## What worked

[Put a reader on the midpoint](TRANSMISSION.md). Two calibrated pasts give the same continuously changing old gap. The new readers move in opposite directions. Connect each to a distant spring. The springs end at **−1.15858** and **+1.15858** marks. Both lines are empty and all moving parts of the two instruments are at relative rest. The last link carries the distinction before the reader has a mark.

The device needs a known orientation and a suitable load. A longer line writes, loses and rewrites the far mark. A more resistant load can consume the motion that would have restored the hand. [Inspect the failures](SEARCH.md).

## Try the four experiments

~~~sh
cargo run --release --locked --offline -j 1 -p aether-stylus -- demo
~~~

The [first protocol](PROTOCOL.md) preceded the trajectories. Selection was exploratory. The [mechanics](MECHANISM.md), [table dictionary](TABLES.md) and [verification commands](CHECKS.md) give the assumptions and reproduction path. The [room](index.html) plays measured rows from this archive with no network access. Its cursor never drives the medium.
