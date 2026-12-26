# Selvage

**What holds a comparison together?** · Construction 24 · [Open the observatory](https://mila411.github.io/aether-architecture/selvage/) · [Offline](index.html) · [Field note](../notes/ETHER_SELVAGE.md) · [Design](PROTOCOL.md) · [Rust](../../research/aether-selvage/)

One apparatus moves at a quarter of the wave speed. The other is stationary. A reader receives six positions 5,121 times. It reports a quarter of the wave speed twice.

Whorl let its receiver turn but still gave its departing light a balanced divider, a quarter turn and equal paths. We put **that comparison** in the light. Each encounter can change two lengths and two angles. The record that fooled the reader left the lengths out.

| Try it | What to watch | Evidence |
| --- | --- | --- |
| [Uncover two positions](index.html#replay) | A different stationary source can reproduce all six transverse and angular readings. The extensions disagree. | [The replay](READER.md#a-stationary-source-for-the-entire-movie) |
| [Release the supports](index.html#plate) | A unit of work moves to the other outlet. Release both bearings and it can disappear from both. | [Mechanics](MECHANICS.md) |
| [Turn the divider](index.html#map) | A constant change in the starting angle can buy B, neither or A with the very same arm motion. | [Work matrix](MECHANICS.md#can-a-better-initial-division-help) |
| [Move the base](index.html#wind) | A stationary twin matches crossed light. It misses a whole turn under Whorl’s later inquiry. | [Travelling light and recoil](WIND.md) |
| [Change the light](index.html#reader) | A very small taper can spoil the six-position reading. Mirroring the old spin can preserve both power histories. | [Who sees which field](READER.md) |
| [Hide the dates](index.html#arc) | The dark motion of the plate can distinguish the opening pair. One unequal ruler can reverse the indication. | [Prediction](ARC.md) · [Curves](CURVE.md) |
| [Change the marks](index.html#marks) | Reusing the illuminated arc can recover the direction. A nonuniform scale can pass the check at the wrong speed. | [Inversion](OVERLAP.md) |
| [Replace the loads](index.html#work) | Joint resistance can distinguish the two nominal inquiries. Paying to report the result can prevent it. | [Loss, work and Ebb](WORK.md) |

This is a mechanical hypothesis about an invented medium. The solver has a preferred time and a unit propagation speed. The instruments receive different subsets of the evidence. None of the equivalences below asserts Lorentz invariance.

[Question](https://github.com/mila411/aether-architecture/commit/982c45078bc59a3a0ceced72d71f93fc7461f95e) · [Contact](https://github.com/mila411/aether-architecture/commit/ce82f7533277cc541108b426ec01507431aff36f) · [Controls](https://github.com/mila411/aether-architecture/commit/e7897d5ebe12545fde6765890984283bfa301950) · [Independent solver](https://github.com/mila411/aether-architecture/commit/41861876bcb8faa7d079061511ede2a0f6828aba) · [Undated prediction](https://github.com/mila411/aether-architecture/commit/d567b3d8e65d3ef308571a55c70b9af711f0b26e) · [Dark reader](https://github.com/mila411/aether-architecture/commit/ffb1949a2b19df5ad8d7628b8b85eced76d7d831) · [Illuminated prediction](https://github.com/mila411/aether-architecture/commit/c05684b393a9a1d43b0de557ef72c39bf27419bf) · [Inversion](https://github.com/mila411/aether-architecture/commit/897e475394803e0b0edf984408fc0860b48dfaf2) · [Speed check](https://github.com/mila411/aether-architecture/commit/3f5a98a55c078c3dc998536a078d8897332110b1)

## Run the experiment

Run the blocks in order from the repository root using the default Cargo target directory. The archive used Rust 1.89.0 on arm64. The new library and binary use the standard library and the local Whorl crate. The process comparison also uses the local Ebb crate. There are no registry packages, unsafe blocks, random seeds or services to set up.

```sh
export CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true
cargo build --release --locked --offline -j 1 -p aether-ebb --bin ebb
cargo build --release --locked --offline -j 1 -p aether-selvage --bin selvage --example selvage_measure
bin=target/release/selvage
"$bin" --help
for rig in whorl paths divider twist aligned free moving twin
do
    "$bin" ports "$rig" plus level
done
"$bin" ports damped plus level 0 0.7853981633974483 0
```

`ports` connects two separate work shafts at price 1. `plus` and `minus` reverse the earlier stroke. The later field is level or reversed halfway. `closed` and `clipped` omit that field. `crossed` supplies a different test from rest. Optional arguments give report cost, both absolute initial angles in radians, inquiry amplitude and witness radius. Positive-cost report guides require a stationary base. Each run starts from birth. A mark registers the **first** full stroke on each shaft. `open` leaves a first stroke undecided at the cut.

## Send six positions

```sh
"$bin" film moving 0.25 0.713 1 0 1024 16 | "$bin" infer
"$bin" film twin 0.25 0.713 1 0 1024 16 | "$bin" infer
"$bin" replay 0.25 1024 16 | "$bin" infer
```

The six fields are X_B in two components, X_C in two components, α and β. No velocities or dates cross the pipe. The reader assumes equal intervals and a flat launch. The first two runs send the same oblique pulse to different materials. The third composes new light offline for a different stationary apparatus. It imitates the first movie. The target speed 0.25 is an argument to the laboratory only.

## Add the extensions and take away the cadence

```sh
out="$(mktemp -d)"
"$bin" curve moving 0.25 motion 1024 16 0.36 1 > "$out/positions"
"$bin" recoil < "$out/positions"
"$bin" overlap < "$out/positions"
"$bin" curve closed 0.25 gaps 1024 16 1 1 16 | "$bin" recoil
"$bin" curve level 0.25 gaps 1024 16 1 1 16 | "$bin" recoil
"$bin" curve replay 0.25 motion 1024 16 1 1 | "$bin" ruler 1.1 0.002 | "$bin" overlap
```

The same eight-column file yields about −0.25 from recoil alone and +0.25 with the illuminated part included. `motion` saves a frame when the first six positions have changed enough. `gaps` skips varying numbers of samples. The final two columns are extensions scaled by the two supplied factors. Both readers can decline. The last line changes the spacing of the B marks at one fixed extension. This stationary replay passes at about +0.02413.

## Pay for the result

```sh
"$bin" drag free plus level 0.03125
"$bin" drag free minus reversed 0.03125
"$bin" drag free plus reversed 0.0625
"$bin" wire free plus level 0.03125 | target/release/ebb standby 1
"$bin" wire free plus reversed 0.03125 | target/release/ebb standby 1
```

`drag` replaces the separate shafts with two resistances on one motion. Their common speed scale is 1/8. Each full stroke costs 3/4 in mechanical work plus the optical report. The last two commands send an anonymous W at each paid arrival and a single laboratory T at age 60. The Ebb process prints original then wait, and copy then duplicate. No decision returns to the contact.

## Verify the archive

```sh
cargo fmt -p aether-selvage -- --check
cargo test --release --offline --locked -p aether-selvage -j 1 -- --test-threads=1
cargo clippy --release --offline --locked -p aether-selvage --all-targets -j 1 -- -D warnings
sample=target/release/examples/selvage_measure
for t in runs trace twins map brake eyes refine meters witness transfer delivery velocity imitation poses later arcs rulers coast old overlap
do
    "$sample" "$t" > "$out/$t.csv" || exit 1
done
"$sample" native > "$out/native.csv"
cmp "$out/native.csv" "$out/delivery.csv"
rustc --edition 2021 -O -D warnings -C overflow-checks=yes tools/check_selvage.rs -o "$out/check"
"$out/check" "$out"
rustc --edition 2021 -O -D warnings -C overflow-checks=yes tools/selvage_audit.rs -o "$out/audit"
"$out/audit"
rustc --edition 2021 -D warnings tools/selvage_room.rs -o "$out/room"
"$out/room"
```

The [comparison](../../tools/check_selvage.rs) checks 4,673 rows across 20 tables, including order, labels, missing values and numerical tolerances. It then checks energy, outcomes, receipts and selected inverse tests against the new records. The native comparison launches both binaries with empty environments. The [room tool](../../tools/selvage_room.rs) checks 19 embedded tables against the archive. The refinement table is a separate download. Use `--write` on the room tool only to refresh the embedded block after checking any changes to the data.

## Numerical checks

* The [source](../../research/aether-selvage/src/source.rs) samples the old Whorl preparation in 8n panels and each half of the inquiry in n/2. It carries the two full vectors into different flights. The free rotor has an analytic tail. For the exact closed preparation without a witness the proof of zero lever fixes the outgoing tail at zero. A numerical remainder at the pivot would invent a late release.
* The [main integrator](../../research/aether-selvage/src/solver.rs) uses fourth-order Runge–Kutta. It bisects to the earlier front in either launch coordinate and keeps each evaluation on the appropriate side. Ordinary work runs use n = 256 steps per unit and n/4 after the last two profile boundaries. An analytic tail can still be bright. The position cameras instead keep the requested time grid before dropping and rounding frames. Marks use linear interpolation between work samples.
* The [reserve](WIND.md#two-incoming-directions) includes unspent source work and the kinetic energy in the second instrument. An absent mark is final only if even this reserve at the retained fraction plus a 10⁻⁵ work margin leaves it short. A mark at the cut needs the same clearance. This is a numerical screen. The margin does not enclose all integration error. In two fixed-length crossed controls the nominal unit lands on the threshold. Both remain open.
* The [independent integration](../../tools/selvage_audit.rs) uses the analytic old stroke, evolves transverse coordinates in the laboratory for the inquiry, advances **output** positions and retarded labels with a fifth-order Dormand–Prince step and solves for launch rates by Newton iteration. It links neither solver nor Whorl. Across 20 worlds and eight paired loads the largest work-entry discrepancy was about 2.06 × 10⁻⁸ and the largest angle difference about 4.85 × 10⁻⁷ radians. All compared decisions agreed. It does not certify the inverse readers.
* Derivatives of rounded positions are particularly sensitive to the platform, the cut and the spacing. Keep mismatches, including differences in rejection. A reader with no admissible estimate has learned no speed. Counts are over deliberately selected settings. The strength, loads, sampling tests and prices were explored during the construction.

## Reading the tables

| Record | Rows | Meaning |
| --- | ---: | --- |
| [runs](runs.csv) | 44 | Release the lengths and bearings separately and together. Work integrates from birth. |
| [trace](trace.csv) | 3,366 | Eighteen histories. A and B and the fast and slow pair describe alternative partitions of the same work. |
| [twins](twins.csv) | 21 | Seven translating or stationary mountings with three drives. Signed support work is included. |
| [map](map.csv) | 68 | Seventeen initial twists per setup. A, B and the cross term generate the full α sweep. |
| [brake](brake.csv) | 44 | Bearing losses on a straight start. The fastest finish and largest B work occur at different settings. |
| [eyes](eyes.csv) | 240 | Mirror, compensated input rotation and input rotation alone. Compare powers, signed velocities and returns separately. |
| [refine](refine.csv) | 21 | Seven preparations at n = 128, 256, 512. Angles are unwrapped. |
| [meters](meters.csv) | 52 | Local and optical work, receiver heat, and the first local and remote marks. |
| [witness](witness.csv) | 30 | Change the inquiry amplitude or attach a witness to the earlier rotor. |
| [transfer](transfer.csv) | 68 | Vary the speed scale of the joint resistances. Read paths at fixed work and work at fixed path length. |
| [delivery](delivery.csv) | 12 | Four sources by three prices for a report. `local` remains hidden from Ebb. |
| [velocity](velocity.csv) | 118 | Six-position reading, source shape, precision and speed controls. |
| [imitation](imitation.csv) | 24 | Six moving targets, each with a stationary source replay at four resolutions. |
| [poses](poses.csv) | 161 | Display samples of one such pair. The inverse reads the full record. |
| [later](later.csv) | 6 | Follow two undecided slow jobs farther at three resolutions. |
| [arcs](arcs.csv) | 138 | Eight-position fits with no dates. `residual` withholds the velocity. |
| [rulers](rulers.csv) | 22 | Change either or both fixed scales, then add an equal-dose calibration. |
| [coast](coast.csv) | 24 | Compare return fields in the guide and at the moving launch supports over one unit. |
| [old](old.csv) | 105 | Fit the undated Whorl records up to age 16 with three shutters. |
| [overlap](overlap.csv) | 109 | Combine dark and illuminated tangents with constant and nonuniform marks. A rejected median is a diagnostic. |

`NA` means an event or estimate was unavailable at this cut. See each outcome column before interpreting a missing time. The audit can use supplied ages, material constants and energy still in flight. A listener on the wire has none of them.
