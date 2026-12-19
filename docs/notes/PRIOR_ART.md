# Aether Architecture in context. Precedents for the transport prototype

Survey of 2026-12-15 · [Transport roadmap](../../prototype/ROADMAP.md) · [Validation plan](VALIDATION.md) · [Current architecture](../../ARCHITECTURE.md)

## What the survey found

The prototype poses a question worth publishing as an open experiment. **Can the age and strength of a wave identify when a slow subscriber should lose the opportunity to read something a fast subscriber has already seen?** Compare observation quality and computational cost with retaining the last value, ranking senders and applying a fixed lifetime. This question belongs to the original transport study.

Within the sources reviewed, we found no independent open-source microservice project starting from a luminiferous aether and using all three features below in a single delivery model. Individual ideas have substantial precedents. This finding establishes neither priority nor market demand.

1. Senders leave the choice of observable events to a medium without listing receivers.
2. Among pending waves eligible to interfere, capture depends on age-dependent amplitude and emission order. Relative phase can cancel a pair.
3. After local delivery a stronger subsequent wave may invalidate unread records. Copies already read survive.

See [Field::admit](../../prototype/aether-core/src/field.rs#L72) and [unread record handling](../../prototype/aether-core/src/field.rs#L169) in the prototype. Phase cancellation applies to pending waves. Joining later at an arbitrary location to observe an in-flight wave was proposed as [J8](VALIDATION.md#join). Later numerical studies implement spatial observations separately from the broker contract.

## Lineage of the ideas

| Example and source | Common ground | Scope of the comparison |
| --- | --- | --- |
| [Metcalfe's oral history, p. 10](https://archive.computerhistory.org/resources/access/text/2013/05/102746650-05-01-acc.pdf#page=10) · [Original Ethernet paper](https://web.mit.edu/6.1800/www/readings/papers/ethernet.pdf) | Metcalfe explicitly borrowed the idea of a ubiquitous passive shared medium from the proposed carrier of light | Shared cable and packet collision control. The application-level value of information is a separate question |
| [Original Tuples On The Air (TOTA) paper](https://giuseppevizzari.github.io/WOA-proceedings-archive/pdfs/woa2002/26.pdf) | Tuples carry content and propagation rules. Range, direction and surrounding state shape a field | A close design precedent for coordination through a medium. The evidence here is the paper. Current open-source availability was unverified |
| [ScaFi](https://github.com/scafi/scafi) · [FCPP](https://github.com/fcpp/fcpp) | Open implementations of programming models for computing fields across many nodes | Focus on field computation. Useful when designing notions of distance or neighborhood |
| [Semantically Reliable Multicast Protocols](https://www.dpss.inesc-id.pt/~ler/reports/rds00.pdf) | Remove messages held for slow receivers when later updates supersede their purpose | Supersession is defined by application semantics. Whether a stronger Aether wave can replace older information requires its own test |
| [DMCT](https://github.com/rlmsinclair/dmct) | A public project models trust as waves, with agreement and conflict expressed as interference | A consensus model. Inspection covered the README and file layout. Correctness and performance remain untested |

Among these examples early Ethernet is the one for which we found primary evidence of inspiration from luminiferous aether. The others were selected for related functionality or ideas. No naming or influence is inferred.

## Implementations a user might compare

| Public implementation | Available mechanism | Question to compare |
| --- | --- | --- |
| [eProsima Fast DDS](https://github.com/eProsima/Fast-DDS) · [Standard QoS](https://fast-dds.docs.eprosima.com/en/latest/fastdds/dds_layer/core/policy/standardQosPolicies.html) | EXCLUSIVE ownership with writer strength, history and sample lifespan. Expired samples leave reader history too | The first comparison to try. Does fixed source ranking suffice? Can per-wave decisions help when measurement quality from one sender changes? |
| [Eclipse Cyclone DDS](https://cyclonedds.io/docs/cyclonedds/latest/about_dds/ddsi-transient_behavior.html) | Transient Local provides writer history to late joiners | Test a live and a stopped writer separately. Distinguish retrieval of a past state from future arrival at a location |
| [Apache Artemis Last-Value Queues](https://artemis.apache.org/components/artemis/documentation/latest/last-value-queues.html) | A new message replaces a pending older one under a specified key | A practical C1 comparison. Count messages released from the queue separately from those still unread at a receiver |
| [Eclipse Zenoh Rust API](https://docs.rs/zenoh-ext/latest/zenoh_ext/struct.HistoryConfig.html) | Extended subscription history can be limited by count or age | Compare time until a late joiner has usable initial state, retrieval volume and retention cost |

For DDS in Rust consider [Dust DDS](https://github.com/s2e-systems/dust-dds) and [RustDDS](https://github.com/Atostek/RustDDS). Verify support for each QoS policy separately. Test in external processes first to keep extra dependencies out of Aether.

## An important precedent for light in flight

The [INET propagation model](https://github.com/inet-framework/inet/blob/master/doc/src/users-guide/ch-transmission-medium.rst) handles the times when the beginning and end of a signal reach each location. When adding a receiver, [RadioMedium::addRadio](https://github.com/inet-framework/inet/blob/master/src/inet/physicallayer/wireless/common/medium/RadioMedium.cc#L408-L425) scans retained transmissions and computes arrival and reception intervals there. This directly informs J8. The cited code alone cannot establish J8 behavior after removal of the transmitter.

[EMANE](https://emane.io/introduction) also models propagation and interference in the [physical layer](https://emane.io/physical-layer) of a distributed emulator. Both focus on physical phenomena. Aether additionally asks what logical distance means for services and how much joining and retention should cost.

## Proposed comparison experiments

Retain [C0–C4](VALIDATION.md) to isolate contributions within one processing path. The following comparisons are additional. Report cross-product results with different transports or protection settings separately from results varying selection alone within the same Rust implementation.

1. **Fixed priority and per-wave strength.** Two sensors observe one target. Compare last value, fixed priority with lifespan and Aether when one sensor always has higher quality, when their ranking changes and when strength is unrelated to accuracy. Reserve ground truth for scoring. Keep it out of quality estimation. Include a simple dynamic score as another control.
2. **Revoking unread observations.** Insert a new value after a fast observer reads the old one and before a slow observer does. Include reading only the latest value at the receiver. Measure observation error, missed peaks, stale values processed and CPU time. Report cases where phase cancellation discards useful updates.
3. **Late arrival.** Match emission and join times across history retrieval, current-state synchronization and the J8 wavefront model. Vary sender shutdown, simultaneous joining at different distances and expiry before arrival independently. Measure join time and memory against the number of retained waves.

Before adding compute, verify that replaying the same input distinguishes the selection rules. Where a simpler method matches or beats this one on accuracy, freshness and missing data, recommend it for that condition. Even with no operational advantage, a reproducible model and negative findings remain useful research outcomes.

## Survey scope and limits

The search used Japanese and English expressions for aether theory and microservices, including “luminiferous ether middleware”, “aether theory microservices”, “wave interference publish subscribe”, “field-based coordination”, “message obsolescence multicast” and “late joiner history”. We prioritized public papers, oral histories by the authors, GitHub, specifications and implementation documentation. A [same-name result](https://github.com/mila411/aether-architecture) matched this checkout's origin and was excluded.

The survey is limited to public searchable material. It did not examine every repository history, patents, private commercial products or adoption figures. External performance and license compatibility were untested. Development branches and latest-version links change. Pin target releases and commits before any comparative experiment.
