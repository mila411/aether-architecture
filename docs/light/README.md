# Light in a stationary medium

[Open the lab](index.html) · [Optics and derivations](../notes/LIGHT.md) · [Generator](../../research/aether-optics/src/bin/light_lab/main.rs)

Read the numerical traces next to the pictures. The moving picture in the page is compact. The readouts and CSVs come from the computed fields. The page works offline.

| Experiment | What varies | A check to try |
| --- | --- | --- |
| [Glare](glare.csv) | Amplitude, polarization and observation gate | At ratio 10 and tick 576 in the orthogonal run, the unfiltered receiver and bright-only control both clip at 4. The polarizer still reads 1. |
| [Crossing](crossing.csv) | Two counterpropagating pulses | At tick 360 the central electric field vanishes while the other scaled component is 2. The sum of energy over cells is about 54. |
| [Slits](screen.csv) | One aperture, two in phase or two opposed | On the axis at 32 cells per wavelength the intensities are about 0.024789, 0.099157 and 0. |
| [Hits](detections.csv) | Discrete samples of those intensities | Compare 32,768 inverse-distribution samples using a common random variate across the three columns. This detector adds a rule for counting. |
| [Motion](drift.csv) | Velocity and optional change to the parallel arm | Compare round trips in units of the original arm length divided by wave speed. Contraction is imposed for the control. |

## Reproduce from the repository root

```sh
cargo run --release --locked --offline -p aether-optics --bin light_lab -j 1
# Read target/aether-optics/index.html and the adjacent CSV files.
cargo test --locked --offline -p aether-optics --bin light_lab -j 1
```

For the more expensive 64-cell check, use a separate CPU worker if available.

```sh
cargo test --release --locked --offline -p aether-optics -j 1 \
  --bin light_lab -- --ignored --nocapture
```

In the recorded refinement run the center for two in-phase apertures rose from **0.099157019** at 32 cells per wavelength to **0.099321049** at 64. The first off-axis minimum moved from 1.375 to 1.359375 wavelengths. The successive RMS differences fell from 0.002177297 to 0.000537913, a ratio of 4.0477. A grid check does not validate a proposed substance in nature.
