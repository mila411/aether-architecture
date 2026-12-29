# When the client wakes

[Coil](README.md) · [Native processes](clients.csv) · [Tap trials](taps.csv) · [Change the reader](index.html#client)

One service starts with one optical sheet. There is no way to put in another one. The load can accept work as often as local motion allows. A waiting client has one outstanding request. We compare three observations of the same apparatus.

## Exit light

`coil light` emits only illuminated planes. Uppercase A and B are parallel taps at face exits. Lowercase a and b are straight misses at the axial entrances to the turns. Following the port is one hexadecimal binary64 energy per illuminated plane cell. No timestamps, empty frames, work, visit counters, acceptance messages or end records are sent.

`coil wait` integrates exposure and writes `WAKE` once when at least 0.125 has reached it. A command-line argument can change this threshold. The client can remember a request. Its memory never enters the medium. A wake is a conventional client action. Its trigger says how much light has arrived. It makes no test of work.

`coil clients` launches native child processes, stores the emitted bytes in the laboratory and feeds a separate reader process those bytes over standard input. The source and client have no shared Rust state. Replay removes operating system timing. The laboratory checks the wake against the escape energy and compares the raw dial answer with an estimate made directly on the completed strokes. Nothing is supplied to the reader to help it pass either test. The shell pipelines below also support streaming. No inference uses EOF, process exit status or elapsed wall time. A cut with no wake yields empty output. Terminating a laboratory replay does not constitute a physical timeout.

| Case at resolution 64 | Cut | Closed strokes, coupled / bare | Shared bytes / coupled bytes | Wake in each |
|---|---:|---:|---:|---|
| Two strokes | 11 | 0 / 0 | 18,564 / 18,564 | yes |
| Two strokes | 15 | 1 / 0 | 18,564 / 18,564 | yes |
| Two strokes | 24 | 2 / 0 | 18,564 / 18,564 | yes |
| Two strokes | 40 | 2 / 0 | 18,564 / 18,564 | yes |
| Same opening, weak load | 40 | 4 / 0 | 18,564 / 18,564 | yes |
| Closed road | 35 | 6 / 0 | 0 / 0 | no |
| Five percent tap | 15 | 1 / 0 | 73,164 / 73,164 | no |
| Five percent tap | 19 | 2 / 0 | 73,412 / 92,820 | no |

The bare control changes only the drag to zero. See the [30 process records](clients.csv). In the two-stroke pair the last optical exit is on tick 640, well before the first transfer on tick 784. The light in the medium is then exactly zero. Every subsequent optical update is homogeneous in the remaining light. There is no mechanical emission term. These worlds agree for the rest of this optical observation, even if the client also has the finite step times. The [laboratory comparison](aperture.csv) checks the planes on each step, including empty ones, for the weak entrance sweep.

The identifiability failure here comes from causal order and the passive outlet. It would be easy to lose with a second probe or a radiating receiver. Neither claim follows for an unrelated communication protocol. An arbitrary client with the same complete inputs and the same initial state cannot always distinguish the histories. The example wake threshold is just one reader.

The closed road and the five percent tap show different reasons for waiting. A sealed optical path can stay dark outside throughout the work. With a tap the client can acquire a genuine difference in its inputs before it has received enough energy to wake. The shared prefix at 19 ends inside a serialized plane. Its byte count has no intrinsic physical unit.

## The mechanical port

`coil strip` sends each positive transfer as three numbers, position, signed impulse and work. It sends one empty line on the first idle sample after a stroke. `coil dial` receives this spatial record and uses its first two complete strokes. A missing second stroke leaves it waiting. Two strokes with the wrong signs produce `UNREADABLE`. The process does know the calibrated resting timing relation and can store moments. It has no access to the laboratory clock. The strip collector can examine all sites on a common step to detect a pause. Its blank line carries no tick number. This spatial comparison and idle detector are privileges of the reader.

```sh
target/release/coil light pair 24 | target/release/coil wait
target/release/coil light pair 24 64 bare | target/release/coil wait
target/release/coil light loop 35 | target/release/coil wait
target/release/coil strip loop 19 | target/release/coil dial
target/release/coil strip pair 24 | target/release/coil dial
```

Expect two wakes from the first two commands, no output from the third, then `4.001533611` and `UNREADABLE` on the archived build. The same work can be a good double stroke and a poor clock.

## Drawing light costs the next operation

[The first sweep](gauge.csv) used one percentage point per step at $n=32$. At 14% the second mark was absent, at 32% both were absent. Both observations changed when the native client ran at $n=64$. The first mark just survived a 32% tap with $4.74\times10^{-9}$ work.

We then [bracketed the changes](brackets.csv) with a finer tap increment of $1/3{,}276{,}800$. Each face diverts the same fraction of the departing energy. There is no finite entrance edge in this test. Count positive work in the first window $[11,14)$ and negative impulse with positive work in the second $[15,18)$. The laboratory checks that no other work occurs up to 19. It also checks the sign and whether the local relative speed crossed yield. The windows do not actuate a turn or a kick.

| Free span | First stroke lost near | Second stroke lost near |
|---:|---:|---:|
| 16 | 29.0392% | 12.8273% |
| 32 | 31.4358% | 13.8676% |
| 64 | 32.0365% | 14.1284% |
| 128 | 32.1841% | 14.1937% |
| 256 | 32.2195% | 14.2073% |

Every low endpoint has a positive payment. Every high endpoint lacks it. There are no reversals among the [395 measured settings](taps.csv), including fixed and material controls at 64. This procedure brackets a switch. It proves neither global monotonicity nor a sharp continuum threshold. A later acoustic recurrence can still produce work after 19.
