# Bellows

**Construction 31 · After the light has left**

[Open the observatory](index.html) · [Experimental plan](PROTOCOL.md) · [Source](../../research/aether-bellows/src/lib.rs) · [Keel](../keel/README.md)

Each receiver recorded the same energy and arrival time in two trials. By the last receipt, one mirror had already transferred energy to its load. In the other mirror, no amount of waiting could make the faces reach the load.

The last reflection ended **before** the two motions began to differ. By the time the load could affect a ray, both rays were out of reach.

## What we changed

Keel stopped on a simultaneous collision. Relay could turn arbitrarily small resolved delays into a fixed difference of brightness. Both treated reflection as an instant. We gave the incoming light a finite distance in which to slow down, press on a surface and leave. Two surfaces can also press on a third body together. A single set of forces advances all the motion.

| Question | Finding | Where to look |
|---|---|---|
| Can a receiver tell which ray arrived first? | During compression and recovery, yes for the balanced, resting, coupled readers tested. Opening the faces beforehand can erase or reverse the reading. | [Order](ORDER.md) · [Try it](index.html#order) |
| Does the old velocity identity survive? | For a single free mass it survives overlap. An internal spring can keep some of the energy. Doubling the force scale as well as the energy gives a different exact identity. | [One mode and two](ORDER.md#one-mode-and-two) |
| Who decides a simultaneous contact? | The two spring forces suffice for this model. Giving one pair priority can manufacture 0.07036 units of work in a symmetric collision. | [Three bodies](CONTACT.md) · [Change priority](index.html#contact) |
| How many jobs did the fourth lap do? | One continuous encounter can carry two intervals of power. Moving the load slightly deeper can even separate its two engagements. | [Three starting sections](CONTACT.md#three-starting-sections) |
| Could another stroke still arrive? | Six launches that had only paid once by time 10 paid again by time 37. At 48 a bound on speed and reach excludes further contact in all 20 closed trials. | [Late work](CONTACT.md#waiting-past-ten) · [Wait longer](index.html#waiting) |
| Can the medium compare intervals? | A passive press works at gaps of 0, 2 and 4 scale lengths and misses at 1 and 3. Each ray alone falls short. A late copy can help the press or take away work it would have done in the dark. | [The press](PRESS.md) · [Retry](index.html#copy) |

## A short experiment

From the repository root, build the standard-library binary. No network, credentials, service or package installation is needed with the Rust toolchain present.

```sh
cargo build --release --offline --locked -p aether-bellows -j 1
b=target/release/bellows
"$b" light 1.5 0 0.00000095
"$b" light 1.5 0 0.00000125
"$b" press 1.5 0 0.00000095
"$b" press 1.5 0 0.00000125
```

The first two commands emit just the energies going left and right. They give the same pair to the last digit on the reference build. The next two open the laboratory record. Change the gap from 1.5 to 1 or 2. The shallow load stays quiet at 1 and takes energy at 2, even though the first ray has already left in both cases. The `press` command stops at the client decision at $4\tau$ and accepts gaps up to 2 in magnitude. To give later encounters the full $8\tau$ window of [press.csv](press.csv), try the five integer spacings. Read `work_at_cut` in each line.

```sh
for g in 0 1 2 3 4; do "$b" spacing "$g" 0 0.00000095; done
```

```sh
"$b" order 0.5 0 | "$b" read 0.0000000001
"$b" ring 0.5 -0.009828485 | "$b" read 0.0000000001
"$b" ring -0.5 -0.009828485 | "$b" read 0.0000000001
"$b" three 128 0
"$b" serial back
"$b" serial front
"$b" three 256 0
"$b" orbit 1.734375 1 10
"$b" orbit 1.734375 1 48
```

`order` takes signed gap and centre drift. `ring` takes signed gap and left face velocity with the other face moving oppositely. `read` reports the brighter port or a tie at a supplied energy bin width. `three` sets rear stiffness and the initial signed gap between mechanical contacts. `orbit` sets initial distance, optical force scale and laboratory cut. [A live process exchange](PRESS.md#the-standby) uses the earlier Ebb client.

## Reproduction

The normal dependency tree contains only `aether-bellows`. Tests and the measurement example borrow Keel as a local development dependency. The replay invokes two local binaries and an independent optical solver. Use the default Cargo target path below or adjust it to match the build.

```sh
cargo build --release --offline --locked -p aether-ebb --bin ebb -j 1
cargo build --release --offline --locked -p aether-bellows --bin bellows --examples -j 1
cargo test --release --offline --locked -p aether-bellows --all-targets -j 1 -- --test-threads=1
tmp=$(mktemp -d)
target/release/examples/bellows_measure "$tmp/run"
rustc --edition 2021 -O tools/check_bellows.rs -o "$tmp/check"
"$tmp/check" "$tmp/run"
rustc --edition 2021 -O tools/bellows_room.rs -o "$tmp/room"
"$tmp/room"
```

The generator creates a **new** directory. The [checker](../../tools/check_bellows.rs) compares 7,618 rows in 26 tables and checks both copies independently. The [room builder](../../tools/bellows_room.rs) checks 1,397 rows from thirteen tables against the HTML. Its optional `--write` flag updates the embedded selection following a deliberate change.

[Equations](MEDIUM.md) · [Numerical checks and limits](CHECKS.md) · [Table map](TABLES.md) · [Stage record](../notes/ETHER_BELLOWS.md) · [Open questions](../../ROADMAP.md)

This construction retains a Newtonian medium frame, a laboratory coordinate, an integration step, independent guides, initial preparations and passive exits. Its finite, mechanical histories say nothing on their own about an aether in nature, an observer with richer senses or a safe delivery protocol.
