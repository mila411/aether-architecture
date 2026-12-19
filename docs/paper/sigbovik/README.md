# The Luminiferous Aether as a Runtime Dependency

**Aether Architecture Team** · Draft for SIGBOVIK · [Six-page PDF](aether-runtime-dependency.pdf) · [HTML](index.html) · [Long report](../index.html)

The same medium carries the question, powers the clock and pays for the answer. Start with the last state in Figure 1. All 32 grains have chosen a neighbour. Find two that have chosen each other.

This short manuscript brings the cost of observation into the main argument in [Section 4](index.html#reading). The [16-page research edition](../aether-architecture.pdf) preserves the order in which the questions arose. The short manuscript uses the same measurements. The two propositions concern the specified contact laws. The absence of a second peak through time 64 is a finite observation.

## Abstract

We implemented the luminiferous aether in Rust. This adds no third-party dependencies to the build and one to the passage of time. In one experiment a clock stopped after 1.55811 turns. All 32 grains were waiting for their right neighbours. We ask what an observer can establish when the same fictitious medium must carry the light, keep the time and pay for the observation. We bound the motion of a ring of incompatible clocks and double a connected world without changing its ordinary optical records. When reading consumes light, the next division can disappear. Two old impacts can eventually light a dark medium and start a distant clock. This paper reports computational experiments. It makes no claim about an aether in nature, consciousness or protocol safety.

## Test the paper

The [measurement revision](https://github.com/mila411/aether-architecture/tree/48bc156f28a9eb567251da8910d36c929d1c9499) fixes the solver, controls and numerical records used here. Its hash is `48bc156f28a9eb567251da8910d36c929d1c9499`. The manuscript and the small checker were added subsequently. Run the commands from the root of a checkout containing this paper. The Rust programs use only the standard library. The reported reproduction used stable Rust 1.89.0.

### Compare three answers to one history

```sh
cargo build --release --offline --locked -p aether-sea -j 1
s=target/release/sea
"$s" recall past +- -+       | "$s" recall read 8
"$s" recall past +- -+ clock | "$s" recall read 8
"$s" recall past +- -+ clock | "$s" recall read 8 near
```

The two signs in each code give the first strokes in the two halves. Each pipe carries the header and eight deposits. The reader has a fixed calibration library and no input label or time stamp. The clock intervention increases its physical frequency by 1%. Expected data rows after `old,next,matches,status` follow.

| Clock | Decision | Result |
| --- | --- | --- |
| Calibrated | Exact match | `+-,-+,1,unique` |
| Faster | Exact match | `?,?,0,outside` |
| Faster | Nearest record | `-0,+-,1,unique` |

The last answer is unique and wrong. The [90-case comparison](../../recall/scores.csv) is a calibration and transfer exercise. The nominal readings occur in the dictionary.

### Check the archived measurements without running the solver

```sh
lab=$(mktemp -d)
rustc --edition 2021 -D warnings tools/sigbovik.rs -o "$lab/figures"
"$lab/figures"
```

The [checker](../../../tools/sigbovik.rs) reads eight archived CSV files and compares three vector drawings byte for byte. It recomputes the clock bound and the common-port radiation law, counts mutual choices including the seam, checks the doubled population and pause trials, compares the matched shutters and totals the four reader outcomes. The default check writes nothing to the checkout. Pass `--write` only to regenerate the three SVGs after reviewing changes to their evidence. The HTML uses the local SVGs. A new PDF requires a separate print.

### Find each result

| Location | Evidence and exact selection |
| --- | --- |
| 1. Material cost | [Constitutive law](../../notes/ETHER_DILEMMA.md) and [motion](../../dilemma/bodies.csv). Compare `flow` and `scaled_mass` at `axes=All`, `n=ticks=40`, `birth=false`, `ramp=0.25` and `t=24`. The moving body shares the density scaling. |
| 2. Last appointment | [Derivation](../../notes/ETHER_FRAMES.md#clocks), [waits](../../frames/waits.csv) and [clocks](../../frames/clocks.csv). Figure 1 uses `aligned`, `bias=0.0002`, `schedule=211` at 0, 25,088 and 25,366 contacts. For Table 1 use 32 grains, wind 0.4, queue front and seed 211. Only the final row extends the target from 2 to 64 turns. A blank reverse period cannot supply a value of D. |
| 3. Population | [Paired construction](../../notes/ETHER_ORIGIN.md) and [cover](../../origin/cover.csv). Sum `compared` over the eight `joined` rows. Both copies count. The laboratory deliberately pairs proposals. [Asymmetric probes](../../origin/twins.csv) break the matching. |
| 3. Silence | [Optical record](../../origin/silence.csv), `seed=2`, `pause` and `crash`. Figure 2 plots red absorption for flashes 32 to 58. For the [eight pause trials](../../origin/service.csv) use `floor=0.001`, `patience=3` and `marks=80`. Overlapping intervals and causally unordered writes are separate tests. |
| 4. Reading | [Transport and definitions](../../backaction/METHODS.md), [long runs](../../backaction/long.csv) and [receipt controls](../../backaction/matrix.csv). Match `blind` to `once` at the same half exposure. The fast and slow trials differ in numerical resolution too. See the [common-step control](../../backaction/controls.csv). |
| 4. Equal cost | [Follow-up design](../../backaction/FOLLOWUP.md) and [every-step counts](../../backaction/equal.csv). Keep `code=+-` and `mode=matched`. The finer 240-cell run delays the signal two steps per cell to preserve speed. `a_one` and `a_two` describe activity. `e_dim` counts dim optical states. The ten withdrawals include two made while a pair was visible. |
| 5. Returned light | [Mechanical law](../../notes/ETHER_RECALL.md), [midpoint traces](../../recall/course.csv) and [step refinement](../../recall/source.csv). Figure 3 plots `dark`, steps 50 to 430. Total release uses all 2,400 steps. [Receiver](../../recall/world.csv) and [leak](../../recall/leak.csv) distinguish first absorption, activation, crossing the old yield and completion. |
| 6. Recognition and grid | [Input histories](../../recall/histories.csv), [scores](../../recall/scores.csv), [equal final states](../../recall/twins.csv) and [mesh translation](../../frames/slide.csv). The grid comparison uses `ticks=64`, `wind` with grid speed 0 and `still` with grid speed 0.4. |

The [frame](../../frames/README.md), [origin](../../origin/README.md), [backaction](../../backaction/README.md) and [recall](../../recall/README.md) guides cover full replays. The [observatories](../../index.html) replay saved measurements offline.

## Edition and venue

This is a project draft. No submission or acceptance is implied. The six-page US Letter layout is an editorial choice. The [2024 submission instructions](https://sigbovik.org/2024/) requested manuscripts without page numbers for assembly into the proceedings. This draft follows that convention. The next call may change it.

Before submission, check the applicable call at [SIGBOVIK](https://sigbovik.org/) for format, deadline, byline, disclosure and publication terms. Confirm the authors and contact with the contributors. The collective byline follows [CITATION.cff](../../../CITATION.cff). The paper acknowledges OpenAI Codex assistance with implementation, analysis and writing. [Print instructions](../../PUBLISHING.md#short-manuscript) describe how to prepare another copy.
