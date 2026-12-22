# What counts as an aether here?

## Research

The primary object is the medium. We ask whether we can build a digital world in which an old proposal about the carrier of light has consequences of its own. A service gives the world an emitter, absorber or inconveniently late observer. A stopped service is a way to disturb that world.

A result consists of a **law**, a **preparation**, an **instrument** and a **comparison**. This distinction applies as much to a failure as to a positive signal.

1. The law specifies the state that can survive until the next update. List any external clocks, neighbours, continuous fields, integrated variables and conserved quantities.
2. The preparation sets initial and boundary conditions, contact opportunities and any subsequent interventions. A laboratory can have access to more information than the world.
3. The instrument converts a local state or a history of encounters into readings. Its gate, sample spacing, orientation and resolution belong in the specification.
4. The comparison asks how a second preparation, different solver or less informed reader changes the conclusion. Include null results and cases with no valid reading.

A detected peak can be called a body. A concentration that can emit and receive, or a resolved aperture in the final passive model, can be called an observer. Reading means distinguishability under a specified rule. No dynamics of awareness is assumed.

## Which world is running?

The fourteen library crates and their experiments form a family of models. The rows below **do not accumulate into a single solver**. Moving between them can reintroduce an assumption removed in a previous experiment. This is especially important when talking about the emergence of space or time.

| Model and implementation | State that persists | What the experimenter supplies | Useful challenge |
| --- | --- | --- | --- |
| [Optics](research/aether-optics/src/lib.rs) | Field components, material constants and detector state | Geometry, illumination, boundaries, sample rate | Does light vanish, or did one instrument lose the weak component? |
| [Elastic sheet](research/aether-optics/src/elastic.rs) | Displacements, velocities, stress, heat, structure and optional material bodies | Mesh, constitutive laws, optional source and sink | Does a surviving path carry more energy at a downstream cut? |
| [Matter](research/aether-optics/src/matter.rs) | Internal motion and its local coupling | Lattice and impulses | Can the distance between two peaks define a ruler after a disturbance? |
| [Phase II](research/aether-optics/src/ether.rs) | A material sheet, motion, light, temperature, strain and structure | Preparation and subsequent probes | Does a dark crossing still affect a later receiver after transfer to another process? |
| [Phase III](research/aether-sea/src/lib.rs) | A rotating field and tangent velocities, extended in [shear](research/aether-sea/src/shear.rs) and [continuum](research/aether-sea/src/continuum.rs) | Discretization, interactions, initial concentrations | Does a clock infer a reply when its partner is absent? |
| [Moving ring](research/aether-sea/src/strand.rs) | Moving grains, bond state and individual appointments | Ring order and conversion of waiting times | Can local clocks remain compatible around a loop? |
| [Before distance](research/aether-sea/src/origin.rs) | Local motion and memories of contacts | An opportunity process and local ordering | Do identical optical records determine population? |
| [Resonance](research/aether-sea/src/origin/resonance.rs) | Six damped modes shared across contacts | Persistent grains and encounters | Can a stranger with the right state pass as a familiar contact? |
| [Continuity](research/aether-sea/src/continuity.rs) and [reunion](research/aether-sea/src/continuity/inertia.rs) | A normalized density on an internal phase circle, optionally with shared response variables | Phase ordering, global coupling, integration time and apertures | Can one later reading assign two different histories or identify who returned? |
| [Local phase dynamics](research/aether-sea/src/continuity/local.rs) | Directional activity and light, local strain and rate, stationary deposits, delayed samples | Phase distance, step clock, shutters, work source and calibration | Can absorbing a record change the next division? |
| [Afterlight](research/aether-sea/src/continuity/local/afterlight.rs) | A local displacement and velocity per absorbing site, coupled to the same optical streams | Directional capture rule, hold and release, an independent or continuous receiving sea and eight integration windows | Can returned light transmit an old distinction when local brightness is controlled? |
| [Recall](research/aether-sea/src/continuity/local/afterlight/recall.rs) | Two absorbing modes, a common radiating velocity, a finite input guide and a spring that can start locally | Polarization, guide lengths, yield, clock law, initial light and a finite run | Can earlier motion alone release light, prompt another body and wind an eye? |
| [Refrain](research/aether-refrain/src/lib.rs) | Two populations of rotating modes and heat in each frequency band | A spectrum, balanced ports, a contact clock, split light, guides and an external eye | Can a response travel through light when the state of the original material cannot cross? |
| [Undertone](research/aether-undertone/src/lib.rs) | Site velocity and heat, link strain and any light in flight | A finite line, contact order, external lamps, paths, release times for the relay and observation windows | Which history can start a motion that a small lamp error can also start? |
| [Ember](research/aether-ember/src/circuit.rs) | Finite work on active links, motion, heat, fields in flight and a collecting load | Initial stores, local cadence, one moving endpoint, a split and return paths | Can we know that a light has gone out after spending the opportunity to notice? |
| [Kindling](research/aether-kindling/src/lib.rs) | Temperature, strain, velocity, earned work and light in flight | Reversible-work bound, local conversion, optical geometry, heat capacity and a schedule of contacts | Does a third light need one of the others to go out? |
| [Wake](research/aether-wake/src/lib.rs) | Two real components of motion per site | Alternating passes, local rotation, open ports, phase references, a record format and prices for applications | Which past can the motion still reveal while it is paying for its next job? |
| [Vigil](research/aether-vigil/src/lib.rs) | Four signed components per site, plus real fields on any attached guides | Local opportunities to move, two axes, analyser, yields and path geometry | What can a continuously coupled observer learn about when and from whom a light came? |
| [Accord](research/aether-accord/src/lib.rs) | Two free displacements, momenta, circulating fields and light in flight | Ordered work exchanges, a hybrid junction, thresholds and port orientation | Can both paths change and still provide a comparison? |
| [Vane](research/aether-vane/src/lib.rs) | Three displacements, momenta and held fields per body, plus light on undirected leads | Mouths, local response, topology, supply and schedule | Can a body compare histories without a designated first side? |
| [Shoal](research/aether-shoal/src/lib.rs) | Two signed travelling amplitudes per sample | Sheet, neighbours, optical faces, yield, incident light and clock | Can a comparison appear somewhere that had no opening or even no material when writing began? |
| [Foam](research/aether-foam/src/lib.rs) | Only two signed travelling amplitudes per site | Pressure, conversion at overlap, spreading, faces, ejection cost, grid and step | Can a new receiver act on an earlier encounter or certify a completed one? |
| [Spindrift](research/aether-spindrift/src/lib.rs) | Two internal modes, loose stock, opposed streams and passive heat | Periodic guide, alignment, binding price, collision and rotation law | Where does completion remain after a product dissolves? |
| [Fathom](research/aether-fathom/src/lib.rs) | Twist and angular rate | Elastic neighbours, periodic wells, pinned ends, taper, first-use taps and calibrated lengths | Can a distance survive many intervals with no walls? |

## Build a system from a consequence

A construction starts with a measured effect. Define what would count as the system working, expose what the laboratory has supplied, and try to lose that result by removing one assumption. Keep each earlier solver and its failures available. The next construction can discard the entire design.

[Refrain](docs/notes/ETHER_REFRAIN.md) is the first such system. One [source](research/aether-refrain/src/source.rs) describes preparations as pairs of signed amplitudes. The [medium](research/aether-refrain/src/lib.rs) has a single contact law, including during darkness. Its [restart](research/aether-refrain/src/state.rs) contains only material constants, two quadratures and heat. The [relay](research/aether-refrain/src/relay.rs) accepts the old medium and a split flash. Only the delayed reference and the entire returned Y field enter the new medium. A separate terminal consumes energy and compares it with one threshold. The [lab](research/aether-refrain/src/lab/mod.rs) owns interventions, scoring, copies, cutoffs and the decision to transfer.

This arrangement restores a common clock and fixed paths. Each sample can keep acting on further light, including the light used to read it. [Two separate processes](research/aether-refrain/tests/process.rs) exchange ordinary numerical light records. Replaying a file gives a fresh experiment and does not conserve the energy of a single continuous world across copies.

[Undertone](docs/notes/ETHER_UNDERTONE.md) starts again with [a chain](research/aether-undertone/src/lib.rs). It derives the angles of local rotations from the current heat. The optional [pair](research/aether-undertone/src/pair.rs) and [one-way paths](research/aether-undertone/src/cascade.rs) reproduce the two-arm comparison. The last [apparatus](research/aether-undertone/src/apparatus.rs) uses one thermal line per specimen. A delayed field meets the local lamp at a passive junction. All unused light is accounted for. A ring consumes the old layer of every guide before advancing any path. It can be read only through the exposed junction ports in the optical experiment.

The [CLI](research/aether-undertone/src/main.rs) supplies exposure, phase and guide settings. Its wire format carries a single signed amplitude per contact. The [survey](research/aether-undertone/examples/survey/main.rs) owns the spectra measured after a kick, copies, parameter choices and scores. Only the survey needs Refrain, through a local development dependency. The [counterfactual flux](research/aether-refrain/src/diffusion.rs) requires an explicit call outside Refrain's ordinary contact law.

[Ember](docs/notes/ETHER_EMBER.md) keeps Undertone's passive step. A separate call to [apply work](research/aether-undertone/src/lib.rs) can strengthen existing strain. Each [emitter](research/aether-ember/src/lib.rs) has to pay this cost. The [transport](research/aether-ember/src/transport.rs) integrates signed fields on independent calendars. The [plate](research/aether-ember/src/junction.rs) uses both free faces once. The [complete circuit](research/aether-ember/src/circuit.rs) feeds one of three passive exits back to its first source. The other beam from the plate illuminates a dormant body. The optical load can remember an interruption until the body spends its reserve.

In the [process comparison](research/aether-ember/src/service/mod.rs) the apparatus delivers light and separate ticket offers. The [worker](research/aether-ember/src/service/worker.rs) uses one of two local decisions to admit a claim. No parent clock or crash notification is available to those decisions. A different history at the tap can spend the standby's next observation. Closing the path from the plate back to the source makes that same intervention change later communication. These are real child processes, with simulated physical event times.

[Kindling](docs/notes/ETHER_KINDLING.md) removes the initial stores and the active sites. A [periodic line](research/aether-kindling/src/lib.rs) absorbs each squared amplitude as heat. Every bond can recover part of the work available from two finite temperatures. The same balance pays for thermal stress and growth of existing motion. Radiation, loss, stored work and heat are separate entries. [Optical paths](research/aether-kindling/src/optics.rs) delay the light. No observer selects where to send it. Absorption discards phase on arrival.

The [counter](research/aether-kindling/src/seams.rs) uses a first optical sum to estimate the number of warm regions. Its second reading exposes the cost of assuming a cold background. Keeping an external integral of lost light corrects some of that error. The [worker](research/aether-kindling/src/service/worker.rs) instead collects a finite optical balance for local requests. In the [return experiment](research/aether-kindling/src/service/returned.rs), unspent light can leave for another line. A local job can change the next body's opportunity to emit.

[Wake](docs/notes/ETHER_WAKE.md) removes the work account and heat engine. A [contact](research/aether-wake/src/lib.rs) rotates local motions and exports a share of every pair difference. The [common aperture](research/aether-wake/src/opposite.rs) only sees a paid optical sum. The [second line](research/aether-wake/src/guide.rs) receives signed fields after a delay. Neither update has a threshold, a memory of a previous reading or a requested verdict.

The [application](research/aether-wake/src/history/mod.rs) can keep a conventional [ledger](research/aether-wake/src/history/ledger.rs) and withdraw motion on every attempt. In the [one-bit experiment](research/aether-wake/src/history/order.rs) only the two components per site pass to the next stage. Light that the reader missed is unavailable. The laboratory still tells it where to begin looking.

[Vigil](docs/notes/ETHER_VIGIL.md) removes the appointment. Two moving sites send light according to a circular pressure difference. The [single aperture](research/aether-vigil/src/optics.rs) divides a real report between a home path, an oriented load, a reference and unused beams. It receives only one mixed field. A retained sample costs both energy and thirteen cells. The [return bench](research/aether-vigil/src/returning.rs) owns the path geometry, interventions, audit and contact schedule. A bright residual can be paid for by an absent return.

In [Duet](research/aether-vigil/src/duet.rs) a routed beam goes to another identical instrument. Each encounter advances one body. A one-mode cavity mixes its new field with whatever was waiting. A single contact, a succession of dark contacts and a suspended body can have different consequences. There is no action on end of input. A separate [interval checker](tools/vigil_bounds.rs) encloses older motion with suffix labels that exist only in the verification.

[Accord](docs/notes/ETHER_ACCORD.md) replaces the trusted sample with the same moving [section](research/aether-accord/src/lib.rs) as the return. The signal rotates momentum into optical amplitude or back again. A circulating field carries a tail across encounters. Displacement changes its coupling and rotates the light that leaves. A [quadrature hybrid](research/aether-accord/src/circuit.rs) converts phase into unequal side illumination. The two sections receive the delayed light. Only the bench measures whether they match.

[One apparatus](research/aether-accord/src/register.rs) spends surplus difference light on a third path. [Another](research/aether-accord/src/service.rs) puts the moving reference inside Vigil. [A third](research/aether-accord/src/junction.rs) separates both local schedules from the meeting of the light. The paths, ports and opportunities to move remain supplied. The effect of a disturbance depends on which parts of that apparatus the observer can read.

[Vane](docs/notes/ETHER_VANE.md) keeps Accord's moving section at every exit. At the next encounter all three displacements set the weights of a single scattering equation. The same incident field can return, travel to either neighbour or drive all three sections. There is no fixed hybrid or difference port. The [bond](research/aether-vane/src/bond.rs) lets a second body alter a comparison from the first encounter. In a [triangle](research/aether-vane/src/triangle.rs) all six directed fields advance over three bidirectional leads. Exchange the sides and their complete histories together and the common mouth remains blind to the exchange. Holding one history fixed exposes [a different operation](docs/vane/RETURN.md).

[Shoal](docs/notes/ETHER_SHOAL.md) removes the permanent mouths. The [contact](research/aether-shoal/src/lib.rs) computes a transmission coefficient from the sum of two local mechanical amplitudes. Blocked light pays a velocity kick. The [sheet](research/aether-shoal/src/sheet.rs) then streams and averages the two components. Only those signed amplitudes survive. [Aperture tracks](research/aether-shoal/src/bench.rs) never enter the next contact. In the [continuous experiment](research/aether-shoal/src/light.rs) a single external detector counts pulses, including those it helped create. [No earlier opening is necessary](docs/shoal/sealed.csv) for the later comparison in darkness.

[Foam](docs/notes/ETHER_FOAM.md) removes that external pulse counter from the action. A site can radiate only when [two mechanical components overlap](docs/foam/FIELD.md) after pressure. One optical half exits. A local load on the other can eject a mass and return some surplus to the continuing motion. [The sheet](research/aether-foam/src/water.rs) retains neither an ejection record nor an optical queue. A local action can be triggered by the consequence of another action. [A stronger unpaid preparation](docs/foam/index.html#survivor) can also supply that consequence.

[Spindrift](docs/notes/ETHER_SPINDRIFT.md) keeps the price and replaces the export with two moving halves. The [transport](research/aether-spindrift/src/transport.rs) cancels opposed material on bonds and at points. The [local capture](docs/spindrift/FIELD.md) restores loose material and transfers kinetic energy into the arriving field and heat. The same dose can pay again. Under a restricted preparation this gives [four layers of circular pair products](docs/spindrift/CONE.md). The [inverse instrument](research/aether-spindrift/src/readout.rs) is separate from the sheet. Its inputs are the sequence of collapse counts and a final pile pattern.

[Fathom](docs/notes/ETHER_FATHOM.md) discards material inventory and free flight. [The local law](docs/fathom/FIELD.md) couples rotors, and [the bench](research/aether-fathom/src/observe.rs) separately detects islands in neighbouring wells. Optical work can prepare a rate field. The [two-station instrument](research/aether-fathom/src/ruler.rs) receives only signed local angles. It intersects calibrated intervals. No count of disappearances enters that calculation. Doubling both length and speed with a matching change of source gives an [absolute-scale ambiguity](docs/fathom/scale.csv).

## Follow one observation through the code

In the [fusion laboratory](research/aether-sea/src/lab/fusion.rs) the writer displaces a distribution at two phase windows. The [field driver](research/aether-sea/src/lab/fusion/field.rs) advances the state. The shared strain and its rate are the only additional material state in the inertial law. The law has no count of observers, stimulus string, ancestry flag or scheduled reunion.

A [fresh scan](research/aether-sea/src/continuity/sight.rs) finds connected bright intervals. A bridge containing two maxima cannot report a single reading. The [reader](research/aether-sea/src/lab/fusion/optics.rs) receives three intensities over a [pipe](research/aether-sea/src/lab/bands.rs). Its calibration comes from the laboratory. It cannot read the actual stimulus or simulation time. The [independent flux solver](research/aether-sea/src/lab/fusion/grid.rs) tests the trajectory. A passive retrospective calculation asks which earlier intervals contributed to each current one. Neither the scan nor this accounting feeds the motion.

```text
       preparation                   constitutive law
two smooth displacements  ──────►  density + strain + rate
                                          │
                         ┌────────────────┴─────────────────┐
                         ▼                                  ▼
                  resolved apertures                 retrospective audit
                   three intensities                 two ways to follow flow
                         │                                  │
                   pipe to reader                    recorded fractions
                         │                                  │
                  answer or abstain                  laboratory only
```

A second process is useful because its input can be inspected. It does not make the reader autonomous. The experimenter still chose the sample, the calibration and how the phases are oriented. See the [measurement note](docs/notes/ETHER_FUSION.md) for the costs of changing those choices.

## Follow a paid observation

The [local phase law](research/aether-sea/src/continuity/local.rs) runs beside that earlier calculation. [Directed sums](research/aether-sea/src/continuity/local/signals.rs) evaluate retarded moments. Each phase advances its own strain. The moving activity and light can hop by one cell at most in an update. A checkpoint contains the fields and samples in flight. Cached sums can be reconstructed. Changing the propagation radius changes both which samples arrive and their weights.

The [shutter](research/aether-sea/src/lab/backaction/detector.rs) transfers radiant energy to a stationary deposit. A [reader](research/aether-sea/src/lab/backaction/optics.rs) sees only the three bands taken by one aperture. The [feedback circuit](research/aether-sea/src/lab/backaction/optics/feedback.rs) can request a later opening. It knows its own integrated deposits and templates. It has no access to the other decision or the writer’s truth. Peak classification, residuals and scoring are laboratory observations. A [prescribed replay](docs/backaction/stops.csv) removes the circuits entirely.

The [three balances](docs/backaction/METHODS.md#payment-work-and-the-next-exposure) separate activity, optical transfers and driven mechanical work. Once the incident light is spent, delayed signals can still drive strain. The [fresh source](research/aether-sea/src/lab/backaction/blackout.rs) is an explicit new input. Timing and phase references remain supplied by the laboratory.

## Follow a return from an absorber

[Capture](research/aether-sea/src/continuity/local/afterlight.rs) at the first aperture debits the two local streams and excites an initially empty pair of coordinates. The squared norm is the local energy. Rotation can turn deformation into radiating velocity. Loss divides the payment between heat and local light. The original stationary deposit cannot also pay for this source.

In the [isolation experiment](research/aether-sea/src/lab/backaction/afterlight/field.rs), only those coordinates pass into a newly prepared receiving world on the same phase mesh. A separate [control](research/aether-sea/src/lab/backaction/afterlight/hosts.rs) clips their energy to a common spatial profile. In the [continuous experiment](research/aether-sea/src/lab/backaction/afterlight/shared.rs), the counter first opens after a half-turn of the original world. It can take any surviving light. The [passive audit](research/aether-sea/src/continuity/local/afterlight/trace.rs) follows additions on a second copy under the same total optical drive. This attribution is valid only when activity cannot change either drive. A prescribed aperture from a parallel run is a separate laboratory intervention.

The [reader](research/aether-sea/src/lab/backaction/afterlight/reader.rs) accepts eight charges. Its compiled templates and decision rule come from the laboratory. The calibrated answer cannot feed the optical update. A receipt can carry a difference without identifying which body supplied it. See [the continuous comparison](docs/notes/ETHER_AFTERLIGHT.md#7-put-the-counter-back-in-the-original-sea).

## Follow a return with no start command

In [Recall](research/aether-sea/src/continuity/local/afterlight/recall.rs) a single `Bench::step()` advances the state. The laboratory can inspect after a step. It cannot pass a release date, named past or wake command to that step. A prepared one-way guide still embeds the flight times of incident light. The optional [upstream absorber](research/aether-sea/src/continuity/local/afterlight/recall/link.rs) uses the same material step as the first eye. An initially empty finite path carries a fraction of each actual emission to the vacant polarization. The remainder escapes.

Each contact rotates incoming energy and old motion into new motion and heat. Both modes turn, then pay for outgoing light from their common velocity. The optical sea advances and the [receiver](research/aether-sea/src/continuity/local/afterlight/recall/eye.rs) takes its local share. While resting, it spends the entire withdrawal on winding a spring. Eight later velocity reversals seal the deposits. A stopped spring has no readable partial tape. The [weak-light intervention](research/aether-sea/src/lab/backaction/afterlight/recall/leak.rs) measures each yield crossing passively. A rounded port can start the eye without a crossing.

The [experimental driver](research/aether-sea/src/lab/backaction/afterlight/recall.rs) supplies geometry, units, initial conditions and an end to observation. The [blind reader](research/aether-sea/src/lab/backaction/afterlight/recall/reader.rs) gets only completed bins and a calibration library. The [stage note](docs/notes/ETHER_RECALL.md) distinguishes physical release, usable clock time and identification. Source energy is local. The conversion to the optical ledger happens once per emission into the sea. Driven strain still has a separate work account.

## What is distributed?

- In [Phase II](docs/notes/ETHER.md) a saved sheet outlives its creating process. New experiments can use that sheet without a list of former senders.
- In [Phase III](docs/notes/ETHER_PHASE3.md) Unix processes advance different parts of an evolving field. The code for [a partition](research/aether-sea/src/lab/partition.rs) makes their interface explicit. The [pressure and gravity controls](docs/notes/ETHER_PARADOX.md) expose the cost of global solves.
- In [the pause experiment](docs/notes/ETHER_ORIGIN.md#silence) a primary and standby are simulated roles. The standby counts its own flashes. The external causal audit has more information than either role.
- In [continuity](docs/notes/ETHER_CONTINUITY.md) and [fusion](docs/notes/ETHER_FUSION.md) the solver, restricted reader and offline replay have distinct responsibilities. A distributed deployment of the global moments is outside the claim.
- The [local phase experiment](docs/notes/ETHER_BACKACTION.md) tests a finite domain of dependence in a synchronous solver. Only the restricted reader runs across a process boundary. The feedback circuits are part of the experiment driver. In [Afterlight](docs/afterlight/README.md) the optional reader again runs across a pipe. The transfer of a mechanical state between experimental worlds happens inside the solver process.
- In [Recall](docs/recall/README.md) the link and optical propagation are finite and local inside one synchronous process. Only the eight deposits, or a header alone, cross into the reader. No solution to distributed clock synchronization is assumed or established.
- In [Kindling](docs/kindling/PROCESS.md) three identical children each advance one material line and a local ledger. [Pipes](research/aether-kindling/src/service/native.rs) carry material settings, optical fields and separate job offers. The harness steps the children, transports light and compares the observed records. A real exit, a closed guide, an application pause and the end of an optical episode have distinct meanings.

- In [Wake](docs/wake/INHERITANCE.md) the auditor witnesses actual appends, then interrupts the sender. The [reader process](research/aether-wake/src/process/wire.rs) receives only a fixed train of signed optical samples, including darkness. The laboratory replays the fields under a common schedule. The application effects in this experiment are in memory.

- In [Vigil](docs/vigil/README.md#compare-two-processes) the [pipe](research/aether-vigil/src/process.rs) carries one field per contact. Children are running before the first light. A has no view of B’s pipe, death or withheld contacts. A [comparison](docs/vigil/processes.csv) includes the signed state and the load action. The host also checks every reply against a separate in-memory execution.
- In [Accord](docs/accord/README.md#what-the-receiver-does) the same wire format carries one input field to a receiver whose comparison sample can now move. The [bench](research/aether-accord/src/bench.rs) verifies every returned frame. An absorber crossing writes one action byte. The [in-loop repair trial](docs/accord/CIRCUIT.md) is a separate single-process experiment.
- In [Vane](docs/vane/PROCESS.md) each [process](research/aether-vane/src/worker.rs) accepts three incident rays. The parent labels A as a source and scores the other two bodies. A matched absorbing cut can conceal one paid effect. The parent's job labels, diagnostics and process status stay outside the child contact rule.
- In [Shoal](docs/shoal/PROCESS.md) each [strip](research/aether-shoal/src/strip.rs) receives its own illumination and actuator connection. The [parent](research/aether-shoal/src/process.rs) relays two incoming mechanical values at each connected edge. A blank strip can join before those values first arrive. The receivers can disagree on how many effects to buy from exactly the same total transmission when their boundary moves one sample.
- In [Foam](docs/foam/PROCESS.md) each [worker](research/aether-foam/src/native.rs) takes up to three travelling values from each neighbour. [The parent](research/aether-foam/src/process.rs) compares the pipe replies with independent in-process strips. Missing regions absorb outgoing motion. The new worker can receive enough in one shared step to eject a mass after the source exits. The integration barrier and the audit remain outside the local law.
- In [Spindrift](docs/spindrift/PROCESS.md) three processes exchange travelling amplitudes, directed mass counts and fractional deposits. The [router](research/aether-spindrift/src/process.rs) checks the actual replies against an unsplit sheet. A new worker on an untouched strip can spend the returned material without inheriting a record of the launches.
- In [Fathom](docs/fathom/PROCESS.md) a child receives one sign per eligible local entry. Replacing the child while every wall is gone can double the paid work. The same sign stream can also arise from a second independent drive.

## Transport

The [original prototype](prototype/README.md) is an independent Cargo workspace. Its envelope has explicit lifetime, reach and capture policies, and a choice of local or NATS transport. These policies gave rise to the project. A delivery deadline does not dictate how long a later medium retains a disturbance. Likewise optical cancellation, detector saturation and computational erasure make different claims.

See [prototype architecture](prototype/ARCHITECTURE.md) for the software contract, [validation](docs/notes/VALIDATION.md) for planned systems measurements and [research roadmap](ROADMAP.md) for the next physical questions.

## Reading the archive

The [paper](docs/paper/aether-architecture.pdf) makes a single argument across the experiments. The [chronological index](docs/notes/README.md) preserves the stage boundaries. Material statements drawn from historical papers, mathematical tools borrowed from later literature, constitutive hypotheses proposed here and measurements on finite runs have different evidentiary status. The most recent run does not retroactively change an older one.
