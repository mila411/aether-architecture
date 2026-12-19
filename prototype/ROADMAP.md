# Optional transport track

This roadmap applies only to the software transport. The [main research program](../ROADMAP.md) accepts a broken delivery scheme as a result. The project makes no throughput, failover or deployment claim. Do not publish any workspace crate as part of a research release.

## Questions worth a comparison

| ID | Hypothesis | What would overturn it |
| --- | --- | --- |
| H1 | Capture before publication reduces traffic and downstream work at matched quality | A timed window or keyed latest-value policy performs as well |
| H2 | Revocation prevents slow consumers from reading obsolete values without hurting fast ones | Filtering at receipt suffices or useful updates disappear |
| H3 | Arrival time defines when a late observer can see an event | Visibility depends on incidental scheduling or another subscriber |

## Release decisions

| Gap | Evidence required before advancing |
| --- | --- |
| G1 · Packaging | Recheck available package names. Test the public example and documentation in an unpacked artifact. The current doctest includes the parent README and the optical crate has a sibling path. A checkout test cannot establish package portability. |
| G2 · Delivery | Specify acceptance, release, eligibility, observation, expiry and re-entry. The [local J1 and J2 tests](aether-core/tests/medium.rs) bracket delivery. Complete J0–J7 across processes, patterns and reconnects with and without an existing listener. |
| G3 · Counters | Reconcile an event ledger per listener. Separate capacity rejection, intentional suppression, replay rejection, invalid input, expiry and lag. |
| G4 · Saturation | Run L0–L5. Report first failure, limiting resource, sustained range, memory and recovery. The existing local round trip uses zero holdback. |
| G5 · Baselines | Run C0–C4 at matched input. Compare freshness, error, loss, bytes and CPU, including regimes where the mechanism loses. |
| G6 · Recovery | Run F1–F4. Bound gaps after disconnection, storage failure, clock error and restart. Distinguish process liveness from readiness to receive. |
| G7 · Trust | Document trust domains, revocation, key changes, wire and disk versions, mixed deployments and test fixtures. |
| G8 · Maintenance | Verify redistribution terms and attribution, establish supported versions, a reporting route, upgrade and exit procedures, and independent reproductions before any package release. |

The proposed order is contract and counters, checkout preview, measurement report, operational tests, then a separate release decision. Begin by testing joins, accounting for losses and checking whether ID retention predicts saturation under sustained input. The proposed 200 and 250 events/s runs beyond 300 s are plans. The [protocol](../docs/notes/VALIDATION.md) provides the controls. Keep [related work](../docs/notes/PRIOR_ART.md) separate from empirical evidence. Add a new middleware only when it can test a stated mechanism with matching controls.
