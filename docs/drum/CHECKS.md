# What was checked

[Drum](README.md#reproduction) · [Tables](TABLES.md) · [Physics](MEDIUM.md) · [Numerical and physical assertions](../../tools/drum_claims.rs)

## Three kinds of agreement

* **Bits.** For field comparisons use binary64 bit patterns at every named sample. For a sparse outgoing movie include the step and position of each nonzero value. A missing site means zero. The comparison does not extend to the laboratory state or the source. A printed decimal match cannot replace a bit comparison.
* **A reading.** The two energy bins, the two positions and the displayed gap and shift are three different observations. Comparisons of the first two numeric positions in a process use their round-trip text representation. `display=rounded` refers to the final six-decimal display.
* **A numerical estimate.** A characteristic calculation, quadrature and nonlinear time evolution have different discretizations. The tolerances in this record are regression checks chosen for these experiments. They give no statistical confidence or rigorous enclosure of a continuum solution.

## Payment and conservation

On entering a section, [the laboratory](../../research/aether-drum/src/lab.rs) records any existing motion. Let $I,O$ be total incident and escaped light so far, $W$ paid work, and $(H,P)$ the contents of both skins **and the light still turning**. For a common positive normal compute the absolute residuals

$$
|H-H_0+O+W-I|,\qquad |P-P_0-(I+O)/c|.
$$

The incident source separately pays for its recoil. It has already left the dynamical section. In a comparison of opposite normals the second identity sums the signed inputs and outputs. The laboratory rejects numbers that are not finite, pending illumination and cuts through an unfinished turn. A cut can include work in an open episode. The counter excludes that episode until it closes.

The field identity, six-unit budget, strip witnesses, binned maps and ring comparisons request checks on each step. Order, shape, general strip, retry and probe sweeps use final checks on each segment. [The independent free-skin audit](../../research/aether-drum/examples/drum_normal.rs) checks every active step, including depth, and skips free propagation in travelling coordinates. The two-word calculation checks after each of its two passages.

| Family | Largest saved absolute energy residual | Largest saved absolute momentum residual |
| --- | ---: | ---: |
| Standard Drum rows with balance columns | $1.24\times10^{-16}$ or less | $4.17\times10^{-17}$ or less |
| Reversed-normal study, including same-side controls | $6.41\times10^{-15}$ or less | $1.31\times10^{-15}$ or less |
| Two-word passages | $1.13\times10^{-31}$ or less | $1.62\times10^{-32}$ or less |
| Original Bellows controls | $1.17\times10^{-12}$ or less | $1.36\times10^{-20}$ or less |

These numbers measure closure at the stated samples. They cannot establish the correctness of a force law.

## Different calculations

1. [A prescribed speed](../../research/aether-drum/src/contact.rs) gives a closed expression for the outgoing energy and momentum. The contact tests also put four depths and both skins under the same load. [Field tests](../../research/aether-drum/tests/field.rs), [strip tests](../../research/aether-drum/tests/belt.rs) and [wire tests](../../research/aether-drum/tests/wires.rs) exercise the apparatus and clients.
2. [The weak integral](../../research/aether-drum/examples/drum_acoustic.rs) checks its midpoint integration against analytic expressions at quarter-unit offsets. [The sampled projection](../../research/aether-drum/examples/drum_characteristics.rs) works directly with normalized weights. Both predict the order window without nonlinear contact.
3. The free-skin audit uses energy cells, a bracketed impulse solve and retardation on fixed characteristic indices. The main solver transports signed amplitudes, iterates the common midpoint speed and shifts each skin. The maximum difference on the **same-side** control in either output, skin energy or momentum is $4.78\times10^{-15}$ or less. The two calculations share the input sampler. Changing the normal on the right is an additional experiment in the audit.
4. [The two-word program](../../research/aether-drum/examples/drum_precision.rs) specializes to the antipodes. Unfold both compact profiles on an array of length $5n/4-2$. At a given local time, the two sites index the very same travelling components. Carry a high and a low word through sums, products, division corrections, the contact and both passages. The initial binary64 intensities and turn samples remain fixed. The low word improves the computation after this preparation. For context on the technique see [Popescu on double-word arithmetic](https://jncf2017.lip6.fr/program/abs-popescu.pdf). No error bound from that work is claimed for this program.
5. [The pressure projection](../../research/aether-drum/examples/drum_quartic.rs) solves no moving contact. It integrates the weak second-order pressure and the retarded cost of each optical cell. Its mesh is independent of the dynamical mesh. The [three-copy calculation](CORRECTION.md) came after the measured ranking. It is a check on the explanation.

Across 30 aligned equal-dose comparisons, the relative differences between the free-skin and two-word calculations are at most $1.07\times10^{-10}$ for energy and $4.81\times10^{-11}$ for momentum. At $n=256$, cosine turn and $E=2^{-14}$ the binary64 ledger residual reaches $4.10\times10^{-19}$. The measured $K$ is only $4.15\times10^{-21}$. It is a sum of squared amplitudes, computed independently of that ledger. In the two-word passage the energy residual is $1.81\times10^{-35}$ or less.

A different hazard arises in the nominal `matched` binary64 trials. They use a new spot derived from the rounded first output of the main solver. A tiny error in $A-b$ can dominate $K$ in $cP=K+2(A-b)$. Use [the two-word copies](shapes.csv) for this comparison. They retain the mismatch as a separate observable before rounding the displayed totals. Over all 90 matched rows the largest absolute mismatch is below $1.27\times10^{-31}$ and the largest $|8P/K-1|$ is below $3.31\times10^{-14}$.

## The one-step disagreement

The main archive was produced by stripped, single-worker Rust 1.89.0 executables for Linux x86-64 musl on an offline Kaggle CPU. The native comparison used Rust 1.89.0 on Apple silicon. No package installation is required by the measurements. All 30 primary tables ran in the Linux environment. The reference executables used a single code generation unit with overflow checks enabled. Both options are also available through `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1` and `CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true` for the native release build. The native replay covered the 22 short tables. The eight extended tables were kept off the local machine for computation.

In `shorter` at 128 sites per unit, the long ring receives a copy after four units of extra flight. Its comparator has circumference 10. [Linux](alias.csv) has 900 equal local steps. [The native table](native/alias.csv) has 899. Both give a maximum mechanical difference of about $4.64608\times10^{-11}$ through the second closure. Both reject equality of the two marks. The comparison isolates a discrete effect. It does not identify the library operation responsible. All four `main` rows keep both marks and the entire local prefix on both builds.

## Rechecking the claims

Follow [the commands](README.md#reproduction) from a fresh directory for output. The [verifier](../../tools/check_drum.rs) checks the header, row count, field count, ordering, categorical outcomes and discrete events. It rejects empty and non-finite cells. It permits small numerical differences in measured quantities. For example, a nonzero $K$ is compared with a relative tolerance of $2\times10^{-8}$ down to a scale of $10^{-28}$. The alternative native alias record is accepted only as a whole. The first unequal step has no tolerance.

The two standalone verifier tests exercise truncated rows, invalid numbers, altered events and the loss of a small signal. The second pass checks both the reference and fresh records for the physical relations, including the characteristic support, detector ties, totals, retry decision, dark intervals, scaling, bounds and copy order. The short check uses 10,196 rows. The extended check includes the other 2,076 and tests the six fine-grid copy coefficients against independent integrals. The [room builder](../../tools/drum_room.rs) separately compares 9,655 selected rows from 16 tables against the embedded replay. It stores shortest round-trip numbers for those selected cells. The canvas draws measurements and the specified preparations. JavaScript never reruns the dynamical law.
