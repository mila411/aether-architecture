# One mark on the lamp

[The pad experiment](PAD_PLAN.md) · [Original settings](pad.csv) · [Selection](balance_fit.csv) · [Tests](balance.csv) · [Rust](../../research/aether-harp/examples/harp_balance.rs)

With 64 sites per unit, the lamp reported a compression at section 2006. With an entrance that always stays aligned, a second lamp connected to a receiver with no pad would give the same report at 2499. In the selected apparatus the guides drift out of reach. Both optical roads are empty by 2449. The second lamp stays below the mark.

## What the mark reads

One sheet of light starts the apparatus. Compare two copies with identical initial fields and mechanical parameters. In `live` an elastic pad at each receiver site stores energy only when the relative displacement $q_i$ exceeds a clearance $b$. In `slack` those pairs move freely. The operation is the first positive value of

$$
U_{\rm pad}=\frac{1}{n}\sum_i\frac{\mu\omega^2}{2}\max(q_i-b,0)^2.
$$

Until some pad compresses the two laws agree. The reaction on the skins can change the light that later returns through the bends. At the entrance of arm A the lamp takes a fraction of each return. The returning light changes the source momentum and spins two balanced rotors. Their spin magnitude $S$ starts at zero and can only increase or hold. The entire reading rule is **display TOUCH when $S\ge0.397442$**.

Let $D$ denote the launch energy of the light and $A$ the energy the lamp subsequently absorbs. Its axial momentum goes from $-D/8$ to $(A-D)/8$. In the sampled runs the returning light slows the recoil. The two unit rotors store the absorbed energy plus that drop in translational kinetic energy.

$$
S^2=A+\frac{D^2-(A-D)^2}{1024}.
$$

The [archive check](../../tools/harp/rotor.rs) sums the saved returning light and uses this equation to check the recorded spin. This also explains why changing the dose can defeat a single mark.

The reader has no clock, reference path, arrival count or receiver model. The laboratory checks the order of compression, changed skin impulse, changed absorbed light and changed spin. It counts a pass when only the live lamp crosses, at or after the spin difference, and both optical fields have emptied by time 48. Zero light stays zero under this law. The reader gets no end signal and silence alone gives it no verdict.

## Choosing the apparatus

The [first axial mark](pad.csv) of $-0.03016342$ separated the two copies on just one of eleven grids. At $n=64$ only the live lamp crossed. At the five coarser resolutions both did. At the five finer ones neither did. Changing the display alone would leave a problem. With the original settings, the free rotor at $n=32$ ended at 0.09328219, above the live rotor's 0.09325782 at $n=64$.

We kept the two arms of length 10, steering masses of 16, optical speed 8, source mass 8, illumination energy 0.25, reduced mass density $\mu=1$, pad clearance $b=0.04$ and entrance edge width 0.002. We used the original sampled footprint. Only $n=32,64$ entered selection.

| Candidates | Gear | Yield speed | Pad frequency $\omega$ | Tap fraction | Entrance clearance |
| --- | --- | --- | --- | --- | --- |
| Original | 1 | 0.125 | 1 | 0.01 | 0.22 |
| 192 combinations | 1, 2, 4, 8 | 0, 0.025, 0.05, 0.125 | 0.5, 1.5 | 0.05, 0.12, 0.25 | 0.145, 0.23 |
| 27 wider entrances | 2, 4, 8 | 0, 0.05, 0.125 | 1.5 | 0.05, 0.12, 0.25 | 0.33 |
| Selected, ID 132 | **4** | **0.025** | **1.5** | **0.25** | **0.23** |

This was an exploratory search following a two-grid pilot. Of the [220 candidates](balance_fit.csv), 210 showed the causal sequence and exhausted both roads on both grids. For each candidate let $F_n,P_n$ denote the final free and live spins. Reserve room for grid variation on each side.

$$
L=\max(F_{32},F_{64})+1.25|F_{32}-F_{64}|,\qquad
H=\min(P_{32},P_{64})-1.25|P_{32}-P_{64}|.
$$

Round the midpoint to six decimal places to get $m$. Select the eligible candidate maximizing $\min(m-L,H-m)$, breaking ties by lower ID. The multiplier 1.25 is a design choice. Thirty-seven scores were positive. The winner had $L=0.39735922$, $H=0.39752411$ and a score of $0.00008211$. We kept its mark fixed for every subsequent test.

## What survived the test

The [42 comparisons](balance.csv) use section numbers after each step. Divide by $n$ for time. Zero in an event column means the event was absent through the cut.

| Section at $n=64$ | First observation |
| --- | --- |
| 260 | Positive elastic energy in at least one pad |
| 495 | Skin impulses differ between copies |
| 541 | Total pad elastic energy returns to zero |
| 944 | Absorbed energy per plane and lamp spin differ |
| 2006 | Live rotor crosses the mark. Total pad elastic energy is zero at this section |
| 2449 | Both internal optical fields are empty |

The [record of compression](engagements.csv) shows three intervals before the lamp spoke. Total pad energy was positive on $[260,541)$, $[885,1063)$ and $[1336,1416)$. The first difference at the lamp arrived during the second interval. At section 2006 the [live receiver](rotor.csv) still held 0.00288865 in kinetic energy. The report identifies a past engagement in this pair of preparations. It cannot say which one, how many, or whether the pad is still compressed.

The receiver compressed again in darkness, on $[2556,2656)$ and from 2808 through the last recorded section, 3072. A zero in the release column means the pad remained engaged at the cut. Neither lamp changed again.

The test passed on both selection grids and all eight held out from selection, $n=24,48,56,72,96,128,192,256$. The smallest held-out margin was 0.00011342 on the free side at $n=24$. At $n=16$ the live lamp crossed at 502 and the free lamp at 503. The free rotor reached 0.39749735. One extra section defeated the reading.

| Independent change at $n=64$ | Result with the same mark |
| --- | --- |
| Dose or tap changed by $\pm0.01\%$, or tap alone by $\pm0.1\%$ | All six single changes passed |
| Dose changed by $-0.1\%$ or $+0.1\%$ | Both silent at the lower dose. Only the live lamp crossed at the higher dose |
| Dose or tap changed by $\pm1\%$ or $\pm5\%$ | Both silent for decreases. Both crossed for increases |
| Entrance clearance 0.22 or 0.24, gear 3.6 or 4.4, pad clearance 0.036 or 0.044 | All six single changes passed |
| Full absorption | Both crossed at 450, before the skin reactions differed at 495 |
| Sealed tap or entrance clearance 0.012 | Compression occurred. Both lamps stayed below the mark |
| Gear zero | No compression and no report |

At $n=24$ increasing the dose by 0.1% tripped both lamps. At $n=128$ the same increase passed. The opposite change passed at 24 and missed at 128. The eight grid successes describe a particular illumination. They give no grid-independent tolerance for an unknown input.

## Try the two lamps

From the repository root with the default Cargo target directory, run each pipe separately.

~~~sh
cargo build --release --offline --locked -j 1 -p aether-harp --bin harp
target/release/harp spin live 48 64 | target/release/harp trip
target/release/harp spin slack 48 64 | target/release/harp trip
target/release/harp spin live 48 16 | target/release/harp trip
target/release/harp spin slack 48 16 | target/release/harp trip
~~~

At 64 expect `TOUCH` from the first pipe and silence from the second. At 16 both print `TOUCH`. To reproduce the selection and tests, run `cargo run --release --offline --locked -j 1 -p aether-harp --example harp_balance -- NEW_DIRECTORY` with a fresh output directory.
