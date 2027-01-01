# Reproduce Purl

[Construction 49](README.md) · [Data dictionary](TABLES.md) · [Material](MODEL.md) · [Room](index.html)

Run from the repository root with Rust 1.89.0, edition 2021. The only dependency of `aether-purl` is the local `aether-loom` crate. Both use the standard library and forbid unsafe code. Purl extends the accepted lower temperature in Loom's existing draw from 10⁻⁶ to 2⁻²⁴. No earlier table or equation changes. Neither the reader nor the experiments require a service, account, GPU or network connection.

## One fresh process per observation

~~~sh
cargo build --release --offline --locked -j 1 -p aether-purl --bin purl --examples
bin="${CARGO_TARGET_DIR:-target}/release"
lab=$(mktemp -d)
for h in return twin replay restart first other
do
  "$bin/examples/purl_present" "$h" > "$lab/$h" || exit 1
  "$bin/purl" < "$lab/$h" || exit 1
done
cmp "$lab/return" "$lab/twin"
cmp "$lab/return" "$lab/restart"
~~~

[What the six histories mean](README.md#give-one-instant-to-a-new-process). `twin` emits the prescribed endpoint. `replay` emits the separately integrated state. Only the laboratory chooses the release and instant. The process receiving it reads one triple, rejects missing, nonfinite, out-of-range or additional fields and exits.

## Archive, dynamics and room

~~~sh
cargo fmt --check -p aether-loom -p aether-purl
cargo clippy --release --offline --locked --all-targets -j 1 -p aether-purl -p aether-loom -- -D warnings
cargo test --release --offline --locked --all-targets -j 1 -p aether-purl -p aether-loom -- --test-threads=1
rustc --edition 2021 -D warnings -O tools/check_purl.rs -o "$lab/check"
rustc --edition 2021 -D warnings --test tools/check_purl.rs -o "$lab/tests"
"$lab/tests" --test-threads=1
"$lab/check"
rustc --edition 2021 -D warnings -O tools/purl_room.rs -o "$lab/room"
"$lab/room"
~~~

The [standalone checker](../../tools/check_purl.rs) reads 31,614 records in 23 files. Its fixed lengths and byte fingerprints catch changes to the archive. The [audit](../../tools/purl/audit.rs) reconstructs survey categories, paired comparisons, restart and reach claims, search ordering, reserved outcomes, local pressures and further checks. The [room tool](../../tools/purl_room.rs) compares the text embedded in the page with 12,729 selected records from twelve tables. Use `"$lab/room" --write` to regenerate that text. Charts are sampled summaries. They never supply the inputs of the mechanical runs.

## Regenerate outside the archive

The first block gives a short native check. Each example needs a new output directory. It has fixed seed ranges and never reads a CSV to evolve the motion.

~~~sh
for g in survey recoil twins lives turns reserved release restart distance session nearby
do
  "$bin/examples/purl_$g" "$lab/sample/$g" sample || exit 1
done
"$lab/check" --sample "$lab/sample"
~~~

Use a CPU runner for the larger populations. The examples are single-worker calculations. The long-ring example requests a larger stack.

~~~sh
for g in survey recoil twins lives turns reserved release restart distance session nearby
do
  "$bin/examples/purl_$g" "$lab/full/$g" || exit 1
done
"$lab/check" --full "$lab/full"
~~~

The archive used Linux x86-64 musl executables. The groups were repeated on free CPU runners in Colab or Kaggle. A fresh Kaggle CPU run of [all eleven groups together](https://github.com/mila411/aether-architecture/tree/e4092052f1938d0232562c31019a6cb863555353) matched the byte counts and SHA-256 digests of all 23 files. Both the sample and full comparisons passed. Subsequent checks of the same archive added an independent wave decomposition and the stricter same-site counts.

On Apple Silicon the native sample compared 4,548 rows. For generated output the checker requires identical discrete fields, row order, lengths and headings. The continuous tolerance is `5 × 10⁻⁹ (1 + |reference|)`, increased to `5 × 10⁻⁸ (1 + |reference|)` for the prepared boundary states. Selected force and confinement floors must also agree on the side of zero. Signed zero is allowed. Library and platform differences can alter a late event. Keep a disagreement for investigation.

## Independent integration

[The second solver](../../tools/purl/rk.rs) imports neither experiment crate. It reconstructs absolute displacements and ordinary velocities from saved starts, calculates pair forces with longitudinal mass 16, and finds the middle stationary point by bisection. It uses classical Runge–Kutta at 512 steps per unit.

* **Eight pasts.** For the four selected pairs, compare with the prescribed endpoint and recount the coarse and dense visits. The largest component discrepancy from the prescription was below 4.55 × 10⁻⁶. The earlier record on line 25 reappears.
* **Ten local visits.** Evolve each release through the disappearance of the new place. Compare the sign, force, order, impulse and work. The largest pressure difference against the archived 64-step reading was below 1.24 × 10⁻⁵. The eight paired windows compare impulses and works against the 512-step split calculation within 5 × 10⁻⁶. This also exposes the extra visit in the disturbed 514.
* **Twelve paths after disappearance.** Start from the archived 64-step forks in 18, 69, 80 and 306 and run three arms for 96 units. The reference split calculations at 512 instead start again from release. The opening steps and first confirmation steps through 48 match. For the second interval we test existence. The disconnected copy of 18 confirms at step 48,116 after the fork in this integration and 48,062 in the other. Agreement at the earlier deadline gives no guarantee of later dates.

## Two ways to follow the old wave

The primary solver [isolates a component](../../research/aether-purl/src/part.rs) by applying just one chord's actual increments to a separate linear wave. A second calculation uses the twelve independent trajectories above. For each, integrate the signed drive on the left support against sine and cosine up to opening with Simpson quadrature. The opposite support receives the negative drive. In spatial mode k the frequency is `2 sin(πk/16)`. The spatial weight is the difference of the two support phases. The sum of the squared modal amplitudes divided by 32 gives the emitted energy. Reconstruct the relative velocity at the later triple from these amplitudes.

The largest difference in emitted energy at opening was below 2.15 × 10⁻¹⁰. Over three selected windows of 17 samples the maximum discrepancy in old-wave shear, its force contribution or the full exchange force against the rounded [motion table](motion.csv) was below 7.1 × 10⁻⁸. The opposed signs persist. This tests the numerical accounting along a path. It does not make isolated source labels available inside the material.

## When the choices were made

1. [Initial test](https://github.com/mila411/aether-architecture/commit/6260c2c7c75c95f043314b4f54a24e3a6dcae7e9) and [fork specification](https://github.com/mila411/aether-architecture/commit/57134f709e93e0aa4f349a8c9871a4426a502191).
2. After the warm survey, [search design](https://github.com/mila411/aether-architecture/commit/4cb297256a6c4f84f21d15cdf305693083bc7a71). The [twelve choices](https://github.com/mila411/aether-architecture/commit/3e71356405979091ea207c718669dd27f42f2413) were fixed before the reserved inputs.
3. After inspecting the failures, [smaller perturbations](https://github.com/mila411/aether-architecture/commit/e4582b021b59134a1facd2b943ace662ff452041). The long-ring preparation, detailed local pairs, source comparisons and resolution checks are exploratory follow-ups. None is a blind frequency estimate.
