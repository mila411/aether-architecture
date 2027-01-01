# Experiment book

**Can we build a world in which light propagates through a luminiferous aether?** The medium must have a history of its own, even between the departure of the last source and the arrival of the first observer. Distributed services give us sources, bodies and observers with which to explore that world from the inside.

The research result is a reproducible account of what happens under stated assumptions. A prediction that fails, a grid-dependent effect or a communication scheme that breaks down belongs in that account. Possible applications come afterwards.

[Research and evidence](../ARCHITECTURE.md#research) · [Historical sources and optics](../docs/notes/LIGHT.md) · [The medium in Rust](aether-optics/src/lib.rs)

Read from the most recent question backwards, or follow the [chronological index](../docs/notes/README.md). Run shell commands from the repository root. Rust and Cargo suffice for the fifty-one research crates. An example that names `prototype/Cargo.toml` uses the separate messaging workspace and needs its dependencies cached for `--offline`. Review each workload before running a sweep. The stored data and browser replays are readable without a build.

## Construction 49 · Who remembers the gap?

[Purl](../docs/notes/ETHER_PURL.md) leaves a third travelling motion in the medium. The force a newly formed observer feels can include a contribution from a place that has vanished. Every other compression has the same access to the wave.

~~~sh
cargo build --release --offline --locked -j 1 -p aether-purl --bin purl --example purl_present
bin="${CARGO_TARGET_DIR:-target}/release"
for h in return restart twin replay first other
do
  "$bin/examples/purl_present" "$h" | "$bin/purl"
done
~~~

Inspect [the producer](aether-purl/examples/purl_present.rs) and [the reader](aether-purl/src/main.rs) separately. The reader has two bonds and three velocity triples. A later start changes the count without changing any physical value. A different past can agree at the chosen instant. An exchange that continues after an observer has gone can suppress or enable the next record.

[Observatory](https://mila411.github.io/aether-architecture/purl/#local) · [Whole lives](../docs/purl/HISTORIES.md#one-entire-life) · [Recoil](../docs/purl/RECOIL.md) · [An operation](../docs/purl/OPERATION.md) · [Regenerate and check](../docs/purl/CHECKS.md)

## Construction 48 · What survives the place that held it?

[Loom](../docs/notes/ETHER_LOOM.md) gives every point the same two kinds of motion. A bend can create two stable heights, lose them and affect another bend. Releasing the pressure can prevent a subsequent mark.

~~~sh
cargo build --release --offline --locked -j 1 -p aether-loom
c="${CARGO_TARGET_DIR:-target}/release/loom"
"$c" thermal 1624
"$c" recoil 1846
"$c" twins 1624
"$c" carry 8192 4096
"$c" prepare 8192 0 + | "$c" run
"$c" emit 12331 256 + | "$c" run
"$c" emit 12331 256 - | "$c" run
~~~

The pipe sends only four quantities per material point. The [first two events](aether-loom/src/reader.rs) must stand on their own. The cold prepared line has the same signs under two ways of reading, but its [account of the work](../docs/loom/READER_RESULTS.md#one-motion-two-accounts) changes sign.

[Observatory](https://mila411.github.io/aether-architecture/loom/#passage) · [The elastic line](../docs/loom/MODEL.md) · [Change a height](../docs/loom/INHERITANCE.md) · [Two speeds](../docs/loom/SHUTTLE.md) · [Independent checks](../docs/loom/CHECKS.md)

## Construction 47 · Can a record prevent its own event?

[Notch](../docs/notes/ETHER_NOTCH.md) hangs a warm recorder on Cradle's spring. Follow the two loads until the first ridge changes the force. Try the same history with too little energy for an arrival, then ask for two different pasts that share every local reading. A second warm mass takes its motion from the recorder and can pull back.

~~~sh
cargo build --release --offline --locked -j 1 -p aether-notch
c="${CARGO_TARGET_DIR:-target}/release/notch"
"$c" edge
"$c" bath 1978
"$c" ceiling 1978
"$c" twins
"$c" carry like 8230
"$c" carry blank 8487
"$c" stream like 8230
~~~

The last command lets the chamber run without accumulating a score. Its raw coordinates go to standard output. Compare the [moving state](aether-notch/src/lib.rs) with the [laboratory record](aether-notch/src/study.rs).

[Observatory](https://mila411.github.io/aether-architecture/notch/#recoil) · [Forces](../docs/notch/MODEL.md) · [Thermal control](../docs/notch/EQUILIBRIUM.md) · [Two pasts](../docs/notch/TWINS.md) · [Second body](../docs/notch/CARRY.md) · [Independent replay](../docs/notch/CHECKS.md)

## Construction 46 · Who moved whom?

[Cradle](../docs/notes/ETHER_CRADLE.md) confines both receivers and puts them in thermal equilibrium with the line before writing. Compare the signed work on two bodies, give the hand a rounded record or let a third mass ride their midpoint. Try the disappearance at 159, then repeat it on the coarse grid that loses the distinction.

~~~sh
cargo build --release --offline --locked -j 1 -p aether-cradle
c="${CARGO_TARGET_DIR:-target}/release/cradle"
"$c" run like 0
"$c" run buried 0
"$c" exchange 0
"$c" gauge 0 512 0.01
"$c" bridge like 0
"$c" edge 159
"$c" edge 159 16 probe
~~~

[Warm law](../docs/cradle/EQUILIBRIUM.md) · [Local work](../docs/cradle/SIGHT.md) · [Five dates](../docs/cradle/BLIND.md) · [Midpoint](../docs/cradle/CRADLE.md) · [Missing mark](../docs/cradle/MIXING.md) · [Reproduce](../docs/cradle/CHECKS.md)

## Construction 45 · What woke the hand?

[Murmur](../docs/notes/ETHER_MURMUR.md) replaces 222 units of thermal capacity with 222 internal springs and masses. Wait with no new light. Then clear every visible motion at age 32, reverse the first interior column, or try an unwritten chamber that moved an output on its own.

~~~sh
cargo build --release --offline --locked -j 1 -p aether-murmur
m="${CARGO_TARGET_DIR:-target}/release/murmur"
"$m" write like 0
"$m" write like 32
"$m" write like 32 1
"$m" blank bath 12748
"$m" odds
cargo run --release --offline --locked -j 1 -p aether-murmur --example murmur_twins
~~~

[Exchange](../docs/murmur/MODEL.md) · [Equilibrium](../docs/murmur/EQUILIBRIUM.md) · [Departure](../docs/murmur/OPERATION.md) · [Contact or eternal silence](../docs/murmur/BOUND.md) · [One state, both tests](../docs/murmur/DOUBLE.md) · [Reproduce](../docs/murmur/CHECKS.md)

## Construction 44 · What can a question write?

[Kiln](../docs/notes/ETHER_KILN.md) lets heat move through the roads and contacts. Try the old press, the new two-push reader and a world with identical temperatures but surviving currents.

~~~sh
cargo build --release --offline --locked -j 1 -p aether-kiln
k="${CARGO_TARGET_DIR:-target}/release/kiln"
"$k" skein
"$k" ask 2 64
"$k" ask 2 8 impact
"$k" level 2
~~~

[Heat and motion](../docs/kiln/MODEL.md) · [Limit](../docs/kiln/LIMIT.md) · [Read twice](../docs/kiln/READER.md) · [Remote currents](../docs/kiln/FRONT.md) · [Reproduce](../docs/kiln/CHECKS.md)

## Construction 43 · What survives a relaxing path?

[Skein](../docs/notes/ETHER_SKEIN.md) exchanges the permanent strain of Temper’s lines for local heat. Compare an intact reader with a second reader that had to ask before. Then try to distinguish a change in contact mobility from a longer path by hand motion alone.

~~~sh
cargo build --release --offline --locked -j 1 -p aether-skein
s="${CARGO_TARGET_DIR:-target}/release/skein"
"$s" fall
"$s" hold 4096
"$s" heat
"$s" press
"$s" sight 4
~~~

[The local law](../docs/skein/MECHANISM.md) · [Lifetime](../docs/skein/BOUND.md) · [A physical slide](../docs/skein/PRESS.md) · [The matched hand](../docs/skein/OBSERVER.md) · [21 tables and independent checks](../docs/skein/CHECKS.md)

## Construction 42 · What did the contact send before forgetting?

[Temper](../docs/notes/ETHER_TEMPER.md) lets the loaded surface creep. Keep both local heat reservoirs and charge the response to the incoming waves. Follow the original negative mark into a second writing. Then try to retain a comparison after both ends have lost their marks.

~~~sh
cargo build --release --offline --locked -p aether-temper -j 1
t=target/release/temper
"$t" demo
"$t" case unwind 16
"$t" case unwind 16 96
"$t" case stop 16
"$t" case narrow 4
"$t" case narrow 16
"$t" balance -1 1 0 16 128 near
"$t" balance -1 1 0 16 128 far
~~~

[The departure](../docs/temper/index.html#unwind) · [Reversing the effect](../docs/temper/SEARCH.md) · [The same evidence](../docs/temper/ORIGIN.md) · [Two ends](../docs/temper/BALANCE.md) · [26 tables and independent checks](../docs/temper/CHECKS.md)

## Construction 41 · Can the support speak before it slides?

[Lamella](../docs/notes/ETHER_LAMELLA.md) gives the holding surface a mass and an elastic displacement. Let two far masses move under a difference of returning waves. Compare a locked termination, a yielding pad and an instrument that moves without writing. Then change only the shear stiffness.

~~~sh
cargo build --release --offline --locked -p aether-lamella -j 1
l=target/release/lamella
"$l" demo
"$l" run clear 4
"$l" run firm 16 mixed elastic
"$l" run k=61 16
"$l" run k=0.1875 16
"$l" run soft 16 reverse swap
"$l" run soft 16 equal skew
~~~

[Replay the nineteen missing steps](../docs/lamella/index.html#return) · [Read the pad](../docs/lamella/index.html#skin) · [The mirror](../docs/lamella/MIRROR.md) · [20 tables and an independent check](../docs/lamella/CHECKS.md)

## Construction 40 · What happens when the reader moves?

[Stylus](../docs/notes/ETHER_STYLUS.md) takes the instrument that measured the hand against the foot and gives it part of the mass of the foot. Compare both sides of a loaded pair, disable only a later contact and try two different flight times. The last two runs put both observers in one world.

~~~sh
cargo build --release --offline --locked -p aether-stylus -j 1
s=target/release/stylus
"$s" twins listen
"$s" twins give
"$s" twins give open
"$s" wire short
"$s" wire long
"$s" light round 99
"$s" ring 3327
"$s" ring 3327 opposite
~~~

The weaker third strike leaves the readers in agreement through time 320. Inspect the two hands at tick 6,877. [Blind spot](../docs/stylus/index.html#ring) · [The cost of retouch](../docs/stylus/RECOVERY.md) · [Both ends of the line](../docs/stylus/TRANSMISSION.md) · [21 tables](../docs/stylus/TABLES.md) · [Independent checks](../docs/stylus/CHECKS.md)

## Construction 39 · What can the support remember?

[Trestle](../docs/notes/ETHER_TRESTLE.md) gives every spring and dry contact a moving support. Close the direct line before the wave reaches C. Try the whole support wave, remove the part emitted during B's retreat and pass only that part. Then make C's hand and ruler equal. Compare the hand entries with the gap entries.

~~~sh
cargo build --release --offline --locked -p aether-trestle -j 1
t=target/release/trestle
for case in cut split omit only level_cut level_omit level_only round no_return two_lines
do
  "$t" run "$case"
done
"$t" scale fall 4 1
~~~

In the last command read the two hand columns at tick 15 and the two gap columns at 175. Increase the final stiffness factor to 1.05 to break the symmetry. [Same zero](../docs/trestle/index.html#zero) · [Energy and impulse](../docs/trestle/MECHANISM.md) · [What a return can do](../docs/trestle/TRANSFER.md#the-receiver-writes-back) · [Which examples failed?](../docs/trestle/SEARCH.md) · [Independent tests](../docs/trestle/CHECKS.md)

## Construction 38 · Can forgetting leave a mark?

[Felt](../docs/notes/ETHER_FELT.md) removes both exact silence tests. Each hand moves against a sprung brake shoe. A hand can save a mark with an echo too weak to move an unloaded shoe. In a different apparatus a wave emitted during retreat leaves a permanent mark elsewhere.

~~~sh
cargo build --release --offline --locked -p aether-felt -j 1
f=target/release/felt
"$f" run bare hold main
"$f" run bare echo main
"$f" run bare shed main
"$f" run bare shed omit
"$f" run bare pair both
"$f" run bare fork main
"$f" run bare fork both
~~~

The final pair has the same remote sign at every step but only one upstream blank. [Two worlds](../docs/felt/index.html#fork) · [Contact law](aether-felt/src/contact.rs) · [Future intervals](../docs/felt/index.html#future) · [Independent reader](../tools/check_felt.rs) · [Reproduction](../docs/felt/CHECKS.md)

## Construction 37 · Can the path answer on its own?

[Tether](../docs/notes/ETHER_TETHER.md) replaces the instantaneous link to the recipient with two massive, elastic spans. One pulse moves a remote mass. After both ends are at rest, a travelling disturbance can move the pointer again. On the original road a reflection at the join arrives a full time unit before an answer from the remote mass could reach it.

~~~sh
cargo build --release --offline --locked -p aether-tether -j 1
t=target/release/tether
"$t" run once echo
"$t" run once sink
"$t" run once short
"$t" run once pure
"$t" run bare duet
"$t" run bare cross
~~~

The first two returns agree until the load can matter. The shorter uniform string tests a different origin at the same time of arrival. In the last two instruments a positive reading occurs without an early press. Exchange the recipients between two roads without that event and the date of exchange can decide whether a positive mark clears. With [staggered ages](../docs/tether/INTERFERENCE.md#a-mark-that-neither-original-made) the pair can produce a mark that neither unaltered road produced. The [test](aether-tether/tests/phase.rs) rebuilds both roads from a fresh launch.

[Path](../docs/tether/index.html#path) · [Two moving ends](../docs/tether/INTERFERENCE.md) · [Original protocol](../docs/tether/PROTOCOL.md) · [Local motion](aether-tether/src/lib.rs) · [Reproduction](../docs/tether/CHECKS.md)

## Construction 36 · What can give an observation back?

[Reprise](../docs/notes/ETHER_REPRISE.md) puts a mass and a nonlinear spring at the two faces of the reporting fork. The recipient starts at rest, has no access to light and receives only an impulse from the pointer. On its return it can find that pointer at rest or travel through an empty seat.

~~~sh
cargo build --release --offline --locked -p aether-reprise -j 1
r=target/release/reprise
"$r" run once recall 64 48
"$r" run late recall 64 48
"$r" run once open 64 48
"$r" run once stiff 64 48
"$r" run bare heavy 64 48
"$r" run once hold 64 48
"$r" run once keep 64 48
"$r" run once flip 64 48
~~~

The first two give opposite returns after eight common still samples. Uncoupling the seat allows the mass to pass through. Raising the cubic coefficient from 3200 to 4000 brings the mass back too early. It has to come round again with the opposite sign. A double mass on a bare road gives three paid replies. The last three cases keep the first blow, keep a trace after giving it back, and reverse the trace while preserving the answer.

[Exchange two recipients](../docs/reprise/index.html#swap) · [First plan](../docs/reprise/PROTOCOL.md) · [Force and friction](aether-reprise/src/bob.rs) · [What can stay legible](../docs/reprise/RESIDUE.md) · [Reproduction](../docs/reprise/CHECKS.md)

## Construction 35 · Can the lamp move the observer?

[Witness](../docs/notes/ETHER_WITNESS.md) charges the differential between the rotors for moving a massive pointer. The instrument begins seated. An impact on the lower stop means the extra spring compressed early. A hit on the upper one is the competing reading. Timing and rotor speeds stay inside the apparatus.

~~~sh
cargo build --release --offline --locked -p aether-witness -j 1
w=target/release/witness
"$w" wire once 28 64 solo
"$w" wire once 29 64 solo
"$w" wire once 48 64 rub
"$w" wire late 48 64 rub
"$w" wire bare 48 64 return
"$w" wire late 48 96 parked
"$w" wire late 48 96 slide
~~~

Stop at 28 to miss the answer. Allow one more unit to see `LIP`. In the next two runs the throw opens two friction contacts. The two reports differ. From 1956 through 1973 both pointers, both pairs of rotors and both rubbing hands have exactly the same local state. Exchange the [next light](../docs/witness/RETURN.md#one-light-two-recoils) to find a difference in the translation of the lamp.

With no extra spring and free return, count five contacts including a false lower strike. In the last pair a slide pays the same price on both roads. Link the roof to that slide and an erroneous `LIP` becomes a correct `ROOF`. Change the dose to find the limit of this correction.

[Observe](../docs/witness/index.html#flight) · [Plan](../docs/witness/PROTOCOL.md) · [Pointer](aether-witness/src/pointer.rs) · [Return guide](aether-witness/src/flyback.rs) · [Moving stop](../docs/witness/CARRIAGE.md) · [Reproduction](../docs/witness/CHECKS.md)

## Construction 34 · What did the first stroke leave in the recipient?

[Harp](../docs/notes/ETHER_HARP.md) replaces Coil's work outlet with masses and springs. Try a second stroke eight time units after the first. At period eight it reinforces the motion. At period sixteen it takes almost everything back.

~~~sh
cargo build --release --offline --locked -p aether-harp -j 1
h=target/release/harp
"$h" run eight 24
"$h" run sixteen 24
"$h" run sixteen 24 64 q
"$h" mark catch 21
"$h" mark catch 29
"$h" run duet 10 64 both
"$h" wheels duet 24 | "$h" compare
~~~

Turn over the displacement alone. The second payment changes sign at fixed energy. Switch to two wells to read `RIGHT` and then `UNBOUND`. In the two-spring control the strip gives energy back and a local pair still presses. The last run leaves the springs alone. The lamp uses some of the light it launched to keep an earlier reference and some to read a later difference.

[Observe](../docs/harp/index.html#duet) · [Plan](../docs/harp/PROTOCOL.md) · [Contact](aether-harp/src/receiver.rs) · [Sign controls](../docs/harp/TURN.md) · [Lamp](../docs/harp/SPLIT.md) · [Reproduction](../docs/harp/CHECKS.md)

## Construction 33 · Who sent the second light?

[Coil](../docs/notes/ETHER_COIL.md) places one sheet of light in the initial field. A pair of guides must accept the momentum of every turn. They move apart on the outward and return journeys. The travelling light can reach the far face just as both elastic waves arrive, or return home in time to push again.

```sh
cargo build --release --offline --locked -p aether-coil -j 1
c=target/release/coil
"$c" run first 11 64 bare
"$c" run far 11 64 bare
"$c" run loop 35
"$c" strip loop 19 | "$c" dial
"$c" strip pair 24 | "$c" dial
```

Compare the energy of the skins with that of the steering bodies. Then look at the six strokes of the closed road. The first two give a flight time from the two places where the strip did work. Let the entrance slip past the light. The new pair of strokes has equal costs, equal signs and no reading. A [second continuation](../docs/coil/TAIL.md) begins with the exact bits left when the light has gone.

[Observe](../docs/coil/index.html#ring) · [Plan](../docs/coil/PROTOCOL.md) · [Local law](aether-coil/src/lib.rs) · [First return](../docs/coil/RETURN.md) · [Work](../docs/coil/DARK.md) · [Client processes](../docs/coil/READERS.md) · [Reproduction](../docs/coil/CHECKS.md)

## Construction 32 · Two marks in the dark

[Drum](../docs/notes/ETHER_DRUM.md) replaces the independent guides in Bellows with a single signed field. Motion crosses a periodic elastic surface. Two lights can leave a delay in the positions where a passive load receives energy, long after all the light has left. A second reading can also belong to the wrong encounter.

```sh
cargo build --release --offline --locked -p aether-drum -j 1
d=target/release/drum
"$d" inspect 1 0 19
"$d" marks 1 0 | "$d" infer
"$d" marks 0 0.5 | "$d" infer
"$d" marks 1 1 | "$d" infer
printf 'copy\n' | "$d" exchange 6
```

The first two readings recover the lamps. The third gives two wrong numbers. Asking for a copy in the first experiment supplies the positions of the second. [Change the circumference](../docs/drum/RETURN.md#the-short-ring) and the two histories can agree on every local sample through both marks.

With the load removed, a light at the far side of the ring can take back nearly all the energy a previous one lost. Reversing the order of a reflected profile changes how much motion remains even at the same price. [Compare the independent integral](../docs/drum/ANTIPODES.md#why-the-order-enters).

[Observe](../docs/drum/index.html#dark) · [Plan](../docs/drum/PROTOCOL.md) · [Shared pressure](aether-drum/src/contact.rs) · [Late work](../docs/drum/WRITING.md) · [Native clients](aether-drum/examples/drum_controls.rs) · [Reproduction](../docs/drum/README.md#reproduction)

## Construction 31 · The mirror answered first

[Bellows](../docs/notes/ETHER_BELLOWS.md) lets light slow to rest inside a moving face. [Two coupled faces](aether-bellows/src/optics.rs) can pass the order of two overlapping arrivals to the brightness of the returning light. Give both experiments the same opening motion. Two opposite orders now look alike to the detector.

```sh
cargo build --release --offline --locked -p aether-bellows -p aether-ebb -j 1
b=target/release/bellows
"$b" order 0.5 0 | "$b" read 1.4551915228366852e-11
"$b" ring 0.5 -0.009828485 | "$b" read 1.4551915228366852e-11
"$b" ring -0.5 -0.009828485 | "$b" read 1.4551915228366852e-11
"$b" three 128 0
"$b" serial back
"$b" serial front
"$b" three 256 0
"$b" light 1.5 0 0.00000095 | "$b" listen | target/release/ebb standby 1
```

The detector reports `L`, `tie` and `tie`. The two serial controls conserve momentum and energy but disagree on whether any work was done. The last command asks for a copy. [Sending that copy](../docs/bellows/PRESS.md#sending-the-same-two-rays-again) can suppress future output or make a previously idle load work.

[Observe](../docs/bellows/index.html#order) · [Plan](../docs/bellows/PROTOCOL.md) · [Energy law](../docs/bellows/MEDIUM.md) · [Three starting sections](../docs/bellows/CONTACT.md#three-starting-sections) · [Independent checks](../docs/bellows/CHECKS.md) · [Reproduce all 26 tables](../docs/bellows/README.md#reproduction)

## Construction 30 · The distance a receipt travels

[Keel](../docs/notes/ETHER_KEEL.md) releases Toll’s seat, die and distant reflector. A [moving hammer](aether-keel/src/mechanics.rs) can be at rest relative to its seat while the two travel together. After all active light has left, their motion can change a returning ray or excite [a fresh pulse](aether-keel/src/release.rs) on contact with the end.

```sh
cargo build --release --offline --locked -p aether-keel -p aether-ebb -j 1
k=target/release/keel
e=target/release/ebb
"$k" probe aligned 0.000244140625 | "$k" listen | "$e" standby 1 | "$k" retry aligned 0.000244140625
"$k" probe away 0.5 | "$k" listen | "$e" standby 1 | "$k" retry away 0.5
"$k" scale away away 0.5
"$k" scale away away 1.5
```

The two shell replays finish with zero and two useful blows. The [live process trial](../docs/keel/BALANCE.md#the-client) keeps the apparatus running across the decision. On the last two lines the reader stops at opposite displacements. Compare [one shot with two half shots](../docs/keel/BALANCE.md#one-shot-and-two-half-shots).

[Observe](../docs/keel/index.html#flight) · [Prior protocol](../docs/keel/PROTOCOL.md) · [Reach of a second blow](../docs/keel/FLIGHT.md) · [Close the exit](../docs/keel/CIRCUIT.md) · [Four rays leave together](../docs/keel/RELAY.md) · [Reproduce all 24 tables](../docs/keel/README.md#reproduction)

## Construction 29 · Whose second blow?

[Toll](../docs/notes/ETHER_TOLL.md) removes the work tally. The [mass](aether-toll/src/contact.rs) can strike, leave, return to its seat and go completely still. A [travelling wave](aether-toll/src/loopback.rs) that left before the first stroke can strike again. Two different initial motions can produce identical optical records and a common blow with different ordinals.

```sh
cargo build --release --offline --locked -j 1 -p aether-toll -p aether-ebb --bins
t=target/release/toll
"$t" twin toward 128 blows
"$t" twin away 128 blows
"$t" retry together 2048 4
"$t" retry opposed 2048 4
"$t" touch ++ 2048 0 0.625 | "$t" feel
"$t" touch ++ 2048 32 0.625 | "$t" feel
```

Both [late calls](../docs/toll/WITNESS.md) send a copy. The service pays twice in one world. The final two probes listen at the same offset. Only the second registers motion. The preceding probes at a different offset made the new reading possible. [Compare the full tapes](../docs/toll/TWINS.md#compare-the-pipes) · [Build the instrument](../docs/toll/CAVITY.md) · [Reproduce 27 tables](../docs/toll/README.md#reproduction).

## Construction 28 · Can a sender hear a stroke?

[Chime](../docs/notes/ETHER_CHIME.md) replaces matched absorbers with [masses on springs](aether-chime/src/end.rs). A [one-sided reader](aether-chime/src/listen.rs) reconstructs the retarded motion of a far load from six signed velocities. It can lose the projection, mistake a calibration error for a release, or see the work of the resistance perfectly and infer the wrong destination.

```sh
cargo build --release --offline --locked -j 1 -p aether-chime -p aether-ebb --bins
bin=target/release/chime
for route in shaft idle heat clutch held
do
    "$bin" arm tuned "$route" 2048
    "$bin" expose tuned "$route" 2048 | "$bin" read tuned 2048 budget 5 | target/release/ebb standby 1
done
"$bin" line ++ 2.25 1 2048 | "$bin" catch
"$bin" line +- 2.25 1 2048 | "$bin" catch
"$bin" line +- 2.5 1 2048 | "$bin" catch
```

The same [process input](../docs/chime/ebb.csv) accepts one paid stroke and one wasted fee. A separate [controlled blackout](../docs/chime/RETURN.md) isolates the return from stored motion. In an [unscreened device](aether-chime/src/duet.rs), the work on two different lengths can compare relative signs. An extra quarter unit between starts can fire both catches. [Run the 21 tables](../docs/chime/README.md#replay) · [Test one observer on another integration](../docs/chime/CHECKS.md).

## Construction 27 · Who divides the returning light?

[Yoke](../docs/notes/ETHER_YOKE.md) joins two line ends to a [free bearing](aether-yoke/src/joint.rs). The angle, angular velocity and sliding positions determine both outgoing fields. Drive the joint with a report, let a spring speak through the same joint, then absorb the report at its source on one side. A [mistaken receipt](../docs/yoke/SILENCE.md) can release enough work to finish the job. A [second calculation](aether-yoke/examples/audit.rs) follows the light in medium time.

```sh
cargo build --release --locked --offline -j 1 -p aether-yoke -p aether-ebb --bins
bin=target/release/yoke
"$bin" isolate light 0 2048
"$bin" isolate light 1 2048
for case_name in empty one-percent full
do
  "$bin" lab "$case_name" 2048
  "$bin" wire "$case_name" right reply 4 128 | target/release/ebb standby 1
done
for view in blind pilot
do
  "$bin" expose plus "$view" 256 | "$bin" read
  "$bin" expose minus "$view" 256 | "$bin" read
done
"$bin" line AB 256 | "$bin" trip
"$bin" line BA 256 | "$bin" trip
```

On the common guide the [same decision](../docs/yoke/RECEIPT.md#what-the-waiting-process-hears) accompanies a previous stroke, a future one and an impossible one. In the [optical test](../docs/yoke/BLIND.md), a calibrated pilot reveals two different flights behind one received wave. On the [third line](../docs/yoke/ORDER.md), equal power histories in different orders give one click and silence. A used slider, overlapping pulses and a single arm defeat a general interpretation of the click. [Run the 26 tables](../docs/yoke/README.md#replay).

## Construction 26 · Can a receipt cause the work?

[Reed](../docs/notes/ETHER_REED.md) gives clock light and report light either separate [sliding folds](aether-reed/src/fold.rs) or one surface to push together. A marked displacement survives a change in duration. A report of the same displacement can gain energy and trip the shutter before there is a stroke.

```sh
cargo build --release --locked --offline -j 1 -p aether-ebb --bin ebb
cargo build --release --locked --offline -j 1 -p aether-reed --bin reed
bin=target/release/reed
for case_name in empty loop quiet
do
  "$bin" lab "$case_name" 2048
  "$bin" wire "$case_name" right proof 3 128 | target/release/ebb standby 1
done
"$bin" expose wrong left 8192 2048 | "$bin" read left
```

The last reader knows the time between two arrivals in units of its own motion. It recovers an interval **at the fold** from the amount paid for each displacement. [Two materials](../docs/reed/READING.md#two-materials) can preserve that interval and reverse the order at departure. The [separate outlet](../docs/reed/WAVEFRONT.md) spends one spring on a pair of fields. Mirror the first and the strongest direction of the second changes sign. See [all 17 tables and both integrations](../docs/reed/README.md#replay).

## Construction 25 · Who finished first?

[Shuttle](../docs/notes/ETHER_SHUTTLE.md) gives the interferometer a finite length. Two [contacts](aether-shuttle/src/bridge/contact.rs) turn at opposite ends. A separate clock mode releases each lamp on the first local pitch. Neither end receives the other clock's readings.

```sh
cargo build --release --locked --offline -j 1 -p aether-ebb --bin ebb
cargo build --release --locked --offline -j 1 -p aether-shuttle --bin shuttle --example shuttle_measure
bin=target/release/shuttle
"$bin" marks right .25 .999 | "$bin" read .999
"$bin" card left .15625 | "$bin" judge left
"$bin" card right .15625 | "$bin" judge right
"$bin" stream return left .25 3 | target/release/ebb standby 1
"$bin" stream return left .25 4 | target/release/ebb standby 1
"$bin" history .25 1 0 .027487 8192 1024 | "$bin" judge left .027487
```

The cards give the speed of a simultaneous pair, about 0.158159. A [process](../docs/shuttle/SHUTTLE.md#a-waiting-process) can wait for a reciprocal payment without knowing the actual speed. The last experiment pays for evidence and gets the [wrong order](../docs/shuttle/HEAT.md#too-close-to-call) even after a sensitivity check. Compare the [22 tables and numerical audit](../docs/shuttle/README.md#reproduce-the-archive).

## Construction 24 · Which port is the sum?

[Selvage](../docs/notes/ETHER_SELVAGE.md) releases Whorl’s last balanced divider. Two incoming guides change length. The divider turns and one field twists against the other. The returning light can alter the next flight. Change the initial angle between the outputs, then replace both with resistances on the joint motion.

```sh
cargo build --release --locked --offline -j 1 -p aether-ebb --bin ebb
cargo build --release --locked --offline -j 1 -p aether-selvage --bin selvage --example selvage_measure
bin=target/release/selvage
"$bin" ports divider plus level
"$bin" ports aligned plus level
"$bin" curve moving 0.25 motion 1024 16 1 1 | "$bin" recoil
"$bin" curve replay 0.25 motion 1024 16 1 1 | "$bin" recoil
"$bin" wire free plus reversed 0.03125 | target/release/ebb standby 1
```

Releasing the second bearing loses A. The undated motion can distinguish a moving apparatus from a stationary apparatus that [imitates the first six coordinates](../docs/selvage/READER.md). Only one job finishes in the last run. Ebb calls it a duplicate. See the [local equations](aether-selvage/src/law.rs), [optical reports](../docs/selvage/WORK.md), [two-ruler control](../docs/selvage/OVERLAP.md) and [20 tables and independent solver](../docs/selvage/README.md#verify-the-archive).

## Construction 23 · Which one turned?

[Whorl](../docs/notes/ETHER_WHORL.md) gives the last contact of Crease angular inertia. Close two slide excursions with the same heading, the same prior radial work and opposite spins. Now compare the signed readings of a fixed and a rotating field. A second pair even agrees on all separate powers from birth.

```sh
cargo build --release --offline --locked -j 1 -p aether-ebb --bin ebb
cargo build --release --offline --locked -j 1 -p aether-whorl --bin whorl --example whorl_measure
bin=target/release/whorl
"$bin" prove
"$bin" race plus short
"$bin" race minus long
"$bin" listen plus reversed 0.125
"$bin" deliver plus reversed 0.125 60 | target/release/ebb standby 1
```

The exits combine the departing waves. The sum turns in the dark. On the anonymous wire the tick comes first and the sole turn is called a duplicate. The same [receipt at the same age](../docs/whorl/RECEIPT.md) can also follow the old stroke alone. See the [contact law](aether-whorl/src/contact.rs), [source construction](aether-whorl/src/light.rs), [weak limit](../docs/whorl/DARK.md), [enclosures](aether-whorl/src/enclose.rs) and [replay](../docs/whorl/README.md#verify-the-archive).

## Construction 22 · What the road remembers

[Let the light change its own path](../docs/notes/ETHER_CREASE.md). At the entrance to a moving guide a complete signed record can agree for [one crest and two](../docs/crease/READER.md). Make a second measurement with a share of the drag. Try a second trip with half the returning power. Then reverse the order of the two pasts.

```sh
cargo build --release --offline --locked -j 1 -p aether-crease --bin crease --example crease_measure
bin=target/release/crease
"$bin" arms 2 2
"$bin" echo one 0.5
"$bin" echo two 0.5
"$bin" prove shared box
"$bin" constant
"$bin" race moving
"$bin" race fixed
```

Three shafts start in the same preparation. Release the end and the reaction from A [costs B a turn and spares C](../docs/crease/WORK.md#the-first-installation). In a second installation change [only the mounting](../docs/crease/index.html#choice) to change the sole downstream recipient. Try a [stationary copy](../docs/crease/index.html#race) at equal total loss. [Reproduce the 24 tables and process readings](../docs/crease/README.md#replay-the-evidence).

## Construction 21 · The second shaft is already turning

[Remove the end of an encounter](../docs/notes/ETHER_SWELL.md). In a bright ring the contact exchanges power but cannot distinguish a one-crest world from a two-crest world. Give a second port access to the relative motion. Its two leaking stores can drive a [physical comparison](../docs/swell/index.html#steer).

```sh
cargo build --release --offline --locked -j 1 -p aether-swell --bin swell --example swell_measure
bin=target/release/swell
"$bin" steer one 0.75 1.0471975511965976 empty 4 | "$bin" read order
"$bin" steer two 0.75 1.0471975511965976 empty 4 | "$bin" read order
"$bin" lobes 31
"$bin" shaft coupled 1 4 0.9 0.45 4
"$bin" prove box
```

The first reading favours the right, the second the left. At the resonator two incident crests produce three forward ones for zero extra net forward work. At the [shaft](../docs/swell/index.html#handoff) the reaction can stop an unfinished job. Try a locked first shaft and a diverted return, then give the same reports to Ebb. [Replay all 27 tables and the processes](../docs/swell/README.md#replay-the-evidence).

## Construction 20 · Who chose the next light?

[Remove the fresh decision](../docs/notes/ETHER_WEFT.md) at every collision. Count transverse velocities with no direction of arrival. An equal division sends one packet each way and leaves the indivisible motion where it was. [Inspect the dark](../docs/weft/index.html#clasp) after a lap. The entire signed light agrees with the start. The third moment does not.

```sh
cargo build --release --offline --locked -j 1 -p aether-weft --bin weft --example weft_measure
bin=target/release/weft
"$bin" flight free abab 4
"$bin" contact clasp ahqqqqq 14
"$bin" contact compare ahqqqqq 14
printf '2\n0\n2\n' | "$bin" rises | "$bin" gaps levels
printf '2\n0\n2\n' | "$bin" rises | "$bin" gaps rises
"$bin" take aaabbab 1111101 24
```

The two [monitors](aether-weft/src/gaps.rs) get identical values. One has been promised a dark interval between them. [Replay a notice](../docs/weft/index.html#gaps), then [spend a crest](../docs/weft/index.html#pool). Check [the old lamps](../docs/weft/MOTION.md), [the reader that changes the circuit](../docs/weft/CONTACT.md) and [the two elastic solutions](../docs/weft/ELASTIC.md). [Reproduce all 31 tables and four process comparisons](../docs/weft/README.md#reproduce-all-31-tables).

## Construction 19 · Has this light been here before?

[Remove the memory of direction](../docs/notes/ETHER_RIFFLE.md). In the main material four digits are a complete state. Send a selected pulse around the ring both ways, then let a single local encounter replace the flight. Only the six-site control has a stationary product.

```sh
cargo build --release --offline --locked -j 1 -p aether-ebb --bin ebb
cargo build --release --offline --locked -j 1 -p aether-riffle --bin riffle --example riffle_measure
bin=target/release/riffle
"$bin" collisions flight 4444 224 2702 6 72 1008
"$bin" collisions flight 4444 224 12 1 2016 168
"$bin" contact 4444
"$bin" bind either 400000040000 0 1297 11 | target/release/ebb standby never
```

Compare the signs and then the magnitudes. Inspect the two readings of a [lamp](../docs/riffle/index.html#lamps) and try the [walk](../docs/riffle/index.html#receipt). [Counting every flight](aether-riffle/src/shell.rs) · [Continuous controls](aether-riffle/src/continuous.rs) · [Reproduce 31 tables](../docs/riffle/README.md#reproduce-all-31-tables)

## Construction 18 · What did the dark keep?

[Remove the outside heat sink](../docs/notes/ETHER_UNDERTOW.md). Compare the old entropy solution with a reversible field of directions. Pass the dark present to another process, then let Ebb’s receiver hear a clock from the new medium.

```sh
cargo build --release --offline --locked -j 1 -p aether-ebb --bin ebb
cargo build --release --offline --locked -j 1 -p aether-undertow --bin undertow --example undertow_measure
bin=target/release/undertow
"$bin" capture A | "$bin" resume 7 0.5
"$bin" capture A | "$bin" resume 7 0.5 0
"$bin" send S 0 0.55 0.125 0.0625 | target/release/ebb standby 1
"$bin" send D 0 0.55 0.125 0.0625 | target/release/ebb standby 1
```

The same local distribution permits a recovery or permanent darkness. The same tick can lead to a unique copy or a duplicate. [Observatory](../docs/undertow/index.html) · [Free flight](aether-undertow/src/field.rs) · [Clock and load](aether-undertow/src/mouth.rs) · [Local return](aether-undertow/src/exchange.rs) · [Reproduce the archive](../docs/undertow/README.md)

## Construction 17 · The next meeting has no appointment

[Give the medium one velocity profile](../docs/notes/ETHER_EBB.md). Let the motion determine when a shock forms and whether two of them meet. A loss can drive a clock, deform a material or complete a stroke. The standby receives one paid letter at a time.

```sh
cargo build --release --offline --locked -j 1 -p aether-ebb --bin ebb --example ebb_measure
bin=target/release/ebb
"$bin" fork 0.25 | "$bin" standby 4
"$bin" fork 0.25 0.5 0.25 0.75 spill | "$bin" standby 4
"$bin" pair 0.5 1.5
"$bin" press 5.75 0.0625 10 0 1 3 2 1 0 -1 -2 -3 -1
target/release/examples/ebb_measure receipts
```

In the first run a duplicate follows the copy. In the second the same two shocks meet but lose their partial work as heat. The pair turns an analogue mill. The press emits a single paid stroke.

[Observatory](../docs/ebb/index.html) · [Equation and controls](../docs/ebb/FIELD.md) · [Solver](aether-ebb/src/field.rs) · [Clock](aether-ebb/src/meter.rs) · [Press](aether-ebb/src/press.rs) · [Receiver](aether-ebb/src/client.rs) · [Reproduce all 35 tables](../docs/ebb/README.md#reproduce-all-35-tables)

## Construction 16 · A place that can disappear

[Disperse the observer and its place](../docs/notes/ETHER_LANDFALL.md). Let four signed fronts meet without an address. Compare two histories under which the entire present agrees. The following two replays give a single positive receipt each. Only the first had an earlier observer. The selected seed is the first successful prefix in the [search record](../docs/landfall/selection.csv).

```sh
cargo build --release --offline --locked -j 1 -p aether-landfall --bin landfall --example landfall_measure
bin=target/release/landfall
for past in born apart
do
    ("$bin" spray "$past" && echo -1.5) | "$bin" drift 327661 4
done
target/release/examples/landfall_measure renewals
```

[Observatory](../docs/landfall/index.html) · [Design](../docs/landfall/PROTOCOL.md) · [Meeting](aether-landfall/src/encounter.rs) · [Active medium](aether-landfall/src/radiance.rs) · [A load without a seat](../docs/landfall/LOAD.md) · [Return the whole field](../docs/landfall/HOME.md) · [All tables](../docs/landfall/README.md)

## Construction 15 · A reply with no surviving witness

[Cross two optical paths](../docs/notes/ETHER_VESTIGE.md) and let 49 earlier senders disappear together. Give each new reader just the work released at a single crest. Remove the first departure at one place. Which of the 49 turns disappears? Connect a pair of passive loads to the field and trade just their rates before the shared light arrives.

```sh
cargo build --release --offline --locked -j 1 -p aether-vestige --bin vestige --example vestige_measure
target/release/vestige demo
target/release/vestige rebuild
target/release/examples/vestige_measure splice
```

[Observatory](../docs/vestige/index.html) · [Initial question](../docs/vestige/PROTOCOL.md) · [Motion and transport](aether-vestige/src/field.rs) · [One receipt](../docs/vestige/PROCESS.md) · [Two loads](aether-vestige/src/junction.rs) · [Evidence and replay](../docs/vestige/README.md)

## Construction 14 · A question makes its listener

[Knock](../docs/notes/ETHER_KNOCK.md) removes the other end of the measurement. In an open line try to distinguish reflection from radiation by an old motion. In a closed ring change only the motion across the ring after it completes a turn. The light already travelling home is left alone. The effect on the near end is delayed.

```sh
cargo build --release --offline --locked -j 1 -p aether-knock --bin knock --examples
target/release/knock demo
target/release/knock record 1 question 4 | target/release/knock watch listen
target/release/examples/trials silence
```

[Observatory](../docs/knock/index.html) · [Initial prediction](../docs/knock/PROTOCOL.md) · [Mechanics](../docs/knock/FIELD.md) · [Evidence](../docs/knock/READING.md) · [Processes](../docs/knock/PROCESS.md) · [Ring](../docs/knock/RING.md) · [Reproduce](../docs/knock/README.md)

## Construction 13 · A distance to no one

[Span](../docs/notes/ETHER_SPAN.md) gives up the externally calibrated taps. A compact disturbance forms a ruler and sites where it can be read. Energy in a pair of springs gives a reference length. The same six local records survive the disappearance of a partner. When both return, even a measurement of local strain can miss a change of the whole span.

```sh
cargo build --release --locked --offline -j 1 -p aether-span --bin span --example trials
target/release/span ends 71 | target/release/span diameter
target/release/span alone 1 | target/release/span diameter
target/release/examples/trials reciprocal
```

[Observatory](../docs/span/index.html) · [Initial prediction](../docs/span/PROTOCOL.md) · [Field](../docs/span/FIELD.md) · [Both endpoints](../docs/span/READING.md#two-emerging-points) · [Worker evidence](../docs/span/PROCESS.md) · [All 24 tables](../docs/span/README.md)

## Construction 12 · A ruler between appearances

[Fathom](../docs/notes/ETHER_FATHOM.md) gives up the continuing fragment. On a line of coupled rotors, a region in another well can vanish completely while energy crosses the empty interval. On five lines, two stations can return a distance interval after repeated losses of form. The first phase reading can succeed before a wall reaches the tap. Two worlds can still agree at every rotor when one has twice the pitch of the other.

```sh
cargo build --release --locked --offline -p aether-fathom -j 1 --bin fathom --example trials --example energy
target/release/fathom demo
target/release/fathom record 160 242 | target/release/fathom read
target/release/fathom record 160 184 1 | target/release/fathom read
```

The second distance is 2.4. After a full local draw the only surviving interval excludes it. On the service side a new worker can do a second job after only one preparation.

[Open the room](../docs/fathom/index.html) · [Initial protocol](../docs/fathom/PROTOCOL.md) · [Ruler prediction](../docs/fathom/RULER.md) · [All 29 tables](../docs/fathom/README.md) · [Read the marks](../docs/fathom/READING.md) · [Workers](../docs/fathom/PROCESS.md)

## Construction 11 · The product comes home

[Spindrift](../docs/notes/ETHER_SPINDRIFT.md) seals the exit for spent matter. Half of each of two jobs can meet at a site with no initial supply. It pays. At the original site a returning dose can also trigger the same work again. A history of 32 jobs and a history of zero can agree even in retained heat.

```sh
cargo build --release --locked --offline -p aether-spindrift -j 1 --bin spindrift --example soundings
target/release/spindrift demo
target/release/spindrift count 11011000 lean
target/release/spindrift record 0000010010100001011 | target/release/spindrift recover
```

[Enter the room](../docs/spindrift/index.html) · [First protocol](../docs/spindrift/PROTOCOL.md) · [Second prediction](../docs/spindrift/SEPARATION.md) · [Four paid layers](../docs/spindrift/CONE.md) · [All 16 tables](../docs/spindrift/README.md) · [Three processes](../docs/spindrift/PROCESS.md)

## Construction 10 · After the witness

[Foam](../docs/notes/ETHER_FOAM.md) leaves only two travelling motions between arrivals. Seven contacts have no receiver anywhere. The next receiver can act on those motions. Determine whether its light is second or third, then see what happens if a completed job returns some energy to the sheet.

```sh
cargo build --release --locked --offline -p aether-foam -j 1 --bin foam --example breakers
target/release/foam demo
target/release/examples/breakers histories
target/release/foam processes
```

[Enter the room](../docs/foam/index.html) · [Before the first trial](../docs/foam/PROTOCOL.md) · [Local law](../docs/foam/FIELD.md) · [Two actions](../docs/foam/OPERATION.md) · [Late workers](../docs/foam/PROCESS.md) · [Reproduce all 15 tables](../docs/foam/README.md#reproduce-all-15-tables)

## Construction 09 · After the aperture

[Shoal](../docs/notes/ETHER_SHOAL.md) keeps only motion between contacts. Close a whole sheet for 17 contacts, then measure a passage on the other side of the ring. On a line, two orders make two pulses or one. A blank strip can receive the comparison even when it first enters the experiment after the light has gone.

```sh
cargo build --release --locked --offline -p aether-shoal -j 1 --bin shoal --example shallows
target/release/shoal demo
target/release/examples/shallows cuts
target/release/shoal processes
```

[Enter the room](../docs/shoal/index.html) · [Before the first trial](../docs/shoal/PROTOCOL.md) · [Field law](../docs/shoal/FIELD.md) · [Receiver](../docs/shoal/OPERATION.md) · [Late worker](../docs/shoal/PROCESS.md) · [23 tables and independent checks](../docs/shoal/README.md)

## Construction 08 · Which side remembers?

[Vane](../docs/notes/ETHER_VANE.md) lets each exit change the next scattering of light. A junction can compare the order of two pairs of flashes. It cannot label a simultaneous mirror of itself and its past. [An equal first return](../docs/vane/index.html#read) can conceal two different futures. [An unsuccessful retry](../docs/vane/PROCESS.md) can remove the next opportunity for work.

```sh
cargo build --release --locked --offline -p aether-vane -j 1 --bin vane --example testbed
target/release/vane demo
target/release/examples/testbed orbit
target/release/vane processes
```

[Enter the room](../docs/vane/index.html) · [Initial protocol](../docs/vane/PROTOCOL.md) · [Test the operation](../docs/vane/OPERATION.md) · [17 tables and independent checks](../docs/vane/README.md) · [Repeated reading](../docs/vane/RETURN.md)

## Construction 07 · Both paths move

[Accord](../docs/notes/ETHER_ACCORD.md) gives the returning beam and the sample the same material law. Prepare different histories. Let the two arms exchange light. In a finite pair of springs, the test response can agree after the means of maintaining a bright comparison are gone. With unequal lengths, a steady match can lose half the next pulse to the difference port.

```sh
cargo build --release --locked --offline -p aether-accord -j 1 --bin accord --example sound
target/release/examples/sound transit
target/release/examples/sound orientation
target/release/accord processes
```

[Give the body the same signed record twice](../docs/accord/index.html#eye). Switch to the other exit and the two histories separate. [Put the surplus into a third path](../docs/accord/index.html#write). Exactly reversed inputs can keep the writer active. A tiny turn can let it go quiet. [Stop the other process](../docs/accord/index.html#failure). Moving a splitter can eliminate a whole series of self-induced actions.

[All 25 tables](../docs/accord/README.md) · [Original protocol](../docs/accord/PROTOCOL.md) · [Check the fields without linking the solver](../tools/check_accord.rs)

## Construction 06 · Whose light was it?

[Vigil](../docs/notes/ETHER_VIGIL.md) keeps the aperture open. Two local motions can pay for a reply before anyone can certify the end of a history. Give the same body its own returning light and an independent beam. A sample of its own outgoing light can cancel the return when the paths match. [Change the path](../docs/vigil/index.html#aperture) and the disappearance of a beam can operate the load.

```sh
cargo build --release --locked --offline -p aether-vigil -j 1
s=target/release/vigil
"$s" listen 16
"$s" flow pause
"$s" return replacement 4
"$s" return eclipse 25
```

[Compare real processes](../docs/vigil/README.md#compare-two-processes) or [move either body yourself](../docs/vigil/README.md#make-the-next-encounter). The [enclosure](../tools/vigil_bounds.rs) tests one restricted operation on a stream without input brackets. The [two-body runs](../docs/vigil/duet.csv) compare a live path with the removal of the earlier motion, the incoming light and the return. There is no failure deadline.

## Construction 05 · How much future does a past consume?

[Wake](../docs/notes/ETHER_WAKE.md) has no work variable. Two signed components at each site can reorganize and radiate. Local differences pay the bond ports. In [an open line](../docs/wake/residue.csv), every site loses 1/128 of its remaining energy in each contact. In 160 of 2,520 preparations the bonds still give up more light than all the difference energy at a fixed fork could supply.

```sh
cargo build --release --locked --offline -p aether-wake -j 1
s=target/release/wake
"$s" motion
"$s" opposite 000001011111 000001101111
"$s" inherit 0
"$s" order 16
```

Use [one paid optical sum](aether-wake/src/opposite.rs) to detect a missing sign symmetry. [Disturb a receiver](../docs/wake/index.html#port) and the same light can appear in darkness. Pay for a predecessor’s results in 32 fronts. Compare [two plates with matching correlations](../docs/wake/index.html#past), then [remove the application book](../docs/wake/index.html#order). A trial with actual [process interruptions](aether-wake/src/process/mod.rs) compares two histories whose last effects leave identical inputs. [Reproduce 28 tables](../docs/wake/README.md#reproduce-the-evidence).

## Construction 04 · A worker outlived its last job

[Kindling](../docs/notes/ETHER_KINDLING.md) starts at rest with no work balance. The temperature differences left after absorption can charge ordinary bonds. Follow [one light into darkness](../docs/kindling/index.html#fork), [count warm regions from a single optical sum](../docs/kindling/index.html#seams) and compare [sixteen handoffs](../docs/kindling/index.html#crossing) with the light still reaching each worker's collector.

```sh
cargo build --offline --release --locked -j 1 -p aether-kindling
s=target/release/kindling
"$s" first
"$s" relay
"$s" fork 416
"$s" balanced
"$s" loss 256
"$s" both 256
"$s" seams 000000111111 001001110110 101010101010
```

The second line radiates 0.09055 units after isolation at contact 416. Return its stored work to heat before isolation and the result falls to 0.00109. In a different geometry, taking away one of two balanced contributions can light the receiver. [Trace all 25 tables](../docs/kindling/README.md#reproduce-the-archive) from the [material law](aether-kindling/src/lib.rs) to [live processes](aether-kindling/src/service/crossings.rs). Each transition can give the next answer in time and still leave a contradictory history.

## Construction 03 · After the lamps

[Ember](../docs/notes/ETHER_EMBER.md) starts with one site in motion. Every source starts still and has to use its own work. Follow the [difference beam](aether-ember/src/circuit.rs) into a three-line ring that feeds the first source. The sum reaches a dormant receiver. It can record the end of the pair. An earlier observation may consume that opportunity.

```sh
cargo build --offline --release --locked -j 1 -p aether-ember
s=target/release/ember
"$s" circuit
"$s" circuit cut
"$s" closed
"$s" late
```

Compare the last two commands with `services` and `second` to disconnect the optical return. [Two processes](../docs/ember/SERVICES.md) decide who will accept the same ticket. Follow [all 33 tables](../docs/ember/README.md) or change the sensitivity of the [first-light experiment](../docs/ember/index.html#start).

## Construction 02 · A pause, a reflection and a slow turn

[Undertone](../docs/notes/ETHER_UNDERTONE.md) replaces the supplied spectrum with local motion in a thermal line. The delay vanishes. Transfer the distinction between a bright and a dim reflection to a fresh line, or connect three illuminated lines and read the unused light at each junction.

```sh
cargo build --offline --release --locked -j 1 -p aether-undertone
s=target/release/undertone
"$s" flash 1 | "$s" send | "$s" via 1 | "$s" receive 2
"$s" flash 2 | "$s" series 32 | tail -1
```

The measured fractions are about 0.0431 and 0.7807. Compare the 24 original gaps and all 256 challenges in the [reproduction guide](../docs/undertone/README.md). [Change the guide](../docs/undertone/index.html#guide) or [try an equal past with a stray pulse](../docs/undertone/index.html#trigger).

## Construction 01 · Can a pause travel in two pieces?

[Refrain](../docs/notes/ETHER_REFRAIN.md) starts an independent line of experiments. Build an apparatus that works by exploiting the properties that disrupted earlier instruments. The first one writes a response into the heat of two populations of modes. A cold medium receives that response through light alone. In the [offline room](../docs/refrain/index.html), change the signs during transfer, compare all eight-bit beams and watch the answers change over 32 generations.

```sh
cargo build --release --locked --offline -p aether-refrain -j 1
s=target/release/refrain
room=$(mktemp -d)
"$s" expose opposed | "$s" relay 1 | "$s" pass --save "$room/child" >/dev/null
"$s" beam 00111010 | "$s" pass --from "$room/child" --power | "$s" eye student
```

The child lights on contacts 8, 11, 12 and 13. [Try the two ways of carrying thirteen contacts](../docs/refrain/README.md#play-it-in-a-shell) · [Reproduce the measurements](../docs/refrain/README.md#reproduce-the-evidence) · [Read the law](aether-refrain/src/lib.rs)

## What starts a clock that has never turned?

[Recall](../docs/notes/ETHER_RECALL.md) removes the command to emit and the command to begin a record. Put two old flashes into different modes. A beat can release light into darkness. A weak train can also draw out more energy than it supplied. Let a third body supply the train itself and vary the flight time. Then test whether a slight leak can start the receiving clock before the large return.

[Try all 104 paths and frequencies](../docs/recall/index.html#chain) · [Check 225 leakage tests](../docs/recall/index.html#leak) · [Reproduce 11 tables](../docs/recall/README.md) · [Material step](aether-sea/src/continuity/local/afterlight/recall.rs) · [Clock](aether-sea/src/continuity/local/afterlight/recall/eye.rs)

```sh
cargo build --release --offline --locked -p aether-sea -j 1
s=target/release/sea
"$s" recall measure dark
"$s" recall past +- -+ | "$s" recall read 8
"$s" recall past +- -+ shift | "$s" recall read 8
"$s" recall past +- -+ clock | "$s" recall read 8
"$s" recall past +- -+ clock | "$s" recall read 8 near
```

The first two pipes agree across 180 extra dark steps. The last two receive an identical record from the faster clock. Exact matching abstains. The nearest record gives a different pair of pasts. The [matched-motion control](../docs/recall/twins.csv) shows how opposite first inputs can lead to identical motion even before light leaves the source.

## Can an eye pass on a past it absorbed?

**Give the second eye nothing but light paid for by the first.** Equalize the stored energy site by site. At eight decimal places each of nine histories and its incident reversal produces a different optical record on each of four meshes. Set the internal phases alike as well. Every record in each group is now the same.

[Research note](../docs/notes/ETHER_AFTERLIGHT.md) · [Try both worlds](../docs/afterlight/index.html) · [Reproduce 13 tables](../docs/afterlight/README.md) · [Internal motion](aether-sea/src/continuity/local/afterlight.rs) · [Passive audit](aether-sea/src/continuity/local/afterlight/trace.rs)

```sh
cargo build --release --offline --locked -p aether-sea -j 1
s=target/release/sea
"$s" afterlight measure +- direct phase | "$s" afterlight read phase 8
"$s" afterlight measure +- direct level | "$s" afterlight read level 8
"$s" afterlight measure 0+ direct alias | "$s" afterlight read free 5
"$s" afterlight measure 0+ direct alias | "$s" afterlight read hold 7
"$s" afterlight late +- lit on
"$s" afterlight late +- lit off
```

The delayed record gives a false `++` at five places and the correct `0+` under the wider hold library at seven. The last two commands keep uncollected light moving. At the new counter the charge changes by much more than the directly returned energy. [Exchange the entire aperture schedule](../docs/afterlight/index.html#shared) to see the competing contributions.

## Can an observer afford another look?

**Ten readings take two thirds of the light. How many observers can return?** In a fast medium the same initial motion reunites under two schedules. When each side takes five readings, two structural peaks return. With eight on A and two on B, no second maximum appears again through time 64. Both worlds look dark to the original aperture. At a slower speed a single reading even permits a reunion missing from the untouched copy.

[Research note](../docs/notes/ETHER_BACKACTION.md) · [Inspect the equal-cost pair](../docs/backaction/index.html#equal) · [Reproduce 18 tables](../docs/backaction/README.md) · [Local constitutive law](aether-sea/src/continuity/local.rs)

```sh
cargo build --release --offline --locked -p aether-sea -j 1
s=target/release/sea
"$s" backaction measure +- a 0.25 | "$s" backaction read 5
"$s" backaction measure +- b 0.25 | "$s" backaction read 5
```

These separate processes receive only a three-band deposit. In the [feedback experiment](../docs/backaction/index.html#asking) each receiver keeps asking until its counter resolves the opposite history or runs out of attempts. In the [blackout](../docs/backaction/index.html#dark) a fresh beam tests what a dark, still moving medium remembers. A flat beam and a patterned beam at the same energy give different answers.

## What remains when two different pasts meet?

**One crest carries a record of both preparations.** In the opposite-history trial the two bright regions touch at 9.80. Their peaks stay distinct until the first single maximum at 10.40. At 11.35 the light again resolves into two apertures. Each responds to both histories.

[Read the research note](../docs/notes/ETHER_FUSION.md) · [Reverse the histories](../docs/fusion/index.html) · [Reproduce 16 tables](../docs/fusion/README.md) · [Constitutive law](aether-sea/src/continuity/inertia.rs)

```sh
cargo build --offline --locked --release -p aether-sea -j 1
s=target/release/sea
"$s" fusion measure +- fused | "$s" fusion read 5
"$s" fusion measure +- fused | "$s" fusion read 5 fold
```

Without the orientation of the two shoulders the reader can name the two preparations but cannot assign them. The same present light has three possible [continuations](../docs/fusion/futures.csv) if the laboratory changes the hidden rate of strain. Even the unforced division provides no unique particle ancestry.

**Is reunion necessary for both histories to matter?** [Stop the rate once before contact](../docs/notes/ETHER_FUSION.md#control). The two regions then remain separate at all 66 sample times through 12. Each crest still responds to both stimuli. The [replay](../docs/fusion/index.html#control) also lets you change numerical resolution while holding the reader fixed.

## Could an observer tell whether it was once a pair?

Drop the list of grains. The state now consists of harmonics on a phase circle and, in one variant, a single material response. A weak ripple becomes one peak, then two. A different preparation starts with two peaks already visible. At time 16 the A aperture has the same three readings in both worlds at five decimal places. At time 8 the records still differ.

[Read the research note](../docs/notes/ETHER_CONTINUITY.md) · [Compare the peaks](../docs/continuity/index.html#birth) · [Reproduce 20 tables](../docs/continuity/README.md) · [Field equation](aether-sea/src/continuity.rs)

```sh
s=target/release/sea
"$s" continuity record fork a 16
"$s" continuity record pair a 16
```

## Can a grain remember a meeting without knowing whom it met?

**Two observers received the same light. Only one sent a second probe.** In trial 113 both crossed the emission threshold. One had fallen back below it when the next crest arrived. Holding the first crossing until that crest made both emit. Exact symmetry of the whole medium was preserved throughout the symmetric controls.

[Research note](../docs/notes/ETHER_RESONANCE.md) · [Replay the two observers](../docs/resonance/index.html#light) · [Reproduce 13 tables](../docs/resonance/README.md) · [Two-grain law](aether-sea/src/origin/resonance.rs)

```sh
cargo build --offline --locked --release -p aether-sea -j 1
s=target/release/sea
{
  "$s" resonance trace a remnant
  "$s" resonance trace b remnant
} | "$s" resonance compare
```

The first difference in emission occurs at interval 2. The first difference in absorbed light follows at interval 3. This is a selected example. Only one of 64 trials at this setting kept identical optical inputs up to the first extra probe and a single emitter through interval 64. [Unpaired encounters from birth](../docs/notes/ETHER_RESONANCE.md#free) produced no such matching input histories through the next crest.

Each grain holds six damped modes shared across all its contacts. A previous partner ranked above an equally experienced stranger in 189 of 256 immediate comparisons. The overlap predicted where light would travel for a while. A stranger with the same physical state still produced an exact false reunion.

## Can an observer tell how large the world is?

**An observer heard exactly the same light in two connected worlds of 24 and 48 grains.** Both started without positions, distances or neighbours. In a controlled experiment we paired the opportunities for contact in the two worlds. All 17,562 corresponding optical records in eight trials matched. One additional probe from just one observer broke the equivalence. It returned when the observer's counterpart made the same choice.

[Distance, time and the limits of an optical witness](../docs/notes/ETHER_ORIGIN.md) · [Open the offline observatory](../docs/origin/index.html#cover) · [Reproduce all 15 tables](../docs/origin/README.md) · [Rust contact law](aether-sea/src/origin.rs)

```sh
cargo build --offline --locked --release -p aether-sea -j 1
s=target/release/sea
"$s" origin trace dawn | "$s" origin hear
"$s" origin trace double | "$s" origin hear
"$s" origin beacon pause 2 | "$s" origin watch
```

The same problem appears when a service goes silent. In one trial a paused primary resumed and both sides wrote during the standby's 50th flash interval. The light reaching the standby remained identical to the permanent crash through interval 51.

[![The standby and primary both write in interval 50. Their pause and crash traces first differ in interval 52.](../docs/origin/silence.svg)](../docs/origin/index.html#silence)

The reduced model still assumes opportunities for contact, memory of a partner and an order of events at each grain. [Removing the lottery](../docs/notes/ETHER_ORIGIN.md#time) left every grown world stalled under mutual choice. Passing the next choice to the receiver kept all eight moving for the full 512 contacts.

## Which was at rest, the aether or the machine?

**An observer measured the wind. Then every particle waited for its neighbour.** In a ring of 32 moving particles, the two light traces gave an asymmetry of +0.19022. After 25,366 encounters each particle was waiting for the one to its right. No pair could meet again. The clocks that would have measured the interruption had stopped too.

[![The 32 particles have 10 mutually ready pairs at launch, 4 after 25,088 encounters and none after 25,366.](../docs/frames/waiting.svg)](../docs/frames/index.html#clocks)

[Open the offline observatory](../docs/frames/index.html) from a local checkout. Under **Grain clocks**, press **Play** to see the choices that led to the stop. In **Grid and wind**, move the grid while keeping observer and medium at rest. Even in still aether, the coarsest grid reported a directional difference of +0.13979.

```sh
cargo build --offline --release -p aether-sea -j 1
s=target/release/sea
"$s" frames trace 0.4 | "$s" paradox periods
"$s" frames clocks
```

The [moving ring](aether-sea/src/strand.rs) uses local encounters. An ordinary run still admits a shared measure of time. The stall occurs under an additional hypothesis that gives the two ends of each bond incompatible clock rates around the loop. The [derivation](../docs/notes/ETHER_FRAMES.md#clocks) bounds the age of every particle in that case.

[Two rest frames and the measurements](../docs/notes/ETHER_FRAMES.md) · [Replay guide and 18 tables](../docs/frames/README.md) · [Linear continuum comparison](../docs/notes/ETHER_FRAMES.md#continuum) · [Two material clocks](../docs/notes/ETHER_FRAMES.md#body)

## Four dilemmas · Can the sea hide from its own clocks?

**A clock can be synchronized with its neighbour. Can it be synchronized with itself after one trip around the world?** In a uniform optical model, fitting rulers, clock rates and remote offsets gave 17 candidate winds the same local readings. A winding path on the periodic sea separated them again. In the [evolving lattice](aether-sea/src/continuum.rs), stress relaxation can even make two successive optical cycles give different answers.

```sh
cargo build --offline --release -p aether-sea -j 1
s=target/release/sea
"$s" paradox
"$s" paradox ring 0.4 elastic | "$s" paradox periods
"$s" paradox compare docs/paradox/dials.csv docs/paradox/fixed.csv 1e-9
```

The first experiment puts moving matter, pressure, gravity, a pulse from two opposite spins, friction and heat exchange in the same sea. Changing the mass scale fourfold while compensating the other coefficients left both raw clock records unchanged. Holding the flash energy fixed externally changed 44 of 88 marks. The [reader](aether-sea/src/instruments.rs) sees only two rotating hands, tilt and light.

[Four dilemmas and derivations](../docs/notes/ETHER_PARADOX.md) · [Limits of an observer](../docs/notes/ETHER_PARADOX.md#observer) · [29 tables and replay commands](../docs/paradox/README.md) · [Local processes and global constraints](../docs/notes/ETHER_PARADOX.md#process)

## Can the same aether carry light and let matter pass?

**A clock that can move can also weaken its own optical connection.** The [relaxing medium](aether-sea/src/shear.rs) lets light, material deformation and internal rotation load the same bonds. The weak-wave speed follows from rigidity and density. An additional hypothesis lets larger strains relax faster.

```sh
cargo build --offline --release -p aether-sea -j 1
s=target/release/sea
"$s" dilemma
"$s" dilemma limit 0.25 4 8 10 0.5 0.69
"$s" dilemma trial 0.25 4 2 0.000002
```

The [range calculation](../docs/notes/ETHER_DILEMMA.md#limit) gives the minimum stress relaxation time for a specified amplitude at a distance. The [moving specimens](../docs/notes/ETHER_DILEMMA.md#bodies) test whether a clock survives. In the [two-process experiment](../docs/notes/ETHER_DILEMMA.md#system), the source showed a second deflection at a dial reading of 2.396 turns. [Removing the other clock](../docs/dilemma/echo.csv) left that deflection almost unchanged. The source could not establish that anyone had answered.

[Research note and derivation](../docs/notes/ETHER_DILEMMA.md) · [Measurements and reproduction](../docs/notes/ETHER_DILEMMA.md#run) · [Shared relaxation](../docs/dilemma/joint.csv) · [Separate rates](../docs/dilemma/split.csv)

## Phase III · Clocks that cross a resting sea

**Two clocks form while light is travelling through the medium.** In the original [`aether-sea`](aether-sea/src/lib.rs) experiments a site holds one orientation and its tangent velocity. Regions of concentrated rotation can move, scatter light, radiate and recoil. Two independent processes advance neighbouring regions on unequal schedules. The instruments supply no instructions during evolution.

```sh
cargo build --offline --release -p aether-sea -j 1
s=target/release/sea
"$s" align < docs/phase3/hands.csv
"$s" hands | "$s" align
```

The first reading replays the [archived dials](../docs/phase3/hands.csv). The second grows two clocks from smooth clouds and measures their deflection on macOS or Linux. There are 267 samples on one dial and 466 on the other. Both runs give a half round trip of 1.690380 turns. The midpoint convention shifts the second dial by −0.130766 turns.

The [research note](../docs/notes/ETHER_PHASE3.md) records what can go wrong. A source can mistake its own vibration for an echo. An uneven integration schedule can seed bands in a perfectly uniform sea. A disappearing signal can return on the next turn. The [experiments and controls](../docs/phase3/README.md) include the original readouts, a bare-state restart and a build using `rustc` alone.

## Phase II · A world that remembers a dark crossing

**Two opposing flashes left a mark where the optical displacement cancelled.** At the crossing, the links on either side still stretched. Later, four identical relays were placed around it. After one central flash, only the pair on the earlier writing axis turned their own rotation into light. Halving the grid spacing preserved the mark and silenced all four relays.

[`ether::World`](aether-optics/src/ether.rs) evolves internal rotation, light, moving material, heat, permanent strain and structural change together. Its saved state contains the material and its law. There is no message log, station list or elapsed time in the file.

```sh
cargo run --offline --release -p aether-optics --bin ether -- demo
```

The demo writes `101.0` in a continuous ring, hands the medium to a late reader, probes it from both sides and cools it until the references are lost. To run the sheet as separate processes, use a fresh file for each experiment.

```sh
lab=$(mktemp -d)
target/release/ether cross "$lab/sheet" x
target/release/ether wait "$lab/sheet" 180 2
cp "$lab/sheet" "$lab/other"
target/release/ether echo "$lab/sheet"
target/release/ether amplify "$lab/other" 72
```

The second copy receives no new flash. Each point can steer its own rotation towards a faint axial motion. This [amplifier](aether-optics/src/ether/amplifier.rs) relights the sheet even after we remove the structural pattern. A copy carrying only the pattern stays dark. The four relays in the first experiment respond to that same pattern when probed.

[Phase II and its limits](../docs/notes/ETHER.md) · [Run with rustc only](../docs/ether/README.md#build) · [All 16 datasets](../docs/ether/README.md) · [Local relays](aether-optics/src/ether/relay.rs) · [Interference recorder](aether-optics/src/ether/recorder.rs)

## Can two observers agree on a past neither saw?

**Both observers correctly heard each other's answer in 32 trials. In ten of them, both reported an earlier flash that had never occurred.** Each observer used its own internal rotation as a clock, tipped that motion to emit light, then sent its judgement by the sign of a second emission. The two emitters differed in strength, size, timing and position.

[Light appeared without a trigger](../docs/notes/EXCHANGE.md#birth) when a small variation in rotation grew in a medium with uniform axial motion. A second concentration [sent a wave back](../docs/notes/EXCHANGE.md#mirror) without an instruction to reply. In the exchange experiment we supplied the timing rule and the mechanical action that turns internal velocity. No waveform or reflection coefficient is prescribed.

Reading the second waveform corrected all ten shared errors in the reference trial. [A control with the light coupling switched off](../docs/notes/EXCHANGE.md#late) also found a delayed disturbance from the old emitters. When we kept only the change to the surrounding medium, both observers correctly reclassified 16 of 16 cases with fluctuating strength and 3 of 16 when all four settings fluctuated on a smaller grid.

In a [separate test](../docs/notes/EXCHANGE.md#estimate) only one emitter changed its drive by 2% of the nominal angle. Both observers identified which one changed and in which direction in all 32 cases. With only the surrounding trace left, they both inferred the earlier illumination correctly in 18 of 32 cases when fitting the change and the history together.

[Research note and sources](../docs/notes/EXCHANGE.md) · [Rust experiment](aether-optics/examples/ether_exchange.rs) · [Local reader](aether-optics/examples/exchange_read.rs) · [Records](../docs/exchange/README.md) · [Replay without a simulation](../docs/notes/EXCHANGE.md#replay)

## Can a clock remember light it never saw?

A 1% variation in the initial rotation grew into a region of concentrated spin. We followed its centre and two material marks. The first two flashes cancelled at every reading point. Each mark used the rotation under its feet as a clock and the tilt of that same oscillation as a receiver. It recorded only 25 samples of the later light.

[Two mirror histories](../docs/notes/EYE.md#twins) gave the same clock counts and ruler lengths before the second illumination. One choice of later light produced matching records. Another reversed the sign of every trace. A detector that kept only the magnitude lost this distinction. [Four later flashes](../docs/notes/EYE.md#axes) test which axis the earlier light crossed. A small imbalance in the later sources can also light up the centre.

[Research note](../docs/notes/EYE.md) · [Rust experiment](aether-optics/examples/ether_eye.rs) · [Observer's records](../docs/records/eye_light.csv) · [Standalone reader](aether-optics/examples/eye_read.rs) · [Reproduce without a simulation](../docs/notes/EYE.md#replay)

## What remains when the rings disappear?

**Two linked rings became one visible loop and then none. The medium still carried a measurable history.** We extended [the same local springs](aether-optics/src/matter/volume.rs) to three spatial dimensions. Each snapshot is read afresh from the two internal displacements. At time 10 every cell passed [a test excluding zeros under convex interpolation](../docs/notes/THREADS.md#absence). Reversing the velocities brought the linked pair back. A [light pulse launched at time 10](../docs/notes/THREADS.md#light) still distinguished two mirror histories at an off-axis receiver. A receiver on the symmetry plane could not tell them apart.

Where did the first loop come from? Two [linked examples](../docs/notes/THREADS.md#birth) survived refinement to 192³. We could already see linking in combinations of the **initial** displacement and velocity. In a [stricter experiment](../docs/notes/THREADS.md#radial) every such real combination started free of zeros. Neighbours exchanged internal angular momentum, then phase defects appeared. We found no nonzero linking number in those trials. A separate [ideal-fluid control](../docs/notes/THREADS.md#fluid) tests Thomson’s vortex hypothesis.

[Two flashes](../docs/notes/THREADS.md#flash) in a uniformly rotating medium cancelled at the central site. Its optical displacement and velocity stayed zero. Its internal angular momentum still changed by the amount transferred across the six faces. A later light pulse showed a [0.00279% relative waveform difference](../docs/notes/THREADS.md#readback) at that site on a 145³ grid. With every internal coordinate and velocity initially zero, the same flashes excited no internal motion.

[Research note and replication](../docs/notes/THREADS.md) · [Changes of topology](../docs/notes/THREADS.md#event) · [Time reversal](../docs/notes/THREADS.md#echo) · [A later light pulse](../docs/notes/THREADS.md#readback) · [Read the measurements offline](aether-optics/examples/ether3_read.rs)

## Can the aether choose a length?

**Turning one excitation through half a cycle changed approach into separation.** With the same direction of internal rotation, the measured separation of two peaks initially 12 units apart reached [10.936 or 12.743](../docs/records/pair_contact.csv) by time 24. The [local equation](aether-optics/src/matter.rs) has no pair forces. The [stress across the middle](../docs/notes/PAIRS.md#cut) predicts the two signs independently.

With opposite rotations, one pair [repeatedly exchanged spin](../docs/records/pair_control.csv). The exchange frequency tracked the [difference between two internal frequencies](../docs/notes/PAIRS.md#beats). Its spacing briefly recovered after a push, then drifted over [thousands of time units](../docs/notes/PAIRS.md#life). Could it serve as a ruler? With the two spin maxima as marks, [three of thirteen transverse pulses](../docs/notes/PAIRS.md#ruler) made a round trip at the reference sensitivity. The easiest pair to read kept the spacing we gave it and had little tendency to restore it after a push.

[Research note and replication](../docs/notes/PAIRS.md#replay) · [Two classical vortices](../docs/notes/PAIRS.md#vortex) · [Independent superposition](../docs/records/pair_prepared.csv) · [Perturbations](../docs/records/pair_press.csv) · [Optical readings](../docs/records/pair_wave.csv)

## Can motion become matter?

**We placed no bodies on the lattice. We excited it almost uniformly, with at most a 1% ripple.** At time 40, [twelve regions](../docs/records/matter_pattern.csv) exceeded three times the mean internal spin density. We tried to carry a clock and four marks on every one. On the finer grid, eight clocks completed six turns. Six retained all four marks and completed an optical round trip on every arm. [All outcomes](../docs/records/matter_cohort.csv) include the clocks that stopped giving usable readings.

A separate pair of experiments gave a moving observer and a stationary one [identical return counts](../docs/records/matter_waves.csv). Fractions of a turn told them apart. The stationary instrument still bore the imprint of the direction from which it had formed.

[Matter and reproduction](../docs/notes/MATTER.md) separates [Thomson’s vortex prediction](aether-optics/examples/kelvin_patch.rs) from [our mechanical hypothesis](aether-optics/src/matter.rs). The new lattice has no prescribed particle masses, moving supports or clock rates. We supply the springs, initial impulses and readout rules. The experiments measure [localisation](../docs/records/matter_formation.csv), [response to an impulse](../docs/records/matter_inertia.csv), [emission from two dark excitations](../docs/records/matter_overlap.csv) and [reversible uptake of light](../docs/records/matter_radiation.csv). In a [passive receiver](../docs/notes/MATTER.md#receiver), reversing the sign of the light pulse reversed the tilt of the clock’s internal oscillation. Both pulses slowed the clock by the same amount over four turns.

```sh
out=$(mktemp -d)
rustc --edition=2021 -Funsafe_code research/aether-optics/examples/matter_read.rs -o "$out/matter_read"
"$out/matter_read" < docs/records/matter_returns.csv
```

[Local observations](../docs/records/matter_returns.csv) · [Laboratory measurements](../docs/records/matter_paths.csv) · [Run the experiments with the Rust standard library](../docs/notes/MATTER.md#replay)

## A clock made of light

**The clock ticked 4,095 times. Each of four mirrors returned 2,047 pulses. Was the observer at rest?** In the [count log](../docs/records/observer_counts.csv), that record belongs both to a stationary instrument and to one travelling at 60% of the wave speed. The same material carries the clock mirror and all four marks. Its shape comes from [a choice of binding energy](aether-optics/src/observer/ruler.rs). Every clock tick is a round trip through the medium.

A rigid ruler revealed a speed and an axis with an ambiguity of 180°. A stationary ruler held in an earlier deformed shape produced the **same counts** as the moving rigid one. In a separate experiment, two optical modes of different speeds sharing a rest frame let the observer recover the sign of the motion. In the [finite elastic sheet](aether-optics/examples/observer_sheet.rs), the return order remained asymmetric after the mirror centres relaxed. The measured delay varied with detector size and sensitivity. See [Clocks and rulers inside the medium](../docs/notes/OBSERVER.md) for the assumptions, controls and limits.

The [reader](aether-optics/examples/observer_read.rs) builds on its own. It sees only local counts. Run it before looking at the [experimenter's key](../docs/records/observer_key.csv).

```sh
out=$(mktemp -d)
rustc --edition=2021 -Funsafe_code research/aether-optics/examples/observer_read.rs -o "$out/observer_read"
"$out/observer_read" < docs/records/observer_counts.csv
"$out/observer_read" < docs/records/observer_colours.csv
```

[Create your own trial](../docs/notes/OBSERVER.md#replay) · [Single-mode fits](../docs/records/observer_fits.csv) · [Two-mode fits](../docs/records/observer_colour_fits.csv) · [Mirror edges and closed loops](../docs/records/observer_paths.csv) · [Finite detectors](../docs/records/observer_sheet.csv)

## After the source leaves

A source flashed once and left. After 16 steps with no bodies on the sheet, we copied the field. One copy continued undisturbed. We put a freely moving absorber in the other. **At step 96 the sheet with the absorber held 2.83% less optical energy.** The absorber had moved and taken up heat. Neither run carried any message.

We [repeated the experiment](../docs/notes/MOBILE_NODES.md#control) with a message on the pulse. One message was still valid when the absorber appeared. The other had already expired. Only the first was delivered. With no reply, the measured energies, the local waveform and the body's motion agreed with the uncoded case to within 10⁻¹¹ at all 81 samples from step 16 through step 96.

```sh
cargo test --locked --offline -j 1 --manifest-path prototype/Cargo.toml -p aether-core --test mobile \
  a_free_pulse_responds_to_matter_and_ignores_message_expiry -- --exact --nocapture --test-threads 1
```

[Birth and motion of nodes](../docs/notes/MOBILE_NODES.md) includes a [Rust-only experiment](../docs/notes/MOBILE_NODES.md#replay), [motion and recoil](../docs/records/mobile_motion.csv), [paired histories](../docs/records/mobile_births.csv), [two moving bodies](../docs/records/mobile_layouts.csv) and [conditions and checksums](../docs/records/mobile_cases.csv).

With three pulses emitted at times 0, 8 and 16, a [mobile receiver](aether-optics/src/elastic/mobile.rs) introduced just after the last emission decoded **2, 3, 1** in that order. One introduced at time 40 decoded **3, 2** in the same 32 time units. The order records when each message became readable. The arrival of a wavefront is a separate measurement.

<details>
<summary>Replay the three pulses and the two-body experiment</summary>

```sh
cargo rustc -q --locked --offline -j 1 --manifest-path prototype/Cargo.toml -p aether-core --example mobile_link \
  --config profile.dev.package.aether-optics.opt-level=3 -- -Copt-level=3 -Ccodegen-units=1
prototype/target/debug/examples/mobile_link birth --train --ages 0,24
prototype/target/debug/examples/mobile_link layout --work 0.12 --impulse 0.8 --tilt -0.8 --fraction 0.02
```

</details>

## When a node stops or disappears

A service can stop reading while its body still absorbs light and warms the aether. [EmbeddedBody](aether-optics/src/elastic/body.rs) adds mass, optical friction and an independent temperature to a moving patch. Extracting that body carries away its share of the motion and heat. Waves already in the host can still deliver a result.

In [five address-free requests](../prototype/aether-core/examples/body_link.rs), the same history branches just before A sends its second reply. At an exploratory 3.6% threshold on a 25×15 grid, the readers were `AAAAA` without failure, `AA---` when A stopped and `AABBB` when its body disappeared. **The requester received `A-BBB` in the last case.** Moving the extraction past the emission, at the same time, let the second reply arrive too. The default sensitivity produced duplicate work. At 3.6% on a 49×29 grid, a strong reply from A made B read request 2 as well. [Matching reply energy to request energy](../docs/notes/EMBEDDED_NODES.md#equal) removed this duplicate on the finer grid. Both grids then gave the same reader sequences above.

```sh
cargo rustc -q --locked --offline -j 1 --manifest-path prototype/Cargo.toml -p aether-core --example body_link \
  --config profile.dev.package.aether-optics.opt-level=3 -- -Copt-level=3 -Ccodegen-units=1
prototype/target/debug/examples/body_link --fraction 0.036
prototype/target/debug/examples/body_link --fraction 0.036 --launched
prototype/target/debug/examples/body_link --fraction 0.036 --work 0.00017
```

The [report](../docs/notes/EMBEDDED_NODES.md) separates [local heat](../docs/records/body_history.csv), [later pulses](../docs/records/body_probes.csv), [what was decoded and returned](../docs/records/body_sequences.csv) and [reproduction commands](../docs/records/body_cases.csv). The sender has no destination list, failure detector or retry rule.

## A phase transition in the medium

Heat the same sheet to a reaction temperature of 1.08 from opposite directions. On stationary copies, **14.54%** of a focused pulse crossed the final section after heating and **10.89%** after cooling. The wave still crossed when the extra junctions had entirely lost their stiffness. [The phase model](aether-optics/src/elastic/phase.rs) couples light, elastic strain, neighbouring cells and latent heat. It has no knowledge of a service or a destination.

What if the only service reading requests stops? At the [previous experiment's](../docs/notes/ANNEALING.md#local) exposure threshold of 0.076, the last three requests were lost. A more sensitive receiver sometimes took over. On a finer grid at a single exploratory threshold, the two directions produced `AABBB` and `BB-AA`. The missing third request never returned. The [research report](../docs/notes/PHASE_TRANSITION.md) explains why a change of reader alone is weak evidence for a new optical path.

```sh
cargo run -q --locked --offline -j 1 -p aether-optics --example phase_cell -- --hold 8
cargo rustc -q --locked --offline -j 1 --manifest-path prototype/Cargo.toml -p aether-core --example phase_link \
  --config profile.dev.package.aether-optics.opt-level=3 -- -Copt-level=3 -Ccodegen-units=1
prototype/target/debug/examples/phase_link --start a --stop a
```

A negative `decoded` means that the station did not read that request. Omit `--stop a` for the uninterrupted control. See the [two-way temperature sweeps](../docs/records/phase_spinodals.csv), [pulse measurements](../docs/records/phase_pairs.csv), [failure trials](../docs/records/phase_sequences.csv) and [commands and checksums](../docs/records/phase_cases.csv).

## Can the aether forget a path?

Move a pause without moving the last three pulses. In both runs, four pulses enter near A, three near B, and the same broad request leaves at time 120. Two stations start listening six time units later. **Only A decodes the request in the first run. Only B decodes it in the second.** Both use the same local threshold and neither is named by the sender.

```sh
cargo rustc -q --locked --offline -j 1 --manifest-path prototype/Cargo.toml -p aether-core --example anneal_link \
  --config profile.dev.package.aether-optics.opt-level=3 -- -Copt-level=3 -Ccodegen-units=1
prototype/target/debug/examples/anneal_link --idle 64 --a 4 --b 3
prototype/target/debug/examples/anneal_link --a 4 --idle 64 --b 3
```

Look for a nonnegative `dose_decoded`. Append `--locked` to each executable invocation to hold the same diagonal springs at their initial strengths. A then reads both requests. The [records](../docs/records/anneal_links.csv) also include duplicates and misses when timing, resolution or material properties change.

[Annealing](aether-optics/src/elastic/annealing.rs) lets the stress-free shape recover. [Reversible bonds](aether-optics/src/elastic/bonds.rs) redistribute stiffness across a cell's two diagonals. In the [single-flash experiment](aether-optics/examples/anneal_cell.rs), heating shortened the time for the RMS rest shear to halve from 44.22 to 25.76. A yield threshold could arrest that recovery even while bonds reformed. Both mechanisms are opt-in.

[Local feedback](../prototype/aether-core/examples/anneal_loop.rs) can reinforce the first responder. A connected strip did not guarantee better transmission, and no single threshold delivered every tested handover to exactly one station. See the [report](../docs/notes/ANNEALING.md), [cross sections](../docs/records/anneal_cuts.csv), [receiver sequences](../docs/records/anneal_cycles.csv) and [reproduction index](../docs/records/anneal_cases.csv).

## Does a path survive the light?

A flash can change the shape that a patch of aether would take if all stresses vanished. On a 30-node sheet, the largest shear after cooling was **0.002733**. The elastic part had fallen below **9 × 10⁻¹¹**. Try the [one-flash experiment](aether-optics/examples/shape_memory.rs) and the [four-node transverse modes](aether-optics/examples/transverse_flow.rs).

```sh
cargo run -q --locked --offline -j 1 -p aether-optics --example shape_memory
cargo run -q --locked --offline -j 1 -p aether-optics --example transverse_flow
```

In a second experiment, twelve messages entered through one side of a sheet. After a long pause, a thirteenth message illuminated both sides. At one detection threshold only A decoded it after a history on A, and only B after a history on B. Holding the emitter fixed in the laboratory changed the result. The [frame records](../docs/records/plastic_links.csv) include misses and duplicates.

A dense strip could span the interior under some thermal laws. Did it guide a later pulse? With the inlet and outlet restored, a focused pulse carried **less** energy across the matching strip at the final cut in all 15 paired tests. See the [measurements by cross section](../docs/records/plastic_aperture.csv) and the [research report](../docs/notes/PLASTICITY.md) for the role of the entrance, receiver width and thermal history.

[Viscoplasticity](aether-optics/src/elastic/plasticity.rs) changes the in-plane rest shape. [Transverse flow](aether-optics/src/elastic/relaxation.rs) can also relax the spring that carries light. Both are opt-in. The [experiment index](../docs/records/plastic_cases.csv) lists the commands and checksums.

## Can one transmission stir the next?

Light stresses the moving sheet. Nearby patches can circulate in opposite directions, reverse, and nearly recover their original orientation. In one experiment with 12 bursts, the optical energy stayed below 1% of its post-burst peak after 11.04 time units. The in-plane kinetic energy took **527.60** to do the same. The sheet's RMS speed fell and stayed below 1% of its own peak after **1656.24**. Splitting the same work between two emitters shortened that interval to **1124.32**. We recorded every 0.08 time units through 3600.

In a [four-source experiment](../docs/records/flow_turns.csv), changing only the order of illumination reversed the tiny orbit of a material point. Over eight cycles, the point made 8.05 turns around its mean position. The surrounding patch changed orientation by less than 0.003 degrees from start to finish.

```sh
cargo run -q --locked --offline -j 1 --manifest-path prototype/Cargo.toml -p aether-core --example flow_link -- --wait 4 --join 12
```

Two stations join 12 time units after a synthetic `Wave` has left. In this run, B decodes the frame at 18.40. Both miss it if they join at 20. [LightProbes](aether-optics/src/elastic/drag.rs) follows several weak signals through the same evolving geometry, heat and velocity field. A station can compare full, partial and zero drag without injecting additional heat. The ordinary frame already travels with the material.

The [research notes](../docs/notes/FLOW.md) explain how to separate shear from rotation, [exchange the two ends of a path](../docs/records/flow_exchange.csv), and distinguish a threshold crossing from a decoded frame. The [recorded response sequences](../docs/records/flow_responses.csv) show why a small change in optical transport can lead to alternating, duplicate or missed detections. The [experiment index](../docs/records/flow_cases.csv) lists the settings for each run.

## What moves after the last light fades?

A sheet at its reference temperature still has internal energy. With `with_thermal_fluctuations`, viscous stresses exchange that energy with in-plane motion. A perfectly dark sheet stays optically dark. The next pulse crosses a material that has continued to move.

```sh
cargo run --locked --offline -j 1 -p aether-optics --example thermal_motion -- 42
```

This [small experiment](aether-optics/examples/thermal_motion.rs) follows three sheets with the same random draws. One starts dark. Two absorb a uniform flash, and one of those can cool. The last columns show local velocity and the remaining light. Fluctuations are opt-in. The [two-receiver experiment](../prototype/aether-core/examples/thermal_fluctuations.rs) starts with no designated responder and records both missed and duplicate detections.

With the threshold and fluctuation strength fixed after a short trial series, we sent 128 probes on each of eight new sheets. Four alternated from the start. On one sheet, both receivers detected probes 2 through 28. Only A detected probe 29. The next 99 detections alternated between B and A. Moving probe 21 alone to a separate optical mode changed the outcome eight periods later. Both receivers detected probe 29. Turning off fluctuations left all 128 probes undetected in the matching control. The [detection sequences](../docs/records/thermal_fluctuation_paths.csv) and [experiment notes](../docs/notes/THERMAL_FLUCTUATIONS.md) show the missed probes, duplicates and restarts as well as the physical model and commands.

## Does the aether cool down?

A sheet can exchange heat with its surroundings through its faces, its rim, or radiation. By default the sheet is insulated. With the bath enabled, a quiet region can recover its density, stiffness and viscosity while the remaining light and motion continue to evolve.

```rust
use aether_core::spatial::{Dissipation, ElasticSheet, HeatBath, Material, ThermalFeedback};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut sheet = ElasticSheet::<1>::uniform(5, 4, Material::REFERENCE, 0.04)?
        .with_dissipation(Dissipation {
            absorption_rate: 0.4, conductivity: 0.3, ..Dissipation::viscous(0.35)
        })?
        .with_thermal_feedback(ThermalFeedback {
            expansion: 0.05, modulus_slope: 0.8, viscosity_slope: 1.25,
        })?
        .with_heat_bath(HeatBath { edge: 0.35, ..Default::default() })?;
    sheet.kick_with_work(0, 0.1, |p| if p == [2, 2] { 1. } else { 0. })?;
    for _ in 0..1600 { sheet.advance()?; }
    let b = sheet.balance();
    assert!(b.exchange.net() > 0.099);
    assert!((b.accounted_energy() - 0.1).abs() < 0.0005);
    println!("in sheet {}  net heat released {}", b.energy(), b.exchange.net());
    Ok(())
}
```

In the [continuous experiment](../prototype/aether-core/examples/thermal_equilibrium.rs), two independent receivers alternated for all 256 probes with eight reusable sets of modes at the reference cooling rate. Insulation led to duplicate detection on probe 14 with the same eight sets. Four times the cooling rate left only the first probe detectable. In separate runs with 64 probes followed by a 720-unit pause, restarting the probe source alone produced four misses. Adding a single local burst on either side at restart restored alternation for the next 16 probes.

See [the protocol, equations, data and limits](../docs/notes/THERMAL_EQUILIBRIUM.md) for the distinction between a periodic thermal state and successful job sharing. The [CSV summary tool](../prototype/aether-core/examples/thermal_summary.rs) runs without a simulator or external dependencies.

## Can earlier traffic steer light?

A busy region can become faster **and** receive less energy from the next pulse. In one two-receiver experiment, four transmissions near B raised A's share of the absorbed probe energy from 49.61% to 56.97%. B still decoded the frame first. The control had the same traffic and heat production mechanisms with temperature feedback disabled.

```rust
use aether_core::spatial::{Dissipation, ElasticSheet, Material, ThermalFeedback};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut sheet = ElasticSheet::<1>::uniform(7, 5, Material::REFERENCE, 0.05)?
        .with_dissipation(Dissipation::viscous(0.2))?
        .with_thermal_feedback(ThermalFeedback {
            expansion: 0.03, modulus_slope: 2.0, viscosity_slope: 1.0,
        })?;
    sheet.kick_profile(|p| [if p == [3, 2] { 0.35 } else { 0.0 }])?;
    for _ in 0..40 { sheet.advance()?; }
    let p = sheet.at([3., 2.]).unwrap();
    assert!(p.material.shear_modulus() > 1.);
    assert!(p.dissipation.optical_viscosity > 0.2);
    println!("density {}  temperature rise {}", p.material.density(), p.temperature_rise);
    Ok(())
}
```

The [two-worker experiment](../prototype/aether-core/examples/thermal_routing.rs) sends real `Wave` frames through one simulated sheet. With one side initially active, two stations using only their own fixed sensitivity alternated for eight jobs. Starting with both sides active gave duplicate work on every job. Starting cold gave no deliveries at that setting. See the [reproduction commands, equations, resolution checks and counterexamples](../docs/notes/THERMAL_FEEDBACK.md). Feedback is opt-in.

## How long does a signal leave a trace?

A pulse can fall below a receiver's threshold while the material still moves. A later pulse in another channel feels that motion. In the 9 × 7 experiment below, raising viscosity from 0.10 to 0.20 moved the last successful observation at (6, 3) from time 36.88 to 18.80 within a 48-unit run. The receiver sampled every 0.04 time units.

```rust
use aether_core::{AetherConfig, SpatialAether, Wave};
use aether_core::spatial::{Dissipation, ElasticSheet, Material};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sheet = ElasticSheet::<1>::uniform(9, 7, Material::REFERENCE, 0.04)?
        .with_dissipation(Dissipation::viscous(0.2))?;
    let mut air = SpatialAether::new(sheet, AetherConfig::default(), 0.65)?
        .with_material_attenuation();
    assert!(air.emit_at([3., 3.], Wave::new("telemetry.load", json!(42)))?);
    let mut station = air.station([6., 3.], "telemetry.*")?;
    for _ in 0..60 {
        air.advance()?;
        if let Some(reading) = station.try_recv(&air)? {
            assert_eq!(reading.wave.payload(), &json!(42));
            let b = air.sheet().balance();
            assert!(b.generated.optical() > 0. && b.generated.mechanical() > 0.);
            println!("light {}  motion {}  heat {}", b.optical, b.kinetic + b.strain, b.thermal);
            return Ok(());
        }
    }
    Err("no signal during this observation".into())
}
```

```sh
cargo run -p aether-optics --example attenuation
cargo run --manifest-path prototype/Cargo.toml -p aether-core --example lifetime -- --materials
cargo run --manifest-path prototype/Cargo.toml -p aether-core --example lifetime -- --refine
cargo run --manifest-path prototype/Cargo.toml -p aether-core --example lifetime -- --memory
cargo run --manifest-path prototype/Cargo.toml -p aether-core --example thermal_link
```

[Lifetime](../prototype/aether-core/examples/lifetime.rs) compares viscosities at equal injected energy. Use `--trace` to inspect heat and readable intervals, or `--memory --refine` to measure the effect on a second transmission. [Thermal link](../prototype/aether-core/examples/thermal_link.rs) connects the sheet to two services. Add `--loopback` to use a disposable local NATS broker and OpenSSL. The [model, papers, measurements and limitations](../docs/notes/DISSIPATION.md) describe both instantaneous viscosity and finite stress relaxation. The sheet defaults to lossless propagation. Material attenuation keeps hard age and hop limits. The in-process signal basis contains recoverable data. Use synthetic messages.

## Can one transmission change the path of the next?

An `ElasticSheet` moves under its own elastic stress. Light also exerts stress on that same sheet. `SpatialAether` encodes a `Wave` into a local disturbance. A station can join later and decode what is passing its position. No receiver list or delay table enters the update.

```rust
use aether_core::{AetherConfig, SpatialAether, Wave};
use aether_core::spatial::{ElasticSheet, Material};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sheet = ElasticSheet::<2>::uniform(17, 13, Material::REFERENCE, 0.1)?;
    let mut air = SpatialAether::new(sheet, AetherConfig::default(), 0.3)?;
    assert!(air.emit_at([6., 6.], Wave::new("room.data", json!(22)))?);
    for _ in 0..12 {
        air.advance()?;
    }
    let mut station = air.station([10., 6.], "room.*")?;
    for _ in 0..70 {
        air.advance()?;
        if let Some(reading) = station.try_recv(&air)? {
            assert_eq!(reading.wave.payload(), &json!(22));
            println!("tick {}  velocity {:?}", reading.tick, reading.velocity);
            return Ok(());
        }
    }
    Err("no signal during this observation".into())
}
```

```sh
cargo run -p aether-optics --example elastic
cargo run -p aether-optics --example elastic -- swirl
cargo run --manifest-path prototype/Cargo.toml -p aether-core --example motion
cargo run --manifest-path prototype/Cargo.toml -p aether-core --example motion -- --refine
cargo run --manifest-path prototype/Cargo.toml -p aether-core --example motion_link
cargo run --manifest-path prototype/Cargo.toml -p aether-core --example wavefront
```

[Motion](../prototype/aether-core/examples/motion.rs) removes the first optical signal while preserving the sheet's motion and strain. Compare the next signal at two stations, or pass `--trace` for the field samples. [Motion link](../prototype/aether-core/examples/motion_link.rs) keeps both signals in flight and connects two independent local services. [Wavefront](../prototype/aether-core/examples/wavefront.rs) compares decoded arrival times with a plane pulse. A coarse grid can yield an early detection. The [equations, measurements and limits](../docs/notes/MOTION.md) describe this two-dimensional model, its free edges and its finite number of signal modes. The spatial experiments use clear data in one process. Use synthetic inputs.

## Aether wind

Run the Michelson–Morley experiment with the apparatus fixed and the material moving. Change the density, shear modulus or wind vector. Read the travel times in each arm, the interference phase and individual detection events as CSV.

```sh
cargo run -q -p aether-optics --example michelson
cargo run -q -p aether-optics --example michelson -- --events
cargo run -q -p aether-optics --example mm1887
cargo run -q --release -p aether-optics --example wind_pulse
```

The [long-arm model](aether-optics/src/michelson.rs) predicts a shift of about 0.4 fringe for a rigid instrument under the original assumptions. The [published readings](aether-optics/examples/mm1887.rs) show a much smaller signal. A separate [short-pulse experiment](aether-optics/examples/wind_pulse.rs) measures reflections on a translating elastic grid. The [derivation and controls](../docs/notes/WIND.md) explain the historical wave model, numerical errors and the modern single-photon extension.

## A material aether in Rust

Each cell has a density ρ and a shear modulus G. A source pushes its local cell. Neighbours exchange equal and opposite forces, including at a change of material. The simulation advances without a list of receivers.

```rust
use aether_optics::{Material, Plane, PointForce};

fn main() -> Result<(), &'static str> {
    let dense = Material::new(2.25, 1.)?;
    let mut world = Plane::from_fn(81, 61, |x, y| {
        if x + y < 70 { Material::REFERENCE } else { dense }
    })?;

    world.advance(&[PointForce { x: 30, y: 30, value: 1. }])?;
    for _ in 0..20 {
        world.advance(&[])?;
    }
    let probe = world.at(43, 30).unwrap();
    println!("u = {}, velocity = {}", probe.displacement, probe.velocity);
    Ok(())
}
```

```sh
cargo run --release -p aether-optics --example pulse
cargo run -p aether-optics --example interface -- 1 1 2.25 1 30
cargo test -p aether-optics --test materials
```

[Pulse](aether-optics/examples/pulse.rs) samples the time-dependent field in three media. [Interface](aether-optics/examples/interface.rs) takes ρ and G on each side, then the incident angle in degrees. Both write numeric CSV to stdout. The [Rust model and validation notes](../docs/notes/MATERIALS.md) explain how to measure reflection, refraction, transmission and evanescent decay. This is a stationary, lossless transverse-wave model with one polarization. The crate uses only the Rust standard library.

## Light lab

```sh
cargo run --release -p aether-optics
```

Open `target/aether-optics/index.html` locally. Compare a weak beam with and without glare, follow two crossing pulses, change the phase of two apertures, accumulate individual detection events and move an interferometer through the medium. The lab uses only the Rust standard library and produces a self-contained viewer and five CSV files. See [Optical hypotheses, equations and results](../docs/notes/LIGHT.md) for the historical sources, controls, numerical precision and limitations.
