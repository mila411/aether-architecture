# Checking one launch

[Coil](README.md) · [Units and tables](TABLES.md) · [Archive verifier](../../tools/check_coil.rs) · [Second dark integrator](../../tools/coil_dark.rs)

## Check the stored measurements

From the repository root, with Rust and Cargo installed, run the following commands in one shell. They write build output and new data to a fresh directory. They need no additional Rust packages. The tests use [Drum](../../research/aether-drum/) from this workspace as a control.

```sh
set -eu
work=$(mktemp -d)
export CARGO_TARGET_DIR="$work/target"
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1
export CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true
cargo test --release --offline --locked -j 1 -p aether-coil --all-targets -- --test-threads=1
rustc --edition 2021 --test tools/check_coil.rs -o "$work/check-tests"
"$work/check-tests" --test-threads=1
rustc --edition 2021 -O -C overflow-checks=yes tools/check_coil.rs -o "$work/check"
"$work/check"
rustc --edition 2021 -O -C overflow-checks=yes tools/coil_room.rs -o "$work/room"
"$work/room"
```

The first verifier checks all 30 headers, counts, finite numeric cells and selected claims in 16,552 rows. It verifies exact equality where required and imposes scales on approximate comparisons. For the terminal tests it reconstructs the four travelling fields from hexadecimal bits, checks the [integer enclosures](TAIL.md) and continues the dark ring by independently addressing the places of departure of the waves. The archive gives 706 checked circuits. The [room checker](../../tools/coil_room.rs) rebuilds the embedded selection of 2,925 records from 13 tables in memory. Its optional `--write` refreshes that block in [the room](index.html) after review. The room plays measurements. It never solves for a new contact.

The checker deliberately tests a claim separately from exact reproduction. In disposable copies, changing a bit at site 17 of the $n=32,t=512$ section, changing a payment below $10^{-20}$ by one part in a thousand, changing the quiet margin, and giving the long road a short reading each failed the claim checks. Other data can still pass those checks. Compare the complete files for a replication.

## Recompute all thirty tables

The fine studies take several minutes on a single CPU. Use a suitable worker. Keep the shell variables above. `--fine` and `--refine` are separate runs. The writers for groups of tables require new directories. The two integral streams use redirection into a new directory.

```sh
cargo build --release --offline --locked -j 1 -p aether-coil --bins --examples
r="$CARGO_TARGET_DIR/release"
e="$r/examples"
mkdir "$work/fresh"
"$e/coil_projection" --fine > "$work/fresh/material.csv"
"$e/coil_projection" --fine --free > "$work/fresh/moving.csv"
"$e/coil_echo" "$work/echo" --fine
"$e/coil_echo" "$work/refine" --refine
"$e/coil_measure" "$work/measure" --fine
"$e/coil_orbit" "$work/orbit" --fine
"$e/coil_tail" "$work/tail" --fine
"$e/coil_bounds" "$work/bounds" --fine
"$r/coil" clients "$work/observers"
for part in echo refine measure orbit tail bounds observers
do
    cp "$work/$part/"*.csv "$work/fresh/"
done
"$work/check" "$work/fresh"
```

The last command requires **byte equality** with all stored CSVs, including row order, precision and line endings. To diagnose another platform use `"$work/check" --claims "$work/fresh"`. A passing claim check does not imply byte equality. The structural checks, late cycle tests and count assertions can also fail on another build. Retain such a run separately.

## What is being compared?

* [Motion tests](../../research/aether-coil/tests/motion.rs) compare both elastic characteristics after one face with Drum, change a flight by one cell, check simultaneous in-flight balances and let an interrupted path continue in darkness.
* [The quadrature](../../research/aether-coil/examples/coil_projection.rs) has neither the lattice integrator nor data from the dynamical sweep. The [mass fit](../../research/aether-coil/examples/coil_echo.rs) withholds mass 16. The fine sign study was added after inspecting the disagreement. Its last two points support a finite-resolution explanation. Extrapolation is a separate inference.
* [Process tests](../../research/aether-coil/tests/readers.rs) pipe the bytes to the restricted readers. The full client study checks each of the 30 process answers against the laboratory, including the absence of an answer. The light and work pipes are alternatives. The client instrumentation is external.
* [Terminal tests](../../research/aether-coil/examples/coil_tail.rs) start the real and floating continuations from the same binary values. The two arithmetic models have separate conclusions. Conserving total energy to a few ulps cannot by itself certify each debit.

## Through a turn

The [accounting code](../../research/aether-coil/src/lab.rs) adds escaped and collected energy and momentum to the interior, and work to the energy. Initial light already carries $E/c$ along the axis. The opposite momentum of the launch block can be included once, at the separate source price. At fixed supports the impulse is retained by the supports for zero work.

For each horizontal direction $i$ let $H_i$ be the energy currently in the span from bend $i$ and any energy collected there. Let $U$ be the sum of all energies launched across the span so far in both directions. Let $P_i$ and $B_i$ denote the horizontal components of guide momentum and optical momentum still turning there. The following two equations apply at arbitrary cuts, even during a turn.

$$
c(P_0+B_0)=-U+H_1,\qquad c(P_1+B_1)=U-H_0 .
$$

The span also has to equal $8+s_1-s_0$ from the two displacements. The displayed [balance runs](budgets.csv) check every step. Their largest absolute energy and momentum component errors were $1.12\times10^{-16}$ and $1.95\times10^{-16}$ or less. Across the [longer sampled cuts](duration.csv) the corresponding maxima were below $4.86\times10^{-15}$ and $3.31\times10^{-14}$. These checks test the implementation of a chosen law. They cannot establish that law in nature.

## Reference build

The reference executables were built from public Rust sources with rustc 1.89.0, targeting `x86_64-unknown-linux-musl`. The compiler settings were `-O -C panic=abort -C strip=symbols -C codegen-units=1 -C overflow-checks=yes` with path remapping. All numerical sweeps ran sequentially in CPU jobs on Kaggle with external networking disabled. Every group ran twice with identical table bytes. The executable digests were rechecked against the final source revision [4172190](https://github.com/mila411/aether-architecture/commit/41721907c5e3a00bda8de76129c999619d32afc2). Changed executables ran again. The later independent replay is a verification tool. It changes no measurement.

SHA-256 of the seven executables used for the final comparison follows. Compiler paths, platform and build method can affect these identifiers.

```text
421e5850215b7dc39c4bc25a4384cb72ccae527a3ac000f194d567aaeb9a25a7  coil_projection
e4b5477882c3b35f66c24cb1e116c0e65bb71abb7c2e4e6bb89d8d7e8255a331  coil_echo
ebcd52aa4595f80d1e9ed07da903ad37651f871d50fed0fcba1ac0517f01d9ed  coil_orbit
3e851c47e125c712fc54e444792c2edf3578f0f4b9c0239aa04c87cbcbe94f1b  coil_measure
12c65514b43220ab8028929567db1adb0b6ca03234714c05b58ed5f0b57b7462  coil_tail
bae856cebd6c0cd9d21d365d20b4fd371d6c2f8cc590d44e1772ab897cbdb7ab  coil_bounds
43bcdeae4c35bbadad540af5728afe58be779eb9ef446367849d2f01fed22253  coil
```

On Apple silicon with the same Rust release, all 30 client rows agreed in all columns except `work` and `escaped`. The largest differences were $1.74\times10^{-18}$ and $2.78\times10^{-17}$ or less. The independently sampled $n=24,\gamma=4$ profile had ten unequal reflected cells on this machine and nine in [the archive](symmetry.csv). Both had zero with paired samples. The short native checks do not establish that the two platforms have the same late recurrence.
