# Purl · Who remembers the gap?

**Construction 49** · [Open the observatory](https://mila411.github.io/aether-architecture/purl/#local) · [Offline room](index.html) · [Field note](../notes/ETHER_PURL.md) · [Rust](../../research/aether-purl/) · [Reproduce](CHECKS.md) · [23 tables](TABLES.md)

In one line a sign appeared, disappeared and appeared elsewhere. In another the last sign was the first. At the place where it appeared we could compare the **entire local life** of the two new observers, including the motion before either existed. All fifteen inputs agreed at every step.

[Loom](../loom/README.md) let a moving line make and lose its own places to write. We were still dating the losses. Here the only thing allowed to outlive a place is ordinary motion. A shortening chord can excite a third elastic wave. Its two supports feel the reaction. Nothing tells the wave whether a sign was held.

## Give one instant to a new process

~~~sh
cargo build --release --offline --locked -j 1 -p aether-purl --bin purl --example purl_present
bin="${CARGO_TARGET_DIR:-target}/release"
for history in return twin replay first other restart
do
  printf '%s\n' "$history"
  "$bin/examples/purl_present" "$history" | "$bin/purl"
done
~~~

The producer evolves a line. The reader gets fifteen numbers in a pipe and reports its side, an extra force on the right support and the power going into the third wave. It cannot ask when or where it is. The force also acts when no reader runs.

| Release | Side | Force | What the laboratory knows in line 80 |
|---|---:|---:|---|
| `return` | + | −1.301515 | Point 2 lost a positive record. Point 6 has one now. |
| `twin` | + | −1.301515 | The prescribed present agrees exactly at 6. A different past has its first record here. |
| `replay` | + | −1.301515 | Integrate that different past forwards. The final digits differ. |
| `first` | + | +0.340990 | Turn three initial speeds by 1/32. Point 6 makes the first record. |
| `other` | + | −1.282454 | A 5/32 turn gives a first record with the return's pressure direction. |
| `restart` | + | −1.301515 | Same line as `return`. The laboratory opened its book later. |

## Five ways to ask

| Room | Result | Evidence |
|---|---|---|
| [First or return?](index.html#local) | On 94 warm repeated signs, the force points out on 47 first visits and 46 returns. Dropping the book at a gap changes the count in 189 histories without changing any of 51,823,200 scalar readings. | [Histories](HISTORIES.md) |
| [Out of reach](index.html#reach) | A change at a distant point cannot affect the new triple in the allotted 384 steps. A full local transcript still admits both pasts. | [Discrete reach](HISTORIES.md#one-entire-life) |
| [Recoil](index.html#recoil) | In 38 of 439 paid comparisons after a disappearance both controls form a disjoint record and the free line does not. In 42 the free line alone does. | [Interventions](RECOIL.md) |
| [One life](index.html#life) | In a selected pair the very same negative sign comes with opposite directions of force at every held instant we checked. This distinction acts on the supports. | [An operation](OPERATION.md) |
| [Disturb the line](index.html#spread) | One apparent success in 3,072 disturbed pairs fails on refinement. Much smaller disturbances around one chosen pair leave the distinction intact. | [Limits of the operation](OPERATION.md#how-little-room) |

The [material law](MODEL.md) is a hypothesis for a digital medium. The [laboratory protocol](PROTOCOL.md) gives “first”, “lost” and “again” their limited meanings. A prior occurrence somewhere, the causal transmission of a disturbance and a new observer's ability to identify its origin are three different claims.

[Before the recoil experiment](REACTION.md) · [Before the search](DESIGN.md) · [Reserved inputs](RESERVED.md) · [Follow-up](SENSITIVITY.md) · [Next question](../../ROADMAP.md)
