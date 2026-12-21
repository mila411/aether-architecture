# Foam · A receiver for one encounter

[Open the room](index.html) · [Research note](../notes/ETHER_FOAM.md) · [Field equations](FIELD.md) · [First protocol](PROTOCOL.md) · [Two actions](OPERATION.md) · [Processes](PROCESS.md)

**Start with [Nine sites](index.html#remnants).** Keep only the centre of a dispersing wave. The next flash cannot pay for work. Keep everything except the centre. It still cannot pay. Keep the centre and either neighbour. One unit mass leaves. Reverse signs instead of removing motion to try all 512 patterns with the same initial energy.

In [Two pasts](index.html#histories) choose *Motion alone*. This time the arriving light is the first light in the world. The new receiver gives the response of a second encounter. In [After exit](index.html#survivor) compare *Pair · both paid* and *Pair · stronger, unpaid*. The same new job can follow two earlier jobs or none.

Foam is Construction 10. The Rust sheet has no receiver register. Only two travelling amplitudes per site persist. The optical law, available unit masses and costs are supplied everywhere. A “job” is the export of a unit mass with the declared kinetic energy. There are no workflow requests, shared clock readings inside the local law or network acknowledgements. A common integration step still belongs to the laboratory.

## Run the material

From the repository root on stable Rust, with the research workspace on disk, run the following. The only direct dependency is the local [Shoal crate](../../research/aether-shoal/src/lib.rs). No package download, notebook, graphics library or network service is needed.

```sh
cargo build --release --locked --offline -p aether-foam -j 1 --bin foam --example breakers
target/release/foam demo
cargo test --locked --offline -p aether-foam -j 1 -- --test-threads=1
```

### Send your own light

`foam [emit] line|ring SIZE odd|one|two|lost` starts a cold sheet. Choose 3 to 4096 sites numbered from 0. Each input line supplies one simultaneous front. Write `.` for darkness or one or more `site amplitude connected` triples separated by spaces. Use each site at most once per line. A negative amplitude illuminates the back. Magnitudes must be finite and at most 64. Set `connected` to 0 or 1. Unspecified sites have no lamp input and retain the standard connected load **for that step**. Each line is independent of earlier lamp and load settings. End of input stops the experiment.

| Setting | Load | W | Return fraction |
| --- | --- | ---: | ---: |
| `odd` | Odd mode | 1/64 | 0 |
| `one` | Both modes | 1/8 | 1 |
| `two` | Both modes | 9/64 | 1 |
| `lost` | Both modes | 1/8 | 0 |

Without `emit` each output row gives incident energy, free emitted energy, work, recoil, remaining motion and any `site=(vx,vy)` ejecta in site order. The emission column excludes reflection. With `emit` the stream contains **only two velocity components for each departing mass**, one pair per line. It contains no site, step, action identifier, count or empty row. The driver still supplies simultaneous fronts.

Try an earlier flash, seven dark steps and a new flash.

```sh
printf '%s\n' '19 4 1' . . . . . . . '35 4 1' | target/release/foam emit line 64 odd
```

One mass leaves with velocity approximately (0, 0.176777). Replace 35 with 19 and there is no output. Try a single flash on a ring.

```sh
printf '%s\n' '8 4 1' . . . . . . . . | target/release/foam emit ring 32 one
```

Two masses leave with velocity approximately (0.5, 0). Switch to `lost` and only one leaves. Finally, let two jobs launch from opposite faces. For two connected loads there are three masses. The last has velocity approximately (0, −0.530330).

```sh
printf '%s\n' '16 4 1 48 -4 1' . . . . . . . . | target/release/foam emit line 64 two
```

Disconnect one lamp by changing its 1 to 0. Then compare the same preparation at `one` and `two`. Both lamps must still flash. The price changes. [The predicted operation](OPERATION.md) describes the scope of this comparison.

## Reproduce all 15 tables

[Recorded source](https://github.com/mila411/aether-architecture/tree/421ac275fb732189c93e13f58debae8905f1c05e/research/aether-foam) · [Trial driver](../../research/aether-foam/examples/breakers.rs) · [Comparison tool](../../tools/check_foam.rs) · [Room projection](../../tools/foam_room.rs)

The archive was recorded with rustc 1.89.0 on aarch64-apple-darwin. Run the build above, then use an empty scratch directory. The final table launches local child processes over anonymous pipes. The `local` control applies the same interventions to in-process strips.

```sh
set -eu
out="$(mktemp -d)"
for name in pulses ring histories timing meeting margins \
    engines gain inquiry shoal atlas lattice fragments background
do
    target/release/examples/breakers "$name" > "$out/$name.csv"
done
target/release/foam processes > "$out/processes.csv"
target/release/foam local > "$out/inline"
cmp "$out/processes.csv" "$out/inline"
rustc --edition 2021 -O -D warnings tools/check_foam.rs -o "$out/check"
"$out/check" "$out"
rustc --edition 2021 -D warnings tools/foam_room.rs -o "$out/room"
"$out/room" --check
```

The checker first requires byte equality of 31,816 data rows, then tests selected physical relations without importing Foam. These include the optical conversion and interior transport in the spatial records, the energy account, extinction, all fragment masks, both prices, query interventions and late workers. `"$out/check" --relations "$out"` omits byte comparison for diagnosis. It still tests the recorded outcomes, including exact equality flags in the pair experiment. It cannot certify a reproduction. Some identities are sensitive to floating-point arithmetic. The page embeds selected columns. The room tool without `--check` writes a rebuilt page to standard output. Redirect it to a new file first.

## Read the measurements

All tables are headered, dimensionless CSV. The first encounter is `t=0`. The incoming mechanical state is sampled before pressure, `active` after pressure, and `energy` after transport. A step with no illumination can still radiate and eject masses. `gap` counts preceding contacts with zero receivers across the whole present sheet unless a row summarises an event named below. Optical amplitudes are signed. `offer` is energy. `work` is an expenditure and `recoil` is already included in the continuing motion. Never add recoil to the spent ledger.

| Record | What it measures |
| --- | --- |
| [pulses](pulses.csv) | Seven schedules through 40. `site` is the instrumented location. `new` counts sites radiating for the first time. `earlier` refers to that location. `effects` counts all jobs at the step. `first,last` are meaningful only if `active` is positive. |
| [histories](histories.csv) | Test encounter with totals through 16 more steps. `previous` counts earlier illuminated steps, `receptions` the radiating ones at the lamp, `starts` groups uninterrupted illumination across the sheet. `other` counts all jobs outside the exact test event, including earlier jobs. A negative `removed` is a mechanical donation. See [schedules and fits](../../research/aether-foam/examples/breakers/arrival.rs). |
| [timing](timing.csv) | Five stride and spreading combinations. Test site is 160 + stride × t + offset. `other` includes off-target work through 16 subsequent steps. |
| [background](background.csv) | From 0 through 24, include or omit each lamp independently. `size` is the initial Euclidean norm of the travelling pair at every site for `drift,common,opposed` or the continuous illumination amplitude away from the two lamp events for `leak`. `dark_input,inactive,quietest,weakest` are total incident energy, zero-receiver steps, minimum active sites and minimum emitted energy over steps 1–7. `prior` concerns the test site. |
| [fragments](fragments.csv) | Bit 0 selects +4 and bit 8 selects +12 at 4. A clear bit deletes or reverses that site's right component. `before,after` are total mechanical energies at the cut. `kept` counts set bits. `heat` and the balance start after the cut. The test is at 8 and the run ends at 24. |
| [ring](ring.csv) | Per-contact ledger to 80. `idle` never pays. `lost` dumps all surplus. `return` feeds the excess back. `open` runs a line. `at` marks the maximum if positive. The measured site is the antipode or +16. |
| [engines](engines.csv) | Through 96 with 23 circumferences, four spreading values, two prices and three launch conditions. `idle` disconnects only the launch. `dump` changes restitution only at launch. Subsequent loads use `continued`. `formed,gap` describe first radiation after 0. `first,site,later,peak` exclude the launch. `bound` dates the sufficient post-step energy bound. Missing dates are −1. |
| [gain](gain.csv) | Same columns, 257 fractions of launch surplus returned. The probe site is measured at 8 with zero input. |
| [inquiry](inquiry.csv) | Same columns, 161 amplitudes on two geometries after five launches. `paid` refers to the launch and `reply` to the test payment. `prior_jobs` precedes the test. `earlier` is whether the probe site has radiated before. `count` includes all work through 96. |
| [meeting](meeting.csv) | The 32 predicted trials. Insert both lamps at 144 and 176. `left,right` are connections. `a,b` are signed amplitudes. `first,second` count the two launch jobs, `repeat` counts other jobs at the lamps, `extra` counts every job elsewhere. `at,site,x,y,gap` describe the first extra job. A missing job has `at=site=−1`. `peak` excludes the lamp sites. `earliest_bound` follows the final input, with −1 for no certificate by 96. |
| [margins](margins.csv) | Single changes of spacing, right delay, first or both amplitudes, and restitution. Both lamps face forwards. |
| [lattice](lattice.csv) | Same geometry with crossed changes at cost 9/64. Spreading is 0, 1/16, 1/8 and 1/4 for `sharp,narrow,standard,broad`. The left site is 160 − floor(distance/2). The right site is that site plus the distance. |
| [shoal](shoal.csv) | Shoal through 52 followed by 24 dark input steps. `image` passes the far-side vertical field pointwise. `focus` and `travel` concentrate the selected energy at 160 or 160 + 2t. The ideal concentrator is external. `starts` comes from Shoal's disconnected audit counter. |
| [atlas](atlas.csv) | Eleven preparations, every step through 20. The line is cropped to −44 through +52. Ring coordinates put the original drive at −16 and the antipode at 0. Here `x` is a site. In meeting trials it is a velocity component. |
| [processes](processes.csv) | 95 schedules through 24. See [worker geometry](PROCESS.md). `join` and `stop` are applied before those contacts. 25 means the sources stay through the window. `source_total` counts jobs on outer strips, `total` those in the receiving strip. `hit` is one site. `discard` is cumulative. `same_intact` compares the recipient with the same preparation and no interruptions. All other equality and maximum-difference fields compare with a paid launch under the same schedule. `all_equal` covers the whole post-step field. A missing recipient gives −1 for its comparisons. |

The spatial and process views always show measurements from the Rust trials. The operator of the experiment can inspect every region and the time step. The material has no such interface.
