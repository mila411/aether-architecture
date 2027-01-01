# Aether Architecture

**What would a luminiferous aether let us know about the world if our clocks were made of it too?**

In one of our worlds, all 32 grains wait for the neighbour on their right. The last two that could still move have already met. The clock that might tell us how long the world has been stuck has stopped with them.

[![The moving ring at launch, after 25,088 encounters and after 25,366. Ready pairs fall from ten to four to zero.](docs/frames/waiting.svg)](docs/notes/ETHER_FRAMES.md#clocks)

**[The Luminiferous Aether as a Runtime Dependency](docs/paper/sigbovik/aether-runtime-dependency.pdf)** · Six-page draft for SIGBOVIK · [HTML](docs/paper/sigbovik/index.html) · [Check the measurements](docs/paper/sigbovik/README.md)

**[Building a medium from its contradictions](docs/paper/aether-architecture.pdf)** · Research edition 05 · 40 pages · [Read online](https://mila411.github.io/aether-architecture/paper/) · [Start at page 17](https://mila411.github.io/aether-architecture/paper/#construction)

[Experiment book](research/README.md) · [Stage notes](docs/notes/README.md) · [Open questions](ROADMAP.md)

We build a succession of digital worlds in Rust. Each takes a demand once made of the light-bearing aether seriously. Make it rigid enough to transmit a wave. Let matter move through it. Give it a rest frame, then give an inhabitant only light with which to find that frame. One line of experiments follows these demands until something breaks. A second builds instruments around the properties that survive.

The experiments make claims about constructed media. Their historical sources, new assumptions, failed predictions and numerical limits are recorded together. Distributed computing supplied our first setting. A delivery system that fails can be a successful experiment.

## Who remembers the gap?

**[Purl · Construction 49](docs/purl/README.md)** &nbsp;·&nbsp; [Meet the two observers](https://mila411.github.io/aether-architecture/purl/#local) &nbsp;·&nbsp; [Compare their whole lives](https://mila411.github.io/aether-architecture/purl/#reach) &nbsp;·&nbsp; [Change the reaction](https://mila411.github.io/aether-architecture/purl/#recoil)

In one world a sign appears, disappears and appears again somewhere else. In the other it appears just once. Give the two new observers every reading from their three points, including the ones taken before they existed. **All fifteen quantities agree at all 385 dates.** The earlier event in the first world lies beyond their reach.

Bring the sites closer. Now a wave leaving the old bend can prevent the next record or make it possible. In one [working pair](docs/purl/OPERATION.md), a new bend holds the same sign in both histories. The force on its supports points in opposite directions whenever it holds that sign.

~~~sh
cargo build --release --offline --locked -j 1 -p aether-purl --bin purl --example purl_present
target/release/examples/purl_present return | target/release/purl
target/release/examples/purl_present twin   | target/release/purl
target/release/examples/purl_present first  | target/release/purl
~~~

This smaller experiment sends one present to a fresh process. The first two pipes carry identical numbers. The third changes the pressure without changing the sign. [Field note](docs/notes/ETHER_PURL.md) · [Equations](docs/purl/MODEL.md) · [Compare the pasts](docs/purl/HISTORIES.md) · [Reproduce](docs/purl/CHECKS.md) · [Data](docs/purl/TABLES.md)

## What survives the place that held it?

**[Loom · Construction 48](docs/loom/README.md)** &nbsp;·&nbsp; [Follow one pulse](https://mila411.github.io/aether-architecture/loom/#passage) &nbsp;·&nbsp; [Change one height](https://mila411.github.io/aether-architecture/loom/#twins) &nbsp;·&nbsp; [Remove the middle date](https://mila411.github.io/aether-architecture/loom/#reader)

We took out the recorder. In 765 of 1,635 warm lines that started without a place to keep a sign, the motion made one and held the sign for a unit. What happens when that place goes away?

In one pair of lines, site 3 and then site 9 record opposite signs in the two histories. Between records there is half a unit during which no point has two stable heights. The reader gets the starting motion alone. The pipe carries 48 numbers.

~~~sh
cargo build --release --offline --locked -p aether-loom -j 1
target/release/loom emit 12331 256 + | target/release/loom run
target/release/loom emit 12331 256 - | target/release/loom run
~~~

Two of 1,025 local pairs pass as repeats and one as a reversal. Of 1,025 pairs given carefully prepared pasts, none pass the same test. In the cold example even the sign of the work changes when the reader chooses the start of the account.

[Field note](docs/notes/ETHER_LOOM.md) · [The mechanics](docs/loom/MODEL.md) · [The cost of holding](docs/loom/RESULTS.md) · [Two speeds](docs/loom/SHUTTLE.md) · [Data](docs/loom/TABLES.md) · [Independent checks](docs/loom/CHECKS.md)

## Can a record prevent its own event?

**[Notch · Construction 47](docs/notch/README.md)** &nbsp;·&nbsp; [Watch the recoil](https://mila411.github.io/aether-architecture/notch/#recoil) &nbsp;·&nbsp; [Read two pasts](https://mila411.github.io/aether-architecture/notch/#twins) &nbsp;·&nbsp; [Move another body](https://mila411.github.io/aether-architecture/notch/#carry)

A warm spring reached a mark at tick 727. We attached a mass to record the visit. The spring still arrived at 727. Then we gave the mass two more places to rest. **The recorder began to write at 213. The spring never reached the mark in the 4,096 ticks we watched.**

Leave the light off. Of 649 chambers that happened to start with a ready recorder, 92 held records at time 128. In 78 the spring had never arrived, even between readings. [Lower the temperature and narrow the wells](docs/notch/EQUILIBRIUM.md#make-a-visit-energetically-impossible) and the same 92 records appear in chambers with too little energy for even one visit.

Something else can still use the displacement. Hang a second warm body from the recorder and watch it gain energy after the spring has gone by. The second body has been pulling on the record all along.

~~~sh
cargo run --release --offline --locked -p aether-notch -j 1 -- edge
cargo run --release --offline --locked -p aether-notch -j 1 -- carry like 8230
~~~

[Field note](docs/notes/ETHER_NOTCH.md) · [What counts as a record](docs/notch/MODEL.md) · [Heat alone](https://mila411.github.io/aether-architecture/notch/#heat) · [Data](docs/notch/TABLES.md) · [Reproduce](docs/notch/CHECKS.md)

## Who moved whom?

**[Cradle · Construction 46](docs/cradle/README.md)** &nbsp;·&nbsp; [Watch a mark disappear](https://mila411.github.io/aether-architecture/cradle/#edge) &nbsp;·&nbsp; [Keep five readings](https://mila411.github.io/aether-architecture/cradle/#five) &nbsp;·&nbsp; [Rock the receivers](https://mila411.github.io/aether-architecture/cradle/#bridge)

Two warm bodies can move the observer before the light does. Give the observer its own two positions and speeds at every tick and it can recover the work across the joint. Keep only five dates. **All twenty readings agree to six decimals. The pair in one chamber pays 1.721205 and its counterpart receives as much.**

Hang a third warm mass from the midpoint. Its supports can carry twenty units of extra motion between them without passing that disturbance on. Change two springs in the interior and a light that cancelled on the cold line can erase a crossing seen in the unwritten copy. At the missing crossing the receiver has still gained energy.

~~~sh
cargo run --release --offline --locked -p aether-cradle -j 1 -- edge 159
cargo run --release --offline --locked -p aether-cradle -j 1 -- exchange 0
~~~

[Field note](docs/notes/ETHER_CRADLE.md) · [Signed work](docs/cradle/MODEL.md) · [The matched histories](docs/cradle/BLIND.md) · [Where the light went](docs/cradle/MIXING.md) · [Reproduce](docs/cradle/CHECKS.md)

## What woke the hand?

**[Murmur · Construction 45](docs/murmur/README.md)** &nbsp;·&nbsp; [Read two chambers](https://mila411.github.io/aether-architecture/murmur/#twins) &nbsp;·&nbsp; [Reverse one branch](https://mila411.github.io/aether-architecture/murmur/#phase) &nbsp;·&nbsp; [Wait for a difference](https://mila411.github.io/aether-architecture/murmur/#double)

One chamber saw two lights. Another was drawn from thermal equilibrium, selected for two positive readings at time 10. **For 41 observations their two springs give identical signs.** A forty-second pair separates them. [Read every tick](docs/murmur/EQUILIBRIUM.md#read-between-the-marks) and two other preparations agree for 321 pairs.

Heat can now move a resting hand. Give the returning motion two masses to push. Both can leave without a second light. In a separate experiment we arranged a different interior that paid for both strokes at the same ticks. The first unequal sign came after the work.

~~~sh
cargo run --release --offline --locked -p aether-murmur -j 1 -- write like 32
cargo run --release --offline --locked -p aether-murmur -j 1 -- blank bath 12748
~~~

[Field note](docs/notes/ETHER_MURMUR.md) · [How often can it happen?](docs/murmur/EQUILIBRIUM.md) · [A bound for every future tick](docs/murmur/BOUND.md) · [What we had to arrange](docs/murmur/DOUBLE.md) · [Reproduce](docs/murmur/CHECKS.md)

## Can a question bring back a memory?

**[Kiln · Construction 44](docs/kiln/README.md)** &nbsp;·&nbsp; [Ask twice](https://mila411.github.io/aether-architecture/kiln/#ask) &nbsp;·&nbsp; [Level every temperature](https://mila411.github.io/aether-architecture/kiln/#flux) &nbsp;·&nbsp; [Watch a distant current arrive](https://mila411.github.io/aether-architecture/kiln/#front)

Heat can now leave every section. Two old histories stop producing different slides. Change the contact. Ask once and neither slides. Wait instead and neither slides. **Ask twice and only the opposed pair slides.** The first question paid for the conditions of the second.

Put exactly the same energy into a uniform chamber at rest. Now the two histories and an equally warm blank give the same response. Both pushes together can still produce a slide. What, exactly, would it prove about the past?

~~~sh
cargo run --release --offline --locked -p aether-kiln -j 1 -- ask 2 64
cargo run --release --offline --locked -p aether-kiln -j 1 -- level 2
~~~

[Recorded failures](docs/kiln/BREAK.md) · [A finite limit argument](docs/kiln/LIMIT.md) · [The reader](docs/kiln/READER.md) · [Independent replay](docs/kiln/CHECKS.md)

## What can a road remember after both ends forget?

**[Skein · Construction 43](docs/skein/README.md)** &nbsp;·&nbsp; [Change the reader](https://mila411.github.io/aether-architecture/skein/#press) &nbsp;·&nbsp; [Ask twice](https://mila411.github.io/aether-architecture/skein/#twice) &nbsp;·&nbsp; [Watch two hands agree](https://mila411.github.io/aether-architecture/skein/#sight)

A single relaxing arm is enough to spend the signed strain that held the last comparison. Put the same amount of heat into each road and keep its spatial pattern. Now a paid push can still tell whether the ends once faced the same way. Spread that heat evenly and the two answers coincide.

Give the reader a mass and a surface that can slide. One material slides only for opposed inputs. Another slides only for aligned inputs. **Ask twice and the second slide ceases to distinguish them.** A twin that waited until the second appointment can still answer.

~~~sh
cargo run --release --offline --locked -p aether-skein -j 1 -- press
cargo run --release --offline --locked -p aether-skein -j 1 -- sight 4
~~~

[One relaxing arm](docs/skein/BOUND.md) · [Two thermal donors](docs/skein/PRESS.md) · [The grid failure](docs/skein/MECHANISM.md#a-failure-under-refinement) · [Verify the 21 tables](docs/skein/CHECKS.md)

## What can a contact spend by holding still?

**[Temper · Construction 42](docs/temper/README.md)** &nbsp;·&nbsp; [Follow the departing wave](https://mila411.github.io/aether-architecture/temper/#unwind) &nbsp;·&nbsp; [Keep only the heat](https://mila411.github.io/aether-architecture/temper/#heat) &nbsp;·&nbsp; [Compare two ends](https://mila411.github.io/aether-architecture/temper/#balance)

A hand writes the same negative mark twice. The second time, the wave reaching it left a distant contact **1,164 steps before that contact lost its offset mark**. Stop creep at that contact and the hand stays blank through the comparison. Extend the run and it writes the opposite sign. Each world starts with the same single kick.

Load two ends of the line. As the end marks fade, a comparison of their signs can survive at the centre. In another pair of worlds both the hand and the contact offset recover. [Every local reading agrees](docs/temper/BALANCE.md#identical-evidence-different-commitments) through both events. One of those worlds will keep the mark. The other must forget it.

~~~sh
cargo run --release --offline --locked -p aether-temper -j 1 -- case unwind 16
cargo run --release --offline --locked -p aether-temper -j 1 -- balance -1 1 0 16 128 near
~~~

[The contact law](docs/temper/MECHANISM.md) · [Failure and recovery](docs/temper/SEARCH.md) · [The surviving length](docs/temper/BUDGET.md) · [Check all 26 tables](docs/temper/CHECKS.md)

## What moves before a slip?

**[Lamella · Construction 41](docs/lamella/README.md)** &nbsp;·&nbsp; [Watch the nineteen steps](https://mila411.github.io/aether-architecture/lamella/#return) &nbsp;·&nbsp; [Read a surface](https://mila411.github.io/aether-architecture/lamella/#skin) &nbsp;·&nbsp; [Exchange the two histories](https://mila411.github.io/aether-architecture/lamella/#mirror)

A hand recovers its mark for **19 steps**. Let a distant pair of masses move under the difference between two contact forces. All nineteen steps disappear. In a softer material the same instrument gives a hand **128 steps** of recovery. Neither of the two surfaces it reads has ever slipped in that second trial.

The receiver keeps an impression. Which hand did it come from? Exchange the stations and reverse the strikes. A different hand returns. The receiver makes exactly the same movements.

~~~sh
cargo run --release --offline --locked -p aether-lamella -j 1 -- demo
~~~

[The cost of moving](docs/lamella/REACTION.md) · [Vary only the shear stiffness](docs/lamella/SEARCH.md) · [What the instrument cannot know](docs/lamella/MIRROR.md) · [Reproduce the 20 tables](docs/lamella/CHECKS.md)

## Can reading a spring restore its mark?

**[Stylus · Construction 40](docs/stylus/README.md)** &nbsp;·&nbsp; [Watch the two springs](https://mila411.github.io/aether-architecture/stylus/#twins) &nbsp;·&nbsp; [Reveal the hands](https://mila411.github.io/aether-architecture/stylus/#ring) &nbsp;·&nbsp; [Follow the work](https://mila411.github.io/aether-architecture/stylus/#work)

Two hands lose their marks together. Only one gets its mark back. On seven meshes the two instruments agree on every displacement and speed they can read, **5,201,927 observations in all**. The first difference at the instruments is in the force holding the readers still.

Give the second reader a mass, a spring and just enough room to lose contact. In another trial the hand, gap and reader all go blank for 104 steps. The reader is still moving. Let it touch the hand again and the mark returns. Leave the stop open and the hand stays blank.

~~~sh
cargo run --release --offline --locked -p aether-stylus -j 1 -- demo
~~~

[One comparison writes opposite signs on two distant springs](docs/stylus/TRANSMISSION.md) · [Why the hands can still disagree](docs/stylus/RING.md) · [Reproduce the 21 tables](docs/stylus/CHECKS.md)

## Who moved when the mark went out?

**[Trestle · Construction 39](docs/trestle/README.md)** &nbsp;·&nbsp; [Reveal the foot](https://mila411.github.io/aether-architecture/trestle/#zero) &nbsp;·&nbsp; [Compare the rulers](https://mila411.github.io/aether-architecture/trestle/#rulers) &nbsp;·&nbsp; [Follow the return](https://mila411.github.io/aether-architecture/trestle/#return)

Three hands give exactly the same reading at every tick. One never carried a mark. Another carried one and lost it. The third keeps it. The scale moves with the hand.

Free the supports under the instruments. Cut the direct path while the wave is still in flight. As one hand loses its mark, its spring drives the foot underneath it. The recoil travels along the support and writes at the other end. The first remote mark comes too early to report the loss.

~~~sh
cargo build --release --offline --locked -p aether-trestle -j 1
t=target/release/trestle
"$t" run level_omit 4 bare 896
"$t" run level_cut 4 bare 2112
"$t" run level_only
"$t" run round
"$t" run no_return
~~~

In the last pair the recipient sends a wave back through its own support. Let it return and the gap between hand and ruler reaches a mark on the third passage. Collect it on the way and the gap stays blank.

[The work of the foot](docs/trestle/TRANSFER.md) · [Which spring forgot?](docs/trestle/SCALES.md) · [Three of 332 preparations](docs/trestle/SEARCH.md#earlier-light) · [Reproduce all 23 tables](docs/trestle/CHECKS.md)

## Can forgetting leave a mark?

**[Felt · Construction 38](docs/felt/README.md)** &nbsp;·&nbsp; [Return a wave](https://mila411.github.io/aether-architecture/felt/#echo) &nbsp;·&nbsp; [Cut the retreat](https://mila411.github.io/aether-architecture/felt/#retreat) &nbsp;·&nbsp; [Two possible futures](https://mila411.github.io/aether-architecture/felt/#fork)

At tick 891 a hand falls below its mark. At 2834 a hand at the other end of the line makes a record. The wave announcing the first blank could arrive no earlier than 2939.

**The work of losing the mark is already on its way.** Absorb that part of the wave and the distant hand never reads. Give it just that part and it keeps a mark of its own. In two other worlds its entire three-sign record agrees even though only one of the original hands went blank.

~~~sh
cargo build --release --offline --locked -p aether-felt -j 1
f=target/release/felt
"$f" run bare hold main
"$f" run bare echo main
"$f" run bare shed omit
"$f" run bare shed strict
~~~

[How a hand can save its own mark](docs/felt/RETENTION.md) · [The price of the return](docs/felt/TRANSFER.md) · [A bound before silence](https://mila411.github.io/aether-architecture/felt/#future) · [Repeat the experiment](docs/felt/CHECKS.md)

## Can the path remember?

**[Tether · Construction 37](docs/tether/README.md)** &nbsp;·&nbsp; [Watch the wave](https://mila411.github.io/aether-architecture/tether/#path) &nbsp;·&nbsp; [Separate the two memories](https://mila411.github.io/aether-architecture/tether/#mix) &nbsp;·&nbsp; [Exchange the recipients](https://mila411.github.io/aether-architecture/tether/#exchange)

At section 1956 the pointer has stopped. So has the mass it moved. At 1965.75 the pointer gives the right answer again. The mass has already begun to answer. **Its reply cannot reach the pointer before 2029.25.**

Make the string uniform and let only the motion of the mass emit a return. Again both ends come to rest. This time the pointer gives the wrong answer.

~~~sh
cargo build --release --offline --locked -p aether-tether -j 1
t=target/release/tether
"$t" run once echo
"$t" run once pure
"$t" run once cross
"$t" run bare cross
~~~

The last two worlds use a third instrument. In one, an extra spring compressed early. In the other, that spring was never fitted. Both first strokes clear the positive mark. On the bare road, remove either end’s residual motion at the chosen cut and the positive reading disappears.

[Take two copies at different ages](https://mila411.github.io/aether-architecture/tether/#ages). On this instrument neither original gives the early sign. Exchange the two recipients at matching dates and the bare pointer stays blank. Exchange them at different dates and it reports a spring neither road had when the early press would have happened. The side that gives this answer lost energy in the exchange.

[Stage note](docs/notes/ETHER_TETHER.md) · [Why a shared delay fails](docs/tether/PATH.md#the-delay-that-cannot-fit) · [All 83 settings](https://mila411.github.io/aether-architecture/tether/#atlas) · [Check all thirteen tables](docs/tether/CHECKS.md)

## Whose past comes back?

**[Reprise · Construction 36](docs/reprise/README.md)** &nbsp;·&nbsp; [Wait for the pointer](https://mila411.github.io/aether-architecture/reprise/#return) &nbsp;·&nbsp; [Exchange the recipients](https://mila411.github.io/aether-architecture/reprise/#swap) &nbsp;·&nbsp; [Reverse a memory](https://mila411.github.io/aether-architecture/reprise/#mark)

Two lamps fire once each. An extra spring compressed early in one world. It was fitted late in the other. The lamps turn two pointers. This time each pointer gives its answer to a mass on a spring.

At section 1956 the two observers are at exactly the same local rest. Only the recipients are still moving at the contacts. **Exchange the recipients. Each observer now recalls the other observer's past.** At 1967 both signs are legible. The next light reaches the lamps at 1974.

~~~sh
cargo build --release --offline --locked -p aether-reprise -j 1
r=target/release/reprise
"$r" run once recall 64 48
"$r" run late recall 64 48
"$r" run once keep 64 48
"$r" run once flip 64 48
"$r" run bare heavy 64 48
~~~

The first two commands run the unaltered worlds. The second pair gives the same sign back to the pointer and leaves opposite marks on the recipient. The last command has no extra spring. Its three replies are negative, positive, negative. Double mass gives [this same sequence on all 320 paid roads](docs/reprise/RETURN.md#the-same-expense-can-erase-the-difference).

[Stage note](docs/notes/ETHER_REPRISE.md) · [Why the weak mark cannot clear the scale](docs/reprise/RESIDUE.md#a-limit-between-the-samples) · [Ten materials on 83 settings](https://mila411.github.io/aether-architecture/reprise/#atlas) · [Check all seven tables](docs/reprise/CHECKS.md)

## What can a lamp remember after it has paid for a reading?

**[Witness · Construction 35](docs/witness/README.md)** &nbsp;·&nbsp; [Find the last difference](https://mila411.github.io/aether-architecture/witness/#flight) &nbsp;·&nbsp; [Add a second reader](https://mila411.github.io/aether-architecture/witness/#load) &nbsp;·&nbsp; [Move the roof](https://mila411.github.io/aether-architecture/witness/#roof)

In one world an extra spring compressed at 600 and was gone by 686. In the other we fitted it at 728. The same lamp design fires once in each world. This time the lamp must turn its own pointer. One pointer strikes the lip at 1797. The other hits the roof at 1665.

At 1956 both instruments are at rest. Every speed and displacement available to the reader agrees for 18 samples. The two different answers have already left.

~~~sh
cargo build --release --offline --locked -p aether-witness -j 1
w=target/release/witness
"$w" wire once 48 64 rub
"$w" wire late 48 64 rub
"$w" wire bare 48 64 return | "$w" read
"$w" wire bare 48 64 twin | "$w" read
"$w" wire bare 48 64 halves | "$w" read
~~~

Expect `LIP`, then `ROOF`. On the last three roads the extra spring never existed. A freely returning pointer reports one `PRESS`. Two full readers sharing the lamp report two. Give each half the load and the false reports disappear.

Keep one pointer and let it return without a brake. On [272 different runs](docs/witness/RETURN.md#the-same-word-from-every-past) the contacts take two different paths. The process that forwards only positive readings sends the same six bytes every time, even if the spring was never there.

[Stage note](docs/notes/ETHER_WITNESS.md) · [Listen to the contacts](https://mila411.github.io/aether-architecture/witness/#wire) · [What survived elsewhere](docs/witness/RETURN.md#one-light-two-recoils) · [Check all 19 tables](docs/witness/CHECKS.md)

## Can the lamp report a spring that is gone?

**[Harp · Construction 34](docs/harp/README.md)** &nbsp;·&nbsp; [Watch the second stroke](https://mila411.github.io/aether-architecture/harp/#duet) &nbsp;·&nbsp; [Turn the motion over](https://mila411.github.io/aether-architecture/harp/#turn) &nbsp;·&nbsp; [Read the lamp](https://mila411.github.io/aether-architecture/harp/#wheels)

The lamp fires once. A spring compresses at 600. We remove it when it relaxes at 686. The first difference reaches the lamp at 1458. At 1495 the lamp reports an operation on a spring that has been missing for 809 steps.

~~~sh
cargo build --release --offline --locked -p aether-harp -j 1
h=target/release/harp
"$h" run sixteen 24
"$h" bench wheels once 24 | "$h" compare
"$h" bench wheels late 48 | "$h" compare
"$h" wheels unguarded 48 16 | "$h" compare
~~~

First try a spring that gives back 99.983% of the first stroke. Then try a different receiver with an extra spring. The [bench](docs/harp/SPLIT.md#one-road-at-a-time) removes it after the first engagement in `once` and fits it too late in `late`. The pipes say `PRESS`, nothing and `PRESS`. The last answer is wrong. On a narrow road the original `beam` port gives [the same 1,156 bytes](docs/harp/DUET.md#when-there-is-nothing-left-to-read) with or without the extra spring.

[Read the field note](docs/notes/ETHER_HARP.md) · [Compare two ways of coming to rest](docs/harp/REST.md) · [Check all 40 tables](docs/harp/CHECKS.md)

## How many times can one light do the same job?

**[Coil · Construction 33](docs/coil/README.md)** &nbsp;·&nbsp; [Follow one launch](https://mila411.github.io/aether-architecture/coil/#ring) &nbsp;·&nbsp; [Reflect the second stroke](https://mila411.github.io/aether-architecture/coil/#pair) &nbsp;·&nbsp; [Watch a client wait](https://mila411.github.io/aether-architecture/coil/#client)

The last light leaves at 10.015625. At 12.25 a strip in the dark does work. At 20.25 it does the same amount again in the same direction. All 113 local transfers match if you turn the strip round. Remove the load and every byte of the escaping light stays the same.

```sh
cargo build --release --offline --locked -p aether-coil -j 1
c=target/release/coil
"$c" run pair 24
"$c" run pair 24 64 bare
"$c" light pair 24 | "$c" wait
"$c" light pair 24 64 bare | "$c" wait
```

Two strokes and none. Both clients wake. The light has gone round a road that moves with every turn. On a longer road it can [take back 99.998863%](docs/coil/RETURN.md) of the energy it first gave the ring. The bends still move. [Read the field note](docs/notes/ETHER_COIL.md), [continue a saved state](docs/coil/TAIL.md) or [check the 30 tables](docs/coil/CHECKS.md).

## Can a place that never saw the light measure its arrival?

**[Drum · Construction 32](docs/drum/README.md)** &nbsp;·&nbsp; [Watch the dark strip](https://mila411.github.io/aether-architecture/drum/#dark) &nbsp;·&nbsp; [Ask for a copy](https://mila411.github.io/aether-architecture/drum/#alias) &nbsp;·&nbsp; [Take back a push](https://mila411.github.io/aether-architecture/drum/#antipodes)

All the light has left by 1.734375. At 2.75 a strip that received none of it does work half a unit to the right. At 14.75 it does the same amount of work half a unit to the left. Subtract the two positions and you have the delay between the lights.

```sh
cargo build --release --offline --locked -p aether-drum -j 1
d=target/release/drum
"$d" marks 1 0 | "$d" infer
printf 'original\n' | "$d" exchange 6
printf 'copy\n' | "$d" exchange 6
```

The last two commands offer the same optical evidence. With a copy, both positions are +0.5. The reader would infer simultaneous lights shifted half a unit to the right. Neither lamp moved. On a shorter ring [the inferred history](docs/drum/RETURN.md#the-short-ring) produces 626,688 identical local samples, including both work episodes. [Read the field note](docs/notes/ETHER_DRUM.md) or [repeat the 30 tables](docs/drum/README.md#reproduction).

## Can a mirror answer before it has done the work?

**[Bellows · Construction 31](docs/bellows/README.md)** &nbsp;·&nbsp; [Inside the mirror](https://mila411.github.io/aether-architecture/bellows/#light) &nbsp;·&nbsp; [Three bodies](https://mila411.github.io/aether-architecture/bellows/#contact) &nbsp;·&nbsp; [Field note](docs/notes/ETHER_BELLOWS.md)

Two mirrors return identical light. By the time it reaches the last receiver, one has started to do work. The other can never reach its load unaided. The rays left too early to carry the difference.

```sh
cargo build --release --offline --locked -p aether-bellows -j 1
b=target/release/bellows
"$b" light 1.5 0 0.00000095
"$b" light 1.5 0 0.00000125
"$b" press 1.5 0 0.00000095
"$b" press 1.5 0 0.00000125
```

Compare the two pairs of energies, then `work_at_cut`. [Change the motion of the faces](https://mila411.github.io/aether-architecture/bellows/#order) to erase or reverse the apparent order of two arrivals. [Let two springs act together](docs/bellows/CONTACT.md) to continue the experiment where Keel stopped. A second stroke can be [later than the observation](https://mila411.github.io/aether-architecture/bellows/#waiting), or a second touch can do no work at all. [Reproduce the 26 tables](docs/bellows/README.md#reproduction).

## What does a free mirror remember?

**[Keel · Construction 30](docs/keel/README.md)** &nbsp;·&nbsp; [Follow one ray](https://mila411.github.io/aether-architecture/keel/#flight) &nbsp;·&nbsp; [Wait in the dark](https://mila411.github.io/aether-architecture/keel/#pulse) &nbsp;·&nbsp; [Field note](docs/notes/ETHER_KEEL.md)

The lamp is on the hammer. It fires away from the die. Recoil does the first job. At **111/64** the same light returns in time for a second blow. At **112/64** it falls short. Both runs report exactly the same three axial energies.

```sh
cargo build --release --offline --locked -p aether-keel -j 1
k=target/release/keel
"$k" stroke free 1.734375
"$k" stroke free 1.75
"$k" orbit 1.734375 2 light
"$k" orbit 1.75 2 light
```

Let the light go around again. The [second returns](docs/keel/CIRCUIT.md#move-only-one-body) differ. Move only the die, and a miss on the shorter road outshines a hit on the longer one. In another experiment a [free balance](docs/keel/BALANCE.md) can keep the order of two equal arrivals in its position after it stops. [Send four rays together](https://mila411.github.io/aether-architecture/keel/#relay) to read that position back into light.

## Whose second blow?

**[Toll · Construction 29](docs/toll/README.md)** &nbsp;·&nbsp; [Compare the two records](https://mila411.github.io/aether-architecture/toll/#twins) &nbsp;·&nbsp; [Wear out a reading](https://mila411.github.io/aether-architecture/toll/#wear) &nbsp;·&nbsp; [Field note](docs/notes/ETHER_TOLL.md)

At **4.012428585431** one mass struck a die for the second time. In another world it struck for the first time. Both directions of light on both guides agreed in **all 16,384 strips**. The first blow fit inside a single strip. [Double the optical resolution](docs/toll/TWINS.md) and the histories separate.

```sh
cargo build --release --offline --locked -j 1 -p aether-toll --bin toll
bin=target/release/toll
"$bin" twin toward 128 blows
"$bin" twin away 128 blows
```

We removed the register of work. The striker keeps only position and velocity. A wave left on a closed road can carry a past, and each reading can alter it. On an [empty road](https://mila411.github.io/aether-architecture/toll/#questions) two questions that each fail alone can do the job together. Exchange their order and the job disappears.

## Can a sender hear the work?

**[Chime · Construction 28](docs/chime/README.md)** &nbsp;·&nbsp; [Change the load](https://mila411.github.io/aether-architecture/chime/#receipt) &nbsp;·&nbsp; [Listen in the dark](https://mila411.github.io/aether-architecture/chime/#return) &nbsp;·&nbsp; [Field note](docs/notes/ETHER_CHIME.md)

We gave an absorber mass and elasticity. The sender reconstructed the motion at the far end of the line. **All 32,768 local records** were identical when the resistance turned a shaft and when it paid the same fee and wasted the balance as heat. [Only one shaft could finish the job](docs/chime/OBSERVER.md).

We blocked all incoming light at the mass just after a stroke. Its free motion returned **12% of the price of another stroke**. That much light could [make or prevent the next purchase](docs/chime/RETURN.md), depending on the sign of the last pulse.

```sh
cargo build --release --locked --offline -j 1 -p aether-chime --bin chime
bin=target/release/chime
"$bin" arm tuned shaft 2048
"$bin" arm tuned idle 2048
"$bin" line ++ 2.25 1 2048 | "$bin" catch
"$bin" line +- 2.25 1 2048 | "$bin" catch
```

The final two pipes say `long` and `short`. The two catches use the same material. Only their return flights differ. [Change the interval](https://mila411.github.io/aether-architecture/chime/#chime) to get the wrong answer, two answers or silence.

## Who sent the receipt?

**[Yoke · Construction 27](docs/yoke/README.md)** &nbsp;·&nbsp; [Try the silent arm](https://mila411.github.io/aether-architecture/yoke/#isolation) &nbsp;·&nbsp; [Hide the pilot](https://mila411.github.io/aether-architecture/yoke/#blind) &nbsp;·&nbsp; [Field note](docs/notes/ETHER_YOKE.md)

We stopped every left report at its source. At **8.429100** the right contact accepted its **own** report and released a spring. Light from that spring turned the divider and finished the left job at **9.239207**. Divert the arriving light to a separate absorber and the job can never finish under the same supply. [All 32,769 samples on the right agree](docs/yoke/SILENCE.md).

```sh
cargo build --release --locked --offline -j 1 -p aether-yoke --bin yoke
bin=target/release/yoke
"$bin" isolate light 0 2048
"$bin" isolate light 1 2048
"$bin" isolate lighter 1 2048
"$bin" line AB 256 | "$bin" trip
"$bin" line BA 256 | "$bin" trip
```

The [moving joint](docs/yoke/JOINT.md) has no assigned reflection or transmission fraction. In the third run the right hand acts sooner and sends too little across. The last two runs use the [work of turning](docs/yoke/ORDER.md) to operate a catch. The power history at each input is identical. Only the first order pays for a click.

## Can a receipt cause the work?

**[Reed · Construction 26](docs/reed/README.md)** &nbsp;·&nbsp; [Connect the return](https://mila411.github.io/aether-architecture/reed/) &nbsp;·&nbsp; [Turn a wavefront](https://mila411.github.io/aether-architecture/reed/#screen) &nbsp;·&nbsp; [Field note](docs/notes/ETHER_REED.md)

The right contact receives a completion signal at **8.712453**. The left job is still short of work. Send the reply to an absorber and it stays short. Send it to the shaft and the stroke occurs at **9.717696**. Evidence of the stroke arrives at **11.350002**.

```sh
cargo build --release --locked --offline -j 1 -p aether-reed --bin reed
bin=target/release/reed
"$bin" lab empty 2048
"$bin" lab loop 2048
"$bin" lab quiet 2048
```

The clock and the report can now [move their own guides](docs/reed/FLIGHT.md). A relaxing guide can contribute energy to a receipt. The last run waits for displacement instead. The reply never leaves by the cut. Two [other preparations](docs/reed/READING.md#two-materials) exchange the order of the work while matching 20,500 printed local readings.

## Who finished first?

**[Shuttle · Construction 25](docs/shuttle/README.md)** &nbsp;·&nbsp; [Try both worlds](https://mila411.github.io/aether-architecture/shuttle/) &nbsp;·&nbsp; [Ask for a tie](https://mila411.github.io/aether-architecture/shuttle/#null) &nbsp;·&nbsp; [Field note](docs/notes/ETHER_SHUTTLE.md)

The left shaft finishes at 6.611156. The right finishes at 6.453002. Change the apparatus. The left finishes at 6.611156 and the right at 6.703002. **Each operator gets the same local file twice.**

Separate the two bearings of the interferometer. Each end now learns about the other through light in flight. A [return spring](docs/shuttle/SHUTTLE.md#the-return) can witness that both finished before hearing of the other. It works in either order.

```sh
cargo build --release --locked --offline -j 1 -p aether-shuttle --bin shuttle
bin=target/release/shuttle
for speed in 0 .25
do
  "$bin" end right "$speed" 3
  "$bin" race "$speed"
done
"$bin" history .15625 .9 0 .015625 8192 2048 | "$bin" judge left
```

Two [local clocks](docs/shuttle/CLOCK.md) can find the speed at which the strokes would coincide. To estimate the actual speed, the last command gives one end access to the heat of its own slide. Near a tie even a [second reading of the same movement](docs/shuttle/HEAT.md#too-close-to-call) can leave the wrong shaft first.

## Which port is the sum?

**[Selvage · Construction 24](docs/selvage/README.md)** &nbsp;·&nbsp; [Release the interferometer](https://mila411.github.io/aether-architecture/selvage/#plate) &nbsp;·&nbsp; [Read the wind](https://mila411.github.io/aether-architecture/selvage/#arc) &nbsp;·&nbsp; [Field note](docs/notes/ETHER_SELVAGE.md)

The last instrument in Whorl kept a fixed angle and two equal paths. We let the light push both ends, turn the divider and twist one field against the other. The moving bearings send light back. That light helps choose which rays meet next.

Keep the incident light. Release the paths and B finishes. Release either bearing too and A finishes. Release both and neither shaft can finish. A [different load](docs/selvage/WORK.md) can still use the motion. Asking it to report a completion can prevent that very completion.

```sh
cargo build --release --locked --offline -j 1 -p aether-selvage --bin selvage
bin=target/release/selvage
"$bin" ports moving plus level
"$bin" ports twin plus level
"$bin" curve moving 0.25 motion 1024 16 0.36 1 | "$bin" recoil
"$bin" curve moving 0.25 motion 1024 16 0.36 1 | "$bin" overlap
```

A moving instrument and a stationary twin that agree on a calibration give **1.019536** and **0.986079** at B. The job costs one. In a separate experiment the last two commands give the same positions to two readers. With unequal marks on the two arms one sees a wind of −0.25. The other [uses the illuminated part as well](docs/selvage/OVERLAP.md) and finds +0.25. Even this check can accept a false wind.

## The first to finish travels less

**[Whorl · Construction 23](docs/whorl/README.md)** &nbsp;·&nbsp; [Turn the receiver](https://mila411.github.io/aether-architecture/whorl/) &nbsp;·&nbsp; [Follow the light into the dark](https://mila411.github.io/aether-architecture/whorl/#dark) &nbsp;·&nbsp; [Field note](docs/notes/ETHER_WHORL.md)

Light brings two receivers back to the same heading. Their slides sit at the pivot. Every fraction of work on B and C agrees between the worlds. A bearing can return to its old position without coming to rest.

Give both receivers the same later light. In one world only B finishes. In the other only C does. Leave the light on longer and both finish once. In **each** world the load with less final travel finished first. Even a fixed divider given the correct totals [predicts the wrong order](docs/whorl/BOUNDS.md#the-race-and-every-fixed-proportion).

```sh
cargo build --release --offline --locked -j 1 -p aether-whorl --bin whorl
bin=target/release/whorl
"$bin" race plus long
"$bin" race minus long
"$bin" dark plus level 0.125 0
"$bin" dark plus reversed 0.125 0
```

The first two calls print B then C and C then B. The other two send pulses of identical power into the same receiver. Reversing the field halfway sends a whole turn to the other exit **after the last ray**. Keeping the name and precise age of every whole turn can still leave a reader [unsure whether anybody asked](docs/whorl/RECEIPT.md).

## The third shaft turns

**[Crease · Construction 22](docs/crease/README.md)** &nbsp;·&nbsp; [Move the end](https://mila411.github.io/aether-architecture/crease/) &nbsp;·&nbsp; [Race two copies](https://mila411.github.io/aether-architecture/crease/#race) &nbsp;·&nbsp; [Field note](docs/notes/ETHER_CREASE.md)

The first shaft radiates as it turns. Its light pushes the end of its own guide away. By the time the first ray comes back, the second and third shafts are already turning. The second will never finish. The third will. Pin the end and both fall short.

```sh
cargo build --release --offline --locked -j 1 -p aether-crease --bin crease
bin=target/release/crease
"$bin" shaft shared 4
"$bin" shaft shared 64
"$bin" shaft pinned 64
"$bin" race moving
"$bin" race fixed
```

A stationary copy with two lengths of guide can finish with [exactly the same rotations](docs/crease/WORK.md#when-even-fractions-agree), down to the fractions left on each shaft. Paint a mark at nine tenths of a turn. The moving guide gives B then C. The copy gives C then B. Wait for one full turn and only C passes it on either downstream pair.

In [another instrument](https://mila411.github.io/aether-architecture/crease/#reader) a single crest pushes the end away so fast it comes home as two. Two real emitters can supply the very same return.

## The second shaft is already turning

**[Swell · Construction 21](docs/swell/README.md)** &nbsp;·&nbsp; [Connect the shafts](https://mila411.github.io/aether-architecture/swell/) &nbsp;·&nbsp; [Field note](docs/notes/ETHER_SWELL.md)

The first shaft has made 1.02009 turns. The second has made 0.38694. The reaction from the first is just arriving. The second will have light at every finite time. Given the rest of eternity it will still fall short of one turn.

```sh
cargo build --release --offline --locked -j 1 -p aether-swell --bin swell
bin=target/release/swell
"$bin" shaft coupled 1 4 0.9 0.45 4
"$bin" work coupled box
"$bin" work locked box
"$bin" work diverted box
```

Lock the first shaft and the second finishes. Divert the reaction and both finish. [The enclosure](docs/swell/WORK.md#a-whole-region-of-single-turns) covers a range of four material parameters. In a separate [closed ring](docs/swell/index.html#blind), the moving observer has the same record in a world with one optical crest and a world with two. Give it a way to read the difference and it begins to spend the evidence.

## Who chose the next light?

**[Weft · Construction 20](docs/weft/README.md)** &nbsp;·&nbsp; [Enter the ring](https://mila411.github.io/aether-architecture/weft/) &nbsp;·&nbsp; [Field note](docs/notes/ETHER_WEFT.md)

Replace one reader with a hole. Every site reports the same signed light forever. Give the ring two readers and the light stays on, with no further contact possible. No encounter receives a fresh choice. Each departure sends exactly the same motion to either side.

```sh
cargo build --release --offline --locked -j 1 -p aether-weft --bin weft
bin=target/release/weft
"$bin" contact clasp ahqqqqq 14
"$bin" contact clasp a.qqqqq 14
"$bin" contact clasp ahqqqqh 14
```

[What happened between two flashes?](docs/weft/index.html#gaps) A replayed notice defeats a reader that trusts every rise. [Try paying for work](docs/weft/index.html#pool) with the wave itself. In 3,556 placements one transfer removes all later opportunities. Change the starting motion and even three transfers are possible. In [two continuous worlds](docs/weft/index.html#twins) all optical history agrees although only one world ever returns.

## Has this light been here before?

**[Riffle · Construction 19](docs/riffle/README.md)** &nbsp;·&nbsp; [Open both pasts](https://mila411.github.io/aether-architecture/riffle/) &nbsp;·&nbsp; [Read the experiment](docs/notes/ETHER_RIFFLE.md)

Two opposite waves become the same four digits. Each point keeps its energy and loses the directions of its motions. Of the **38,416** ways to leave the dark, exactly one brings back the first wave. It does so with the same probability in the world that never had it.

```sh
cargo build --release --offline --locked -j 1 -p aether-riffle --bin riffle
bin=target/release/riffle
"$bin" collisions flight 8080 0 2561
"$bin" collisions flight 0808 0 2561
```

Read the last two frames. They are identical. Another 240 frames can never reach that darkness. [Two lamps](docs/riffle/index.html#lamps) exploit the reason. Exactly one is on. Let one reader arrive a step late and all four outcomes have equal stationary weight. In [a separate material](docs/riffle/index.html#receipt), an observer can assemble a false receipt simply by walking around the ring.

## Which way is the dark going?

**[Undertow · Construction 18](docs/undertow/README.md)** &nbsp;·&nbsp; [Open the dark frame](https://mila411.github.io/aether-architecture/undertow/#exchange) &nbsp;·&nbsp; [Read the experiment](docs/notes/ETHER_UNDERTOW.md)

Two worlds go dark. Inspect every moving direction at every point. They agree. Measure the share of energy in the stationary motion. Both give **28.7082%**. One world is already giving motion back. The other is still taking it in.

```sh
cargo build --release --offline --locked -j 1 -p aether-undertow --bin undertow
bin=target/release/undertow
for past in cold prepared
do
  "$bin" exchange "$past" critical 1
  "$bin" exchange "$past" critical 2
done
```

At the first reading compare `local_rate`. At the second compare `light`. The amplitudes are **+0.217234** and **−0.356930**. The sign of a local motion survived the common dark frame. The second launch [requires a particular preparation](docs/undertow/EXCHANGE.md).

In [another material](docs/undertow/FIELD.md) both worlds can start entirely as light. A single launch can pay for the same job twice. [Connect a clock](docs/undertow/index.html#work) and its first tick takes enough motion to prevent the second delivery. [Make a takeover decision](https://mila411.github.io/aether-architecture/undertow/#clock) · [Reproduce all 28 tables](docs/undertow/README.md#reproduce-all-28-tables)

## Has the clock been waiting long enough?

**[Ebb · Construction 17](docs/ebb/README.md)** &nbsp;·&nbsp; [Take the standby’s seat](https://mila411.github.io/aether-architecture/ebb/) &nbsp;·&nbsp; [Read the experiment](docs/notes/ETHER_EBB.md)

Four ticks arrive. The last two are simultaneous at 2.5. In one world the job will never arrive. In another it arrives at 11.5. Make a smaller change in the launch and the same four ticks can precede a job at **6.76 × 10¹⁵**. Neither world can afford a fifth tick.

```sh
cargo build --release --offline --locked -j 1 -p aether-ebb --bin ebb
bin=target/release/ebb
"$bin" fork 0    | "$bin" standby 4
"$bin" fork 0.25 | "$bin" standby 4
```

The first standby makes the only copy. The second takes exactly the same action and gets a duplicate.

This aether starts with a single velocity profile. There is no count of the lights and no schedule of meetings. A [continuous launch](docs/ebb/SCALES.md) has no first shock. A [press](docs/ebb/STAMP.md) pays a job and loses all optical evidence of it.

[The law and its cost](docs/ebb/FIELD.md) · [A permanently quiet window](docs/ebb/WINDOW.md) · [A numerical failure](docs/ebb/ACCURACY.md) · [Reproduce all 35 tables](docs/ebb/README.md#reproduce-all-35-tables)

## Where could an observer come back to?

**[Landfall · Construction 16](docs/landfall/README.md)** &nbsp;·&nbsp; [Open the observatory](https://mila411.github.io/aether-architecture/landfall/) &nbsp;·&nbsp; [Read the experiment](docs/notes/ETHER_LANDFALL.md)

A place exists for one meeting of four fronts of light. The first observer disperses over 28 fronts. Another observer forms and makes the same turn. Start over with seven separate sources and **no first observer**. All 28 amplitudes agree. So does every later observation under the same draws.

[Bring the whole field back](docs/landfall/index.html#tide). In three of 65,536 trials with alternating illumination, the entire light returns after two opposite turns. [Charge a little to report each turn](docs/landfall/index.html#dark). Both reports are correct. Now the field keeps working after the flashes stop.

```sh
cargo build --release --offline --locked -j 1 -p aether-landfall --bin landfall
for port in first turn
do
    printf '%s\n' '-2 0.5 1 1' '0.25' '-1' '-0.25' '' '' '' '' '' '' '' '' '' '' '' '' '' '' '' '' |
        target/release/landfall live 2130 "$port" 0.015625
done
```

The first load hears six strokes. The observer paid at a full turn hears two. The seed was chosen for a return at zero cost.

[The two pasts](docs/landfall/GAS.md) · [A load with no recipient](docs/landfall/LOAD.md) · [All the light](docs/landfall/HOME.md) · [Reproduce all 34 tables](docs/landfall/README.md#reproduce-all-34-tables)

## Who remembers asking?

**[Vestige · Construction 15](docs/vestige/README.md)** &nbsp;·&nbsp; [Open the observatory](https://mila411.github.io/aether-architecture/vestige/) &nbsp;·&nbsp; [Read the experiment](docs/notes/ETHER_VESTIGE.md)

A rotation sends light, disappears and forms again. No clock, log or winding count follows it through the gap. A fresh process receives one signed integer, **−62**. Was it a reply?

[Forty-nine places](docs/vestige/index.html#crossed) receive the same number in one connected medium. Their complete local records agree. Catch each place’s first departure in turn. **Only one loses its own later rotation.** At the other 48 a different first departure was necessary.

[Give the released work to two cold contacts](docs/vestige/index.html#location). A common light makes them work in opposite directions. Exchange their old motion and the two sequences change places. Exchange only their phases at the last instant and the first two strokes look perfect. A third follows.

```sh
cargo build --release --locked --offline -p aether-vestige -j 1 --bin vestige
target/release/vestige demo
target/release/vestige rebuild
```

[The causal test](docs/vestige/FIELD.md) · [Two acknowledgments](docs/vestige/PROCESS.md) · [The work before the worker](docs/vestige/LOAD.md) · [Reproduce all 34 tables](docs/vestige/README.md#reproduce-all-34-tables)

## Can a question make its own listener?

**[Knock · Construction 14](docs/knock/README.md)** &nbsp;·&nbsp; [Open the observatory](https://mila411.github.io/aether-architecture/knock/index.html) &nbsp;·&nbsp; [Read the experiment](docs/notes/ETHER_KNOCK.md)

The first motion completes a turn at 4 and falls below the rotation boundary at 10. Light makes another turn possible across the ring. Clear that distant motion after its first turn. The difference first reaches home at 35, when **both motions are below the boundary**. Left alone, the first place turns again at 43. [Erase either motion](docs/knock/index.html#again) and the later turn disappears.

[Ask a second time](docs/knock/index.html#exchange). In two prepared histories the extra question delays the first detectable difference. It also changes which history can complete another turn.

```sh
cargo build --release --locked --offline -p aether-knock -j 1 --bin knock
target/release/knock demo
```

[One law for all contacts](docs/knock/FIELD.md) · [Leave a letter in an empty line](docs/knock/PROCESS.md) · [Reproduce all 38 tables](docs/knock/README.md#reproduce-all-38-tables)

## A distance to no one

**[Span · Construction 13](docs/span/README.md)** &nbsp;·&nbsp; [Open the observatory](https://mila411.github.io/aether-architecture/span/index.html) &nbsp;·&nbsp; [Read the experiment](docs/notes/ETHER_SPAN.md)

Both points and the ruler disappear. On its sixth visit one end estimates a separation of **7.272**. The actual separation is 7.250. [Delay the other end](docs/span/index.html#reveal) and the same reader still gets 7.272. This time there is no other end.

[Bring both ends back](docs/span/index.html#pair). In one world the points move apart. In the other the ruler shrinks. All five packets at each end agree between worlds. Change the sensitivity of the springs to see when that agreement breaks.

```sh
cargo build --release --locked --offline -p aether-span -j 1 --bin span
target/release/span alone 0 | target/release/span diameter
target/release/span alone 1 | target/release/span diameter
```

[How the springs supply a length](docs/span/FIELD.md) · [Exchange complete histories](docs/span/PROCESS.md) · [Reproduce all 24 tables](docs/span/README.md#reproduce-all-24-tables)

## What crosses the gap?

**[Fathom · Construction 12](docs/fathom/README.md)** &nbsp;·&nbsp; [Open the observatory](https://mila411.github.io/aether-architecture/fathom/index.html) &nbsp;·&nbsp; [Read the experiment](docs/notes/ETHER_FATHOM.md)

Only local twist and its rate survive in this line. Two walls appear, disappear everywhere and form farther along. [Reverse the rates during the gap](docs/fathom/index.html#absence) and an earlier island returns. Reverse alternate rates at the same local energies and no island returns during the run.

[Measure the distance](docs/fathom/index.html#ruler) between two stations. On each of five guides the walls disappear at least six times between these readings. The reader gets ten local marks. It places the separation of 8.2 between 8.004 and 8.336. [Charge for taking the first reading](docs/fathom/index.html#price) and even a unique interval can be wrong.

[Follow the energy](docs/fathom/index.html#concentration) on those same journeys. A window of radius 3 moving between the two events still holds at least 82.15% of the energy on every sample when all walls are gone.

```sh
cargo build --release --locked --offline -p aether-fathom -j 1 --bin fathom
target/release/fathom demo
target/release/fathom record 160 242 | target/release/fathom read
```

[Check all 29 tables](docs/fathom/README.md#reproduce-all-29-tables), [change what qualifies as matter](docs/fathom/index.html#limits) or [replace the worker](docs/fathom/PROCESS.md) while the walls are gone.

## Can work come home?

**[Spindrift · Construction 11](docs/spindrift/README.md)** &nbsp;·&nbsp; [Open the observatory](https://mila411.github.io/aether-architecture/spindrift/index.html) &nbsp;·&nbsp; [Read the experiment](docs/notes/ETHER_SPINDRIFT.md)

Give the world one dose of matter. Flash once. It pays for work at site 0, then 16, then 0 again. [Return the last dose as heat and loose matter](docs/spindrift/index.html#flight) and the third job disappears. In another world [32 jobs leave the same entire state as zero](docs/spindrift/index.html#receipt).

[Toggle eight supplies](docs/spindrift/index.html#distance). For four layers the new launches measure which pairs began a given distance apart. At the fifth meeting the pairs still arrive. No one pays.

```sh
cargo build --release --locked --offline -p aether-spindrift -j 1 --bin spindrift
target/release/spindrift demo
target/release/spindrift record 0000010010100001011 | target/release/spindrift recover
```

The last command gives the reader only collision counts and final piles. [It returns two possible pasts](docs/spindrift/README.md#ask-what-could-have-happened). [Check all 16 tables](docs/spindrift/README.md#reproduce-all-16-tables) or [replay the three workers](docs/spindrift/PROCESS.md).

## Who saw the first flash?

**[Foam · Construction 10](docs/foam/README.md)** &nbsp;·&nbsp; [Open the observatory](https://mila411.github.io/aether-architecture/foam/index.html) &nbsp;·&nbsp; [Read the experiment](docs/notes/ETHER_FOAM.md)

For **seven steps** the sheet has no receiver anywhere. The next flash creates one sixteen sites away. It ejects a mass. [Give the sheet a history without a first flash](docs/foam/index.html#histories) and it can do exactly the same thing.

[Take the remains apart](docs/foam/index.html#remnants). Keep only the centre of nine moving sites and nothing leaves. Keep everything except the centre and nothing leaves. Keep the centre and one immediate neighbour and a mass leaves. [Let two jobs meet](docs/foam/index.html#survivor) and a third can happen after both original workers have exited.

```sh
cargo build --release --locked --offline -p aether-foam -j 1 --bin foam
target/release/foam demo
printf '%s\n' '8 4 1' . . . . . . . . | target/release/foam emit ring 32 one
```

The last command sends one flash. Two masses leave. [Send your own light](docs/foam/README.md#send-your-own-light) · [The law](docs/foam/FIELD.md) · [Why a receipt can start another job](docs/foam/index.html#recoil) · [Reproduce all 15 tables](docs/foam/README.md#reproduce-all-15-tables)

## What crossed the sheet when all the openings were gone?

**[Shoal · Construction 09](docs/shoal/README.md)** &nbsp;·&nbsp; [Explore the ring](https://mila411.github.io/aether-architecture/shoal/index.html) &nbsp;·&nbsp; [Read the experiment](docs/notes/ETHER_SHOAL.md)

For **17 contacts** light cannot cross anywhere. Then three sites open across the ring. Erase the motion at every formerly open site and the passage still appears. Reverse the motion at alternate sites, preserving the energy at each one, and it disappears.

[Start a new worker in the dark](docs/shoal/index.html#blank). Its strip was missing when the two sources flashed. It can receive their comparison. [It cannot tell whether a job was done](docs/shoal/index.html#job) if the first actuator left no acknowledgement.

```sh
cargo build --release --locked --offline -p aether-shoal -j 1 --bin shoal
target/release/shoal demo
```

[Send your own light](docs/shoal/README.md#send-your-own-front) · [Where the motion went](docs/shoal/FIELD.md) · [One receiver](docs/shoal/OPERATION.md) · [Reproduce all 23 tables](docs/shoal/README.md#reproduce-all-23-tables)

## Does light remember which side came first?

**[Vane · Construction 08](docs/vane/README.md)** &nbsp;·&nbsp; [Enter the observatory](https://mila411.github.io/aether-architecture/vane/index.html) &nbsp;·&nbsp; [Read the experiment](docs/notes/ETHER_VANE.md)

Four equal flashes reach a junction. Repeat the order of the first pair and **36.28%** of the next unit of light comes back. Reverse it and **88.11%** comes back. Mirror the entire history. The material changes sides and the observer sees exactly the same light.

[Give two junctions the same first answer](docs/vane/index.html#read). On inquiry 52 they send most of the light to different destinations. [Give the light a job](docs/vane/index.html#failure). A retry that does no work can still take away the next job.

```sh
cargo build --release --locked --offline -p aether-vane -j 1 --bin vane
target/release/vane demo
```

[Send your own light](docs/vane/README.md#run-the-junction) · [Why reading changes the answer](docs/vane/RETURN.md) · [Replay the three processes](docs/vane/PROCESS.md) · [Reproduce all 17 tables](docs/vane/README.md#reproduce-all-17-tables)

## What if the reference moves?

**[Accord · Construction 07](docs/accord/README.md)** &nbsp;·&nbsp; [Enter the observatory](https://mila411.github.io/aether-architecture/accord/index.html) &nbsp;·&nbsp; [Read the experiment](docs/notes/ETHER_ACCORD.md)

Each pulse changes the path that carries it. The two paths can move together again. A thirteen-cell path and a fourteen-cell path agree on a steady beam. Send one pulse in a new polarization and **49.99% of it reaches the difference exit**.

Give the observer two histories. In one its own instrument has changed. In the other a peer sends new light. [All 384 signed differences agree](docs/accord/index.html#eye). Let the observer pay for another question with its own light. The first difference can arrive before either body acts differently.

A [native receiver](docs/accord/processes.csv) acts 827 times with no corresponding prompt or peer beam in one run. Move a single splitter and there are none. [Accord](docs/accord/index.html#write) uses the same changing material to write the return of a relation that used to pass quietly.

```sh
cargo build --release --locked --offline -p aether-accord -j 1
printf '%s\n' '1 0 0 0 1 0 0 0' '1 0 0 0 -1 0 0 0' | target/release/accord write
```

[Feed the next signed fields yourself](docs/accord/README.md#run-the-apparatus) or [reproduce all 25 tables](docs/accord/README.md#reproduce-all-25-tables).

## Whose light was it?

**[Vigil · Construction 06](docs/vigil/README.md)** &nbsp;·&nbsp; [Compare the two worlds](docs/vigil/index.html) &nbsp;·&nbsp; [Read the experiment](docs/notes/ETHER_VIGIL.md) &nbsp;·&nbsp; [Rust](research/aether-vigil/src/optics.rs)

Kill the second process. Let the first body’s light return. Now leave the second process alive, absorb the first body’s light and let the second make a fresh beam. The first body keeps a sample of everything it sends. **All 172,032 optical bytes at the first body agree.** [Compare the signed records](docs/vigil/README.md#compare-two-processes).

Take away the instruction to start watching. A pair of moving sites can report a change of axis without knowing when a history ends. [Give the same apparatus to both bodies](docs/vigil/index.html#exchange). In one trial the second body’s return adds two lights to the first body’s future. Cut that path and contacts 85 and 88 go dark.

```sh
cargo build --offline --locked --release -p aether-vigil -j 1
s=target/release/vigil
"$s" listen 16
"$s" return eclipse 25
```

[Choose the next encounter](docs/vigil/README.md#make-the-next-encounter) yourself. Ending the input produces no further light.

## How much future does a past consume?

**[Wake · Construction 05](docs/wake/README.md)** &nbsp;·&nbsp; [Open the room](docs/wake/index.html) &nbsp;·&nbsp; [Read the experiment](docs/notes/ETHER_WAKE.md) &nbsp;·&nbsp; [Rust](research/aether-wake/src/lib.rs)

Take away the account that stores work. Leave two moving components at each of twelve points. After two lights arrive, keep only those 24 numbers. [Offer the ring a job](docs/wake/index.html#order). It answers **68 times** and misses the optical window for recognizing the earlier light. Give it seven contacts of peace first. It recognizes the light and answers **32 times**.

[Exchange two signs](docs/wake/index.html#port) to wake a second line. [Send a complete record](docs/wake/index.html#past) with all two-point correlations matched on both sublattices. One recipient can afford 51 new jobs and the other 24. [Kill the sender](docs/wake/index.html#crash) after one more effect. No later reading can reveal an effect that never entered the light.

```sh
cargo build --offline --locked --release -p aether-wake -j 1
s=target/release/wake
"$s" motion
"$s" opposite 000001011111 000001101111
"$s" order 16
"$s" inherit 37
```

## Was the old worker still shining?

**[Kindling · Construction 04](docs/kindling/README.md)** &nbsp;·&nbsp; [Open the room](docs/kindling/index.html) &nbsp;·&nbsp; [Read the experiment](docs/notes/ETHER_KINDLING.md) &nbsp;·&nbsp; [Rust](research/aether-kindling/src/lib.rs)

No place has been made a lamp. Every bond begins with zero work. Light heats the material. A difference between neighbours can pay for motion. Cut a line off from the world at contact 416. Over the next 1,024 contacts it radiates over **17,000 times** the energy it held as motion at isolation. Where was the rest?

[Offer the light a job](docs/kindling/index.html#crossing). In sixteen preparations one process answered and another took the very next request alone. The previous worker was still shining in all sixteen. The successor wrote entry one.

[Build a counter](docs/kindling/index.html#seams). Put the same dose into six of twelve cells. A single optical sum counts the warm regions in all 924 arrangements. Repeat each pulse on the same piece of aether after 4,096 contacts and the cold reader gets **zero** right.

```sh
cargo build --offline --locked --release -p aether-kindling -j 1
s=target/release/kindling
"$s" relay
"$s" fork 416
"$s" seams 000000111111 001001110110 101010101010
```

## Who lights the first lamp?

**[Ember · Construction 03](docs/ember/README.md)** &nbsp;·&nbsp; [Open the room](docs/ember/index.html) &nbsp;·&nbsp; [Read the experiment](docs/notes/ETHER_EMBER.md) &nbsp;·&nbsp; [Rust](research/aether-ember/src/circuit.rs)

Give one site a velocity. Leave two emitters and a witness still, each with a finite store of work. Light from the ring reaches A first. B can only receive it through A. At one sensitivity, **B becomes visible first**.

The two lights settle close to half a turn apart. Put the witness where they nearly cancel. It can start to shine when one source dies, and spend its own work long after both disappear. An early interruption can use up that chance. [Give the light a job](docs/ember/index.html#failure). A standby process sees exactly the same 8,136 readings after a death and behind a shutter. The same ticket is spent once in one experiment and twice in the other.

```sh
cargo build --offline --locked --release -p aether-ember -j 1
s=target/release/ember
"$s" circuit
"$s" circuit cut
"$s" closed
```

## Can a pause survive the loss of its frequency?

**[Undertone · Construction 02](docs/undertone/README.md)** &nbsp;·&nbsp; [Open the room](docs/undertone/index.html) &nbsp;·&nbsp; [Read the experiment](docs/notes/ETHER_UNDERTONE.md) &nbsp;·&nbsp; [Rust](research/aether-undertone/src/lib.rs)

Let heat spread. Give each site a velocity, let it strain its neighbours and wait to see which tones they make together. The first recipient returns every one of 24 pauses at contact two. An outside reader with a sufficiently precise instrument can still tell the histories apart.

Build again with one line of twelve sites. Under the same lamp, one history leaves the line reflecting **4.31%** of the incident light and another leaves it reflecting **78.04%**. Every new line reverses the distinction for 32 transfers. [Close three lines into a ring](docs/undertone/index.html#trigger) and the brightest outlet can keep changing. So little is needed to start the motion that a stray change in one lamp can stand in for a difference of the past.

```sh
cargo build --release --locked --offline -p aether-undertone -j 1
s=target/release/undertone
"$s" flash 1 | "$s" send | "$s" receive 1
"$s" flash 2 | "$s" series 2
```

## Can light teach another piece of aether how to answer?

**[Refrain · Construction 01](docs/refrain/README.md)** &nbsp;·&nbsp; [Open the room](docs/refrain/index.html) &nbsp;·&nbsp; [Read the experiment](docs/notes/ETHER_REFRAIN.md) &nbsp;·&nbsp; [Rust](research/aether-refrain/src/lib.rs)

Let two flashes heat different bands of a medium. Long after the motion has faded, the heat changes how that medium answers unfamiliar light. A single flash and a reference can pass the response on to a cold sample. Two such messages agree in brightness at every measured contact to roundoff. One teaches the next sample to react to a change. The other teaches it to react if either of two moments is bright.

We tried carrying thirteen contacts of delay through 32 replacements of the material. One long interval gave a correct result on **1 of 256** eight-bit beams, the empty one. Two shorter intervals, joined by a contact of flight after the journey, carried **256 of 256** at the same sensitivity. The pair costs twice the material and transfer light. These tests reopen each apparatus for every beam. In [one unbroken train](docs/refrain/index.html#live) even the pair misses light at contact 178. [Run both routes](docs/refrain/README.md#play-it-in-a-shell).

## Enter the observatories

Download the [source archive](https://github.com/mila411/aether-architecture/archive/refs/heads/main.zip), extract it and open [`docs/index.html`](docs/index.html) in a browser. The fifty-eight rooms replay measurements offline. Each individual room also works as a standalone HTML file. GitHub’s code view displays HTML as source. The [Pages setup](docs/PUBLISHING.md) describes the static site.

| Room | Intervention | Observation to look for |
| --- | --- | --- |
| [Light](docs/light/README.md) | Cross two pulses | The electric field vanishes at a point. The energy remains. |
| [Rest frames](docs/frames/README.md) | Reverse the bias of alternate clock pairs | After 32,618 encounters ten pairs can still move. |
| [Before distance](docs/origin/README.md) | Double a connected world from 24 grains to 48 under paired contacts | All **17,562** corresponding optical records agree. One asymmetric probe breaks the match. |
| [Resonance](docs/resonance/README.md) | Give two emitters equal optical histories | In one selected run only one sends an extra probe. The other crossed the threshold too soon. |
| [Continuity](docs/continuity/README.md) | Remove persistent particles | A peak divides. A world born with two peaks can later give the same rounded reading. |
| [Reunion](docs/fusion/README.md) | Give the two peaks different pasts | A single crest forms. It divides again. Each new aperture responds to both histories. |
| [The price of looking](docs/backaction/README.md) | Let the shutters absorb light | Ten readings remove two thirds of the light. With five each the motion divides again. With eight and two it stays together through time 64. |
| [Afterlight](docs/afterlight/README.md) | Equalize the energy at every emitting site | Nine pasts give nine readings. Erasing the internal phase leaves one. |
| [Recall](docs/recall/README.md) | Remove the appointments to emit and to observe | Two old impacts keep a body dark for 259 empty steps. Its light can then wake another body. |
| [Refrain](docs/refrain/README.md) | Change the signs of a signal at fixed brightness | The next medium acquires a different response to new light. |
| [Undertone](docs/undertone/README.md) | Remove private heat and the frequency list | A lost delay, an inverted reflection and a slow motion in three lines. |
| [Ember](docs/ember/README.md) | Remove the prescribed lamp and phase | A late source can appear first. A witness can use up its next alarm. |
| [Kindling](docs/kindling/README.md) | Remove the chosen emitter and initial work | Cutting off all further light can leave a job affordable. Uniform illumination can take it away. |
| [Wake](docs/wake/README.md) | Remove the work coordinate | The next job can cost a line the opportunity to reveal which light came first. |
| [Vigil](docs/vigil/README.md) | Remove the instruction to begin reading | A missing return can operate the load. An independent source can restore the exact silence. |
| [Accord](docs/accord/README.md) | Let both paths change under illumination | An optical return can align the paths or make an otherwise quiet receiver operate 740 times. |
| [Vane](docs/vane/README.md) | Let the junction acquire a direction | Mirror the entire history or reverse only its second half. Only the latter can change the common reading. |
| [Shoal](docs/shoal/README.md) | Remove every permanent opening | A new passage forms where none existed. Prevent every earlier opening and the same comparison can survive. |
| [Foam](docs/foam/README.md) | Remove the lasting receiver | One flash can buy two jobs. Two earlier payments and two stronger unpaid flashes can leave exactly the same future in a surviving strip. |
| [Spindrift](docs/spindrift/README.md) | Keep the product in the world | A returned dose can pay at home. Final piles and timed arrivals together recover a supply shape until two records coincide at nineteen places. |
| [Fathom](docs/fathom/README.md) | Remove the continuing fragment | The walls disappear. Two stations can still estimate a separation from first encounters. Their unit of length remains external. |
| [Span](docs/span/README.md) | Remove the calibrated length and the two fixed taps | A reader measures in units set by the springs. It can keep reporting a separation after losing the other end. |
| [Knock](docs/knock/README.md) | Remove the presumed partner | A rotation and a remnant give the same first return. A second question can prevent a later turn or pay for one. |
| [Vestige](docs/vestige/README.md) | Remove the witness during the gap | The same receipt can depend on a different departure. Two old motions can spend identical new light in opposite directions. |
| [Landfall](docs/landfall/README.md) | Dissolve even the receiving place | Identical light admits a past without an observer. Asking for proof of a return can leave four more jobs in the dark. |
| [Ebb](docs/ebb/README.md) | Remove the light count and the appointment to meet | A clock can finish before the job. The optical field can forget it was ever done. |
| [Undertow](docs/undertow/README.md) | Keep all the motion in the medium | A dark field can shine again. The sign of a stationary motion can change the future even when all moving directions agree. |
| [Riffle](docs/riffle/README.md) | Let motion forget its direction | A drawing returns without evidence that it is old. A pair of lamps exploits the information the lattice kept. |
| [Weft](docs/weft/README.md) | Give the collision only the motion already present | One reader lets a wave circulate. Its replacement by a hole is optically invisible. A second reader can stop the world. |
| [Swell](docs/swell/README.md) | Let arrival, absorption and re-emission overlap continuously | Two optical histories can move a body identically. The reaction from one shaft can prevent a turn already under way. |
| [Crease](docs/crease/README.md) | Let light push the end of its own path | One crest can return as two. A stationary copy can match three final rotations and reverse the order along the way. |
| [Whorl](docs/whorl/README.md) | Let the receiver turn in the light | A field can turn without changing both slide records. The past can select the only job or reverse two jobs. |
| [Selvage](docs/selvage/README.md) | Release both arms and bearings of the last comparison | A stationary source can imitate a moving plate. A report can cost the job it describes. |
| [Shuttle](docs/shuttle/README.md) | Give the two bearings finite separation and hide the laboratory clock | Two records preserve every local event in the trial while the first finisher changes. |
| [Reed](docs/reed/README.md) | Let the report and the clock deform their paths | A return can supply the very stroke the receiver believes has happened. |
| [Yoke](docs/yoke/README.md) | Let the wave pay for the moving divider | The right can pay for a silent partner’s job with no optical evidence that it did so. |
| [Chime](docs/chime/README.md) | Give the absorber inertia and let it radiate | The same returning light can accompany an idle shaft or prevent the next job. |
| [Toll](docs/toll/README.md) | Remove the tally of work | Two identical optical histories can accompany a first blow and a second blow at the same instant. |
| [Keel](docs/keel/README.md) | Give the seat, die and mirror finite mass | Recoil can bring back light in a dark guide. The first blow can shorten the road for the second. |
| [Bellows](docs/bellows/README.md) | Let the light turn inside a moving face | Opposite orders can look alike. One continuous contact can supply two intervals of power. |
| [Drum](docs/drum/README.md) | Let the skin carry the pressure of a single field | Two dark marks can measure a delay. A retry can supply the second mark of another history. |
| [Coil](docs/coil/README.md) | Let one light pay for its own return | Two equal strokes can follow the last report. The client gets that very report without a working load. |
| [Harp](docs/harp/README.md) | Give the work an elastic recipient | A strip can press a spring while returning energy. The same light can bring back news of a spring already gone. |
| [Witness](docs/witness/README.md) | Let the lamp drive the observer | A reader can spend its evidence on a correct report. Two readers can agree on a spring that never existed. |
| [Reprise](docs/reprise/README.md) | Give the report a material recipient | A pointer can regain a borrowed past. Returning a report can leave a static copy too small to read. |
| [Tether](docs/tether/README.md) | Give the path inertia and elasticity | A string can outlast both moving ends. Together two motions can clear the mark for a past neither experienced. |
| [Felt](docs/felt/README.md) | Give each catch a moving shoe and friction | A return too weak to move an unloaded shoe can save a record. The work of losing a mark can write one elsewhere. |
| [Trestle](docs/trestle/README.md) | Allow the supports and both indicators to move | A foot can write through the support after the direct line releases. Three spring histories can have one identical display. |
| [Stylus](docs/stylus/README.md) | Make a second instrument pay for its reading | A reader can restore a lost mark. Two complete display histories can still hide a difference in recovery. |
| [Lamella](docs/lamella/README.md) | Let the contact itself strain before sliding | A distant comparison can prevent or induce a recovery. Mirrored histories write the same motion. |
| [Temper](docs/temper/README.md) | Let the loaded surface creep and keep its heat | A departing wave restores a mark elsewhere. The length of an empty arm can decide whether it stays. |
| [Skein](docs/skein/README.md) | Let both arms relax and warm | One read separates two histories. The next can lose the distinction. |
| [Kiln](docs/kiln/README.md) | Let heat cross the roads and their contacts | One paid read can enable a later distinction. Full equilibrium takes it away. |
| [Murmur](docs/murmur/README.md) | Let thermal motion push the hand | A waiting load can mark again in the dark. An unwritten chamber can make the same marks. |
| [Cradle](docs/cradle/README.md) | Let the recipients push first | The central hand can recover the net from consecutive readings. Its blindness to the two recipients’ difference lets a third mass reject their rocking. |
| [Notch](docs/notch/README.md) | Give the record mass, elasticity and thermal motion | A record can prevent a visit. Heat can leave a record in a chamber that cannot afford a visit. |
| [Loom](docs/loom/README.md) | Let a uniform medium make and lose its own recording sites | Six matched pairs distinguish pasts after all sites go. The choice of a starting date can change the sign of the work. |
| [Purl](docs/purl/README.md) | Let a disappearing place continue to drive a third wave | An entire local life can agree in two worlds. The old reaction can also prevent the next record. |

## Who decides when to shine?

In [Recall](docs/notes/ETHER_RECALL.md) the last outside light reaches a body at step 121. One absorber begins to shine at 641. Its return makes another shine at 771. The clock that will measure this light only starts at 1,291. Shorten one path while keeping the energy fixed and the second body can stay dark. [Exchange the outcomes](docs/recall/index.html#chain) by changing its frequency.

[![A grid of 104 delayed returns. Four outlined cells exchange silence and a finished record when the flight time doubles.](docs/recall/chain.svg)](docs/recall/index.html#chain)

[Let the material leak](docs/recall/index.html#leak) and the clock can start before the strong burst. It can even finish without one. We supplied a yield law, two mechanical modes and a spring that must pay to start. Absolute darkness depends on the first of those choices.

## Can one eye pass on a past the other never saw?

In [Afterlight](docs/notes/ETHER_AFTERLIGHT.md), absorbed light becomes local motion in the first eye. Only that motion enters a second, dark world. The new eye sees eight successive amounts of re-emitted light. Give its reader the wrong waiting time and it can report a stroke that never occurred. [Try the false history](docs/afterlight/index.html#age).

Keep the [original world](docs/afterlight/index.html#shared) instead. In one run the new light supplies only **0.0355%** of the second eye’s intake. It changes how much of the *old* light reaches that eye. The increase in charge is **25.92 times** the directly returned share. Even a silent first eye can leave nine distinguishable records in an illuminated room.

## Can reading a past change its future?

In [the price of looking](docs/notes/ETHER_BACKACTION.md), each patch of the medium has its own strain and receives only signals that have had time to arrive. At one speed the unobserved pair stays apart. A single exposure allows a reunion in all nine preparations. At another speed, repeated readings can keep a reunited peak from dividing. [Compare the same ten withdrawals at equal cost](docs/backaction/index.html#equal). Both light profiles stay below the original detection threshold, including the one whose motion divides.

## A two-process experiment

At the first reunion the reader receives only three intensities. It knows a finite calibration library. Run the same optical record through two readers. The second forgets which way round the two shoulders appeared.

```sh
cargo build --release --offline --locked -p aether-sea -j 1
s=target/release/sea
"$s" fusion measure +- fused | "$s" fusion read 5
"$s" fusion measure +- fused | "$s" fusion read 5 fold

# Withdrawing light in the local medium
"$s" backaction measure +- b 0.25 | "$s" backaction read 5

# Equal energy at every site, with original and erased mechanical phases
"$s" afterlight measure +- direct phase | "$s" afterlight read phase 8
"$s" afterlight measure +- direct level | "$s" afterlight read level 8

# A clock that starts on local light, then one that runs 1% faster
"$s" recall past +- -+ | "$s" recall read 8
"$s" recall past +- -+ clock | "$s" recall read 8 near
```

Both passive readers recover the pair of inputs `+-`. The first also assigns them in order. The second reports `unknown` for the order. See [the equations, counterexamples and precision limits](docs/notes/ETHER_FUSION.md) before treating a successful calibration as memory. The third pipe transmits only B’s three absorbed amounts. It identifies B as `-` and A as `+` under [nominal calibration](docs/backaction/README.md).

The two Afterlight pipes carry eight charges each. One matches `+-` direct alone. The other matches all 18 cases. These are calibration repeats. See [what a changed recipient does](docs/notes/ETHER_AFTERLIGHT.md#5-a-reader-can-inherit-a-mistake).

In the last two pipes [the same two old impacts](docs/recall/README.md) reach a reader with no timestamps. The first read returns `+-,-+,1,unique`. With a faster clock the nearest answer is `-0,+-,1,unique`. Choosing the exact rule instead yields no match.

[![Measured phase profiles before contact, during the bridge, as one crest and after division.](docs/paper/reunion.svg)](docs/notes/ETHER_FUSION.md#3-fusion-is-stricter-than-connection)

## Reproduce or challenge a result

Use current stable Rust on macOS or Linux. The root workspace has **no third-party crates** and forbids unsafe code. No broker, account, remote service or GPU is needed for these commands.

```sh
cargo test --offline --locked -p aether-shoal -j 1 -- --test-threads=1
cargo test --offline --locked -p aether-foam -j 1 -- --test-threads=1
cargo test --offline --locked -p aether-spindrift -j 1 -- --test-threads=1
cargo test --offline --locked -p aether-fathom -j 1 -- --test-threads=1
cargo test --release --offline --locked -p aether-span -j 1 -- --test-threads=1
cargo test --release --offline --locked -p aether-knock -j 1 -- --test-threads=1
cargo test --release --offline --locked -p aether-vestige -j 1 -- --test-threads=1
cargo test --release --offline --locked -p aether-landfall -j 1 -- --test-threads=1
cargo test --release --offline --locked -p aether-ebb -j 1 -- --test-threads=1
cargo test --release --offline --locked -p aether-undertow -j 1 -- --test-threads=1
cargo test --release --offline --locked -p aether-riffle -j 1 -- --test-threads=1
cargo test --release --offline --locked -p aether-weft -j 1 -- --test-threads=1
cargo test --release --offline --locked -p aether-swell -j 1 -- --test-threads=1
cargo test --release --offline --locked -p aether-crease -j 1 -- --test-threads=1
cargo test --release --offline --locked -p aether-whorl -j 1 -- --test-threads=1
cargo test --release --offline --locked -p aether-selvage -j 1 -- --test-threads=1
cargo test --release --offline --locked -p aether-shuttle -j 1 -- --test-threads=1
cargo test --release --offline --locked -p aether-reed -j 1 -- --test-threads=1
cargo test --release --offline --locked -p aether-yoke -j 1 -- --test-threads=1
cargo test --release --offline --locked -p aether-chime -j 1 -- --test-threads=1
cargo test --release --offline --locked -p aether-toll -j 1 --all-targets -- --test-threads=1
cargo test --release --offline --locked -p aether-keel -j 1 --all-targets -- --test-threads=1
cargo test --release --offline --locked -p aether-bellows -j 1 --all-targets -- --test-threads=1
cargo test --release --offline --locked -p aether-drum -j 1 --all-targets -- --test-threads=1
cargo test --release --offline --locked -p aether-coil -j 1 --all-targets -- --test-threads=1
cargo test --release --offline --locked -p aether-harp -j 1 --all-targets -- --test-threads=1
cargo test --release --offline --locked -p aether-witness -j 1 --all-targets -- --test-threads=1
cargo test --release --offline --locked -p aether-reprise -j 1 --all-targets -- --test-threads=1
cargo test --release --offline --locked -p aether-tether -j 1 --all-targets -- --test-threads=1
cargo test --release --offline --locked -p aether-felt -j 1 --all-targets -- --test-threads=1
cargo test --release --offline --locked -p aether-trestle -j 1 --all-targets -- --test-threads=1
cargo test --release --offline --locked -p aether-stylus -j 1 --all-targets -- --test-threads=1
cargo test --release --offline --locked -p aether-lamella -j 1 --all-targets -- --test-threads=1
cargo test --release --offline --locked -p aether-temper -j 1 --all-targets -- --test-threads=1
cargo test --release --offline --locked -p aether-skein -j 1 --all-targets -- --test-threads=1
cargo test --release --offline --locked -p aether-kiln -j 1 --all-targets -- --test-threads=1
cargo test --release --offline --locked -p aether-murmur -j 1 --all-targets -- --test-threads=1
cargo test --release --offline --locked -p aether-cradle -j 1 --all-targets -- --test-threads=1
cargo test --release --offline --locked -p aether-notch -j 1 --all-targets -- --test-threads=1
cargo test --release --offline --locked -p aether-loom -j 1 --all-targets -- --test-threads=1
cargo test --release --offline --locked -p aether-purl -j 1 --all-targets -- --test-threads=1
cargo test --offline --locked -p aether-vane -j 1 -- --test-threads=1
cargo test --offline --locked -p aether-accord -j 1 -- --test-threads=1
cargo test --offline --locked -p aether-vigil -j 1 -- --test-threads=1
cargo test --offline --locked -p aether-wake -j 1 -- --test-threads=1
cargo test --offline --locked -p aether-kindling -j 1 -- --test-threads=1
cargo test --offline --locked -p aether-refrain -p aether-undertone -p aether-ember -j 1 -- --test-threads=1
cargo test --offline --locked -p aether-sea --test recall --test recall_cli -j 1 -- --test-threads=1
cargo test --offline --locked -p aether-sea --test afterlight --test afterlight_cli -j 1 -- --test-threads=1
cargo test --offline --locked -p aether-sea --test backaction -j 1
cargo test --offline --locked -p aether-sea --test fusion -j 1
cargo test --offline --locked -p aether-optics --bin light_lab -j 1
```

| Location | What belongs there |
| --- | --- |
| [`research/aether-optics`](research/aether-optics/) | Waves, material laws, thermal history, moving bodies and the first internal instruments |
| [`research/aether-sea`](research/aether-sea/) | Rotating media, local processes, clock conflicts, contact worlds and motion without grains |
| [`research/aether-refrain`](research/aether-refrain/) | Independent construction with a thermal spectrum, two optical ports and a relay |
| [`research/aether-undertone`](research/aether-undertone/) | Local strains, shared heat, optically coupled lines and a ring with no scheduled releases |
| [`research/aether-ember`](research/aether-ember/) | Finite emitters, a ring that lights its own sources, a luminous record and competing process claims |
| [`research/aether-kindling`](research/aether-kindling/) | Work from local heat differences, optical boundary counts and three identical workers |
| [`research/aether-wake`](research/aether-wake/) | Motion with no work coordinate, optical symmetry tests and the price of inheriting a history |
| [`research/aether-vigil`](research/aether-vigil/) | Continuous observation, signed interference and a two-body optical instrument |
| [`research/aether-accord`](research/aether-accord/) | Changing optical paths, active interrogation and a light-driven register |
| [`research/aether-vane`](research/aether-vane/) | Three moving mouths, a comparison of orders, a listening body and an unreliable allocator |
| [`research/aether-shoal`](research/aether-shoal/) | A moving sheet, emerging apertures, a pulse counter and a late worker |
| [`research/aether-foam`](research/aether-foam/) | Transient receivers, two travelling motions, recoil and kinetic exports over physical seams |
| [`research/aether-spindrift`](research/aether-spindrift/) | Loose and flying material, capture into motion and heat, physical separation measurements and their inverse |
| [`research/aether-fathom`](research/aether-fathom/) | Local torsion, interrupted islands, first-entry measurements and repeated work across an empty interval |
| [`research/aether-span`](research/aether-span/) | Intermittent observation points, internal lengths, elastic records and two simultaneous measures on a moving line |
| [`research/aether-knock`](research/aether-knock/) | Two travelling amplitudes, a local rotor, a light-only process boundary and an autonomous ring |
| [`research/aether-vestige`](research/aether-vestige/) | A field with wrapped phase, paid crests, crossed bonds and a pair of directional loads |
| [`research/aether-landfall`](research/aether-landfall/) | Disposable optical encounters, a load without an address and a search for the return of every moving front |
| [`research/aether-ebb`](research/aether-ebb/) | A continuous phase field, clocks driven by loss and local pressure that pays for work |
| [`research/aether-undertow`](research/aether-undertow/) | A closed field of directions, an internal return, a costly clock and a load with no receipt |
| [`research/aether-riffle`](research/aether-riffle/) | Local collisions, signed optical returns, two complementary lamps and a walk around a receipt |
| [`research/aether-weft`](research/aether-weft/) | Symmetric triple exchange, a charged reader, undated evidence and the worker that spends the wave |
| [`research/aether-swell`](research/aether-swell/) | Continuous contacts, charged optical comparisons, delayed shaft radiation and integer bounds on work |
| [`research/aether-crease`](research/aether-crease/) | Moving guides, recycled light, three shafts, fixed-length controls and bounds on the order of passage |
| [`research/aether-whorl`](research/aether-whorl/) | Angular recoil, signed readings, a race, dark release and dated receipts |
| [`research/aether-selvage`](research/aether-selvage/) | Moving interferometer, optical reports, stationary replays and undated motion |
| [`research/aether-shuttle`](research/aether-shuttle/) | Finite interferometer, local clocks, returned work and conditional estimates of drift |
| [`research/aether-reed`](research/aether-reed/) | Deformable flights, paid echoes, work from a premature receipt and a transverse aperture |
| [`research/aether-yoke`](research/aether-yoke/) | A free optical joint, blind flight measurements, silent receipts and work from the order of illumination |
| [`research/aether-chime`](research/aether-chime/) | Returning loads, a one-sided optical reader, a dark intervention and two catches on different lengths |
| [`research/aether-toll`](research/aether-toll/) | A striker without a count, equal optical records, a late standby and a guide that changes when read |
| [`research/aether-keel`](research/aether-keel/) | Moving endpoints, a dark interval, a fallible receipt and a balance that can reverse under inquiry |
| [`research/aether-bellows`](research/aether-bellows/) | Overlapping reflections, three bodies in contact and a press that works after both rays have left |
| [`research/aether-drum`](research/aether-drum/) | Shared optical pressure, two travelling skins, a dark recorder and the motion left after a second push |
| [`research/aether-coil`](research/aether-coil/) | One optical field, two inertial bends, a changing span, a dark load and two restricted readers |
| [`research/aether-harp`](research/aether-harp/) | Finite recipients, two wells, a spring with clearance and an emitting body that keeps its own reference |
| [`research/aether-witness`](research/aether-witness/) | Loaded rotors, a returning pointer, a moving stop and a contact-only reader |
| [`research/aether-reprise`](research/aether-reprise/) | A reciprocal impact, a sprung recipient, a dark return and a static residue |
| [`research/aether-tether`](research/aether-tether/) | Finite elastic transport, recall after joint rest and interference across different histories |
| [`research/aether-felt`](research/aether-felt/) | Material catches, self-return, transfer during forgetting and future displacement bounds |
| [`research/aether-trestle`](research/aether-trestle/) | Recoil through elastic supports, moving references and a delayed response to the receiver's own wave |
| [`research/aether-stylus`](research/aether-stylus/) | A fourth mass, delayed contact, paid transmission and two observers on one closed circuit |
| [`research/aether-lamella`](research/aether-lamella/) | A yielding surface, paid differential pair and a test of what can still move |
| [`research/aether-temper`](research/aether-temper/) | Sub-yield flow, finite thermal reservoirs and a comparison stored in the medium |
| [`research/aether-skein`](research/aether-skein/) | Local creep, variable transit, thermal memory and a paid slide |
| [`research/aether-kiln`](research/aether-kiln/) | Heat transport, equilibrium, an active read and its thermal cost |
| [`research/aether-murmur`](research/aether-murmur/) | Thermal fluctuations, a return from rest and two moving receivers |
| [`research/aether-cradle`](research/aether-cradle/) | Warm reciprocal receivers, local work measurements and common motion through a midpoint |
| [`research/aether-notch`](research/aether-notch/) | A warm three-well recorder, hidden histories and a second load driven by the record |
| [`research/aether-loom`](research/aether-loom/) | Conditional stable heights in an elastic line and a separate reader that receives only motion |
| [`research/aether-purl`](research/aether-purl/) | A local observer with no dates and a reciprocal wave driven by the disappearing place |
| [`docs/`](docs/README.md) | The paper, replays, stage notes, controls and numerical records |
| [`prototype/`](prototype/README.md) | The original addressless messaging experiment and service examples, with their own Cargo workspace |
| [`tools/`](tools/) | Small publication checks built from the recorded data |

The [architecture](ARCHITECTURE.md) says which assumptions each model retains. The [contribution guide](CONTRIBUTING.md) explains how to add a counterexample without overwriting the run it challenges. The [transport roadmap](prototype/ROADMAP.md) keeps performance and reliability questions separate from the research program.

## Citation and license

[Research edition 05](docs/paper/aether-architecture.pdf) adds the 34 constructions from Refrain to Harp on pages 17–40. The [previous edition](https://github.com/mila411/aether-architecture/blob/2d4a9924c2bfa0872477dd83ed7ced17e3c9c67f/docs/paper/aether-architecture.pdf) ends at Recall. The [citation file](CITATION.cff) uses the project team name from the original workspace. When citing a measurement, include the commit, table and selection of rows.

The workspace manifests declare the MIT license.
