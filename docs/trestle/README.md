# Trestle · Who moved when the mark went out?

Construction 39 · [Open the observatory](https://mila411.github.io/aether-architecture/trestle/#zero) · [Offline](index.html) · [Research note](../notes/ETHER_TRESTLE.md) · [Rust](../../research/aether-trestle/) · [Previous · Felt](../felt/README.md)

**A hand that never held a mark, a hand that forgot it and a hand that kept it can give exactly the same reading at every tick.**

Open [Zero](index.html#zero). Three support waves reach three copies of the same instrument. All three scales read zero. Choose **Reveal the foot**. The three springs have different pasts.

A pays for one stroke with light. B carries a hand and a ruler on a finite foot. C has the same kinds of parts. B can drive C through two routes. One joins the ruler at B to the hand at C. The other joins their feet. Disconnect the first while its wave is in flight. The recoil of the frame can still reach C.

## What counts as a memory?

A mark is a displacement of magnitude at least $10^{-5}$, in either direction. A blank is a reading strictly inside that band. Name the two bodies before asking which mark survived.

| Reading | What the instrument can see |
|---|---|
| $x=H-P$ | A hand H against its own foot P. This is the hand spring's extension. |
| $g=H-R$ | The same hand against a mark on a second suspended mass R. Both can move together. |

The tables use simulation units unless indicated. Numbers in the next two sections are in marks on the nominal mesh. The laboratory sees both readings and the travelling components. An observer restricted to $g$ has access to just that history. No mechanism receives signs, events, deadlines, labels or a count of previous crossings.

## Where the lost motion went

On [the first instrument](index.html#recoil), B's hand advances 1.278 marks as its foot advances 2.538. Its reading against the foot shrinks from 2.237 to 0.978. Its reading against the ruler grows from 3.362 to 4.273. During those 49 updates B receives no wave. The support carries some of the released work away.

| What passes from B to C | C hand against foot | C hand against ruler |
|---|---:|---:|
| Everything, direct line disconnected | −1.60889 | −1.11123 |
| Omit emissions during the retreat | −0.37934 | −0.25061 |
| Admit only those emissions | −1.40708 | −0.82896 |
| Reverse only those emissions | +1.10608 | +0.03872 |
| Separate both support halves | 0 | 0 |

Values at time 64. See [cost and causal controls](TRANSFER.md) and [future bounds](MECHANISM.md#what-can-be-known-about-later-waves). The isolated signal can leave a hand spring at a fixed strain on a moving foot. It cannot tell C that B has finished forgetting. [Shorten the retreat](index.html#flight) to see why.

On [the symmetric receiver](SCALES.md#the-same-light-on-a-connected-apparatus) the ruler has the same response as the hand. The first three rows then give a temporary mark, no mark and a retained mark against the foot. **Every gap and gap velocity is zero.** A second experiment produces two identical, visibly changing gap records. Only one of the two original hand strains is lost. [Compare the two rulers](index.html#rulers).

## What the moving support can do

The floating version of [Felt's coincidence test](index.html#limits) can miss both inputs together or register one alone. A separate comparison survives at finite mass. Two C histories agree in all three signs while B finishes on opposite sides of clearance.

[The return circuit](index.html#return) dispenses with the direct line entirely. Leave the feed connected. One stroke strains a spring at C. C's own response travels to B and back. The gap first reaches −1 on the third flight. Collect C's return before B receives it and the gap stays blank. Add a direct line and the sign can disappear again. The comparison lives in the mechanics of the two feet and the delay between them.

The result is selective. Only three of [332 inherited preparations](SEARCH.md#earlier-light) meet the delayed-entry and two-control test at time 64. All three came from the optical history without the early compression. At the same horizon on the cut circuit, 85 hands and 262 gaps are marked. Just 83 receivers show both. A gap mark carries no general assurance about what triggered it.

## Try a different past

From the repository root with a default Cargo target directory, run the following.

~~~sh
cargo build --offline --locked --release -j 1 -p aether-trestle
t=target/release/trestle
"$t" run cut
"$t" run only
"$t" run level_cut 4 bare 2112
"$t" run level_only
"$t" run level_omit 4 bare 896
"$t" run round 4 bare 128
"$t" run no_return 4 bare 128
"$t" run two_lines 4 bare 512
"$t" run level 4 live 512
"$t" trace cut 4 bare 16
"$t" scale fall 4 1
~~~

The two output-heavy commands write CSV to standard output. A default run lasts 64 time units. A tick is $1/(64q)$ time unit and $q=4$ by default. At every resolution the optical preparation is the same. Only the mechanical mesh changes. Use `--help` for the other instruments and [the case list](TABLES.md#instruments) for their differences.

[Initial protocol](PROTOCOL.md) · [Equations and stability](MECHANISM.md) · [Where the work goes](TRANSFER.md) · [Moving scales](SCALES.md) · [Selection and limits](SEARCH.md) · [23 tables](TABLES.md) · [Reproduction](CHECKS.md)

This is a discrete mechanical continuation of an optical experiment. Its supports move transversely on a supplied material coordinate. Their heat still leaves the apparatus. A mark has only the meaning assigned by its two reference bodies. The construction makes no claim about a natural aether, consciousness, relativity or reliable delivery.
