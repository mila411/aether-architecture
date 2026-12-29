# Two paid references at 64

[Lever plan](CARRIAGE_PLAN.md) · [Calibration program](../../research/aether-witness/examples/witness_roof.rs)

The pawl clamped the carriage at the same rise, 0.0090677406682809353, for both spring histories. The early-only pointer left in section 1536 with energy 0.00026795977228403448. The later-only one left in 1535 with 0.00026806625078578165. These are new throws. The reference paid for the slide.

Use a fixed height of 0.03660689904477761 for the parked control. Use the intercept 0.027539158376496675 for the moving roof. Both tests retain the slide. The same intercept applies to the reversed update. No lever is fitted to a held-out observation.

~~~sh
cargo run --release --offline --locked -j 1 -p aether-witness --example witness_roof
~~~
