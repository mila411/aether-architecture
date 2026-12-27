# Toll · A question made of light

[Notebook](README.md) · [Cavity](index.html#cavity) · [Readout](index.html#toll) · [Wear](index.html#wear) · [Two questions](index.html#questions)

We wanted a machine whose next action uses the last remaining motion. A working catch in [Chime](../chime/CHIME.md) accumulated purchases. Here a guide can be full while the striker is still. A question acts on that light and can make the striker do new work.

## A silent orbit

Set the [coupling](MECHANICS.md) to $g=1/2$, clamp the far end and keep the round trip at 4. The clamp reverses the sign. After one turn the returned field obeys

$$
r(t+4)=-s(t)=r(t)-g\bar v(t).
$$

If the mass starts a lap seated and every returning strip has $2gr<F$, then with a dark front it remains seated. The returned field repeats and the front output remains exactly zero. This is a sufficient condition for indefinite storage in this lossless, fixed-delay, discrete model. It only needs the current circulating field. It says nothing about indefinite storage in a leaky or noisy guide.

Prepare two successive eighths of amplitude ±7/16 at the front. Each row costs 49/1024. The two signs denote those amplitudes. The detector gets no symbol.

| Preparation | Initial impact | Reseated | Guide energy at 4 | Smallest idle force margin |
|---|---:|---:|---:|---:|
| `++` | 0.191681 | 0.826688 | 0.007800307 | +0.060916 |
| `-+` | — | 0.916027 | 0.005433337 | +0.063590 |
| `--` | — | never moved | 0 | +0.125000 |
| `+-` | — | 0.293242 | 0.006665176 | −0.108940 |

The first three form our selected alphabet. The fourth moves again without an inquiry and radiates at the front. Increasing the writing amplitude to 1/2 also breaks the intended interpretation of `-+`. Its mass coasts into the die at 0.344884, after the lamp goes dark. The [material survey](histories.csv) includes both failures.

The [section through the guide](../../research/aether-toll/src/orbit.rs) is a laboratory shortcut. It accepts a clamped road of length 2 and refuses to continue the reduction across a lap ending with motion. Its vector is one complete incoming waveform. The full two-line circuit runs across the sections without a reset. We compare the two calculations directly.

### A finite end load

Replace the clamp by $Z\geq1$. While motion stays pinned, the phase is preserved and the returning energy on lap $j$ is $E_0[(Z-1)/(Z+1)]^{2j}$. In [leak.csv](leak.csv) each lap is a separate preparation with **one** inquiry. At 31 the `++` question at offset 1/4 works on laps 1 through 6. The `-+` question at 21/32 works only on laps 1 and 2. With a matched end neither works. There is no stored expiration time.

## One launcher, three preparations, four paths

Send a positive pulse of amplitude 23/128 for 3/8 down a separate [launch road](../../research/aether-toll/src/instrument.rs) at the same time as the writing begins. Its flight is $8+\delta$. The question costs 0.012107849121. It has enough energy to reach the die in principle. Alone on the empty seated device with this waveform it falls short.

| Extra delay $\delta$ | New blows after `++` | After `-+` | After `--` |
|---:|---:|---:|---:|
| 0 | 0 | 0 | 0 |
| 1/4 | 1 | 0 | 0 |
| 13/32 | 1 | 1 | 0 |
| 21/32 | 0 | 1 | 0 |

At 1/4 on `++` the mass delivers 0.001215290 at 8.647300. At 21/32 the selected preparation is the one that moved and **missed**. In these twelve cells the same pulse one lap later produces zero further strokes. The first read changes the travelling waveform.

```sh
t=target/release/toll
"$t" launch ++ 8.25 2048 | "$t" strike 2048
"$t" launch ++ 8.25 2048 | "$t" field 2048 | "$t" arrest
"$t" launch -+ 8.65625 2048 | "$t" strike 2048
```

The first two pipelines give `strike strike` and `edge edge` on separate lines. They include the initial blow. The third emits one `strike`, entirely due to the read. The first process sends amplitudes, one per strip, with no words, times or event labels. `strike` never withholds a first blow. `arrest` only sees $a,b$. It reports when $a+b$ crosses down through 0.005 after either of the previous two samples exceeded 0.05. This local signature agrees with the [selected pipe trials](pipes.csv). An outside experimenter can separate the launch and query laps. A silent pipe offers no negative acknowledgement.

### How much is the alphabet doing?

We scanned 33 offsets in steps of 1/32, four durations and 73 amplitudes from 8/128 to 80/128. At 256 strips per unit all eight subsets of these three pasts occur among [9,636 queries](selection.csv). For each one we took the stable recipe maximizing the smallest of the three absolute energy margins. A strike scores its delivered energy. A miss scores $U(x_{\max})-U(L)$. Stability requires at most one strike and a seated end with idle force margin above 0.0001. This selection was exploratory.

| Mask | Accepted pasts | Offset | Duration | Amplitude | Recipes found |
|---:|---|---:|---:|---:|---:|
| 0 | none | 0 | 1/8 | 8/128 | 3,397 |
| 1 | `++` | 7/32 | 1/2 | 19/128 | 91 |
| 2 | `-+` | 21/32 | 3/8 | 23/128 | 53 |
| 3 | `++`, `-+` | 15/32 | 3/8 | 23/128 | 221 |
| 4 | `--` | 0 | 3/8 | 27/128 | 73 |
| 5 | `++`, `--` | 5/32 | 1/4 | 37/128 | 89 |
| 6 | `-+`, `--` | 0 | 1/8 | 69/128 | 29 |
| 7 | all | 10/32 | 1/4 | 80/128 | 5,683 |

The [selected recipes](answers.csv) keep these first answers at all six resolutions. Only mask 7 strikes again on an immediate identical repeat. A mask is a laboratory summary. Neither the apparatus nor the source receives it. In particular `--` leaves exactly the state of an unwritten guide. Any recipe accepting it accepts that empty guide too.

Move the switch from negative to positive light through all 65 positions $j/256$ in the writing interval. Keep the same instantaneous power. There are 29 initial hits. Delay 1/4 recognizes 22 and loses seven. Four of the lost hits respond at 21/32, our supposed signature of a miss. The two [challenge sweeps](challenge.csv) agree. The instrument selects a shape of returning light. There is no general predicate for “paid”.

## A weak read changes the best time to read

Choose amplitude 1/32, duration 1/4, energy 1/4096. Ask at 3/8 after a lap starts. At the front $a+b=\bar v$. A listener emits `motion` on rising above $|\bar v|=1/1024$. The mass can lift slightly, radiate and reseat without hitting the die. The new waveform differs from the old by $-g\bar v$. Hence the squared distance between successive waves is exactly $g^2\int\bar v^2\,dt$ in this representation. The [32-lap record](wear.csv) checks this identity against the uninterrupted circuit.

The following are alternative next questions on separate copies after the indicated number of earlier probes at 3/8. Values are peak absolute mean velocities for `++` at 2,048 strips per unit.

| Earlier probes | Next at 3/8 | Next at 5/8 | Detectable offsets |
|---:|---:|---:|---|
| 0 | 0.007920764 | 0 | early |
| 4 | 0.005131225 | 0.001106264 | both |
| 12 | 0.001399948 | 0.001700629 | both |
| 13 | 0.000960941 | 0.001711923 | late |
| 32 | 0.000042415 | 0.001710629 | late |

```sh
t=target/release/toll
"$t" touch ++ 2048 0 0.625 | "$t" feel
"$t" touch ++ 2048 32 0.375 | "$t" feel
"$t" touch ++ 2048 32 0.625 | "$t" feel
```

Only the last pipe emits `motion`, twice. The source schedules the train. The reader opens on the final lap. The count of earlier probes is a command to the source and never a receiver input. The later probe becomes visible after four earlier probes at every tested guide spacing. The early reading survives for 10, 12, 12, 13, 13 and 14 probes in order of increasing resolution. In the other two preparations neither phase registers. No weak probe strikes the die in [this sweep](shift.csv).

At 2,048 strips per unit the **single** question at 5/8 gives one indication after four prior reads. After six it gives two. After 32 the two visible intervals are `[1305,1354)` and `[1524,1580)` in strip indices on the last lap. They contain 49 and 56 samples. Both start within a single incident pulse. The mass never touches the die in either interval. The earliest split moves from six prior reads to seven on the coarsest grid. The distinction between two indications and two jobs survives all six spacings.

The energy on the `++` road actually **rises** from 0.007800307 to 0.007802108 after 32 early reads. The probes paid for the increase. The original timing loses sensitivity even as total energy grows. We have tested two offsets. We have not established an optimal one.

## A question can write its own evidence

Apply two ordinary questions at $8+\delta_A$ and $12+\delta_B$. The mass is fully seated at 12 in all [paired trials](questions.csv). From an **empty** fixed road the pair 1/4 then 21/32 does the following.

| Trial | First inquiry lap | Second inquiry lap |
|---|---:|---:|
| Only A | 0 | 0 |
| Only B | 0 | 0 |
| A then B | 0 | 1 |
| Reverse the offsets | 0 | 0 |
| A then B, matched drain | 0 | 0 |

The road brings back 0.003343241 from A. The blow at **13.078774** delivers **0.000448789**. Three of the sixteen ordered pairs can do this on an empty road. The converse also occurs. On `++`, B at 1/4 would strike alone. An earlier A at offset zero misses and suppresses B too. Three clamped pair trials still move a little in the next dark lap. The table reports that residual response and stops at 20.

A service that calls the second stroke proof of earlier success fails in both directions. For the machine, the same two effects permit a sequence of questions to enable or suppress the next contact. Only optical motion needs to survive the gap.

[Try the order matrix](index.html#questions) · [Check the computation](CHECKS.md)
