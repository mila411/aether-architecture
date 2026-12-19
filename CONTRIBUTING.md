# Contributing an observation

A small counterexample with enough information to replay it is especially useful. Begin with the [model boundary](ARCHITECTURE.md), [stage index](docs/notes/README.md) and [open questions](ROADMAP.md).

## A useful change

- State which assumption changes and which earlier run serves as a control. Label a historical source, a later mathematical tool and a new constitutive hypothesis separately.
- Describe what persists across an update or restart. Keep laboratory labels and retrospective accounting out of the motion. Spell out what a reader can see.
- Give the command, working directory, toolchain, step, resolution, initial condition, seeds and units. Report the first case that breaks a trend. Where the instrument cannot answer, retain that row.
- Add a small executable check near the law. If a claim rests on a measurement, test the archived values separately. A checked-in table alone is insufficient evidence that the current code still produces it.
- Use English for repository material. The research workspace uses safe Rust and the standard library. Keep the service dependencies in the prototype. Explain any proposed new dependency.
- Keep private data, keys, credentials, machine-specific paths and large temporary outputs outside the change. No account is required to inspect the site.

## Local checks

Use the repository root. Start with the small test that covers your change.

```sh
cargo fmt --all -- --check
cargo test --locked --offline -p aether-sea --test fusion -j 1
cargo test --locked --offline -p aether-optics --bin light_lab -j 1
```

For the complete research suite use a suitable worker. The high-resolution diffraction check is [separate](docs/light/README.md). A large parameter scan is never needed to open the archive.

```sh
cargo test --workspace --offline --locked -j 1
cargo clippy --workspace --offline --locked --all-targets -j 1 -- -D warnings
```

The [prototype](prototype/README.md#verify) has its own lockfile, network dependencies and an optional disposable loopback test. The [publishing guide](docs/PUBLISHING.md) covers the static figures. Keep code, data and interpretation easy to review as separate commits on a branch and propose them by pull request.

## Revising the archive

Generate results in a fresh scratch directory. Compare numerical quantities, topology, precision and missing data before replacing any record. Some mathematical functions vary in their final digits across platforms. A new definition of an observable should have a new name or a separate table. Keep earlier negative results available. Document any correction in the stage note and point to the specific supporting rows.
