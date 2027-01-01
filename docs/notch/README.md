# Notch · Who remembers the visit?

**Construction 47** · [Open the observatory](https://mila411.github.io/aether-architecture/notch/#recoil) · [Offline room](index.html) · [Field note](../notes/ETHER_NOTCH.md) · [Rust](../../research/aether-notch/) · [Reproduce](CHECKS.md) · [18 tables](TABLES.md)

The spring reached its mark at tick 727. The recorder began to write at tick 213.

Those dates belong to two copies of the same warm chamber. Give the recorder somewhere to keep its writing and the spring misses the mark throughout the run.

[Cradle](../cradle/README.md) left the first visit in a table. Here a warm mass can move between three resting positions. Every time it tries to keep a shape it pulls on the spring it was meant to watch. The outside laboratory still keeps tables, including this one. The chamber gets none of them.

We ask the record to stand for a specific event. A visit requires a scaled spring extension of magnitude at least one. This puts half a unit of energy in that spring. We check the **net work** on the spring and its mass separately because some of that energy can already be there at release.

| Try it | What to look for |
|---|---|
| [Change the recorder](index.html#recoil) | A detached mass and a one-well load both allow the visit at tick 727. The three-well load keeps the spring below 0.861. [Where the copies separate](RECOIL.md) |
| [Start at equilibrium](index.html#heat) | Of 649 initially confined middles, 78 leave an outside record without a visit or half a unit of net work on the original pair. [Follow the same records to time 1,024](EQUILIBRIUM.md) |
| [Change 61 buried velocities](index.html#twins) | Every position and every local speed can agree at a date after incompatible pasts. [What the observer can recover](TWINS.md) |
| [Let the record do work](index.html#carry) | In 16 of 512 written chambers the last visit is over before the first change of well, and a second warm body subsequently gains more than its matched control. [How the dates were chosen](CARRY.md) |
| [Inspect the assumptions](index.html#limits) | A prepared middle, fixed ridges and the bench remain available. [Forces, heat and measurement](MODEL.md) |

~~~sh
cargo run --release --locked --offline -p aether-notch -j 1 -- edge
cargo run --release --locked --offline -p aether-notch -j 1 -- ceiling 1978
cargo run --release --locked --offline -p aether-notch -j 1 -- twins
cargo run --release --locked --offline -p aether-notch -j 1 -- carry like 8230
~~~

The [protocol](PROTOCOL.md) preceded the first measurements. The [choice of task](SETTING.md) preceded fitting. The [stronger test](CARRY.md#after-the-last-visit) followed inspection of the reserved trials. It gets no new claim to independent validation.

The experiment asks what a finite mechanical aether can remember. A lasting displacement is a real use for the motion. It can be a poor witness to the cause.
