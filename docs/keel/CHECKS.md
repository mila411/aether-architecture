# Checks and the limits of the experiment

[Reproduce all rows](README.md#reproduction) · [Before the trials](PROTOCOL.md) · [Archive map](TABLES.md)

## State boundary

The [rig](../../research/aether-keel/src/mechanics.rs) contains its material, the pair center and velocity, relative extension and speed, and the die's mass, position and velocity. The end is a separate [body](../../research/aether-keel/src/bench.rs). A propagating ray has direction, energy, speed and a launch event. Initial light settings describe the next experiment. They are not stored usable energy. Lamp costs, heats, strip projections and contact logs belong to the experimenter. Neither the impulse nor flight equations inspect an ordinal, an outcome or an elapsed time since success.

The finite rail, the preload, the ports, a perfectly inelastic useful contact and a perfectly elastic end contact in the unlit branch are hypotheses. We borrow a pressure relation for the axial degree of freedom. We have not derived these boundaries or both wave modes from a single microscopic aether. The calculations prescribe propagation speed, Newtonian inertia, initial preparations and the coordinate in which the speed holds. They do not test Lorentz invariance.

## How the example was selected

The [prior plan](PROTOCOL.md) fixes the questions. The displayed materials were selected after exploring light, mass and distance. We required that the first impact occur before the return in the principal pair, the seat close before the second attempt, and the final gap thereafter grow. We looked for a change over one distance increment. The reported counts on the selected grids measure those grids only.

An earlier candidate had $B=1$, $M=1/4$, $E=0.6$, $L=53/32$ and the other single-emission settings unchanged. It appeared to have lost a second stroke 1.5 units after the return. Yet the seated pair was overtaking the die at 0.074709. By a tail of 4 it encounters a three-body constraint. The present equations cannot settle it. [tail.csv](tail.csv) keeps 39 such unresolved rows among 130 cuts and distinguishes them from open but still computable trajectories.

For the two main sweeps, all 2,304 rows reach a positive gap with the hammer seated, the die receding and the reflector moving away relative to the pair. All axial light has left the active path. Absent new input, no interaction remains to reverse the ordering. This condition justifies the final count for these runs.

## Event order

With non-positive front drive, positive preload and stiffness and two separated real poles, relative speed has the form $a_1 e^{-\lambda_1 t}+a_2e^{-\lambda_2 t}$. The integrator uses exponential integrals for extension and squared speed. A free arc can turn from extension to contraction once. Its velocity has at most one interior extremum. Split there, then find any zero of the derivative of the moving die gap before bracketing a closing contact. This catches the blow that fits entirely inside a strip.

Intersect a right-going ray on the same free arc up to contact or the speed limit. Only the earliest event counts. [A regression](../../research/aether-keel/tests/physics.rs) places an unresolved slow collision in the distant future of a reachable ray. It cannot censor the earlier meeting. A seat and die coincidence, persistent compressive die contact, a ray tied with contact, a non-positive reflected energy or a velocity outside the admitted light sector has no invented continuation. The search for a ray has a 256-unit cut. Events indistinguishable at the solver tolerances are outside this experiment.

The mean-port projection affects the recorded samples. On matched lines it cannot feed a rounding error back into the mechanical motion. Closing a line, as in the original [Toll control](../toll/TWINS.md), changes this.

## A second integration

[keel_audit.rs](../../research/aether-keel/examples/keel_audit.rs) starts from four absolute positions and velocities. It advances the forces and continuous net port power with fourth-order Runge–Kutta, reintegrates partial steps to locate crossings, gives contacting bodies their common center velocity and searches outgoing ray energy by bisection. Its force, ray and contact routines are separate from the analytic solver. Both implementations use binary64. The audit is a numerical cross-check of shared constitutive assumptions.

At each resolution it tests the two main dark preparations and the free and scheduled launches at 96, 110, 111, 112, 114 and 120 sixty-fourths. The 42 [audit rows](audit.csv) agree on counts and event order, including which side of a turn or return each blow occupies. These are maximum absolute errors across fourteen cases per resolution.

| Steps per unit | Event times | Contact energy | Optical quantities | State and net port output | Energy balance | Momentum balance |
|---:|---:|---:|---:|---:|---:|---:|
| 2,048 | 1.90e−7 | 3.27e−7 | 8.69e−11 | 4.02e−6 | 3.44e−6 | 1.37e−15 |
| 8,192 | 9.21e−10 | 1.18e−9 | 4.21e−13 | 1.67e−8 | 1.43e−8 | 2.96e−15 |
| 32,768 | 3.67e−12 | 4.51e−12 | 1.69e−15 | 6.52e−11 | 5.58e−11 | 6.49e−15 |

The independent integration covers the cases named above. The passive encounter, two-arm comparison, shadow timing and client use additional algebraic, symmetry, process and balance checks. The [relay tests](../../research/aether-keel/tests/relay.rs) check independently calculated displacements, flight intervals and final velocity, and the reversal at matched mass. They also exercise the unresolved reflection tie. No convergence claim for every boundary case follows from this subset.

## Archive and process checks

The reference run used stable Rust 1.89.0, edition 2021, binary64, one build job and no random seed. The two generators create new files. Save their output in a fresh directory. [check_keel.rs](../../tools/check_keel.rs) checks the exact row count, column order, discrete choices, event labels and missing cells with [the shared comparator](../../tools/compare_tables.rs). It allows absolute differences of 3e−12 on ordinary floating quantities, 2e−14 on selected fine readings and 2e−10 on the independent audit. It checks energy, momentum, signs, second-stroke reach, the optical energy triple, pulse projection, pilot partition and agreement with the external client separately.

The [room builder](../../tools/keel_room.rs) verifies eighteen deterministic projections against the HTML, including both energies through length 144/64 and all four measured trajectories. Its optional `--write` mode rebuilds the embedded archive after deliberate changes. The page is self-contained. Its time control selects measured samples, including contact events, with no browser integration. Screen width changes only the drawing.

```sh
cargo test -p aether-keel --offline --locked -j 1 --test physics the_aligned_pair -- --nocapture
cargo test -p aether-keel --offline --locked -j 1 --test pipes
cargo tree --offline --locked -p aether-keel --edges normal
```

The first command exposes the last-bit difference in the inverse preparation. The test permits small platform-dependent rounding differences. No conclusion depends on exact agreement of those last bits across machines.
