# Whorl

**Which one turned?** · Construction 23 · [Open the observatory](https://mila411.github.io/aether-architecture/whorl/) · [Offline](index.html) · [Field note](../notes/ETHER_WHORL.md) · [Design](PROTOCOL.md) · [Rust](../../research/aether-whorl/)

At age 8 two mounts face the same way. The same two loads have travelled exactly as far in both worlds. Their next light is identical. B completes the only job in one world and C in the other. Leave the light on a little longer and the first to finish will have travelled **less** in each.

| Try it | What changes | Evidence |
| --- | --- | --- |
| [Align the rails](index.html#race), then play the last unit | The signs of angular momentum differ even as the positions agree. | [The contact law](JUNCTION.md) · [Certified orders](BOUNDS.md) |
| [Exchange instruments](index.html#observer) | A turning field can give the same two signed readings as a fixed field. The outgoing wave can expose the difference. | [Two exact comparisons](OBSERVER.md) |
| [Reverse half the field](index.html#dark) | Keep the incident power. The other exit works after the light is gone. At zero amplitude the rotor coasts forever. | [Release and limits](DARK.md) |
| [Load the spin](index.html#load) or [move the guide](index.html#road) | Information costs motion. The same loss along a different path can reverse the answer. | [Widen the pulse](DARK.md#bring-back-the-moving-guide) |
| [Change the waiting time](index.html#map) | The gap is an angle only for the exact closed preparation. | [561 settings](map.csv) |
| [Read one dated receipt](index.html#receipt) | The same event can follow an inquiry or an old stroke alone. | [Existence argument](BOUNDS.md#a-dated-receipt) · [Ebb](RECEIPT.md) |

Each experiment is deterministic. The source profiles can be prepared before the receiver exists. B and C are physical loads. The sum and difference loads consume the light already leaving those contacts. The time coordinate and the names on the reports belong to the laboratory. None enters the torque or power laws.

[Design](https://github.com/mila411/aether-architecture/commit/28f323ea0c29ed3ddf480df01b32fa1a89baaad5) · [Contact & solver](https://github.com/mila411/aether-architecture/commit/0309b083740e62e483f45a0c0ca75a58e6da13ea) · [Tests](https://github.com/mila411/aether-architecture/commit/32d5763450fb05622118547ad5903a7a0be5d98c) · [Old light](https://github.com/mila411/aether-architecture/commit/b76e82d53324666963ef4af49279b69bca195823) · [Instruments](https://github.com/mila411/aether-architecture/commit/7590fd797e5e3ae76e6c0ee196e9aad12f5035f2) · [Measurements](https://github.com/mila411/aether-architecture/commit/761663e5ab03d11356daa6120ce51ae8287bb4d8) · [Independent solver](https://github.com/mila411/aether-architecture/commit/acdc5ce6e2c58920a3e733611f8e16663b023f1f) · [Observatory](https://github.com/mila411/aether-architecture/commit/4032a00b4589f0370d79c10fe5aa46cb8f869e65) · [Time bracket](https://github.com/mila411/aether-architecture/commit/6ded60e1cd08c2d10f699c3c39e91734e987df45)

## Run the experiment

Use the workspace root and default Cargo target directory. The archive used Rust 1.89.0 on arm64. The library and binary use the standard library alone. The example and tests also exercise the existing Crease and Ebb crates. No seed, server, network or GPU is required.

```sh
export CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true
cargo build --release --locked --offline -j 1 -p aether-ebb --bin ebb
cargo build --release --locked --offline -j 1 -p aether-whorl --bin whorl --example whorl_measure
bin=target/release/whorl
"$bin" --help
"$bin" prove
"$bin" race plus short
"$bin" race minus long
"$bin" run plus 0.7853981633974483 0 0.07 0 1
"$bin" run plus 0.7853981633974483 0.3141592653589793 0.07 0 0.3
```

The two `race` calls report B alone and C then B. They use integer enclosures. The arguments of `run` are past, laboratory angle in radians, gap, inertia, witness radius and beam length. The final label describes first passages only. Large trials can make more than one turn. A numerical tie is reported as unresolved.

```sh
"$bin" scope fixed
"$bin" scope copy
"$bin" dark plus level 0.125 0
"$bin" dark plus reversed 0.125 0
"$bin" dark plus orbit 0.03125 0
"$bin" dark plus level 0.015625 0.01
"$bin" listen minus reversed 0.125
"$bin" work plus long | target/release/ebb standby 1
"$bin" deliver plus reversed 0.125 60 | target/release/ebb standby 1
```

The laboratory scope includes radial and returning velocities. Compare the first two signed channels separately from the last two. The dark instrument reports both limiting travels and the time since the last ray. Level and reversed accept amplitudes from 1/65,536 to 1. Orbit accepts 1/128 through 1/4. The exact zero case is handled analytically. A crossing in the light, a near tie with a mark or an unresolved radius can cause the dark instrument to decline a reading. The CLI limits define the sampled operating range.

`listen` reports the mixed exit alone. `work` hides the identity of the radial loads. `deliver` adds a single laboratory tick at a chosen duration after the last ray. The last line above prints copy then duplicate. These process boundaries carry observations of the experiment. They do not implement a networked clock or return a decision to the plant.

## Verify the archive

```sh
cargo test --release --offline --locked -j 1 -p aether-whorl -- --test-threads=1
cargo clippy --offline --locked -j 1 -p aether-whorl --all-targets -- -D warnings
cargo fmt -p aether-whorl -- --check

out="$(mktemp -d)"
sample=target/release/examples/whorl_measure
for t in runs trace bodies compare bounds release loads road residue delivery map errors receipts
do
    "$sample" "$t" > "$out/$t.csv" || exit 1
done
"$sample" native > "$out/native.csv"
cmp "$out/native.csv" "$out/delivery.csv"
rustc --edition 2021 -O -C overflow-checks=yes tools/check_whorl.rs -o "$out/check"
"$out/check" "$out"
rustc --edition 2021 tools/whorl_room.rs -o "$out/room"
"$out/room"
```

The [comparison](../../tools/check_whorl.rs) checks 2,107 rows including missing values, categories, column order and exact integer endpoints. It independently solves the coupled race, checks both cuts and verifies the weak releases, competing loads, guide comparisons and receipt fits. The [room tool](../../tools/whorl_room.rs) checks the embedded records against nine source tables. Its optional `--write` refreshes only that block after an archive change. The browser makes no requests to obtain data.

## Reading the tables

| Record | Rows | Convention |
| --- | ---: | --- |
| [runs](runs.csv) | 54 | 18 installations at 512, 1,024 and 2,048 panels per preparation unit and per later beam. Entry follows any gap. First times are absolute. |
| [trace](trace.csv) | 580 | Two preparations. Each includes both sides of the edge at age 8. The input jumps and the state agrees. The viewer adds the independent short cut at 8.3. |
| [bodies](bodies.csv) | 520 | Four pairs of worlds. 65 samples per later profile, with age measured from the join. |
| [compare](compare.csv) | 20 | Five refinements. Vector gaps use Euclidean norms. Separate and mixed power gaps include the preparation. |
| [bounds](bounds.csv) | 18 | Integer enclosures. The last two signs test every fixed split with the stated endpoints. The additional time bracket prints with `prove`. |
| [map](map.csv) | 561 | 256 panels per preparation unit and later beam. Use `map-fine` to double the resolution. Both classifications agree at every cell. |
| [release](release.csv) | 60 | Amplitude 2⁻ᵏ. Two halves of 2,048 panels each. Scaled waits multiply by ε² or by ε⁶ for orbit. The final columns subtract past mixed work. |
| [loads](loads.csv) | 120 | Witness radius, ratio to amplitude and rotated-input control. Witness payment includes the analytic tail. |
| [road](road.csv) | 112 | Shared moving guide and fixed matched absorber. K ranges from 5/32 to 1. The latter pins the end. |
| [residue](residue.csv) | 6 | Return to the pivot at six resolutions. The projected loss is hypothetical. |
| [errors](errors.csv) | 42 | Rotate just the end of the old field, with no later input. Signed angles are radians. |
| [receipts](receipts.csv) | 6 | Whole-record fits at three resolutions. All ages are measured from birth. |
| [delivery](delivery.csv) | 8 | Wire and decisions. The `native` replay checks the library results in separate processes. |

All times and amplitudes use dimensionless guide units. NA means a missing crossing or an inapplicable parameter. A lifetime absence here uses the dark solution or the end of a radial drive. A numerical residual near the pivot should never be promoted to a new historical event.
